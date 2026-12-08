use lele_bevy_lint::BevyLinter;
use lele_gpui_lint::GpuiLinter;
use lele_lint::ErrorFormat;
use lele_lint::Linter;
use lele_lint::traits::Rule;

use crate::rules;
use crate::verdigris_linter::VerdigrisLinter;

pub fn from_error_format(error_format: ErrorFormat) -> VerdigrisLinter {
    let mut linter = Linter {
        error_format,
        ..Linter::default()
    };
    linter.extend_rules(BevyLinter::bevy_rules());
    linter.extend_rules(GpuiLinter::gpui_rules());
    let mut verdigris_rules: Vec<Box<dyn Rule>> = Vec::new();
    rules::rule_file_name::RuleFileName::register(&mut verdigris_rules);
    rules::rule_one_system::RuleOneSystem::register(&mut verdigris_rules);
    rules::rule_doc_text::RuleDocText::register(&mut verdigris_rules);
    rules::rule_registered::RuleRegistered::register(&mut verdigris_rules);
    rules::rule_tests::RuleTests::register(&mut verdigris_rules);
    rules::rule_placement::RulePlacement::register(&mut verdigris_rules);
    rules::rule_comments::RuleComments::register(&mut verdigris_rules);
    rules::rule_implemented_once::RuleImplementedOnce::register(&mut verdigris_rules);
    rules::definition_named::DefinitionNamed::register(&mut verdigris_rules);
    linter.extend_rules(verdigris_rules);
    VerdigrisLinter(linter)
}

#[cfg(test)]
mod tests {
    use super::from_error_format;
    use lele_lint::ErrorFormat;

    #[test]
    fn test_usage() {
        let linter = from_error_format(ErrorFormat::Clippy);
        assert!(linter.rules.iter().any(|rule| rule.code().starts_with("LELEBEVY")));
        assert!(linter.rules.iter().any(|rule| rule.code().starts_with("LELEGPUI")));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG001"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG002"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG003"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG004"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG005"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG006"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG007"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG014"));
        assert!(linter.rules.iter().any(|rule| rule.code() == "VRDG015"));
    }
}
