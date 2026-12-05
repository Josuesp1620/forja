use crisol_core::typed::{Image, Many2many, Many2one};
use crisol_macros::model;

use super::{Company, Group, Partner};

/// `res.users`: people who log in. The password hash never leaves the server.
#[model(
    name = "res.users",
    description = "User",
    order = "name",
    unique = "login",
    owner = "id"
)]
pub struct User {
    pub id: i64,
    #[field(help = "Full name shown in the interface", required, index = "trigram")]
    pub name: String,
    #[field(help = "Used to log in", required)]
    pub login: String,
    #[field(
        string = "Password hash",
        help = "Argon2 hash of the password",
        sensitive,
        readonly
    )]
    pub password_hash: Option<String>,
    #[field(help = "Archived users cannot log in", default = true)]
    pub active: bool,
    #[field(string = "Language", help = "Interface language", default = "en_US")]
    pub lang: String,
    #[field(
        string = "Timezone",
        help = "Used to show dates and times",
        default = "UTC"
    )]
    pub tz: String,
    #[field(
        string = "Related contact",
        help = "Contact holding the user's address and email"
    )]
    pub partner_id: Many2one<Partner>,
    #[field(string = "Current company", help = "Company used by default", required)]
    pub company_id: Many2one<Company>,
    #[field(
        string = "Allowed companies",
        help = "Companies whose records the user may see",
        relation = "res_company_users_rel",
        column = "user_id",
        comodel_column = "company_id"
    )]
    pub company_ids: Many2many<Company>,
    #[field(
        string = "Groups",
        help = "Access groups of the user",
        relation = "res_groups_users_rel",
        column = "uid",
        comodel_column = "gid"
    )]
    pub group_ids: Many2many<Group>,
    #[field(string = "Image", related = "partner_id.image_1920")]
    pub image_1920: Option<Image>,
    #[field(string = "Image 1024", related = "partner_id.image_1024")]
    pub image_1024: Option<Image>,
    #[field(string = "Image 512", related = "partner_id.image_512")]
    pub image_512: Option<Image>,
    #[field(string = "Image 256", related = "partner_id.image_256")]
    pub image_256: Option<Image>,
    #[field(string = "Image 128", related = "partner_id.image_128")]
    pub image_128: Option<Image>,
}
