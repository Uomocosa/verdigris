use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, Res, ResMut, With};

use crate::Attempt;
use crate::Did;
use crate::MAY;
use crate::RESOLUTION_CAUSE;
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
/// round 1), so only the additional-cost half is proven (the replicate test). Not
/// modelled: “If an effect of the copy refers to objects used
/// to pay its costs, it uses the objects used to pay the costs of the original spell or
/// ability” — the objects used to pay a cost are not carried (the chosen objects are
/// removed with `UnpaidCastCostParts` at payment).
pub fn r707_10_copy_spell() -> ScheduleConfigs<ScheduleSystem> {
    (
        ask_which_opponent,
        opponent_chosen,
        perform_copies,
        take_new_targets,
        ask_for_new_targets,
    )
        .chain()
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
    ),
    With<stack::SpellCopy>,
>;

fn ask_which_opponent(
    mut requests: MessageReader<events::OpponentCopyRequest>,
    mut asks: MessageWriter<actions::Ask>,
    mut copies: MessageWriter<Attempt<events::CopySpell>>,
    mut failures: ResMut<datalog::TranslationFailures>,
    answers: datalog::Answers,
) {
    for request in requests.read() {
        let choice = actions::PickChoice {
            id: events::CHOOSE_OPPONENT,
            player: request.chooser,
            source: Some(request.spell),
            among: actions::Candidates::Matching {
                filter: effects::Filter::player()
                    & effects::Filter::controlled_by(rules::Players::Opponents),
                context: events::AbilityContext {
                    spell_or_ability: *request.chooser,
                },
                check: actions::CandidateCheck::None,
            },
            count: actions::Count::exactly(1),
            ordered: false,
        };
        let opponents: Vec<Entity> =
            match datalog::Solver::pick_candidates(&answers, &choice, choice.player) {
                Ok(listed) => listed
                    .into_iter()
                    .filter(|(_, legality)| *legality == rules::Legality::Legal)
                    .map(|(entity, _)| entity)
                    .collect(),
                Err(error) => {
                    failures.push(error);
                    Vec::new()
                }
            };
        bevy::log::debug!(
            target: "verdigris::702.144a",
            spell = ?request.spell,
            chooser = ?request.chooser,
            opponents = ?opponents,
            "demonstrate: opponents who may copy"
        );
        if let [opponent] = opponents.as_slice() {
            copies.write(Attempt(events::CopySpell {
                spell: request.spell,
                player: players::PlayerId(*opponent),
                amount: 1,
                cause: request.cause,
                except: None,
            }));
            continue;
        }
        if !opponents.is_empty() {
            asks.write(actions::Ask(actions::Choice::Pick(choice)));
        }
    }
}

