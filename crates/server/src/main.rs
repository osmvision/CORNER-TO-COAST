// The page's view types nest deep enough to need more room in release builds.
#![recursion_limit = "256"]

mod store;

use std::{collections::HashMap, net::SocketAddr, sync::Arc, time::Duration};

use app::auth::{
    FULL,
    ssr::{Auth, AuthConfig, PKCE, PROVIDERS, bring_lives, cookie_value, new_verifier},
};
use app::saves::{MemoryStore, SaveStore, Saves, SharedSaves};
use app::shell;
use axum::{
    Router,
    extract::{Path, Query, Request},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    middleware::{self, Next},
    response::{IntoResponse, Redirect, Response},
    routing::get,
};
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, generate_route_list};
use tower_governor::{
    GovernorLayer, governor::GovernorConfigBuilder, key_extractor::SmartIpKeyExtractor,
};
use tower_http::{
    compression::CompressionLayer, limit::RequestBodyLimitLayer, services::ServeDir,
    set_header::SetResponseHeaderLayer,
};

const CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline' 'wasm-unsafe-eval'; \
    style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; connect-src 'self'; \
    font-src 'self'; object-src 'none'; base-uri 'self'; form-action 'self'; frame-ancestors 'none'";

/// Folders of the site served as plain files.
const STATIC_DIRS: [&str; 9] = [
    "pkg", "js", "vendor", "atlas", "cast", "city", "fonts", "logos", "sound",
];

/// Requests bigger than this are refused: every server function takes a few short strings.
const BODY_LIMIT: usize = 16 * 1024;

