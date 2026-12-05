use crisol_macros::model;

/// `ir.module.module`: modules installed in this database and their version.
#[model(
    name = "ir.module.module",
    description = "Module",
    order = "name",
    unique = "name"
)]
pub struct InstalledModule {
    pub id: i64,
    #[field(string = "Technical name", help = "Unique module name", required)]
    pub name: String,
    #[field(help = "Installed version")]
    pub version: Option<String>,
    #[field(help = "What the module does")]
    pub summary: Option<String>,
    #[field(
        string = "Status",
        help = "Installation status",
        selection = [("installed", "Installed"), ("to_upgrade", "To upgrade")],
        default = "installed"
    )]
    pub state: String,
}
