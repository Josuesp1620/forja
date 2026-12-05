use proc_macro2::{Literal, TokenStream};
use quote::quote;
use syn::{Expr, Lit, UnOp};

use crate::field_type::FieldType;

/// The literal of `#[field(default = ..)]`: a string, an integer, a float or a boolean.
pub struct FieldDefault {
    expression: Expr,
    literal: Lit,
    negative: bool,
}

impl FieldDefault {
    pub fn parse(expression: Expr) -> syn::Result<Self> {
        let (literal, negative) = match &expression {
            Expr::Lit(literal) => (literal.lit.clone(), false),
            Expr::Unary(unary) if matches!(unary.op, UnOp::Neg(_)) => match &*unary.expr {
                Expr::Lit(literal) if matches!(literal.lit, Lit::Int(_) | Lit::Float(_)) => {
                    (literal.lit.clone(), true)
                }
                _ => return Err(Self::not_a_literal(&expression)),
            },
            _ => return Err(Self::not_a_literal(&expression)),
        };
        if !matches!(
            literal,
            Lit::Str(_) | Lit::Int(_) | Lit::Float(_) | Lit::Bool(_)
        ) {
            return Err(Self::not_a_literal(&expression));
        }
        Ok(Self {
            expression,
            literal,
            negative,
        })
    }

    /// Checks that the literal suits the field and returns the `Value` expression.
    pub fn value_tokens(
        &self,
        field_type: &FieldType,
        is_textual: bool,
    ) -> syn::Result<TokenStream> {
        let accepted = match &self.literal {
            Lit::Str(_) => is_textual,
            Lit::Bool(_) => matches!(field_type, FieldType::Boolean),
            Lit::Int(_) => matches!(
                field_type,
                FieldType::Integer | FieldType::Float | FieldType::Monetary
            ),
            Lit::Float(_) => matches!(field_type, FieldType::Float | FieldType::Monetary),
            _ => false,
        };
        if !accepted {
            return Err(syn::Error::new_spanned(
                &self.expression,
                format!(
                    "this default does not suit a {} field",
                    field_type.type_name()
                ),
            ));
        }
        Ok(match &self.literal {
            Lit::Int(number) => {
                let number = number.base10_parse::<i64>()?;
                let number = Literal::i64_suffixed(if self.negative { -number } else { number });
                quote!(::forja_core::Value::Integer(#number))
            }
            Lit::Float(number) => {
                let number = number.base10_parse::<f64>()?;
                let number = Literal::f64_suffixed(if self.negative { -number } else { number });
                quote!(::forja_core::Value::Float(#number))
            }
            Lit::Str(text) => {
                quote!(::forja_core::Value::Text(::std::string::String::from(#text)))
            }
            other => quote!(::forja_core::Value::Boolean(#other)),
        })
    }

    fn not_a_literal(expression: &Expr) -> syn::Error {
        syn::Error::new_spanned(
            expression,
            "`default` must be a string, integer, float or boolean literal",
        )
    }
}
