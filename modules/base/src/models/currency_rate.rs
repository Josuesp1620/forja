use chrono::NaiveDate;
use crisol_core::typed::Many2one;
use crisol_macros::model;
use rust_decimal::Decimal;

use super::{Company, Currency, InverseRate};

/// `res.currency.rate`: the rate of a currency on a date, for one company or
/// for all of them, against the currency whose rate is 1.
#[model(
    name = "res.currency.rate",
    description = "Currency Rate",
    order = "name desc, id",
    unique = "name, currency_id, company_id"
)]
pub struct CurrencyRate {
    pub id: i64,
    #[field(string = "Date", help = "Day the rate applies from", required, index)]
    pub name: NaiveDate,
    #[field(
        string = "Technical Rate",
        help = "The rate of the currency to the currency of rate 1",
        required,
        default = 1
    )]
    pub rate: Decimal,
    #[field(
        string = "Inverse Company Rate",
        help = "Units of the currency of rate 1 for one unit of this currency",
        compute = InverseRate,
        store,
        depends = ["rate"]
    )]
    pub inverse_company_rate: Decimal,
    #[field(
        string = "Currency",
        help = "Currency the rate is for",
        required,
        on_delete = "cascade"
    )]
    pub currency_id: Many2one<Currency>,
    #[field(
        string = "Company",
        help = "Company using the rate; empty means every company"
    )]
    pub company_id: Many2one<Company>,
}
