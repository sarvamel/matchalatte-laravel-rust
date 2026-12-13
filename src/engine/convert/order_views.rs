//! Contract views built from cashier and catalogue records.

use crate::structs::{
    DiscountView, FulfillmentLineView, FulfillmentView, LineView, PaymentView, RefundView, TotalsView,
};

use super::order::{order_view, payment_method_view};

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
