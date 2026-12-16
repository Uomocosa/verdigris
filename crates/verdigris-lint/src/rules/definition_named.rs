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
    summary = "Every definition is a named `pub const` in `definitions/`; a keyword or card only names definitions.",
    why = "An unnamed definition has no `DefinitionId`, so a rule change cannot target it and logs cannot name it; one const per CR term next to its quoted rule keeps the meaning in one place.",
    fix = "Move the meaning into one `definitions/<stem>.rs` file: a `pub const NAME` built from `Definition::new(ID, default)`, a private `ID` citing the CR rule and the file stem, and a private `default`; name the const in the keyword or card instead.",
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
