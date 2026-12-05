use crisol_core::typed::{Image, Many2one};
use crisol_macros::model;

use super::{Country, Currency};

/// `res.company`: a legal entity using the database.
#[model(name = "res.company", description = "Company", order = "name")]
pub struct Company {
    pub id: i64,
    #[field(string = "Company name", help = "Legal name of the company", required)]
    pub name: String,
    #[field(string = "Tax ID", help = "Tax identification number")]
    pub vat: Option<String>,
    #[field(string = "Parent company", help = "Holding company, if any")]
    pub parent_id: Many2one<Company>,
    #[field(string = "Currency", help = "Currency of the accounting")]
    pub currency_id: Many2one<Currency>,
    #[field(string = "Country", help = "Country of the company")]
    pub country_id: Many2one<Country>,
    #[field(
        string = "Company Logo",
        help = "Logo of the company, scaled to 1920 pixels at most",
        max_width = 1920,
        max_height = 1920
    )]
    pub logo: Option<Image>,
    #[field(string = "Logo Web", related = "logo", store, max_width = 180)]
    pub logo_web: Option<Image>,
}
