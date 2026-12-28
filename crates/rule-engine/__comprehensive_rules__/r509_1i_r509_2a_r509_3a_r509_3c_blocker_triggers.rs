use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 509.1i Any abilities that trigger on blockers being declared trigger. See rule 509.2a for
/// more information.
///
/// 509.2a Any abilities that triggered on blockers being declared or that triggered during the
/// process described in rule 509.1 are put onto the stack before the active player gets
/// priority; the order in which they triggered doesn’t matter. (See rule 603, “Handling
/// Triggered Abilities.”)
///
/// 509.3a An ability that reads “Whenever [a creature] blocks, . . .” generally triggers only
/// once each combat for that creature, even if it blocks multiple creatures. It triggers if the
/// creature is declared as a blocker. It will also trigger if that creature becomes a blocker
/// as the result of an effect, but only if it wasn’t a blocking creature at that time. (See
/// rule 509.1g.) It won’t trigger if the creature is put onto the battlefield blocking.
///
/// 509.3c An ability that reads “Whenever [a creature] becomes blocked, . . .” generally
/// triggers only once each combat for that creature, even if it’s blocked by multiple
/// creatures. It will trigger if that creature becomes blocked by at least one creature
/// declared as a blocker. It will also trigger if that creature becomes blocked by an effect
/// or by a creature that’s put onto the battlefield as a blocker, but only if the attacking
/// creature was an unblocked creature at that time. (See rule 509.1h.)
pub fn r509_1i_r509_2a_r509_3a_r509_3c_blocker_triggers(
    mut became_blocking: MessageReader<Did<events::BecomeBlocking>>,
    mut became_blocked: MessageReader<Did<events::BecomeBlocked>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    for blocking in became_blocking.read() {
        queue.push_provided(&**blocking, sources.iter(), &answers);
    }
    for blocked in became_blocked.read() {
        queue.push_provided(&**blocked, sources.iter(), &answers);
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::pt;
    use crate::testing::*;
    use crate::turns;

    const DEVOTED_RETAINER: Card = Card::from_reference(vocabulary::testing::DEVOTED_RETAINER);
    const FROST_GIANT: Card = Card::from_reference(vocabulary::testing::FROST_GIANT);
    const KHENRA_ETERNAL: Card = Card::from_reference(vocabulary::testing::KHENRA_ETERNAL);
    const MTENDA_HERDER: Card = Card::from_reference(vocabulary::testing::MTENDA_HERDER);

    #[test]
    fn a_blocker_triggers_then_grows_once_the_trigger_resolves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, KHENRA_ETERNAL]),
            P2.battlefield([CHUB_TOAD, GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [khenra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KHENRA_ETERNAL)?;
        let [toad] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CHUB_TOAD)?;
        let [defender] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears, khenra]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(toad, bears), (defender, khenra)]),
        ])?;

        assert_eq!(game.trigger_sources().len(), 2);
        assert!(game.trigger_sources().contains(&toad.into()));
        assert!(game.trigger_sources().contains(&khenra.into()));
        assert_eq!(game.pt(toad), Some(pt!(1, 1)));
        assert_eq!(game.life(p2), 20);

        let mut on_stack = game.trigger_sources().len();
        let mut rounds = 0;
        while on_stack > 0 {
            game.pass_priority_all()?;
            let remaining = game.trigger_sources().len();
            assert!(remaining <= on_stack, "trigger count grew while resolving");
            on_stack = remaining;
            rounds += 1;
            assert!(rounds <= 4, "triggers did not leave the stack");
        }
        game.pass_priority()?;

        assert_eq!(game.pt(toad), Some(pt!(4, 4)));
        assert_eq!(game.life(p2), 19);

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MTENDA_HERDER]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [herder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MTENDA_HERDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([herder]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(bears, herder)]),
        ])?;

        assert_eq!(game.trigger_sources().len(), 1);
        assert!(game.trigger_sources().contains(&herder.into()));
        assert_eq!(game.pt(bears), Some(pt!(2, 2)));

        let mut on_stack = game.trigger_sources().len();
        let mut rounds = 0;
        while on_stack > 0 {
            game.pass_priority_all()?;
            let remaining = game.trigger_sources().len();
            assert!(remaining <= on_stack, "trigger count grew while resolving");
            on_stack = remaining;
            rounds += 1;
            assert!(rounds <= 4, "triggers did not leave the stack");
        }
        game.pass_priority()?;

        assert_eq!(game.pt(bears), Some(pt!(1, 1)));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MTENDA_HERDER]),
            P2.battlefield([MTENDA_HERDER]),
        ]);
        let [herder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MTENDA_HERDER)?;
        let [flanking_blocker] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(MTENDA_HERDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([herder]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(flanking_blocker, herder)]),
        ])?;

        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        assert_eq!(game.pt(flanking_blocker), Some(pt!(1, 1)));
        Ok(())
    }

    #[test]
    fn flanking_triggers_only_for_the_block_of_this_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MTENDA_HERDER, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS, HIGH_GROUND]),
        ]);
        let [herder] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MTENDA_HERDER)?;
        let [bears_attacking] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_blocking] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([herder, bears_attacking]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(bears_blocking, herder), (bears_blocking, bears_attacking)]),
        ])?;

        assert_eq!(game.trigger_sources().len(), 1);
        assert!(game.trigger_sources().contains(&herder.into()));
        assert_eq!(game.pt(bears_blocking), Some(pt!(2, 2)));

        game.pass_priority_all()?;
        game.pass_priority()?;

        assert_eq!(game.pt(bears_blocking), Some(pt!(1, 1)));
        Ok(())
    }

    #[test]
    fn an_attacker_triggers_once_it_becomes_blocked() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([CHUB_TOAD]),
            P2.battlefield([DEVOTED_RETAINER]),
        ]);
        let [toad] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CHUB_TOAD)?;
        let [retainer] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DEVOTED_RETAINER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([toad]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(retainer, toad)]),
        ])?;

        assert_eq!(game.trigger_sources().len(), 2);
        assert!(game.trigger_sources().contains(&toad.into()));
        assert!(game.trigger_sources().contains(&retainer.into()));
        assert_eq!(game.pt(toad), Some(pt!(1, 1)));
        assert_eq!(game.pt(retainer), Some(pt!(1, 1)));

        let mut on_stack = game.trigger_sources().len();
        let mut rounds = 0;
        while on_stack > 0 {
            game.pass_priority_all()?;
            let remaining = game.trigger_sources().len();
            assert!(remaining <= on_stack, "trigger count grew while resolving");
            on_stack = remaining;
            rounds += 1;
            assert!(rounds <= 4, "triggers did not leave the stack");
        }
        game.pass_priority()?;

        assert_eq!(game.pt(toad), Some(pt!(4, 4)));
        assert_eq!(game.pt(retainer), Some(pt!(2, 2)));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FROST_GIANT]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [giant] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
        let [bear_1, bear_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([giant]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(bear_1, giant), (bear_2, giant)]),
        ])?;

        assert_eq!(game.trigger_sources().len(), 1);
        assert!(game.trigger_sources().contains(&Entity::from(giant)));
        assert_eq!(game.pt(giant), Some(pt!(4, 4)));

        game.pass_priority_all()?;
        game.pass_priority()?;

        assert_eq!(game.pt(giant), Some(pt!(6, 6)));
        Ok(())
    }

    #[test]
    fn a_blocker_blocking_two_creatures_triggers_only_once() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2.battlefield([CHUB_TOAD, HIGH_GROUND]),
        ]);
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let [toad] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CHUB_TOAD)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1, bears_2]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(toad, bears_1), (toad, bears_2)]),
        ])?;

        assert_eq!(game.trigger_sources().len(), 1);
        assert!(game.trigger_sources().contains(&toad.into()));

        game.play([p2.pass_priority(), p1.pass_priority()])?;
        game.pass_priority()?;

        assert_eq!(game.pt(toad), Some(pt!(4, 4)));

        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
        ])?;
        game.play([p2.assign_combat_damage([(bears_1.into(), 3), (bears_2.into(), 1)])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.moved(bears_1).to(GRAVEYARD).of(p1));
        assert!(game.card(bears_2).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.damage(bears_2), 1);
        Ok(())
    }
}
