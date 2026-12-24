use laravel::db::{self, Transaction};

/// Enforce one open stocktake per outlet in the database.
///
/// The generated column carries the outlet key only while the session is open
/// and NULL after it closes, so the unique index admits any number of closed
/// sessions and exactly one open session per outlet, on every driver. The
/// bundled migration that creates the table is shipped and is not edited.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("matchalatte_stocktakes", |table| {
            table
                .string("open_outlet_key")
                .length(150)
                .stored_as(db::raw!("CASE WHEN status = 'open' THEN outlet_key ELSE NULL END"));

            table
                .unique(["open_outlet_key"])
                .name("matchalatte_stocktakes_open_outlet_key_unique");
        })
        .await?;

    Ok(())
}
