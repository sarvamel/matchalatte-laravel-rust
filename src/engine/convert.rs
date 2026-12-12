//! Boundary conversions between the cafe contract and lower packages.
//!
//! Nothing in this module is public. It maps dependency records into contract
//! views and classifies dependency failures into [`CafeError`].

use crate::api::{
    BatchMovementView, BatchStatus, BatchView, CafeError, Channel, DiscountView, FulfillmentLineView, FulfillmentView,
    ItemKind, ItemView, LineView, OrderStatus, OrderView, PaymentMethod, PaymentView, RefundView, ShiftStatus,
    ShiftSummaryView, TotalsView,
};

pub(crate) fn channel(value: Channel) -> nanasmadu_laravel::Channel {
    match value {
        Channel::DineIn => nanasmadu_laravel::Channel::DineIn,
        Channel::Takeaway => nanasmadu_laravel::Channel::Takeaway,
        Channel::Delivery => nanasmadu_laravel::Channel::Delivery,
    }
}

pub(crate) fn channel_view(value: nanasmadu_laravel::Channel) -> Channel {
    match value {
        nanasmadu_laravel::Channel::DineIn => Channel::DineIn,
        nanasmadu_laravel::Channel::Takeaway => Channel::Takeaway,
        nanasmadu_laravel::Channel::Delivery => Channel::Delivery,
    }
}

pub(crate) fn payment_method(value: PaymentMethod) -> lecibangkok_laravel::PaymentMethodInput {
    match value {
        PaymentMethod::Cash => lecibangkok_laravel::PaymentMethodInput::Cash,
        PaymentMethod::Card => lecibangkok_laravel::PaymentMethodInput::Card,
        PaymentMethod::Qris => lecibangkok_laravel::PaymentMethodInput::Qris,
        PaymentMethod::Transfer => lecibangkok_laravel::PaymentMethodInput::Transfer,
        PaymentMethod::Other => lecibangkok_laravel::PaymentMethodInput::Other,
    }
}

pub(crate) fn payment_method_view(value: lecibangkok_laravel::PaymentMethod) -> PaymentMethod {
    match value {
        lecibangkok_laravel::PaymentMethod::Cash => PaymentMethod::Cash,
        lecibangkok_laravel::PaymentMethod::Card => PaymentMethod::Card,
        lecibangkok_laravel::PaymentMethod::Qris => PaymentMethod::Qris,
        lecibangkok_laravel::PaymentMethod::Transfer => PaymentMethod::Transfer,
        lecibangkok_laravel::PaymentMethod::Other => PaymentMethod::Other,
    }
}

fn order_status(value: lecibangkok_laravel::OrderStatus) -> OrderStatus {
    match value {
        lecibangkok_laravel::OrderStatus::Draft => OrderStatus::Draft,
        lecibangkok_laravel::OrderStatus::Confirmed => OrderStatus::Confirmed,
        lecibangkok_laravel::OrderStatus::Paid => OrderStatus::Paid,
        lecibangkok_laravel::OrderStatus::Fulfilled => OrderStatus::Fulfilled,
        lecibangkok_laravel::OrderStatus::PartiallyRefunded => OrderStatus::PartiallyRefunded,
        lecibangkok_laravel::OrderStatus::Refunded => OrderStatus::Refunded,
        lecibangkok_laravel::OrderStatus::Void => OrderStatus::Void,
    }
}

pub(crate) fn order_view(order: lecibangkok_laravel::Order) -> OrderView {
    OrderView {
        id: order.id.into(),
        key: order.key,
        outlet_id: order.outlet_id.into(),
        register_id: order.register_id.into(),
        shift_id: order.shift_id.into(),
        status: order_status(order.status),
        channel: channel_view(order.channel),
        currency: order.currency,
        subtotal: order.subtotal,
        discount_total: order.discount_total,
        service_total: order.service_total,
        tax_total: order.tax_total,
        rounding_total: order.rounding_total,
        grand_total: order.grand_total,
        paid_total: order.paid_total,
        change_total: order.change_total,
    }
}

