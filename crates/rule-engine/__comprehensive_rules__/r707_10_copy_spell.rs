use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, Res, ResMut, With};

use crate::Did;
use crate::MAY;
use crate::Resolve;
use crate::STACK;
use crate::TARGET;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;
use vocabulary::terms;

/// 707.10. To copy a spell, activated ability, or triggered ability means to put a copy of it
/// onto the stack; a copy of a spell isn’t cast and a copy of an activated ability isn’t
/// activated. A copy of a spell or ability copies both the characteristics of the spell or
/// ability and all decisions made for it, including modes, targets, the value of X, and
/// additional or alternative costs. (See rule 601, “Casting Spells.”) Choices that are
/// normally made on resolution are not copied. If an effect of the copy refers to objects
/// used to pay its costs, it uses the objects used to pay the costs of the original spell or
/// ability. A copy of a spell is owned by the player under whose control it was put on the
/// stack. A copy of a spell or ability is controlled by the player under whose control it was
/// put on the stack. A copy of a spell is itself a spell, even though it has no spell card
/// associated with it. A copy of an ability is itself an ability.
///
/// # See also
///
/// 707.10c Some effects copy a spell or ability and state that its controller may choose new
/// targets for the copy. The player may leave any number of the targets unchanged, even if
/// those targets would be illegal. If the player chooses to change some or all of the
/// targets, the new targets must be legal. Once the player has decided what the copy’s
/// targets will be, the copy is put onto the stack with those targets.
///
/// # Notes
///
/// Only spells are copied here (storm, gravestorm, demonstrate). Copying an ability
/// (“a copy of a spell isn’t cast and a copy of an activated ability isn’t activated”)
/// and 707.10f (“As that copy resolves, it ceases being a copy of a spell and becomes a
/// token permanent”) have no card yet: a copy of a permanent spell enters as the copy
/// entity itself today. A spell that left the stack (countered) is still copied
/// (113.7a, 608.2h): its old entity keeps its definition and chosen target as last known
/// information after `zones::move_object`, and `perform_copies` copies it unless an
/// `InZone` present is not the stack. A countered or fizzled copy moves like any spell
/// and then ceases to exist at the next state-based check (704.5e, 707.10a “If a copy of
/// a spell is in a zone other than the stack, it ceases to exist”): the move keeps
/// `SpellCopy` on the new object (400.6) and 704.5e removes it. The decisions stored
/// on a spell entity are its single
/// chosen target, its chosen modes (`stack::ChosenModes`, 700.2g: “A copy of a modal spell
/// or ability copies the mode(s) chosen for it”) and its paid additional and alternative
/// cost markers (`stack::CastWithAdditionalCosts`, `stack::CastWithAlternativeCost`), and a
/// copy carries them (707.10: a copy “copies … all decisions made for it, including modes,
/// targets, the value of X, and additional or alternative costs”), and a copy of a bestowed
/// Aura spell carries `Bestowed` too (702.103c), so it enters attached as an Aura; X is still not
/// stored anywhere, so a copy shares the original’s characteristics and those decisions (707.2 for
/// an object on the stack), and new targets are this rule’s own stage (707.10c). Choosing
/// new targets for a copy of a modal spell is not modelled: the copy keeps the original's
/// mode and its target. No card in the pool copies a modal spell (storm, gravestorm and
/// demonstrate copy only the spell that has them, and replication technique copies a
/// permanent spell), so that case has no test. A copy is not cast, so its markers are copied with
/// nothing pending and fire no cast trigger. The alternative-cost marker copy above has no test: no
/// card in the pool copies a spell cast with an alternative cost (review finding, casualty
/// round 1), so only the additional-cost half is proven (the replicate test). A copy of a
/// mutating spell (702.140a) likewise gets `AwaitingNewTargets` and its new-targets choice
/// (707.10c) from the target the carried alternative cost wrote (`ActionCost::target`),
/// and merges on resolution through the mutating form the carried marker decodes; no card
/// in the pool copies a mutating spell today (the copiers that copy the spell that has them
/// are on no mutate card, and every copy-target-spell card copies only an instant or
/// sorcery spell), so that path has no `MockGame` test yet. Not
/// modelled: “If an effect of the copy refers to objects used
/// to pay its costs, it uses the objects used to pay the costs of the original spell or
/// ability” — the objects used to pay a cost are not carried (the chosen objects are
/// removed with `UnpaidCastCostParts` at payment).
pub fn r707_10_copy_spell() -> ScheduleConfigs<ScheduleSystem> {
    (perform_copies, take_new_targets, ask_for_new_targets).chain()
}

