use quick_xml::escape::{escape, partial_escape};

use crate::{XmlElement, XmlNode};

/// Serializes an [`XmlElement`] tree as compact, deterministic XML.
pub struct XmlDocumentWriter;

impl XmlDocumentWriter {
    pub fn write(element: &XmlElement) -> String {
        let mut output = String::new();
        Self::write_element(element, &mut output);
        output
    }

    fn write_element(element: &XmlElement, output: &mut String) {
        output.push('<');
        output.push_str(&element.name);
        for attribute in &element.attributes {
            output.push(' ');
            output.push_str(&attribute.name);
            output.push_str("=\"");
            output.push_str(&escape(attribute.value.as_str()));
            output.push('"');
        }
        if element.children.is_empty() {
            output.push_str("/>");
            return;
        }
        output.push('>');
        for child in &element.children {
            match child {
                XmlNode::Element(child) => Self::write_element(child, output),
                XmlNode::Text(text) => output.push_str(&partial_escape(text.as_str())),
            }
        }
        output.push_str("</");
        output.push_str(&element.name);
        output.push('>');
    }
}
