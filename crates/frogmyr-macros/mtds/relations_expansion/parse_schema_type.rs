use crate::basic::enums::SchemaType;

pub fn parse_schema_type(input: syn::parse::ParseStream) -> syn::Result<SchemaType> {
    let name = input.parse::<syn::Ident>()?;
    match name.to_string().as_str() {
        "Entity" => Ok(SchemaType::Entity),
        "Sym" => Ok(SchemaType::Sym),
        "Int" => Ok(SchemaType::Int),
        "Value" => Ok(SchemaType::Value),
        _ => Err(syn::Error::new_spanned(
            name,
            "unknown relation schema type (expected Entity, Sym, Int or Value)",
        )),
    }
}

#[cfg(test)]
mod tests {
    use quote::quote;
    use syn::parse::Parser;

    use crate::RelationsExpansion;
    use crate::basic::enums::SchemaType;

    #[test]
    fn test_usage() {
        let parse = |input: syn::parse::ParseStream| RelationsExpansion::parse_schema_type(input);
        assert!(matches!(
            parse.parse2(quote!(Entity)).unwrap(),
            SchemaType::Entity
        ));
        assert!(matches!(
            parse.parse2(quote!(Sym)).unwrap(),
            SchemaType::Sym
        ));
        assert!(matches!(
            parse.parse2(quote!(Int)).unwrap(),
            SchemaType::Int
        ));
        assert!(matches!(
            parse.parse2(quote!(Value)).unwrap(),
            SchemaType::Value
        ));
    }

    #[test]
    fn unknown_schema_type_is_rejected() {
        let parse = |input: syn::parse::ParseStream| RelationsExpansion::parse_schema_type(input);
        let error = parse.parse2(quote!(Card)).unwrap_err();
        assert!(error.to_string().contains("unknown relation schema type"));
    }
}
