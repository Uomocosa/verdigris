use crate::Case;
use crate::Facts;
use crate::Program;
use crate::case::{
    __frogmyr_relation_hand_count, __frogmyr_relation_in_zone, __frogmyr_relation_library_card,
    hand_count, in_zone, library_card, priority,
};
use crate::rules;

pub fn relations_and_macro_count() -> Case {
    let mut facts = Facts::default();
    let (relation, tuple) = in_zone(10, "battlefield", 1);
    let _ = facts.add(relation, tuple);
    let (relation, tuple) = in_zone(11, "hand", 1);
    let _ = facts.add(relation, tuple);
    let (relation, tuple) = priority(1);
    let _ = facts.add(relation, tuple);
    let program = Program {
        rules: rules![
            hand_count(N) <- count N: in_zone(C, hand, P);
            library_card(C, P) <- in_zone(C, battlefield, P), !in_zone(C, hand, P);
        ],
    };
    let mut expected = facts.clone();
    let (relation, tuple) = hand_count(1);
    let _ = expected.add(relation, tuple);
    let (relation, tuple) = library_card(10, 1);
    let _ = expected.add(relation, tuple);
    Case {
        name: "relations_and_macro_count",
        program,
        facts,
        expected,
    }
}

#[cfg(test)]
mod tests {
    use super::relations_and_macro_count;

    #[test]
    fn test_usage() {
        let case = relations_and_macro_count();
        assert_eq!(case.name, "relations_and_macro_count");
        assert_eq!(case.program.rules.len(), 2);
    }
}
