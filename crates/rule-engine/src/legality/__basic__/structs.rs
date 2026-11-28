use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompiledCardRules {
    pub(crate) event: &'static str,
    pub(crate) rules: Vec<frogmyr::Rule>,
    pub(crate) holds_used: usize,
    pub(crate) inputs: Vec<(rules::Target, rules::Change)>,
}
