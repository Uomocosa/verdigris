use std::collections::BTreeMap;
use std::path::Path;

use lele_lint::RuleViolation;

use crate::rules;

pub fn quoted_file_violations(
    texts: &BTreeMap<String, String>,
    file: &syn::File,
    path: &Path,
) -> Vec<RuleViolation> {
    let mut violations = Vec::new();
    for doc in rules::rule_doc_text::RuleDocText::public_item_docs(file) {
        for problem in rules::rule_doc_text::RuleDocText::quoted_doc_problems(texts, &doc) {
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
}
