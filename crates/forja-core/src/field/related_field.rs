/// Where a related field takes its value: a path of many2one fields ending
/// on a field of the last model (Odoo `related="partner_id.lang"`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RelatedField {
    /// Field names from the declaring model, e.g. `["partner_id", "lang"]`.
    /// The registry expands hops that are themselves related fields, so at
    /// runtime every hop but the last is a stored many2one.
    pub path: Vec<String>,
    /// Kept in a column of its own and refreshed when the source changes.
    pub stored: bool,
    /// The many2one link when the field comes from delegation inheritance.
    pub delegated_through: Option<String>,
}

impl RelatedField {
    pub fn new(path: &str) -> Self {
        Self {
            path: path.split('.').map(str::to_owned).collect(),
            stored: false,
            delegated_through: None,
        }
    }

    /// A parent field seen on a child model through `link` (`_inherits`).
    pub fn delegated(link: &str, field_name: &str) -> Self {
        Self {
            path: vec![link.to_owned(), field_name.to_owned()],
            stored: false,
            delegated_through: Some(link.to_owned()),
        }
    }

    /// The many2one followed first.
    pub fn link(&self) -> &str {
        self.path.first().map_or("", String::as_str)
    }

    /// Where a write goes: the link and the field of the linked record. Only
    /// delegated fields and single-hop paths are writable.
    pub fn write_target(&self, field_name: &str) -> Option<(&str, String)> {
        match (&self.delegated_through, self.path.as_slice()) {
            (Some(link), _) => Some((link, field_name.to_owned())),
            (None, [link, target]) => Some((link, target.clone())),
            _ => None,
        }
    }
}
