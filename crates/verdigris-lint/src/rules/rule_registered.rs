use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct RuleRegistered;

#[lele_rule(
    code = "VRDG004",
    name = "rule_registered",
    namespace = "verdigris",
    category = Layout,
    summary = "Every `__comprehensive_rules__/` system is declared in `__comprehensive_rules__/mod.rs` and registered on the app outside `__comprehensive_rules__/` as `S::S`.",
    why = "The mod declaration wires the rule file into the crate and the registration wires its system into a RulesPlugin schedule; a rule file missing either never runs, silently dropping its Comprehensive Rules section.",
    fix = "Declare each rule file with `pub mod <stem>;` in `__comprehensive_rules__/mod.rs` and add `<stem>::<stem>` to a RulesPlugin `add_*_systems` fn outside `__comprehensive_rules__/` (a registration inside `#[cfg(test)]` does not count).",
)]
#[rustfmt::skip]
impl Rule for RuleRegistered {
    #[atomic_delegate(RuleRegistered, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
