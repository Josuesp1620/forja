/// A default value taken from the request at create time instead of a constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DynamicDefault {
    /// The id of the user who creates the record.
    CurrentUser,
    /// The id of the current company of the environment.
    CurrentCompany,
    /// Today's date (UTC).
    Today,
    /// The current moment.
    Now,
    /// The language of the environment (Odoo's `default=lambda self: self.env.lang`).
    Language,
    /// The user's timezone, empty without one (Odoo's `default=lambda self: self.env.context.get('tz')`).
    Timezone,
}
