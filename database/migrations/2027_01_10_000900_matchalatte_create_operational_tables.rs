use laravel::db::Transaction;

/// Create the tables for state that only exists at the cross-domain level.
///
/// The rows hold period, status, and computed totals. They do not copy order,
/// stock, or catalogue records owned by a lower package.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("matchalatte_day_closes", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.string("outlet_key").length(150);
            table.string("business_date").length(10);
            table.big_integer("order_count").default(0);
            table.big_integer("sales_total").default(0);
            table.big_integer("payments_total").default(0);
            table.big_integer("refund_total").default(0);
            table.big_integer("expected_cash").default(0);
            table.big_integer("counted_cash").default(0);
            table.big_integer("difference").default(0);
            table.string("status").length(32);
            table.timestamp("closed_at");
            table.timestamps();

            table.unique(["outlet_key", "business_date"]);
            table.index(["business_date"]);
        })
        .await?;

    tx.schema()
        .create("matchalatte_stocktakes", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.string("outlet_key").length(150);
            table.string("status").length(32);
            table.timestamp("opened_at");
            table.timestamp("closed_at").nullable();
            table.timestamps();

            table.index(["outlet_key", "status"]);
        })
        .await?;

    tx.schema()
        .create("matchalatte_stocktake_lines", |table| {
            table.id();
            table
                .foreign_id("stocktake_id")
                .references("matchalatte_stocktakes")
                .cascade_on_delete();
            table.big_integer("item_id");
            table.big_integer("expected_quantity").default(0);
            table.big_integer("counted_quantity").default(0);
            table.big_integer("difference").default(0);
            table.timestamps();

            table.index(["stocktake_id"]);
            table.index(["item_id"]);
        })
        .await?;

    tx.schema()
        .create("matchalatte_reconciliations", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.string("outlet_key").length(150);
            table.timestamp("period_start");
            table.timestamp("period_end");
            table.string("sources").length(64);
            table.big_integer("finding_count").default(0);
            table.string("status").length(32);
            table.timestamps();

            table
                .index(["outlet_key", "period_start", "period_end"])
                .name("matchalatte_reconciliations_period_index");
        })
        .await?;

    tx.schema()
        .create("matchalatte_report_snapshots", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.string("report").length(64);
            table.string("outlet_key").length(150).nullable();
            table.timestamp("period_start");
            table.timestamp("period_end");
            table.big_integer("order_count").default(0);
            table.big_integer("grand_total").default(0);
            table.big_integer("paid_total").default(0);
            table.big_integer("change_total").default(0);
            table.timestamp("created_at");

            table.index(["report", "period_start"]);
        })
        .await?;

    tx.schema()
        .create("matchalatte_onboarding_runs", |table| {
            table.id();
            table.string("key").length(191).unique();
            table.string("outlet_key").length(150).unique();
            table.big_integer("outlet_id").nullable();
            table.big_integer("register_id").nullable();
            table.string("step").length(64);
            table.string("status").length(32);
            table.text("outcome").nullable();
            table.timestamp("started_at");
            table.timestamp("finished_at").nullable();
            table.timestamps();

            table.index(["status"]);
        })
        .await?;

    Ok(())
}
