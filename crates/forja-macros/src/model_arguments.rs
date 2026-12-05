use proc_macro2::{Span, TokenStream};
use syn::LitStr;
use syn::parse::Parser;

/// The arguments of `#[model(name = "..", description = "..", order = "..", unique = "a, b")]`.
/// `unique` may repeat; each one is a group of fields unique together.
pub struct ModelArguments {
    pub name: LitStr,
    pub description: LitStr,
    pub order: Option<LitStr>,
    pub unique: Vec<LitStr>,
}

impl ModelArguments {
    pub fn parse(arguments: TokenStream) -> syn::Result<Self> {
        let mut name: Option<LitStr> = None;
        let mut description: Option<LitStr> = None;
        let mut order: Option<LitStr> = None;
        let mut unique: Vec<LitStr> = Vec::new();
        let parser = syn::meta::parser(|meta| {
            if meta.path.is_ident("name") {
                name = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("description") {
                description = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("order") {
                order = Some(meta.value()?.parse()?);
            } else if meta.path.is_ident("unique") {
                unique.push(meta.value()?.parse()?);
            } else {
                return Err(meta.error(
                    "unknown model option; expected `name`, `description`, `order` or `unique`",
                ));
            }
            Ok(())
        });
        parser.parse2(arguments)?;
        let name = name.ok_or_else(|| {
            syn::Error::new(
                Span::call_site(),
                "missing model name: `#[model(name = \"sale.order\")]`",
            )
        })?;
        let description = description.unwrap_or_else(|| name.clone());
        Ok(Self {
            name,
            description,
            order,
            unique,
        })
    }
}
