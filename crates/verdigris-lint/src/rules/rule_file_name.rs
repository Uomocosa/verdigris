use atomic_delegate_macros::atomic_delegate;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct RuleFileName;

#[lele_rule(
    code = "VRDG001",
    name = "rule_file_name",
    namespace = "verdigris",
    category = Layout,
    summary = "Every `.rs` file directly inside `__comprehensive_rules__/` or `__keywords__/` or `__restrictions__/` (except `mod.rs`) is named `r<id>(_r<id>)*_<slug>.rs`.",
    why = "The file name maps each file to the Comprehensive Rules sections it enforces; a shared grammar lets later checks tie the file name to its rule text and keeps the `__comprehensive_rules__/`, `__keywords__/` and `__restrictions__/` listings scannable.",
    fix = "Rename the file to `r<id>(_r<id>)*_<slug>.rs`, where each `id` is `<digits>_<digits><lowercase letters>` (e.g. `117_4`, `608_2b`) and `slug` is snake_case that does not start with `r<digit>` (e.g. `r117_4_priority.rs`).",
)]
#[rustfmt::skip]
impl Rule for RuleFileName {
    #[atomic_delegate(RuleFileName, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

// no test_usage necessary
