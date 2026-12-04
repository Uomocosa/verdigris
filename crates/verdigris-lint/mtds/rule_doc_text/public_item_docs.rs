use lele_lint::ItemMarker;

pub fn public_item_docs(file: &syn::File) -> Vec<String> {
    let mut docs = Vec::new();
    for item in &file.items {
        let (visibility, attributes) = match item {
            syn::Item::Const(found) => (&found.vis, &found.attrs),
            syn::Item::Enum(found) => (&found.vis, &found.attrs),
            syn::Item::Fn(found) => (&found.vis, &found.attrs),
            syn::Item::Static(found) => (&found.vis, &found.attrs),
            syn::Item::Struct(found) => (&found.vis, &found.attrs),
            syn::Item::Trait(found) => (&found.vis, &found.attrs),
            syn::Item::Type(found) => (&found.vis, &found.attrs),
            syn::Item::Union(found) => (&found.vis, &found.attrs),
            _ => continue,
        };
        if matches!(visibility, syn::Visibility::Inherited)
            || attributes.iter().any(|attribute| ItemMarker(attribute).is_cfg_test())
        {
            continue;
        }
        let mut doc = String::new();
        for attribute in attributes {
            if !attribute.path().is_ident("doc") {
                continue;
            }
            if let syn::Meta::NameValue(value) = &attribute.meta
                && let syn::Expr::Lit(literal) = &value.value
                && let syn::Lit::Str(text) = &literal.lit
            {
                doc.push_str(text.value().as_str());
                doc.push('\n');
            }
        }
        docs.push(doc);
    }
    docs
}

#[cfg(test)]
mod tests {
    use super::public_item_docs;

    #[test]
    fn test_usage() {
        let file: syn::File = syn::parse_str(
            "/// 122.1.\n///\n/// A counter is a marker.\npub struct Counter;\n\n/// A name.\npub struct Name;\n",
        )
        .unwrap();
        let docs = public_item_docs(&file);
        assert_eq!(docs.len(), 2);
        assert_eq!(docs[0], " 122.1.\n\n A counter is a marker.\n");
        assert_eq!(docs[1], " A name.\n");
    }

    #[test]
    fn private_and_test_items_have_no_docs() {
        let file: syn::File = syn::parse_str(
            "/// Private.\nstruct Helper;\n\n#[cfg(test)]\n/// Test.\npub struct Fixture;\n",
        )
        .unwrap();
        assert_eq!(public_item_docs(&file), Vec::<String>::new());
    }
}
