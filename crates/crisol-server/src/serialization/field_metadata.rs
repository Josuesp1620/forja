use crisol_core::{FieldDefinition, FieldKind};
use crisol_orm::{FieldAccess, FieldAccessLevel, ModelSchema};
use serde_json::{Map, Value as Json, json};

use super::FieldLabels;

/// `GET /fields`: what the client needs to render and validate each field,
/// with labels in the user's language. Fields hidden to the user are left
/// out and read-only ones are marked so.
pub struct FieldMetadata;

impl FieldMetadata {
    pub fn describe(
        schema: &ModelSchema,
        labels: &FieldLabels,
        field_access: Option<&FieldAccess>,
    ) -> Json {
        let mut fields = Map::new();
        for field in schema.fields().iter().filter(|field| !field.sensitive) {
            let level = field_access.map_or(FieldAccessLevel::Editable, |access| {
                access.level(&field.name)
            });
            if level == FieldAccessLevel::Hidden {
                continue;
            }
            fields.insert(field.name.clone(), Self::field(field, labels, level));
        }
        Json::Object(fields)
    }

    fn field(field: &FieldDefinition, labels: &FieldLabels, level: FieldAccessLevel) -> Json {
        let mut description = json!({
            "type": field.kind.type_name(),
            "string": labels.string(field),
            "help": labels.help(field),
            "required": field.required,
            "readonly": field.readonly
                || ModelSchema::is_magic(&field.name)
                || level == FieldAccessLevel::ReadOnly,
        });
        let object = description.as_object_mut();
        match (&field.kind, object) {
            (FieldKind::Selection(options), Some(object)) => {
                let options: Vec<Json> = options
                    .iter()
                    .map(|option| {
                        json!([
                            option.value,
                            labels.option(field, &option.value, &option.label)
                        ])
                    })
                    .collect();
                object.insert("selection".into(), Json::Array(options));
            }
            (kind, Some(object)) => {
                if let Some(comodel) = kind.comodel() {
                    object.insert("relation".into(), Json::String(comodel.to_owned()));
                }
            }
            _ => {}
        }
        description
    }
}
