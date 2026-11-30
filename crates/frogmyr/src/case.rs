use atomic_delegate_macros::atomic_delegates;

use crate::Facts;
use crate::Program;
use crate::relations;

relations! {
    big(Int);
    dead(Int);
    hand_count(Int);
    in_zone(Entity, Sym, Entity);
    library_card(Entity, Entity);
    marked(Entity);
    num(Int);
    pair_count(Int);
    priority(Entity);
    small(Int);
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Case {
    pub name: &'static str,
    pub program: Program,
    pub facts: Facts,
    pub expected: Facts,
}

#[atomic_delegates]
impl Case {
    #[must_use]
    pub fn cases() -> Vec<Case> {}
    #[must_use]
    pub fn check() -> Result<(), String> {}
    #[must_use]
    pub fn transitive_closure() -> Case {}
    #[must_use]
    pub fn entity_traversal() -> Case {}
    #[must_use]
    pub fn stratified_negation() -> Case {}
    #[must_use]
    pub fn comparison_literal() -> Case {}
    #[must_use]
    pub fn constants_in_head_and_body() -> Case {}
    #[must_use]
    pub fn count_grouped_by_head() -> Case {}
    #[must_use]
    pub fn count_unstratifiable() -> Case {}
    #[must_use]
    pub fn rules_macro_builds_ir() -> Case {}
    #[must_use]
    pub fn relations_and_macro_count() -> Case {}
    #[must_use]
    pub fn two_independent_strata() -> Case {}
    #[must_use]
    pub fn negated_relation_empty() -> Case {}
    #[must_use]
    pub fn unstratifiable() -> Case {}
    #[must_use]
    pub fn unsafe_head() -> Case {}
}

#[cfg(test)]
mod tests {
    use super::Case;

    #[test]
    fn test_usage() {
        let all = Case::cases();
        assert_eq!(all.len(), 13);
        assert_eq!(all[0].name, "transitive_closure");
    }
}
