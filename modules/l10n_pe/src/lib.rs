//! The `l10n_pe` module: what Peru adds to the global `base` module (INEI
//! ubigeo codes of the departments, Spanish (Peru) and the Peruvian sol).

pub mod models;

mod peru_localization_module;

pub use peru_localization_module::PeruLocalizationModule;
