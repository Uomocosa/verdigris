use bevy::prelude::{MessageReader, Query, ResMut};

use crate::Did;
use crate::abilities;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 509.3b An ability that reads “Whenever [a creature] blocks a creature, . . .” triggers once
/// for each attacking creature the creature with the ability blocks. It triggers if the creature
/// is declared as a blocker. It will also trigger if an effect causes that creature to block an
/// attacking creature, but only if it wasn’t already blocking that attacking creature at that time.
/// It won’t trigger if the creature is put onto the battlefield blocking.
///
/// 509.3f If an ability triggers when a creature with certain characteristics blocks, it will
/// trigger only if the creature has those characteristics at the point blockers are declared, or
/// at the point an effect causes it to block. If an ability triggers when a creature with certain
/// characteristics becomes blocked, it will trigger only if the creature has those characteristics
/// at the point it becomes a blocked creature. If an ability triggers when a creature becomes
/// blocked by a creature with certain characteristics, it will trigger only if the latter creature
/// has those characteristics at the point it becomes a blocking creature. None of those abilities
/// will trigger if the relevant creature’s characteristics change to match the ability’s trigger
/// condition later on.
///
/// # Notes
///
/// Scope: only declared blockers are performed. 509.3b’s “if an effect causes that creature to
/// block an attacking creature” and “put onto the battlefield blocking” are not implemented yet,
/// nor is 509.3f’s “or at the point an effect causes it to block”. The “becomes blocked” halves of
/// 509.3f are left to the rule that performs those triggers.
pub fn r509_3b_r509_3f_blocks_a_creature(
    mut declared: MessageReader<Did<events::DeclareBlocker>>,
    mut queue: ResMut<stack::TriggerQueue>,
    creatures: Query<&cards::CardDefinition>,
    answers: rules::Rules,
) {
    for declared in declared.read() {
        let Ok(_) = creatures.get(declared.blocker) else {
            continue;
        };
        let context = events::AbilityContext {
            spell_or_ability: declared.blocker,
        };
        for ability in &answers.characteristics(declared.blocker).triggered_abilities {
            let abilities::TriggerEvent::BlocksACreatureWith(filter) = &ability.event else {
                continue;
            };
            if answers.eval(filter, &context, Some(declared.attacker)) {
                queue.push_checked(
                    declared.blocker,
                    Some(declared.attacker),
                    ability.clone(),
                    &answers,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::BATTLEFIELD;
    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::pt;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn blocking_a_flying_creature_triggers_and_pumps_the_archers() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Untap).players([
            P1.battlefield([EZURIS_ARCHERS]),
            P2.active().battlefield([WIND_DRAKE]),
        ]);
        let [archers] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(EZURIS_ARCHERS)?;
        let [drake] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
        game.play([
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.declare_attackers([drake]),
        ])?;
        game.play([
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_priority(),
            p1.declare_blockers([(archers, drake)]),
        ])?;

        assert!(game.trigger_sources().contains(&archers.into()));
        assert_eq!(game.pt(archers), Some(pt!(1, 2)));

        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(game.pt(archers), Some(pt!(4, 2)));
        Ok(())
    }

    #[test]
    fn blocking_two_flying_attackers_triggers_once_per_attacker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Untap).players([
            P1.battlefield([EZURIS_ARCHERS, HIGH_GROUND]),
            P2.active().battlefield([WIND_DRAKE, WIND_DRAKE]),
        ]);
        let [archers] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(EZURIS_ARCHERS)?;
        let [drake_1, drake_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(WIND_DRAKE)?;
        game.play([
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.declare_attackers([drake_1, drake_2]),
        ])?;
        game.play([
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_priority(),
            p1.declare_blockers([(archers, drake_1), (archers, drake_2)]),
        ])?;

        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to be asked to order the two triggers");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 2);
        for instance in &instances {
            let trigger = game.get::<stack::PendingTrigger>(*instance).unwrap();
            assert_eq!(trigger.source, Entity::from(archers));
        }

        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        assert_eq!(game.pt(archers), Some(pt!(1, 2)));
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        assert_eq!(game.pt(archers), Some(pt!(7, 2)));
        Ok(())
    }

    #[test]
    fn blocking_a_nonflying_creature_does_not_trigger() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::Untap).players([
            P1.battlefield([EZURIS_ARCHERS]),
            P2.active().battlefield([GRIZZLY_BEARS]),
        ]);
        let [archers] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(EZURIS_ARCHERS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.declare_attackers([bears]),
        ])?;
        game.play([
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_priority(),
            p1.declare_blockers([(archers, bears)]),
        ])?;

        let no_triggers: [Entity; 0] = [];
        assert_eq!(game.trigger_sources(), no_triggers);
        assert_eq!(game.pt(archers), Some(pt!(1, 2)));
        Ok(())
    }
}
