use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::{Field, Ident, LitStr};

use crate::field_label::FieldLabel;
use crate::field_options::FieldOptions;
use crate::field_type::FieldType;

/// One struct field of a `#[model]` or `#[extend]` struct, checked and ready
/// to become a `FieldDefinition`.
pub struct ModelField {
    pub ident: Ident,
    field_type: FieldType,
    options: FieldOptions,
}

impl ModelField {
    /// The id column every model has; a struct may declare it to read it.
    pub const ID: &'static str = "id";

    pub fn parse(field: &Field) -> syn::Result<Self> {
        let ident = field
            .ident
            .clone()
            .ok_or_else(|| syn::Error::new_spanned(field, "model fields must be named"))?;
        let field_type = FieldType::from_type(&field.ty)?;
        let options = FieldOptions::parse(&field.attrs)?;
        let model_field = Self {
            ident,
            field_type,
            options,
        };
        model_field.validate()?;
        Ok(model_field)
    }

    pub fn name(&self) -> String {
        self.ident.to_string()
    }

    /// `id` is created by the ORM; it is read but never declared.
    pub fn is_id(&self) -> bool {
        self.ident == Self::ID
    }

    pub fn definition_tokens(&self) -> syn::Result<TokenStream> {
        let constructor = self.constructor_tokens();
        let string = match &self.options.string {
            Some(label) => label.clone(),
            None => LitStr::new(
                &FieldLabel::from_field_name(&self.name()),
                self.ident.span(),
            ),
        };
        let mut calls = vec![quote!(.string(#string))];
        let options = &self.options;
        if let Some(help) = &options.help {
            calls.push(quote!(.help(#help)));
        }
        if options.required {
            calls.push(quote!(.required()));
        }
        if options.readonly {
            calls.push(quote!(.readonly()));
        }
        if let Some(index) = &options.index {
            calls.push(index.clone());
        }
        if options.sensitive {
            calls.push(quote!(.sensitive()));
        }
        if let Some(default) = &options.default {
            let value = default.value_tokens(&self.field_type, self.is_textual())?;
            calls.push(quote!(.default(#value)));
        }
        if let Some((_, policy)) = &options.on_delete {
            calls.push(quote!(.on_delete(#policy)));
        }
        if let (Some(computer), Some((_, depends))) = (&options.compute, &options.depends) {
            calls.push(quote!(.computed(&[#(#depends),*], ::std::sync::Arc::new(#computer))));
        }
        if let Some((_, aggregate)) = &options.aggregate {
            let aggregate = aggregate.tokens();
            calls.push(quote!(.aggregate(#aggregate)));
        }
        Ok(quote!(#constructor #(#calls)*))
    }

    fn constructor_tokens(&self) -> TokenStream {
        let name = self.name();
        let options = &self.options;
        let definition = quote!(::forja_core::FieldDefinition);
        let comodel = |model: &syn::Type| quote!(<#model as ::forja_core::typed::ModelName>::NAME);
        match &self.field_type {
            FieldType::Char => match (&options.text, &options.selection) {
                (Some(_), _) => quote!(#definition::text(#name)),
                (None, Some((_, pairs))) => {
                    let pairs = pairs.iter().map(|(value, label)| quote!((#value, #label)));
                    quote!(#definition::selection(#name, &[#(#pairs),*]))
                }
                (None, None) => quote!(#definition::char(#name)),
            },
            FieldType::Boolean => quote!(#definition::boolean(#name)),
            FieldType::Integer => quote!(#definition::integer(#name)),
            FieldType::Float => quote!(#definition::float(#name)),
            FieldType::Monetary => quote!(#definition::monetary(#name)),
            FieldType::Date => quote!(#definition::date(#name)),
            FieldType::DateTime => quote!(#definition::datetime(#name)),
            FieldType::Json => quote!(#definition::json(#name)),
            FieldType::Many2one(model) => {
                let comodel = comodel(model);
                quote!(#definition::many2one(#name, #comodel))
            }
            FieldType::One2many(model) => {
                let comodel = comodel(model);
                let inverse = &options.inverse;
                quote!(#definition::one2many(#name, #comodel, #inverse))
            }
            FieldType::Many2many(model) => {
                let comodel = comodel(model);
                let (relation, column, comodel_column) =
                    (&options.relation, &options.column, &options.comodel_column);
                quote!(#definition::many2many(#name, #comodel, #relation, #column, #comodel_column))
            }
        }
    }

    fn is_textual(&self) -> bool {
        matches!(self.field_type, FieldType::Char)
    }

    fn validate(&self) -> syn::Result<()> {
        let options = &self.options;
        let field_span = options.span.unwrap_or_else(|| self.ident.span());
        let error = |span: Span, message: String| Err(syn::Error::new(span, message));
        let kind = self.field_type.type_name();
        if self.is_id() {
            if !matches!(self.field_type, FieldType::Integer) || options.span.is_some() {
                return error(
                    self.ident.span(),
                    "`id` is created by the ORM: declare it as a plain `id: i64` without `#[field]`"
                        .to_owned(),
                );
            }
            return Ok(());
        }
        if let Some(span) = options.text {
            if !self.is_textual() {
                return error(span, format!("`text` needs a String field, not {kind}"));
            }
            if options.selection.is_some() {
                return error(
                    span,
                    "a field cannot be both `text` and `selection`".to_owned(),
                );
            }
        }
        if let Some((span, pairs)) = &options.selection {
            if !self.is_textual() {
                return error(
                    *span,
                    format!("`selection` needs a String field, not {kind}"),
                );
            }
            if pairs.is_empty() {
                return error(*span, "`selection` needs at least one option".to_owned());
            }
        }
        if let Some((span, _)) = &options.on_delete
            && !matches!(self.field_type, FieldType::Many2one(_))
        {
            return error(
                *span,
                format!("`on_delete` is only for many2one fields, not {kind}"),
            );
        }
        let is_one2many = matches!(self.field_type, FieldType::One2many(_));
        match (&options.inverse, is_one2many) {
            (None, true) => {
                return error(
                    field_span,
                    format!(
                        "one2many field `{}` needs `#[field(inverse = \"..\")]`: the many2one on the comodel that points back",
                        self.ident
                    ),
                );
            }
            (Some(inverse), false) => {
                return error(
                    inverse.span(),
                    format!("`inverse` is only for one2many fields, not {kind}"),
                );
            }
            _ => {}
        }
        self.validate_many2many(field_span)?;
        self.validate_computation()
    }

    fn validate_many2many(&self, field_span: Span) -> syn::Result<()> {
        let options = &self.options;
        let table_options = [&options.relation, &options.column, &options.comodel_column];
        if matches!(self.field_type, FieldType::Many2many(_)) {
            if table_options.iter().any(|option| option.is_none()) {
                return Err(syn::Error::new(
                    field_span,
                    format!(
                        "many2many field `{}` needs `relation = \"..\", column = \"..\", comodel_column = \"..\"`",
                        self.ident
                    ),
                ));
            }
        } else if let Some(option) = table_options.iter().find_map(|option| option.as_ref()) {
            return Err(syn::Error::new(
                option.span(),
                "`relation`, `column` and `comodel_column` are only for many2many fields",
            ));
        }
        Ok(())
    }

    fn validate_computation(&self) -> syn::Result<()> {
        let options = &self.options;
        match (&options.compute, &options.depends) {
            (Some(computer), None) => {
                return Err(syn::Error::new_spanned(
                    computer,
                    "`compute` needs `depends = [\"field\", ..]`",
                ));
            }
            (None, Some((span, _))) => {
                return Err(syn::Error::new(
                    *span,
                    "`depends` needs `compute = Computer`",
                ));
            }
            (Some(_), Some((span, depends))) if depends.is_empty() => {
                return Err(syn::Error::new(*span, "`depends` needs at least one field"));
            }
            _ => {}
        }
        if let (Some((span, _)), Some(_)) = (&options.aggregate, &options.compute) {
            return Err(syn::Error::new(
                *span,
                "a field is either `compute` or `aggregate`, not both",
            ));
        }
        Ok(())
    }
}
