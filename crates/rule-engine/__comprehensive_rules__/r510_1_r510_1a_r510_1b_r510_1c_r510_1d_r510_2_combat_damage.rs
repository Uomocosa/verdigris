use std::collections::BTreeMap;
use vocabulary::logic::event::Event;

use crate::events;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs, SystemCondition};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, Res, With};

use crate::Attempt;
use crate::actions;
use crate::cards;
use crate::cards::traits::blocked_damage_ext::BlockedDamageExt;
use crate::damage;
use crate::keywords;
use crate::players;
use crate::rules;
use crate::turns;
use crate::turns::traits::step_begins_ext::StepBeginsExt;

/// 510.1. First, the active player announces how each attacking creature assigns its combat damage,
/// then the defending player announces how each blocking creature assigns its combat damage. This
/// turn-based action doesn’t use the stack. A player assigns a creature’s combat damage according
/// to the following rules:
///
/// 510.1a Each attacking creature and each blocking creature assigns combat damage equal to its
/// power. Creatures that would assign 0 or less damage this way don’t assign combat damage at all.
///
/// 510.1b An unblocked creature assigns its combat damage to the player, planeswalker, or battle
/// it’s attacking. If it isn’t currently attacking anything (if, for example, it was attacking a
/// planeswalker that has left the battlefield), it assigns no combat damage.
///
/// 510.1c A blocked creature assigns its combat damage to the creatures blocking it. If no
/// creatures are currently blocking it (if, for example, they were destroyed or removed from
/// combat), it assigns no combat damage. If exactly one creature is blocking it, it assigns all its
/// combat damage to that creature. If two or more creatures are blocking it, it assigns its combat
/// damage to those creatures divided as its controller chooses among them.
///
/// 510.1d A blocking creature assigns combat damage to the creatures it’s blocking. If it isn’t
/// currently blocking any creatures (if, for example, they were destroyed or removed from combat),
/// it assigns no combat damage. If it’s blocking exactly one creature, it assigns all its combat
/// damage to that creature. If it’s blocking two or more creatures, it assigns its combat damage
/// divided as its controller chooses among them.
///
/// 510.2. Second, all combat damage that’s been assigned is dealt simultaneously. This turn-based
/// action doesn’t use the stack. No player has the chance to cast spells or activate abilities
/// between the time combat damage is assigned and the time it’s dealt.
///
/// # Notes
///
/// Scope: unblocked creatures deal damage to the defending player (two-player games; planeswalker
/// and battle targets are deferred), single-blocker and single-blocked cases deal damage both ways,
/// and creatures with power 0 or less assign nothing. An attacker blocked by two or more creatures
/// assigns its damage divided as its controller chooses among them; each of its blockers still
/// assigns damage to it. A blocker of two or more attackers has its damage divided as its
/// controller chooses (510.1d). Trample: a single blocker is assigned lethal damage first
/// (toughness minus damage already marked on it) and any excess goes to the defending player;
/// a blocked attacker with no blockers left assigns all its damage to the defending player.
///
/// 702.22j During the combat damage step, if an attacking creature is being blocked by a
/// creature with banding, or by both a [quality] creature with “bands with other [quality]”
/// and another [quality] creature, the defending player (rather than the active player)
/// chooses how the attacking creature’s damage is assigned. That player can divide that
/// creature’s combat damage as they choose among any creatures blocking it. This is an
/// exception to the procedure described in rule 510.1c.
///
/// 702.22k During the combat damage step, if a blocking creature is blocking a creature with
/// banding, or both a [quality] creature with “bands with other [quality]” and another
/// [quality] creature, the active player (rather than the defending player) chooses how the
/// blocking creature’s damage is assigned. That player can divide that creature’s combat
/// damage as they choose among any creatures it’s blocking. This is an exception to the
/// procedure described in rule 510.1d.
///
/// Only the plain-banding clauses of 702.22j/k route the choice here; the “bands with other
/// [quality]” clauses are not covered (no `bands with other` card in
/// `crates/vocabulary/src/testing/cards/`). Banding is read from current characteristics, so
/// a creature that lost banding after bands were announced (702.22e keeps the band) does not
/// reroute the choice.
pub fn r510_1_r510_1a_r510_1b_r510_1c_r510_1d_r510_2_combat_damage()
-> ScheduleConfigs<ScheduleSystem> {
    (
        announce_combat_damage.run_if(
            turns::Step::CombatDamage.begins().or_eager(turns::Step::SecondCombatDamage.begins()),
        ),
        deal_assigned_combat_damage,
    )
        .chain()
}

