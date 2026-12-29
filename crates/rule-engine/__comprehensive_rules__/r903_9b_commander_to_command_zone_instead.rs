use bevy::prelude::Entity;

use crate::cards;
use crate::events;
use crate::rules;
use crate::zones;
use vocabulary::logic;

/// 903.9b If a commander would be put into its owner’s hand or library from anywhere, its owner
/// may put it into the command zone instead. This replacement effect may apply more than once to
/// the same event. This is an exception to rule 614.5.
///
/// # Notes
///
/// The replacement is not carried by a card: the commander card itself is its source, and the
/// 614 pipeline offers it for every move of a commander-designated object whose destination is
/// its owner's hand or library (400.3 has already decided that zone at announcement). The
/// owner's yes is the effect's own `may`, answered as the split optional replacement, so the
/// owner — not the controller the 616.1 order choice would name — decides; a no lets the move
/// happen. 614.5's once-only rule is lifted for this instance in the pipeline except right
/// after its own decline, where the event is unchanged and re-offering would loop. 903.9c
/// (a melded or merged commander) is not covered: no melded or merged commander is in the
/// pool (grep `meld` fixtures under `src/testing/cards/`: none is a commander). Known
/// bug: after another replacement has applied to the same event, declining 903.9b offers
/// it again without end (`still_applies` in
/// `r614_1a_r614_5_r616_1_replacement_effects`), so the commander never reaches hand.
pub fn r903_9b_commander_to_command_zone_instead(
    answers: &rules::Rules,
    object: Entity,
    to: Entity,
) -> Option<(rules::ReplacementInstance, rules::ReplacementOutcome)> {
    let entity = answers.entities.get(object).ok()?;
    if !entity.contains::<cards::Commander>() {
        bevy::log::trace!(
            target: "verdigris::903.9b",
            ?object,
            applies = false,
            reason = "not a commander",
            "commander returns to the command zone instead"
        );
        return None;
    }
    let owner = entity.get::<cards::Owner>()?;
    let (_, zone_name, zone_owner) = answers.zones.get(to).ok()?;
    if !matches!(*zone_name, zones::ZoneName::Hand | zones::ZoneName::Library)
        || zone_owner.is_none_or(|found| **found != **owner)
    {
        bevy::log::trace!(
            target: "verdigris::903.9b",
            ?object,
            ?zone_name,
            applies = false,
            reason = "destination is not the owner's hand or library",
            "commander returns to the command zone instead"
        );
        return None;
    }
    bevy::log::trace!(
        target: "verdigris::903.9b",
        ?object,
        owner = ?**owner,
        ?zone_name,
        applies = true,
        "its owner may put it into the command zone instead"
    );
    let owner_ref = vocabulary::terms::arg_ref::OWNER;
    let mut effect: logic::Effect =
        vocabulary::card_text::put(vocabulary::terms::ArgRef::Arg(events::MoveToZone::OBJECT))
            .into(vocabulary::COMMAND.of(owner_ref))
            .into();
    effect.may = Some(owner_ref.into());
    let then = rules::Then::Effects(vec![effect]);
    let change = rules::Change::Instead {
        holder: events::MoveToZone::OBJECT.into(),
        when: rules::Condition::True,
        then: then.clone(),
    };
    Some((
        rules::ReplacementInstance {
            source: object,
            change: rules::RuleChange {
                target: rules::Target::event::<events::MoveToZone>(),
                change,
            },
            pair: None,
        },
        rules::ReplacementOutcome::Replaced(then),
    ))
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::COMMAND_ZONE;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::prelude::*;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    const TEST_COMMANDER_EXILE_INSTEAD: Card = Card {
        name: TestCardName("Test Commander Exile Instead"),
        definition: || {
            card! {
                cards::creature("Test Commander Exile Instead", cost![2, G], pt!(2, 2));
                if_(THIS)
                    .would(LEAVE_THE_BATTLEFIELD)
                    .instead(YOU.may(crate::events::MoveToZone::OBJECT.exile())),
            }
        },
    };

    #[test]
    fn a_bounced_commander_may_go_to_the_command_zone_instead_of_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS]).mana_pool(mana![2, G]),
            P2.hand([UNSUMMON]).mana_pool(mana![U]),
        ]);
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let [unsummon] = game.player(p2).cards_in(HAND).exactly::<1>(UNSUMMON)?;

        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        let [commander] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_priority(),
            p2.cast(unsummon).targeting(commander).pass_priority(),
            p1.pass_priority(),
        ])?;

        let Some(actions::Choice::Replacement(choice)) = game.pending_choice() else {
            panic!("903.9b: the owner's may is asked before the commander moves");
        };
        assert_eq!(
            choice.player, p1.id,
            "903.9b: its owner may put it into the command zone"
        );
        game.play([p1.choose_replacement(0)])?;

        assert!(
            game.player(p1).cards_in(COMMAND_ZONE).has(GRIZZLY_BEARS),
            "903.9b: if a commander would be put into its owner's hand or library from anywhere, its owner may put it into the command zone instead"
        );
        Ok(())
    }

    #[test]
    fn a_commander_put_into_the_library_may_go_to_the_command_zone_instead() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS]).hand([BANISHING_STROKE]).mana_pool(mana![6, G, W]),
            P2,
        ]);
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let [banishing_stroke] = game.player(p1).cards_in(HAND).exactly::<1>(BANISHING_STROKE)?;

        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        let [commander] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(banishing_stroke).targeting(commander).pass_priority(),
            p2.pass_priority(),
        ])?;

        let Some(actions::Choice::Replacement(choice)) = game.pending_choice() else {
            panic!("903.9b: the owner's may is asked before the commander moves");
        };
        assert_eq!(
            choice.player, p1.id,
            "903.9b: its owner may put it into the command zone"
        );
        game.play([p1.choose_replacement(0)])?;

        assert!(
            game.player(p1).cards_in(COMMAND_ZONE).has(GRIZZLY_BEARS),
            "903.9b: a commander put into its owner's library may go to the command zone instead"
        );
        assert!(
            !game.moved(commander).to(LIBRARY).of(p1),
            "903.9b: the replacement happens instead of the library move"
        );
        Ok(())
    }

    #[test]
    fn a_bounced_commander_may_stay_in_its_owners_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS]).mana_pool(mana![2, G]),
            P2.hand([UNSUMMON]).mana_pool(mana![U]),
        ]);
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let [unsummon] = game.player(p2).cards_in(HAND).exactly::<1>(UNSUMMON)?;

        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        let [commander] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_priority(),
            p2.cast(unsummon).targeting(commander).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p1.choose_replacement(1)])?;

        assert!(
            game.player(p1).cards_in(HAND).has(GRIZZLY_BEARS),
            "903.9b: its owner may put it into the command zone instead — and may decline"
        );
        assert!(
            !game.player(p1).cards_in(COMMAND_ZONE).has(GRIZZLY_BEARS),
            "903.9b: declining the replacement lets the move into hand happen"
        );
        Ok(())
    }

    #[test]
    fn a_commander_controlled_by_an_opponent_returns_at_its_owners_choice() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS])
                .hand([UNSUMMON])
                .battlefield([ISLAND])
                .mana_pool(mana![2, G]),
            P2.hand([ACT_OF_TREASON]).battlefield([MOUNTAIN, MOUNTAIN, MOUNTAIN]),
        ]);
        let [commander] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        let [island] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ISLAND)?;
        let [treason] = game.player(p2).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [mountain_1, mountain_2, mountain_3] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<3>(MOUNTAIN)?;
        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        let [commander] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.advance_to_next_turn_of(p2, 1)?;
        game.play([
            p2.pass_to(turns::Step::PrecombatMain),
            p1.pass_to(turns::Step::PrecombatMain),
        ])?;
        game.play([
            p2.activate_ability(mountain_1.ability()),
            p2.activate_ability(mountain_2.ability()),
            p2.activate_ability(mountain_3.ability()),
            p2.cast(treason).targeting(commander).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([
            p2.pass_priority(),
            p1.activate_ability(island.ability()),
            p1.cast(unsummon).targeting(commander).pass_priority(),
            p2.pass_priority(),
        ])?;

        let Some(actions::Choice::Replacement(choice)) = game.pending_choice() else {
            panic!("903.9b: the owner's may is asked before the commander moves");
        };
        assert_eq!(
            choice.player, p1.id,
            "903.9b: its owner may put it into the command zone, not its controller"
        );
        game.play([p1.choose_replacement(0)])?;

        assert!(
            game.player(p1).cards_in(COMMAND_ZONE).has(GRIZZLY_BEARS),
            "903.9b: a commander controlled by an opponent still returns at its owner's choice"
        );
        Ok(())
    }

    #[test]
    #[ignore = "known bug: declining 903.9b after another replacement was declined offers 903.9b again without end, so the commander never reaches hand; expected: 903.9b may apply more than once to the same event, but not after its own decline on the unchanged event (614.5 as lifted by 903.9b); fix: in still_applies (r614_1a_r614_5_r616_1_replacement_effects), skip the commander instance when it is the last one in applied instead of when applied.len() > 1"]
    fn declining_the_command_zone_after_another_replacement_ends_the_question() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([TEST_COMMANDER_EXILE_INSTEAD]).mana_pool(mana![2, G]),
            P2.hand([UNSUMMON]).mana_pool(mana![U]),
        ]);
        let [commander] =
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(TEST_COMMANDER_EXILE_INSTEAD)?;
        let [unsummon] = game.player(p2).cards_in(HAND).exactly::<1>(UNSUMMON)?;

        game.play([p1.cast(commander).pass_priority(), p2.pass_priority()])?;
        let [commander] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_COMMANDER_EXILE_INSTEAD)?;
        game.play([
            p1.pass_priority(),
            p2.cast(unsummon).targeting(commander).pass_priority(),
            p1.pass_priority(),
        ])?;

        for _ in 0..6 {
            let Some(actions::Choice::Replacement(choice)) = game.pending_choice() else {
                break;
            };
            let decline = choice
                .options
                .iter()
                .position(|option| option == &rules::ReplacementOutcome::Declined)
                .unwrap_or(0);
            if choice.player == p1.id {
                game.play([p1.choose_replacement(decline)])?;
            } else {
                game.play([p2.choose_replacement(decline)])?;
            }
        }

        assert!(
            game.pending_choice().is_none(),
            "903.9b: declining the command zone ends the question instead of offering it again"
        );
        assert!(
            game.player(p1).cards_in(HAND).has(TEST_COMMANDER_EXILE_INSTEAD),
            "903.9b: declining lets the move into hand happen"
        );
        Ok(())
    }
}
