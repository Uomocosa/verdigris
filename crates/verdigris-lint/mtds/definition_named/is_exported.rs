pub fn is_exported(file: &syn::File, stem: &str, name: &str) -> bool {
    file.items.iter().any(|item| {
        let syn::Item::Use(use_item) = item else {
            return false;
        };
        if !matches!(use_item.vis, syn::Visibility::Public(_)) {
            return false;
        }
        let syn::UseTree::Path(path) = &use_item.tree else {
            return false;
        };
        path.ident == stem && matches!(&*path.tree, syn::UseTree::Name(tree) if tree.ident == name)
    })
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let file = syn::parse_str::<syn::File>("pub use attack::ATTACK;\n").unwrap();
        assert!(rules::definition_named::DefinitionNamed::is_exported(
            &file, "attack", "ATTACK"
        ));
        assert!(!rules::definition_named::DefinitionNamed::is_exported(
            &file, "block", "BLOCK"
        ));
    }
}
