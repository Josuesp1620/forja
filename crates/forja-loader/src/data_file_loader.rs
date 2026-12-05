use forja_core::FieldValues;
use forja_orm::{Environment, ModuleDataFile};
use forja_views::{DataFileParser, DataRecord};

use crate::{
    CsvDataReader, DataValueConverter, ExternalIdentifier, ExternalIdentifierStore, LoaderError,
};

/// Loads the `<record>` elements of a data file: creates each record the
/// first time and updates it afterwards, found by its external identifier.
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
        for data_field in &record.fields {
            let field = schema.field(&data_field.name)?;
            let value =
                DataValueConverter::convert(environment, field, &data_field.value, module).await?;
            values.insert(&data_field.name, value);
        }
        let identifier = ExternalIdentifier::parse(&record.xml_id, module)?;
        match ExternalIdentifierStore::lookup(environment, &identifier).await? {
            Some((_, record_id)) => {
                environment
                    .browse(&record.model, vec![record_id])
                    .write(environment, values)
                    .await?;
                Ok(false)
            }
            None => {
                let created = environment.create(&record.model, vec![values]).await?;
                ExternalIdentifierStore::register(
                    environment,
                    &identifier,
                    &record.model,
                    created.ids()[0],
                )
                .await?;
                Ok(true)
            }
        }
    }
}