fn opponent_chosen(
    mut answered: MessageReader<actions::Answered>,
    mut copies: MessageWriter<Attempt<events::CopySpell>>,
) {
    for answer in answered.read() {
        let actions::Choice::Pick(choice) = &answer.choice else {
            continue;
        };
        if choice.id != events::CHOOSE_OPPONENT {
            continue;
        }
        let actions::Action::Choose(chosen) = &answer.answer else {
            continue;
        };
        let (Some(&opponent), Some(spell)) = (chosen.first(), choice.source) else {
            continue;
        };
        copies.write(Attempt(events::CopySpell {
            spell,
            player: players::PlayerId(opponent),
            amount: 1,
            cause: RESOLUTION_CAUSE,
            except: None,
        }));
    }
}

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
    for (copy, definition, controller, stage, bestowed) in copies.iter() {
        let bestowed_enchant = bestowed.copied().and_then(|keyword| {
            terms::CastForm::Bestowed(*keyword).considered_definition(definition).enchant()
        });
        let Some(target) = definition
            .spell_ability()
            .and_then(|effect| effect.target.clone())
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
    use bevy::prelude::Entity;

    use crate::mana;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn storm_copies_empty_the_warrens_for_each_spell_cast_before_it_this_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, LIGHTNING_BOLT, EMPTY_THE_WARRENS])
                .mana_pool(mana![R, R, 3, R]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [first, second] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
        let [warrens] = game.player(p1).cards_in(HAND).exactly::<1>(EMPTY_THE_WARRENS)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([
            p1.cast(first).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(second).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 14);

        game.play([p1.cast(warrens).pass_priority()])?;
        let [warrens_on_stack] = game.stack().exactly::<1>(EMPTY_THE_WARRENS)?;
        game.play([
            p2.cast(cancel).targeting(warrens_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [_a, _b, _c, _d] = game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(GOBLIN_TOKEN)?;
        assert_eq!(game.life(p2), 14);
        Ok(())
    }

    #[test]
    fn gravestorm_copies_ominous_harvest_for_each_permanent_put_into_a_graveyard_this_turn()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([
                MURDER,
                MURDER,
                MURDER,
                OMINOUS_HARVEST,
                EXPLOSIVE_DERAILMENT,
            ])
            .mana_pool(mana![1, B, B, 1, B, B, 2, B, 1, B, B, 4, R]),
            P2.battlefield([
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                DECAYED_ZOMBIE_TOKEN,
                BONESPLITTER,
            ]),
        ]);
        let [murder_one, murder_two, murder_three] =
            game.player(p1).cards_in(HAND).exactly::<3>(MURDER)?;
        let [harvest] = game.player(p1).cards_in(HAND).exactly::<1>(OMINOUS_HARVEST)?;
        let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
        let [bears_one, bears_two, bears_three] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<3>(GRIZZLY_BEARS)?;
        let [decayed_zombie] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DECAYED_ZOMBIE_TOKEN)?;
        let [bonesplitter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;

        game.play([
            p1.cast(murder_one).targeting(bears_one).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(murder_two).targeting(bears_two).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 2);

        game.play([p1.cast(derailment).choose_modes(&[0, 1])])?;
        game.play([
            TestPlayerActions::of(p1)
                .targeting(decayed_zombie)
                .targeting(bonesplitter)
                .pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bonesplitter).to(GRAVEYARD).of(p2));
        assert_eq!(
            game.player(p2).cards_in(BATTLEFIELD).count(),
            1,
            "the token is gone too"
        );

        game.play([p1.cast(harvest).targeting(p2)])?;
        game.play([
            p1.cast(murder_three).targeting(bears_three).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.player(p2).cards_in(GRAVEYARD).count(), 4);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([
            p1.decline(),
            p1.decline(),
            p1.decline(),
            p1.decline(),
            p1.decline(),
        ])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        assert_eq!(game.life(p2), 14);
        assert_eq!(game.player(p2).cards_in(HAND).count(), 6);
        Ok(())
    }

    #[test]
    fn demonstrate_makes_a_copy_for_you_and_a_copy_for_an_opponent() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([REPLICATION_TECHNIQUE]).mana_pool(mana![4, U]),
            P2.battlefield([FOREST]),
        ]);
        let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
        let [my_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [their_forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

        game.play([
            p1.cast(technique).targeting(my_bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.accept()])?;
        game.play([
            p1.accept(),
            TestPlayerActions::of(p1).targeting(my_bears),
            p2.accept(),
            TestPlayerActions::of(p2).targeting(their_forest),
        ])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [_one, _two, _three] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(GRIZZLY_BEARS)?;
        let [_real, _token] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
        Ok(())
    }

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

    #[test]
    fn demonstrate_declined_copies_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([REPLICATION_TECHNIQUE]).mana_pool(mana![4, U]),
            P2,
        ]);
        let [technique] = game.player(p1).cards_in(HAND).exactly::<1>(REPLICATION_TECHNIQUE)?;
        let [my_bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(technique).targeting(my_bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.decline()])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [_real, _token] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn replicate_copies_train_of_thought_for_each_payment() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([TRAIN_OF_THOUGHT]).mana_pool(mana![3, U, U, U]), P2]);
        let [train] = game.player(p1).cards_in(HAND).exactly::<1>(TRAIN_OF_THOUGHT)?;
        game.play([p1.cast(train).accept()])?;
        game.play([p1.accept()])?;
        game.play([p1.decline()])?;
        assert_eq!(game.mana_pool(p1), mana![]);
        game.pass_priority_all()?;
        let [a, b, c] = game.stack().exactly::<3>(TRAIN_OF_THOUGHT)?;
        let copies: Vec<Entity> = [a, b, c]
            .into_iter()
            .map(|card| *card)
            .filter(|entity| game.has::<stack::SpellCopy>(*entity))
            .collect();
        assert_eq!(copies.len(), 2, "707.10: two copies for two payments");
        for copy in copies {
            assert_eq!(
                game.get::<stack::CastWithAdditionalCosts>(copy).map(|marker| marker
                    .times_paid(vocabulary::terms::KeywordId("702.56a/replicate"), 0)),
                Some(2),
                "707.10: the copy carries the additional costs paid for the original"
            );
            assert!(
                game.get::<stack::CastWithAdditionalCosts>(copy)
                    .is_some_and(|marker| marker.pending.is_empty()),
                "707.10: a copy is not cast, so no cost is pending on it"
            );
        }
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        assert_eq!(game.player(p1).cards_in(HAND).count(), 3);
        Ok(())
    }

    #[test]
    fn multiple_instances_of_replicate_each_pay_separately() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([GARY_REPLICATOR]).mana_pool(mana![3, U, U]), P2]);
        let [gary] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_REPLICATOR)?;
        game.play([p1.cast(gary).decline()])?;
        game.play([p1.accept()])?;
        game.play([p1.decline()])?;
        assert_eq!(game.mana_pool(p1), mana![]);
        game.pass_priority_all()?;
        let [a, b] = game.stack().exactly::<2>(GARY_REPLICATOR)?;
        let copies: Vec<Entity> = [a, b]
            .into_iter()
            .map(|card| *card)
            .filter(|entity| game.has::<stack::SpellCopy>(*entity))
            .collect();
        assert_eq!(
            copies.len(),
            1,
            "702.56b: one copy for the one instance paid"
        );
        assert_eq!(
            game.get::<stack::CastWithAdditionalCosts>(copies[0])
                .map(|marker| marker
                    .times_paid(vocabulary::terms::KeywordId("702.56a/replicate"), 1)),
            Some(1),
            "702.56b: the copy carries the second instance's payment"
        );
        assert_eq!(
            game.get::<stack::CastWithAdditionalCosts>(copies[0])
                .map(|marker| marker
                    .times_paid(vocabulary::terms::KeywordId("702.56a/replicate"), 0)),
            Some(0),
            "702.56b: the first instance was not paid"
        );
        Ok(())
    }

    #[test]
    fn train_of_thought_without_replicate_draws_one_and_does_not_trigger() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([TRAIN_OF_THOUGHT]).mana_pool(mana![1, U]), P2]);
        let [train] = game.player(p1).cards_in(HAND).exactly::<1>(TRAIN_OF_THOUGHT)?;
        game.play([p1.cast(train).decline()])?;
        assert_eq!(game.trigger_sources().len(), 0);
        game.pass_priority_all()?;
        assert_eq!(game.player(p1).cards_in(HAND).count(), 1);
        Ok(())
    }

    #[test]
    fn replicate_copies_a_countered_train_of_thought() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TRAIN_OF_THOUGHT]).mana_pool(mana![2, U, U]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [train] = game.player(p1).cards_in(HAND).exactly::<1>(TRAIN_OF_THOUGHT)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast(train).accept()])?;
        game.play([p1.decline()])?;
        game.play([p1.pass_priority()])?;
        let [train_on_stack] = game.stack().exactly::<1>(TRAIN_OF_THOUGHT)?;
        game.play([p2.cast(cancel).targeting(train_on_stack)])?;
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        assert_eq!(game.player(p1).cards_in(HAND).count(), 1);
        Ok(())
    }

    #[test]
    fn replicate_copies_a_countered_pyromatics() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([PYROMATICS]).mana_pool(mana![2, R, R]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [pyromatics] = game.player(p1).cards_in(HAND).exactly::<1>(PYROMATICS)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast(pyromatics).accept()])?;
        game.play([p1.decline()])?;
        game.play([TestPlayerActions::of(p1).targeting(p2).pass_priority()])?;
        let [pyromatics_on_stack] = game.stack().exactly::<1>(PYROMATICS)?;
        game.play([
            p2.cast(cancel).targeting(pyromatics_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;
        game.pass_priority_all()?;
        assert_eq!(game.life(p2), 19);
        Ok(())
    }

    #[test]
    fn an_epic_spell_is_copied_at_each_upkeep_and_its_copies_do_not_copy_again() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ENDLESS_SWARM, GRIZZLY_BEARS, GRIZZLY_BEARS]).mana_pool(mana![5, G, G, G]),
            P2,
        ]);
        let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
        game.play([p1.cast(swarm).pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SNAKE_TOKEN)?;
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1
        );

        for _ in 0..200 {
            let turn = *game.turn();
            if turn.number == 3 && turn.step == turns::Step::Upkeep && turn.active == p1.id {
                break;
            }
            game.pass_priority_all()?;
        }
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(SNAKE_TOKEN)?;
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.50a: the copy has no epic ability"
        );

        for _ in 0..200 {
            let turn = *game.turn();
            if turn.number == 5 && turn.step == turns::Step::Upkeep && turn.active == p1.id {
                break;
            }
            game.pass_priority_all()?;
        }
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.player(p1).cards_in(BATTLEFIELD).exactly::<7>(SNAKE_TOKEN)?;
        assert_eq!(
            game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.50a: still the one delayed trigger"
        );
        Ok(())
    }
}
