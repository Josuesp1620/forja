use super::{OnDelete, SelectionOption};

/// The type of a field and, for relations, what it points to.
#[derive(Debug, Clone, PartialEq)]
pub enum FieldKind {
    Char,
    Text,
    Boolean,
    Integer,
    Float,
    /// Exact decimal for money and quantities, stored as `numeric`.
    Monetary,
    Date,
    DateTime,
    Selection(Vec<SelectionOption>),
    Many2one {
        comodel: String,
        on_delete: OnDelete,
    },
    One2many {
        comodel: String,
        inverse: String,
    },
    Many2many {
        comodel: String,
        relation: String,
        column: String,
        comodel_column: String,
    },
    Json,
    /// Rich text, stored as `text` and sanitized against an allow-list on write.
    Html,
    /// File content kept in the attachment store and linked to the record
    /// by an `ir.attachment` row (`res_field`), as in Odoo: no column.
    Binary,
    /// A binary that must be an image no larger than `max_bytes`, scaled down
    /// to fit `max_width` × `max_height` pixels when written (0: no limit).
    Image {
        max_bytes: u64,
        max_width: u32,
        max_height: u32,
    },
    /// A JSON object of free-form properties (`jsonb`), e.g. Odoo's property fields.
    Properties,
}

impl FieldKind {
    /// Whether the field owns a column in the model's table: relations to
    /// many records live in other tables and binary content in `ir.attachment`.
    pub fn has_column(&self) -> bool {
        !matches!(
            self,
            FieldKind::One2many { .. }
                | FieldKind::Many2many { .. }
                | FieldKind::Binary
                | FieldKind::Image { .. }
        )
    }

    pub fn comodel(&self) -> Option<&str> {
        match self {
            FieldKind::Many2one { comodel, .. }
            | FieldKind::One2many { comodel, .. }
            | FieldKind::Many2many { comodel, .. } => Some(comodel),
            _ => None,
        }
    }

    pub fn is_relational(&self) -> bool {
        self.comodel().is_some()
    }

    /// Whether values are references to content in the attachment store.
    pub fn is_binary(&self) -> bool {
        matches!(self, FieldKind::Binary | FieldKind::Image { .. })
    }

    pub fn is_textual(&self) -> bool {
        matches!(
            self,
            FieldKind::Char | FieldKind::Text | FieldKind::Html | FieldKind::Selection(_)
        )
    }

    /// Short type name, as written in XML data files and shown by `crisol inspect`.
    pub fn type_name(&self) -> &'static str {
        match self {
            FieldKind::Char => "char",
            FieldKind::Text => "text",
            FieldKind::Boolean => "boolean",
            FieldKind::Integer => "integer",
            FieldKind::Float => "float",
            FieldKind::Monetary => "monetary",
            FieldKind::Date => "date",
            FieldKind::DateTime => "datetime",
            FieldKind::Selection(_) => "selection",
            FieldKind::Many2one { .. } => "many2one",
            FieldKind::One2many { .. } => "one2many",
            FieldKind::Many2many { .. } => "many2many",
            FieldKind::Json => "json",
            FieldKind::Html => "html",
            FieldKind::Binary => "binary",
            FieldKind::Image { .. } => "image",
            FieldKind::Properties => "properties",
        }
    }
}
