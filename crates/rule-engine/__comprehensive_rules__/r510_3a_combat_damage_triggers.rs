use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 510.3a Any abilities that triggered on damage being dealt or while state-based actions are
/// performed afterward are put onto the stack before the active player gets priority; the order in
/// which they triggered doesn’t matter. (See rule 603, “Handling Triggered Abilities.”)
pub fn r510_3a_combat_damage_triggers(
    mut dealt: MessageReader<Did<events::DealDamage>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    for damage in dealt.read() {
        queue.push_provided(&**damage, sources.iter(), &answers);
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::RENOWNED;
    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn an_unblocked_thief_draws_a_card_once_its_trigger_resolves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([SCROLL_THIEF]), P2]);
        let [thief] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SCROLL_THIEF)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([thief]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 19);
        assert!(game.trigger_sources().contains(&thief.into()));
        assert_eq!(game.player(p1).cards_in(HAND).count(), 0);

        game.play([p2.pass_priority()])?;

        assert_eq!(game.player(p1).cards_in(HAND).count(), 1);

        Ok(())
    }

    #[test]
    fn renown_puts_one_counter_on_a_creature_dealing_combat_damage_to_a_player_once() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TOPAN_FREEBLADE, TUNDRA]).hand([UNSUMMON]),
            P2,
        ]);
        let [freeblade] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOPAN_FREEBLADE)?;
        let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([freeblade]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;
        assert!(game.trigger_sources().contains(&freeblade.into()));
        game.play([p2.pass_priority()])?;
        assert_eq!(
            game.get::<counters::Counters>(freeblade).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );
        assert!(
            game.get::<cards::Designations>(freeblade).is_some_and(|held| held.contains(RENOWNED))
        );

        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([freeblade]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 15);
        assert_eq!(
            game.get::<counters::Counters>(freeblade).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );
        assert!(!game.trigger_sources().contains(&freeblade.into()));

        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        game.play([
            p1.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::Blue)))
                .cast(unsummon)
                .targeting(freeblade)
                .pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(freeblade).to(HAND).of(p1));
        assert!(game.get::<cards::Designations>(freeblade).is_none());
        Ok(())
    }

    #[test]
    fn conclave_sledge_captains_printed_ability_puts_that_many_counters_for_combat_damage_dealt()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([CONCLAVE_SLEDGE_CAPTAIN]), P2]);
        let [captain] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CONCLAVE_SLEDGE_CAPTAIN)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([captain]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 16);
        assert!(game.trigger_sources().contains(&captain.into()));
        game.play([p2.pass_priority()])?;
        assert_eq!(
            game.get::<counters::Counters>(captain).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(4),
            "510.2/603.2: the printed ability puts that many (4) counters on it"
        );
        Ok(())
    }

    #[test]
    fn poisonous_creature_gives_poison_counters_when_its_combat_damage_trigger_resolves()
    -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([VIRULENT_SLIVER, WOODLAND_CHANGELING]), P2]);
        let [sliver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(VIRULENT_SLIVER)?;
        let [changeling] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOODLAND_CHANGELING)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([sliver, changeling]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 17);
        let instances: Vec<_> = game
            .pending_choice()
            .and_then(|choice| match choice {
                actions::Choice::Pick(pick) => {
                    pick.fixed().map(|set| set.iter().copied().collect())
                }
                _ => None,
            })
            .unwrap_or_default();
        assert_eq!(
            instances.len(),
            2,
            "603.3b: P1 orders both poisonous triggers"
        );
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        assert!(game.trigger_sources().contains(&sliver.into()));
        assert!(game.trigger_sources().contains(&changeling.into()));
        game.play([p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let mut expected = counters::Counters::default();
        expected.add(counters::POISON, 2);
        assert_eq!(game.get::<counters::Counters>(p2), Some(expected));
        Ok(())
    }

    #[test]
    fn a_blocked_thief_dealing_damage_only_to_its_blocker_triggers_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SCROLL_THIEF]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [thief] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SCROLL_THIEF)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([thief]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(bears, thief)]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 20);
        assert_eq!(game.trigger_sources().len(), 0);
        assert_eq!(game.player(p1).cards_in(HAND).count(), 0);
        Ok(())
    }

    #[test]
    fn ingest_exiles_the_top_card_of_the_damaged_players_library_when_it_resolves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CULLING_DRONE]),
            P2.library([GRIZZLY_BEARS, FOREST]),
        ]);
        let [drone] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CULLING_DRONE)?;
        let [bears] = game.player(p2).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([drone]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 18);
        assert!(game.trigger_sources().contains(&drone.into()));
        game.play([p2.pass_priority()])?;
        assert!(game.moved(bears).to(EXILE).of(p2));
        assert!(game.player(p2).cards_in(LIBRARY).has(FOREST));
        assert!(!game.player(p2).cards_in(LIBRARY).has(GRIZZLY_BEARS));
        Ok(())
    }

    #[test]
    fn ingest_with_an_empty_library_leaves_the_drone_on_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([CULLING_DRONE]), P2.empty_library()]);
        let [drone] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CULLING_DRONE)?;
        assert_eq!(game.player(p2).cards_in(LIBRARY).count(), 0);
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([drone]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.player(p1).cards_in(BATTLEFIELD).has(CULLING_DRONE));
        assert_eq!(game.player(p2).cards_in(EXILE).count(), 0);
        Ok(())
    }

    #[test]
    fn stinkweed_imp_destroys_the_creature_it_damages_in_combat() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([STINKWEED_IMP]),
            P2.battlefield([WIND_DRAKE]),
        ]);
        let [imp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(STINKWEED_IMP)?;
        let [drake] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([imp]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(drake, imp)]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(drake).to(GRAVEYARD).of(p2));
        Ok(())
    }
}
