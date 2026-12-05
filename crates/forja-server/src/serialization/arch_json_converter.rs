use forja_loader::Translator;
use forja_views::{XmlElement, XmlNode};
use serde_json::{Map, Value as Json, json};

/// Turns a resolved arch into the JSON tree of the API, translating labels.
pub struct ArchJsonConverter;

impl ArchJsonConverter {
    pub const TRANSLATED_ATTRIBUTES: [&'static str; 4] =
        ["string", "placeholder", "help", "confirm"];

    pub fn convert(element: &XmlElement, translator: &Translator, language: &str) -> Json {
        let mut attributes = Map::new();
        for attribute in &element.attributes {
            let value = if Self::TRANSLATED_ATTRIBUTES.contains(&attribute.name.as_str()) {
                translator.translate(language, &attribute.value)
            } else {
                attribute.value.clone()
            };
            attributes.insert(attribute.name.clone(), Json::String(value));
        }
        let children: Vec<Json> = element
            .children
            .iter()
            .filter_map(|child| match child {
                XmlNode::Element(child) => Some(Self::convert(child, translator, language)),
                XmlNode::Text(text) if !text.trim().is_empty() => {
                    Some(json!({ "text": translator.translate(language, text.trim()) }))
                }
                XmlNode::Text(_) => None,
            })
            .collect();
        json!({ "tag": element.name, "attrs": attributes, "children": children })
    }
}
