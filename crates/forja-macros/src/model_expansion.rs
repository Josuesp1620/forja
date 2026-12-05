use proc_macro2::TokenStream;
use quote::quote;

use crate::model_arguments::ModelArguments;
use crate::model_struct::ModelStruct;

/// Expands `#[model(...)]`: the struct, its `ModelDefinition`, `ModelName` and `TypedModel`.
pub struct ModelExpansion;

impl ModelExpansion {
    pub fn expand(arguments: TokenStream, item: TokenStream) -> TokenStream {
        let fallback = ModelStruct::without_field_attributes(&item);
        Self::try_expand(arguments, item).unwrap_or_else(|error| {
            let error = error.into_compile_error();
            quote!(#fallback #error)
        })
    }

    fn try_expand(arguments: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
        let arguments = ModelArguments::parse(arguments)?;
        let model = ModelStruct::parse(item)?;
        let fields = model.field_definitions()?;
        let typed_model = model.typed_model_tokens(&arguments.name);
        let item = &model.item;
        let ident = &item.ident;
        let name = &arguments.name;
        let description = &arguments.description;
        let order = arguments.order.as_ref().map(|order| quote!(.order(#order)));
        let unique = arguments.unique.iter().map(|group| {
            let names: Vec<String> = group
                .value()
                .split(',')
                .map(|name| name.trim().to_owned())
                .collect();
            quote!(.unique(&[#(#names),*]))
        });
        Ok(quote! {
            #item

            impl #ident {
                /// The technical name of the model.
                pub const NAME: &'static str = #name;

                /// The model as declared by this struct.
                pub fn definition() -> ::forja_core::ModelDefinition {
                    ::forja_core::ModelDefinition::new(#name, #description)
                        #order
                        #(#unique)*
                        #(.field(#fields))*
                }
            }

            impl ::forja_core::typed::ModelName for #ident {
                const NAME: &'static str = #name;
            }

            #typed_model
        })
    }
}
