//! The state of an onboarding run.

/// The state of an onboarding run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OnboardingStatus {
    /// The outlet and its first register exist.
    Completed,
}
