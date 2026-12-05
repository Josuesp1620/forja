use crate::{DataFile, DataRecord, DeclaredModel, ViewError, XmlDocumentParser, XmlElement};

/// Reads a `<forja>` (or Odoo `<odoo>`) data file of records and model declarations.
pub struct DataFileParser;

impl DataFileParser {
    const ROOT_ELEMENTS: [&'static str; 2] = ["forja", "odoo"];

    pub fn parse(source: &str) -> Result<DataFile, ViewError> {
        let root = XmlDocumentParser::parse(source)?;
        if !Self::ROOT_ELEMENTS.contains(&root.name.as_str()) {
            return Err(ViewError::InvalidDataFile(format!(
                "the root element must be <forja> or <odoo>, not <{}>",
                root.name
            )));
        }
        let mut data_file = DataFile::default();
        Self::collect(&root, &mut data_file)?;
        Ok(data_file)
    }

    fn collect(container: &XmlElement, data_file: &mut DataFile) -> Result<(), ViewError> {
        for element in container.child_elements() {
            match element.name.as_str() {
                "record" => data_file.records.push(DataRecord::from_element(element)?),
                "model" => data_file.models.push(DeclaredModel::from_element(element)?),
                "data" => Self::collect(element, data_file)?,
                other => {
                    return Err(ViewError::InvalidDataFile(format!(
                        "unsupported element <{other}>"
                    )));
                }
            }
        }
        Ok(())
    }
}
