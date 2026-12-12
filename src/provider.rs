use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::{Providers, ServiceProvider};

use jambubiji_laravel::JambubijiServiceProvider;
use jeruknipis_laravel::JerukNipisServiceProvider;
use lecibangkok_laravel::LeciBangkokServiceProvider;
use manggagedong_laravel::ManggaGedongServiceProvider;
use markisaungu_laravel::MarkisaUnguServiceProvider;
use nanasmadu_laravel::NanasMaduServiceProvider;
use nanasmuda_laravel::NanasmudaServiceProvider;
use pisangambon_laravel::PisangAmbonServiceProvider;
use salakbali_laravel::SalakBaliServiceProvider;
use sirsakratu_laravel::SirsakRatuServiceProvider;

/// Registers the providers for every package this backend owns.
///
/// The order matters only where one provider discovers a section that another
/// provides; it follows the ecosystem's dependency order, leaves first.
pub fn register(providers: &mut Providers) {
    providers.add(JambubijiServiceProvider);
    providers.add(NanasmudaServiceProvider);
    providers.add(SalakBaliServiceProvider);
    providers.add(NanasMaduServiceProvider);
    providers.add(PisangAmbonServiceProvider);
    providers.add(JerukNipisServiceProvider);
    providers.add(SirsakRatuServiceProvider);
    providers.add(MarkisaUnguServiceProvider);
    providers.add(ManggaGedongServiceProvider);
    providers.add(LeciBangkokServiceProvider);
    providers.add(MatchaLatteServiceProvider);
}

laravel::db::migrations!(fn package_migrations = "database/migrations");

/// The orchestration crate's own provider.
pub struct MatchaLatteServiceProvider;

impl ServiceProvider for MatchaLatteServiceProvider {
    fn register(&self, app: &mut Registrar) {
        app.migrations().add(package_migrations());

        app.discover(env!("CARGO_CRATE_NAME"));
    }

    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
