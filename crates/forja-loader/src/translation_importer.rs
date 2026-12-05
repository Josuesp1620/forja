use std::collections::BTreeMap;

use forja_orm::Environment;
use forja_orm::sql::{ColumnValues, SqlIdentifier, SqlParameters, SqlStatement};
use serde_json::{Map, Value as Json};

use crate::{ExternalIdentifierStore, LoaderError, PoFile, PoReference, TranslationOverwrite};

/// Collects the record translations of `.po` files and writes them in
/// bulk, like Odoo's `TranslationImporter`: one UPDATE per model and field,
/// merging `{"es_PE": ..}` into the `jsonb` value of every record found
/// by its external identifier. Records without a value stay empty.
#[derive(Debug, Default)]
pub struct TranslationImporter {
    /// (model, field) → external identifier → language → translation.
    model_translations: BTreeMap<(String, String), BTreeMap<String, BTreeMap<String, String>>>,
}

impl TranslationImporter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds the translated `model:` entries of a file read for `language`;
    /// a later file overrides an earlier one.
    pub fn load(&mut self, file: &PoFile, language: &str) {
        for entry in file.entries.iter().filter(|entry| entry.is_translated()) {
            for reference in &entry.references {
                if let PoReference::Model {
                    model,
                    field,
                    xml_id,
                } = reference
                {
                    self.model_translations
                        .entry((model.clone(), field.clone()))
                        .or_default()
                        .entry(xml_id.clone())
                        .or_default()
                        .insert(language.to_owned(), entry.translation.clone());
                }
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.model_translations.is_empty()
    }

    /// Writes what was loaded. Models or fields that are not installed or
    /// not translatable are skipped, as are unknown identifiers.
    pub async fn save(
        self,
        environment: &mut Environment,
        overwrite: TranslationOverwrite,
    ) -> Result<(), LoaderError> {
        let registry = environment.registry().clone();
        for ((model, field_name), records) in self.model_translations {
            let Ok(schema) = registry.model(&model) else {
                continue;
            };
            if !schema
                .field(&field_name)
                .is_ok_and(|field| field.translate && !field.translate_terms && field.has_column())
            {
                continue;
            }
            let mut modules = Vec::with_capacity(records.len());
            let mut names = Vec::with_capacity(records.len());
            let mut values = Vec::with_capacity(records.len());
            for (xml_id, translations) in records {
                let Some((module, name)) = xml_id.split_once('.') else {
                    continue;
                };
                modules.push(Some(module.to_owned()));
                names.push(Some(name.to_owned()));
                let translations: Map<String, Json> = translations
                    .into_iter()
                    .map(|(language, text)| (language, Json::String(text)))
                    .collect();
                values.push(Some(Json::Object(translations)));
            }
            let mut parameters = SqlParameters::new();
            let modules = parameters.push_array(ColumnValues::Text(modules));
            let names = parameters.push_array(ColumnValues::Text(names));
            let values = parameters.push_array(ColumnValues::Json(values));
            let model = parameters.push_text(&model);
            let column = SqlIdentifier::quote(&field_name)?;
            let current = format!("m.{column}");
            let merged = match overwrite {
                TranslationOverwrite::UpdatableRecords => {
                    format!("merged.noupdate_value || {current} || merged.update_value")
                }
                TranslationOverwrite::Everything => {
                    format!("{current} || merged.noupdate_value || merged.update_value")
                }
            };
            let sql = format!(
                "WITH input(imd_module, imd_name, value, position) AS (\
                     SELECT * FROM unnest({modules}::text[], {names}::text[], {values}::jsonb[]) WITH ORDINALITY), \
                 entries AS (\
                     SELECT imd.res_id, imd.noupdate, input.position, translation.key, translation.value \
                     FROM input JOIN {data} AS imd ON imd.model = {model} \
                         AND imd.module = input.imd_module AND imd.name = input.imd_name \
                     CROSS JOIN LATERAL jsonb_each(input.value) AS translation(key, value)), \
                 merged AS (\
                     SELECT res_id, \
                         COALESCE(jsonb_object_agg(key, value ORDER BY position) FILTER (WHERE noupdate), '{{}}'::jsonb) AS noupdate_value, \
                         COALESCE(jsonb_object_agg(key, value ORDER BY position) FILTER (WHERE NOT noupdate), '{{}}'::jsonb) AS update_value \
                     FROM entries GROUP BY res_id) \
                 UPDATE {table} AS m SET {column} = {merged} FROM merged WHERE m.id = merged.res_id",
                data =
                    SqlIdentifier::quote(&registry.model(ExternalIdentifierStore::MODEL)?.table)?,
                table = SqlIdentifier::quote(&schema.table)?,
            );
            environment
                .execute(SqlStatement::new(sql, parameters))
                .await?;
        }
        Ok(())
    }
}
