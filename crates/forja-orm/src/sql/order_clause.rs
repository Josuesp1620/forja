use forja_core::ForjaError;

use super::{SqlIdentifier, SqlParameters, TranslatedText};
use crate::ModelSchema;

/// Compiles an Odoo-style order (`"date_order desc, id"`) into SQL, checking
/// every field. `id` is appended when missing so pagination is stable.
/// Translatable fields order by their text in the environment's language.
pub struct OrderClause<'a> {
    parameters: &'a mut SqlParameters,
    language: &'a str,
}

impl<'a> OrderClause<'a> {
    pub fn new(parameters: &'a mut SqlParameters, language: &'a str) -> Self {
        Self {
            parameters,
            language,
        }
    }

    pub fn compile(
        &mut self,
        schema: &ModelSchema,
        alias: &str,
        order: &str,
    ) -> Result<String, ForjaError> {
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
            let nulls = Self::nulls(words.next(), words.next(), term)?;
            has_id |= field_name == ModelSchema::ID;
            let mut column = SqlIdentifier::qualified(alias, field_name)?;
            if field.translate {
                column = TranslatedText::expression(&column, self.language, self.parameters);
            }
            terms.push(format!("{column} {direction}{nulls}"));
        }
        if !has_id {
            terms.push(format!(
                "{} ASC",
                SqlIdentifier::qualified(alias, ModelSchema::ID)?
            ));
        }
        Ok(terms.join(", "))
    }

    fn nulls(
        keyword: Option<&str>,
        position: Option<&str>,
        term: &str,
    ) -> Result<&'static str, ForjaError> {
        match (keyword, position) {
            (None, _) => Ok(""),
            (Some(keyword), Some(position)) if keyword.eq_ignore_ascii_case("nulls") => {
                match position.to_ascii_lowercase().as_str() {
                    "first" => Ok(" NULLS FIRST"),
                    "last" => Ok(" NULLS LAST"),
                    other => Err(ForjaError::InvalidDomain(format!(
                        "invalid nulls position `{other}`"
                    ))),
                }
            }
            _ => Err(ForjaError::InvalidDomain(format!(
                "invalid order term `{term}`"
            ))),
        }
    }
}
