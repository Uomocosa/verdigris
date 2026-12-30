use crate::STACK;
use bevy::prelude::{Commands, Entity, Has, MessageReader, Query};

use crate::cards;
use crate::effects;
use crate::rules;
use crate::stack;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("608.2b/illegal-targets");

type FizzlingSpell<'w, 's> = Query<
    'w,
    's,
    (
        &'static cards::Controller,
        &'static cards::Owner,
        &'static zones::InZone,
        Option<&'static stack::ChosenTarget>,
        Has<cards::Token>,
        Option<&'static stack::ChosenModes>,
        Option<&'static stack::ChosenTargets>,
        Option<&'static cards::SplitCast>,
        Option<&'static stack::SplicedCards>,
        Has<stack::TargetsChecked>,
    ),
>;

type FizzlingAbility<'w, 's> = Query<
    'w,
    's,
    (
        &'static stack::AbilityOnStack,
        &'static zones::InZone,
        Option<&'static stack::ChosenTarget>,
        Option<&'static stack::ChosenTargets>,
        Has<stack::TargetsChecked>,
    ),
>;

/// 608.2b If the spell or ability specifies targets, it checks whether the targets are still legal.
/// A target that’s no longer in the zone it was in when it was targeted is illegal. Other changes
/// to the game state may cause a target to no longer be legal; for example, its characteristics may
/// have changed or an effect may have changed the text of the spell. If the source of an ability
/// has left the zone it was in, its last known information is used during this process. If all its
/// targets, for every instance of the word “target,” are now illegal, the spell or ability doesn’t
/// resolve. It’s removed from the stack and, if it’s a spell, put into its owner’s graveyard.
/// Otherwise, the spell or ability will resolve normally. Illegal targets, if any, won’t be
/// affected by parts of a resolving spell’s effect for which they’re illegal. Other parts of the
/// effect for which those targets are not illegal may still affect them. If the spell or ability
/// creates any continuous effects that affect game rules (see rule 613.11), those effects don’t
/// apply to illegal targets. If part of the effect requires information about an illegal target, it
/// fails to determine any such information. Any part of the effect that requires that information
/// won’t happen.
///
/// # Notes
///
/// A modal spell's chosen modes are each checked here against their own target (700.2c: “If a
/// spell or ability targets one or more targets only if a particular mode is chosen for it, its
/// controller will need to choose those targets only if they chose that mode.”). A mode whose
/// target is still legal, and a mode that needs no target, stay; a mode whose target is illegal
/// is dropped, so its instruction does not affect that target. If the spell has at least one
/// target — a chosen mode with a target — and every such target is illegal, the spell does not
/// resolve, and a chosen mode without a target does not happen either; with no targeted mode
/// chosen it resolves normally, and with one legal target the untargeted modes happen. Two
/// modes that chose the same target are two entries, so that target gone makes both illegal.
///
/// The targets are checked once, as the spell or ability starts to resolve (608.2: "The steps
/// described in rules 608.2a and 608.2b are followed first"): `stack::TargetsChecked` marks the
/// object, and a `Resolution` re-queued while resolution continues (a held may, choice or
/// payment, `r608_2_r608_2c_resolve`) does not check again — a first instruction that destroys
/// its own target does not stop the later instructions (608.2c, Broken Bond). The marker is
/// removed when the object moves (`r400_6_move_to_zone`), so a later cast of the same card
/// checks again. A part whose own target became illegal by the time it runs still does
/// nothing, as 608.2b says above.
///
/// A fused split spell (702.102) checks each half’s target against its own half’s
/// requirement, in order (`count` chosen targets per half, as asked at 601.2c): if every
/// targeted half’s targets are illegal it does not resolve, otherwise the chosen list is
/// left in place and resolution re-checks each half’s target at its own instruction, so
/// one illegal target does not stop the other half (see `fused_still_resolves`).
///
/// Several target requirements down a spell's chain check each in its slice the same way
/// (a keyword's contributed ability after the card's own target, 702.113a); one requirement
/// keeps the strip path below, which knows an `only_if` target was never chosen (702.113b).
///
/// A non-modal spell or ability with several chosen targets checks every target in
/// `ChosenTargets` against its one target requirement: it does not resolve only when every
/// chosen target is illegal, and otherwise the illegal entries are stripped (with
/// `ChosenTarget` reset to the first legal remaining target) so resolution never affects
/// them. Zero chosen targets under an up-to requirement resolve normally.
///
/// Known bug: dropping a mode also drops an untargeted follow-up instruction written inside
/// that same mode; expected: “Other parts of the effect for which those targets are not illegal
/// may still affect them.” No pool card reaches it: the only modal cards are Applied Biomancy
/// and Red Elemental Blast, and each of their modes is a single targeted instruction. Fix: keep
/// the mode but strip its target, once resolution can tell a stripped target from no target. A
/// modal ability on the stack is not checked per mode here (the ability branch checks every
/// chosen target against the ability's one target requirement); no pool card is a modal
/// ability.
pub fn r608_2b_illegal_targets(
    mut resolutions: MessageReader<stack::Resolution>,
    mut commands: Commands,
    mut burials: zones::MoveAnnouncer,
    cards: FizzlingSpell<'_, '_>,
    abilities: FizzlingAbility<'_, '_>,
    zones: zones::ZoneLookup,
    targeting: stack::Targeting,
) {
    for resolution in resolutions.read() {
        let object = **resolution;
        if let Ok((
            controller,
            _,
            in_zone,
            chosen,
            _,
            chosen_modes,
            all_chosen,
            split_cast,
            spliced,
            targets_checked,
        )) = cards.get(object)
        {
            if !is_on_stack(&zones, *in_zone) || targets_checked {
                continue;
            }
            let characteristics = targeting.characteristics(object, false);
            let Some(effect) = characteristics.spell_ability.as_ref() else {
                continue;
            };
            if let Some(modes) = effect.modes() {
                commands.entity(object).insert(stack::TargetsChecked);
                modal_still_resolves(
                    &mut commands,
                    &mut burials,
                    &targeting,
                    object,
                    modes,
                    chosen_modes,
                );
                continue;
            }
            let requirements = magic_vocabulary::terms::fused_target_requirements(effect);
            if split_cast.is_some_and(|split| **split == magic_vocabulary::terms::CastForm::Fused)
                || spliced.is_some()
                || requirements.len() > 1
            {
                commands.entity(object).insert(stack::TargetsChecked);
                fused_still_resolves(&mut burials, &targeting, object, effect, chosen, all_chosen);
                continue;
            }
            let Some(requirement) = requirements.first() else {
                continue;
            };
            commands.entity(object).insert(stack::TargetsChecked);
            let chosen_targets = chosen_targets_of(chosen, all_chosen);
            if chosen_targets.is_empty() {
                if requirement.min > 0
                    && targeting.target_required(
                        requirement,
                        object,
                        **controller,
                        stack::PaidAlternative::InWorld,
                        stack::PaidAdditional::InWorld,
                    )
                {
                    burials.to_graveyard(object, CAUSE);
                }
                continue;
            }
            let legal_targets =
                still_legal_targets(&targeting, object, requirement, &chosen_targets);
            if legal_targets.is_empty() {
                burials.to_graveyard(object, CAUSE);
                continue;
            }
            strip_illegal_targets(&mut commands, object, legal_targets, chosen_targets.len());
            continue;
        }
        let Ok((ability, in_zone, chosen, all_chosen, targets_checked)) = abilities.get(object)
        else {
            continue;
        };
        if !is_on_stack(&zones, *in_zone) || targets_checked {
            continue;
        }
        let Some(requirement) = ability.effect.target.as_ref() else {
            continue;
        };
        commands.entity(object).insert(stack::TargetsChecked);
        let chosen_targets = chosen_targets_of(chosen, all_chosen);
        if chosen_targets.is_empty() {
            continue;
        }
        let legal_targets = still_legal_targets(&targeting, object, requirement, &chosen_targets);
        if legal_targets.is_empty() {
            commands.entity(object).despawn();
        } else {
            strip_illegal_targets(&mut commands, object, legal_targets, chosen_targets.len());
        }
    }
}

