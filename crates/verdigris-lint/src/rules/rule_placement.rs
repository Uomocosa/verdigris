use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct RulePlacement;

#[lele_rule(
    code = "VRDG006",
    name = "rule_placement",
    namespace = "verdigris",
    category = Layout,
    summary = "Every rule system lives in `__comprehensive_rules__/` or `__keywords__/`; no fn or file outside them is named like a rule.",
    why = "Rule systems live one-per-file in `__comprehensive_rules__/` and keyword systems in `__keywords__/` so the rule-to-file mapping stays complete; a rule-named fn or file anywhere else splits that mapping, and a reader can no longer find a rule's system by its name.",
    fix = "Move the fn into `__comprehensive_rules__/<name>.rs` or `__keywords__/<name>.rs` as its system, or rename it so it no longer parses as a rule name; move a rule-named file into `__comprehensive_rules__/` or `__keywords__/`.",
)]
#[rustfmt::skip]
impl Rule for RulePlacement {
    #[atomic_delegate(RulePlacement, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
