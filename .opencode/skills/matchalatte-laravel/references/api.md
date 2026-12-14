# API

Public surface of `matchalatte-laravel` 0.1.0 (`612e14a`).

## Crate and wiring

| Item | Value | Source |
| --- | --- | --- |
| Package | `matchalatte-laravel` 0.1.0 | `Cargo.toml:1-3` |
| Library | `matchalatte_laravel` | `Cargo.toml:22-24` |
| Register all providers | `register(&mut Providers)` | `src/provider.rs` |
| Own provider | `MatchalatteServiceProvider` | `src/provider.rs` |
| Config | `MatchalatteConfig` (`MATCHALATTE_*`) | `src/config.rs` |

Registration order: Jambubiji, Nanasmuda, Salakbali, Nanasmadu, Pisangambon,
Jeruknipis, Sirsakratu, Markisaungu, Manggagedong, Lecibangkok, Matchalatte.

## Public exports

From [`src/lib.rs:25-37`](../../../../src/lib.rs#L25-L37):

- Errors: `CafeError`, `CafeResult`
- Facade and sub-services: `Cafe`, `Orders`, `Catalog`, `Contacts`, `Kitchen`,
  `Procurement`, `Outlets`, `Loyalty`, `Operations`, `Reports`
- Wiring and config: `MatchalatteServiceProvider`, `register`, `MatchalatteConfig`
- Typed IDs: `BatchId`, `ContactId`, `ItemId`, `LineId`, `MemberId`, `ModifierId`,
  `OrderId`, `OutletId`, `PaymentId`, `PriceId`, `ProductId`, `PurchaseOrderId`,
  `PurchaseOrderLineId`, `RecipeId`, `RefundId`, `RegisterId`, `ShiftId`, `VariantId`
- Enums: `BatchStatus`, `Channel`, `ContactKind`, `ItemKind`, `OnboardingStatus`,
  `OrderStatus`, `PaymentMethod`, `PurchaseOrderStatus`, `ReconciliationStatus`,
  `ReportKind`, `ShiftStatus`, `StockMode`, `StocktakeStatus`
- Inputs: `NewBatch`, `NewContact`, `NewDayClose`, `NewItem`, `NewLine`, `NewOnboarding`,
  `NewOrder`, `NewPayment`, `NewPrice`, `NewProduct`, `NewPurchaseOrder`,
  `NewPurchaseOrderLine`, `NewReceipt`, `NewReceiptLine`, `NewReconciliation`,
  `NewRecipe`, `NewRecipeLine`, `NewRefund`, `NewReportSnapshot`, `NewShift`,
  `NewStocktake`, `NewVariant`, `SaleInput`, `SaleLine`, `StocktakeCount`
- Views: `BatchMovementView`, `BatchView`, `ContactView`, `DayCloseView`,
  `DiscountView`, `ExpiredPointsView`, `FulfillmentLineView`, `FulfillmentView`,
  `ItemView`, `LineView`, `OnboardingView`, `OrderView`, `PaymentView`, `PriceView`,
  `ProductView`, `PurchaseOrderLineView`, `PurchaseOrderView`, `ReceiptView`,
  `RecipeView`, `ReconciliationFindingView`, `ReconciliationView`, `RefundView`,
  `ReportSnapshotView`, `SaleResult`, `SalesSummaryView`, `ShiftSummaryView`,
  `ShiftView`, `StocktakeLineView`, `StocktakeView`, `TotalsView`, `VariantView`

## Facade operations

| Method | Signature | Notes |
| --- | --- | --- |
| `Cafe::new` | `() -> Self` | default config |
| `Cafe::with_config` | `(MatchalatteConfig) -> CafeResult<Self>` | rejects unknown reservation modes |
| `Cafe::config` | `(&self) -> &MatchalatteConfig` | stored config |
| `Cafe::sell` | `(&self, SaleInput) -> CafeResult<SaleResult>` | open, lines, confirm, pay, optional fulfill |
| `Orders::open` | `(&self, NewOrder) -> CafeResult<OrderView>` | draft order |
| `Orders::add_line` | `(&self, OrderId, NewLine) -> CafeResult<LineView>` | draft orders only |
| `Orders::apply_coupon` | `(&self, OrderId, code: &str) -> CafeResult<DiscountView>` | redeemer is the order |
| `Orders::confirm` | `(&self, OrderId, key: &str) -> CafeResult<OrderView>` | idempotent by key |
| `Orders::pay` | `(&self, OrderId, NewPayment) -> CafeResult<PaymentView>` | payment key makes retries safe |
| `Orders::fulfill` | `(&self, OrderId, key: &str) -> CafeResult<FulfillmentView>` | idempotent by key |
| `Orders::refund` | `(&self, OrderId, NewRefund) -> CafeResult<RefundView>` | full refund by default |
| `Orders::void` | `(&self, OrderId, reason: &str) -> CafeResult<OrderView>` | before fulfillment only |
| `Orders::totals` | `(&self, OrderId) -> CafeResult<TotalsView>` | current money totals |
| `Orders::get` / `find` | `(OrderId) -> CafeResult<OrderView>` / `CafeResult<Option<OrderView>>` | `find` returns `Ok(None)` when missing |
| `Orders::for_shift` | `(ShiftId) -> CafeResult<Vec<OrderView>>` | write order |
| `Catalog::create_item` | `(NewItem) -> CafeResult<ItemView>` | ledger-key rules enforced by the catalogue |
| `Catalog::create_product` | `(NewProduct) -> CafeResult<ProductView>` | stock-mode ledger rule enforced |
| `Catalog::add_variant` | `(NewVariant) -> CafeResult<VariantView>` | key unique within the product |
| `Catalog::set_price` | `(NewPrice) -> CafeResult<PriceView>` | specificity rules of the catalogue |
| `Catalog::find_item` | `(ItemId) -> CafeResult<Option<ItemView>>` | |
| `Contacts::create` | `(NewContact) -> CafeResult<ContactView>` | staff, supplier, or customer |
| `Contacts::find` | `(ContactId) -> CafeResult<Option<ContactView>>` | |
| `Kitchen::create_recipe` | `(NewRecipe) -> CafeResult<RecipeView>` | ingredient lines through `NewRecipeLine` |
| `Kitchen::activate_recipe` | `(RecipeId) -> CafeResult<RecipeView>` | makes the version resolvable |
| `Procurement::create_purchase_order` | `(NewPurchaseOrder) -> CafeResult<PurchaseOrderView>` | view carries its lines |
| `Procurement::order_purchase_order` | `(PurchaseOrderId) -> CafeResult<PurchaseOrderView>` | sends a draft to the supplier |
| `Outlets::open_shift` | `(NewShift) -> CafeResult<ShiftView>` | opens the day on a register |
| `Kitchen::produce` | `(NewBatch) -> CafeResult<BatchView>` | plan, start, complete |
| `Kitchen::complete` | `(BatchId, key: &str) -> CafeResult<BatchView>` | complete a started batch |
| `Procurement::receive` | `(NewReceipt) -> CafeResult<ReceiptView>` | posts accepted quantities to the ledger |
| `Outlets::close_shift` | `(ShiftId, counted_cash: i64) -> CafeResult<ShiftSummaryView>` | closing a closed shift is `Conflict` |
| `Loyalty::expire` | `() -> CafeResult<ExpiredPointsView>` | expires overdue point entries |
| `Operations::onboard_outlet` | `(NewOnboarding) -> CafeResult<OnboardingView>` | outlet plus first register |
| `Operations::close_day` | `(NewDayClose) -> CafeResult<DayCloseView>` | one close per outlet and date |
| `Operations::open_stocktake` | `(NewStocktake) -> CafeResult<StocktakeView>` | expected quantities from the ledger |
| `Operations::close_stocktake` | `(stocktake_id: i64, key: &str) -> CafeResult<StocktakeView>` | posts variances once |
| `Operations::reconcile` | `(NewReconciliation) -> CafeResult<ReconciliationView>` | immutable findings per key |
| `Reports::sales_summary` | `(&[OrderId]) -> CafeResult<SalesSummaryView>` | missing orders are skipped |
| `Reports::snapshot` | `(NewReportSnapshot) -> CafeResult<ReportSnapshotView>` | immutable per key |
