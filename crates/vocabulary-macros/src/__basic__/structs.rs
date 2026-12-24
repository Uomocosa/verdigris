use proc_macro2::TokenStream;

pub struct Ability {
    pub lets: Vec<syn::Local>,
    pub expr: TokenStream,
}
