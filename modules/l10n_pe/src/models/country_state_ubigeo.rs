use crisol_macros::extend;

/// Adds the INEI ubigeo department code to `res.country.state`.
#[extend(model = "res.country.state")]
pub struct CountryStateUbigeo {
    #[field(
        string = "Ubigeo",
        help = "INEI ubigeo code of the department, e.g. 15 for Lima",
        index
    )]
    pub l10n_pe_ubigeo: Option<String>,
}
