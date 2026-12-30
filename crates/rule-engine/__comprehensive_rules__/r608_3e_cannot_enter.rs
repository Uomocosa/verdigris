use bevy::prelude::{MessageReader, Query};

use crate::BATTLEFIELD;
use crate::RESOLUTION_CAUSE;
use crate::STACK;
use crate::cards;
use crate::events;
use crate::rules;
use crate::rust;
use crate::stack;
use crate::zones;

/// 608.3e If a permanent spell resolves but its controller can’t put it onto the battlefield, that
/// player puts it into its owner’s graveyard.
pub fn r608_3e_cannot_enter(
    mut resolutions: MessageReader<stack::Resolution>,
    mut graveyards: zones::MoveAnnouncer,
    cards: Query<(&cards::CardDefinition, &cards::Controller, &zones::InZone)>,
    answers: rules::Rules,
) {
    for resolution in resolutions.read() {
        let spell = **resolution;
        let Ok((definition, controller, in_zone)) = cards.get(spell) else {
            continue;
        };
        if !answers.zones.contains(STACK, **in_zone) {
            continue;
        }
        let is_permanent = !definition.type_line.types.iter().any(|card_type| {
            matches!(
                card_type,
                cards::CardType::Instant | cards::CardType::Sorcery
            )
        });
        if !is_permanent {
            continue;
        }
        let Some(battlefield) = answers.zones.find(BATTLEFIELD, Some(**controller)) else {
            continue;
        };
        let entering = events::MoveToZone {
            exiled_by: None,
            object: spell,
            to: battlefield,
            from: Some(**in_zone),
            cause: RESOLUTION_CAUSE,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
        };
        if !rust::Evaluator::legal(&answers, &entering) {
            graveyards.to_graveyard(spell, RESOLUTION_CAUSE);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn a_permanent_spell_that_cannot_enter_is_put_into_its_owners_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).battlefield([TEST_NO_TOKENS]).mana_pool(mana![1, G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert!(!game.card(bears).is_in(BATTLEFIELD).of(p1));
        assert!(!game.card(bears).is_on_the_stack());
        Ok(())
    }
}
