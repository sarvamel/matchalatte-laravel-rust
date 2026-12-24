# Errors and pitfalls

Reference summary for `matchalatte-laravel` 0.2.8 (`de42b1e`). The full matrix lives in
[docs/errors.md](../../../../docs/errors.md).

## Error matrix

| Variant | Typical cause | Fix |
| --- | --- | --- |
| `InvalidConfig` | reservation mode other than `none` or `claim` | fix config and rebuild `Cafe` |
| `InvalidInput` | rejected field value (quantity, amount, currency, date format) | fix the input |
| `NotFound` | unknown order, batch, item, shift, stocktake, and similar | fix the ID or create the record |
| `Conflict` | duplicate key, closed shift, second day close for an outlet and date, second stocktake session | finish the old state or use a new key |
| `Rejected` | wrong order status, overpayment, over-refund, mismatched register or shift | change the step order or value |
| `Unavailable` | missing recipe or insufficient stock | provide the resource and retry |
| `Backend` | unclassified lower failure; catalogue, loyalty, and database errors land here | read the message; fix the cause, no automatic retry |

## Pitfalls

- `sell` is not one transaction and not idempotent as a whole. A retry opens a new
  order. Attach `NewPayment::key(..)` or drive the manual steps with
  `confirm`/`pay`/`fulfill` keys.
- Confirm, fulfill, pay, and refund keys are per operation. Reusing a key for a
  different order or amount returns the stored result of the first call.
- Open shifts through `outlets().open_shift` with a staff contact from
  `contacts().create`. A shift runs on one register of one outlet.
- Coupons applied through `Cafe` redeem as the order's member when enrolled,
  else its customer contact, else the order itself. A per-user coupon limit
  therefore counts per member or customer across orders.
- Config fields `currency`, `tax_rate_bps`, `service_charge_bps`, and `rounding`
  are stored but not applied to the cashier. Only `reservation_mode`,
  `order_hold_minutes`, and `points_per_100_minor` take effect. A negative
  points rate fails Cafe construction with `InvalidConfig`.
- `onboard_outlet` writes the outlet and register before the run row. If the run
  write fails, both rows remain and a retry with a new key hits `Conflict`.
- One open stocktake per outlet is enforced by a database unique index; the
  service check runs first and a lost insert race returns the same `Conflict`.
- `reconcile` and `snapshot` store the period but read by `shift_ids`. Passing the
  wrong shift list prices the wrong period silently.
- The crate dispatches its own events for cross-domain tasks after commit.
  Listen to those for day close, stocktake close, reconciliation, snapshots,
  and onboarding; domain events stay with their owning packages.
- One order carries one currency. Mixed-currency payments fail at the cashier.
