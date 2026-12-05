use std::collections::BTreeMap;

use forja_core::{FieldValues, ForjaError};
use forja_orm::{Environment, ModuleDataFile};
use forja_views::{DataFileParser, DataRecord};

use crate::{
    CsvDataReader, DataValueConverter, ExternalIdentifier, ExternalIdentifierStore, LoaderError,
};

/// Loads the `<record>` elements of a data file: creates each record the
/// first time and updates it afterwards, found by its external identifier.
/// `<field name="name" lang="es">Perú</field>` sets the value of a
/// translatable field in that language.
pub struct DataFileLoader;

impl DataFileLoader {
    /// Returns `(created, updated)`.
    pub async fn load(
        environment: &mut Environment,
        module: &str,
        file: &ModuleDataFile,
    ) -> Result<(usize, usize), LoaderError> {
        let records = if CsvDataReader::is_csv(&file.path) {
            CsvDataReader::read(&file.path, &file.content)?
        } else {
            DataFileParser::parse(&file.content)?.records
        };
        let mut counts = (0, 0);
        for record in &records {
            let created = Self::load_record(environment, module, record)
                .await
                .map_err(|error| LoaderError::Data {
                    file: format!("{module}/{}", file.path),
                    xml_id: record.xml_id.clone(),
                    reason: error.to_string(),
                })?;
            if created {
                counts.0 += 1
            } else {
                counts.1 += 1
            }
        }
        Ok(counts)
    }

    async fn load_record(
        environment: &mut Environment,
        module: &str,
        record: &DataRecord,
    ) -> Result<bool, LoaderError> {
        let registry = environment.registry().clone();
        let schema = registry.model(&record.model)?;
        let mut values = FieldValues::new();
        let mut translations: BTreeMap<&str, FieldValues> = BTreeMap::new();
        for data_field in &record.fields {
            let field = schema.field(&data_field.name)?;
            let value =
                DataValueConverter::convert(environment, field, &data_field.value, module).await?;
            match &data_field.language {
                None => values.insert(&data_field.name, value),
                Some(_) if !field.translate => {
                    return Err(ForjaError::Validation(format!(
                        "field `{}` is not translatable, it cannot have `lang`",
                        data_field.name
                    ))
                    .into());
                }
                Some(language) => translations
                    .entry(language.as_str())
                    .or_default()
                    .insert(&data_field.name, value),
            }
        }
        let identifier = ExternalIdentifier::parse(&record.xml_id, module)?;
        let (record_id, created) =
            match ExternalIdentifierStore::lookup(environment, &identifier).await? {
                Some((_, record_id)) => {
                    environment
                        .browse(&record.model, vec![record_id])
                        .write(environment, values)
                        .await?;
                    (record_id, false)
                }
                None => {
                    let created = environment.create(&record.model, vec![values]).await?;
                    let record_id = created.ids()[0];
                    ExternalIdentifierStore::register(
                        environment,
                        &identifier,
                        &record.model,
                        record_id,
                    )
                    .await?;
                    (record_id, true)
                }
            };
        Self::write_translations(environment, &record.model, record_id, translations).await?;
        Ok(created)
    }

    /// Writes each language's values with the environment switched to it.
    async fn write_translations(
        environment: &mut Environment,
        model: &str,
        record_id: i64,
        translations: BTreeMap<&str, FieldValues>,
    ) -> Result<(), LoaderError> {
        let original = environment.language().to_owned();
        for (language, values) in translations {
            environment.set_language(language);
            let written = environment
                .browse(model, vec![record_id])
                .write(environment, values)
                .await;
            environment.set_language(&original);
            written?;
        }
        Ok(())
    }
}
