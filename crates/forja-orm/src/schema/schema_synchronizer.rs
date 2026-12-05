use std::collections::HashSet;

use forja_core::{FieldDefinition, FieldIndex, FieldKind};
use sqlx::Row;

use super::SchemaReport;
use crate::sql::{ColumnType, SqlIdentifier, SqlStatement};
use crate::{Environment, ModelSchema, OrmError};

/// Brings the database in line with the registry. It only adds tables,
/// columns, foreign keys and indexes; it never drops or rewrites anything.
/// Destructive changes go in explicit, versioned module migrations.
pub struct SchemaSynchronizer;

impl SchemaSynchronizer {
    /// Needs a role allowed to create extensions, or pg_trgm installed beforehand.
    pub const TRIGRAM_EXTENSION_SQL: &'static str = "CREATE EXTENSION IF NOT EXISTS pg_trgm";

    pub async fn synchronize(environment: &mut Environment) -> Result<SchemaReport, OrmError> {
        let registry = environment.registry().clone();
        let mut columns = Self::existing_columns(environment).await?;
        let constraints = Self::existing_foreign_keys(environment).await?;
        let mut report = SchemaReport::default();
        for schema in registry.models() {
            let table = SqlIdentifier::quote(&schema.table)?;
            let is_new = !columns
                .iter()
                .any(|(existing, _)| existing == &schema.table);
            if is_new {
                environment
                    .execute(SqlStatement::without_parameters(Self::create_table_sql(
                        &table,
                    )))
                    .await?;
                for magic in [
                    ModelSchema::ID,
                    ModelSchema::CREATE_DATE,
                    ModelSchema::WRITE_DATE,
                    ModelSchema::CREATE_UID,
                    ModelSchema::WRITE_UID,
                ] {
                    columns.insert((schema.table.clone(), magic.to_owned()));
                }
                report.tables_created.push(schema.table.clone());
            }
            for field in schema.column_fields() {
                if columns.contains(&(schema.table.clone(), field.name.clone())) {
                    continue;
                }
                environment
                    .execute(SqlStatement::without_parameters(Self::add_column_sql(
                        &table, field, is_new,
                    )?))
                    .await?;
                columns.insert((schema.table.clone(), field.name.clone()));
                report
                    .columns_added
                    .push(format!("{}.{}", schema.table, field.name));
            }
        }
        let mut trigram_ready = false;
        for schema in registry.models() {
            for field in schema.fields() {
                match &field.kind {
                    FieldKind::Many2one { comodel, on_delete } => {
                        let name = Self::constraint_name(&schema.table, &field.name, "fkey");
                        if !constraints.contains(&name) {
                            let target = registry.model(comodel)?;
                            let sql = format!(
                                "ALTER TABLE {} ADD CONSTRAINT {} FOREIGN KEY ({}) REFERENCES {} (\"id\") ON DELETE {}",
                                SqlIdentifier::quote(&schema.table)?,
                                SqlIdentifier::quote(&name)?,
                                SqlIdentifier::quote(&field.name)?,
                                SqlIdentifier::quote(&target.table)?,
                                on_delete.sql()
                            );
                            environment
                                .execute(SqlStatement::without_parameters(sql))
                                .await?;
                            report.foreign_keys_added += 1;
                        }
                    }
                    FieldKind::Many2many {
                        comodel,
                        relation,
                        column,
                        comodel_column,
                    } => {
                        let target = registry.model(comodel)?;
                        environment
                            .execute(SqlStatement::without_parameters(Self::relation_table_sql(
                                schema,
                                target,
                                relation,
                                column,
                                comodel_column,
                            )?))
                            .await?;
                        environment
                            .execute(SqlStatement::without_parameters(Self::index_sql(
                                relation,
                                comodel_column,
                            )?))
                            .await?;
                        report.indexes_ensured += 1;
                    }
                    _ => {}
                }
                if field.has_column() && field.index != FieldIndex::None {
                    if field.index == FieldIndex::Trigram && !trigram_ready {
                        let sql = Self::TRIGRAM_EXTENSION_SQL.to_owned();
                        environment
                            .execute(SqlStatement::without_parameters(sql))
                            .await?;
                        trigram_ready = true;
                    }
                    let sql = Self::field_index_sql(&schema.table, field)?;
                    environment
                        .execute(SqlStatement::without_parameters(sql))
                        .await?;
                    report.indexes_ensured += 1;
                }
            }
        }
        for schema in registry.models() {
            for columns in &schema.unique_constraints {
                let sql = Self::unique_index_sql(&schema.table, columns)?;
                environment
                    .execute(SqlStatement::without_parameters(sql))
                    .await?;
                report.indexes_ensured += 1;
            }
        }
        Ok(report)
    }

