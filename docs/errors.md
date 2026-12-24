# Errors

`CafeError` lives in [`src/structs/enums/cafe_error.rs`](../src/structs/enums/cafe_error.rs).
It is the cafe's own `#[non_exhaustive]` enum: a failure inside a lower package
is mapped to one of these variants at the boundary, and no dependency error
type appears in the enum or in a public signature. It carries no HTTP status; a
handler maps the variants to the statuses its API uses.

## Result type

`CafeResult<T> = Result<T, CafeError>`.

## Variants

| Variant | Meaning | Recovery |
| --- | --- | --- |
| `InvalidConfig { name, value }` | A configuration value is not one of the accepted values | Fix the value and rebuild `Cafe` |
| `InvalidInput { field, message }` | An input value was rejected | Fix the input field |
| `NotFound { entity, id }` | The requested record does not exist | Fix the ID or create the record |
| `Conflict { message }` | The request conflicts with existing state | Use another key or finish the old state first |
| `Rejected { message }` | The requested transition or quantity is not allowed | Change the order or the value |
| `Unavailable { message }` | A needed resource is missing or exhausted | Provide the resource and retry |
| `Backend { operation, message }` | A lower package failed in a way the cafe does not classify | Read the message; there is no automatic retry |

## Boundary mapping

Each area classifies its owner's failures before they reach the caller:

| Area (owner error) | NotFound | Conflict | Rejected | InvalidInput | Unavailable | Backend |
| --- | --- | --- | --- | --- | --- | --- |
| Orders (`LeciError`) | order, line, payment, product, variant, modifier, outlet, register, shift | duplicate key, closed shift | invalid status, empty order, overpayment, over-refund, register/shift mismatch, inactive product | invalid value, quantity, amount, currency, currency mismatch | missing ledger key, missing recipe, insufficient stock | database failure, operation `database` |
| Kitchen (`ManggaError`) | batch, fulfillment, waste, item, recipe | duplicate key | batch status, output unit mismatch, missing ledger key | invalid key, outlet, quantity, explosion | none | anything else, operation `kitchen` |
| Procurement (`SirsakError`) | supplier, item, purchase order, purchase order line | duplicate key | purchase order status, over-receive, line not in order | invalid key, quantity, amount, currency, not a supplier, empty order, missing ledger key | none | anything else, operation `procurement` |
| Outlets (`JerukError`) | outlet, register, shift, staff contact | closed shift, shift already open, duplicate key | register/outlet mismatch, not staff | invalid key, name, timezone, rate, amount, currency | none | anything else, operation `outlets` |
| Ledger (`LedgerError`) | stock claim, stock movement | closed claim, over-consumed, over-released, key conflict | invalid owner, reference, key | invalid item, location, kind, quantity, interval, same location | balance not found, insufficient balance | anything else, operation `ledger` |
| Contacts (`SalakError`) | none | duplicate email | none | invalid name, invalid email, too-long field | none | anything else, operation `contacts` |
| Recipes (`PisangError`) | none | duplicate key | none | invalid key, name, output quantity, yield, waste, line quantity | none | anything else, operation `recipes` |
| Catalogue, loyalty, database | none | none | none | none | none | every failure, operation `catalog`, `loyalty`, or `database` |

Nested cashier failures (coupon, money, unit, ledger, kitchen, recipe,
loyalty, outlet) are classified by the same rules as their home surface.
Coupon redemption counts per redeemer: the order's member when enrolled,
else its customer contact, else the order itself.

Operational tasks surface their own checks directly as `CafeError`:
`close_day` and `onboard_outlet` return `Conflict` for a taken outlet or date
and `InvalidInput` for a malformed business date; `open_stocktake` returns
`InvalidInput` for an empty or repeated count and `Conflict` when a session is
already open at the outlet; `close_stocktake` returns `NotFound` for an unknown
session.

## Notes

- `orders().find` returns `Ok(None)` for a missing order; `orders().get`
  returns `NotFound`. Other lookups follow the same split.
- A retry with the same idempotency key returns the stored result. A different
  key against finished state (a closed shift, a closed day for the same outlet
  and date) returns `Conflict`.
- `Backend` preserves the lower failure as a message string. It is the only
  variant that carries dependency wording.
