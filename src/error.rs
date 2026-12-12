/// A `Result` whose error is [`CafeError`].
pub type CafeResult<T> = Result<T, CafeError>;

/// Why a cafe use case did not succeed.
#[derive(Debug, thiserror::Error)]
pub enum CafeError {
    /// The cashier failed.
    #[error(transparent)]
    Orders(#[from] lecibangkok_laravel::LeciError),
    /// Procurement failed.
    #[error(transparent)]
    Procurement(#[from] sirsakratu_laravel::SirsakError),
    /// The kitchen failed.
    #[error(transparent)]
    Kitchen(#[from] manggagedong_laravel::ManggaError),
    /// The outlet failed.
    #[error(transparent)]
    Outlets(#[from] jeruknipis_laravel::JerukError),
    /// A configuration value is not one of the accepted values.
    #[error("invalid `{name}` value `{value}`")]
    InvalidConfig {
        /// The configuration key.
        name: &'static str,
        /// The rejected value.
        value: String,
    },
}
