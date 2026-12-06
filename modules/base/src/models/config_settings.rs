use crisol_core::typed::Many2one;
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};
use serde_json::{Value as JsonValue, json};

use super::Company;
use crate::services::{ModuleChanges, SettingsValues};

/// `res.config.settings`: the settings screen, a transient record whose
/// fields say where their value lives (Odoo's conventions, see
/// `SettingKind`): `default_get` reads them, `execute` saves them through
/// `set_values` and asks the server to install or uninstall the modules of
/// `module_*` fields. Modules add fields with `#[extend]` and their own
/// values through `get_values` and `set_values` overrides.
#[model(
    name = "res.config.settings",
    description = "Config Settings",
    transient
)]
pub struct ConfigSettings {
    pub id: i64,
    #[field(string = "Company", required, default = company())]
    pub company_id: Many2one<Company>,
}

#[methods]
impl ConfigSettings {
    /// What the web client does after saving: reload everything (Odoo's
    /// `reload` client action), since menus, views and modules may change.
    pub const RELOAD: &'static str = "reload";

    /// The current value of every setting, to create the settings record from.
    #[api(read)]
    async fn default_get(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = arguments;
        let mut values = SettingsValues::current(environment).await?;
        if let JsonValue::Object(other) = records.call(environment, "get_values", json!({})).await?
        {
            values.extend(other);
        }
        Ok(JsonValue::Object(values))
    }

    /// Values of the fields no convention covers; modules override it.
    #[api(private)]
    async fn get_values(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = (environment, records, arguments);
        Ok(json!({}))
    }

    /// Saves defaults, groups and parameters; modules override it for their
    /// own fields.
    #[api(private)]
    async fn set_values(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = arguments;
        let names: Vec<String> = SettingsValues::fields(environment)?
            .into_iter()
            .map(|field| field.name)
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        for record in records.read(environment, &names).await? {
            SettingsValues::apply(environment, &record).await?;
        }
        Ok(JsonValue::Null)
    }

    /// Save: `set_values`, then the modules to install and uninstall are
    /// marked for the server. Answers Odoo's `reload` client action.
    #[api(write)]
    async fn execute(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = arguments;
        records.call(environment, "set_values", json!({})).await?;
        let names: Vec<String> = SettingsValues::fields(environment)?
            .into_iter()
            .map(|field| field.name)
            .collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        for record in records.read(environment, &names).await? {
            let (install, uninstall) =
                SettingsValues::module_switches(environment, &record).await?;
            ModuleChanges::mark(environment, &install, &uninstall).await?;
        }
        Ok(json!({ "type": "ir.actions.client", "tag": Self::RELOAD }))
    }

    /// The modules saving would install and uninstall, dependencies and
    /// dependents included, for the confirmation the client shows:
    /// `{"install": ["sale"], "uninstall": []}` → `{"install": [{"name", "summary"}], ..}`.
    #[api(read)]
    async fn module_changes(
        environment: &mut Environment,
        records: RecordSet,
        arguments: JsonValue,
    ) -> Result<JsonValue, OrmError> {
        let _ = records;
        let names = |key: &str| -> Vec<String> {
            arguments
                .get(key)
                .and_then(JsonValue::as_array)
                .map(|names| {
                    names
                        .iter()
                        .filter_map(JsonValue::as_str)
                        .map(str::to_owned)
                        .collect()
                })
                .unwrap_or_default()
        };
        Ok(ModuleChanges::plan_json(
            environment,
            &names("install"),
            &names("uninstall"),
        )?)
    }
}
