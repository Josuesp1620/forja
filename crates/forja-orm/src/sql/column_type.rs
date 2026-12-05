use forja_core::FieldKind;

/// PostgreSQL column type of a field.
pub struct ColumnType;

impl ColumnType {
    pub fn of(kind: &FieldKind) -> Option<&'static str> {
        Some(match kind {
            FieldKind::Char | FieldKind::Selection(_) => "character varying",
            FieldKind::Binary | FieldKind::Image { .. } => "character varying",
            FieldKind::Text | FieldKind::Html => "text",
            FieldKind::Boolean => "boolean",
            FieldKind::Integer | FieldKind::Many2one { .. } => "bigint",
            FieldKind::Float => "double precision",
            FieldKind::Monetary => "numeric",
            FieldKind::Date => "date",
            FieldKind::DateTime => "timestamp with time zone",
            FieldKind::Json | FieldKind::Properties => "jsonb",
            FieldKind::One2many { .. } | FieldKind::Many2many { .. } => return None,
        })
    }
}
