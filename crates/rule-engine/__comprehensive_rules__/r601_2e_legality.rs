use bevy::prelude::{Commands, Entity, Has, MessageWriter, Query, ResMut};

use crate::Did;
use crate::HAND;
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

const PAY_COST_CARDS: actions::ChoiceId = actions::ChoiceId("601.2h");

fn cost_part_choice(
    spell: Entity,
    controller: players::PlayerId,
    part: &terms::CostPart,
) -> actions::PickChoice {
    let zone = match part.from_zone() {
        terms::ZoneName::Library
        | terms::ZoneName::Hand
        | terms::ZoneName::Graveyard
        | terms::ZoneName::Command => terms::OwnedZoneName::new(part.from_zone()).of(rules::YOU),
        terms::ZoneName::Battlefield => terms::Zone::Battlefield {
            name: terms::BattlefieldName::new(terms::ZoneName::Battlefield),
            under: rules::YOU,
        },
        terms::ZoneName::Exile => terms::Zone::Exile,
        terms::ZoneName::Stack => terms::Zone::Stack,
    };
    let check = match part {
        terms::CostPart::Exile { .. }
        | terms::CostPart::ReturnToHand { .. }
        | terms::CostPart::Tap { .. }
        | terms::CostPart::Permanent(_)
        | terms::CostPart::SelfCost(_)
        | terms::CostPart::TapOthers(_)
        | terms::CostPart::ExileMaterials(_)
        | terms::CostPart::ChooseOpponent { .. } => actions::CandidateCheck::None,
        terms::CostPart::Sacrifice { .. } => actions::CandidateCheck::Sacrifice {
            cause: rules::EventId("601.2h/pay-cost"),
        },
        terms::CostPart::Discard { .. } => actions::CandidateCheck::Discard {
            cause: rules::EventId("601.2h/pay-cost"),
        },
    };
    let count = match part {
        terms::CostPart::Tap { .. } => actions::Count::up_to(part.count()),
        _ => actions::Count::exactly(part.count()),
    };
    let unpayable = vocabulary::logic::Cost::unpayable_part()
        .filter()
        .cloned()
        .unwrap_or_else(effects::Filter::permanent);
    let filter = match part {
        terms::CostPart::Tap { filter, .. } => {
            filter.clone()
                & effects::Filter::controlled_by(rules::Players::You)
                & effects::Filter::from(!rules::has::<cards::Tapped>())
                & !effects::Filter::source()
        }
        terms::CostPart::ChooseOpponent { filter } => filter.clone(),
        terms::CostPart::Sacrifice { filter, .. } => {
            filter.clone()
                & effects::Filter::controlled_by(rules::Players::You)
                & !effects::Filter::source()
        }
        terms::CostPart::ReturnToHand { filter, .. } => {
            filter.clone()
                & effects::Filter::controlled_by(rules::Players::You)
                & effects::Filter::from(rules::has::<cards::Tapped>())
                & !effects::Filter::source()
        }
        terms::CostPart::Permanent(_)
        | terms::CostPart::SelfCost(_)
        | terms::CostPart::TapOthers(_)
        | terms::CostPart::ExileMaterials(_) => unpayable,
        _ => {
            part.filter().cloned().unwrap_or(unpayable)
                & effects::Filter::from_in_zone(zone)
                & !effects::Filter::source()
        }
    };
    actions::PickChoice {
        id: PAY_COST_CARDS,
        player: controller,
        source: Some(spell),
        among: actions::Candidates::Matching {
            filter,
            context: events::AbilityContext {
                spell_or_ability: spell,
            },
            check,
        },
        count,
        ordered: false,
    }
}

const fn activation_part(part: &terms::CostPart) -> bool {
    matches!(
        part,
        terms::CostPart::Permanent(_)
            | terms::CostPart::SelfCost(_)
            | terms::CostPart::TapOthers(_)
            | terms::CostPart::ExileMaterials(_)
    )
}

fn tap_answer_count(part: &terms::CostPart, chosen_for_part: u32, legal: usize) -> actions::Count {
    let needed = part.min_count().saturating_sub(chosen_for_part);
    let min = u32::from(needed != 0);
    let max =
        part.count().saturating_sub(chosen_for_part).min(u32::try_from(legal).unwrap_or(u32::MAX));
    actions::Count { min, max }
}

