use crisol_macros::model;

/// `ir.module.category`: the applications privileges are grouped by in the
/// user form (Sales, Contacts, Administration).
#[model(
    name = "ir.module.category",
    description = "Application",
    order = "sequence, name"
)]
pub struct ModuleCategory {
    pub id: i64,
    #[field(string = "Name", help = "Name of the application", required, translate)]
    pub name: String,
    #[field(string = "Sequence", help = "Order in the user form", default = 10)]
    pub sequence: i64,
    #[field(
        string = "Description",
        help = "What the application covers",
        text,
        translate
    )]
    pub description: Option<String>,
}
