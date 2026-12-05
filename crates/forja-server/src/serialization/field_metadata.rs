use forja_core::{FieldDefinition, FieldKind};
use forja_loader::Translator;
use forja_orm::ModelSchema;
use serde_json::{Map, Value as Json, json};

/// `GET /fields`: what the client needs to render and validate each field.
pub struct FieldMetadata;

impl FieldMetadata {
    pub fn describe(schema: &ModelSchema, translator: &Translator, language: &str) -> Json {
        let mut fields = Map::new();
        for field in schema.fields().iter().filter(|field| !field.sensitive) {
            fields.insert(field.name.clone(), Self::field(field, translator, language));
        }
        Json::Object(fields)
    }

    fn field(field: &FieldDefinition, translator: &Translator, language: &str) -> Json {
        let mut description = json!({
            "type": field.kind.type_name(),
            "string": translator.translate(language, &field.string),
            "help": translator.translate(language, &field.help),
            "required": field.required,
            "readonly": field.readonly || ModelSchema::is_magic(&field.name),
        });
        let object = description.as_object_mut();
        match (&field.kind, object) {
            (FieldKind::Selection(options), Some(object)) => {
                let options: Vec<Json> = options
                    .iter()
                    .map(|option| {
                        json!([option.value, translator.translate(language, &option.label)])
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