fn announce_combat_damage(
    mut asks: MessageWriter<actions::Ask>,
    mut dealt: MessageWriter<Attempt<events::DealDamage>>,
    attackers: Query<
        (Entity, Option<&cards::Blocked>, cards::CurrentMarkers<'_>),
        With<cards::Attacking>,
    >,
    lookups: Query<(
        Entity,
        &cards::Blocking,
        Option<&damage::Damage>,
        Option<&cards::EffectivePT>,
    )>,
    controllers: Query<&cards::Controller>,
    answers: rules::Rules,
    defenders: Query<Entity, With<players::DefendingPlayer>>,
    state: Res<turns::TurnState>,
    participants: Res<turns::CombatDamageParticipants>,
) {
    let state = state.into_inner();
    let participants = participants.into_inner();
    let Some(defending) = defenders.iter().next() else {
        return;
    };
    let mut needed: Vec<actions::RequiredCombatDamage> = Vec::new();
    let mut blocker_needed: Vec<actions::RequiredCombatDamage> = Vec::new();
    for (attacker, blocked, markers) in attackers.iter() {
        let Some(effective) = markers.effective else {
            continue;
        };
        let amount = u32::try_from(effective.power).unwrap_or(0);
        if blocked.is_none() {
            if amount == 0 || !participants.contains(&attacker) {
                continue;
            }
            dealt.write(Attempt(events::DealDamage {
                source: attacker,
                recipient: defending,
                amount,
                cause: events::AssignCombatDamage::ID,
            }));
        } else {
            for write in cards::CardDefinition::assigned_blocked_damage(
                answers,
                attacker,
                amount,
                defending,
                &lookups,
                participants,
                &mut needed,
                &mut blocker_needed,
            ) {
                dealt.write(announce_damage(write));
            }
        }
    }
    let has_banding = |creature: Entity| {
        answers.characteristics(creature, false).keywords.contains(&keywords::banding())
    };
    let mut defending_needed: Vec<actions::RequiredCombatDamage> = Vec::new();
    let mut active_needed: Vec<actions::RequiredCombatDamage> = Vec::new();
    for required in needed {
        let blocked_by_banding = lookups.iter().any(|(blocker, blocking, ..)| {
            blocking.attackers().contains(&required.source) && has_banding(blocker)
        });
        if blocked_by_banding {
            bevy::log::trace!(target: "verdigris::702.22j", source = ?required.source, "defending player chooses this attacker's damage");
            defending_needed.push(required);
        } else {
            active_needed.push(required);
        }
    }
    if !active_needed.is_empty() {
        asks.write(actions::Ask(actions::Choice::CombatDamage(
            actions::CombatDamageChoice {
                player: state.turn.active,
                needed: active_needed,
            },
        )));
    }
    if !defending_needed.is_empty() {
        asks.write(actions::Ask(actions::Choice::CombatDamage(
            actions::CombatDamageChoice {
                player: players::PlayerId(defending),
                needed: defending_needed,
            },
        )));
    }
    let mut blocker_needed_by_controller: BTreeMap<
        players::PlayerId,
        Vec<actions::RequiredCombatDamage>,
    > = BTreeMap::new();
    for needed in blocker_needed {
        let Ok(controller) = controllers.get(needed.source) else {
            continue;
        };
        let chooser = if needed.legal.iter().any(|attacker| has_banding(*attacker)) {
            bevy::log::trace!(target: "verdigris::702.22k", source = ?needed.source, "active player chooses this blocker's damage");
            state.turn.active
        } else {
            **controller
        };
        blocker_needed_by_controller.entry(chooser).or_default().push(needed);
    }
    for (controller, needed) in blocker_needed_by_controller {
        asks.write(actions::Ask(actions::Choice::CombatDamage(
            actions::CombatDamageChoice {
                player: controller,
                needed,
            },
        )));
    }
}

fn deal_assigned_combat_damage(
    mut answers: MessageReader<actions::Answered>,
    mut dealt: MessageWriter<Attempt<events::DealDamage>>,
    rules: rules::Rules,
) {
    for answered in answers.read() {
        let actions::Choice::CombatDamage(choice) = &answered.choice else {
            continue;
        };
        let actions::Action::AssignCombatDamage(assignments) = &answered.answer else {
            continue;
        };
        if let Some(writes) = choice.assigned_damage(&rules, assignments) {
            for write in writes {
                dealt.write(announce_damage(write));
            }
        }
    }
}

const fn announce_damage(assigned: damage::AssignedDamage) -> Attempt<events::DealDamage> {
    Attempt(events::DealDamage {
        source: assigned.source,
        recipient: assigned.target,
        amount: assigned.amount,
        cause: events::AssignCombatDamage::ID,
    })
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn blocked_creatures_deal_damage_to_each_other() -> TestResult {
        use crate::BATTLEFIELD;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TYPHOID_RATS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [rats] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TYPHOID_RATS)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([rats]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears, rats)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(rats).to(GRAVEYARD).of(p1));
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn unblocked_creature_deals_damage_to_the_defending_player() -> TestResult {
        use crate::BATTLEFIELD;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.player(p2).life(), 18);
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn a_pumped_creature_assigns_combat_damage_equal_to_its_modified_power() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::HAND;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([GIANT_GROWTH]).mana_pool(mana![G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;

        game.play([
            p1.cast(growth).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.player(p2).life(), 15);
        Ok(())
    }

    #[test]
    fn a_blocked_creature_divides_its_damage_among_its_blockers() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::damage;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([DARKSTEEL_MYR, DARKSTEEL_MYR]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [myr_1, myr_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(DARKSTEEL_MYR)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(myr_1, bears), (myr_2, bears)]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
        ])?;

        game.play([p1.assign_combat_damage([(myr_1.into(), 1), (myr_2.into(), 1)])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(game.get::<damage::Damage>(myr_1), Some(damage::Damage(1)));
        assert_eq!(game.get::<damage::Damage>(myr_2), Some(damage::Damage(1)));
        Ok(())
    }

    #[test]
    fn trample_assigns_excess_damage_to_the_defending_player() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::GRAVEYARD;
        use crate::HAND;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([RUSH_OF_ADRENALINE]).mana_pool(mana![R]),
            P2.battlefield([RAGING_GOBLIN]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [rush] = game.player(p1).cards_in(HAND).exactly::<1>(RUSH_OF_ADRENALINE)?;
        let [goblin] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RAGING_GOBLIN)?;
        game.play([
            p1.cast(rush).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(goblin, bears)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 17);
        assert!(game.moved(goblin).to(GRAVEYARD).of(p2));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn trample_with_no_blockers_left_assigns_all_damage_to_the_defending_player() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::HAND;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GARRUKS_COMPANION, MOUNTAIN]).hand([LIGHTNING_BOLT]),
            P2.battlefield([RAGING_GOBLIN]),
        ]);
        let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
        let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [goblin] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RAGING_GOBLIN)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([companion]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(goblin, companion)]).pass_priority(),
        ])?;
        game.play([
            p1.activate_ability(mountain.ability()).cast(bolt).targeting(goblin).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.life(p2), 17);
        assert!(game.moved(goblin).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn trample_assigns_excess_damage_past_two_blockers_to_the_defending_player() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::GRAVEYARD;
        use crate::turns;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GARRUKS_COMPANION]),
            P2.battlefield([TYPHOID_RATS, TYPHOID_RATS]),
        ]);
        let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
        let [rats_1, rats_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(TYPHOID_RATS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([companion]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(rats_1, companion), (rats_2, companion)]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
        ])?;
        game.play([p1.assign_combat_damage([
            (rats_1.into(), 1),
            (rats_2.into(), 1),
            (p2.into(), 1),
        ])])?;
        game.play([p1.pass_priority()])?;
        let [rats_1_buried, rats_2_buried] =
            game.player(p2).cards_in(GRAVEYARD).exactly::<2>(TYPHOID_RATS)?;
        game.play([p2.arrange_graveyard([rats_1_buried, rats_2_buried])])?;
        game.play([p2.pass_priority()])?;

        assert_eq!(game.player(p2).life(), 19);
        assert!(game.moved(rats_1).to(GRAVEYARD).of(p2));
        assert!(game.moved(rats_2).to(GRAVEYARD).of(p2));
        assert!(
            game.moved(companion).to(GRAVEYARD).of(p1),
            "704.5h: damage from a deathtouch source destroys it in the same state-based pass"
        );
        Ok(())
    }

    #[test]
    #[ignore = "needs a blocker that can block an additional creature: 702.19b same-step damage"]
    fn trample_counts_damage_from_another_creature_in_the_same_damage_step() -> TestResult {
        use crate::BATTLEFIELD;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RAGING_GOBLIN, GARRUKS_COMPANION]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [goblin] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RAGING_GOBLIN)?;
        let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([goblin, companion]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(bears, goblin), (bears, companion)]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
        ])?;
        game.play([p2.assign_combat_damage([(goblin.into(), 1), (companion.into(), 1)])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.life(p2), 18);
        Ok(())
    }

    #[test]
    fn deathtouch_assigns_one_damage_to_a_blocker_and_tramples_the_rest() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::GRAVEYARD;
        use crate::HAND;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GARRUKS_COMPANION]).hand([BLADEBRAND]).mana_pool(mana![1, B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [companion] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bladebrand] = game.player(p1).cards_in(HAND).exactly::<1>(BLADEBRAND)?;
        game.play([
            p1.cast(bladebrand).targeting(companion).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([companion]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(bears, companion)]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.damage(bears), 1);
        assert_eq!(game.life(p2), 18);
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn creature_with_zero_power_assigns_no_damage() -> TestResult {
        use crate::BATTLEFIELD;

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([DARKSTEEL_MYR]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([myr]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(game.player(p2).life(), 20);
        assert!(game.card(myr).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn the_active_player_divides_a_blockers_damage_among_a_band_it_blocks() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::GRAVEYARD;

        const BENALISH_HERO: Card = Card::from_reference(vocabulary::testing::BENALISH_HERO);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BENALISH_HERO, BENALISH_HERO, GRIZZLY_BEARS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [hero_1, hero_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BENALISH_HERO)?;
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers_in_bands([[hero_1, hero_2, bears_1]]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(bears_2, hero_1)])])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
        ])?;

        game.play([p1.assign_combat_damage([(hero_1.into(), 1), (hero_2.into(), 1)])])?;
        game.play([p1.pass_priority()])?;

        assert!(
            game.moved(hero_1).to(GRAVEYARD).of(p1),
            "702.22k: 1 divided to it"
        );
        assert!(
            game.moved(hero_2).to(GRAVEYARD).of(p1),
            "702.22k: 1 divided to it"
        );
        assert!(game.card(bears_1).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(bears_2).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn a_banding_blocker_lets_the_defending_player_divide_the_attackers_damage() -> TestResult {
        use crate::BATTLEFIELD;
        use crate::GRAVEYARD;

        const BENALISH_HERO: Card = Card::from_reference(vocabulary::testing::BENALISH_HERO);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]),
            P2.battlefield([BENALISH_HERO, GRIZZLY_BEARS]),
        ]);
        let [bears_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [hero] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BENALISH_HERO)?;
        let [bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears_1]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([
            p1.pass_priority(),
            p2.declare_blockers([(hero, bears_1), (bears_2, bears_1)]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
        ])?;

        game.play([p2.assign_combat_damage([(hero.into(), 2)])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(
            game.moved(hero).to(GRAVEYARD).of(p2),
            "702.22j: all 2 divided to it"
        );
        assert!(game.card(bears_2).is_in(BATTLEFIELD).of(p2));
        assert_eq!(game.damage(bears_1), 3, "hero 1 + bears 2");
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