fn modal_still_resolves(
    commands: &mut Commands,
    burials: &mut zones::MoveAnnouncer,
    targeting: &stack::Targeting,
    object: Entity,
    modes: &magic_vocabulary::terms::Modes,
    chosen_modes: Option<&stack::ChosenModes>,
) {
    let Some(chosen_modes) = chosen_modes else {
        return;
    };
    if chosen_modes.entries.is_empty() {
        return;
    }
    let mut staying = Vec::new();
    let mut dropped_targeted = false;
    let mut has_legal_target = false;
    for entry in chosen_modes.entries.clone() {
        let requirement = modes.modes.get(entry.mode).and_then(|mode| mode.target.as_ref());
        let Some(requirement) = requirement else {
            staying.push(entry);
            continue;
        };
        let is_legal = entry
            .target
            .is_some_and(|target| targeting.is_legal_target(object, requirement, target));
        bevy::log::trace!(
            target: "verdigris::608.2b",
            ?object,
            mode = entry.mode,
            target = ?entry.target,
            is_legal,
            "608.2b: whether the chosen mode's target is still legal"
        );
        if is_legal {
            has_legal_target = true;
            staying.push(entry);
        } else {
            dropped_targeted = true;
        }
    }
    if dropped_targeted && !has_legal_target {
        burials.to_graveyard(object, CAUSE);
    } else if dropped_targeted {
        commands.entity(object).insert(stack::ChosenModes { entries: staying });
    }
}