type CopiedSpell<'w, 's> = Query<
    'w,
    's,
    (
        &'static cards::CardDefinition,
        Option<&'static zones::InZone>,
        Option<&'static stack::ChosenTarget>,
        Option<&'static stack::ChosenTargets>,
        Option<&'static stack::CastWithAlternativeCost>,
        Option<&'static stack::CastWithAdditionalCosts>,
        Option<&'static stack::ChosenModes>,
        Option<&'static cards::Bestowed>,
        Option<&'static cards::Prototyped>,
        Option<&'static cards::SplitCast>,
        Option<&'static stack::GiftPromisedTo>,
    ),
>;

type CopiesOnStack<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::CardDefinition,
        &'static cards::Controller,
        Option<&'static stack::CastingStage>,
        Option<&'static cards::Bestowed>,
        Option<&'static stack::CastWithAlternativeCost>,
    ),
    With<stack::SpellCopy>,
>;

fn perform_copies(
    mut copies: MessageReader<Resolve<events::CopySpell>>,
    mut did_copies: MessageWriter<Did<events::CopySpell>>,
    mut commands: Commands,
    spells: CopiedSpell,
    zones: zones::ZoneLookup,
) {
    for copy in copies.read() {
        let Ok((
            definition,
            in_zone,
            chosen_target,
            chosen_targets,
            alternative,
            additional,
            chosen_modes,
            bestowed,
            prototyped,
            split_cast,
            gift_promised_to,
        )) = spells.get(copy.spell)
        else {
            continue;
        };
        if in_zone.is_some_and(|in_zone| !zones.contains(STACK, **in_zone)) {
            continue;
        }
        let Some(stack_zone) = zones.find(STACK, None) else {
            continue;
        };
        let bestowed_enchant = bestowed.copied().and_then(|keyword| {
            terms::CastForm::Bestowed(*keyword).considered_definition(definition).enchant()
        });
        let alternative_target =
            alternative.and_then(|alternative| alternative.target.as_deref().cloned());
        let has_targets = split_cast
            .map_or_else(
                || {
                    definition.spell_ability().and_then(|effect| {
                        terms::fused_target_requirements(effect).into_iter().next()
                    })
                },
                |split| {
                    (**split).considered_definition(definition).spell_ability().and_then(|effect| {
                        terms::fused_target_requirements(effect).into_iter().next()
                    })
                },
            )
            .or(alternative_target)
            .or_else(|| bestowed_enchant.map(|filter| effects::target(1, filter)))
            .or_else(|| definition.enchant().map(|filter| effects::target(1, filter)))
            .is_some();
        bevy::log::debug!(
            target: "verdigris::707.10",
            spell = ?copy.spell,
            player = ?copy.player,
            amount = copy.amount,
            has_targets,
            "putting copies of a spell on the stack"
        );
        for _ in 0..copy.amount {
            let mut bundle = commands.spawn((
                without_keyword(definition, copy.except),
                cards::Owner(copy.player),
                cards::Controller(copy.player),
                zones::InZone(stack_zone),
                stack::SpellCopy,
            ));
            if let Some(chosen) = chosen_target {
                bundle.insert(*chosen);
            }
            if let Some(chosen) = chosen_targets {
                bundle.insert(chosen.clone());
            }
            if let Some(modes) = chosen_modes {
                bundle.insert(modes.clone());
            }
            if let Some(held) = bestowed {
                bundle.insert(*held);
            }
            if let Some(held) = prototyped {
                bundle.insert(*held);
            }
            if let Some(held) = split_cast {
                bundle.insert(*held);
            }
            if let Some(alternative) = alternative {
                bundle.insert(alternative.clone());
            }
            if let Some(additional) = additional {
                bundle.insert(stack::CastWithAdditionalCosts {
                    pending: Vec::new(),
                    ..additional.clone()
                });
            }
            if let Some(promised_to) = gift_promised_to {
                bundle.insert(*promised_to);
            }
            if has_targets {
                bundle.insert(stack::CastingStage::AwaitingNewTargets);
            }
        }
        did_copies.write(Did(**copy));
    }
}

