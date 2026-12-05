use forja_core::{FieldDefinition, ModelDefinition};

/// `res.company`: a legal entity using the database.
pub struct CompanyModel;

impl CompanyModel {
    pub const NAME: &'static str = "res.company";

    pub fn definition() -> ModelDefinition {
        ModelDefinition::new(Self::NAME, "Company")
            .order("name")
            .field(
                FieldDefinition::char("name")
                    .string("Company name")
                    .help("Legal name of the company")
                    .required(),
            )
            .field(
                FieldDefinition::char("vat")
                    .string("Tax ID")
                    .help("Tax identification number (RUC in Peru)"),
            )
            .field(
                FieldDefinition::many2one("parent_id", Self::NAME)
                    .string("Parent company")
                    .help("Holding company, if any"),
            )
    }
}
