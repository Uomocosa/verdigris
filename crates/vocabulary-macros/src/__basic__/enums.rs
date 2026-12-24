pub enum KeywordId {
    Generated(syn::LitStr),
    Given(Box<syn::Expr>),
}
