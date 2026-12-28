use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct RuleComments;

#[lele_rule(
    code = "VRDG007",
    name = "rule_comments",
    namespace = "verdigris",
    category = Layout,
    summary = "Every `__comprehensive_rules__/` file holds only its system fn's doc comment; every other comment is a violation.",
    why = "The doc comment is the rule file's specification next to its system, checked word-for-word by VRDG003; any other comment is a second prose channel that drifts from the code, and a reader can no longer tell which text is normative.",
    fix = "Delete every comment except the `///` doc comment on the `pub fn` system; move its meaning into names, types or the `test_usage` test.",
)]
#[rustfmt::skip]
impl Rule for RuleComments {
    #[atomic_delegate(RuleComments, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
