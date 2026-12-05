use crisol_core::typed::{Many2one, One2many};
use crisol_macros::model;

use super::{ReflectedModel, ReflectedSelection};

/// `ir.model.fields`: one record per field of every model, written at
/// every install and update; `field_description` and `help` are the
/// translatable label and tooltip the client shows.
#[model(
    name = "ir.model.fields",
    description = "Fields",
    order = "model, name",
    unique = "model, name",
    rec_name = "field_description"
)]
pub struct ReflectedField {
    pub id: i64,
    #[field(string = "Field Name", help = "Technical name, e.g. city", required)]
    pub name: String,
    #[field(string = "Model Name", help = "Technical name of the model", required)]
    pub model: String,
    #[field(
        string = "Model",
        help = "Model the field belongs to",
        required,
        on_delete = "cascade"
    )]
    pub model_id: Many2one<ReflectedModel>,
    #[field(
        string = "Field Label",
        help = "Label of the field",
        required,
        translate
    )]
    pub field_description: String,
    #[field(string = "Field Help", help = "Tooltip of the field", text, translate)]
    pub help: Option<String>,
    #[field(
        string = "Field Type",
        help = "char, many2one, selection, ...",
        required
    )]
    pub ttype: String,
    #[field(string = "Related Model", help = "Comodel of relational fields")]
    pub relation: Option<String>,
    #[field(string = "Required", help = "A value is mandatory", default = false)]
    pub required: bool,
    #[field(
        string = "Readonly",
        help = "The client cannot change it",
        default = false
    )]
    pub readonly: bool,
    #[field(
        string = "Translatable",
        help = "One value per language",
        default = false
    )]
    pub translate: bool,
    #[field(
        string = "Selection Options",
        help = "Options of selection fields",
        inverse = "field_id"
    )]
    pub selection_ids: One2many<ReflectedSelection>,
}