fn legal_cost_cards(
    answers: &datalog::Answers,
    failures: &mut datalog::TranslationFailures,
    choice: &actions::PickChoice,
) -> Vec<Entity> {
    match datalog::Solver::pick_candidates(answers, choice, choice.player) {
        Ok(listed) => listed
            .into_iter()
            .filter(|(_, legality)| *legality == rules::Legality::Legal)
            .map(|(entity, _)| entity)
            .collect(),
        Err(error) => {
            failures.push(error);
            Vec::new()
        }
    }
}

fn has_a_legal_target(
    answers: &datalog::Answers,
    failures: &mut datalog::TranslationFailures,
    choice: &actions::PickChoice,
) -> bool {
    match datalog::Solver::pick_candidates(answers, choice, choice.player) {
        Ok(listed) => listed.iter().any(|(_, legality)| *legality == rules::Legality::Legal),
        Err(error) => {
            failures.push(error);
            false
        }
    }
}

fn target_choice(
    spell: Entity,
    controller: players::PlayerId,
    target: &effects::Target,
) -> actions::PickChoice {
    actions::PickChoice {
        id: TARGET,
        player: controller,
        source: Some(spell),
        among: actions::Candidates::Matching {
            filter: target.filter.clone() & !effects::Filter::source(),
            context: events::AbilityContext {
                spell_or_ability: spell,
            },
            check: actions::CandidateCheck::BecomeTarget,
        },
        count: actions::Count::from_range(target.min, target.count),
        ordered: false,
    }
}

fn next_unpaid_part(
    parts: &[stack::UnpaidCastCostPart],
    chosen_len: usize,
) -> Option<(stack::UnpaidCastCostPart, usize)> {
    let mut remaining = chosen_len;
    for entry in parts {
        if activation_part(&entry.part) {
            return Some((entry.clone(), remaining));
        }
        let count = usize::try_from(entry.part.count()).unwrap_or(usize::MAX);
        if remaining >= count {
            remaining = remaining.saturating_sub(count);
        } else {
            return Some((entry.clone(), remaining));
        }
    }
    None
}

fn untap_the_chosen_tap_cards(
    commands: &mut bevy::prelude::Commands,
    parts: &stack::UnpaidCastCostParts,
) {
    let mut chosen = parts.chosen.iter();
    for entry in &parts.parts {
        let count = usize::try_from(entry.part.count()).unwrap_or(usize::MAX);
        for card in chosen.by_ref().take(count) {
            if matches!(entry.part, terms::CostPart::Tap { .. }) {
                commands.entity(*card).remove::<cards::Tapped>();
            }
        }
    }
}

fn return_to_before_the_cast(
    commands: &mut Commands,
    rejected: &mut MessageWriter<actions::Rejected>,
    outcome: Option<&stack::CastDuringResolutionOutcome>,
    cast_from: &Query<&stack::CastFromZone>,
    zones: &zones::ZoneLookup,
    spell: Entity,
    definition: &cards::CardDefinition,
    owner: cards::Owner,
    has_token: bool,
    rejection: fn(Entity) -> actions::Rejected,
) {
    if let Some(outcome) = outcome {
        commands.write_message(Did(events::CastDuringResolution {
            card: outcome.card,
            player: outcome.player,
            cause: outcome.cause,
            source: outcome.source,
            cost: outcome.cost.clone(),
            cast: false,
            agreed: false,
        }));
    }
    let destination = cast_from.get(spell).ok().map(|zone| **zone).or_else(|| {
        bevy::log::warn!(
            target: "verdigris::732.1",
            ?spell,
            "missing CastFromZone on illegally cast spell; falling back to hand"
        );
        zones.find(HAND, Some(*owner))
    });
    if let Some(destination) = destination {
        let moved = zones::move_object(
            commands,
            spell,
            definition.clone(),
            owner,
            has_token.then_some(cards::Token),
            destination,
        );
        rejected.write(rejection(moved));
    } else {
        rejected.write(rejection(spell));
    }
}

type ProposedSpell<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::CardDefinition,
        &'static cards::Controller,
        &'static cards::Owner,
        Has<cards::Token>,
        &'static stack::UnpaidCastCostParts,
        Option<&'static stack::CastingStage>,
        Option<&'static stack::ChosenTarget>,
        Option<&'static stack::CastDuringResolutionOutcome>,
        Option<&'static stack::ChosenModes>,
    ),
