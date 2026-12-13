//! Order inputs, methods, status, and the order view.

use crate::structs::{Channel, OrderStatus, OrderView, PaymentMethod};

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
