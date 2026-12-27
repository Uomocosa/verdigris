use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 506.5. A creature attacks alone if it’s the only creature declared as an attacker during the
/// declare attackers step. A creature is attacking alone if it’s attacking but no other creatures
/// are. A creature blocks alone if it’s the only creature declared as a blocker during the declare
/// blockers step. A creature is blocking alone if it’s blocking but no other creatures are.
///
/// 508.1m Any abilities that trigger on attackers being declared trigger.
///
/// 508.2a Abilities that trigger on a creature attacking trigger only at the point the creature
/// is declared as an attacker. They will not trigger if a creature attacks and then that
/// creature’s characteristics change to match the ability’s trigger condition.
///
/// 508.3a An ability that reads “Whenever [a creature] attacks, . . .” triggers if that creature
/// is declared as an attacker. Similarly, “Whenever [a creature] attacks [a player,
/// planeswalker, or battle], . . .” triggers if that creature is declared as an attacker
/// attacking that player or permanent. Such abilities won’t trigger if a creature is put onto
/// the battlefield attacking.
///
/// # Notes
///
/// Scope: the attacks-alone and blocks-alone declarations of 506.5 are enforced as restrictions.
/// The “blocking alone” half needs a declared-blocker count and a card that cares about it.
///
/// 508.3d An ability that reads “Whenever [a player] attacks, . . .” triggers if one or more
/// creatures that player controls are declared as attackers.
///
/// 508.3e An ability that reads “Whenever [a player] attacks [another player], . . .” triggers if
/// one or more creatures the first player controls are declared as attackers attacking the second
/// player. It won’t trigger if a creature is put onto the battlefield attacking or if a creature
/// attacks a planeswalker or a battle.
///
/// The 508.3d and 508.3e texts are not implemented: no real card with “Whenever a player attacks”
/// exists among the fixtures yet.
pub fn r506_5_r508_1m_r508_2a_r508_3a_attack_triggers(
    mut declared: MessageReader<Did<events::Attack>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    for attack in declared.read() {
        queue.push_provided(&**attack, sources.iter(), &answers);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::ORDER_TRIGGERS;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::SADDLED;
    use crate::actions;
    use crate::cards;
    use crate::cost;
    use crate::counters;
    use crate::events;
    use crate::pt;
    use crate::rules;
    use crate::stack;
    use crate::testing::prelude::enlist;
    use crate::testing::*;
    use crate::turns;

    const TEST_ENLIST_RIDER: Card = Card {
        name: TestCardName("Test Enlist Rider"),
        definition: || {
            cards::creature("Test Enlist Rider", cost![2, R], pt!(3, 3)).keyword(enlist())
        },
    };

    #[test]
    fn an_attack_trigger_waits_on_the_stack_then_pumps_the_attacker() -> TestResult {
        const GOBLIN_WARDRIVER: Card = Card::from_reference(vocabulary::testing::GOBLIN_WARDRIVER);
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([BORDERLAND_MARAUDER]), P2]);
        let [marauder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BORDERLAND_MARAUDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([marauder]),
        ])?;

        assert!(game.trigger_sources().contains(&marauder.into()));
        assert_eq!(game.pt(marauder), Some(pt!(1, 2)));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;

        assert_eq!(game.pt(marauder), Some(pt!(3, 2)));
        assert!(game.card(marauder).is_in(BATTLEFIELD).of(p1));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                GOBLIN_WARDRIVER,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ]),
            P2,
        ]);
        let [wardriver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_WARDRIVER)?;
        let [bears_1, bears_2, bears_3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wardriver, bears_1, bears_2]),
        ])?;

        assert!(game.trigger_sources().contains(&wardriver.into()));
        assert_eq!(game.pt(wardriver), Some(pt!(2, 2)));
        assert_eq!(game.pt(bears_1), Some(pt!(2, 2)));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;

        assert_eq!(game.pt(wardriver), Some(pt!(2, 2)));
        assert_eq!(game.pt(bears_1), Some(pt!(3, 2)));
        assert_eq!(game.pt(bears_2), Some(pt!(3, 2)));
        assert_eq!(game.pt(bears_3), Some(pt!(2, 2)));
        Ok(())
    }

    #[test]
    fn a_pumped_attacker_deals_three_damage_to_the_defending_player() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([BORDERLAND_MARAUDER]), P2]);
        let [marauder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BORDERLAND_MARAUDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([marauder]),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.player(p2).life(), 17);
        Ok(())
    }

    #[test]
    fn an_illegal_declaration_triggers_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BORDERLAND_MARAUDER]),
            P2.battlefield([BORDERLAND_MARAUDER]),
        ]);
        let [marauder] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BORDERLAND_MARAUDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;

        game.act(p1, actions::Action::DeclareAttackers(vec![marauder.into()]))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotAttack {
                attackers: vec![marauder.into()],
                why: vec![
                    actions::DeclarationWhy {
                        creature: Some(marauder.into()),
                        why: rules::Why::NotYours,
                    },
                    actions::DeclarationWhy {
                        creature: Some(marauder.into()),
                        why: rules::Why::Restriction(events::attack::NOT_CONTROLLED),
                    },
                ],
            })
        );
        assert_eq!(game.trigger_sources().len(), 0);
        Ok(())
    }

    #[test]
    fn attacking_with_a_second_creature_does_not_trigger_attacks_alone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([ROGUE_KAVU, GRIZZLY_BEARS]), P2]);
        let [kavu] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_KAVU)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([kavu, bears]),
        ])?;

        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        assert_eq!(game.pt(kavu), Some(pt!(1, 1)));
        Ok(())
    }

    #[test]
    fn an_attacks_alone_trigger_pumps_the_lone_attacker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([ROGUE_KAVU]), P2]);
        let [kavu] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_KAVU)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([kavu]),
        ])?;

        assert!(game.trigger_sources().contains(&kavu.into()));
        assert_eq!(game.pt(kavu), Some(pt!(1, 1)));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;

        assert_eq!(game.pt(kavu), Some(pt!(3, 1)));
        Ok(())
    }

    #[test]
    fn righteous_cause_triggers_once_for_each_attacking_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RIGHTEOUS_CAUSE, GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2,
        ]);
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let [cause] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RIGHTEOUS_CAUSE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1, bears_2]),
        ])?;

        assert_eq!(game.life(p1), 20);
        if let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        {
            assert_eq!(choice.id, ORDER_TRIGGERS);
            let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
            assert_eq!(instances.len(), 2);
            for instance in &instances {
                let trigger = game.get::<stack::PendingTrigger>(*instance).unwrap();
                assert_eq!(trigger.source, Entity::from(cause));
            }
            game.play([p1.order_triggers([instances[0], instances[1]])])?;
        }

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 22);
        Ok(())
    }

    #[test]
    fn righteous_cause_triggers_for_an_opponents_attacking_creature() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([RIGHTEOUS_CAUSE]),
                P2.active().battlefield([GRIZZLY_BEARS]),
            ]);
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.declare_attackers([bears]),
        ])?;

        assert_eq!(game.life(p1), 20);
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert_eq!(game.life(p1), 21);
        Ok(())
    }

    #[test]
    fn exalted_pumps_a_creature_that_attacks_alone_once_per_instance() -> TestResult {
        const AKRASAN_SQUIRE: Card = Card::from_reference(vocabulary::testing::AKRASAN_SQUIRE);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([AKRASAN_SQUIRE, AKRASAN_SQUIRE, GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2,
        ]);
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])?;
        if let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        {
            assert_eq!(choice.id, ORDER_TRIGGERS);
            let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
            assert_eq!(instances.len(), 2);
            game.play([p1.order_triggers([instances[0], instances[1]])])?;
        }
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(game.pt(bears_1), Some(pt!(4, 4)));
        assert_eq!(game.pt(bears_2), Some(pt!(2, 2)));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([AKRASAN_SQUIRE, GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2,
        ]);
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1, bears_2]),
        ])?;
        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        assert!(game.app.world().resource::<actions::PendingChoice>().is_none());
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.pt(bears_1), Some(pt!(2, 2)));
        assert_eq!(game.pt(bears_2), Some(pt!(2, 2)));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                TEST_ATTACK_ALONE,
                AKRASAN_SQUIRE,
                AKRASAN_SQUIRE,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ]),
            P2,
        ]);
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1, bears_2]),
        ])?;
        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("each Bears counts as attacking alone: four exalted triggers to order");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 4);
        game.play([p1.order_triggers([instances[0], instances[1], instances[2], instances[3]])])?;
        for _ in 0..4 {
            game.play([p1.pass_priority(), p2.pass_priority()])?;
        }
        game.tick();
        assert_eq!(game.pt(bears_1), Some(pt!(4, 4)));
        assert_eq!(game.pt(bears_2), Some(pt!(4, 4)));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([AKRASAN_SQUIRE, TEST_ENLIST_RIDER, GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [wolfrider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ENLIST_RIDER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wolfrider, bears]),
        ])?;
        assert!(
            !game.is_attacking(bears),
            "508.1k: no chosen creature becomes attacking while an attack cost is open"
        );
        game.act(p1, actions::Action::Choose(vec![]))?;
        assert!(game.is_attacking(wolfrider) && game.is_attacking(bears));
        let no_triggers: [Entity; 0] = [];
        assert_eq!(
            game.trigger_sources(),
            no_triggers,
            "702.83b: two creatures were declared, so the Bears does not attack alone"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.pt(bears), Some(pt!(2, 2)));
        Ok(())
    }

    #[test]
    fn exalted_on_an_opponents_permanent_does_not_trigger_for_a_lone_attacker() -> TestResult {
        const AKRASAN_SQUIRE: Card = Card::from_reference(vocabulary::testing::AKRASAN_SQUIRE);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([AKRASAN_SQUIRE]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.pt(bears), Some(pt!(2, 2)));
        Ok(())
    }

    #[test]
    fn training_puts_a_counter_on_the_attacker_with_a_greater_power_attacker() -> TestResult {
        const GRYFF_RIDER: Card = Card::from_reference(vocabulary::testing::GRYFF_RIDER);
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRYFF_RIDER, WATCHWOLF]), P2]);
        let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRYFF_RIDER)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rider, wolf]),
        ])?;
        assert!(game.trigger_sources().contains(&rider.into()));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<counters::Counters>(rider).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );

        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([GRYFF_RIDER, GRIZZLY_BEARS, ROGUE_KAVU]), P2]);
        let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRYFF_RIDER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [kavu] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGUE_KAVU)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rider, bears, kavu]),
        ])?;
        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert!(
            game.get::<counters::Counters>(rider)
                .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
        );

        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRYFF_RIDER]), P2]);
        let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRYFF_RIDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rider]),
        ])?;
        assert_eq!(game.trigger_sources(), no_triggers);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert!(
            game.get::<counters::Counters>(rider)
                .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
        );

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRYFF_RIDER, TEST_ENLIST_RIDER, GRIZZLY_BEARS]),
            P2,
        ]);
        let [rider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRYFF_RIDER)?;
        let [wolfrider] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_ENLIST_RIDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rider, wolfrider]),
        ])?;
        assert!(
            !game.is_attacking(rider),
            "508.1k: no chosen creature becomes attacking while an attack cost is open"
        );
        game.act(p1, actions::Action::Choose(vec![]))?;
        assert!(game.is_attacking(rider) && game.is_attacking(wolfrider));
        assert!(
            game.trigger_sources().contains(&rider.into()),
            "702.149a: training triggers: a greater-power creature attacks with the Rider"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<counters::Counters>(rider).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn dethrone_puts_a_counter_only_when_attacking_the_player_with_most_life() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([MARCHESAS_EMISSARY]), P2]);
        let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([emissary]),
        ])?;
        assert!(game.trigger_sources().contains(&emissary.into()));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<counters::Counters>(emissary).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );

        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([MARCHESAS_EMISSARY]), P2.life(10)]);
        let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([emissary]),
        ])?;
        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert!(
            game.get::<counters::Counters>(emissary)
                .is_none_or(|held| held.get(PLUS_ONE_PLUS_ONE) == 0)
        );

        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([MARCHESAS_EMISSARY]), P2.life(25)]);
        let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([emissary]),
        ])?;
        assert!(game.trigger_sources().contains(&emissary.into()));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<counters::Counters>(emissary).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );
        Ok(())
    }

    #[test]
    fn mentor_puts_a_counter_on_a_lesser_power_attacking_target() -> TestResult {
        const SUNHOME_STALWART: Card = Card::from_reference(vocabulary::testing::SUNHOME_STALWART);
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([SUNHOME_STALWART, LLANOWAR_ELVES]), P2]);
        let [stalwart] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SUNHOME_STALWART)?;
        let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([stalwart, elves]),
        ])?;
        assert_eq!(game.target_choice(), Some(pick(1).from([*elves])));
        game.play([TestPlayerActions::of(p1).targeting(elves)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<counters::Counters>(elves).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1)
        );

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SUNHOME_STALWART, GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [stalwart] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SUNHOME_STALWART)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([stalwart, bears, wolf]),
        ])?;
        assert!(game.play([TestPlayerActions::of(p1).targeting(bears)]).is_err());
        assert!(game.play([TestPlayerActions::of(p1).targeting(wolf)]).is_err());
        Ok(())
    }

    #[test]
    fn melee_pumps_for_each_opponent_attacked() -> TestResult {
        const WINGS_OF_THE_GUARD: Card =
            Card::from_reference(vocabulary::testing::WINGS_OF_THE_GUARD);
        const ADRIANA_CAPTAIN_OF_THE_GUARD: Card =
            Card::from_reference(vocabulary::testing::ADRIANA_CAPTAIN_OF_THE_GUARD);
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([WINGS_OF_THE_GUARD]), P2]);
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WINGS_OF_THE_GUARD)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wings]),
        ])?;
        assert!(game.trigger_sources().contains(&wings.into()));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(game.pt(wings), Some(pt!(2, 2)));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WINGS_OF_THE_GUARD, GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2,
        ]);
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WINGS_OF_THE_GUARD)?;
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wings, bears_1, bears_2]),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(game.pt(wings), Some(pt!(2, 2)));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WINGS_OF_THE_GUARD, ADRIANA_CAPTAIN_OF_THE_GUARD]),
            P2,
        ]);
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WINGS_OF_THE_GUARD)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wings]),
        ])?;
        let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
            panic!("expected P1 to order the two melee triggers (603.3b)");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(
            instances.len(),
            2,
            "702.121b: Wings' own melee and the melee Adriana gives it each trigger"
        );
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        let wings_entity: Entity = wings.into();
        assert_eq!(
            game.trigger_sources().iter().filter(|source| **source == wings_entity).count(),
            2
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(
            game.pt(wings),
            Some(pt!(3, 3)),
            "1/1 with two melee instances, one opponent attacked: +1/+1 each"
        );
        Ok(())
    }

    #[test]
    fn a_saddled_jaguar_gets_plus_two_plus_two_when_it_attacks_and_an_unsaddled_one_does_not()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([ALACRIAN_JAGUAR]), P2]);
        let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([jaguar]),
        ])?;
        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(game.pt(jaguar), Some(pt!(4, 4)));

        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([ALACRIAN_JAGUAR, GRIZZLY_BEARS]), P2]);
        let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.activate_ability(jaguar.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert!(
            game.get::<cards::Designations>(jaguar).is_some_and(|held| held.contains(SADDLED)),
            "702.171a: the Jaguar is saddled before it attacks"
        );
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([jaguar]),
        ])?;
        assert!(game.trigger_sources().contains(&jaguar.into()));
        assert_eq!(game.pt(jaguar), Some(pt!(4, 4)));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(game.pt(jaguar), Some(pt!(6, 6)));
        Ok(())
    }

    #[test]
    #[ignore = "needs 802.2 multi-defender: declare attackers takes one defending player"]
    fn melee_counts_each_opponent_attacked_this_combat() -> TestResult {
        const WINGS_OF_THE_GUARD: Card =
            Card::from_reference(vocabulary::testing::WINGS_OF_THE_GUARD);
        let (mut game, [p1, p2, p3]) =
            MockGame::new([P1.battlefield([WINGS_OF_THE_GUARD]), P2, P3]);
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WINGS_OF_THE_GUARD)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p3.pass_to(turns::Step::DeclareAttackers),
            p1.choose_defending_player(p2),
        ])?;
        game.play([p1.declare_attackers([wings])])?;
        game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;
        assert_eq!(game.pt(wings), Some(pt!(3, 2)));
        Ok(())
    }
}
