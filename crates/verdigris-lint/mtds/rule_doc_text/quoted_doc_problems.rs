use std::collections::BTreeMap;

use crate::rules;

pub fn quoted_doc_problems(texts: &BTreeMap<String, String>, doc: &str) -> Vec<String> {
    let first = doc
        .split("\n\n")
        .map(|section| section.lines().map(str::trim).collect::<Vec<_>>().join(" "))
        .find(|paragraph| !paragraph.is_empty());
    let Some(first) = first else {
        return Vec::new();
    };
    let Some(id) =
        rules::comprehensive_rules::ComprehensiveRules::rule_id_of(&first).or_else(|| {
            rules::comprehensive_rules::ComprehensiveRules::rule_id_of(&format!("{first} "))
        })
    else {
        return Vec::new();
    };
    rules::rule_doc_text::RuleDocText::doc_problems(texts, &[id], doc)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::quoted_doc_problems;

    #[test]
    fn test_usage() {
        let texts = BTreeMap::from([(
            String::from("122_1"),
            String::from("122.1. A counter is a marker."),
        )]);
        let doc = " 122.1.\n \n A counter is a marker.\n";
        assert_eq!(quoted_doc_problems(&texts, doc), Vec::<String>::new());
    }

    #[test]
    fn changed_quote_is_a_problem() {
        let texts = BTreeMap::from([(
            String::from("122_1"),
            String::from("122.1. A counter is a marker."),
        )]);
        let doc = " 122.1.\n \n A counter is a token.\n";
        let problems = quoted_doc_problems(&texts, doc);
        assert_eq!(problems.len(), 1);
        assert!(problems[0].contains("differs"));
    }

    #[test]
    fn doc_without_a_rule_number_is_not_checked() {
        let texts = BTreeMap::from([(
            String::from("122_1"),
            String::from("122.1. A counter is a marker."),
        )]);
        assert_eq!(
            quoted_doc_problems(&texts, " A counter is not a token.\n"),
            Vec::<String>::new()
        );
    }
}
