use forja_core::{FieldDefinition, ModelDefinition, OnDelete};

use super::CompanyModel;

/// `res.partner`: any person or organization we deal with.
pub struct PartnerModel;

impl PartnerModel {
    pub const NAME: &'static str = "res.partner";

    pub fn definition() -> ModelDefinition {
        ModelDefinition::new(Self::NAME, "Contact")
            .order("name")
            .field(
                FieldDefinition::char("name")
                    .string("Name")
                    .help("Name of the person or organization")
                    .required()
                    .index(true),
            )
            .field(
                FieldDefinition::boolean("is_company")
                    .string("Is a company")
                    .help("Organization rather than a person")
                    .default(false),
            )
            .field(
                FieldDefinition::boolean("active")
                    .string("Active")
                    .help("Archived contacts are hidden")
                    .default(true),
            )
            .field(
                FieldDefinition::many2one("parent_id", Self::NAME)
                    .string("Related company")
                    .help("Organization this contact works for")
                    .on_delete(OnDelete::Cascade),
            )
            .field(
                FieldDefinition::one2many("child_ids", Self::NAME, "parent_id")
                    .string("Contacts")
                    .help("People of this organization"),
            )
            .field(
                FieldDefinition::char("vat")
                    .string("Tax ID")
                    .help("Tax identification number")
                    .index(true),
            )
            .field(
                FieldDefinition::char("email")
                    .string("Email")
                    .help("Main email address"),
            )
            .field(
                FieldDefinition::char("phone")
                    .string("Phone")
                    .help("Main phone number"),
            )
            .field(
                FieldDefinition::char("city")
                    .string("City")
                    .help("City of the main address"),
            )
            .field(
                FieldDefinition::many2one("company_id", CompanyModel::NAME)
                    .string("Company")
                    .help("Company that owns the contact; empty means shared by all companies"),
            )
    }
}
