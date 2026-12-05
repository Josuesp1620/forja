use std::collections::BTreeMap;

use crisol_core::Value;

/// One group of a `read_group`: its value, how many records it has and the
/// sums of the requested numeric fields.
#[derive(Debug, Clone, PartialEq)]
pub struct GroupRow {
    pub value: Value,
    pub count: i64,
    pub sums: BTreeMap<String, Value>,
}
