use crate::{ViewError, ViewExpression, ViewExpressionParser, XmlElement, XmlNode};

/// Rewrites the Python expressions of an arch into JSON ASTs, so the web
/// client never parses Python: the modifiers of every element and the
/// `context` dict of buttons (dropped when it is not a dict of expressions
/// the client can evaluate).
pub struct ViewExpressionCompiler;

impl ViewExpressionCompiler {
    pub const EXPRESSION_ATTRIBUTES: [&'static str; 4] =
        ["invisible", "readonly", "required", "column_invisible"];
    pub const BUTTON: &'static str = "button";
    pub const CONTEXT: &'static str = "context";

    pub fn compile_arch(arch: &XmlElement) -> Result<XmlElement, ViewError> {
        let mut compiled = arch.clone();
        Self::compile_element(&mut compiled)?;
        Ok(compiled)
    }

    fn compile_button_context(element: &mut XmlElement) {
        element.attributes.retain_mut(|attribute| {
            if attribute.name != Self::CONTEXT {
                return true;
            }
            match ViewExpressionParser::parse(&attribute.value) {
                Ok(dict @ ViewExpression::Dict(_)) => {
                    attribute.value = dict.to_json().to_string();
                    true
                }
                _ => false,
            }
        });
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
        if element.name == Self::BUTTON {
            Self::compile_button_context(element);
        }
        element
            .children
            .iter_mut()
            .filter_map(XmlNode::as_element_mut)
            .try_for_each(Self::compile_element)
    }
}
