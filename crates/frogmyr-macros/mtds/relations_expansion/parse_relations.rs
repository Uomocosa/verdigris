use crate::RelationsExpansion;
use crate::basic::structs::RelationSpec;

pub fn parse_relations(input: syn::parse::ParseStream) -> syn::Result<Vec<RelationSpec>> {
    let mut relations = Vec::new();
    while !input.is_empty() {
        let name = input.parse::<syn::Ident>()?;
        if !name.to_string().chars().next().is_some_and(|ch| ch.is_ascii_lowercase()) {
            return Err(syn::Error::new_spanned(
                name,
                "a relation name must start with a lowercase letter",
            ));
        }
        let content;
        let _parentheses = syn::parenthesized!(content in input);
        let mut types = Vec::new();
        while !content.is_empty() {
            types.push(RelationsExpansion::parse_schema_type(&content)?);
            if content.is_empty() {
                break;
            }
            content.parse::<syn::Token![,]>()?;
        }
        input.parse::<syn::Token![;]>()?;
        relations.push(RelationSpec {
            name: name.to_string(),
            types,
        });
    }
    Ok(relations)
}

#[cfg(test)]
mod tests {
    use quote::quote;
    use syn::parse::Parser;

    use crate::RelationsExpansion;

    #[test]
    fn test_usage() {
        let parse = |input: syn::parse::ParseStream| RelationsExpansion::parse_relations(input);
        let relations =
            parse.parse2(quote!(in_zone(Entity, Sym, Entity); priority(Entity);)).unwrap();
        assert_eq!(relations.len(), 2);
        assert_eq!(relations[0].types.len(), 3);
        assert_eq!(relations[1].name, "priority");
    }

    #[test]
    fn uppercase_relation_name_is_rejected() {
        let parse = |input: syn::parse::ParseStream| RelationsExpansion::parse_relations(input);
        assert!(parse.parse2(quote!(Priority(Entity);)).is_err());
    }
}
