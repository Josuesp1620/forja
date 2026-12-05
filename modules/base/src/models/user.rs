use chrono::{DateTime, Utc};
use crisol_core::typed::{Html, Many2many, Many2one, One2many};
use crisol_macros::model;

use super::{ApiKey, Company, Device, Group, Partner};

/// `res.users`: people who log in. Like Odoo, a user is a contact
/// (delegation to `res.partner`): name, email, language, timezone and
/// image live on the contact. The password hash never leaves the server.
#[model(
    name = "res.users",
    description = "User",
    order = "name, login",
    unique = "login",
    owner = "id",
    inherits = "res.partner:partner_id"
)]
pub struct User {
    pub id: i64,
    #[field(string = "Login", help = "Used to log into the system", required)]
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
    #[field(
        string = "Related Partner",
        help = "Partner-related data of the user",
        index
    )]
    pub partner_id: Many2one<Partner>,
    #[field(
        string = "Company",
        help = "The default company for this user.",
        required,
        default = company()
    )]
    pub company_id: Many2one<Company>,
    #[field(
        string = "Companies",
        help = "Companies whose records the user may see",
        relation = "res_company_users_rel",
        column = "user_id",
        comodel_column = "company_id"
    )]
    pub company_ids: Many2many<Company>,
    #[field(
        string = "Groups",
        help = "Groups explicitly assigned to the user",
        relation = "res_groups_users_rel",
        column = "uid",
        comodel_column = "gid"
    )]
    pub group_ids: Many2many<Group>,
    #[field(
        string = "Email Signature",
        help = "Signature added to the emails the user sends"
    )]
    pub signature: Option<Html>,
    #[field(
        string = "Latest Login",
        help = "When the user last logged in",
        readonly
    )]
    pub login_date: Option<DateTime<Utc>>,
    #[field(
        string = "User devices",
        help = "Browsers and apps the user is logged in with",
        inverse = "user_id"
    )]
    pub device_ids: One2many<Device>,
    #[field(
        string = "API Keys",
        help = "Keys the user's programs log in with",
        inverse = "user_id"
    )]
    pub api_key_ids: One2many<ApiKey>,
}
