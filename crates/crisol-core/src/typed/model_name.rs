/// The technical name of a model declared with `#[model]`, e.g. `"sale.order"`.
/// Relation fields (`Many2one<Partner>`) use it to find their comodel.
pub trait ModelName {
    const NAME: &'static str;
}