    fn create_table_sql(table: &str) -> String {
        format!(
            "CREATE TABLE {table} (\
             \"id\" bigint GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY, \
             \"create_date\" timestamp with time zone NOT NULL DEFAULT now(), \
             \"write_date\" timestamp with time zone NOT NULL DEFAULT now(), \
             \"create_uid\" bigint, \
             \"write_uid\" bigint)"
        )
    }

    /// NOT NULL is only set on new tables: existing rows may lack a value.
    fn add_column_sql(
        table: &str,
        field: &FieldDefinition,
        is_new_table: bool,
    ) -> Result<String, OrmError> {
        let column_type = ColumnType::of(&field.kind).unwrap_or("text");
        let not_null = if is_new_table && field.required && !field.is_computed() {
            " NOT NULL"
        } else {
            ""
        };
        Ok(format!(
            "ALTER TABLE {table} ADD COLUMN {} {column_type}{not_null}",
            SqlIdentifier::quote(&field.name)?
        ))
    }

    fn relation_table_sql(
        schema: &ModelSchema,
        target: &ModelSchema,
        relation: &str,
        column: &str,
        comodel_column: &str,
    ) -> Result<String, OrmError> {
        let column = SqlIdentifier::quote(column)?;
        let comodel_column = SqlIdentifier::quote(comodel_column)?;
        Ok(format!(
            "CREATE TABLE IF NOT EXISTS {} (\
             {column} bigint NOT NULL REFERENCES {} (\"id\") ON DELETE CASCADE, \
             {comodel_column} bigint NOT NULL REFERENCES {} (\"id\") ON DELETE CASCADE, \
             PRIMARY KEY ({column}, {comodel_column}))",
            SqlIdentifier::quote(relation)?,
            SqlIdentifier::quote(&schema.table)?,
            SqlIdentifier::quote(&target.table)?
        ))
    }

    fn field_index_sql(table: &str, field: &FieldDefinition) -> Result<String, OrmError> {
        if field.index != FieldIndex::Trigram {
            return Self::index_sql(table, &field.name);
        }
        Ok(format!(
            "CREATE INDEX IF NOT EXISTS {} ON {} USING gin ({} gin_trgm_ops)",
            SqlIdentifier::quote(&Self::constraint_name(table, &field.name, "trigram"))?,
            SqlIdentifier::quote(table)?,
            SqlIdentifier::quote(&field.name)?
        ))
    }

    fn unique_index_sql(table: &str, columns: &[String]) -> Result<String, OrmError> {
        let quoted = columns
            .iter()
            .map(|column| SqlIdentifier::quote(column))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(format!(
            "CREATE UNIQUE INDEX IF NOT EXISTS {} ON {} ({})",
            SqlIdentifier::quote(&Self::constraint_name(table, &columns.join("_"), "unique"))?,
            SqlIdentifier::quote(table)?,
            quoted.join(", ")
        ))
    }

    fn index_sql(table: &str, column: &str) -> Result<String, OrmError> {
        Ok(format!(
            "CREATE INDEX IF NOT EXISTS {} ON {} ({})",
            SqlIdentifier::quote(&Self::constraint_name(table, column, "index"))?,
            SqlIdentifier::quote(table)?,
            SqlIdentifier::quote(column)?
        ))
    }

    /// Deterministic name within PostgreSQL's 63 byte limit.
    fn constraint_name(table: &str, column: &str, suffix: &str) -> String {
        let name = format!("{table}__{column}_{suffix}");
        if name.len() <= SqlIdentifier::MAX_LENGTH {
            return name;
        }
        let checksum = name.bytes().fold(0u32, |hash, byte| {
            hash.wrapping_mul(31).wrapping_add(u32::from(byte))
        });
        format!("{}_{checksum:08x}", &name[..SqlIdentifier::MAX_LENGTH - 9])
    }

    async fn existing_columns(
        environment: &mut Environment,
    ) -> Result<HashSet<(String, String)>, OrmError> {
        let rows = environment
            .fetch_all(SqlStatement::without_parameters(
                "SELECT table_name::text, column_name::text FROM information_schema.columns WHERE table_schema = current_schema()".to_owned(),
            ))
            .await?;
        rows.iter()
            .map(|row| Ok((row.try_get::<String, _>(0)?, row.try_get::<String, _>(1)?)))
            .collect()
    }

    async fn existing_foreign_keys(
        environment: &mut Environment,
    ) -> Result<HashSet<String>, OrmError> {
        let rows = environment
            .fetch_all(SqlStatement::without_parameters(
                "SELECT conname::text FROM pg_constraint WHERE contype = 'f' AND connamespace = current_schema()::regnamespace".to_owned(),
            ))
            .await?;
        rows.iter()
            .map(|row| Ok(row.try_get::<String, _>(0)?))
            .collect()
    }
}
