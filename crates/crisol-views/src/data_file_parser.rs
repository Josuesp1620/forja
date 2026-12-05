use crate::{DataFile, DataRecord, DeclaredModel, ViewError, XmlDocumentParser, XmlElement};

/// Reads a `<crisol>` (or Odoo `<odoo>`) data file of records and model declarations.
pub struct DataFileParser;

impl DataFileParser {
    const ROOT_ELEMENTS: [&'static str; 2] = ["crisol", "odoo"];
    const NOUPDATE_ATTRIBUTE: &'static str = "noupdate";
    const TRUE_VALUES: [&'static str; 3] = ["1", "True", "true"];

    pub fn parse(source: &str) -> Result<DataFile, ViewError> {
        let root = XmlDocumentParser::parse(source)?;
        if !Self::ROOT_ELEMENTS.contains(&root.name.as_str()) {
            return Err(ViewError::InvalidDataFile(format!(
                "the root element must be <crisol> or <odoo>, not <{}>",
                root.name
            )));
        }
        let mut data_file = DataFile::default();
        Self::collect(&root, Self::noupdate(&root, false), &mut data_file)?;
        Ok(data_file)
    }

    /// `noupdate="1"` on the root or a `<data>` element; inherited by nested `<data>`.
    fn noupdate(element: &XmlElement, inherited: bool) -> bool {
        element
            .attribute(Self::NOUPDATE_ATTRIBUTE)
            .map_or(inherited, |value| Self::TRUE_VALUES.contains(&value))
    }

    fn collect(
        container: &XmlElement,
        noupdate: bool,
        data_file: &mut DataFile,
    ) -> Result<(), ViewError> {
        for element in container.child_elements() {
            match element.name.as_str() {
                "record" => data_file
                    .records
                    .push(DataRecord::from_element(element, noupdate)?),
                "model" => data_file.models.push(DeclaredModel::from_element(element)?),
                "data" => Self::collect(element, Self::noupdate(element, noupdate), data_file)?,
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