>;

fn spell_or_mode_target(
    considered: &cards::CardDefinition,
    chosen_modes: Option<&stack::ChosenModes>,
    form: terms::CastForm,
) -> Option<effects::Target> {
    match (
        considered.spell_ability().and_then(|effect| effect.modes()),
        chosen_modes,
    ) {
        (Some(modes), Some(chosen)) => chosen
            .entries
            .iter()
            .filter(|entry| entry.target.is_none())
            .find_map(|entry| modes.modes.get(entry.mode).and_then(|mode| mode.target.clone())),
        (Some(_), None) => None,
        _ => considered
            .spell_ability()
            .and_then(|effect| terms::fused_target_requirements(effect).into_iter().next())
            .or_else(|| form.mutate_target(considered))
            .or_else(|| considered.enchant().map(|filter| effects::target(1, filter))),
    }
}

fn clear_cast_costs(commands: &mut Commands, spell: Entity) {
    commands.entity(spell).remove::<(
        stack::CastWithAlternativeCost,
        stack::CastWithAdditionalCosts,
        stack::UnpaidCastCostParts,
    )>();
}

fn refuse_cast(
    commands: &mut Commands,
    rejected: &mut MessageWriter<actions::Rejected>,
    parts: &stack::UnpaidCastCostParts,
    outcome: Option<&stack::CastDuringResolutionOutcome>,
    cast_from: &Query<&stack::CastFromZone>,
    zones: &zones::ZoneLookup,
    cast: (Entity, &cards::CardDefinition, cards::Owner, bool),
    rejection: fn(Entity) -> actions::Rejected,
) {
    let (spell, definition, owner, has_token) = cast;
    clear_cast_costs(commands, spell);
    untap_the_chosen_tap_cards(commands, parts);
    return_to_before_the_cast(
        commands, rejected, outcome, cast_from, zones, spell, definition, owner, has_token,
        rejection,
    );
}

fn target_still_to_ask(
    rules: &rules::Rules,
    target: Option<&effects::Target>,
    spell: Entity,
    controller: players::PlayerId,
    considered: &cards::CardDefinition,
    chosen_modes: Option<&stack::ChosenModes>,
    chosen_target: Option<&stack::ChosenTarget>,
    chosen_is_empty: bool,
) -> Option<effects::Target> {
    let required = target.filter(|target| {
        rules.target_required(
            target,
            spell,
            controller,
            stack::PaidAlternative::InWorld,
            stack::PaidAdditional::InWorld,
        )
    })?;
    if (chosen_target.is_none()
        || (considered.spell_ability().and_then(|effect| effect.modes()).is_some()
            && chosen_modes
                .is_some_and(|chosen| chosen.entries.iter().any(|entry| entry.target.is_none()))))
        && chosen_is_empty
    {
        Some(required.clone())
    } else {
        None
    }
}

fn adjusted_cost_choice(
    part: &terms::CostPart,
    choice: actions::PickChoice,
    chosen: u32,
    legal: Vec<Entity>,
    chosen_is_empty: bool,
) -> actions::PickChoice {
    match part {
        terms::CostPart::Tap { .. } => actions::PickChoice {
            count: tap_answer_count(part, chosen, legal.len()),
            among: actions::Candidates::Fixed(legal.into_iter().collect()),
            ..choice
        },
        _ if chosen_is_empty => choice,
        _ => actions::PickChoice {
            among: actions::Candidates::Fixed(legal.into_iter().collect()),
            ..choice
        },
    }
}

