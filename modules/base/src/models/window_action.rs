use crisol_core::typed::Html;
use crisol_macros::model;

/// `ir.actions.act_window`: opens a model in the web client.
#[model(
    name = "ir.actions.act_window",
    description = "Window action",
    order = "name"
)]
pub struct WindowAction {
    pub id: i64,
    #[field(
        string = "Action name",
        help = "Title shown in breadcrumbs",
        required,
        translate
    )]
    pub name: String,
    #[field(
        string = "Action Description",
        help = "Optional help text for the users with a description of the target view, \
                such as its usage and purpose",
        translate
    )]
    pub help: Option<Html>,
    #[field(string = "Model", help = "Model the action opens", required)]
    pub res_model: String,
    #[field(
        string = "View modes",
        help = "Comma separated: kanban,list,form",
        default = "list,form"
    )]
    pub view_mode: String,
    #[field(
        string = "Domain",
        help = "JSON domain filtering the records",
        text,
        default = "[]"
    )]
    pub domain: String,
    #[field(
        string = "Context",
        help = "JSON context with defaults",
        text,
        default = "{}"
    )]
    pub context: String,
}
