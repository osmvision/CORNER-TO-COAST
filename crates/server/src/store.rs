use app::SaveSummary;
use app::saves::{Fut, SaveStore};
use engine::World;
use sqlx::{PgPool, postgres::PgPoolOptions, types::Json};

pub async fn connect(url: &str) -> Result<PgPool, sqlx::Error> {
    let pool = PgPoolOptions::new().max_connections(5).connect(url).await?;
    sqlx::migrate!("../../migrations").run(&pool).await?;
    Ok(pool)
}

/// Saved lives in Postgres.
pub struct PgSaves(pub PgPool);

fn err(e: sqlx::Error) -> String {
    e.to_string()
}

impl SaveStore for PgSaves {
    fn load(&self, owner: String, slot: u8) -> Fut<Option<World>> {
        let pool = self.0.clone();
        Box::pin(async move {
            let row: Option<(Json<World>,)> =
                sqlx::query_as("select state from saves where owner = $1 and slot = $2")
                    .bind(owner)
                    .bind(slot as i16)
                    .fetch_optional(&pool)
                    .await
                    .map_err(err)?;
            Ok(row.map(|(Json(w),)| w))
        })
    }

    fn save(&self, owner: String, summary: SaveSummary, world: World) -> Fut<()> {
        let pool = self.0.clone();
        Box::pin(async move {
            sqlx::query(
                "insert into saves (owner, slot, summary, state, saved_at) values ($1, $2, $3, $4, now())
                 on conflict (owner, slot) do update
                 set summary = excluded.summary, state = excluded.state, saved_at = now()",
            )
            .bind(owner)
            .bind(summary.slot as i16)
            .bind(Json(&summary))
            .bind(Json(&world))
            .execute(&pool)
            .await
            .map_err(err)?;
            Ok(())
        })
    }

    fn list(&self, owner: String) -> Fut<Vec<SaveSummary>> {
        let pool = self.0.clone();
        Box::pin(async move {
            let rows: Vec<(Json<SaveSummary>,)> =
                sqlx::query_as("select summary from saves where owner = $1 order by slot")
                    .bind(owner)
                    .fetch_all(&pool)
                    .await
                    .map_err(err)?;
            Ok(rows.into_iter().map(|(Json(s),)| s).collect())
        })
    }

    fn delete(&self, owner: String, slot: u8) -> Fut<()> {
        let pool = self.0.clone();
        Box::pin(async move {
            sqlx::query("delete from saves where owner = $1 and slot = $2")
                .bind(owner)
                .bind(slot as i16)
                .execute(&pool)
                .await
                .map_err(err)?;
            Ok(())
        })
    }

    fn move_lives(
        &self,
        from: String,
        to: String,
        moves: Vec<(u8, SaveSummary, World)>,
    ) -> Fut<()> {
        let pool = self.0.clone();
        Box::pin(async move {
            // Dropped before the commit, for whatever reason, the transaction undoes itself.
            let mut tx = pool.begin().await.map_err(err)?;
            for (old, summary, world) in moves {
                sqlx::query(
                    "insert into saves (owner, slot, summary, state, saved_at) values ($1, $2, $3, $4, now())",
                )
                .bind(&to)
                .bind(summary.slot as i16)
                .bind(Json(&summary))
                .bind(Json(&world))
                .execute(&mut *tx)
                .await
                .map_err(err)?;
                sqlx::query("delete from saves where owner = $1 and slot = $2")
                    .bind(&from)
                    .bind(old as i16)
                    .execute(&mut *tx)
                    .await
                    .map_err(err)?;
            }
            tx.commit().await.map_err(err)
        })
    }

    fn chosen(&self, owner: String) -> Fut<Option<u8>> {
        let pool = self.0.clone();
        Box::pin(async move {
            let row: Option<(i16,)> =
                sqlx::query_as("select slot from save_choice where owner = $1")
                    .bind(owner)
                    .fetch_optional(&pool)
                    .await
                    .map_err(err)?;
            Ok(row.map(|(s,)| s as u8))
        })
    }

    fn choose(&self, owner: String, slot: u8) -> Fut<()> {
        let pool = self.0.clone();
        Box::pin(async move {
            sqlx::query(
                "insert into save_choice (owner, slot) values ($1, $2)
                 on conflict (owner) do update set slot = excluded.slot",
            )
            .bind(owner)
            .bind(slot as i16)
            .execute(&pool)
            .await
            .map_err(err)?;
            Ok(())
        })
    }
}
