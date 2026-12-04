use syn::parse::Parser;

use crate::RelationsExpansion;

pub fn try_from_token_stream(tokens: proc_macro2::TokenStream) -> syn::Result<RelationsExpansion> {
    let relations = RelationsExpansion::parse_relations.parse2(tokens)?;
    Ok(RelationsExpansion { relations })
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::try_from_token_stream;

    #[test]
    fn test_usage() {
        let expansion = try_from_token_stream(quote!(priority(Entity);)).unwrap();
        assert_eq!(expansion.len(), 1);
        assert_eq!(expansion.relations[0].types.len(), 1);
    }

    #[test]
    fn missing_semicolon_is_rejected() {
        assert!(try_from_token_stream(quote!(priority(Entity))).is_err());
    }

    #[test]
    fn missing_parentheses_are_rejected() {
        assert!(try_from_token_stream(quote!(priority Entity;)).is_err());
    }
}
