use laravel::model::model;
use laravel::time::Timestamp;

/// One onboarding run for an outlet.
#[model(table = "matchalatte_onboarding_runs")]
pub struct OnboardingRun {
    /// The primary key.
    pub id: i64,
    /// The stable run key.
    pub key: String,
    /// The outlet being created.
    pub outlet_key: String,
    /// The outlet the run created.
    pub outlet_id: Option<i64>,
    /// The first register the run opened.
    pub register_id: Option<i64>,
    /// The last step the run reached.
    pub step: String,
    /// The run state: `completed` or `failed`.
    pub status: String,
    /// What the run wrote, for support.
    pub outcome: Option<String>,
    /// When the run started.
    pub started_at: Timestamp,
    /// When the run finished.
    pub finished_at: Option<Timestamp>,
    /// When the row was created.
    pub created_at: Timestamp,
    /// When the row was last updated.
    pub updated_at: Timestamp,
}
