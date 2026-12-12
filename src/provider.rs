use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::{Providers, ServiceProvider};

use jambubiji_laravel::JambubijiServiceProvider;
use jeruknipis_laravel::JeruknipisServiceProvider;
use lecibangkok_laravel::LecibangkokServiceProvider;
use manggagedong_laravel::ManggagedongServiceProvider;
use markisaungu_laravel::MarkisaunguServiceProvider;
use nanasmadu_laravel::NanasmaduServiceProvider;
use nanasmuda_laravel::NanasmudaServiceProvider;
use pisangambon_laravel::PisangambonServiceProvider;
use salakbali_laravel::SalakbaliServiceProvider;
use sirsakratu_laravel::SirsakratuServiceProvider;

/// Registers the providers for every package this backend owns.
///
/// The order matters only where one provider discovers a section that another
/// provides; it follows the ecosystem's dependency order, leaves first.
pub fn register(providers: &mut Providers) {
    providers.add(JambubijiServiceProvider);
    providers.add(NanasmudaServiceProvider);
    providers.add(SalakbaliServiceProvider);
    providers.add(NanasmaduServiceProvider);
    providers.add(PisangambonServiceProvider);
    providers.add(JeruknipisServiceProvider);
    providers.add(SirsakratuServiceProvider);
    providers.add(MarkisaunguServiceProvider);
    providers.add(ManggagedongServiceProvider);
    providers.add(LecibangkokServiceProvider);
    providers.add(MatchalatteServiceProvider);
}

laravel::db::migrations!(fn package_migrations = "database/migrations");

/// The orchestration crate's own provider.
pub struct MatchalatteServiceProvider;

impl ServiceProvider for MatchalatteServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(package_migrations());

        app.discover(env!("CARGO_CRATE_NAME"));
    }

    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
