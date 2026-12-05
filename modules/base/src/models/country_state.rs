use crisol_core::typed::Many2one;
use crisol_macros::model;

use super::Country;

/// `res.country.state`: first-level subdivisions of a country (ISO 3166-2),
/// such as states, departments, regions or provinces.
#[model(
    name = "res.country.state",
    description = "Country state",
    order = "country_id, code",
    unique = "country_id, code"
)]
pub struct CountryState {
    pub id: i64,
    #[field(
        string = "Country",
        help = "Country the state belongs to",
        required,
        on_delete = "cascade"
    )]
    pub country_id: Many2one<Country>,
    #[field(
        string = "State Name",
        help = "Administrative divisions of a country. E.g. Fed. State, Department, Canton",
        required,
        translate
    )]
    pub name: String,
    #[field(
        string = "State Code",
        help = "ISO 3166-2 code without the country prefix, e.g. CA",
        required
    )]
    pub code: String,
}
