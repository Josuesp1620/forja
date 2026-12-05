use forja_core::typed::Many2one;
use forja_macros::model;

use super::{Country, Currency};

/// `res.company`: a legal entity using the database.
#[model(name = "res.company", description = "Company", order = "name")]
pub struct Company {
    pub id: i64,
    #[field(string = "Company name", help = "Legal name of the company", required)]
    pub name: String,
    #[field(string = "Tax ID", help = "Tax identification number (RUC in Peru)")]
    pub vat: Option<String>,
    #[field(string = "Parent company", help = "Holding company, if any")]
    pub parent_id: Many2one<Company>,
    #[field(string = "Currency", help = "Currency of the accounting")]
    pub currency_id: Many2one<Currency>,
    #[field(string = "Country", help = "Country of the company")]
    pub country_id: Many2one<Country>,
}
