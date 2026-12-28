use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct RuleOneSystem;

#[lele_rule(
    code = "VRDG002",
    name = "rule_one_system",
    namespace = "verdigris",
    category = Layout,
    summary = "Every `__comprehensive_rules__/` file holds exactly one `pub fn` Bevy system named after the file stem.",
    why = "One file maps to one Comprehensive Rules section, and the file name already says which one; a second system or a differently named fn breaks that mapping, and any other public item leaks a second entry point next to the system.",
    fix = "Keep exactly one `pub` fn and name it after the file (`r608_2b_illegal_targets.rs` holds `pub fn r608_2b_illegal_targets`); keep helpers private and move any other public item out of the rule file.",
)]
#[rustfmt::skip]
impl Rule for RuleOneSystem {
    #[atomic_delegate(RuleOneSystem, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
