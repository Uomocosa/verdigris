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
    use bevy::prelude::Entity;

    use crate::EXILE;
    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};
    use vocabulary::card;
    use vocabulary::cost;
    use vocabulary::prelude::{FAERIE, champion, creature, pt, subtype, whenever};
    use vocabulary::{CHAMPIONED, YOU};

    #[test]
    fn champion_exiles_another_creature_you_control_and_returns_it_when_it_leaves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CHANGELING_HERO]).mana_pool(mana![4, W]).battlefield([
                GRIZZLY_BEARS,
                WATCHWOLF,
                SOUL_WARDEN,
            ]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
        let Some(actions::Choice::Pick(order)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to order the Hero's two triggers");
        };
        assert_eq!(order.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = order.fixed().unwrap().iter().copied().collect();
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.target_choice().is_none());
        game.play([p1.accept()])?;
        game.play([p1.choose([bears])])?;
        assert!(game.moved(bears).to(EXILE).of(p1));
        assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));
        let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHANGELING_HERO)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(hero).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(hero).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(BATTLEFIELD).of(p1));
        assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn champion_declining_to_exile_sacrifices_the_hero() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CHANGELING_HERO]).mana_pool(mana![4, W]).battlefield([GRIZZLY_BEARS]),
            P2,
        ]);
        let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;
        assert!(game.moved(hero_card).to(GRAVEYARD).of(p1));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        assert!(game.player(p1).cards_in(EXILE).has_no(GRIZZLY_BEARS));
        Ok(())
    }

    #[test]
    fn champion_with_nothing_to_exile_sacrifices_the_hero_without_a_may() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([CHANGELING_HERO]).mana_pool(mana![4, W]), P2]);
        let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
        game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.app
                .world()
                .get_resource::<actions::PendingChoice>()
                .is_some_and(|pending| pending.is_none()),
            "118.12a: with nothing to exile, no may is offered and the Hero is sacrificed"
        );
        assert!(game.moved(hero_card).to(GRAVEYARD).of(p1));
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 0);
        Ok(())
    }

    #[test]
    fn champion_nothing_returns_when_the_hero_leaves_before_its_enter_ability_resolves()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CHANGELING_HERO]).mana_pool(mana![4, W]).battlefield([GRIZZLY_BEARS]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
        let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHANGELING_HERO)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(hero).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(hero).to(GRAVEYARD).of(p1));
        for _ in 0..30 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority_all()?;
            game.tick();
        }
        game.play([p1.accept()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(EXILE).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(GRIZZLY_BEARS));
        Ok(())
    }

    #[test]
    fn champion_each_of_two_heroes_returns_only_its_own_exiled_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CHANGELING_HERO, CHANGELING_HERO])
                .mana_pool(mana![4, W, 4, W])
                .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2.hand([MURDER, MURDER]).mana_pool(mana![1, B, B, 1, B, B]),
        ]);
        let [first_hero_card, second_hero_card] =
            game.player(p1).cards_in(HAND).exactly::<2>(CHANGELING_HERO)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let [first_murder, second_murder] = game.player(p2).cards_in(HAND).exactly::<2>(MURDER)?;
        game.play([p1.cast(first_hero_card).pass_priority(), p2.pass_priority()])?;
        let [first_hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHANGELING_HERO)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([p1.choose([bears])])?;
        assert!(game.moved(bears).to(EXILE).of(p1));
        game.play([
            p1.cast(second_hero_card).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([p1.choose([wolf])])?;
        assert!(game.moved(wolf).to(EXILE).of(p1));
        let heroes = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(CHANGELING_HERO)?;
        let hero_1 = first_hero;
        let hero_2 =
            heroes.iter().find(|hero| **hero != first_hero).copied().expect("the second Hero");
        game.play([
            p1.pass_priority(),
            p2.cast(first_murder).targeting(hero_1).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(hero_1).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let bears_back = game.moved(bears).to(BATTLEFIELD).of(p1);
        let wolf_back = game.moved(wolf).to(BATTLEFIELD).of(p1);
        assert!(
            bears_back ^ wolf_back,
            "only the murdered Hero's card returns: bears_back={bears_back} wolf_back={wolf_back}"
        );
        game.play([
            p1.pass_priority(),
            p2.cast(second_murder).targeting(hero_2).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(BATTLEFIELD).of(p1));
        assert!(game.moved(wolf).to(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn champion_returns_a_stolen_creature_under_its_owners_control() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ACT_OF_TREASON, CHANGELING_HERO]).mana_pool(mana![2, R, 4, W]),
            P2.battlefield([GRIZZLY_BEARS]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [hero_card] = game.player(p1).cards_in(HAND).exactly::<1>(CHANGELING_HERO)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p1.cast(treason).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        game.play([p1.cast(hero_card).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHANGELING_HERO)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(hero).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(hero).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(BATTLEFIELD).of(p2));
        assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(GRIZZLY_BEARS));
        Ok(())
    }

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

    const TEST_CHAMPIONED_FAERIE_WATCHER: Card = Card {
        name: TestCardName("Test Championed Faerie Watcher"),
        definition: || {
            card! {
                cards::creature("Test Championed Faerie Watcher", cost![1, U], pt!(2, 2));
                champion(creature() & subtype(FAERIE)),
                whenever((creature() & subtype(FAERIE)).provided(CHAMPIONED), |_| {
                    YOU.gain_life(1)
                }),
            }
        },
    };

    #[test]
    fn a_faerie_championed_with_this_creature_triggers_it_but_a_journey_exile_does_not()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TEST_CHAMPIONED_FAERIE_WATCHER, JOURNEY_TO_NOWHERE])
                .mana_pool(mana![1, U, 1, W])
                .battlefield([LATCHKEY_FAERIE]),
            P2.battlefield([LATCHKEY_FAERIE]),
        ]);
        let [watcher_card] =
            game.player(p1).cards_in(HAND).exactly::<1>(TEST_CHAMPIONED_FAERIE_WATCHER)?;
        let [journey_card] = game.player(p1).cards_in(HAND).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        let [own_faerie] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
        let [other_faerie] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
        game.play([p1.cast(watcher_card).pass_priority(), p2.pass_priority()])?;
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
            if game.stack().count() == 0 && game.pending_choice().is_none() {
                break;
            }
            game.pass_priority_all()?;
            game.tick();
        }
        assert_eq!(
            game.life(p1),
            21,
            "702.72c: its own champion exile triggers it"
        );
        game.play([p1.cast(journey_card).pass_priority(), p2.pass_priority()])?;
        let [journey] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(JOURNEY_TO_NOWHERE)?;
        let _ = journey;
        game.play([
            TestPlayerActions::of(p1).targeting(other_faerie).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(other_faerie).to(EXILE).of(p2));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.life(p1),
            21,
            "702.72c: a Faerie exiled by Journey to Nowhere is not championed with it"
        );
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
