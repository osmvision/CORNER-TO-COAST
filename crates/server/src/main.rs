// The page's view types nest deep enough to need more room in release builds.
#![recursion_limit = "256"]

mod store;

use std::{
    collections::HashMap,
    convert::Infallible,
    net::SocketAddr,
    sync::{Arc, RwLock},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use app::auth::ssr::{Auth, AuthConfig, PKCE, PROVIDERS, cookie_value, pkce_pair};
use app::{SharedWorld, shell};
use axum::{
    Router,
    extract::{Path, Query, Request},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{
        IntoResponse, Redirect, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::get,
};
use futures::{Stream, StreamExt};
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, generate_route_list};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tower_governor::{
    GovernorLayer, governor::GovernorConfigBuilder, key_extractor::SmartIpKeyExtractor,
};
use tower_http::{
    compression::CompressionLayer, limit::RequestBodyLimitLayer, set_header::SetResponseHeaderLayer,
};

const CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; \
    style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; \
    font-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

/// Requests bigger than this are refused: every server function takes a few short strings.
const BODY_LIMIT: usize = 16 * 1024;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let tick_every = std::env::var("TICK_SECONDS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(3600u64)
        .max(1);

    let db = match std::env::var("DATABASE_URL")
        .ok()
        .filter(|u| !u.trim().is_empty())
    {
        Some(url) => Some(
            store::connect(&url)
                .await
                .expect("cannot reach the database"),
        ),
        None => {
            eprintln!(
                "DATABASE_URL is not set: the world lives in memory only and resets on restart."
            );
            None
        }
    };

    let mut world = None;
    if let Some(pool) = &db
        && let Some((mut saved, since)) = store::load(pool).await.expect("cannot load the world")
    {
        saved.upgrade();
        let replayed = saved.catch_up(since / tick_every);
        if replayed > 0 {
            eprintln!("Caught up {replayed} missed ticks.");
            store::save(pool, &saved)
                .await
                .expect("cannot save the world");
        }
        world = Some(saved);
    }
    let world = match world {
        Some(w) => w,
        None => {
            let seed = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_nanos() as u64)
                .unwrap_or(1980);
            let fresh = engine::starting_world(seed).expect("data files are valid");
            if let Some(pool) = &db {
                store::save(pool, &fresh)
                    .await
                    .expect("cannot save the world");
            }
            fresh
        }
    };

    let shared: SharedWorld = Arc::new(RwLock::new(world));
    let (ticks, _) = broadcast::channel::<u64>(16);
    tokio::spawn(run_ticks(shared.clone(), db, ticks.clone(), tick_every));

    let conf = get_configuration(None).expect("leptos configuration");
    let options = conf.leptos_options;
    let addr = options.site_addr;
    let routes = generate_route_list(app::App);

    let governor = Arc::new(
        GovernorConfigBuilder::default()
            .key_extractor(SmartIpKeyExtractor)
            .per_millisecond(50)
            .burst_size(240)
            .finish()
            .expect("rate limit configuration"),
    );
    let limiter = governor.limiter().clone();
    tokio::spawn(async move {
        let mut every = tokio::time::interval(Duration::from_secs(60));
        loop {
            every.tick().await;
            limiter.retain_recent();
        }
    });

    let auth: Auth = AuthConfig::from_env().map(Arc::new);
    if auth.is_none() {
        println!(
            "Accounts are off: set SUPABASE_URL, SUPABASE_PUBLISHABLE_KEY and SESSION_SECRET to turn them on."
        );
    }

    let router = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route(
            "/auth/callback",
            get({
                let auth = auth.clone();
                move |q, h| auth_callback(auth.clone(), q, h)
            }),
        )
        .route(
            "/auth/{provider}",
            get({
                let auth = auth.clone();
                move |p| auth_start(auth.clone(), p)
            }),
        )
        .route("/live", get(move || live(ticks.clone())))
        .leptos_routes_with_context(
            &options,
            routes,
            {
                let (shared, auth) = (shared.clone(), auth.clone());
                move || {
                    provide_context(shared.clone());
                    provide_context(auth.clone());
                }
            },
            {
                let options = options.clone();
                move || shell(options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(options)
        .layer(middleware::from_fn(cache_control))
        .layer(header_layer(header::CONTENT_SECURITY_POLICY, CSP))
        .layer(header_layer(header::X_CONTENT_TYPE_OPTIONS, "nosniff"))
        .layer(header_layer(header::X_FRAME_OPTIONS, "DENY"))
        .layer(header_layer(
            header::REFERRER_POLICY,
            "strict-origin-when-cross-origin",
        ))
        .layer(header_layer(
            header::STRICT_TRANSPORT_SECURITY,
            "max-age=31536000; includeSubDomains",
        ))
        .layer(header_layer(
            HeaderName::from_static("permissions-policy"),
            "camera=(), microphone=(), geolocation=(), payment=()",
        ))
        .layer(CompressionLayer::new())
        .layer(RequestBodyLimitLayer::new(BODY_LIMIT))
        .layer(GovernorLayer::new(governor));

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("cannot bind the address");
    eprintln!("The Daily Ledger is on the stands at http://{addr} (a tick every {tick_every}s)");
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server error");
}

fn header_layer(name: HeaderName, value: &'static str) -> SetResponseHeaderLayer<HeaderValue> {
    SetResponseHeaderLayer::if_not_present(name, HeaderValue::from_static(value))
}

async fn auth_start(auth: Auth, Path(provider): Path<String>) -> Response {
    let Some(cfg) = auth.filter(|_| PROVIDERS.contains(&provider.as_str())) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let (verifier, challenge) = pkce_pair();
    let mut res = Redirect::to(&cfg.authorize_url(&provider, &challenge)).into_response();
    append_cookie(&mut res, cfg.cookie(PKCE, &verifier, 600));
    res
}

async fn auth_callback(
    auth: Auth,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let Some(cfg) = auth else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let verifier = headers
        .get(header::COOKIE)
        .and_then(|h| h.to_str().ok())
        .and_then(|h| cookie_value(h, PKCE));
    let user = match (query.get("code"), verifier) {
        (Some(code), Some(verifier)) => cfg.exchange(code, verifier).await.ok(),
        _ => None,
    };
    let mut res = Redirect::to(if user.is_some() {
        "/"
    } else {
        "/?signin=failed"
    })
    .into_response();
    append_cookie(&mut res, cfg.cookie(PKCE, "", 0));
    if let Some(user) = user {
        append_cookie(&mut res, cfg.session_cookie(&user));
    }
    res
}

fn append_cookie(res: &mut Response, cookie: String) {
    if let Ok(v) = HeaderValue::from_str(&cookie) {
        res.headers_mut().append(header::SET_COOKIE, v);
    }
}

/// Vendored libraries never change under the same path. Code keeps its name across deploys, so the
/// browser asks again each time (a cheap 304 when nothing changed) instead of running last week's
/// scripts. Pictures and fonts may change with a deploy, but stale ones break nothing.
async fn cache_control(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_owned();
    let mut res = next.run(req).await;
    let policy = if path.starts_with("/vendor/") {
        "public, max-age=2592000, immutable"
    } else if ["/pkg/", "/js/"].iter().any(|p| path.starts_with(p)) {
        "no-cache"
    } else if ["/logos/", "/cast/", "/fonts/", "/atlas/"]
        .iter()
        .any(|p| path.starts_with(p))
    {
        "public, max-age=3600"
    } else {
        return res;
    };
    if res.status().is_success() {
        res.headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static(policy));
    }
    res
}

async fn run_ticks(
    world: SharedWorld,
    db: Option<sqlx::PgPool>,
    ticks: broadcast::Sender<u64>,
    every: u64,
) {
    let mut interval = tokio::time::interval(Duration::from_secs(every));
    interval.tick().await;
    loop {
        interval.tick().await;
        let snapshot = {
            let mut w = world.write().expect("world lock");
            w.tick();
            w.clone()
        };
        if let Some(pool) = &db
            && let Err(e) = store::save(pool, &snapshot).await
        {
            eprintln!("Tick {} not saved: {e}", snapshot.tick);
        }
        let _ = ticks.send(snapshot.tick);
    }
}

async fn live(ticks: broadcast::Sender<u64>) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let stream = BroadcastStream::new(ticks.subscribe())
        .filter_map(|tick| async move { tick.ok() })
        .map(|tick| Ok(Event::default().data(tick.to_string())));
    Sse::new(stream).keep_alive(KeepAlive::default())
}
