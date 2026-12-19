//! Creates an outlet and its first register, then records the run.

use laravel::db::{self, Transaction};
use laravel::model::create;
use laravel::time::Timestamp;

use jeruknipis_laravel::{NewOutlet, NewRegister, Outlets as OutletService};

use super::{Operations, resolve};
use crate::engine::convert::{db_error, outlet_error};
use crate::events::OnboardingCompleted;
use crate::models::OnboardingRun;
use crate::structs::{CafeError, CafeResult, NewOnboarding, OnboardingRunId, OnboardingStatus, OnboardingView};

impl Operations {
    /// Creates an outlet and its first register, then records the run.
    ///
    /// Onboarding is idempotent by key. A second run for the same outlet under a
    /// different key is rejected, so an outlet is not created twice.
    pub async fn onboard_outlet(&self, input: NewOnboarding) -> CafeResult<OnboardingView> {
        if let Some(existing) = OnboardingRun::query()
            .filter(OnboardingRun::key.eq(input.key.as_str()))
            .first()
            .await
            .map_err(db_error)?
        {
            return onboarding_view(&existing);
        }

        let taken = OnboardingRun::query()
            .filter(OnboardingRun::outlet_key.eq(input.outlet_key.as_str()))
            .exists()
            .await
            .map_err(db_error)?;

        if taken {
            return Err(CafeError::Conflict {
                message: format!("outlet `{}` was already onboarded", input.outlet_key),
            });
        }

        let outlets = OutletService::new();
        let started_at: Timestamp = laravel::now().into();

        let mut outlet = NewOutlet::new(
            input.outlet_key.clone(),
            input.outlet_name.clone(),
            input.timezone.clone(),
            input.currency.clone(),
        );
        outlet.tax_rate_bps = input.tax_rate_bps;
        outlet.service_charge_bps = input.service_charge_bps;

        let outlet = outlets.create(outlet).await.map_err(outlet_error)?;
        let register = outlets
            .open_register(
                outlet.id,
                NewRegister::new(input.register_key.clone(), input.register_name.clone()),
            )
            .await
            .map_err(outlet_error)?;

        let key = input.key.clone();
        let outlet_key = input.outlet_key.clone();
        let outcome: laravel::Result<OnboardingRun> = db::transaction(async |_tx: &mut Transaction<'_>| {
            let row = create!(OnboardingRun {
                key,
                outlet_key,
                outlet_id: Some(outlet.id),
                register_id: Some(register.id),
                step: "register".to_owned(),
                status: "completed".to_owned(),
                outcome: Some(format!("outlet {} with register {}", outlet.id, register.id)),
                started_at,
                finished_at: Some(laravel::now()),
                ..
            })
            .await?;

            Ok(row)
        })
        .await;

        let row = resolve(outcome)?;
        let view = onboarding_view(&row)?;

        OnboardingCompleted {
            onboarding: view.clone(),
        }
        .dispatch()
        .await
        .map_err(db_error)?;

        Ok(view)
    }
}

fn onboarding_view(row: &OnboardingRun) -> CafeResult<OnboardingView> {
    Ok(OnboardingView {
        id: OnboardingRunId::new(row.id),
        key: row.key.clone(),
        outlet_key: row.outlet_key.clone(),
        outlet_id: row
            .outlet_id
            .ok_or(CafeError::Backend {
                operation: "onboarding",
                message: "run has no outlet".to_owned(),
            })?
            .into(),
        register_id: row
            .register_id
            .ok_or(CafeError::Backend {
                operation: "onboarding",
                message: "run has no register".to_owned(),
            })?
            .into(),
        status: OnboardingStatus::Completed,
    })
}
