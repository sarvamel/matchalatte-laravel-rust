//! The procurement surface: stock receiving driven by the purchasing package.

use sirsakratu_laravel::{
    NewReceipt as ProcurementReceipt, NewReceiptLine as ProcurementReceiptLine, Procurement as ProcurementService,
};

use crate::engine::convert::procurement_error;
use crate::structs::{CafeResult, NewReceipt, ReceiptView};

/// The procurement use cases at the contract boundary.
#[derive(Clone, Copy, Debug, Default)]
pub struct Procurement;

impl Procurement {
    /// A procurement handle with no state.
    pub fn new() -> Self {
        Self
    }

    /// Receives a delivery and posts it to the stock ledger.
    pub async fn receive(&self, input: NewReceipt) -> CafeResult<ReceiptView> {
        let mut receipt = ProcurementReceipt::new(
            input.key,
            input.po_id,
            input.outlet_key,
            input
                .lines
                .into_iter()
                .map(|line| {
                    ProcurementReceiptLine::new(
                        line.po_line_id,
                        line.quantity,
                        line.unit,
                        line.accepted_quantity,
                        line.rejected_quantity,
                        line.unit_cost,
                    )
                })
                .collect(),
        );

        receipt.notes = input.notes;

        let result = ProcurementService::new()
            .receive(receipt)
            .await
            .map_err(procurement_error)?;

        Ok(ReceiptView {
            key: result.receipt.key,
            po_id: result.receipt.po_id,
            outlet_key: result.receipt.outlet_key,
            line_count: result.lines.len(),
            received_items: result.lines.into_iter().map(|line| line.item_id.into()).collect(),
        })
    }
}
