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
    providers.add(KedondongMasamServiceProvider);
}

/// The orchestration crate's own provider.
pub struct KedondongMasamServiceProvider;

impl ServiceProvider for KedondongMasamServiceProvider {}