fn fused_still_resolves(
    burials: &mut zones::MoveAnnouncer,
    targeting: &stack::Targeting,
    object: Entity,
    effect: &effects::Effect,
    chosen: Option<&stack::ChosenTarget>,
    all_chosen: Option<&stack::ChosenTargets>,
) {
    let requirements = magic_vocabulary::terms::fused_target_requirements(effect);
    if requirements.is_empty() {
        return;
    }
    let chosen_targets = chosen_targets_of(chosen, all_chosen);
    let mut index = 0usize;
    let mut any_targeted = false;
    let mut any_legal = false;
    let controller = targeting
        .entities
        .get(object)
        .ok()
        .and_then(|found| found.get::<cards::Controller>())
        .map(|controller| **controller);
    for requirement in &requirements {
        if let Some(controller) = controller
            && !targeting.target_required(
                requirement,
                object,
                controller,
                stack::PaidAlternative::InWorld,
                stack::PaidAdditional::InWorld,
            )
        {
            continue;
        }
        let count = usize::try_from(requirement.count).unwrap_or(usize::MAX);
        let slice: Vec<Entity> = if requirement.min == 0 {
            let mut collected: Vec<Entity> = Vec::new();
            let mut last = index;
            for (offset, target) in chosen_targets.iter().skip(index).enumerate() {
                if collected.len() >= count {
                    break;
                }
                if targeting.is_legal_target(object, requirement, *target) {
                    collected.push(*target);
                    last = index.saturating_add(offset).saturating_add(1);
                }
            }
            if !collected.is_empty() {
                index = last;
            }
            collected
        } else {
            let slice: Vec<Entity> =
                chosen_targets.iter().skip(index).take(count).copied().collect();
            index = index.saturating_add(count);
            slice
        };
        if slice.is_empty() && requirement.min == 0 {
            continue;
        }
        any_targeted = true;
        if slice.iter().any(|target| targeting.is_legal_target(object, requirement, *target)) {
            any_legal = true;
        }
    }
    if any_targeted && !any_legal {
        burials.to_graveyard(object, CAUSE);
    }
}

fn is_on_stack(zones: &zones::ZoneLookup, in_zone: zones::InZone) -> bool {
    zones.contains(STACK, *in_zone)
}

