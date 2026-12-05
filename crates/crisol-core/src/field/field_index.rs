/// How a column is indexed. `Trigram` (GIN with pg_trgm) makes `ilike '%text%'`
/// searches fast, like Odoo's `index='trigram'`; `Prefix` serves `LIKE 'prefix%'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldIndex {
    None,
    Btree,
    Trigram,
    /// Btree with `text_pattern_ops`, for prefix searches (`LIKE 'abc%'`).
    Prefix,
}
