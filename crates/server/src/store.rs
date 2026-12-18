use engine::World;
use sqlx::{PgPool, postgres::PgPoolOptions, types::Json};

pub async fn connect(url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new().max_connections(5).connect(url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    Ok(pool)
}

/// The saved world and how many seconds have passed since its last tick.
pub async fn load(pool: &PgPool) -> Result<Option<(World, u64)>, sqlx::Error> {
    let row: Option<(Json<World>, i64)> = sqlx::query_as(
        "select state, extract(epoch from now() - last_tick_at)::bigint from world where id = 1",
    )
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|(Json(world), secs)| (world, secs.max(0) as u64)))
}

pub async fn save(pool: &PgPool, world: &World) -> Result<(), sqlx::Error> {
    sqlx::query(
        "insert into world (id, seed, tick, state, last_tick_at) values (1, $1, $2, $3, now())
         on conflict (id) do update set tick = excluded.tick, state = excluded.state, last_tick_at = now()",
    )
    .bind(world.seed as i64)
    .bind(world.tick as i64)
    .bind(Json(world))
    .execute(pool)
    .await?;
    Ok(())
}
