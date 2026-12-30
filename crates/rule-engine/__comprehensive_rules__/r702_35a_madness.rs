use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, MessageReader, Query};

use crate::Did;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;
use magic_vocabulary::terms;

/// 702.35a Madness is a keyword that represents two abilities. The first is a static ability
/// that functions while the card with madness is in a player’s hand. The second is a triggered
/// ability that functions when the first ability is applied. “Madness [cost]” means “If a
/// player would discard this card, that player discards it, but exiles it instead of putting
/// it into their graveyard” and “When this card is exiled this way, its owner may cast it by
/// paying [cost] rather than paying its mana cost. If that player doesn’t, they put this card
/// into their graveyard.”
///
/// # See also
///
/// 607.2b If an object has an ability printed on it that generates a replacement effect which
/// causes one or more cards to be exiled and an ability printed on it that refers either to “the
/// exiled cards” or to cards “exiled with [this object],” these abilities are linked. The second
/// ability refers only to cards in the exile zone that were put there as a direct result of a
/// replacement event caused by the first ability. See rule 614, “Replacement Effects.”
///
/// 702.35b Casting a spell using its madness ability follows the rules for paying alternative
/// costs in rules 601.2b and 601.2f–h.
///
/// 702.35c After resolving a madness triggered ability, if the exiled card wasn’t cast and was
/// moved to a public zone, effects referencing the discarded card can find that card. See
/// rule 400.7k.
///
/// # Notes
///
/// The keyword is built in `magic_vocabulary::keywords::r702_35a_madness`: the replacement exiles
/// and opens a linked pair (607.2b), the trigger joins it with the `this_way()` the `.when_you_do`
/// builder adds, and its “may cast” falls back to the graveyard. Declining runs that fallback
/// as the trigger resolves. The system below is the same “If that player doesn’t” part for a
/// cast that starts and is undone (732.1): the fallback effect rides on the cast's cost
/// (`ActionCost::otherwise`), and this system performs it when the outcome reports no cast,
/// if the card is still where the cost takes it from (603.7c). It reads every such outcome,
/// whichever step reports it.
///
/// 702.35c is not implemented: see the keyword's notes.
pub fn r702_35a_madness() -> ScheduleConfigs<ScheduleSystem> {
    put_the_not_cast_card_into_the_graveyard.into_configs()
}

fn put_the_not_cast_card_into_the_graveyard(
    mut outcomes: MessageReader<Did<events::CastDuringResolution>>,
    mut commands: Commands,
    answers: rules::Rules,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    left: Query<&zones::LeftZone>,
    spell_outcomes: Query<&stack::CastDuringResolutionOutcome>,
) {
    for Did(outcome) in outcomes.read() {
        let terms::Payment::Instead(cost) = &outcome.payment else {
            continue;
        };
        let mut card = outcome.card;
        if !in_zones
            .get(card)
            .is_ok_and(|zone| cost.from.is_some_and(|from| lookup.contains(from, **zone)))
        {
            let returned = left
                .get(card)
                .ok()
                .filter(|spell| {
                    spell_outcomes.get(***spell).is_ok_and(|found| found.card == outcome.card)
                })
                .and_then(|spell| left.get(**spell).ok())
                .map(|next| **next);
            card = returned.unwrap_or(card);
        }
        let still_there = in_zones
            .get(card)
            .is_ok_and(|zone| cost.from.is_some_and(|from| lookup.contains(from, **zone)));
        let Some(otherwise) = &cost.otherwise else {
            continue;
        };
        if outcome.cast || !still_there {
            continue;
        }
        let Ok(destination) = in_zones.get(card).map(|zone| **zone) else {
            continue;
        };
        let moved = events::MoveToZone {
            object: card,
            to: destination,
            from: None,
            cause: outcome.cause,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            library_position: None,
            then: None,
            exiled_by: None,
        };
        let mut context = rules::EffectContext::for_event(&moved, &answers, &[], &[]);
        context.source = outcome.source;
        context.controller = outcome.player;
        context.cause = outcome.cause;
        rules::EffectPerformer.perform_and_write(otherwise, &context, &mut commands, &[]);
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use crate::{EXILE, GRAVEYARD, HAND};

    #[test]
    fn a_discarded_madness_card_is_exiled_instead_and_its_trigger_puts_it_into_the_graveyard()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MIND_ROT]).mana_pool(mana![2, B]),
            P2.hand([FIERY_TEMPER, GRIZZLY_BEARS, MURDER]),
        ]);
        let [mind_rot] = game.player(p1).cards_in(HAND).exactly::<1>(MIND_ROT)?;
        let [temper] = game.player(p2).cards_in(HAND).exactly::<1>(FIERY_TEMPER)?;
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(mind_rot).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p2.discard([temper, bears])])?;
        game.tick();
        game.tick();

        assert!(
            game.did_rows::<events::Discard>().iter().any(|row| row.arg == *events::Discard::CARDS),
            "702.35a: the card is still discarded (701.9a)",
        );
        assert!(
            game.moved(temper).to(EXILE).of(p2),
            "702.35a: exiled instead of put into the graveyard"
        );
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.player(p2).cards_in(HAND).has(MURDER));
        assert_eq!(
            game.stack().count(),
            1,
            "702.35a: the madness trigger waits on the stack"
        );
        let [trigger] = game.stack().exactly_trigger::<1>(FIERY_TEMPER.trigger())?;
        assert_eq!(
            game.get::<cards::Controller>(trigger).map(|c| *c),
            Some(p2.id),
            "603.3a: the trigger is under its owner's control"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.pending_choice().is_some(),
            "702.35a: the owner's may is asked as the trigger resolves"
        );
        game.play([p2.decline()])?;

        assert!(
            game.moved(temper).to(GRAVEYARD).of(p2),
            "702.35a: not cast, the owner puts it into their graveyard"
        );
        Ok(())
    }
}