fn strip_illegal_targets(
    commands: &mut Commands,
    object: Entity,
    legal_targets: Vec<Entity>,
    chosen_count: usize,
) {
    if legal_targets.len() != chosen_count
        && let Some(first_legal) = legal_targets.first().copied()
    {
        commands.entity(object).insert((
            stack::ChosenTargets {
                targets: legal_targets,
                answered: 0,
            },
            stack::ChosenTarget(first_legal),
        ));
    }
}

fn chosen_targets_of(
    chosen: Option<&stack::ChosenTarget>,
    all_chosen: Option<&stack::ChosenTargets>,
) -> Vec<Entity> {
    all_chosen.map_or_else(
        || chosen.map_or_default(|chosen| vec![**chosen]),
        |all| all.targets.clone(),
    )
}

fn still_legal_targets(
    targeting: &stack::Targeting,
    object: Entity,
    requirement: &effects::Target,
    chosen_targets: &[Entity],
) -> Vec<Entity> {
    chosen_targets
        .iter()
        .copied()
        .filter(|target| {
            let is_legal = targeting.is_legal_target(object, requirement, *target);
            bevy::log::trace!(
                target: "verdigris::608.2b",
                ?object,
                target = ?target,
                is_legal,
                "608.2b: whether a chosen target is still legal"
            );
            is_legal
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn spell_with_legal_target_resolves_to_graveyard() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn bolt_fizzles_when_target_gone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, MURDER]).mana_pool(mana![1, B, B, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(bolt).targeting(bears),
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.moved(murder).to(GRAVEYARD).of(p1));
        assert!(game.stack().has(LIGHTNING_BOLT));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        assert_eq!(game.life(p2), 20);
        Ok(())
    }

    #[test]
    fn spell_fizzles_when_its_target_gains_hexproof_in_response() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
            P2.hand([RANGERS_GUILE]).mana_pool(mana![G]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [guile] = game.player(p2).cards_in(HAND).exactly::<1>(RANGERS_GUILE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(blade).targeting(bears).pass_priority(),
            p2.cast(guile).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(blade).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn trigger_fizzles_when_its_target_gains_hexproof_in_response() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([PERILOUS_MYR]),
                P2.active()
                    .battlefield([GRIZZLY_BEARS])
                    .hand([MURDER, RANGERS_GUILE])
                    .mana_pool(mana![1, B, B, G]),
            ]);
        let [myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        let [guile] = game.player(p2).cards_in(HAND).exactly::<1>(RANGERS_GUILE)?;
        game.play([
            p2.cast(murder).targeting(myr).pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(myr).to(GRAVEYARD).of(p1));
        assert_eq!(game.target_choice(), Some(pick(1).from([*bears, *p1, *p2])));
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([
            p1.pass_priority(),
            p2.cast(guile).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.stack().has_trigger(PERILOUS_MYR.trigger()));
        game.pass_priority_all()?;
        assert_eq!(game.damage(bears), 0);
        Ok(())
    }

    #[test]
    fn biomancy_second_mode_still_happens_when_first_modes_target_is_gone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([APPLIED_BIOMANCY, MURDER]).mana_pool(mana![G, U, 1, B, B]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [biomancy] = game.player(p1).cards_in(HAND).exactly::<1>(APPLIED_BIOMANCY)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(biomancy).choose_modes(&[0, 1]).targeting(bears_1).targeting(bears_2),
            p1.cast(murder).targeting(bears_1).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));
        assert!(game.stack().has(APPLIED_BIOMANCY));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears_2).to(HAND).of(p2));
        assert!(game.moved(biomancy).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn biomancy_first_mode_still_happens_when_second_modes_target_gains_hexproof() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([APPLIED_BIOMANCY]).mana_pool(mana![G, U]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([RANGERS_GUILE])
                .mana_pool(mana![G]),
        ]);
        let [biomancy] = game.player(p1).cards_in(HAND).exactly::<1>(APPLIED_BIOMANCY)?;
        let [guile] = game.player(p2).cards_in(HAND).exactly::<1>(RANGERS_GUILE)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(biomancy)
                .choose_modes(&[0, 1])
                .targeting(bears_1)
                .targeting(bears_2)
                .pass_priority(),
            p2.cast(guile).targeting(bears_2).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.card(bears_2).is_in(BATTLEFIELD).of(p2));
        assert!(game.stack().has(APPLIED_BIOMANCY));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(game.pt(bears_1), Some(crate::pt!(3, 3)));
        assert!(game.card(bears_2).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(biomancy).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn biomancy_does_not_resolve_when_both_modes_targets_are_gone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([APPLIED_BIOMANCY, MURDER, MURDER]).mana_pool(mana![G, U, 1, B, B, 1, B, B]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [biomancy] = game.player(p1).cards_in(HAND).exactly::<1>(APPLIED_BIOMANCY)?;
        let [murder_1, murder_2] = game.player(p1).cards_in(HAND).exactly::<2>(MURDER)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(biomancy).choose_modes(&[0, 1]).targeting(bears_1).targeting(bears_2),
            p1.cast(murder_1).targeting(bears_1),
            p1.cast(murder_2).targeting(bears_2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears_2).to(GRAVEYARD).of(p2));
        assert!(game.stack().has(APPLIED_BIOMANCY));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));
        assert!(game.stack().has(APPLIED_BIOMANCY));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));
        assert!(game.moved(bears_2).to(GRAVEYARD).of(p2));
        assert!(game.moved(biomancy).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn biomancy_does_not_resolve_when_the_same_creature_for_both_modes_is_gone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([APPLIED_BIOMANCY, MURDER]).mana_pool(mana![G, U, 1, B, B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [biomancy] = game.player(p1).cards_in(HAND).exactly::<1>(APPLIED_BIOMANCY)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(biomancy).choose_modes(&[0, 1]).targeting(bears).targeting(bears),
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.stack().has(APPLIED_BIOMANCY));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.moved(biomancy).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn ojutais_command_does_not_draw_when_its_only_target_is_gone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2.hand([OJUTAIS_COMMAND, CANCEL]).mana_pool(mana![1, 1, W, U, 1, U, U]),
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [ojutais_command] = game.player(p2).cards_in(HAND).exactly::<1>(OJUTAIS_COMMAND)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;

        game.play([p1.cast(bears).pass_priority()])?;
        let [bears_on_stack] = game.stack().exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p2.cast(ojutais_command).choose_modes(&[2, 3]).targeting(bears_on_stack),
            p2.cast(cancel).targeting(bears_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.pass_priority_all()?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));

        game.pass_priority_all()?;
        assert_eq!(game.player(p2).cards_in(HAND).count(), 0);
        assert!(game.moved(ojutais_command).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn ojutais_command_counters_and_draws_when_its_target_is_legal() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2.hand([OJUTAIS_COMMAND]).mana_pool(mana![2, W, U]),
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [ojutais_command] = game.player(p2).cards_in(HAND).exactly::<1>(OJUTAIS_COMMAND)?;

        game.play([p1.cast(bears).pass_priority()])?;
        let [bears_on_stack] = game.stack().exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p2.cast(ojutais_command).choose_modes(&[2, 3]).targeting(bears_on_stack)])?;
        game.pass_priority_all()?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert_eq!(game.player(p2).cards_in(HAND).count(), 1);
        assert!(game.moved(ojutais_command).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn ojutais_command_with_no_targeted_mode_chosen_resolves() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([OJUTAIS_COMMAND]).mana_pool(mana![2, W, U]), P2]);
        let [ojutais_command] = game.player(p1).cards_in(HAND).exactly::<1>(OJUTAIS_COMMAND)?;

        game.play([p1.cast(ojutais_command).choose_modes(&[1, 3]).pass_priority()])?;
        game.pass_priority_all()?;
        assert_eq!(game.life(p1), 24);
        assert_eq!(game.player(p1).cards_in(HAND).count(), 1);
        assert!(game.moved(ojutais_command).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn ojutais_command_returns_a_creature_card_from_graveyard_to_battlefield() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2.graveyard([GRIZZLY_BEARS]).hand([OJUTAIS_COMMAND]).mana_pool(mana![2, W, U]),
        ]);
        let [bears_1] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [ojutais_command] = game.player(p2).cards_in(HAND).exactly::<1>(OJUTAIS_COMMAND)?;
        let [bears_2] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(bears_1).pass_priority()])?;
        game.play([p2.cast(ojutais_command).choose_modes(&[0, 1]).targeting(bears_2)])?;
        game.pass_priority_all()?;
        assert!(game.moved(bears_2).to(BATTLEFIELD).of(p2));
        game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.moved(ojutais_command).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn ojutais_command_return_mode_then_gain_life_both_happen() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2.graveyard([GRIZZLY_BEARS]).hand([OJUTAIS_COMMAND]).mana_pool(mana![2, W, U]),
        ]);
        let [bears_1] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [ojutais_command] = game.player(p2).cards_in(HAND).exactly::<1>(OJUTAIS_COMMAND)?;
        let [bears_2] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(bears_1).pass_priority()])?;
        game.play([p2.cast(ojutais_command).choose_modes(&[0, 1]).targeting(bears_2)])?;
        for _ in 0..10 {
            game.pass_priority_all()?;
            game.tick();
        }
        game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(game.life(p2), 24);
        Ok(())
    }

    #[test]
    fn saga_chapter_with_two_targets_still_resolves_when_the_first_target_is_gone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LOVE_SONG_OF_NIGHT_AND_DAY, MURDER]).mana_pool(mana![2, W, 1, B, B]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [song] = game.player(p1).cards_in(HAND).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([p1.cast(song).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).choose_modes(&[2])])?;
        game.play([TestPlayerActions::of(p1).targeting(vec![bears_1.into(), bears_2.into()])])?;
        game.play([
            p1.cast(murder).targeting(bears_1).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));

        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();
        assert_eq!(
            game.pt(bears_2),
            Some(crate::pt!(3, 3)),
            "608.2b: the surviving target still gets its +1/+1 counter"
        );
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));
        assert!(game.moved(song).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn saga_chapter_with_two_targets_does_nothing_when_both_targets_are_gone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LOVE_SONG_OF_NIGHT_AND_DAY, MURDER, MURDER])
                .mana_pool(mana![2, W, 1, B, B, 1, B, B]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [song] = game.player(p1).cards_in(HAND).exactly::<1>(LOVE_SONG_OF_NIGHT_AND_DAY)?;
        let [murder_1, murder_2] = game.player(p1).cards_in(HAND).exactly::<2>(MURDER)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([p1.cast(song).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).choose_modes(&[2])])?;
        game.play([TestPlayerActions::of(p1).targeting(vec![bears_1.into(), bears_2.into()])])?;
        game.play([
            p1.cast(murder_1).targeting(bears_1),
            p1.cast(murder_2).targeting(bears_2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.tick();
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));
        assert!(game.moved(bears_2).to(GRAVEYARD).of(p2));
        assert!(
            game.moved(song).to(GRAVEYARD).of(p1),
            "608.2b/714.4: the chapter ability left the stack, so the Saga is sacrificed"
        );
        Ok(())
    }

    #[test]
    fn doom_blade_fizzles_when_its_target_becomes_black() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(blade).targeting(bears)])?;

        let mut definition =
            game.app.world().get::<cards::CardDefinition>(bears.into()).cloned().unwrap();
        definition.cost.black = definition.cost.black.saturating_add(1);
        game.app.world_mut().entity_mut(Entity::from(bears)).insert(definition);

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        assert!(game.moved(blade).to(GRAVEYARD).of(p1));
        Ok(())
    }
}
