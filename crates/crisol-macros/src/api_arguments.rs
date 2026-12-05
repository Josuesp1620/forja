use proc_macro2::{Ident, Span};
use syn::{Attribute, LitStr};

/// The arguments of `#[api(read|write|private, description = "..")]`.
pub struct ApiArguments {
    /// The `MethodExposure` variant.
    pub exposure: Ident,
    pub description: Option<LitStr>,
}

impl ApiArguments {
    pub const ATTRIBUTE: &'static str = "api";

    const EXPOSURES: [(&'static str, &'static str); 3] =
        [("read", "Read"), ("write", "Write"), ("private", "Private")];

    pub fn parse(attribute: &Attribute) -> syn::Result<Self> {
        let mut exposure: Option<Ident> = None;
        let mut description: Option<LitStr> = None;
        attribute.parse_nested_meta(|meta| {
            if meta.path.is_ident("description") {
                description = Some(meta.value()?.parse()?);
                return Ok(());
            }
            let variant = Self::EXPOSURES
                .iter()
                .find(|(name, _)| meta.path.is_ident(name))
                .map(|(_, variant)| *variant)
                .ok_or_else(|| {
                    meta.error(
                        "unknown api option; expected `read`, `write`, `private` or `description`",
                    )
                })?;
            if exposure.is_some() {
                return Err(meta.error("the exposure is already set"));
            }
            exposure = Some(Ident::new(variant, Span::call_site()));
            Ok(())
        })?;
        let exposure = exposure.ok_or_else(|| {
            syn::Error::new_spanned(
                attribute,
                "missing exposure: `#[api(read)]`, `#[api(write)]` or `#[api(private)]`",
            )
        })?;
        Ok(Self {
            exposure,
            description,
        })
    }
}
