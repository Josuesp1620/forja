use crisol_core::typed::Many2many;
use crisol_core::{Domain, DomainOperator, FieldValues, Value};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet, SearchOptions};
use serde_json::{Value as JsonValue, json};

use super::InstalledModule;
use crate::services::ModuleChanges;

/// `base.module.uninstall`: the confirmation Odoo shows before uninstalling
/// a module, listing the installed modules that go with it.
#[model(
    name = "base.module.uninstall",
    description = "Module Uninstall",
    transient
)]
pub struct ModuleUninstall {
    pub id: i64,
    #[field(
        string = "Modules",
        help = "Modules to uninstall",
        relation = "base_module_uninstall_ir_module_module_rel",
        column = "base_module_uninstall_id",
        comodel_column = "ir_module_module_id"
    )]
    pub module_ids: Many2many<InstalledModule>,
    #[field(
        string = "Impacted modules",
        help = "The modules to uninstall and the installed modules that depend on them",
        relation = "base_module_uninstall_impacted_rel",
        column = "base_module_uninstall_id",
        comodel_column = "ir_module_module_id"
    )]
    pub impacted_module_ids: Many2many<InstalledModule>,
}

#[methods]
impl ModuleUninstall {
    /// Uninstall: marks the modules and the ones depending on them; the
    /// server removes them once the request commits
    #[api(write)]
    async fn action_uninstall(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = arguments;
        let mut names = Vec::new();
        for record in records.read(environment, &["module_ids"]).await? {
            let Some(Value::Ids(ids)) = record.get("module_ids") else {
                continue;
            };
            names.extend(InstalledModule::names(environment, ids).await?);
        }
        ModuleChanges::mark(environment, &[], &names).await?;
        Ok(json!({ "type": "ir.actions.client", "tag": InstalledModule::RELOAD }))
    }
}

impl ModuleUninstall {
    /// The wizard for some modules, with the installed modules uninstalling
    /// them takes along.
    pub async fn open(
        environment: &mut Environment,
        module_ids: &[i64],
    ) -> Result<JsonValue, OrmError> {
        let names = InstalledModule::names(environment, module_ids).await?;
        let (_, impacted) = ModuleChanges::plan(environment, &[], &names)?;
        let impacted: Vec<String> = impacted.into_iter().map(|manifest| manifest.name).collect();
        let impacted_ids = environment
            .search(
                InstalledModule::NAME,
                &Domain::condition("name", DomainOperator::In, json!(impacted)),
                &SearchOptions::new(),
            )
            .await?
            .ids()
            .to_vec();
        let wizard = environment
            .create(
                Self::NAME,
                vec![
                    FieldValues::new()
                        .with("module_ids", Value::Ids(module_ids.to_vec()))
                        .with("impacted_module_ids", Value::Ids(impacted_ids)),
                ],
            )
            .await?;
        Ok(json!({
            "type": "ir.actions.act_window",
            "res_model": Self::NAME,
            "res_id": wizard.ids()[0],
            "target": "new",
            "views": [[false, "form"]],
        }))
    }
}
