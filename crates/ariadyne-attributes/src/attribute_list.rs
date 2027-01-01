//! Parsing and code generation for the `attributes!` macro.

use dioxus_rsx::{Attribute, ElementName};
use proc_macro2::TokenStream as TokenStream2;
use quote::{ToTokens, quote};
use syn::{
    Expr, Ident, Token, braced,
    parse::{Parse, ParseStream},
};

/// A parsed list of attributes from the `attributes!` macro.
pub(crate) struct AttributeList {
    attributes: Vec<Attribute>,
    spreads: Vec<Expr>,
}

impl Parse for AttributeList {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let element_name: ElementName = if input.peek(Ident) {
            ElementName::Ident(input.parse()?)
        } else {
            return Err(input.error("expected element name (e.g., div, input, button)"));
        };

        let content;
        braced!(content in input);

        let mut attributes = Vec::new();
        let mut spreads = Vec::new();

        while !content.is_empty() {
            if content.peek(Token![..]) {
                let _dots = content.parse::<Token![..]>()?;
                let expr = content.parse::<Expr>()?;
                let _ = content.parse::<Token![,]>();
                spreads.push(expr);
                continue;
            }

            let mut attr: Attribute = content.parse()?;
            attr.el_name = Some(element_name.clone());
            attributes.push(attr);
        }

        Ok(Self {
            attributes,
            spreads,
        })
    }
}

impl ToTokens for AttributeList {
    fn to_tokens(&self, tokens: &mut TokenStream2) {
        let attr_tokens: Vec<TokenStream2> = self
            .attributes
            .iter()
            .map(|attr| {
                let rendered = attr.rendered_as_dynamic_attr();
                quote! {
                    #rendered.into_iter().collect::<Vec<_>>()
                }
            })
            .collect();

        let spread_tokens: Vec<TokenStream2> = self
            .spreads
            .iter()
            .map(|expr| {
                quote! {
                    __attrs.extend(#expr.into_iter());
                }
            })
            .collect();

        let output = quote! {
            {
                let mut __attrs: Vec<_> = Vec::new();
                #(
                    __attrs.extend(#attr_tokens);
                )*
                #( #spread_tokens )*
                __attrs
            }
        };

        tokens.extend(output);
    }
}

#[cfg(test)]
mod tests {
    use super::AttributeList;
    use quote::{ToTokens, quote};

    #[test]
    fn parses_builtin_custom_shorthand_and_spread() {
        let input = quote! {
            button {
                class,
                r#type: "button",
                "data-slot": "button",
                ..extra
            }
        };
        let parsed: AttributeList = syn::parse2(input).expect("valid attribute list");
        assert_eq!(parsed.attributes.len(), 3);
        assert_eq!(parsed.spreads.len(), 1);
        let code = parsed.into_token_stream().to_string();
        assert!(code.contains("__attrs"));
        assert!(code.contains("extra"));
    }

    #[test]
    fn rejects_missing_element_name() {
        let input = quote! { { class: "btn" } };
        assert!(syn::parse2::<AttributeList>(input).is_err());
    }
}
