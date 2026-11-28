use atomic_delegate_macros::atomic_delegates;
use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Program;

use crate::legality;
use crate::players;
use crate::rules;

#[derive(Debug, Clone, Copy)]
pub struct DatalogLegality;

#[atomic_delegates]
impl DatalogLegality {
    #[must_use]
    pub fn project_facts(answers: &rules::Rules, viewer: players::PlayerId) -> Facts {}
    #[must_use]
    pub fn build_program<E: vocabulary::rules::traits::event::Event>(
        answers: &rules::Rules,
        event: &E,
    ) -> Result<Program, legality::TranslationError> {
    }
    pub fn legality<E: vocabulary::rules::traits::event::Event>(
        answers: &rules::Rules,
        event: &E,
        viewer: players::PlayerId,
    ) -> Result<Option<rules::Legality>, legality::TranslationError> {
    }
}

#[atomic_delegates]
impl DatalogLegality {
    #[must_use]
    pub(crate) fn visible_entities(
        answers: &rules::Rules,
        viewer: players::PlayerId,
    ) -> Vec<Entity> {
    }
    pub(crate) fn entity_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        entity: bevy::prelude::Entity,
    ) {
    }
    pub(crate) fn has_facts(answers: &rules::Rules, facts: &mut Facts, entity: Entity) {}
    pub(crate) fn turn_facts(answers: &rules::Rules, facts: &mut Facts) {}
    pub(crate) fn stack_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        players_in_game: &[players::PlayerId],
    ) {
    }
    pub(crate) fn pair_facts(
        answers: &rules::Rules,
        facts: &mut Facts,
        card: bevy::prelude::Entity,
        player: players::PlayerId,
    ) {
    }
    pub(crate) fn registry_rules<E: vocabulary::rules::traits::event::Event>(
        answers: &rules::Rules,
        event: &E,
        candidate: &frogmyr::Atom,
        card: &rules::ArgRef,
        holder: &rules::ArgRef,
        program_rules: &mut Vec<frogmyr::Rule>,
        next_hold: &mut usize,
    ) -> Result<bool, legality::TranslationError> {
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::cards;
    use crate::legality;
    use crate::legality::DatalogLegality;
    use crate::players;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use frogmyr::Value;

    #[test]
    fn test_usage() {
        assert_eq!(*legality::PlayDatalog::VIOLATES, "violates");
        assert_eq!(
            legality::PlayDatalog::card_type_name(cards::CardType::Land),
            "Land"
        );
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.pass_priority();
        game.read_rules(|answers, _legal| {
            let facts = DatalogLegality::project_facts(answers, players::PlayerId(*p1));
            assert!(facts.contains(
                &crate::legality::PlayDatalog::OBJECT,
                &[Value::Entity(forest.to_bits())]
            ));
        })
        .unwrap();
    }
}
