//! Procedural macros for declaring Forja models and methods.
//!
//! - `#[model(name = "sale.order", ...)]` declares a new model from a struct.
//! - `#[extend(model = "sale.order")]` adds fields to an existing model.
//! - `#[methods]` turns `#[api(...)]` and `#[override_of(...)]` functions of an
//!   `impl` block into model methods and overrides.

mod aggregate_expression;
mod api_arguments;
mod api_method;
mod extend_arguments;
mod extend_expansion;
mod field_default;
mod field_label;
mod field_options;
mod field_type;
mod handler_name;
mod method_signature;
mod methods_expansion;
mod model_arguments;
mod model_expansion;
mod model_field;
mod model_struct;
mod override_arguments;
mod override_method;
mod string_list;

use proc_macro::TokenStream;

use extend_expansion::ExtendExpansion;
use methods_expansion::MethodsExpansion;
use model_expansion::ModelExpansion;

/// Declares a new model: `#[model(name = "sale.order", description = "Sales order", order = "id desc")]`.
#[proc_macro_attribute]
pub fn model(arguments: TokenStream, item: TokenStream) -> TokenStream {
    ModelExpansion::expand(arguments.into(), item.into()).into()
}

/// Adds fields to an existing model: `#[extend(model = "sale.order")]`.
#[proc_macro_attribute]
pub fn extend(arguments: TokenStream, item: TokenStream) -> TokenStream {
    ExtendExpansion::expand(arguments.into(), item.into()).into()
}

/// Registers the `#[api]` methods and `#[override_of]` overrides of an `impl` block.
#[proc_macro_attribute]
pub fn methods(arguments: TokenStream, item: TokenStream) -> TokenStream {
    MethodsExpansion::expand(arguments.into(), item.into()).into()
}
