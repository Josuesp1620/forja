use crisol_core::FieldValues;
use crisol_core::typed::{Many2one, One2many};
use crisol_macros::{methods, model};
use crisol_orm::{Environment, OrmError, RecordSet};

use super::{Company, Country};

/// `res.partner`: any person or organization we deal with.
#[model(name = "res.partner", description = "Contact", order = "name")]
pub struct Partner {
    pub id: i64,
    #[field(
        help = "Name of the person or organization",
        required,
        index = "trigram"
    )]
    pub name: String,
    #[field(
        string = "Is a company",
        help = "Organization rather than a person",
        default = false
    )]
    pub is_company: bool,
    #[field(help = "Archived contacts are hidden", default = true)]
    pub active: bool,
    #[field(
        string = "Related company",
        help = "Organization this contact works for",
        on_delete = "cascade"
    )]
    pub parent_id: Many2one<Partner>,
    #[field(
        string = "Contacts",
        help = "People of this organization",
        inverse = "parent_id"
    )]
    pub child_ids: One2many<Partner>,
    #[field(string = "Tax ID", help = "Tax identification number", index)]
    pub vat: Option<String>,
    #[field(help = "Main email address")]
    pub email: Option<String>,
    #[field(help = "Main phone number")]
    pub phone: Option<String>,
    #[field(help = "Street of the main address")]
    pub street: Option<String>,
    #[field(help = "City of the main address")]
    pub city: Option<String>,
    #[field(string = "Country", help = "Country of the main address")]
    pub country_id: Many2one<Country>,
    #[field(help = "Company that owns the contact; empty means shared by all companies")]
    pub company_id: Many2one<Company>,
}

#[methods]
impl Partner {
    /// Archive the contacts
    #[api(write)]
    async fn archive(
        environment: &mut Environment,
        records: RecordSet,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, OrmError> {
        let _ = arguments;
        records
            .write(environment, FieldValues::new().with("active", false))
            .await?;
        Ok(serde_json::Value::from(records.len()))
    }
}
