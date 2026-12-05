use forja_module_base::BaseModule;
use forja_orm::Module;

/// Modules compiled into this binary.
pub struct ModuleCatalog;

impl ModuleCatalog {
    pub fn available() -> Vec<&'static dyn Module> {
        vec![&BaseModule]
    }
}
