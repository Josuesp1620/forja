use forja_macros::model;
use rust_decimal::Decimal;

/// `res.currency`: currencies and how amounts in them are rounded.
#[model(
    name = "res.currency",
    description = "Currency",
    order = "name",
    unique = "name"
)]
pub struct Currency {
    pub id: i64,
    #[field(string = "Code", help = "ISO 4217 code, e.g. PEN", required)]
    pub name: String,
    #[field(help = "Symbol shown next to amounts", required)]
    pub symbol: String,
    #[field(string = "Rounding", help = "Smallest unit, e.g. 0.01")]
    pub rounding: Decimal,
    #[field(
        string = "Decimal places",
        help = "Digits shown after the decimal point",
        default = 2
    )]
    pub decimal_places: i64,
    #[field(help = "Inactive currencies are hidden", default = true)]
    pub active: bool,
}
