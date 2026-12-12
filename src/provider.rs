use laravel::config::{Config, Env};
use laravel::foundation::{Providers, ServiceProvider};

use jambubiji_laravel::JambubijiServiceProvider;
use nanasmuda_laravel::NanasmudaServiceProvider;

use crate::catalog::NanasMaduServiceProvider;
use crate::contacts::SalakBaliServiceProvider;
use crate::kitchen::ManggaGedongServiceProvider;
use crate::loyalty::MarkisaUnguServiceProvider;
use crate::orders::LeciBangkokServiceProvider;
use crate::outlets::JerukNipisServiceProvider;
use crate::procurement::SirsakRatuServiceProvider;
use crate::recipes::PisangAmbonServiceProvider;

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

/// The orchestration crate's own provider.
pub struct MatchaLatteServiceProvider;

impl ServiceProvider for MatchaLatteServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }
}