fn take_new_targets(
    mut answered: MessageReader<actions::Answered>,
    mut became_target: MessageWriter<Did<events::BecomeTarget>>,
    mut commands: Commands,
    copies: CopiesOnStack,
    stages: Query<&stack::CastingStage, With<stack::SpellCopy>>,
    targeted_players: Query<(), With<players::Player>>,
) {
    for answer in answered.read() {
        let actions::Choice::Pick(choice) = &answer.choice else {
            continue;
        };
        let Some(copy) = choice.source else {
            continue;
        };
        if copies.get(copy).is_err() {
            continue;
        }
        let actions::Action::Choose(picked) = &answer.answer else {
            continue;
        };
        if choice.id == MAY {
            if stages.get(copy) != Ok(&stack::CastingStage::AwaitingNewTargets) {
                continue;
            }
            if picked.is_empty() {
                commands.entity(copy).remove::<stack::CastingStage>();
            } else {
                commands.entity(copy).insert(stack::CastingStage::AwaitingTargets);
            }
            bevy::log::debug!(
                target: "verdigris::707.10c",
                ?copy,
                choose_new_targets = !picked.is_empty(),
                "new-target decision for a copy"
            );
            continue;
        }
        if choice.id != TARGET {
            continue;
        }
        if stages.get(copy) != Ok(&stack::CastingStage::AwaitingTargets) {
            continue;
        }
        for &chosen in picked {
            let target = if targeted_players.get(chosen).is_ok() {
                terms::ObjectOrPlayer::Player(terms::PlayerId(chosen))
            } else {
                terms::ObjectOrPlayer::Object(chosen)
            };
            became_target.write(Did(events::BecomeTarget {
                target,
                targeted_by: copy,
            }));
        }
        let mut entity = commands.entity(copy);
        entity.insert(stack::ChosenTargets {
            targets: picked.clone(),
        });
        if let Some(&first) = picked.first() {
            entity.insert(stack::ChosenTarget(first));
        }
        commands.entity(copy).remove::<stack::CastingStage>();
        bevy::log::debug!(
            target: "verdigris::707.10c",
            ?copy,
            targets = ?picked,
            "new targets decided for a copy"
        );
    }
}

fn new_target_choice(
    copy: Entity,
    controller: players::PlayerId,
    target: &effects::Target,
) -> actions::PickChoice {
    actions::PickChoice {
        id: TARGET,
        player: controller,
        source: Some(copy),
        among: actions::Candidates::Matching {
            filter: target.filter.clone() & !effects::Filter::source(),
            context: events::AbilityContext {
                spell_or_ability: copy,
            },
            check: actions::CandidateCheck::BecomeTarget,
        },
        count: actions::Count::from_range(target.min, target.count),
        ordered: false,
    }
}

