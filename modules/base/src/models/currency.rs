use crisol_core::typed::One2many;
use crisol_macros::model;
use rust_decimal::Decimal;

use super::CurrencyRate;

/// `res.currency`: ISO 4217 currencies, how amounts in them are rounded and
/// written, and their exchange rates.
#[model(
    name = "res.currency",
    description = "Currency",
    order = "active desc, name",
    unique = "name"
)]
pub struct Currency {
    pub id: i64,
    #[field(string = "Code", help = "ISO 4217 code, e.g. USD", required)]
    pub name: String,
    #[field(
        string = "Name",
        help = "Full name of the currency, e.g. US Dollar",
        translate
    )]
    pub full_name: Option<String>,
    #[field(help = "Symbol shown next to amounts", required)]
    pub symbol: String,
    #[field(
        string = "Symbol Position",
        help = "Whether the symbol goes before or after the amount",
        selection = [("after", "After Amount"), ("before", "Before Amount")],
        default = "after"
    )]
    pub position: String,
    #[field(string = "Rounding", help = "Smallest unit, e.g. 0.01")]
    pub rounding: Decimal,
    #[field(
        string = "Decimal places",
        help = "Digits shown after the decimal point",
        default = 2
    )]
    pub decimal_places: i64,
    #[field(
        string = "Currency numeric code",
        help = "ISO 4217 numeric code, e.g. 840"
    )]
    pub iso_numeric: Option<i64>,
    #[field(
        string = "Currency Unit",
        help = "Name of the unit, used to write amounts in words",
        translate
    )]
    pub currency_unit_label: Option<String>,
    #[field(
        string = "Currency Subunit",
        help = "Name of the hundredth part, used to write amounts in words",
        translate
    )]
    pub currency_subunit_label: Option<String>,
    #[field(help = "Inactive currencies are hidden", default = true)]
    pub active: bool,
    #[field(
        string = "Rates",
        help = "Exchange rates by date and company",
        inverse = "currency_id"
    )]
    pub rate_ids: One2many<CurrencyRate>,
}
