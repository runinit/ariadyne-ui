//! Internal proc-macro crate providing [`attributes!`] for dynamic Dioxus attribute lists.

mod attribute_list;

use attribute_list::AttributeList;
use proc_macro::TokenStream;
use quote::ToTokens;

/// Builds a `Vec<Attribute>` from RSX element attribute syntax (`attributes!(div { class: "...", ..spread })`).
#[proc_macro]
pub fn attributes(tokens: TokenStream) -> TokenStream {
    match syn::parse::<AttributeList>(tokens) {
        Ok(list) => list.into_token_stream().into(),
        Err(err) => err.to_compile_error().into(),
    }
}
