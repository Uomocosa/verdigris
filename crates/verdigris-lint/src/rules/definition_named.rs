use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::lele_rule;

pub struct DefinitionNamed;

#[lele_rule(
    code = "VRDG015",
    name = "definition_named",
    namespace = "verdigris",
    category = Layout,
    summary = "A CR term is a named `pub const` in `definitions/`; anything else composes named pieces with `&`.",
    why = "A raw definition has no `DefinitionId`, so a rule change cannot target it and logs cannot name it; a CR term gets one const next to its quoted rule.",
    fix = "For a CR term, move it to `definitions/<stem>.rs` as a `pub const NAME` from `Definition::new(ID, default)` with a private `ID` citing the CR rule. Otherwise combine named pieces with `&` in the keyword or card.",
)]
#[rustfmt::skip]
impl Rule for DefinitionNamed {
    #[atomic_delegate(DefinitionNamed, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl DefinitionNamed {
    pub(crate) fn inline_constructor_lines(file: &syn::File) -> Vec<usize> {}
    pub(crate) fn definition_file_problems(file: &syn::File, stem: &str) -> Vec<String> {}
    pub(crate) fn definition_const_problems(file: &syn::File, stem: &str) -> Vec<String> {}
    pub(crate) fn definition_id_problems(file: &syn::File, stem: &str) -> Vec<String> {}
    pub(crate) fn is_exported(file: &syn::File, stem: &str, name: &str) -> bool {}
}

// no test_usage necessary
