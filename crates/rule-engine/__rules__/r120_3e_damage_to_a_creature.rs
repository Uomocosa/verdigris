use crate::events;
use std::collections::BTreeMap;

use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut};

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
///
/// # See also
///
/// 608.2h If an effect requires information from the game (such as the number of creatures on the
/// battlefield), the answer is determined only once, when the effect is applied. If the effect
/// requires information from a specific object, including the source of the ability itself, the
/// effect uses the current information of that object if it’s in the public zone it was expected to
/// be in; if it’s no longer in that zone, or if the effect has moved it from a public zone to a
/// hidden zone, the effect uses the object’s last known information. See rule 113.7a. If an
/// ability states that an object does something, it’s the object as it exists—or as it most
/// recently existed—that does it, not the ability.
///
/// # Notes
///
/// Several sources can deal damage to the same creature in one pass (510.2: simultaneously);
/// the pass accumulates per creature or each deferred insert would overwrite the last.
///
/// The deathtouch question names `DealDamage::SOURCE`; 608.2h uses that object’s last known
/// information when it has left the zone, so the check uses the look-back mode.
pub fn r120_3e_damage_to_a_creature(
    mut damage_dealt: MessageReader<Resolve<events::DealDamage>>,
    mut commands: Commands,
    mut asks: MessageWriter<May<events::DealDamage>>,
    mut state_based_actions_performed: ResMut<StateBasedActionsPerformed>,
    players: players::Players,
    answers: rules::Rules,
    targets: Query<Option<&damage::Damage>>,
) {
    let mut marked_totals: BTreeMap<Entity, u32> = BTreeMap::new();
    for event in damage_dealt.read() {
        bevy::log::trace!(
            target: "verdigris::120.3e",
            recipient = ?event.recipient,
            amount = event.amount,
            "damage to a creature resolved"
        );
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
            let marked = *marked_totals.entry(event.recipient).or_insert_with(|| {
                targets.get(event.recipient).ok().flatten().map_or(0, |damage| **damage)
            });
            let total = marked.saturating_add(event.amount);
            marked_totals.insert(event.recipient, total);
            commands.entity(event.recipient).insert(damage::Damage(total));
            if answers.eval_for_trigger(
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
    use crate::actions;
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
    fn protection_from_black_prevents_combat_damage_from_a_black_source() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WANING_WURM]),
            P2.battlefield([WHITE_KNIGHT]),
        ]);
        let [wurm] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WANING_WURM)?;
        let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([wurm]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(knight, wurm)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.card(knight).is_in(BATTLEFIELD).of(p2));
        assert_eq!(
            game.damage(knight),
            0,
            "702.16e: all black damage is prevented"
        );
        assert_eq!(
            game.damage(wurm),
            2,
            "the White Knight still deals its first-strike damage"
        );
        Ok(())
    }

    #[test]
    fn absorb_prevents_one_damage_from_each_source() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
                P1.battlefield([LYMPH_SLIVER]),
                P2.active().hand([LIGHTNING_BOLT, GUT_SHOT]).mana_pool(mana![R, R]),
            ]);
        let [sliver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LYMPH_SLIVER)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [gut_shot] = game.player(p2).cards_in(HAND).exactly::<1>(GUT_SHOT)?;

        game.play([
            p2.cast(bolt).targeting(sliver).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.damage(sliver), 2);

        game.play([
            p2.cast(gut_shot).targeting(sliver).choose_number(0).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.damage(sliver), 2);

        let (mut game, [p1, p2]) =
            MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
                P1.battlefield([LYMPH_SLIVER, LYMPH_SLIVER]),
                P2.active().hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            ]);
        let [sliver, _other] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(LYMPH_SLIVER)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(bolt).targeting(sliver).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        assert!(
            matches!(game.pending_choice(), Some(actions::Choice::Replacement(_))),
            "616.1: the controller chooses which absorb applies first"
        );
        game.play([p1.choose_replacement(0)])?;
        for _ in 0..6 {
            game.tick();
        }
        assert_eq!(
            game.damage(sliver),
            1,
            "702.64c: each instance of absorb applies"
        );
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
                assert!(answers.eval_for_trigger(
                    &rules::has_keyword(keywords::wither().id).of(events::DealDamage::SOURCE),
                    &damage,
                    None,
                ));
                assert!(
                    !answers.eval(
                        &rules::has_keyword(keywords::wither().id).of(events::DealDamage::SOURCE),
                        &damage,
                        None,
                    ),
                    "603.10: a live question must not answer from the dead source's last-known wither"
                );
            })
            .unwrap();
        Ok(())
    }
}
