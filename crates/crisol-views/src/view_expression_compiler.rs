use crate::{ViewError, ViewExpressionParser, XmlElement, XmlNode};

/// Rewrites the Python expressions of an arch into JSON ASTs, so the web
/// client never parses Python.
pub struct ViewExpressionCompiler;

impl ViewExpressionCompiler {
    pub const EXPRESSION_ATTRIBUTES: [&'static str; 4] =
        ["invisible", "readonly", "required", "column_invisible"];

    pub fn compile_arch(arch: &XmlElement) -> Result<XmlElement, ViewError> {
        let mut compiled = arch.clone();
        Self::compile_element(&mut compiled)?;
        Ok(compiled)
    }

    fn compile_element(element: &mut XmlElement) -> Result<(), ViewError> {
        for attribute in element
            .attributes
            .iter_mut()
            .filter(|attribute| Self::EXPRESSION_ATTRIBUTES.contains(&attribute.name.as_str()))
        {
            attribute.value = ViewExpressionParser::parse(&attribute.value)?
                .to_json()
                .to_string();
        }
        element
            .children
            .iter_mut()
            .filter_map(XmlNode::as_element_mut)
            .try_for_each(Self::compile_element)
    }
}
