use laravel::db::Transaction;

/// Create the table that stores what one reconciliation run found.
///
/// Findings are written with the run and never recomputed, so a retried run
/// returns the same result. The rows point at owner records by opaque
/// reference string, not by a foreign key.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("matchalatte_reconciliation_findings", |table| {
            table.id();
            table
                .foreign_id("reconciliation_id")
                .references("matchalatte_reconciliations")
                .cascade_on_delete();
            table.string("kind").length(32);
            table.string("reference").length(191);
            table.timestamps();

            table.index(["reconciliation_id"]);
            table
                .unique(["reconciliation_id", "kind", "reference"])
                .name("matchalatte_findings_run_kind_reference_unique");
        })
        .await?;

    Ok(())
}
