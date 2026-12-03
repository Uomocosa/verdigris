use crate::events;
use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, ResMut};

use crate::DAMAGE_MARKED;
use crate::May;
use crate::Resolve;
use crate::StateBasedActionsPerformed;
use crate::damage;
use crate::keywords;
use crate::players;
use crate::rules;
use crate::rules::traits::then_announce_ext::ThenAnnounceExt;

/// 120.3e Damage dealt to a creature by a source with neither wither nor infect causes that much
/// damage to be marked on that creature.
pub fn r120_3e_damage_to_a_creature(
    mut damage_dealt: MessageReader<Resolve<events::DealDamage>>,
    mut commands: Commands,
    mut asks: MessageWriter<May<events::DealDamage>>,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    players: players::Players,
    answers: rules::Rules,
    targets: Query<Option<&damage::Damage>>,
) {
    for event in damage_dealt.read() {
        if players.as_player(event.recipient).is_some() {
            continue;
        }
        if let Some(then) = answers.replaced(DAMAGE_MARKED, &**event) {
            then.announce(
                &**event,
                &answers,
                &mut commands,
                &mut asks,
                &mut state_based_actions_performed,
            );
        } else {
            let marked = targets.get(event.recipient).ok().flatten().map_or(0, |damage| **damage);
            commands
                .entity(event.recipient)
                .insert(damage::Damage(marked.saturating_add(event.amount)));
            if answers.eval(
                &rules::has_keyword(keywords::deathtouch().id).of(events::DealDamage::SOURCE),
                &**event,
                None,
            ) {
                commands.entity(event.recipient).insert(damage::DealtByDeathtouch);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::DAMAGE_MARKED;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::MINUS_ONE_MINUS_ONE;
    use crate::RESOLUTION_CAUSE;
    use crate::counters;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn lightning_bolt_marks_damage_and_destroys_the_creature() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
                P1.battlefield([WALKING_CORPSE]),
                P2.active().hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            ]);
        let [corpse] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(bolt).targeting(corpse).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(corpse).to(GRAVEYARD).of(p1));
        assert_eq!(game.life(p1), 20);
        Ok(())
    }

    #[test]
    fn wither_damage_puts_minus_one_minus_one_counters_instead_of_marking_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SICKLE_RIPPER]),
            P2.battlefield([GIANT_SPIDER]),
        ]);
        let [ripper] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SICKLE_RIPPER)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([ripper]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(spider, ripper)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        let mut expected = counters::Counters::default();
        expected.add(MINUS_ONE_MINUS_ONE, 2);
        assert_eq!(game.get::<counters::Counters>(spider), Some(expected));
        assert_eq!(game.pt(spider), Some(crate::pt!(0, 2)));
        assert_eq!(game.damage(spider), 0);

        assert!(game.moved(ripper).to(GRAVEYARD).of(p1));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let damage = events::DealDamage {
                    source: *ripper,
                    recipient: *spider,
                    amount: 2,
                    cause: RESOLUTION_CAUSE,
                };
                assert!(answers.replaced(DAMAGE_MARKED, &damage).is_some());
                assert!(answers.eval(
                    &rules::has_keyword(keywords::wither().id).of(events::DealDamage::SOURCE),
                    &damage,
                    None,
                ));
            })
            .unwrap();
        Ok(())
    }
}
