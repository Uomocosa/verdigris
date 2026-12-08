use crate::rules;

pub fn definition_file_problems(file: &syn::File, stem: &str) -> Vec<String> {
    let mut problems =
        rules::definition_named::DefinitionNamed::definition_const_problems(file, stem);
    problems.extend(rules::definition_named::DefinitionNamed::definition_id_problems(file, stem));
    problems
}

#[cfg(test)]
mod tests {
    use crate::rules;

    #[test]
    fn test_usage() {
        let good = syn::parse_str::<syn::File>(
            "/// 508.3a Attacks.\npub const ATTACK: Definition = Definition::new(ID, default);\n\
             const ID: DefinitionId = DefinitionId(\"508.3a/attack\");\n\
             fn default() -> Definition { Definition::event() }\n",
        )
        .unwrap();
        assert_eq!(
            rules::definition_named::DefinitionNamed::definition_file_problems(&good, "attack"),
            Vec::<String>::new()
        );
        let bad = syn::parse_str::<syn::File>(
            "/// 508.3a Attacks.\npub const ATTACK: Definition = Definition::new(ID, default);\n\
             const ID: DefinitionId = DefinitionId(\"508.3a/attacks\");\n\
             fn default() -> Definition { Definition::event() }\n",
        )
        .unwrap();
        let problems =
            rules::definition_named::DefinitionNamed::definition_file_problems(&bad, "attack");
        assert!(
            problems.iter().any(|problem| problem.contains("slug")),
            "{problems:?}"
        );
    }
}
