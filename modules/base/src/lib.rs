//! The `base` module: companies, contacts and the system models that every
//! Forja database needs (installed modules, external identifiers, views).

pub mod models;
pub mod services;

mod base_module;

pub use base_module::BaseModule;
