mod store;

use std::{
    convert::Infallible,
    sync::{Arc, RwLock},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use app::{SharedWorld, shell};
use axum::{
    Router,
    response::sse::{Event, KeepAlive, Sse},
    routing::get,
};
use futures::{Stream, StreamExt};
use leptos::prelude::*;
use leptos_axum::{LeptosRoutes, generate_route_list};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;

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

    let router = Router::new()
        .route("/live", get(move || live(ticks.clone())))
        .leptos_routes_with_context(
            &options,
            routes,
            {
                let shared = shared.clone();
                move || provide_context(shared.clone())
            },
            {
                let options = options.clone();
                move || shell(options.clone())
            },
        )
        .fallback(leptos_axum::file_and_error_handler(shell))
        .with_state(options);

    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("cannot bind the address");
    eprintln!("The Daily Ledger is on the stands at http://{addr} (a tick every {tick_every}s)");
    axum::serve(listener, router.into_make_service())
        .await
        .expect("server error");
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