pub(crate) fn line_view(line: lecibangkok_laravel::OrderLine) -> LineView {
    LineView {
        id: line.id.into(),
        order_id: line.order_id.into(),
        item_id: line.product_item_id.into(),
        variant_id: line.variant_id.map(Into::into),
        quantity: line.quantity,
        unit_price: line.unit_price,
        line_total: line.line_total,
    }
}

pub(crate) fn payment_view(payment: lecibangkok_laravel::OrderPayment) -> PaymentView {
    PaymentView {
        id: payment.id.into(),
        order_id: payment.order_id.into(),
        method: payment_method_view(payment.method),
        amount: payment.amount,
        currency: payment.currency,
        reference: payment.reference,
    }
}

pub(crate) fn refund_view(refund: lecibangkok_laravel::OrderRefund) -> RefundView {
    RefundView {
        id: refund.id.into(),
        order_id: refund.order_id.into(),
        amount: refund.amount,
        reason: refund.reason,
    }
}

pub(crate) fn totals_view(totals: lecibangkok_laravel::OrderTotals) -> TotalsView {
    TotalsView {
        subtotal: totals.subtotal,
        discount_total: totals.discount_total,
        service_total: totals.service_total,
        tax_total: totals.tax_total,
        rounding_total: totals.rounding_total,
        grand_total: totals.grand_total,
        paid_total: totals.paid_total,
        change_total: totals.change_total,
    }
}

pub(crate) fn discount_view(discount: nanasmuda_laravel::AppliedDiscount) -> DiscountView {
    DiscountView {
        code: discount.code,
        subtotal: discount.subtotal,
        discount: discount.discount,
        total: discount.total,
        currency: discount.currency,
    }
}

pub(crate) fn fulfillment_view(result: lecibangkok_laravel::FulfillmentResult) -> FulfillmentView {
    FulfillmentView {
        order: order_view(result.order),
        fulfillments: result
            .fulfillments
            .into_iter()
            .map(|fulfillment| FulfillmentLineView {
                id: fulfillment.id,
                key: fulfillment.key,
                order_line_id: fulfillment.order_line_id.into(),
                recipe_id: fulfillment.recipe_id.into(),
                quantity: fulfillment.quantity,
            })
            .collect(),
    }
}

fn batch_status(value: manggagedong_laravel::BatchStatus) -> BatchStatus {
    match value {
        manggagedong_laravel::BatchStatus::Planned => BatchStatus::Planned,
        manggagedong_laravel::BatchStatus::InProgress => BatchStatus::InProgress,
        manggagedong_laravel::BatchStatus::Completed => BatchStatus::Completed,
        manggagedong_laravel::BatchStatus::Cancelled => BatchStatus::Cancelled,
    }
}

pub(crate) fn batch_view(result: manggagedong_laravel::BatchResult) -> BatchView {
    BatchView {
        id: result.batch.id.into(),
        key: result.batch.key,
        recipe_id: result.batch.recipe_id.into(),
        output_item_id: result.batch.output_item_id.into(),
        output_quantity: result.batch.output_quantity,
        outlet_key: result.batch.outlet_key,
        status: batch_status(result.batch.status),
        movements: result
            .movements
            .into_iter()
            .map(|movement| BatchMovementView {
                item_id: movement.item_id.into(),
                quantity: movement.quantity,
                consumed: movement.kind == manggagedong_laravel::BatchMovementKind::PrepOut,
            })
            .collect(),
    }
}

pub(crate) fn shift_summary_view(summary: jeruknipis_laravel::ShiftSummary) -> ShiftSummaryView {
    ShiftSummaryView {
        shift_id: summary.shift.id.into(),
        status: ShiftStatus::from_dependency(summary.shift.status),
        expected_cash: summary.expected_cash,
        counted_cash: summary.counted_cash,
        difference: summary.difference,
    }
}

fn item_kind(value: nanasmadu_laravel::ItemKind) -> ItemKind {
    match value {
        nanasmadu_laravel::ItemKind::Ingredient => ItemKind::Ingredient,
        nanasmadu_laravel::ItemKind::Product => ItemKind::Product,
    }
}

