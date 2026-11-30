use proc_macro2::Span;
use proc_macro2::TokenStream;
use quote::format_ident;
use quote::quote;

use crate::RelationsExpansion;
use crate::basic::enums::SchemaType;
use crate::basic::structs::RelationSpec;

pub fn into_tokens(expansion: &RelationsExpansion) -> TokenStream {
    let relations = expansion.relations.iter().map(|spec: &RelationSpec| {
        let name = &spec.name;
        let constructor = format_ident!("{}", name);
        let validator = format_ident!("__frogmyr_relation_{}", name);
        let arity = syn::LitInt::new(&spec.types.len().to_string(), Span::call_site());
        let arguments = spec.types.iter().enumerate().map(|(index, kind)| {
            let parameter = format_ident!("arg{index}");
            let rust_type = match kind {
                SchemaType::Entity => quote!(u64),
                SchemaType::Sym => quote!(&'static str),
                SchemaType::Int => quote!(i64),
                SchemaType::Value => quote!(::frogmyr::Value),
            };
            quote!(#parameter: #rust_type)
        });
        let values = spec.types.iter().enumerate().map(|(index, kind)| {
            let parameter = format_ident!("arg{index}");
            match kind {
                SchemaType::Entity => quote!(::frogmyr::Value::Entity(#parameter)),
                SchemaType::Sym => quote!(::frogmyr::Value::Sym(#parameter)),
                SchemaType::Int => quote!(::frogmyr::Value::Int(#parameter)),
                SchemaType::Value => quote!(#parameter),
            }
        });
        quote! {
            macro_rules! #validator {
                (#arity) => {};
            }
            pub(crate) use #validator;
            pub fn #constructor(#(#arguments),*) -> (::frogmyr::Rel, Vec<::frogmyr::Value>) {
                (::frogmyr::Rel(#name), vec![#(#values),*])
            }
        }
    });
    quote!(#(#relations)*)
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use crate::RelationsExpansion;

    use super::into_tokens;

    #[test]
    fn test_usage() {
        let expansion = RelationsExpansion::try_from(quote! {
            in_zone(Entity, Sym, Entity); priority(Entity);
        })
        .unwrap();
        let tokens = into_tokens(&expansion).to_string();
        assert!(tokens.contains("__frogmyr_relation_in_zone"));
        assert!(tokens.contains("u64"));
        assert!(tokens.contains("Value :: Sym"));
    }
}