/// 601.2e The game checks to see if the proposed spell can legally be cast. If the proposed
/// spell is illegal, the game returns to the moment before the casting of that spell was
/// proposed (see rule 732, “Handling Illegal Actions”).
///
/// # Notes
///
/// The proposed spell’s non-mana cast-cost parts are recorded by 601.2c (escape's “Exile eight
/// other cards”, 702.138a) with no choice written yet, targets included; this check runs before
/// any of those choices is asked and again between parts, so a part the caster cannot pay
/// (fewer legal cards than the part needs) makes the cast illegal and returns the spell to where
/// it was proposed from, with no choice of that cast left pending. Once the part can be paid,
/// the spell's targets (if it has not chosen them yet) and then the part's cards are asked
/// here; the chosen cards are taken and paid at 601.2h. A card already chosen for an earlier
/// part of the same spell is no candidate for a later part (601.2h: “Partial payments are not
/// allowed”): it stays where it was until 601.2h pays it, so without the exclusion one card
/// could be chosen for two parts. The same exclusion applies within a part answered in
/// several picks (conspire's tap, 702.78a): a card chosen in an earlier answer to that part
/// is no candidate in the next, and one answer may tap fewer than the part still needs but
/// never none while it needs some; harmonize's tap needs none (`minimum` 0), so its answer
/// may still be empty. An activation part (`{T}` on the source, this card, tap others, craft
/// materials) in a casting cost is likewise unpayable here: the whole cast returns (732)
/// rather than the part being skipped.
pub fn r601_2e_legality(
    mut rejected: MessageWriter<actions::Rejected>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    proposed: ProposedSpell<'_, '_>,
    cast_from: Query<&stack::CastFromZone>,
    zones: zones::ZoneLookup,
    answers: datalog::Answers,
) {
    for (
        spell,
        definition,
        controller,
        owner,
        has_token,
        unpaid_parts,
        stage,
        chosen_target,
        outcome,
        chosen_modes,
    ) in proposed.iter()
    {
        if stage.is_some() {
            continue;
        }
        let Some((entry, remaining)) =
            next_unpaid_part(&unpaid_parts.parts, unpaid_parts.chosen.len())
        else {
            continue;
        };
        let part = &entry.part;
        let to_return = (spell, definition, *owner, has_token);
        if activation_part(part) {
            refuse_cast(
                &mut commands,
                &mut rejected,
                unpaid_parts,
                outcome,
                &cast_from,
                &zones,
                to_return,
                |spell| actions::Rejected::CannotPay { spell },
            );
            continue;
        }
        let choice = cost_part_choice(spell, **controller, part);
        let chosen = u32::try_from(remaining).unwrap_or(u32::MAX);
        let needed = usize::try_from(part.min_count().saturating_sub(chosen)).unwrap_or(usize::MAX);
        let mut legal = legal_cost_cards(&answers, &mut failures, &choice);
        legal.retain(|candidate| !unpaid_parts.chosen.contains(candidate));
        if legal.len() < needed {
            refuse_cast(
                &mut commands,
                &mut rejected,
                unpaid_parts,
                outcome,
                &cast_from,
                &zones,
                to_return,
                |spell| actions::Rejected::CannotPay { spell },
            );
            continue;
        }
        let form = answers.rules.announced_form(spell);
        let considered = form.considered_definition(definition);
        let target = spell_or_mode_target(&considered, chosen_modes, form);
        if let Some(target) = target_still_to_ask(
            &answers.rules,
            target.as_ref(),
            spell,
            **controller,
            &considered,
            chosen_modes,
            chosen_target,
            unpaid_parts.chosen.is_empty(),
        ) {
            let targets_to_ask = target_choice(spell, **controller, &target);
            if target.min > 0 && !has_a_legal_target(&answers, &mut failures, &targets_to_ask) {
                refuse_cast(
                    &mut commands,
                    &mut rejected,
                    unpaid_parts,
                    outcome,
                    &cast_from,
                    &zones,
                    to_return,
                    |spell| actions::Rejected::NoLegalTargets { spell },
                );
                continue;
            }
            asks.write(actions::Ask(actions::Choice::Pick(targets_to_ask)));
            commands.entity(spell).insert(stack::CastingStage::AwaitingTargets);
            continue;
        }
        let choice =
            adjusted_cost_choice(part, choice, chosen, legal, unpaid_parts.chosen.is_empty());
        asks.write(actions::Ask(actions::Choice::Pick(choice)));
        commands.entity(spell).insert(stack::CastingStage::AwaitingCostChoice);
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use vocabulary::prelude::*;
    use vocabulary::terms;

    #[test]
    fn casting_ox_of_agonas_with_escape_and_fewer_than_eight_other_cards_returns_it_to_the_graveyard()
    -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.graveyard([
                OX_OF_AGONAS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .mana_pool(mana![3, R, R]),
            P2,
        ]);
        let [ox] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(OX_OF_AGONAS)?;
        let err = game
            .play([p1.cast_in_form(
                ox,
                terms::CastForm::Alternative(terms::KeywordId("702.138a/escape"), 0),
            )])
            .unwrap_err();
        let [ox_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(OX_OF_AGONAS)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: ox_back.into()
            })
        );
        assert!(game.moved(ox).to(GRAVEYARD).of(p1));
        game.player(p1).cards_in(GRAVEYARD).exactly::<7>(GRIZZLY_BEARS)?;
        assert_eq!(game.mana_pool(p1), mana![3, R, R]);
        Ok(())
    }

    #[test]
    fn casting_radical_idea_with_jump_start_and_no_card_to_discard_returns_it_to_the_graveyard()
    -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.graveyard([RADICAL_IDEA]).mana_pool(mana![1, U]), P2]);
        let [radical_idea] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RADICAL_IDEA)?;
        let err = game.play([p1.cast(radical_idea).accept()]).unwrap_err();
        let [radical_idea_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RADICAL_IDEA)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: radical_idea_back.into()
            })
        );
        assert!(game.moved(radical_idea).to(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![1, U]);
        game.player(p1).cards_in(HAND).exactly::<0>(RADICAL_IDEA)?;
        Ok(())
    }

    #[test]
    fn casting_ravens_crime_with_retrace_and_no_land_to_discard_returns_it_to_the_graveyard()
    -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).graveyard([RAVENS_CRIME]).mana_pool(mana![B]),
            P2,
        ]);
        let [ravens_crime] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
        let err = game.play([p1.cast(ravens_crime).accept()]).unwrap_err();
        let [ravens_crime_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: ravens_crime_back.into()
            })
        );
        assert!(game.moved(ravens_crime).to(GRAVEYARD).of(p1));
        assert!(game.card(ravens_crime_back).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![B]);
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.player(p1).cards_in(GRAVEYARD).exactly::<0>(GRIZZLY_BEARS)?;
        assert!(game.pending_choice().is_none());
        Ok(())
    }

    const TOTAL_POWER_ALTERNATIVE: Card = Card {
        name: TestCardName("Test Total Power Alternative"),
        definition: || {
            card! {
                cards::creature("Test Total Power Alternative", cost![1, G], pt!(2, 2));
                logic::Keyword::from_plain(terms::KeywordId("test/total-power-alternative"), || vec![YOU.may(tap(any_number_of(another_creature()).with_total_power(at_least(3)))).rather_than(MANA_COST).into()]),
            }
        },
    };
    const TOTAL_POWER_ADDITIONAL: Card = Card {
        name: TestCardName("Test Total Power Additional"),
        definition: || {
            card! {
                cards::creature("Test Total Power Additional", cost![1, G], pt!(2, 2));
                logic::Keyword::from_plain(terms::KeywordId("test/total-power-additional"), || vec![additional_cost(terms::KeywordId("test/total-power-additional")).may(tap(any_number_of(another_creature()).with_total_power(at_least(3)))).into()]),
            }
        },
    };

    #[test]
    fn a_total_power_tap_casting_cost_without_creatures_cannot_be_paid() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([TOTAL_POWER_ALTERNATIVE]), P2]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(TOTAL_POWER_ALTERNATIVE)?;
        let err = game
            .play([p1.cast_in_form(
                spell,
                terms::CastForm::Alternative(terms::KeywordId("test/total-power-alternative"), 0),
            )])
            .unwrap_err();
        let [spell_back] = game.player(p1).cards_in(HAND).exactly::<1>(TOTAL_POWER_ALTERNATIVE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: spell_back.into()
            })
        );
        assert!(game.stack().is_empty());
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

        let (mut game, [p1, ..]) =
            MockGame::new([P1.hand([TOTAL_POWER_ADDITIONAL]).mana_pool(mana![1, G]), P2]);
        let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(TOTAL_POWER_ADDITIONAL)?;
        let err = game.play([p1.cast(spell).accept()]).unwrap_err();
        let [spell_back] = game.player(p1).cards_in(HAND).exactly::<1>(TOTAL_POWER_ADDITIONAL)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: spell_back.into()
            }),
            "601.2h: an additional total-power tap with no creatures to tap can’t be paid"
        );
        assert!(game.stack().is_empty());
        assert_eq!(game.mana_pool(p1), mana![1, G]);
        Ok(())
    }
}
