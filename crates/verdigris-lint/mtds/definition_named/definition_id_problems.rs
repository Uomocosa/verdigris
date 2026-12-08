pub fn definition_id_problems(file: &syn::File, stem: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let id_item = file.items.iter().find_map(|item| match item {
        syn::Item::Const(item)
            if item.ident == "ID" && matches!(item.vis, syn::Visibility::Inherited) =>
        {
            Some(item)
        }
        _ => None,
    });
    let Some(id_item) = id_item else {
        return problems;
    };
    let id_value = if let syn::Expr::Call(call) = &*id_item.expr
        && let syn::Expr::Path(path) = &*call.func
        && path.path.segments.last().is_some_and(|segment| segment.ident == "DefinitionId")
        && let Some(syn::Expr::Lit(literal)) = call.args.first()
        && let syn::Lit::Str(value) = &literal.lit
    {
        Some(value.value())
    } else {
        None
    };
    let Some(id) = id_value else {
        problems.push(String::from(
            "const ID must be DefinitionId(\"<rule>/<slug>\")",
        ));
        return problems;
    };
    let expected_slug = stem.replace('_', "-");
    let Some((rule, slug)) = id.split_once('/') else {
        problems.push(String::from("DefinitionId must be `<rule>/<slug>`"));
        return problems;
    };
    if slug != expected_slug {
        problems.push(format!(
            "DefinitionId slug `{slug}` must be `{expected_slug}`"
        ));
    }
    let definition = file.items.iter().find_map(|item| match item {
        syn::Item::Const(item) if matches!(item.vis, syn::Visibility::Public(_)) => Some(item),
        _ => None,
    });
    let Some(definition) = definition else {
        return problems;
    };
    let doc = definition
        .attrs
        .iter()
        .filter_map(|attr| {
            if !attr.path().is_ident("doc") {
                return None;
            }
            let name_value = attr.meta.require_name_value().ok()?;
            if let syn::Expr::Lit(literal) = &name_value.value
                && let syn::Lit::Str(text) = &literal.lit
            {
                return Some(text.value());
            }
            None
        })
        .collect::<Vec<_>>()
        .join("\n");
    let first_token = doc.lines().next().unwrap_or("").split_whitespace().next().unwrap_or("");
    if first_token.starts_with(|character: char| character.is_ascii_digit()) {
        let quoted_rule =
            first_token.trim_end_matches(|character: char| !character.is_ascii_alphanumeric());
        if rule != quoted_rule {
            problems.push(format!(
                "DefinitionId rule `{rule}` must be `{quoted_rule}`"
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let file = syn::parse_str::<syn::File>(
            "/// 508.3a Attacks.\npub const ATTACK: Definition = Definition::new(ID, default);\n\
             const ID: DefinitionId = DefinitionId(\"508.3a/attacks\");\n",
        )
        .unwrap();
        let problems =
            rules::definition_named::DefinitionNamed::definition_id_problems(&file, "attack");
        assert!(
            problems.iter().any(|problem| problem.contains("slug")),
            "{problems:?}"
        );
    }
}
