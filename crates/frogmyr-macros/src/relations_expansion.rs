use atomic_delegate_macros::atomic_delegates;
use derive_more::Deref;

use crate::basic::enums::SchemaType;
use crate::basic::structs::RelationSpec;

#[derive(Deref)]
pub struct RelationsExpansion {
    pub relations: Vec<RelationSpec>,
}

#[atomic_delegates]
impl TryFrom<proc_macro2::TokenStream> for RelationsExpansion {
    type Error = syn::Error;

    fn try_from(tokens: proc_macro2::TokenStream) -> syn::Result<Self> {}
}

#[atomic_delegates]
impl RelationsExpansion {
    pub(crate) fn into_tokens(&self) -> proc_macro2::TokenStream {}
    pub(crate) fn parse_relations(
        input: syn::parse::ParseStream,
    ) -> syn::Result<Vec<RelationSpec>> {
    }
    pub(crate) fn parse_schema_type(input: syn::parse::ParseStream) -> syn::Result<SchemaType> {}
}

#[cfg(test)]
mod tests {
    use super::RelationsExpansion;
    use quote::quote;

    #[test]
    fn test_usage() {
        let expansion = RelationsExpansion::try_from(quote! {
            in_zone(Entity, Sym, Entity); priority(Entity);
        })
        .unwrap();
        assert_eq!(expansion.len(), 2);
        assert_eq!(expansion.relations[0].name, "in_zone");
    }
}