pub(crate) fn item_view(item: nanasmadu_laravel::Item) -> ItemView {
    ItemView {
        id: item.id.into(),
        key: item.key,
        name: item.name,
        kind: item_kind(item.kind),
        base_unit: item.base_unit,
        active: item.active,
    }
}

pub(crate) fn order_error(error: lecibangkok_laravel::LeciError) -> CafeError {
    use lecibangkok_laravel::LeciError as E;

    let message = error.to_string();

    match &error {
        E::OrderNotFound(id) => CafeError::NotFound {
            entity: "order",
            id: *id,
        },
        E::LineNotFound(id) => CafeError::NotFound {
            entity: "order line",
            id: *id,
        },
        E::PaymentNotFound(id) => CafeError::NotFound {
            entity: "payment",
            id: *id,
        },
        E::ProductNotFound(id) => CafeError::NotFound {
            entity: "product",
            id: *id,
        },
        E::VariantNotFound(id) => CafeError::NotFound {
            entity: "variant",
            id: *id,
        },
        E::ModifierNotFound(id) => CafeError::NotFound {
            entity: "modifier",
            id: *id,
        },
        E::OutletNotFound(id) => CafeError::NotFound {
            entity: "outlet",
            id: *id,
        },
        E::RegisterNotFound(id) => CafeError::NotFound {
            entity: "register",
            id: *id,
        },
        E::ShiftNotFound(id) => CafeError::NotFound {
            entity: "shift",
            id: *id,
        },
        E::DuplicateKey { .. } => CafeError::Conflict { message },
        E::ShiftClosed(_) => CafeError::Conflict { message },
        E::InvalidStatus { .. }
        | E::EmptyOrder(_)
        | E::Overpayment { .. }
        | E::OverRefund { .. }
        | E::RegisterOutletMismatch { .. }
        | E::ShiftRegisterMismatch { .. }
        | E::MissingLedgerKey(_) => CafeError::Rejected { message },
        E::InvalidValue { .. }
        | E::InvalidQuantity(_)
        | E::InvalidAmount(_)
        | E::InvalidCurrency { .. }
        | E::CurrencyMismatch { .. }
        | E::ProductInactive(_) => CafeError::InvalidInput {
            field: "order",
            message,
        },
        E::MissingRecipe(_) | E::InsufficientStock { .. } => CafeError::Unavailable { message },
        _ => CafeError::Backend {
            operation: "orders",
            message,
        },
    }
}

pub(crate) fn kitchen_error(error: manggagedong_laravel::ManggaError) -> CafeError {
    use manggagedong_laravel::ManggaError as E;

    let message = error.to_string();

    match &error {
        E::BatchNotFound(id) => CafeError::NotFound {
            entity: "batch",
            id: *id,
        },
        E::FulfillmentNotFound(id) => CafeError::NotFound {
            entity: "fulfillment",
            id: *id,
        },
        E::WasteNotFound(id) => CafeError::NotFound {
            entity: "waste",
            id: *id,
        },
        E::ItemNotFound(id) => CafeError::NotFound {
            entity: "item",
            id: *id,
        },
        E::RecipeNotFound(id) => CafeError::NotFound {
            entity: "recipe",
            id: *id,
        },
        E::DuplicateKey { .. } => CafeError::Conflict { message },
        E::InvalidBatchStatus { .. } | E::OutputUnitMismatch { .. } | E::MissingLedgerKey(_) => {
            CafeError::Rejected { message }
        }
        E::InvalidKey { .. } | E::InvalidOutlet { .. } | E::InvalidQuantity(_) | E::InvalidExplosion => {
            CafeError::InvalidInput {
                field: "batch",
                message,
            }
        }
        _ => CafeError::Backend {
            operation: "kitchen",
            message,
        },
    }
}

