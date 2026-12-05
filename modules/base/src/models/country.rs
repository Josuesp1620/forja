use forja_core::typed::Many2one;
use forja_macros::model;

use super::Currency;

/// `res.country`: countries with their ISO code.
#[model(
    name = "res.country",
    description = "Country",
    order = "name",
    unique = "code"
)]
pub struct Country {
    pub id: i64,
    #[field(string = "Country", help = "Country name", required)]
    pub name: String,
    #[field(help = "ISO 3166 two letter code", required)]
    pub code: String,
    #[field(help = "Main currency of the country")]
    pub currency_id: Many2one<Currency>,
}
