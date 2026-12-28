use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct RuleTests;

#[lele_rule(
    code = "VRDG005",
    name = "rule_tests",
    namespace = "verdigris",
    category = Layout,
    summary = "Every `__comprehensive_rules__/` file keeps a `#[cfg(test)] mod tests` with at least one `#[test]` fn, named for what it tests; `test_usage` is banned.",
    why = "A rule file without a test guards nothing; a test named for what it tests tells the reader which behaviour the rule implements. A rule is not used, it is tested, so `test_usage` says nothing about the behaviour.",
    fix = "Keep a `#[cfg(test)] mod tests` with at least one `#[test]` fn named for what it tests (e.g. `bolt_kills_bears` in `r608_2_r608_2c_resolve.rs`); never name a rule test `test_usage`.",
)]
#[rustfmt::skip]
impl Rule for RuleTests {
    #[atomic_delegate(RuleTests, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
