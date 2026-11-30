use std::collections::BTreeSet;

use crate::constants;
use crate::rules;

pub fn quoted_implemented_ids(doc: &str) -> BTreeSet<String> {
    let paragraphs: Vec<String> = doc
        .split("\n\n")
        .map(|section| {
            section
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
        })
        .filter(|paragraph: &String| !paragraph.is_empty())
        .collect();
    let mut quotes: Vec<String> = Vec::new();
    let mut quote_open = false;
    let mut implemented_open = true;
    let mut references_open = false;
    for paragraph in &paragraphs {
        if let Some(title) = paragraph.strip_prefix('#') {
            implemented_open = false;
            references_open = title.trim_start_matches('#').trim() == constants::RESTATES_HEADING;
            quote_open = false;
            continue;
        }
        if !implemented_open && !references_open {
            continue;
        }
        if rules::comprehensive_rules::ComprehensiveRules::rule_id_of(paragraph).is_some() {
            quotes.push(paragraph.clone());
            quote_open = true;
        } else if quote_open && let Some(quote) = quotes.last_mut() {
            quote.push(' ');
            quote.push_str(paragraph);
        }
    }
    let mut cited = BTreeSet::new();
    for quote in quotes {
        if let Some(id) = rules::comprehensive_rules::ComprehensiveRules::rule_id_of(&quote) {
            cited.insert(id);
        }
    }
    cited
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::quoted_implemented_ids;

    #[test]
    fn test_usage() {
        let cited = quoted_implemented_ids(
            "702.9b A creature with flying.\n\n# Restates\n\n702.9a Flying is an evasion ability.\n",
        );
        assert_eq!(
            cited,
            BTreeSet::from(["702_9b".to_string(), "702_9a".to_string()])
        );
    }

    #[test]
    fn see_also_ids_are_not_implemented_here() {
        let cited = quoted_implemented_ids(
            "702.9b A creature with flying.\n\n# See also\n\n509.1 Declare blockers.\n",
        );
        assert_eq!(cited, BTreeSet::from(["702_9b".to_string()]));
    }

    #[test]
    fn other_headings_are_ignored() {
        let cited = quoted_implemented_ids(
            "702.9b A creature with flying.\n\n# Notes\n\n509.1 Declare blockers.\n",
        );
        assert_eq!(cited, BTreeSet::from(["702_9b".to_string()]));
    }

    #[test]
    fn prose_paragraphs_contribute_no_ids() {
        let cited = quoted_implemented_ids("Reminder text: it flies.\n");
        assert_eq!(cited, BTreeSet::new());
    }
}
