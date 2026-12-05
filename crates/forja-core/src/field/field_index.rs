/// How a column is indexed. `Trigram` (GIN with pg_trgm) makes `ilike '%text%'`
/// searches fast, like Odoo's `index='trigram'`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldIndex {
    None,
    Btree,
    Trigram,
}
