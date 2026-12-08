pub fn definition_const_problems(file: &syn::File, stem: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let pub_consts: Vec<&syn::ItemConst> = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Const(item) if matches!(item.vis, syn::Visibility::Public(_)) => Some(item),
            _ => None,
        })
        .collect();
    if pub_consts.len() != 1 {
        problems.push(format!(
            "expected exactly one pub const, found {}",
            pub_consts.len()
        ));
        return problems;
    }
    let Some(definition) = pub_consts.first() else {
        return problems;
    };
    let expected_name = stem.to_uppercase();
    if definition.ident != expected_name {
        problems.push(format!(
            "pub const {} must be named {expected_name}",
            definition.ident
        ));
    }
    let syn::Expr::Call(new_call) = &*definition.expr else {
        problems.push(String::from(
            "initializer must be Definition::new(ID, default)",
        ));
        return problems;
    };
    let syn::Expr::Path(path) = &*new_call.func else {
        problems.push(String::from(
            "initializer must be Definition::new(ID, default)",
        ));
        return problems;
    };
    let mut segments = path.path.segments.iter().rev();
    let method = segments.next();
    let owner = segments.next();
    if method.is_none_or(|segment| segment.ident != "new")
        || owner.is_none_or(|segment| segment.ident != "Definition")
    {
        problems.push(String::from(
            "initializer must be Definition::new(ID, default)",
        ));
    }
    let mut args = new_call.args.iter();
    let id_arg_ok = args.next().is_some_and(|arg| {
        matches!(arg, syn::Expr::Path(path) if path.path.get_ident().is_some_and(|ident| ident == "ID"))
    });
    let default_arg_ok = args.next().is_some_and(|arg| {
        matches!(arg, syn::Expr::Path(path) if path.path.get_ident().is_some_and(|ident| ident == "default"))
    }) && args.next().is_none();
    if !id_arg_ok || !default_arg_ok {
        problems.push(String::from(
            "initializer must be Definition::new(ID, default)",
        ));
    }

    let id_item = file.items.iter().find_map(|item| match item {
        syn::Item::Const(item)
            if item.ident == "ID" && matches!(item.vis, syn::Visibility::Inherited) =>
        {
            Some(item)
        }
        _ => None,
    });
    let Some(id_item) = id_item else {
        problems.push(String::from("missing private const ID"));
        return problems;
    };
    if matches!(&*id_item.ty, syn::Type::Path(ty) if ty.path.segments.last().is_none_or(|segment| segment.ident != "DefinitionId"))
    {
        problems.push(String::from("const ID must be typed DefinitionId"));
    }
    let has_default = file.items.iter().any(|item| {
        matches!(item, syn::Item::Fn(function) if function.sig.ident == "default" && matches!(function.vis, syn::Visibility::Inherited))
    });
    if !has_default {
        problems.push(String::from("missing private fn default"));
    }
    problems
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let file = syn::parse_str::<syn::File>(
            "pub const ATTACK: Definition = Definition::new(ID, default);\n\
             const ID: DefinitionId = DefinitionId(\"508.3a/attack\");\n\
             fn default() -> Definition { Definition::event() }\n",
        )
        .unwrap();
        assert_eq!(
            rules::definition_named::DefinitionNamed::definition_const_problems(&file, "attack"),
            Vec::<String>::new()
        );
        let bad = syn::parse_str::<syn::File>("pub const ATTACK: Definition = other();\n").unwrap();
        let problems =
            rules::definition_named::DefinitionNamed::definition_const_problems(&bad, "attack");
        assert!(problems.iter().any(|problem| problem.contains("initializer")));
    }
}
