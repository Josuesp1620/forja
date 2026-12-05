use crisol_core::typed::Many2one;
use crisol_macros::model;

/// `ir.ui.view`: XML views and the extensions other modules apply to them.
#[model(name = "ir.ui.view", description = "View", order = "priority, id")]
pub struct View {
    pub id: i64,
    #[field(string = "View name", help = "Descriptive name", required)]
    pub name: String,
    #[field(help = "Model the view displays", required, index)]
    pub model: String,
    #[field(
        string = "Inherited view",
        help = "View this one extends",
        on_delete = "cascade"
    )]
    pub inherit_id: Many2one<View>,
    #[field(help = "Lower applies first", default = 16)]
    pub priority: i64,
    #[field(
        string = "Arch Blob",
        help = "XML of the view or of the extension, translated term by term; \
                data files write it as `arch`",
        text,
        required,
        translate = "terms"
    )]
    pub arch_db: String,
}
