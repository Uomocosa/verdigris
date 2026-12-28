use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct RuleImplementedOnce;

#[lele_rule(
    code = "VRDG014",
    name = "rule_implemented_once",
    namespace = "verdigris",
    category = Layout,
    summary = "A Comprehensive Rules paragraph quoted by a `__keywords__/` file is implemented nowhere else: no `__comprehensive_rules__/` file name lists the same rule.",
    why = "A CR rule is implemented in exactly one place: a keyword file holds every rule that defines or restates its keyword, and `__comprehensive_rules__/` holds only game rules and interactions. A rule quoted by a keyword file and listed by a `__comprehensive_rules__/` file is enforced twice, and the two copies drift.",
    fix = "Move the behaviour into the keyword file's abilities or delete the `__comprehensive_rules__/` file; drop the rule id from the `__comprehensive_rules__/` file name when the keyword file implements it.",
)]
#[rustfmt::skip]
impl Rule for RuleImplementedOnce {
    #[atomic_delegate(RuleImplementedOnce, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