#[tokio::main]
async fn main() {
    // The second is where Render puts a `.env` uploaded as a secret file. Settings already there win.
    for read in [
        dotenvy::dotenv().map(drop),
        dotenvy::from_path("/etc/secrets/.env"),
    ] {
        // The error itself quotes the line, secret and all, so it is not printed.
        if read.is_err_and(|e| !e.not_found()) {
            eprintln!(
                "A .env file could not be read to the end: check for a line with spaces or quotes."
            );
        }
    }
    let store: Arc<dyn SaveStore> = match std::env::var("DATABASE_URL")
        .ok()
        .filter(|u| !u.trim().is_empty())
    {
        Some(url) => Arc::new(store::PgSaves(
            store::connect(&url)
                .await
                .expect("cannot reach the database"),
        )),
        None => {
            eprintln!(
                "DATABASE_URL is not set: lives are kept in memory only and reset on restart."
            );
            Arc::new(MemoryStore::default())
        }
    };
    let saves: SharedSaves = Arc::new(Saves::new(store));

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
            "Accounts are off. Missing settings: {}",
            AuthConfig::missing().join(", ")
        );
    }

    // Served straight from disk so a browser that already has a file gets a 304, and from the
    // copies compressed at build time when there are any.
    let site = std::path::PathBuf::from(options.site_root.as_ref());
    if options.env == Env::PROD {
        app::assets::read(&site);
    }
    let assets = STATIC_DIRS.iter().fold(Router::new(), |r, dir| {
        let files = ServeDir::new(site.join(dir))
            .precompressed_br()
            .precompressed_gzip();
        r.nest_service(&format!("/{dir}"), files)
    });

    let router = Router::new()
        .merge(assets)
        .route("/healthz", get(|| async { "ok" }))
        .route(
            "/auth/callback",
            get({
                let auth = auth.clone();
                let saves = saves.clone();
                move |q, h| auth_callback(auth.clone(), saves.clone(), false, q, h)
            }),
        )
        .route(
            "/auth/google/callback",
            get({
                let auth = auth.clone();
                let saves = saves.clone();
                move |q, h| auth_callback(auth.clone(), saves.clone(), true, q, h)
            }),
        )
        .route(
            "/auth/{provider}",
            get({
                let auth = auth.clone();
                move |p| auth_start(auth.clone(), p)
            }),
        )
        .leptos_routes_with_context(
            &options,
            routes,
            {
                let (saves, auth) = (saves.clone(), auth.clone());
                move || {
                    provide_context(saves.clone());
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
        .layer(middleware::from_fn(own_site_only))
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
    eprintln!("The Daily Ledger is on the stands at http://{addr}");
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
    let verifier = new_verifier();
    let mut res = Redirect::to(&cfg.start_url(&provider, &verifier)).into_response();
    append_cookie(&mut res, cfg.cookie(PKCE, &verifier, 600));
    res
}

/// The way back from a sign-in page: `google` when Google answers us itself, not through Supabase.
async fn auth_callback(
    auth: Auth,
    saves: SharedSaves,
    google: bool,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
) -> Response {
    let Some(cfg) = auth else {
        return StatusCode::NOT_FOUND.into_response();
    };
    let cookies = headers
        .get(header::COOKIE)
        .and_then(|h| h.to_str().ok())
        .unwrap_or_default();
    let user = match (query.get("code"), cookie_value(cookies, PKCE)) {
        (Some(code), Some(verifier)) => if google {
            cfg.exchange_google(code, verifier).await
        } else {
            cfg.exchange(code, verifier).await
        }
        .inspect_err(|e| eprintln!("a sign-in failed: {e}"))
        .ok(),
        _ => None,
    };
    // A guest keeps the pass, and the lives behind it, until they are safe in the account.
    let (user, to) = match (user, cfg.read_session(cookies)) {
        (None, _) => (None, "/?signin=failed"),
        (Some(user), Some(guest)) => match bring_lives(&saves, &guest, &user).await {
            Ok(()) => (Some(user), "/"),
            Err(e) if e == FULL => (None, "/?signin=full"),
            Err(e) => {
                eprintln!("a guest's lives could not move: {e}");
                (None, "/?signin=failed")
            }
        },
        (Some(user), None) => (Some(user), "/"),
    };
    let mut res = Redirect::to(to).into_response();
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

/// Another site must not make a player's browser act here, like signing them out: browsers say
/// where a request comes from, and only our own pages post anything.
async fn own_site_only(req: Request, next: Next) -> Response {
    let foreign = req
        .headers()
        .get("sec-fetch-site")
        .is_some_and(|v| v == "cross-site" || v == "same-site");
    if foreign && req.method() == axum::http::Method::POST {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(req).await
}

/// `/pkg/corner-to-coast.<print>.wasm`: the build names the game by what is in it.
fn is_printed(path: &str) -> bool {
    path.strip_prefix("/pkg/")
        .is_some_and(|f| !f.contains('/') && f.split('.').count() == 3 && !f.ends_with(".d.ts"))
}

/// A file asked for by its print never changes and is kept for good. Vendored libraries never change
/// under the same path either. Other code keeps its name across deploys, so the browser asks again
/// each time (a cheap 304 when nothing changed) instead of running last week's scripts. Pictures and
/// fonts may change with a deploy, but stale ones break nothing.
async fn cache_control(req: Request, next: Next) -> Response {
    let path = req.uri().path().to_owned();
    // Asked with the print of another version, for a moment during a deploy: not to be kept.
    let kept = app::assets::is_print(&path, req.uri().query()) || is_printed(&path);
    let mut res = next.run(req).await;
    let policy = if kept {
        "public, max-age=31536000, immutable"
    } else if path.starts_with("/vendor/") {
        "public, max-age=2592000, immutable"
    } else if ["/pkg/", "/js/"].iter().any(|p| path.starts_with(p)) {
        "no-cache"
    } else if [
        "/logos/", "/cast/", "/city/", "/scenes/", "/sound/", "/fonts/", "/atlas/",
    ]
    .iter()
    .any(|p| path.starts_with(p))
    {
        "public, max-age=86400, stale-while-revalidate=604800"
    } else if res
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|t| t.as_bytes().starts_with(b"text/html"))
    {
        // The page carries the player's life as it is now.
        "no-store"
    } else {
        return res;
    };
    if res.status().is_success() {
        res.headers_mut()
            .insert(header::CACHE_CONTROL, HeaderValue::from_static(policy));
    }
    res
}
