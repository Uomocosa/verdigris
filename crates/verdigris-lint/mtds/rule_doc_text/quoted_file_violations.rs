use std::collections::BTreeMap;
use std::path::Path;

use lele_lint::RuleViolation;

use crate::rules;

pub fn quoted_file_violations(
    texts: &BTreeMap<String, String>,
    file: &syn::File,
    path: &Path,
) -> Vec<RuleViolation> {
    let file_ids = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .and_then(|stem| rules::rule_file_stem::RuleFileStem::try_from(stem).ok())
        .map(|parsed| parsed.ids);
    let mut violations = Vec::new();
    for doc in rules::rule_doc_text::RuleDocText::public_item_docs(file) {
        let implemented = rules::rule_doc_text::RuleDocText::quoted_implemented_ids(&doc);
        let problems = match &file_ids {
            Some(ids) if !implemented.is_empty() => {
                rules::rule_doc_text::RuleDocText::doc_problems(texts, ids, &doc)
            }
            _ => rules::rule_doc_text::RuleDocText::quoted_doc_problems(texts, &doc),
        };
        for problem in problems {
            violations.push(RuleViolation::from_file(
                path.to_path_buf(),
                rules::rule_doc_text::RuleDocText::CODE,
                problem,
            ));
        }
    }
    violations
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use super::quoted_file_violations;

    #[test]
    fn test_usage() {
        let texts = BTreeMap::from([(
            String::from("122_1"),
            String::from("122.1. A counter is a marker."),
        )]);
        let file: syn::File =
            syn::parse_str("/// 122.1.\n///\n/// A counter is a token.\npub struct Counter;\n")
                .unwrap();
        let violations = quoted_file_violations(&texts, &file, Path::new("terms/counter.rs"));
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].code, "VRDG003");
    }

    #[test]
    fn file_name_ids_allow_several_quoted_rules() {
        let texts = BTreeMap::from([
            (
                String::from("107_5"),
                String::from("107.5. The tap symbol is {T}."),
            ),
            (
                String::from("107_6"),
                String::from("107.6. The untap symbol is {Q}."),
            ),
        ]);
        let file: syn::File = syn::parse_str(
            "/// 107.5. The tap symbol is {T}.\n///\n/// 107.6. The untap symbol is {Q}.\npub fn r107_5_r107_6_permanent_symbols() {}\n",
        )
        .unwrap();
        let violations = quoted_file_violations(
            &texts,
            &file,
            Path::new("__restrictions__/r107_5_r107_6_permanent_symbols.rs"),
        );
        assert_eq!(violations.len(), 0);
    }

    #[test]
    fn quoted_rule_not_in_file_name_is_a_violation() {
        let texts = BTreeMap::from([
            (
                String::from("107_5"),
                String::from("107.5. The tap symbol is {T}."),
            ),
            (
                String::from("107_6"),
                String::from("107.6. The untap symbol is {Q}."),
            ),
        ]);
        let file: syn::File = syn::parse_str(
            "/// 107.5. The tap symbol is {T}.\n///\n/// 107.6. The untap symbol is {Q}.\npub fn r107_5_permanent_symbols() {}\n",
        )
        .unwrap();
        let violations = quoted_file_violations(
            &texts,
            &file,
            Path::new("__restrictions__/r107_5_permanent_symbols.rs"),
        );
        assert_eq!(violations.len(), 1);
        assert_eq!(violations[0].code, "VRDG003");
    }
}
