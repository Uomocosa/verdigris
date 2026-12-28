use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;

/// 607.2a
///
/// If an object has an activated or triggered ability printed on it that instructs a player to
/// exile one or more cards and an ability printed on it that refers either to “the exiled cards” or
/// to cards “exiled with [this object],” these abilities are linked. The second ability refers only
/// to cards in the exile zone that were put there as a result of an instruction to exile them in
/// the first ability.
///
/// # See also
///
/// 607.1. An object may have two abilities printed on it such that one of them causes actions to be
/// taken or objects or players to be affected and the other one directly refers to those actions,
/// objects, or players. If so, these two abilities are linked: the second refers only to actions
/// that were taken or objects or players that were affected by the first, and not by any other
/// ability.
///
/// 406.6. An object may have one ability printed on it that causes one or more cards to be exiled,
/// and another ability that refers either to “the exiled cards” or to cards “exiled with [this
/// object].” These abilities are linked: the second refers only to cards that have been exiled due
/// to the first. See rule 607, “Linked Abilities.”
///
/// # Notes
///
/// 607.3. If, within a pair of linked abilities, one ability refers to a single object as “the
/// exiled card,” “a card exiled with [this object],” or a similar phrase, and the other ability has
/// exiled multiple cards (usually because it was copied), the ability refers to each of the exiled
/// cards. If that ability performs any actions on “the” card, it performs that action on each
/// exiled card.
///
/// `LinkedObjects` keeps every card a linked ability exiled, but a copied trigger cannot
/// be played yet, so several cards from one pair cannot arise. Even then, returning “the
/// exiled card” would not perform the action on each: `owner_of_linked` resolves to no
/// player unless every linked card has the same owner, so cards of different owners would
/// return nothing, and same-owner cards would return the first only (the returning `put`
/// moves the first referenced object).
///
/// 607.1 and 607.2a, “the exiled card” (`the_exiled_card()`, champion): the exile records the
/// object and the pair that exiled the card (`ExileLink`); the second ability reads the cards
/// recorded for its own source and pair. Known gaps:
/// - 607.2a “... the second ability refers only to ...” holds only when the referring ability is
///   printed after the exiling one, or is numbered before it (keyword abilities are appended after
///   printed ones, so a printed watcher of a keyword's exile is numbered first): such a referrer
///   joins the first pair opened on the object (`with_keyword_abilities`), which is wrong when the
///   object opens several pairs.
/// - Two pairs on one object: each keyword instance and printed pair takes the next number of that
///   object's list (`with_keyword_abilities`), so the pairs cannot share one. No card in the pool
///   has two exile/return pairs on one object, and no action gives an object a second champion
///   (`champion_each_of_two_heroes…` covers two Heroes, two objects). Not tested: record it when a
///   card needs it.
/// - Abilities granted by an effect (`GainAbilities`) are not numbered: a pair granted to an object
///   is not linked (607.5 wants a fresh number per grant).
/// - Madness and a second exile replacement on one card (by reading, no pool card): the madness
///   trigger joins the last pair opened (`with_keyword_abilities`), not madness's own, so it would
///   not trigger. 702.35a: "When this card is exiled this way, its owner may cast it by paying
///   [cost]", where "this way" is the exile madness itself made.
pub fn r607_2a_linked_abilities() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::LinkObjects>::resolved_by(link_objects).chain()
}

fn link_objects(
    mut linking: MessageReader<Resolve<events::LinkObjects>>,
    mut did: MessageWriter<Did<events::LinkObjects>>,
    mut commands: Commands,
    mut linked: Query<&mut cards::LinkedObjects>,
) {
    for event in linking.read() {
        bevy::log::trace!(
            target: "verdigris::607.2a",
            object = ?event.object,
            to = ?event.to,
            designation = ?event.designation,
            "linking the exiled card to the object that exiled it"
        );
        link(
            &mut commands,
            &mut linked,
            event.object,
            event.designation,
            event.to,
        );
        link(
            &mut commands,
            &mut linked,
            event.to,
            event.designation,
            event.object,
        );
        did.write(Did(**event));
    }
}