fn ask_for_new_targets(
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    pending: Res<actions::PendingChoice>,
    mut failures: ResMut<datalog::TranslationFailures>,
    copies: CopiesOnStack,
    answers: datalog::Answers,
) {
    if pending.into_inner().is_some() {
        return;
    }
    for (copy, definition, controller, stage, bestowed, alternative) in copies.iter() {
        let bestowed_enchant = bestowed.copied().and_then(|keyword| {
            terms::CastForm::Bestowed(*keyword).considered_definition(definition).enchant()
        });
        let Some(target) = definition
            .spell_ability()
            .and_then(|effect| effect.target.clone())
            .or_else(|| alternative.and_then(|alternative| alternative.target.as_deref().cloned()))
            .or_else(|| bestowed_enchant.map(|filter| effects::target(1, filter)))
            .or_else(|| definition.enchant().map(|filter| effects::target(1, filter)))
        else {
            continue;
        };
        match stage {
            Some(&stack::CastingStage::AwaitingNewTargets) => {
                let choice = new_target_choice(copy, **controller, &target);
                let has_legal =
                    match datalog::Solver::pick_candidates(&answers, &choice, choice.player) {
                        Ok(listed) => {
                            listed.iter().any(|(_, legality)| *legality == rules::Legality::Legal)
                        }
                        Err(error) => {
                            failures.push(error);
                            false
                        }
                    };
                if !has_legal {
                    commands.entity(copy).remove::<stack::CastingStage>();
                    continue;
                }
                asks.write(actions::Ask(actions::Choice::Pick(
                    actions::PickChoice::from_may(**controller, copy, Some(copy)),
                )));
                bevy::log::debug!(
                    target: "verdigris::707.10c",
                    ?copy,
                    player = ?**controller,
                    "asking whether to choose new targets for a copy"
                );
                return;
            }
            Some(&stack::CastingStage::AwaitingTargets) => {
                asks.write(actions::Ask(actions::Choice::Pick(new_target_choice(
                    copy,
                    **controller,
                    &target,
                ))));
                bevy::log::debug!(
                    target: "verdigris::707.10c",
                    ?copy,
                    player = ?**controller,
                    "asking for new targets for a copy"
                );
                return;
            }
            _ => {}
        }
    }
}

fn without_keyword(
    definition: &cards::CardDefinition,
    except: Option<terms::KeywordId>,
) -> cards::CardDefinition {
    let mut copied = definition.clone();
    if let Some(keyword) = except {
        copied.text.retain(|ability| {
            !matches!(
                ability,
                vocabulary::logic::Ability::Static(terms::StaticAbility::Keyword(found))
                    if found.id == keyword
            )
        });
    }
    copied
}

#[cfg(test)]
mod tests {

    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};

    #[test]
    fn a_copy_of_a_prototyped_permanent_has_the_alternative_characteristics() -> TestResult {
        let prototype = vocabulary::terms::CastForm::Prototype(vocabulary::terms::KeywordId(
            "702.160a/prototype",
        ));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([RUST_GOLIATH, REPLICATION_TECHNIQUE]).mana_pool(mana![3, G, G, 4, U]),
            P2.battlefield([FOREST]),
        ]);
        let [goliath] = game.player(p1).cards_in(HAND).exactly::<1>(RUST_GOLIATH)?;
        let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
        let [their_forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

        game.play([
            p1.cast_in_form(goliath, prototype).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [goliath] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RUST_GOLIATH)?;
        assert_eq!(game.pt(goliath), Some(crate::pt!(3, 5)));

        game.play([
            p1.cast(technique).targeting(goliath).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.accept()])?;
        game.play([
            p1.accept(),
            TestPlayerActions::of(p1).targeting(goliath),
            p2.accept(),
            TestPlayerActions::of(p2).targeting(their_forest),
        ])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(RUST_GOLIATH)?;
        for copy in copies {
            assert_eq!(
                game.pt(copy),
                Some(crate::pt!(3, 5)),
                "718.3d: a copy of a permanent that was a prototyped spell has only the alternative power and toughness"
            );
        }
        Ok(())
    }
}
