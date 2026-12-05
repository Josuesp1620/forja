use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::Company;

/// `ir.sequence`: numbering of documents (`F001-00042`). Numbers are taken
/// with a short row lock when a document is confirmed, never for drafts.
#[model(name = "ir.sequence", description = "Sequence", order = "code, id")]
pub struct Sequence {
    pub id: i64,
    #[field(help = "Name of the sequence", required)]
    pub name: String,
    #[field(help = "Code used by modules to find the sequence", required, index)]
    pub code: String,
    #[field(help = "Text before the number")]
    pub prefix: Option<String>,
    #[field(help = "Digits of the number, padded with zeros", default = 5)]
    pub padding: i64,
    #[field(
        string = "Next number",
        help = "Number the next document gets",
        default = 1
    )]
    pub number_next: i64,
    #[field(help = "Company using the sequence; empty means every company")]
    pub company_id: Many2one<Company>,
}
