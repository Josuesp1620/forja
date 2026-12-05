use crate::{DataField, DataValue, ViewError, XmlElement};

/// A `<record id model>` of a data file.
#[derive(Debug, Clone, PartialEq)]
pub struct DataRecord {
    pub xml_id: String,
    pub model: String,
    pub fields: Vec<DataField>,
}

impl DataRecord {
    pub fn from_element(element: &XmlElement) -> Result<Self, ViewError> {
        let xml_id = element.required_attribute("id")?.to_string();
        let fields = element
            .child_elements()
            .map(|child| match child.name.as_str() {
                "field" => DataField::from_element(child),
                other => Err(ViewError::InvalidDataFile(format!(
                    "record `{xml_id}`: unexpected element <{other}>"
                ))),
            })
            .collect::<Result<_, _>>()?;
        Ok(Self {
            model: element.required_attribute("model")?.to_string(),
            xml_id,
            fields,
        })
    }

    pub fn field(&self, name: &str) -> Option<&DataValue> {
        self.fields
            .iter()
            .find(|field| field.name == name)
            .map(|field| &field.value)
    }
}
