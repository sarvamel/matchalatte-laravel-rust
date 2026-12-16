//! Purchase order drafting: creating and sending draft purchase orders.

use sirsakratu_laravel::{
    NewPurchaseOrder as ProcurementOrder, NewPurchaseOrderLine as ProcurementOrderLine,
    Procurement as ProcurementService,
};

use super::Procurement;
use crate::engine::convert::procurement_error;
use crate::structs::{
    CafeResult, NewPurchaseOrder, PurchaseOrderId, PurchaseOrderLineView, PurchaseOrderStatus, PurchaseOrderView,
};

impl Procurement {
    /// Creates a draft purchase order for a supplier.
    pub async fn create_purchase_order(&self, input: NewPurchaseOrder) -> CafeResult<PurchaseOrderView> {
        let order = ProcurementOrder {
            key: input.key,
            supplier_contact_id: input.supplier_contact_id.get(),
            outlet_key: input.outlet_key,
            currency: input.currency,
            expected_at: None,
            notes: None,
            lines: input
                .lines
                .into_iter()
                .map(|line| ProcurementOrderLine {
                    item_id: line.item_id.get(),
                    quantity: line.quantity,
                    unit: line.unit,
                    unit_price: line.unit_price,
                })
                .collect(),
        };

        let created = ProcurementService::new()
            .create_po(order)
            .await
            .map_err(procurement_error)?;
        let lines = ProcurementService::new()
            .po_lines(created.id)
            .await
            .map_err(procurement_error)?;

        Ok(purchase_order_view(created, lines))
    }

    /// Sends a draft purchase order to its supplier.
    pub async fn order_purchase_order(&self, purchase_order_id: PurchaseOrderId) -> CafeResult<PurchaseOrderView> {
        let ordered = ProcurementService::new()
            .order(purchase_order_id.get())
            .await
            .map_err(procurement_error)?;
        let lines = ProcurementService::new()
            .po_lines(ordered.id)
            .await
            .map_err(procurement_error)?;

        Ok(purchase_order_view(ordered, lines))
    }
}

fn purchase_order_view(
    order: sirsakratu_laravel::PurchaseOrder,
    lines: Vec<sirsakratu_laravel::PurchaseOrderLine>,
) -> PurchaseOrderView {
    PurchaseOrderView {
        id: order.id.into(),
        key: order.key,
        supplier_contact_id: order.supplier_contact_id.into(),
        outlet_key: order.outlet_key,
        status: PurchaseOrderStatus::from_dependency(order.status),
        currency: order.currency,
        lines: lines
            .into_iter()
            .map(|line| PurchaseOrderLineView {
                id: line.id.into(),
                po_id: line.po_id.into(),
                item_id: line.item_id.into(),
                quantity: line.quantity,
                unit: line.unit,
                unit_price: line.unit_price,
                line_total: line.line_total,
                received_quantity: line.received_quantity,
            })
            .collect(),
    }
}