fn link(
    commands: &mut Commands,
    linked: &mut Query<&mut cards::LinkedObjects>,
    object: Entity,
    designation: vocabulary::terms::Designation,
    to: Entity,
) {
    if let Ok(mut held) = linked.get_mut(object) {
        held.link(designation, to);
    } else {
        let mut held = cards::LinkedObjects::default();
        held.link(designation, to);
        commands.entity(object).insert(held);
    }
}

#[cfg(test)]
mod tests {
    use crate::EXILE;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn the_exiled_card_returns_to_the_battlefield_under_its_owners_control_when_journey_to_nowhere_leaves()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JOURNEY_TO_NOWHERE]).mana_pool(mana![1, W]),
            P2.battlefield([GRIZZLY_BEARS]).hand([DEMYSTIFY]).mana_pool(mana![W, W]),
        ]);
        let [journey] = game.player(p1).cards_in(HAND).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [demystify] = game.player(p2).cards_in(HAND).exactly::<1>(DEMYSTIFY)?;
        game.play([p1.cast(journey).pass_priority(), p2.pass_priority()])?;
        let [journey] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        game.play([
            p1.pass_priority(),
            p2.cast(demystify).targeting(journey).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(journey).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [returned] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.moved(bears).to(BATTLEFIELD).of(p2));
        assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(GRIZZLY_BEARS));
        let _ = returned;
        Ok(())
    }

    #[test]
    fn nothing_returns_when_journey_to_nowhere_leaves_before_its_enter_trigger_resolves()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JOURNEY_TO_NOWHERE]).mana_pool(mana![1, W]),
            P2.battlefield([GRIZZLY_BEARS]).hand([DEMYSTIFY]).mana_pool(mana![W, W]),
        ]);
        let [journey] = game.player(p1).cards_in(HAND).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [demystify] = game.player(p2).cards_in(HAND).exactly::<1>(DEMYSTIFY)?;
        game.play([p1.cast(journey).pass_priority(), p2.pass_priority()])?;
        let [journey] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.cast(demystify).targeting(journey).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(journey).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        assert!(game.player(p2).cards_in(BATTLEFIELD).has_no(GRIZZLY_BEARS));
        Ok(())
    }

    #[test]
    fn the_exiled_card_is_not_returned_after_it_left_exile() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JOURNEY_TO_NOWHERE]).mana_pool(mana![1, W]),
            P2.battlefield([GRIZZLY_BEARS])
                .hand([DEMYSTIFY, PULL_FROM_ETERNITY])
                .mana_pool(mana![W, W]),
        ]);
        let [journey] = game.player(p1).cards_in(HAND).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [demystify] = game.player(p2).cards_in(HAND).exactly::<1>(DEMYSTIFY)?;
        let [pull] = game.player(p2).cards_in(HAND).exactly::<1>(PULL_FROM_ETERNITY)?;
        game.play([p1.cast(journey).pass_priority(), p2.pass_priority()])?;
        let [journey] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        let [exiled] = game.player(p2).cards_in(EXILE).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_priority(),
            p2.cast(pull).targeting(exiled).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        let [buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [pull_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(PULL_FROM_ETERNITY)?;
        game.play([p2.arrange_graveyard([buried, pull_buried])])?;
        game.play([
            p1.pass_priority(),
            p2.cast(demystify).targeting(journey).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(journey).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.player(p2).cards_in(BATTLEFIELD).has_no(GRIZZLY_BEARS));
        assert!(game.player(p2).cards_in(GRAVEYARD).has(GRIZZLY_BEARS));
        Ok(())
    }

    #[test]
    fn each_of_two_journeys_returns_only_its_own_exiled_card() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JOURNEY_TO_NOWHERE, JOURNEY_TO_NOWHERE]).mana_pool(mana![1, W, 1, W]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([DEMYSTIFY, DEMYSTIFY])
                .mana_pool(mana![W, W, W, W]),
        ]);
        let [first_journey_card, second_journey_card] =
            game.player(p1).cards_in(HAND).exactly::<2>(JOURNEY_TO_NOWHERE)?;
        let [first_bears, second_bears] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let [first_demystify, second_demystify] =
            game.player(p2).cards_in(HAND).exactly::<2>(DEMYSTIFY)?;
        game.play([
            p1.cast(first_journey_card).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [first_journey] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        game.play([
            TestPlayerActions::of(p1).targeting(first_bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(first_bears).to(EXILE).of(p2));
        game.play([
            p1.cast(second_journey_card).pass_priority(),
            p2.pass_priority(),
        ])?;
        let journeys = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(JOURNEY_TO_NOWHERE)?;
        let second_journey = journeys
            .iter()
            .find(|journey| **journey != first_journey)
            .copied()
            .expect("the second Journey");
        game.play([
            TestPlayerActions::of(p1).targeting(second_bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(second_bears).to(EXILE).of(p2));
        game.play([
            p1.pass_priority(),
            p2.cast(first_demystify).targeting(first_journey).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(first_bears).to(BATTLEFIELD).of(p2));
        assert!(game.moved(second_bears).to(EXILE).of(p2));
        assert!(game.card(second_journey).is_in(BATTLEFIELD).of(p1));
        game.play([
            p1.pass_priority(),
            p2.cast(second_demystify).targeting(second_journey).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(second_bears).to(BATTLEFIELD).of(p2));
        Ok(())
    }

    #[test]
    fn a_token_journey_returns_its_exiled_card_when_it_leaves_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([JOURNEY_TO_NOWHERE])
                .hand([REPLICATION_TECHNIQUE])
                .mana_pool(mana![4, U]),
            P2.battlefield([GRIZZLY_BEARS, FOREST]).hand([DEMYSTIFY]).mana_pool(mana![W, W]),
        ]);
        let [real_journey] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [demystify] = game.player(p2).cards_in(HAND).exactly::<1>(DEMYSTIFY)?;
        game.play([
            p1.cast(technique).targeting(real_journey).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.accept()])?;
        game.play([
            p1.accept(),
            TestPlayerActions::of(p1).targeting(real_journey),
            p2.accept(),
            TestPlayerActions::of(p2).targeting(forest),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let journeys = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(JOURNEY_TO_NOWHERE)?;
        let token_journey = journeys
            .iter()
            .find(|journey| game.has::<cards::Token>(**journey))
            .copied()
            .expect("the token Journey");
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        game.play([
            p1.pass_priority(),
            p2.cast(demystify).targeting(token_journey).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(BATTLEFIELD).of(p2));
        assert!(game.card(real_journey).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn mistbind_clique_taps_all_lands_the_target_player_controls() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MISTBIND_CLIQUE]).mana_pool(mana![3, U]).battlefield([BITTERBLOSSOM, FOREST]),
            P2.battlefield([FOREST, FOREST]),
        ]);
        let [clique_card] = game.player(p1).cards_in(HAND).exactly::<1>(MISTBIND_CLIQUE)?;
        let [own_faerie] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BITTERBLOSSOM)?;
        let [own_forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [foe_forest_1, foe_forest_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
        game.play([p1.cast(clique_card).pass_priority(), p2.pass_priority()])?;
        for _ in 0..30 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority_all()?;
            game.tick();
        }
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        assert!(game.moved(own_faerie).to(EXILE).of(p1));
        for _ in 0..30 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority_all()?;
            game.tick();
        }
        game.play([
            TestPlayerActions::of(p1).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.is_tapped(foe_forest_1),
            "702.72c trigger taps the target player's lands"
        );
        assert!(
            game.is_tapped(foe_forest_2),
            "702.72c trigger taps the target player's lands"
        );
        assert!(
            !game.is_tapped(own_forest),
            "the other player's lands stay untapped"
        );
        Ok(())
    }
}