pub(crate) fn procurement_error(error: sirsakratu_laravel::SirsakError) -> CafeError {
    use sirsakratu_laravel::SirsakError as E;

    let message = error.to_string();

    match &error {
        E::ContactNotFound(id) => CafeError::NotFound {
            entity: "supplier",
            id: *id,
        },
        E::ItemNotFound(id) => CafeError::NotFound {
            entity: "item",
            id: *id,
        },
        E::PurchaseOrderNotFound(id) => CafeError::NotFound {
            entity: "purchase order",
            id: *id,
        },
        E::PurchaseOrderLineNotFound(id) => CafeError::NotFound {
            entity: "purchase order line",
            id: *id,
        },
        E::DuplicateKey { .. } => CafeError::Conflict { message },
        E::InvalidPurchaseOrderStatus { .. } | E::OverReceive { .. } | E::LineNotInOrder { .. } => {
            CafeError::Rejected { message }
        }
        E::InvalidKey { .. }
        | E::InvalidQuantity(_)
        | E::InvalidAmount(_)
        | E::InvalidCurrency { .. }
        | E::NotSupplier(_)
        | E::EmptyPurchaseOrder { .. }
        | E::MissingLedgerKey(_) => CafeError::InvalidInput {
            field: "receipt",
            message,
        },
        _ => CafeError::Backend {
            operation: "procurement",
            message,
        },
    }
}

pub(crate) fn outlet_error(error: jeruknipis_laravel::JerukError) -> CafeError {
    use jeruknipis_laravel::JerukError as E;

    let message = error.to_string();

    match &error {
        E::OutletNotFound(id) => CafeError::NotFound {
            entity: "outlet",
            id: *id,
        },
        E::RegisterNotFound(id) => CafeError::NotFound {
            entity: "register",
            id: *id,
        },
        E::ShiftNotFound(id) => CafeError::NotFound {
            entity: "shift",
            id: *id,
        },
        E::StaffNotFound(id) => CafeError::NotFound {
            entity: "staff contact",
            id: *id,
        },
        E::ShiftClosed(_) | E::ShiftAlreadyOpen(_) | E::DuplicateKey { .. } => CafeError::Conflict { message },
        E::RegisterOutletMismatch { .. } | E::NotStaff(_) => CafeError::Rejected { message },
        E::InvalidKey { .. }
        | E::InvalidName { .. }
        | E::InvalidTimezone { .. }
        | E::InvalidRate { .. }
        | E::InvalidAmount(_)
        | E::InvalidCurrency { .. } => CafeError::InvalidInput {
            field: "outlet",
            message,
        },
        _ => CafeError::Backend {
            operation: "outlets",
            message,
        },
    }
}

pub(crate) fn loyalty_error(error: markisaungu_laravel::MarkisaError) -> CafeError {
    CafeError::Backend {
        operation: "loyalty",
        message: error.to_string(),
    }
}

pub(crate) fn catalog_error(error: nanasmadu_laravel::NanasError) -> CafeError {
    CafeError::Backend {
        operation: "catalog",
        message: error.to_string(),
    }
}

pub(crate) fn ledger_error(error: jambubiji_laravel::LedgerError) -> CafeError {
    use jambubiji_laravel::LedgerError as E;

    let message = error.to_string();

    match &error {
        E::ClaimNotFound(id) => CafeError::NotFound {
            entity: "stock claim",
            id: *id,
        },
        E::MovementNotFound(id) => CafeError::NotFound {
            entity: "stock movement",
            id: *id,
        },
        E::ClaimClosed(..) | E::ClaimOverConsumed(..) | E::ClaimOverReleased(..) | E::KeyConflict(..) => {
            CafeError::Conflict { message }
        }
        E::BalanceNotFound(..) | E::InsufficientBalance { .. } => CafeError::Unavailable { message },
        E::InvalidItem
        | E::InvalidLocation
        | E::InvalidKind
        | E::InvalidQuantity(_)
        | E::InvalidInterval
        | E::SameLocation(_) => CafeError::InvalidInput {
            field: "ledger",
            message,
        },
        E::InvalidOwner | E::InvalidReference | E::InvalidKey => CafeError::Rejected { message },
        _ => CafeError::Backend {
            operation: "ledger",
            message,
        },
    }
}

pub(crate) fn db_error(error: laravel::Error) -> CafeError {
    CafeError::Backend {
        operation: "database",
        message: error.to_string(),
    }
}
