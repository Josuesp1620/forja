use std::collections::BTreeSet;

use forja_core::FieldKind;
use forja_orm::{Module, Registry};
use forja_views::{DataFileParser, DataValue, XmlElement, XmlNode};

use crate::{CsvDataReader, LoaderError};

/// Collects the translatable texts of a module into a `.pot` template: field
/// labels, help and options of its models, menu and action names, and view texts.
pub struct TranslationExporter;

impl TranslationExporter {
    pub const NAMED_MODELS: [&'static str; 2] = ["ir.ui.menu", "ir.actions.act_window"];
    pub const VIEW_ATTRIBUTES: [&'static str; 4] = ["string", "placeholder", "help", "confirm"];

    pub fn export(registry: &Registry, module: &dyn Module) -> Result<String, LoaderError> {
        let name = module.manifest().name;
        let mut terms = BTreeSet::new();
        for schema in registry
            .models()
            .filter(|schema| schema.modules.contains(&name))
        {
            terms.insert(schema.description.clone());
            for field in schema.fields() {
                terms.insert(field.string.clone());
                terms.insert(field.help.clone());
                if let FieldKind::Selection(options) = &field.kind {
                    terms.extend(options.iter().map(|option| option.label.clone()));
                }
            }
        }
        for file in module
            .data_files()
            .iter()
            .filter(|file| !CsvDataReader::is_csv(&file.path))
        {
            for record in DataFileParser::parse(&file.content)?.records {
                for field in &record.fields {
                    match (&field.value, field.name.as_str()) {
                        (DataValue::Text(text), "name")
                            if Self::NAMED_MODELS.contains(&record.model.as_str()) =>
                        {
                            terms.insert(text.clone());
                        }
                        (DataValue::Xml(arch), _) => Self::collect_view(arch, &mut terms),
                        _ => {}
                    }
                }
            }
        }
        terms.retain(|term| !term.trim().is_empty());
        Ok(Self::render(&name, &terms))
    }

    fn collect_view(element: &XmlElement, terms: &mut BTreeSet<String>) {
        for attribute in &element.attributes {
            if Self::VIEW_ATTRIBUTES.contains(&attribute.name.as_str()) {
                terms.insert(attribute.value.clone());
            }
        }
        for child in &element.children {
            match child {
                XmlNode::Element(child) => Self::collect_view(child, terms),
                XmlNode::Text(text) => {
                    terms.insert(text.trim().to_owned());
                }
            }
        }
    }

    fn render(module: &str, terms: &BTreeSet<String>) -> String {
        let mut template = format!(
            "# Translation template of the `{module}` module.\nmsgid \"\"\nmsgstr \"\"\n\"Content-Type: text/plain; charset=UTF-8\\n\"\n"
        );
        for term in terms {
            template.push_str(&format!(
                "\nmsgid \"{}\"\nmsgstr \"\"\n",
                Self::escape(term)
            ));
        }
        template
    }

    fn escape(text: &str) -> String {
        text.replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
    }
}
