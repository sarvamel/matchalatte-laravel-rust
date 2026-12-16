//! An onboarding run as the contract presents it.

use crate::structs::enums::OnboardingStatus;
use crate::structs::ids::{OnboardingRunId, OutletId, RegisterId};

/// An onboarding run as the contract presents it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OnboardingView {
    /// The run identifier.
    pub id: OnboardingRunId,
    /// The stable run key.
    pub key: String,
    /// The outlet key the run created.
    pub outlet_key: String,
    /// The created outlet.
    pub outlet_id: OutletId,
    /// The opened register.
    pub register_id: RegisterId,
    /// The run state.
    pub status: OnboardingStatus,
}
