use forja_core::ForjaError;

use super::SqlIdentifier;
use crate::ModelSchema;

/// Compiles an Odoo-style order (`"date_order desc, id"`) into SQL, checking
/// every field. `id` is appended when missing so pagination is stable.
pub struct OrderClause;

impl OrderClause {
    pub fn compile(schema: &ModelSchema, alias: &str, order: &str) -> Result<String, ForjaError> {
        let mut terms = Vec::new();
        let mut has_id = false;
        for term in order
            .split(',')
            .map(str::trim)
            .filter(|term| !term.is_empty())
        {
            let mut words = term.split_whitespace();
            let field_name = words.next().unwrap_or_default();
            let field = schema.field(field_name)?;
            if !field.has_column() {
                return Err(ForjaError::InvalidDomain(format!(
                    "cannot order by `{field_name}`"
                )));
            }
            let direction = match words.next().map(str::to_ascii_lowercase).as_deref() {
                None | Some("asc") => "ASC",
                Some("desc") => "DESC",
                Some(other) => {
                    return Err(ForjaError::InvalidDomain(format!(
                        "invalid order direction `{other}`"
                    )));
                }
            };
            let nulls = match (words.next(), words.next()) {
                (None, _) => "",
                (Some(keyword), Some(position)) if keyword.eq_ignore_ascii_case("nulls") => {
                    match position.to_ascii_lowercase().as_str() {
                        "first" => " NULLS FIRST",
                        "last" => " NULLS LAST",
                        other => {
                            return Err(ForjaError::InvalidDomain(format!(
                                "invalid nulls position `{other}`"
                            )));
                        }
                    }
                }
                _ => {
                    return Err(ForjaError::InvalidDomain(format!(
                        "invalid order term `{term}`"
                    )));
                }
            };
            has_id |= field_name == ModelSchema::ID;
            terms.push(format!(
                "{} {direction}{nulls}",
                SqlIdentifier::qualified(alias, field_name)?
            ));
        }
        if !has_id {
            terms.push(format!(
                "{} ASC",
                SqlIdentifier::qualified(alias, ModelSchema::ID)?
            ));
        }
        Ok(terms.join(", "))
    }
}
