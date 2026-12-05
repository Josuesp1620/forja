use forja_loader::TranslationExporter;
use forja_orm::RegistryBuilder;

use crate::module_catalog::ModuleCatalog;

/// `forja i18n-export base`: prints the `.pot` template of a module.
pub struct TranslationExportCommand;

impl TranslationExportCommand {
    pub fn run(
        catalog: &ModuleCatalog,
        module_name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let modules = catalog.modules();
        let registry = RegistryBuilder::build(&modules, &[module_name.to_owned()])?;
        let module = modules
            .iter()
            .find(|module| module.manifest().name == module_name)
            .ok_or_else(|| format!("unknown module `{module_name}`"))?;
        print!("{}", TranslationExporter::export(&registry, *module)?);
        Ok(())
    }
}
