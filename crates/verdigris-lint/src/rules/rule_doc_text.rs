use std::collections::BTreeMap;
use std::collections::BTreeSet;

use atomic_delegate_macros::atomic_delegate;
use atomic_delegate_macros::atomic_delegates;
use lele_lint::Category;
use lele_lint::ExampleFile;
use lele_lint::Project;
use lele_lint::RuleDoc;
use lele_lint::RuleViolation;
use lele_lint::traits::Rule;
use rule_examples_macro::rule_examples;

pub struct RuleDocText;

impl RuleDocText {
    pub const NAME: &'static str = "rule_doc_text";
    pub const CODE: &'static str = "VRDG003";
    pub const DOC: RuleDoc = RuleDoc {
        category: Category::Layout,
        summary: "Every `__rules__/` system fn's, every `__keywords__/` file's public item's and every configured `quoted_dirs` item's doc comment that starts with a rule number quotes the Comprehensive Rules text it names, exactly.",
        why: "The doc comment is the rule's specification next to its system, keyword or term; any drift between the quotation and the source text silently changes what the file claims to enforce.",
        fix: "Copy each rule's line from the Comprehensive Rules file into the doc comment verbatim (same number, same punctuation, same quotes), starting the comment with its rule number; list exactly the file name's rule ids in rule and keyword files, keep cross-references under `# See also` and restated rules under `# Restates`; docs without a rule number in `quoted_dirs` are not checked.",
        bad: rule_examples!("rule_doc_text/bad"),
        good: rule_examples!("rule_doc_text/good"),
    };
}

#[rustfmt::skip]
impl Rule for RuleDocText {
    fn name(&self) -> &'static str { Self::NAME }
    fn code(&self) -> &'static str { Self::CODE }
    fn doc(&self) -> RuleDoc { Self::DOC }
    fn namespace(&self) -> &'static str { "verdigris" }
    #[atomic_delegate(RuleDocText, Rule)]
    fn check(&self, project: &Project) -> Vec<RuleViolation> {}
}

#[atomic_delegates]
impl RuleDocText {
    pub fn doc_problems(
        texts: &BTreeMap<String, String>,
        ids: &[String],
        doc: &str,
    ) -> Vec<String> {
    }
}

#[rustfmt::skip]
impl RuleDocText {
    pub fn register(rules: &mut Vec<Box<dyn Rule>>) {
        rules.push(Box::new(Self));
    }
}

#[atomic_delegates]
impl RuleDocText {
    pub(crate) fn public_item_doc(file: &syn::File) -> Option<String> {}
    pub(crate) fn public_item_docs(file: &syn::File) -> Vec<String> {}
    pub(crate) fn quoted_doc_problems(texts: &BTreeMap<String, String>, doc: &str) -> Vec<String> {}
    pub(crate) fn quoted_file_violations(
        texts: &BTreeMap<String, String>,
        file: &syn::File,
        path: &std::path::Path,
    ) -> Vec<RuleViolation> {
    }
    pub(crate) fn quoted_implemented_ids(doc: &str) -> BTreeSet<String> {}
    pub(crate) fn system_fn_doc(file: &syn::File, stem: &str) -> Option<String> {}
}

// no test_usage necessary
