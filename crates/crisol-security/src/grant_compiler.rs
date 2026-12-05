use crisol_core::{DomainParser, FieldKind, Value};
use crisol_orm::sql::{DomainCompiler, SqlFragment, SqlIdentifier, SqlParameters};
use crisol_orm::{AccessRule, Environment, ModelSchema};

use crate::{DomainPlaceholders, GrantRow, PermissionSubject, PredicateAlgebra, SecurityError};

/// Turns the pieces of a grant into record predicates: its scope, its
/// domain and its conditions.
pub struct GrantCompiler;

impl GrantCompiler {
    pub const SHARE_TABLE: &'static str = "crisol_share";
    pub const COMPANY_SCOPE: &'static str = "company";
    pub const OWN_SCOPE: &'static str = "own";
    pub const TEAM_SCOPE: &'static str = "team";
    pub const SHARED_SCOPE: &'static str = "shared";
    pub const RELATED_SCOPE: &'static str = "related";
    pub const RELATED_ALIAS: &'static str = "related_record";

    /// The records of every scope but `related`.
    pub fn scope(
        schema: &ModelSchema,
        grant: &GrantRow,
        subject: &PermissionSubject,
    ) -> Result<SqlFragment, SecurityError> {
        let alias = SqlFragment::ALIAS;
        let mut parameters = SqlParameters::new();
        let sql = match grant.scope.as_str() {
            Self::COMPANY_SCOPE => {
                if !schema.has_field(ModelSchema::COMPANY_ID) {
                    return Ok(SqlFragment::constant(true));
                }
                let column = SqlIdentifier::qualified(alias, ModelSchema::COMPANY_ID)?;
                let company = parameters
                    .push_value(&FieldKind::Integer, &Value::Integer(subject.company_id))?;
                format!("({column} IS NULL OR {column} = {company})")
            }
            Self::OWN_SCOPE => {
                let column = SqlIdentifier::qualified(alias, schema.owner_field())?;
                let user =
                    parameters.push_value(&FieldKind::Integer, &Value::Integer(subject.user_id))?;
                format!("{column} = {user}")
            }
            Self::TEAM_SCOPE => {
                let column = SqlIdentifier::qualified(alias, schema.owner_field())?;
                let users = parameters.push_ids(&subject.team_user_ids);
                format!("{column} = ANY({users})")
            }
            Self::SHARED_SCOPE => {
                let id = SqlIdentifier::qualified(alias, ModelSchema::ID)?;
                let model = parameters.push_text(&schema.name);
                let user =
                    parameters.push_value(&FieldKind::Integer, &Value::Integer(subject.user_id))?;
                let groups = parameters.push_ids(&subject.group_ids);
                let day = parameters.push_value(&FieldKind::Date, &Value::Date(subject.today))?;
                format!(
                    "{id} IN (SELECT s.\"res_id\" FROM {} s WHERE s.\"model\" = {model} \
                     AND (s.\"user_id\" = {user} OR s.\"group_id\" = ANY({groups})) \
                     AND (s.\"date_to\" IS NULL OR s.\"date_to\" >= {day}))",
                    SqlIdentifier::quote(Self::SHARE_TABLE)?
                )
            }
            _ => return Ok(SqlFragment::constant(true)),
        };
        Ok(SqlFragment::new(sql, parameters))
    }

    /// The records whose many2one `field` points to a record the parent
    /// rule lets through.
    pub fn related(
        schema: &ModelSchema,
        parent_schema: &ModelSchema,
        field: &str,
        parent_rule: &AccessRule,
    ) -> Result<SqlFragment, SecurityError> {
        if !parent_rule.allowed {
            return Ok(SqlFragment::constant(false));
        }
        let mut parameters = SqlParameters::new();
        let column = SqlIdentifier::qualified(SqlFragment::ALIAS, &schema.field(field)?.name)?;
        let sql = match parent_rule.record_predicate() {
            None => format!("{column} IS NOT NULL"),
            Some(predicate) => {
                let condition = parameters.append(predicate, Self::RELATED_ALIAS);
                format!(
                    "{column} IN (SELECT {}.\"id\" FROM {} {} WHERE COALESCE(({condition}), FALSE))",
                    Self::RELATED_ALIAS,
                    SqlIdentifier::quote(&parent_schema.table)?,
                    Self::RELATED_ALIAS
                )
            }
        };
        Ok(SqlFragment::new(sql, parameters))
    }

    /// A JSON domain of a grant or a condition, with its placeholders replaced.
    pub async fn domain(
        environment: &mut Environment,
        schema: &ModelSchema,
        text: Option<&str>,
        subject: &PermissionSubject,
    ) -> Result<SqlFragment, SecurityError> {
        let text = text.map(str::trim).unwrap_or_default();
        if text.is_empty() || text == "[]" {
            return Ok(SqlFragment::constant(true));
        }
        let json: serde_json::Value = serde_json::from_str(text).map_err(|error| {
            SecurityError::InvalidPermission(format!("invalid domain `{text}`: {error}"))
        })?;
        let json = DomainPlaceholders::substitute(&json, subject)?;
        let domain = DomainParser::parse(&json)?;
        let domain = environment.resolve_hierarchy(&schema.name, &domain).await?;
        let registry = environment.registry().clone();
        let mut parameters = SqlParameters::new();
        let sql = DomainCompiler::new(&registry, &mut parameters, &subject.language).compile(
            schema,
            SqlFragment::ALIAS,
            &domain,
        )?;
        Ok(SqlFragment::new(sql, parameters))
    }

    /// The comodel of the many2one a related scope follows.
    pub fn related_comodel<'a>(
        schema: &'a ModelSchema,
        grant: &GrantRow,
    ) -> Result<(&'a str, String), SecurityError> {
        let field_name = grant.related_field.as_deref().unwrap_or_default();
        let field = schema.field(field_name)?;
        match &field.kind {
            FieldKind::Many2one { comodel, .. } if field.has_column() => {
                Ok((comodel.as_str(), field_name.to_owned()))
            }
            _ => Err(SecurityError::InvalidPermission(format!(
                "permission `{}`: `{field_name}` is not a stored many2one of `{}`",
                grant.name, schema.name
            ))),
        }
    }

    /// The operation required on the parent record of a related scope:
    /// reading needs read, anything else needs write.
    pub fn parent_operation(operation: &str) -> &'static str {
        match operation {
            "read" | "export" | "print" => "read",
            _ => "write",
        }
    }

    /// Scope, domain and (deny, and when `strict` approval) conditions.
    pub fn grant_predicate(
        scope: SqlFragment,
        domain: SqlFragment,
        conditions: Vec<SqlFragment>,
    ) -> SqlFragment {
        let mut parts = vec![scope, domain];
        parts.extend(conditions);
        PredicateAlgebra::all(&parts)
    }
}
