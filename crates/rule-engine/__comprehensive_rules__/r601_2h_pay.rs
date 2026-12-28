use crate::HAND;
use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, ParamSet, Query, ResMut};

use vocabulary::terms;

use crate::Did;
use crate::abilities;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::keywords;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;

const PAY_COST_CARDS: actions::ChoiceId = actions::ChoiceId("601.2h");
const ASSIST: actions::ChoiceId = actions::ChoiceId("702.132a/assist");

fn untap_the_chosen_tap_cards(commands: &mut Commands, paid_parts: &stack::UnpaidCastCostParts) {
    let mut chosen = paid_parts.chosen.iter();
    for entry in &paid_parts.parts {
        let count = usize::try_from(entry.part.count()).unwrap_or(usize::MAX);
        for card in chosen.by_ref().take(count) {
            if matches!(entry.part, terms::CostPart::Tap { .. }) {
                commands.entity(*card).remove::<cards::Tapped>();
            }
        }
    }
}

fn apply_payment_choice(
    commands: &mut Commands,
    kind: stack::PaymentChoice,
    chosen_cards: &[Entity],
    mana: &mut cards::Mana,
    parts: &mut Vec<stack::UnpaidCastCostPart>,
    chosen: &mut Vec<Entity>,
    tapped: &mut Vec<Entity>,
) {
    let stack::PaymentChoice::MayPay { colors, with } = kind;
    let is_exile = matches!(with, terms::CostPart::Exile { .. });
    let mut eligible: Vec<Entity> = Vec::new();
    for card in chosen_cards.iter().copied() {
        if tapped.contains(&card) || eligible.contains(&card) {
            continue;
        }
        if is_exile && chosen.contains(&card) {
            continue;
        }
        eligible.push(card);
    }
    let chosen_cards = &eligible;
    if is_exile {
        let pays = usize::try_from(mana.generic).unwrap_or(usize::MAX);
        let chosen_delve: Vec<Entity> = chosen_cards.iter().copied().take(pays).collect();
        let exiled = u32::try_from(chosen_delve.len()).unwrap_or(u32::MAX);
        mana.generic = mana.generic.saturating_sub(exiled);
        if !chosen_delve.is_empty() {
            parts.push(stack::UnpaidCastCostPart {
                part: vocabulary::terms::CostPart::exile_from_graveyard(exiled),
                origin: stack::CastCostOrigin::Base,
            });
            chosen.extend(chosen_delve.iter().copied());
        }
    } else if colors.is_empty() {
        let pays = usize::try_from(mana.generic).unwrap_or(usize::MAX);
        let tapped_now: Vec<Entity> = chosen_cards.iter().copied().take(pays).collect();
        let count = u32::try_from(tapped_now.len()).unwrap_or(u32::MAX);
        mana.generic = mana.generic.saturating_sub(count);
        for card in tapped_now {
            commands.entity(card).insert(cards::Tapped);
            tapped.push(card);
        }
    } else if let Some(card) = chosen_cards.first().copied() {
        match colors.as_slice() {
            [color] => {
                let field = match *color {
                    terms::Color::White => &mut mana.white,
                    terms::Color::Blue => &mut mana.blue,
                    terms::Color::Black => &mut mana.black,
                    terms::Color::Red => &mut mana.red,
                    terms::Color::Green => &mut mana.green,
                };
                *field = field.saturating_sub(1);
                let paid_out = *field == 0;
                if paid_out
                    && let Some(slot) =
                        mana.phyrexian.get_mut(vocabulary::logic::phyrexian_index(*color))
                {
                    *slot = 0;
                }
            }
            [first, second] => {
                if let Some(slot) =
                    mana.hybrid.get_mut(vocabulary::logic::hybrid_index(*first, *second))
                {
                    *slot = slot.saturating_sub(1);
                }
            }
            _ => {}
        }
        commands.entity(card).insert(cards::Tapped);
        tapped.push(card);
    }
}

fn without_already_paid(
    mut choice: actions::PickChoice,
    tapped: &[Entity],
    chosen: &[Entity],
) -> Option<actions::PickChoice> {
    let actions::Candidates::Fixed(candidates) = &choice.among else {
        return Some(choice);
    };
    let retained: Vec<Entity> = candidates
        .iter()
        .copied()
        .filter(|card| !tapped.contains(card) && !chosen.contains(card))
        .collect();
    if retained.is_empty() {
        return None;
    }
    choice.count.max = choice.count.max.min(u32::try_from(retained.len()).unwrap_or(u32::MAX));
    choice.among = actions::Candidates::Fixed(retained.into_iter().collect());
    Some(choice)
}

fn take_the_chosen_payment_cards(
    mut answers: MessageReader<actions::Answered>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    datalog_answers: datalog::Answers,
    spells: Query<(
        &'static stack::UnpaidCost,
        Option<&'static stack::UnpaidCastCostParts>,
        Option<&'static stack::UnpaidPaymentChoices>,
    )>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != datalog::Solver::DELVE_CARDS && choice.id != datalog::Solver::MAY_PAY_TAP {
            continue;
        }
        let actions::Action::Choose(chosen_cards) = &answered.answer else {
            continue;
        };
        let Some(spell) = choice.source else {
            continue;
        };
        let Ok((unpaid, existing_parts, existing_choices)) = spells.get(spell) else {
            continue;
        };
        let mut remaining: Vec<stack::PaymentChoice> =
            existing_choices.map_or_else(Vec::new, |choices| choices.remaining.clone());
        let mut tapped: Vec<Entity> =
            existing_choices.map_or_else(Vec::new, |choices| choices.tapped.clone());
        let kind = remaining.first().cloned().or_else(|| {
            (choice.id == datalog::Solver::DELVE_CARDS).then(|| stack::PaymentChoice::MayPay {
                colors: Vec::new(),
                with: terms::CostPart::exile_from_graveyard(1),
            })
        });
        let Some(kind) = kind else {
            continue;
        };
        if existing_choices.is_some() && !remaining.is_empty() {
            remaining.remove(0);
        }
        let mut mana = unpaid.mana;
        let (mut parts, mut chosen) = existing_parts.map_or_else(
            || (Vec::new(), Vec::new()),
            |existing| (existing.parts.clone(), existing.chosen.clone()),
        );
        apply_payment_choice(
            &mut commands,
            kind,
            chosen_cards,
            &mut mana,
            &mut parts,
            &mut chosen,
            &mut tapped,
        );
        let mut next_choice = None;
        while let Some(next_kind) = remaining.first().cloned() {
            if let Some(choice) = datalog::Solver::payment_choice(
                &datalog_answers,
                &mut failures,
                spell,
                choice.player,
                &next_kind,
                &mana,
            )
            .and_then(|choice| without_already_paid(choice, &tapped, &chosen))
            {
                next_choice = Some(choice);
                break;
            }
            remaining.remove(0);
        }
        let stage = if next_choice.is_some() {
            stack::CastingStage::AwaitingPaymentChoice
        } else {
            stack::CastingStage::AwaitingPayment
        };
        commands.entity(spell).insert((
            stack::UnpaidCost {
                mana,
                ..unpaid.clone()
            },
            stage,
            stack::UnpaidPaymentChoices { remaining, tapped },
        ));
        if !parts.is_empty() {
            commands.entity(spell).insert(stack::UnpaidCastCostParts { parts, chosen });
        }
        if let Some(choice) = next_choice {
            asks.write(actions::Ask(actions::Choice::Pick(choice)));
        }
    }
}

type AskedSpell<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::CardDefinition,
        &'static cards::Controller,
        &'static cards::Owner,
        &'static zones::InZone,
        Has<cards::Token>,
    ),
>;

fn harmonize_tapped_creature(
    parts: &[stack::UnpaidCastCostPart],
    chosen: &[Entity],
) -> Option<Entity> {
    let mut segments = chosen.iter();
    for entry in parts {
        let count = usize::try_from(entry.part.count()).unwrap_or(usize::MAX);
        let segment: Vec<Entity> = segments.by_ref().take(count).copied().collect();
        if entry.origin == stack::CastCostOrigin::Alternative
            && matches!(entry.part, terms::CostPart::Tap { .. })
        {
            return segment.first().copied();
        }
    }
    None
}

fn sacrificed_cost(
    spell: Entity,
    mana: cards::Mana,
    alternative: Option<&stack::CastWithAlternativeCost>,
    additional: Option<&stack::CastWithAdditionalCosts>,
    parts: &[stack::UnpaidCastCostPart],
    chosen: &[Entity],
    permanents: &Query<Option<&cards::EffectivePT>>,
    definitions: &Query<Option<&cards::CardDefinition>>,
) -> cards::Mana {
    let mut mana = mana;
    if let Some(tapped) = harmonize_tapped_creature(parts, chosen)
        && let Ok(effective) = permanents.get(tapped)
    {
        let power = effective.map_or(0, |effective| effective.power).max(0);
        mana.generic = mana.generic.saturating_sub(u32::try_from(power).unwrap_or(u32::MAX));
    }
    let emerge = alternative.is_some_and(|alternative| {
        alternative.id == terms::KeywordId("702.119a/emerge")
            || alternative.id == terms::KeywordId("702.119b/emerge-from")
    });
    let offering = additional.is_some_and(|additional| {
        additional.paid.contains(&(terms::KeywordId("702.48a/offering"), 0))
    });
    if emerge
        && let Some((sacrificed, cost)) = sacrificed_cost_of(
            parts,
            chosen,
            stack::CastCostOrigin::Alternative,
            definitions,
        )
    {
        bevy::log::trace!(
            target: "verdigris::702.119a",
            ?spell,
            ?sacrificed,
            mana_value = cost.mana_value(),
            "emerge: total cost reduced by the sacrificed permanent's mana value"
        );
        mana = mana.reduced_by(cards::Mana {
            generic: cost.mana_value(),
            ..cards::Mana::default()
        });
    }
    if offering
        && let Some((sacrificed, cost)) = sacrificed_cost_of(
            parts,
            chosen,
            stack::CastCostOrigin::Additional,
            definitions,
        )
    {
        bevy::log::trace!(
            target: "verdigris::702.48a",
            ?spell,
            ?sacrificed,
            ?cost,
            "offering: total cost reduced by the sacrificed permanent's mana cost"
        );
        mana = mana.reduced_by(cost);
    }
    mana
}

fn sacrificed_cost_of(
    parts: &[stack::UnpaidCastCostPart],
    chosen: &[Entity],
    origin: stack::CastCostOrigin,
    definitions: &Query<Option<&cards::CardDefinition>>,
) -> Option<(Entity, cards::Mana)> {
    let sacrificed = sacrificed_permanent(parts, chosen, origin)?;
    let cost = match definitions.get(sacrificed) {
        Ok(Some(definition)) => definition.cost,
        _ => cards::Mana::default(),
    };
    Some((sacrificed, cost))
}

fn sacrificed_permanent(
    parts: &[stack::UnpaidCastCostPart],
    chosen: &[Entity],
    origin: stack::CastCostOrigin,
) -> Option<Entity> {
    let mut segments = chosen.iter();
    for entry in parts {
        let count = usize::try_from(entry.part.count()).unwrap_or(usize::MAX);
        let segment: Vec<Entity> = segments.by_ref().take(count).copied().collect();
        if entry.origin == origin && matches!(entry.part, terms::CostPart::Sacrifice { .. }) {
            return segment.first().copied();
        }
    }
    None
}

fn take_the_chosen_cost_cards(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    cards: AskedSpell<'_, '_>,
    extras: Query<(
        Option<&stack::UnpaidCastCostParts>,
        Option<&stack::CastWithAlternativeCost>,
        Option<&stack::CastWithAdditionalCosts>,
    )>,
    permanents: Query<Option<&cards::EffectivePT>>,
    sacrificed_definitions: Query<Option<&cards::CardDefinition>>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != PAY_COST_CARDS {
            continue;
        }
        let actions::Action::Choose(chosen_cards) = &answered.answer else {
            continue;
        };
        let Some(spell) = choice.source else {
            continue;
        };
        let Ok((Some(unpaid_parts), alternative, additional)) = extras.get(spell) else {
            continue;
        };
        let mut parts = unpaid_parts.parts.clone();
        let mut chosen = unpaid_parts.chosen.clone();
        let mut remaining_before = chosen.len();
        let mut answered_part = None;
        for (index, entry) in parts.iter().enumerate() {
            let count = usize::try_from(entry.part.count()).unwrap_or(usize::MAX);
            if remaining_before >= count {
                remaining_before = remaining_before.saturating_sub(count);
            } else {
                answered_part = Some(index);
                break;
            }
        }
        if chosen_cards.is_empty()
            && let Some(index) = answered_part
            && parts.get(index).is_some_and(|entry| {
                matches!(entry.part, terms::CostPart::Tap { .. }) && entry.part.min_count() == 0
            })
        {
            parts.remove(index);
        }
        let fresh: Vec<Entity> =
            chosen_cards.iter().copied().filter(|card| !chosen.contains(card)).collect();
        if let Some(index) = answered_part
            && parts
                .get(index)
                .is_some_and(|entry| matches!(entry.part, terms::CostPart::Tap { .. }))
        {
            for card in &fresh {
                commands.entity(*card).insert(cards::Tapped);
            }
        }
        chosen.extend(fresh);
        let mut remaining = chosen.len();
        let mut next_part = None;
        for entry in &parts {
            let count = usize::try_from(entry.part.count()).unwrap_or(usize::MAX);
            if remaining >= count {
                remaining = remaining.saturating_sub(count);
            } else {
                next_part = Some(entry.clone());
                break;
            }
        }
        commands.entity(spell).insert(stack::UnpaidCastCostParts {
            parts: parts.clone(),
            chosen: chosen.clone(),
        });
        if next_part.is_some() {
            commands.entity(spell).remove::<stack::CastingStage>();
            continue;
        }
        let Ok((_, definition, _, _, _, _)) = cards.get(spell) else {
            continue;
        };
        let form = alternative.map_or(terms::CastForm::Normal, |alternative| {
            terms::CastForm::for_alternative_cost(definition, alternative.id, alternative.instance)
        });
        let considered = form.considered_definition(definition);
        let base_mana = alternative.map_or(considered.cost, |alternative| alternative.pay.mana);
        let mut mana = base_mana.increased_by(
            additional.map_or_else(cards::Mana::default, |additional| additional.mana),
        );
        mana = sacrificed_cost(
            spell,
            mana,
            alternative,
            additional,
            &parts,
            &chosen,
            &permanents,
            &sacrificed_definitions,
        );
        commands.entity(spell).insert((
            stack::CastingStage::AwaitingPayment,
            stack::UnpaidCost {
                mana,
                permanent: None,
                self_cost: None,
                tap_others: None,
                exile_materials: None,
            },
        ));
    }
}

type PayingObject<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static stack::UnpaidCost,
        &'static cards::Controller,
        Option<&'static cards::Owner>,
        Option<&'static cards::CardDefinition>,
        Option<&'static stack::AbilityOnStack>,
        Option<&'static stack::CastFromZone>,
        Option<&'static stack::UnpaidCastCostParts>,
        Option<&'static stack::UnpaidPaymentChoices>,
        Has<cards::Token>,
        Option<&'static stack::CastingStage>,
        Option<&'static stack::TapOthersChosen>,
        Option<&'static stack::CastDuringResolutionOutcome>,
        Option<&'static stack::ReturnedChosen>,
        Option<&'static stack::AssistResolved>,
    ),
>;

type MaterialsChosen<'w, 's> = Query<'w, 's, &'static stack::ExiledMaterialsChosen>;

/// 601.2h The player pays the total cost. First, they pay all costs that don’t involve random
/// elements or moving objects from the library to a public zone, in any order. Then they pay all
/// remaining costs in any order. Partial payments are not allowed. Unpayable costs can’t be paid.
///
/// # Notes
///
/// A spell's non-mana cast-cost parts (escape's "Exile eight other cards", 702.138a) are taken
/// here from the caster's answers (`UnpaidCastCostParts`, asked at 601.2e) and paid here too:
/// exile parts move to exile (701.13a), discard parts
/// are announced as one `Discard` (701.9a), and a tap part taps the chosen creatures when
/// the answer is taken. The
/// generic-mana reduction by the tapped creature's current power (`cards::EffectivePT`) is
/// harmonize's own sentence (702.180a), applied only to the alternative cost's tap part when
/// the answer is taken here, before 601.2f locks the total in; an additional cost's tap part
/// (conspire, 702.78a) reduces nothing. Emerge's reduction (702.119a: generic mana equal to the
/// sacrificed creature's mana value) and offering's (702.48a/c: the sacrificed permanent's mana
/// cost, read through rule 118.7) are applied the same way when the sacrifice answer is taken:
/// emerge only when the announced alternative cost is emerge's, offering only when its
/// additional cost was paid; a bargain sacrifice (702.166a) reduces nothing. Known bug:
/// these reductions are subtracted here, from the base cost plus additional costs, before
/// 601.2f adds its cost increases, although 601.2f orders the total as “plus all additional
/// costs and cost increases, and minus all cost reductions” and only then floors the mana
/// component at {0} (“It can’t be reduced to less than {0}”). Where a reduction exceeds the
/// base and additional costs but an increase would have covered part of it, the saturating
/// subtraction here loses that part and 601.2f then adds the increase on top. No fixture
/// reaches it: the only `costs_more` cards are Thalia (noncreature spells) and a graveyard
/// test card, and emerge/offering spells are creatures cast from hand. Fix: defer the
/// emerge/offering reduction into 601.2f's reductions, read from the chosen sacrifice.
/// Which cost a part
/// came from is recorded on the part
/// itself (`UnpaidCastCostPart.origin`: `Alternative`, `Additional` or `Base`) when the parts
/// are flattened, and the record goes with an answered-empty part when it is removed, so a
/// later additional tap part cannot slide into the removed part's place and reduce by its power.
///
/// Tap parts are taken when picked, the way convoke's creatures are taken below: each
/// creature chosen for a tap part is tapped here, before the 601.2g mana window, so it cannot
/// also make mana for this spell (701.26a: “Only untapped permanents can be tapped”; 605.3a
/// refuses a tapped permanent's mana ability). This engine asks for a cast cost's objects at
/// 601.2e, before 601.2g (the ordering recorded at 601.2f), so a tap part is settled by taking
/// the creature rather than by rechecking it at payment; 702.180b's “tap that creature as you
/// pay the total cost” is honoured in effect, not in moment. If the cast is then returned,
/// every creature tapped for a tap part is untapped again here, at 601.2g and at 601.2e
/// (732.1: “the entire action is reversed and any payments already made are canceled”), and
/// payment does not tap it a second time. Sacrifice, exile and discard parts are not taken
/// early: a creature chosen for a sacrifice part keeps its mana ability at 601.2g and may tap
/// for mana before it is sacrificed here. A permanent chosen for a sacrifice part and
/// sacrificed to its own mana ability at 601.2g could not pay twice (“Partial payments are
/// not allowed”, 601.2h); no card in the pool has a sacrifice mana ability (605.3a handles
/// only tap-cost mana abilities), so that case is not modelled. A mana ability activated at
/// 601.2g is followed by this same payment (`pay_total_cost` in `mtds/cost_payment`), so the
/// non-mana parts and an ability's self cost are paid then too, before the spell or ability leaves
/// the casting process. A delve spell's graveyard exiles (702.66a) are paid here too: the caster's
/// choice at lock-in (601.2f) lowers the generic mana of the locked-in total, and the chosen
/// cards move to exile as a cast-cost part when the rest is paid, so a cast that cannot be
/// paid after delving exiles nothing. 702.66a says only "you may exile a card from your
/// graveyard rather than pay that mana"; whether exiled cards return when the remaining costs
/// prove unpayable (732) is not modelled. Convoke (702.51a) and improvise (702.126a) answers
/// are taken here the same way: each chosen creature or artifact is tapped when its answer is
/// taken (before 601.2g, so it cannot also make mana for this spell) and its mana is removed
/// from the locked-in total, with no `Did<Tap>` written, as for harmonize's tap. No cast-cost
/// part is recorded for them, so payment never re-taps them. One object pays for one mana:
/// the next pick is computed in this same invocation from the pre-tap `datalog_answers`
/// snapshot, so every object already paying for this spell (tapped for convoke/improvise, or
/// chosen for delve) is dropped from it, and a pick with none left is skipped; the taker
/// likewise ignores an object already tapped for an earlier pick or named twice in one
/// answer (the pick check in `mtds/pick_choice/check.rs` already refuses a duplicate inside
/// one answer). If the cast is then returned,
/// every permanent tapped this way is untapped again here and at 601.2g (732.1: "the entire
/// action is reversed and any payments already made are canceled"). 702.51c's "convoked" is
/// not modelled: no card reads it yet.
///
/// A spell's payment also records the colors taken from the caster's pool on the spell
/// (`stack::ColorsOfManaSpent`, in `mtds/cost_payment/pay_total_cost.rs`), the record
/// sunburst (702.44a) counts when the spell resolves onto the battlefield; an activated
/// ability records nothing. The record is the pool difference only: mana already paid
/// before the pool — a creature tapped for convoke/improvise (702.51a/702.126a), cards
/// exiled for delve (702.66a, generic mana, no color), or life for a Phyrexian symbol
/// (107.4f, `r119_4`) — is not in it, so a sunburst spell paid that way undercounts (see
/// the sunburst keyword's # Notes; no sunburst card in the pool pays that way).
///
/// An activated ability's self cost is paid here: discarding the source card is announced as a
/// `Discard` event, so the card reaches its owner's graveyard before the ability resolves. Exiling
/// the source card (702.97a scavenge) is announced as a `MoveToZone` move to the exile zone
/// (701.13a), so the card leaves last known information for the resolving ability (608.2h, 113.7a).
///
/// 701.20a If the cost to activate an ability includes revealing a card, the card remains revealed
/// from the time the ability is announced until the time it leaves the stack. 701.20b Revealing a
/// card doesn't cause it to leave the zone it's in. There is no hidden information to update yet,
/// so this payment only logs; 702.57b's "plays with that card revealed" is not modelled.
///
/// A spell with assist (702.132a: “Before you begin to pay the total cost of the spell, the
/// player you chose may pay for any amount of the generic mana in the spell’s total cost”) is
/// not paid here until its assist window is resolved (`stack::AssistResolved`, taken in
/// `take_the_assist_payment` below): generic mana it was paid is already subtracted from the
/// locked-in total, and the rest is paid here.
///
/// A successful payment is when an activated ability has been activated (602.2), so `Did<Activate>`
/// is written here, not when 602.2a announced it: a later counter does not undo the activation
/// (602.5b), but an activation whose costs can't be paid never happened (601.2h, 602.2). Mana
/// abilities are paid by 605.3a instead and leave no row, so 702.177b's "begun to activate" is not
/// modelled: "An effect may allow you to take an action as long as you haven’t activated an exhaust
/// ability this turn. Such an effect allows that action only if you haven’t begun to activate an
/// exhaust ability this turn." No card here asks that question yet.
pub fn r601_2h_pay() -> ScheduleConfigs<ScheduleSystem> {
    (
        take_the_chosen_cost_cards,
        take_the_chosen_payment_cards,
        take_the_chosen_assisting_player,
        take_the_assist_payment,
        pay_the_total_cost,
    )
        .chain()
}

type ChosenAssist<'w, 's> = Query<
    'w,
    's,
    (
        &'static stack::UnpaidCost,
        &'static cards::Controller,
        Option<&'static stack::CastingStage>,
    ),
>;

fn take_the_chosen_assisting_player(
    mut answers: MessageReader<actions::Answered>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    spells: ChosenAssist<'_, '_>,
    players: players::Players,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != ASSIST {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let Some(spell) = choice.source else {
            continue;
        };
        let Ok((unpaid, controller, stage)) = spells.get(spell) else {
            continue;
        };
        if stage != Some(&stack::CastingStage::AwaitingAssistChoice) {
            continue;
        }
        let assisting = chosen.first().copied().map(players::PlayerId);
        let Some(assisting) = assisting
            .filter(|player| *player != **controller && players.is_still_in_the_game(*player))
        else {
            bevy::log::trace!(
                target: "verdigris::702.132a",
                ?spell,
                "no assisting player chosen; payment continues"
            );
            commands
                .entity(spell)
                .insert((stack::AssistResolved, stack::CastingStage::AwaitingPayment));
            continue;
        };
        bevy::log::trace!(
            target: "verdigris::702.132a",
            ?spell,
            assisting = ?assisting.0,
            generic = unpaid.mana.generic,
            "assisting player chosen; that player may pay generic mana"
        );
        asks.write(actions::Ask(actions::Choice::Number(
            actions::NumberChoice {
                player: assisting,
                source: spell,
                maximum: unpaid.mana.generic,
            },
        )));
        commands.entity(spell).insert((
            stack::AssistChosen(assisting),
            stack::CastingStage::AwaitingAssistPayment,
        ));
    }
}

type AssistingSpell<'w, 's> = Query<
    'w,
    's,
    (
        &'static stack::UnpaidCost,
        &'static stack::AssistChosen,
        Option<&'static stack::CastingStage>,
    ),
>;

fn take_the_assist_payment(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    spells: AssistingSpell<'_, '_>,
    mut pools: Query<'_, '_, &'static mut cards::ManaPool>,
) {
    for answered in answers.read() {
        let actions::Choice::Number(choice) = &answered.choice else {
            continue;
        };
        let actions::Action::ChooseNumber(amount) = &answered.answer else {
            continue;
        };
        let spell = choice.source;
        let Ok((unpaid, assisting, stage)) = spells.get(spell) else {
            continue;
        };
        if stage != Some(&stack::CastingStage::AwaitingAssistPayment)
            || choice.player != **assisting
        {
            continue;
        }
        let amount = (*amount).min(unpaid.mana.generic);
        let paid = if amount > 0
            && let Ok(mut pool) = pools.get_mut(***assisting)
            && pool.pay(cards::Mana {
                generic: amount,
                ..cards::Mana::default()
            }) {
            amount
        } else {
            0
        };
        bevy::log::trace!(
            target: "verdigris::702.132a",
            ?spell,
            assisting = ?assisting.0,
            amount,
            paid,
            "assist payment taken before the controller pays the total cost"
        );
        commands.entity(spell).remove::<stack::AssistChosen>().insert((
            stack::UnpaidCost {
                mana: cards::Mana {
                    generic: unpaid.mana.generic.saturating_sub(paid),
                    ..unpaid.mana
                },
                ..unpaid.clone()
            },
            stack::AssistResolved,
            stack::CastingStage::AwaitingPayment,
        ));
    }
}

const fn waiting_for_another_choice(
    stage: Option<&stack::CastingStage>,
    phyrexian_announced: bool,
) -> bool {
    phyrexian_announced
        || matches!(
            stage,
            Some(
                stack::CastingStage::AwaitingPaymentChoice
                    | stack::CastingStage::AwaitingTapOthersChoice
                    | stack::CastingStage::AwaitingReturnChoice
                    | stack::CastingStage::AwaitingPhyrexianChoice
            )
        )
}

fn assist_payment_pending(
    definition: Option<&cards::CardDefinition>,
    generic: u32,
    resolved: Option<&stack::AssistResolved>,
) -> bool {
    resolved.is_none()
        && generic > 0
        && definition.is_some_and(|definition| definition.has_keyword(&keywords::assist()))
}

const fn awaiting_a_cost_choice(stage: Option<&stack::CastingStage>) -> bool {
    matches!(
        stage,
        Some(
            stack::CastingStage::AwaitingPaymentChoice
                | stack::CastingStage::AwaitingTapOthersChoice
                | stack::CastingStage::AwaitingReturnChoice
                | stack::CastingStage::AwaitingMaterialsChoice
        )
    )
}

fn pay_the_total_cost(
    mut rejected: MessageWriter<actions::Rejected>,
    mut sets: ParamSet<(stack::CostPayment<'_, '_>, rules::Rules<'_, '_>)>,
    mut commands: Commands,
    cards: PayingObject<'_, '_>,
    materials_chosen: MaterialsChosen<'_, '_>,
    zones: zones::ZoneLookup,
    phyrexian_announced: Query<'_, '_, (), bevy::prelude::With<stack::PhyrexianLifeAnnounced>>,
) {
    for (
        object,
        unpaid,
        controller,
        owner,
        definition,
        ability,
        cast_from,
        paid_parts,
        payment_choices,
        has_token,
        stage,
        tap_others,
        outcome,
        returned,
        assist_resolved,
    ) in cards.iter()
    {
        if waiting_for_another_choice(stage, phyrexian_announced.get(object).is_ok())
            || awaiting_a_cost_choice(stage)
            || assist_payment_pending(definition, unpaid.mana.generic, assist_resolved)
        {
            continue;
        }
        let materials = materials_chosen.get(object).ok();
        if sets.p0().pay_total_cost(
            &mut commands,
            object,
            unpaid,
            **controller,
            ability,
            paid_parts,
            tap_others,
            returned,
            materials,
        ) {
            continue;
        }
        let does_controller_have_an_untapped_permanent_with_a_mana_ability =
            sets.p1().has_mana_source(**controller);
        if does_controller_have_an_untapped_permanent_with_a_mana_ability {
            continue;
        }
        if let Some(ability) = ability {
            commands.entity(object).despawn();
            if unpaid.permanent == Some(abilities::PermanentActivation::Untap) {
                commands.entity(ability.source).insert(cards::Tapped);
            }
            if unpaid.permanent == Some(abilities::PermanentActivation::Tap) {
                commands.entity(ability.source).remove::<cards::Tapped>();
            }
            rejected.write(actions::Rejected::CannotActivateAbility {
                permanent: ability.source,
            });
        } else if let (Some(owner), Some(definition)) = (owner, definition) {
            let destination = cast_from.map(|cast_from_zone| **cast_from_zone).or_else(|| {
                bevy::log::warn!(
                    target: "verdigris::732.1",
                    ?object,
                    "missing CastFromZone on illegally cast spell; falling back to hand"
                );
                zones.find(HAND, Some(**owner))
            });
            for tapped_card in payment_choices.map_or(&[][..], |choices| &choices.tapped) {
                commands.entity(*tapped_card).remove::<cards::Tapped>();
            }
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
            if let Some(paid_parts) = paid_parts {
                untap_the_chosen_tap_cards(&mut commands, paid_parts);
            }
            if let Some(destination) = destination {
                let moved = zones::move_object(
                    &mut commands,
                    object,
                    definition.clone(),
                    *owner,
                    has_token.then_some(cards::Token),
                    destination,
                );
                rejected.write(actions::Rejected::CannotPay { spell: moved });
            } else {
                rejected.write(actions::Rejected::CannotPay { spell: object });
            }
        } else {
            rejected.write(actions::Rejected::CannotPay { spell: object });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::harmonize_tapped_creature;
    use bevy::ecs::system::RunSystemOnce;

    use crate::COMMAND_ZONE;
    use crate::HAND;
    use crate::ORDER_TRIGGERS;
    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::mana;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, LIBRARY, PLUS_ONE_PLUS_ONE};
    use vocabulary::terms;

    #[test]
    fn pays_the_cost_and_casts_the_spell() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        assert!(game.last_rejection().is_none());
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn cannot_cast_without_mana() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([LIGHTNING_BOLT]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let err = game.play([p1.cast(bolt).targeting(p2)]).unwrap_err();
        let [bolt_back] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: bolt_back.into()
            })
        );
        assert!(game.moved(bolt).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn casting_ox_of_agonas_with_escape_exiles_eight_chosen_cards_and_enters_with_a_counter()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MOUNTAIN])
                .hand([FOREST])
                .graveyard([
                    OX_OF_AGONAS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                ])
                .mana_pool(mana![R]),
            P2,
        ]);
        let [ox] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(OX_OF_AGONAS)?;
        let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let bears = game.player(p1).cards_in(GRAVEYARD).exactly::<8>(GRIZZLY_BEARS)?;

        game.play([p1.cast_in_form(
            ox,
            terms::CastForm::Alternative(terms::KeywordId("702.138a/escape"), 0),
        )])?;
        game.play([p1.exile(bears)])?;
        game.play([p1.arrange_graveyard(bears)])?;
        game.play([p1.activate_ability(mountain.ability())])?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        game.player(p1).cards_in(EXILE).exactly::<8>(GRIZZLY_BEARS)?;
        game.player(p1).cards_in(GRAVEYARD).exactly::<0>(GRIZZLY_BEARS)?;
        let [on_stack] = game.stack().exactly::<1>(OX_OF_AGONAS)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("escaped cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.138a/escape"));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OX_OF_AGONAS)?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
        assert_eq!(game.pt(entered), Some(crate::pt!(5, 3)));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.discard([forest])])?;
        game.player(p1).cards_in(HAND).exactly::<3>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn casting_treasure_cruise_exiling_seven_cards_pays_only_its_blue_mana() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TREASURE_CRUISE])
                .graveyard([
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                    GRIZZLY_BEARS,
                ])
                .mana_pool(mana![U]),
            P2,
        ]);
        let [cruise] = game.player(p1).cards_in(HAND).exactly::<1>(TREASURE_CRUISE)?;
        let bears = game.player(p1).cards_in(GRAVEYARD).exactly::<7>(GRIZZLY_BEARS)?;
        game.play([p1.cast(cruise)])?;
        game.play([p1.exile(bears)])?;
        game.play([p1.arrange_graveyard(bears)])?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        game.player(p1).cards_in(EXILE).exactly::<7>(GRIZZLY_BEARS)?;
        game.player(p1).cards_in(GRAVEYARD).exactly::<0>(GRIZZLY_BEARS)?;
        assert!(game.stack().has(TREASURE_CRUISE));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(HAND).exactly::<3>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn casting_treasure_cruise_with_too_few_cards_to_exile_cannot_pay() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.hand([TREASURE_CRUISE])
                .graveyard([GRIZZLY_BEARS, GRIZZLY_BEARS, GRIZZLY_BEARS])
                .mana_pool(mana![U]),
            P2,
        ]);
        let [cruise] = game.player(p1).cards_in(HAND).exactly::<1>(TREASURE_CRUISE)?;
        let bears = game.player(p1).cards_in(GRAVEYARD).exactly::<3>(GRIZZLY_BEARS)?;
        game.play([p1.cast(cruise)])?;
        let err = game.play([p1.exile(bears)]).unwrap_err();
        let [cruise_back] = game.player(p1).cards_in(HAND).exactly::<1>(TREASURE_CRUISE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: cruise_back.into()
            })
        );
        assert_eq!(game.mana_pool(p1), mana![U]);
        Ok(())
    }

    #[test]
    fn casting_ledev_guardian_by_tapping_a_white_creature_for_the_white_mana() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([WHITE_KNIGHT, GRIZZLY_BEARS])
                .hand([LEDEV_GUARDIAN])
                .mana_pool(mana![3]),
            P2,
        ]);
        let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
        let [knight] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(guardian)])?;
        game.play([p1.tap([knight])])?;
        game.act(p1, actions::Action::Choose(vec![knight.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(knight.into())
            }),
            "702.51a: the Knight tapped for {{W}} is no longer untapped for generic mana"
        );
        game.play([p1.tap([])])?;
        assert!(game.stack().has(LEDEV_GUARDIAN));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(game.is_tapped(knight));
        assert!(!game.is_tapped(bears));
        Ok(())
    }

    #[test]
    fn casting_ledev_guardian_by_tapping_a_multicoloured_creature_for_its_white_mana() -> TestResult
    {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([WATCHWOLF]).hand([LEDEV_GUARDIAN]).mana_pool(mana![3]),
            P2,
        ]);
        let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        game.play([p1.cast(guardian)])?;
        game.play([p1.tap([wolf])])?;
        assert_eq!(game.last_rejection(), None);
        assert!(game.stack().has(LEDEV_GUARDIAN));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(game.is_tapped(wolf));
        Ok(())
    }

    #[test]
    fn casting_ledev_guardian_tapping_a_creature_for_generic_without_white_mana_untaps_on_undo()
    -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([LEDEV_GUARDIAN]).mana_pool(mana![3]),
            P2,
        ]);
        let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(guardian)])?;
        let err = game.play([p1.tap([bears])]).unwrap_err();
        let [guardian_back] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: guardian_back.into()
            })
        );
        assert!(!game.is_tapped(bears), "732.1: the cast is undone");
        assert_eq!(game.mana_pool(p1), mana![3]);
        Ok(())
    }

    #[test]
    fn casting_foundry_assembler_by_tapping_artifacts() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, ORNITHOPTER])
                .hand([FOUNDRY_ASSEMBLER])
                .mana_pool(mana![3]),
            P2,
        ]);
        let [assembler] = game.player(p1).cards_in(HAND).exactly::<1>(FOUNDRY_ASSEMBLER)?;
        let [one, two] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ORNITHOPTER)?;
        game.play([p1.cast(assembler)])?;
        game.play([p1.tap([one, two])])?;
        assert_eq!(game.last_rejection(), None);
        assert!(game.stack().has(FOUNDRY_ASSEMBLER));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(game.is_tapped(one));
        assert!(game.is_tapped(two));
        Ok(())
    }

    #[test]
    fn casting_foundry_assembler_without_artifacts_pays_full_price() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([FOUNDRY_ASSEMBLER]).mana_pool(mana![5]),
            P2,
        ]);
        let [assembler] = game.player(p1).cards_in(HAND).exactly::<1>(FOUNDRY_ASSEMBLER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(assembler)])?;
        assert_eq!(game.last_rejection(), None);
        assert!(game.stack().has(FOUNDRY_ASSEMBLER));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(!game.is_tapped(bears));
        Ok(())
    }

    #[test]
    fn a_creature_tapped_for_convoke_gives_no_mana_for_the_same_spell() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([LLANOWAR_ELVES, FOREST]).hand([LEDEV_GUARDIAN]).mana_pool(mana![2]),
            P2,
        ]);
        let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        game.play([p1.cast(guardian)])?;
        game.play([p1.tap([elf])])?;
        assert!(game.is_tapped(elf));
        assert_eq!(game.mana_pool(p1), mana![2]);
        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: elf.into(),
                produces: cards::ManaType::from(cards::Color::Green),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateManaAbility {
                permanent: elf.into()
            })
        );
        assert!(game.is_tapped(elf));
        assert_eq!(game.mana_pool(p1), mana![2]);
        let err = game.play([p1.pass_priority()]).unwrap_err();
        let [guardian_back] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: guardian_back.into()
            })
        );
        assert!(!game.is_tapped(elf), "732.1: passing abandons the cast");
        assert_eq!(game.mana_pool(p1), mana![2]);
        Ok(())
    }

    #[test]
    fn an_awakened_land_can_convoke_for_generic_mana() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST])
                .hand([COASTAL_DISCOVERY, LEDEV_GUARDIAN])
                .mana_pool(mana![7, W, U]),
            P2,
        ]);
        let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
        let [guardian] = game.player(p1).cards_in(HAND).exactly::<1>(LEDEV_GUARDIAN)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.cast(discovery).accept()])?;
        game.tick();
        game.tick();
        game.play([
            TestPlayerActions::of(p1).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert!(game.has::<cards::Creature>(forest));
        assert_eq!(game.priority_player(), Some(p1.id));
        game.play([p1.cast(guardian)])?;
        game.play([p1.tap([forest])])?;
        assert_eq!(game.last_rejection(), None);
        assert!(game.stack().has(LEDEV_GUARDIAN));
        assert!(game.is_tapped(forest), "the awakened land convoked");
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn artifact_spell_given_convoke_by_chief_engineer_is_paid_by_tapping_a_creature() -> TestResult
    {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([CHIEF_ENGINEER, LLANOWAR_ELVES])
                .hand([CLEARWATER_GOBLET])
                .mana_pool(mana![4]),
            P2,
        ]);
        let [goblet] = game.player(p1).cards_in(HAND).exactly::<1>(CLEARWATER_GOBLET)?;
        let [elf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        game.play([p1.cast(goblet)])?;
        game.play([p1.tap([elf])])?;
        assert_eq!(game.last_rejection(), None);
        assert!(game.stack().has(CLEARWATER_GOBLET));
        assert!(
            game.is_tapped(elf),
            "702.51c: the elf convoked the artifact spell"
        );
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn nonartifact_spell_given_improvise_by_inspiring_statuary_is_paid_by_tapping_an_artifact()
    -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([INSPIRING_STATUARY]).hand([GRIZZLY_BEARS]).mana_pool(mana![G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [statuary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(INSPIRING_STATUARY)?;
        game.play([p1.cast(bears)])?;
        game.play([p1.tap([statuary])])?;
        assert_eq!(game.last_rejection(), None);
        assert!(game.stack().has(GRIZZLY_BEARS));
        assert!(
            game.is_tapped(statuary),
            "702.126a: the statuary improvised the spell"
        );
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn spell_given_delve_by_teval_is_paid_by_exiling_a_graveyard_card() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([TEVAL_ARBITER_OF_VIRTUE])
                .hand([GRIZZLY_BEARS])
                .graveyard([LIGHTNING_BOLT])
                .mana_pool(mana![G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bears)])?;
        game.play([p1.exile([bolt])])?;
        assert_eq!(game.last_rejection(), None);
        assert!(game.stack().has(GRIZZLY_BEARS));
        game.player(p1).cards_in(EXILE).exactly::<1>(LIGHTNING_BOLT)?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn hybrid_symbol_is_paid_by_convoking_a_creature_of_either_color() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([LEDEV_GUARDIAN]).hand([MERROW_SKYSWIMMER]).mana_pool(mana![3, U]),
            P2,
        ]);
        let [merrow] = game.player(p1).cards_in(HAND).exactly::<1>(MERROW_SKYSWIMMER)?;
        let [guardian] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LEDEV_GUARDIAN)?;
        game.play([p1.cast(merrow)])?;
        game.play([p1.tap([guardian])])?;
        assert_eq!(game.last_rejection(), None);
        assert!(game.stack().has(MERROW_SKYSWIMMER));
        assert!(
            game.is_tapped(guardian),
            "702.51a: a white creature pays one {{W/U}}"
        );
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn casting_ox_of_agonas_without_escape_enters_without_a_counter() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([OX_OF_AGONAS]).mana_pool(mana![3, R, R]), P2]);
        let [ox] = game.player(p1).cards_in(HAND).exactly::<1>(OX_OF_AGONAS)?;
        game.play([p1.cast(ox).pass_priority(), p2.pass_priority()])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OX_OF_AGONAS)?;
        assert_eq!(game.get::<counters::Counters>(entered), None);
        assert_eq!(game.pt(entered), Some(crate::pt!(4, 2)));
        Ok(())
    }

    #[test]
    fn casting_radical_idea_with_jump_start_discards_a_card_draws_and_exiles_it() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FOREST]).graveyard([RADICAL_IDEA]).mana_pool(mana![1, U]),
            P2,
        ]);
        let [radical_idea] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RADICAL_IDEA)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.play([p1.cast(radical_idea).accept()])?;
        game.play([p1.discard([forest])])?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(game.moved(forest).to(GRAVEYARD).of(p1));
        let [on_stack] = game.stack().exactly::<1>(RADICAL_IDEA)?;
        assert!(
            game.app.world().get::<stack::CastWithAlternativeCost>(*on_stack).is_none(),
            "702.133a: jump-start is an additional cost, not an alternative cost"
        );
        let additional = game
            .app
            .world()
            .get::<stack::CastWithAdditionalCosts>(*on_stack)
            .cloned()
            .expect("jump-start cast should be marked with its additional cost");
        assert!(
            additional.paid.contains(&(terms::KeywordId("702.133a/jump-start"), 0)),
            "702.133a: the jump-start additional cost was paid"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.moved(radical_idea).to(EXILE).of(p1));
        assert!(!game.card(radical_idea).is_in(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn casting_radical_idea_from_hand_puts_it_into_graveyard() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([RADICAL_IDEA]).mana_pool(mana![1, U]), P2]);
        let [radical_idea] = game.player(p1).cards_in(HAND).exactly::<1>(RADICAL_IDEA)?;
        game.play([
            p1.cast(radical_idea),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.moved(radical_idea).to(GRAVEYARD).of(p1));
        assert!(!game.card(radical_idea).is_in(EXILE).of(p1));
        Ok(())
    }

    #[test]
    fn casting_channeled_dragonfire_with_harmonize_tapping_a_two_power_creature_reduces_the_generic_cost()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS])
                .graveyard([CHANNELED_DRAGONFIRE])
                .mana_pool(mana![3, R, R]),
            P2,
        ]);
        let [dragonfire] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast_in_form(
            dragonfire,
            terms::CastForm::Alternative(terms::KeywordId("702.180a/harmonize"), 0),
        )])?;
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.tap([bears])])?;
        assert_eq!(game.last_rejection(), None, "paying the harmonize cost");
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "{{5}}{{R}}{{R}} reduced by {{2}} for the tapped bears' power"
        );
        assert!(
            game.is_tapped(bears),
            "the creature tapped for harmonize stays tapped"
        );
        let [on_stack] = game.stack().exactly::<1>(CHANNELED_DRAGONFIRE)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("harmonize cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.180a/harmonize"));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 18);
        assert!(game.moved(dragonfire).to(EXILE).of(p1));
        assert!(!game.card(dragonfire).is_in(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn casting_channeled_dragonfire_with_harmonize_and_no_tapped_creature_pays_the_full_cost()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS])
                .graveyard([CHANNELED_DRAGONFIRE])
                .mana_pool(mana![5, R, R]),
            P2,
        ]);
        let [dragonfire] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast_in_form(
            dragonfire,
            terms::CastForm::Alternative(terms::KeywordId("702.180a/harmonize"), 0),
        )])?;
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.tap([])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "paying the full harmonize cost"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "{{5}}{{R}}{{R}} with no creature tapped"
        );
        assert!(!game.is_tapped(bears));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 18);
        assert!(game.moved(dragonfire).to(EXILE).of(p1));
        Ok(())
    }

    #[test]
    fn casting_channeled_dragonfire_with_harmonize_tapping_a_grown_creature_reduces_by_current_power_floored_at_zero()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GIANT_GROWTH, GIANT_GROWTH])
                .battlefield([GRIZZLY_BEARS])
                .graveyard([CHANNELED_DRAGONFIRE])
                .mana_pool(mana![G, G, R, R]),
            P2,
        ]);
        let [growth_1, growth_2] = game.player(p1).cards_in(HAND).exactly::<2>(GIANT_GROWTH)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [dragonfire] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
        game.play([
            p1.cast(growth_1).targeting(bears),
            p1.cast(growth_2).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.pt(bears), Some(crate::pt!(8, 8)));
        game.play([p1.cast_in_form(
            dragonfire,
            terms::CastForm::Alternative(terms::KeywordId("702.180a/harmonize"), 0),
        )])?;
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.tap([bears])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "paying the harmonize cost reduced by the grown creature's current power"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "{{5}}{{R}}{{R}} reduced by {{8}} floors at {{0}} generic, leaving {{R}}{{R}}"
        );
        assert!(game.is_tapped(bears));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 18);
        assert!(game.moved(dragonfire).to(EXILE).of(p1));
        Ok(())
    }

    #[test]
    fn casting_wretched_gryff_with_emerge_sacrificing_grizzly_bears_reduces_the_generic_cost()
    -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([WRETCHED_GRYFF]).mana_pool(mana![3, U]),
            P2,
        ]);
        let [gryff] = game.player(p1).cards_in(HAND).exactly::<1>(WRETCHED_GRYFF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast_in_form(
            gryff,
            terms::CastForm::Alternative(terms::KeywordId("702.119a/emerge"), 0),
        )])?;
        game.play([p1.sacrifice([bears])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "paying the emerge cost reduced by the sacrificed bears' mana value"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "{{5}}{{U}} reduced by {{2}} for the sacrificed bears' mana value"
        );
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert!(game.stack().has(WRETCHED_GRYFF));
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        assert!(game.moved(gryff).to(BATTLEFIELD).of(p1));
        let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn casting_wretched_gryff_with_emerge_without_enough_mana_returns_it_and_keeps_the_creature()
    -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([WRETCHED_GRYFF]).mana_pool(mana![2, U]),
            P2,
        ]);
        let [gryff] = game.player(p1).cards_in(HAND).exactly::<1>(WRETCHED_GRYFF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast_in_form(
            gryff,
            terms::CastForm::Alternative(terms::KeywordId("702.119a/emerge"), 0),
        )])?;
        let err = game.play([p1.sacrifice([bears])]).unwrap_err();
        let [gryff_back] = game.player(p1).cards_in(HAND).exactly::<1>(WRETCHED_GRYFF)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: gryff_back.into()
            }),
            "601.2h: an unpayable emerge cost returns the cast"
        );
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, U]);
        Ok(())
    }

    #[test]
    fn casting_test_crabomination_with_emerge_from_artifact_sacrificing_an_artifact_reduces_its_cost()
    -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([BONESPLITTER]).hand([TEST_CRABOMINATION]).mana_pool(mana![4, B, B]),
            P2,
        ]);
        let [test_crabomination] =
            game.player(p1).cards_in(HAND).exactly::<1>(TEST_CRABOMINATION)?;
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        game.play([p1.cast_in_form(
            test_crabomination,
            terms::CastForm::Alternative(terms::KeywordId("702.119b/emerge-from"), 0),
        )])?;
        game.play([p1.sacrifice([bonesplitter])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.119b: paying the emerge from artifact cost reduced by the sacrificed artifact's mana value"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "{{5}}{{B}}{{B}} reduced by {{1}} for the sacrificed Bonesplitter's mana value"
        );
        assert!(game.moved(bonesplitter).to(GRAVEYARD).of(p1));
        assert!(game.stack().has(TEST_CRABOMINATION));
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        assert!(game.moved(test_crabomination).to(BATTLEFIELD).of(p1));
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_CRABOMINATION)?;
        assert_eq!(game.pt(entered), Some(crate::pt!(5, 5)));
        Ok(())
    }

    #[test]
    #[ignore = "known bug: sacrificing a token that copies a card reduces the emerge cost by nothing, because the token's CardDefinition cost is read as {0}; expected: 707.2 (a copy acquires the copied mana cost) with 202.3 (mana value is the total mana in its mana cost), so the reduction is the copied card's mana value; fix: give a copy token the copied definition's cost, or read the copied mana value in sacrificed_cost_of"]
    fn casting_wretched_gryff_with_emerge_sacrificing_a_token_copy_reduces_by_the_copied_mana_value()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FLOWERFOOT_SWORDMASTER, WRETCHED_GRYFF]).mana_pool(mana![7, U]),
            P2,
        ]);
        let [swordmaster] = game.player(p1).cards_in(HAND).exactly::<1>(FLOWERFOOT_SWORDMASTER)?;
        let [gryff] = game.player(p1).cards_in(HAND).exactly::<1>(WRETCHED_GRYFF)?;
        game.play([p1.cast(swordmaster).accept()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(FLOWERFOOT_SWORDMASTER)?;
        let token_copy = copies
            .iter()
            .copied()
            .find(|copy| game.pt(*copy) != game.pt(swordmaster))
            .expect("the offspring copy is a new permanent");
        game.play([p1.cast_in_form(
            gryff,
            terms::CastForm::Alternative(terms::KeywordId("702.119a/emerge"), 0),
        )])?;
        game.play([p1.sacrifice([token_copy])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.119a+707.2: a token copying a card has the copied mana cost, so its mana value (202.3) is 1"
        );
        assert_eq!(game.mana_pool(p1), mana![], "{{5}}{{U}} reduced by {{1}}");
        assert!(game.moved(token_copy).to(GRAVEYARD).of(p1));
        assert!(game.stack().has(WRETCHED_GRYFF));
        Ok(())
    }

    #[test]
    fn casting_patron_of_the_moon_with_offering_during_combat_sacrificing_a_moonfolk_reduces_its_cost()
    -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
                P1.battlefield([NETWORK_DISRUPTOR])
                    .hand([PATRON_OF_THE_MOON])
                    .mana_pool(mana![5, U]),
                P2,
            ]);
        let [patron] = game.player(p1).cards_in(HAND).exactly::<1>(PATRON_OF_THE_MOON)?;
        let [disruptor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NETWORK_DISRUPTOR)?;
        game.play([p1.cast(patron).accept()])?;
        game.play([p1.sacrifice([disruptor])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.48a: offering lets the patron cast at instant speed, paying the difference"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "{{5}}{{U}}{{U}} reduced by the sacrificed disruptor's {{U}}"
        );
        assert!(game.moved(disruptor).to(GRAVEYARD).of(p1));
        assert!(game.stack().has(PATRON_OF_THE_MOON));
        Ok(())
    }

    #[test]
    fn declining_offering_at_instant_speed_returns_the_patron_to_hand() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
                P1.battlefield([NETWORK_DISRUPTOR])
                    .hand([PATRON_OF_THE_MOON])
                    .mana_pool(mana![5, U, U]),
                P2,
            ]);
        let [patron] = game.player(p1).cards_in(HAND).exactly::<1>(PATRON_OF_THE_MOON)?;
        let [disruptor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NETWORK_DISRUPTOR)?;
        let err = game.play([p1.cast(patron).decline()]).unwrap_err();
        let [patron_back] = game.player(p1).cards_in(HAND).exactly::<1>(PATRON_OF_THE_MOON)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: patron_back.into()
            }),
            "702.48a: the instant-speed permission applies only if the offering cost is paid"
        );
        assert!(game.card(disruptor).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![5, U, U]);
        assert!(!game.card(patron_back).is_on_the_stack());
        Ok(())
    }

    #[test]
    fn casting_electros_bolt_with_mayhem_after_discarding_it_this_turn_deals_four_damage()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FAITHLESS_SALVAGING, ELECTROS_BOLT, GRIZZLY_BEARS])
                .mana_pool(mana![4, R, R, R]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(ELECTROS_BOLT)?;
        let [bears, second_bears] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([p1.discard([bolt])])?;
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        let [bolt_in_graveyard] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
        game.play([p1.cast_in_form(
            bolt_in_graveyard,
            terms::CastForm::Alternative(terms::KeywordId("702.187a/mayhem"), 0),
        )])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting mayhem: {:?}",
            game.last_rejection()
        );
        let [on_stack] = game.stack().exactly::<1>(ELECTROS_BOLT)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("mayhem cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.187a/mayhem"));
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![2, R],
            "{{1}}{{R}} for salvaging and {{1}}{{R}} for mayhem"
        );
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        let [bolt_again] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
        let err = game.play([p1.cast(bolt_again).targeting(second_bears)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: bolt_again.into()
            }),
            "400.7: the card that came back to the graveyard after resolving is a new object, not the card discarded this turn"
        );
        assert!(game.card(bolt_again).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, R]);
        assert!(game.card(second_bears).is_in(BATTLEFIELD).of(p2));
        assert!(!game.stack().has(ELECTROS_BOLT));
        Ok(())
    }

    #[test]
    fn electros_bolt_in_the_graveyard_not_discarded_this_turn_cannot_be_cast() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.graveyard([ELECTROS_BOLT]).mana_pool(mana![2, R, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bolt] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
        let err = game.play([p1.cast(bolt)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast { spell: bolt.into() })
        );
        assert!(game.card(bolt).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, R, R]);
        assert!(!game.stack().has(ELECTROS_BOLT));
        let err = game
            .play([p1.cast_in_form(
                bolt,
                terms::CastForm::Alternative(terms::KeywordId("702.187a/mayhem"), 0),
            )])
            .unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast { spell: bolt.into() }),
            "702.187b: mayhem only if discarded this turn"
        );
        assert!(game.card(bolt).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, R, R]);
        assert!(!game.stack().has(ELECTROS_BOLT));
        Ok(())
    }

    #[test]
    fn electros_bolt_cannot_be_cast_after_discarding_a_different_card_this_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FAITHLESS_SALVAGING, GRIZZLY_BEARS])
                .graveyard([ELECTROS_BOLT])
                .mana_pool(mana![3, R, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([p1.discard([bears])])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        let [bolt_in_graveyard] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
        let err = game.play([p1.cast(bolt_in_graveyard)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: bolt_in_graveyard.into()
            })
        );
        assert!(game.card(bolt_in_graveyard).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, R]);
        assert!(!game.stack().has(ELECTROS_BOLT));
        Ok(())
    }

    #[test]
    fn declining_mayhem_from_the_graveyard_aborts_the_cast_instead_of_paying_the_mana_cost()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FAITHLESS_SALVAGING, ELECTROS_BOLT]).mana_pool(mana![3, R, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(ELECTROS_BOLT)?;
        game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([p1.discard([bolt])])?;
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        let [bolt_in_graveyard] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
        let err = game.play([p1.cast(bolt_in_graveyard).decline()]).unwrap_err();
        let [bolt_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ELECTROS_BOLT)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: bolt_back.into()
            })
        );
        assert!(game.moved(bolt).to(GRAVEYARD).of(p1));
        assert_eq!(
            game.mana_pool(p1),
            mana![2, R],
            "only salvaging's {{1}}{{R}} was paid; declining mayhem pays no mana cost"
        );
        assert!(!game.stack().has(ELECTROS_BOLT));
        Ok(())
    }

    #[test]
    fn casting_spider_man_web_slinger_with_web_slinging_returns_a_tapped_creature_to_its_owners_hand()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([GRIZZLY_BEARS])
                .hand([SPIDER_MAN_WEB_SLINGER])
                .mana_pool(mana![2, W]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [spider] = game.player(p1).cards_in(HAND).exactly::<1>(SPIDER_MAN_WEB_SLINGER)?;
        game.play([p1.cast_in_form(
            spider,
            terms::CastForm::Alternative(terms::KeywordId("702.188a/web-slinging"), 0),
        )])?;
        game.play([p1.choose([bears])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.188a: paying the web-slinging cost: {:?}",
            game.last_rejection()
        );
        assert!(
            game.moved(bears).to(HAND).of(p1),
            "702.188a: the tapped creature returns to its owner's hand"
        );
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.mana_pool(p1),
            mana![2],
            "{{W}} for web-slinging, not {{2}}{{W}}"
        );
        let [on_stack] = game.stack().exactly::<1>(SPIDER_MAN_WEB_SLINGER)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("web-slinging cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.188a/web-slinging"));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SPIDER_MAN_WEB_SLINGER)?;
        Ok(())
    }

    #[test]
    fn spider_man_web_slinger_with_no_tapped_creature_is_not_offered_web_slinging() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([SPIDER_MAN_WEB_SLINGER]).mana_pool(mana![2, W]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [spider] = game.player(p1).cards_in(HAND).exactly::<1>(SPIDER_MAN_WEB_SLINGER)?;
        let err = game
            .play([p1.cast_in_form(
                spider,
                terms::CastForm::Alternative(terms::KeywordId("702.188a/web-slinging"), 0),
            )])
            .unwrap_err();
        let [spider_back] = game.player(p1).cards_in(HAND).exactly::<1>(SPIDER_MAN_WEB_SLINGER)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: spider_back.into()
            }),
            "702.188a: no offering condition is written; the engine refuses the unpayable \
             alternative cost at 601.2h instead"
        );
        assert!(game.card(spider_back).is_in(HAND).of(p1));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        assert!(!game.is_tapped(bears));
        assert_eq!(game.mana_pool(p1), mana![2, W]);
        assert!(game.pending_choice().is_none());
        assert!(!game.stack().has(SPIDER_MAN_WEB_SLINGER));
        Ok(())
    }

    #[test]
    fn casting_ravens_crime_with_retrace_discards_a_land_makes_the_target_discard_and_returns_to_graveyard()
    -> TestResult {
        const MONASTERY_SWIFTSPEAR: Card =
            Card::from_reference(vocabulary::testing::MONASTERY_SWIFTSPEAR);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SWAMP, MONASTERY_SWIFTSPEAR]).hand([FOREST]).graveyard([RAVENS_CRIME]),
            P2.hand([GRIZZLY_BEARS]),
        ]);
        let [swamp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SWAMP)?;
        let [ravens_crime] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let [bears] = game.player(p2).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.activate_ability(swamp.ability())])?;
        game.play([p1.cast(ravens_crime).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        assert_eq!(
            game.trigger_sources().len(),
            0,
            "601.2i: not cast yet, the retrace discard is still to pay"
        );
        game.play([p1.discard([forest])])?;
        assert_eq!(
            game.trigger_sources().len(),
            1,
            "601.2i: cast once all costs are paid, prowesses trigger once"
        );
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(game.moved(forest).to(GRAVEYARD).of(p1));
        let [on_stack] = game.stack().exactly::<1>(RAVENS_CRIME)?;
        assert!(
            game.app.world().get::<stack::CastWithAlternativeCost>(*on_stack).is_none(),
            "702.81a: retrace is an additional cost, not an alternative cost"
        );
        let additional = game
            .app
            .world()
            .get::<stack::CastWithAdditionalCosts>(*on_stack)
            .cloned()
            .expect("retrace cast should be marked with its additional cost");
        assert!(
            additional.paid.contains(&(terms::KeywordId("702.81a/retrace"), 0)),
            "702.81a: the retrace additional cost was paid"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(!game.card(bears).is_in(HAND).of(p2));
        assert!(game.moved(ravens_crime).to(GRAVEYARD).of(p1));
        assert!(game.player(p1).cards_in(GRAVEYARD).has(RAVENS_CRIME));
        game.player(p1).cards_in(EXILE).exactly::<0>(RAVENS_CRIME)?;
        Ok(())
    }

    #[test]
    fn declining_retrace_on_a_graveyard_cast_returns_the_ravens_crime_to_the_graveyard()
    -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.hand([FOREST]).graveyard([RAVENS_CRIME]).mana_pool(mana![B]),
            P2,
        ]);
        let [ravens_crime] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        let err = game.play([p1.cast(ravens_crime).decline()]).unwrap_err();
        let [ravens_crime_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RAVENS_CRIME)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: ravens_crime_back.into()
            }),
            "601.3: declining the retrace additional cost leaves no permission to cast from the graveyard"
        );
        assert!(game.card(forest).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![B]);
        Ok(())
    }

    #[test]
    fn casting_skewer_the_critics_for_its_spectacle_cost_after_an_opponent_lost_life() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, SKEWER_THE_CRITICS]).mana_pool(mana![R, R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [skewer] = game.player(p1).cards_in(HAND).exactly::<1>(SKEWER_THE_CRITICS)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        game.assert_legal_actions_agree()?;
        game.play([p1.cast_in_form(
            skewer,
            terms::CastForm::Alternative(terms::KeywordId("702.137a/spectacle"), 0),
        )])?;
        let [on_stack] = game.stack().exactly::<1>(SKEWER_THE_CRITICS)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("spectacle cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.137a/spectacle"));
        game.play([
            TestPlayerActions::of(p1).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 14);
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "bolt {{R}} plus the {{R}} spectacle cost, not {{2}}{{R}}, spent the pool"
        );
        Ok(())
    }

    #[test]
    fn casting_skewer_the_critics_for_its_mana_cost_when_no_opponent_lost_life() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([SKEWER_THE_CRITICS]).mana_pool(mana![2, R]), P2]);
        let [skewer] = game.player(p1).cards_in(HAND).exactly::<1>(SKEWER_THE_CRITICS)?;
        game.assert_legal_actions_agree()?;
        let err = game
            .play([p1.cast_in_form(
                skewer,
                terms::CastForm::Alternative(terms::KeywordId("702.137a/spectacle"), 0),
            )])
            .unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: skewer.into()
            }),
            "702.137a: no opponent has lost life, so the announced spectacle form is refused"
        );
        assert!(game.card(skewer).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, R]);
        game.play([
            p1.cast(skewer).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_latchkey_faerie_for_its_prowl_cost_after_a_rogue_dealt_combat_damage_and_died()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MARCHESAS_EMISSARY, MOUNTAIN, ISLAND, ISLAND, ISLAND])
                .hand([LIGHTNING_BOLT, LATCHKEY_FAERIE]),
            P2,
        ]);
        let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
        let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        let [island1, island2, island3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(ISLAND)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([emissary]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(game.life(p2), 17);
        game.play([p1
            .activate_ability(mountain.ability())
            .activate_ability(island1.ability())
            .activate_ability(island2.ability())
            .activate_ability(island3.ability())])?;
        game.play([
            p1.cast(bolt).targeting(emissary).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(emissary).to(GRAVEYARD).of(p1));
        let [bolt_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
        let [emissary_buried] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(MARCHESAS_EMISSARY)?;
        game.play([p1.arrange_graveyard([bolt_buried, emissary_buried])])?;
        game.tick();
        game.assert_legal_actions_agree()?;
        game.play([p1.cast(faerie).accept()])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting prowl: {:?}",
            game.last_rejection()
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn casting_latchkey_faerie_for_its_mana_cost_when_no_shared_type_dealt_combat_damage()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND, ISLAND]).hand([LATCHKEY_FAERIE]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [island1, island2, island3, island4] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(ISLAND)?;
        let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(game.life(p2), 18);
        game.play([p1
            .activate_ability(island1.ability())
            .activate_ability(island2.ability())
            .activate_ability(island3.ability())
            .activate_ability(island4.ability())])?;
        game.play([p1.cast(faerie)])?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.last_rejection(), None);
        assert_eq!(game.mana_pool(p1), mana![]);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
        game.player(p1).cards_in(HAND).exactly::<0>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn casting_latchkey_faerie_for_its_mana_cost_after_only_noncombat_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, LATCHKEY_FAERIE]).mana_pool(mana![R, 3, U]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        game.play([p1.cast(faerie).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.last_rejection(), None);
        assert_eq!(game.mana_pool(p1), mana![]);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
        game.player(p1).cards_in(HAND).exactly::<0>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn casting_latchkey_faerie_for_its_mana_cost_when_the_damage_was_last_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MARCHESAS_EMISSARY, ISLAND, ISLAND, ISLAND, ISLAND])
                .hand([LATCHKEY_FAERIE]),
            P2,
        ]);
        let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
        let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
        let [island1, island2, island3, island4] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(ISLAND)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([emissary]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(game.life(p2), 17);
        game.play([
            p1.pass_to(turns::Step::Upkeep),
            p2.pass_to(turns::Step::Upkeep),
        ])?;
        game.play([
            p1.pass_to(turns::Step::Upkeep),
            p2.pass_to(turns::Step::Upkeep),
        ])?;
        game.play([
            p1.pass_to(turns::Step::PrecombatMain),
            p2.pass_to(turns::Step::PrecombatMain),
        ])?;
        game.play([p1
            .activate_ability(island1.ability())
            .activate_ability(island2.ability())
            .activate_ability(island3.ability())
            .activate_ability(island4.ability())])?;
        game.play([p1.cast(faerie).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.last_rejection(), None);
        assert_eq!(game.mana_pool(p1), mana![]);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn casting_latchkey_faerie_for_its_prowl_cost_after_a_changeling_dealt_combat_damage()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WOODLAND_CHANGELING, ISLAND, ISLAND, ISLAND]).hand([LATCHKEY_FAERIE]),
            P2,
        ]);
        let [changeling] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOODLAND_CHANGELING)?;
        let [island1, island2, island3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(ISLAND)?;
        let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([changeling]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(game.life(p2), 18);
        game.play([p1
            .activate_ability(island1.ability())
            .activate_ability(island2.ability())
            .activate_ability(island3.ability())])?;
        game.play([p1.cast(faerie).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting prowl: {:?}",
            game.last_rejection()
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
        Ok(())
    }

    #[test]
    fn casting_a_dinosaur_for_the_prowl_cost_granted_by_hunting_velociraptor() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                HUNTING_VELOCIRAPTOR,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                FOREST,
                FOREST,
                FOREST,
            ])
            .hand([COLOSSAL_DREADMAW]),
            P2,
        ]);
        let [velociraptor] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HUNTING_VELOCIRAPTOR)?;
        let [mountain1, mountain2, mountain3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(MOUNTAIN)?;
        let [dreadmaw] = game.player(p1).cards_in(HAND).exactly::<1>(COLOSSAL_DREADMAW)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([velociraptor]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(game.life(p2), 17);
        game.play([p1
            .activate_ability(mountain1.ability())
            .activate_ability(mountain2.ability())
            .activate_ability(mountain3.ability())])?;
        game.play([p1.cast(dreadmaw).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting the granted prowl cost: {:?}",
            game.last_rejection()
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(COLOSSAL_DREADMAW)?;
        Ok(())
    }

    #[test]
    fn casting_brotherhood_ambushers_for_its_freerunning_cost_after_an_assassin_died() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BROTHERHOOD_AMBUSHERS, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP])
                .hand([BROTHERHOOD_AMBUSHERS, LIGHTNING_BOLT]),
            P2,
        ]);
        let [ambushers] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        let [mountain1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        let [swamp1, swamp2, swamp3, swamp4] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(SWAMP)?;
        let [bolt1] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [ambushers_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([ambushers]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(game.life(p2), 14);
        game.play([p1.activate_ability(mountain1.ability())])?;
        game.play([
            p1.cast(bolt1).targeting(ambushers).pass_priority(),
            p2.pass_priority(),
        ])?;
        if let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        {
            let fixed: Vec<bevy::prelude::Entity> =
                choice.fixed().expect("fixed graveyard order").iter().copied().collect();
            assert_eq!(fixed.len(), 2);
            game.play([p1.arrange_graveyard([TestCard(fixed[0]), TestCard(fixed[1])])])?;
        }
        assert!(game.moved(ambushers).to(GRAVEYARD).of(p1));
        game.play([p1
            .activate_ability(swamp1.ability())
            .activate_ability(swamp2.ability())
            .activate_ability(swamp3.ability())
            .activate_ability(swamp4.ability())])?;
        game.play([p1.cast(ambushers_in_hand).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting freerunning: {:?}",
            game.last_rejection()
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        Ok(())
    }

    #[test]
    fn casting_brotherhood_ambushers_for_its_freerunning_cost_after_the_assassin_dealt_damage_under_your_control()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP])
                .hand([ACT_OF_TREASON, BROTHERHOOD_AMBUSHERS]),
            P2.battlefield([BROTHERHOOD_AMBUSHERS]),
        ]);
        let [stolen] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        let [mountain1, mountain2, mountain3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(MOUNTAIN)?;
        let [swamp1, swamp2, swamp3, swamp4] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(SWAMP)?;
        let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [ambushers_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        game.play([p1
            .activate_ability(mountain1.ability())
            .activate_ability(mountain2.ability())
            .activate_ability(mountain3.ability())])?;
        game.play([
            p1.cast(treason).targeting(stolen).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.get::<cards::Controller>(stolen).map(|controller| **controller),
            Some(*p1.id),
            "Act of Treason put the ambushers under P1's control, though P2 owns it"
        );
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([stolen]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(game.life(p2), 14);
        assert_eq!(
            game.get::<cards::Controller>(stolen).map(|controller| **controller),
            Some(*p1.id),
            "still under P1's control when it is in postcombat main"
        );
        game.play([p1
            .activate_ability(swamp1.ability())
            .activate_ability(swamp2.ability())
            .activate_ability(swamp3.ability())
            .activate_ability(swamp4.ability())])?;
        game.tick();
        game.assert_legal_actions_agree()?;
        game.play([p1.cast(ambushers_in_hand).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting freerunning: {:?}",
            game.last_rejection()
        );
        assert_eq!(game.mana_pool(p1), mana![], "the freerunning cost was paid");
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.tick();
        assert_eq!(
            game.get::<cards::Controller>(stolen).map(|controller| **controller),
            Some(*p2.id),
            "the stolen ambushers returns to its owner's control at end of turn"
        );
        Ok(())
    }

    #[test]
    fn casting_latchkey_faerie_for_its_prowl_cost_in_a_three_player_game() -> TestResult {
        let (mut game, [p1, p2, p3]) =
            MockGame::builder().turn(1, turns::Step::PrecombatMain).players([
                P1.battlefield([MARCHESAS_EMISSARY, ISLAND, ISLAND, ISLAND])
                    .hand([LATCHKEY_FAERIE]),
                P2,
                P3,
            ]);
        let [emissary] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MARCHESAS_EMISSARY)?;
        let [island1, island2, island3] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(ISLAND)?;
        let [faerie] = game.player(p1).cards_in(HAND).exactly::<1>(LATCHKEY_FAERIE)?;
        game.play([
            p1.pass_to(turns::Step::BeginningOfCombat),
            p2.pass_to(turns::Step::BeginningOfCombat),
            p3.pass_to(turns::Step::BeginningOfCombat),
        ])?;
        game.play([p1.choose_defending_player(p3)])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p3.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([emissary]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
            p3.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(game.life(p3), 17);
        assert_eq!(game.life(p2), 20);
        game.play([p1
            .activate_ability(island1.ability())
            .activate_ability(island2.ability())
            .activate_ability(island3.ability())])?;
        game.play([p1.cast(faerie).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting prowl: {:?}",
            game.last_rejection()
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LATCHKEY_FAERIE)?;
        Ok(())
    }

    #[test]
    fn casting_goblin_freerunner_for_its_surge_cost_after_casting_another_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, GOBLIN_FREERUNNER]).mana_pool(mana![R, R, R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [freerunner] = game.player(p1).cards_in(HAND).exactly::<1>(GOBLIN_FREERUNNER)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        game.assert_legal_actions_agree()?;
        game.play([p1.cast_in_form(
            freerunner,
            terms::CastForm::Alternative(terms::KeywordId("702.117a/surge"), 0),
        )])?;
        assert!(
            game.pending_choice().is_none(),
            "601.2b: the announced surge form is not re-asked"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "bolt {{R}} plus the {{1}}{{R}} surge cost, not the {{3}}{{R}} mana cost, spent the pool"
        );
        let [on_stack] = game.stack().exactly::<1>(GOBLIN_FREERUNNER)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("surge cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.117a/surge"));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_FREERUNNER)?;
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_goblin_freerunner_for_its_mana_cost_when_no_other_spell_was_cast_this_turn()
    -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GOBLIN_FREERUNNER]).mana_pool(mana![3, R]), P2]);
        let [freerunner] = game.player(p1).cards_in(HAND).exactly::<1>(GOBLIN_FREERUNNER)?;
        game.assert_legal_actions_agree()?;
        let err = game
            .play([p1.cast_in_form(
                freerunner,
                terms::CastForm::Alternative(terms::KeywordId("702.117a/surge"), 0),
            )])
            .unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: freerunner.into()
            }),
            "702.117a: no other spell was cast this turn, so the announced surge form is refused"
        );
        assert!(game.card(freerunner).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![3, R]);
        game.play([p1.cast(freerunner).pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.last_rejection(), None);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_FREERUNNER)?;
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_coastal_discovery_for_its_awaken_cost_puts_counters_on_a_land_and_makes_it_a_creature()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([COASTAL_DISCOVERY]).mana_pool(mana![5, U]),
            P2,
        ]);
        let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.cast(discovery).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting awaken: {:?}",
            game.last_rejection()
        );
        game.play([
            TestPlayerActions::of(p1).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        assert!(game.has::<cards::Creature>(forest));
        assert_eq!(game.pt(forest), Some(crate::pt!(4, 4)));
        assert_eq!(
            game.get::<counters::Counters>(forest).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(4)
        );
        assert!(
            game.get::<cards::EffectiveSubtypes>(forest)
                .is_some_and(|subtypes| subtypes.contains(vocabulary::prelude::ELEMENTAL)),
            "702.113a: the land is an Elemental"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let characteristics = answers.characteristics(*forest, false);
                assert!(characteristics.types.contains(&cards::CardType::Land));
                assert!(characteristics.types.contains(&cards::CardType::Creature));
                assert!(
                    characteristics
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == crate::keywords::haste().id),
                    "702.113a: the awakened land has haste"
                );
            })
            .unwrap();
        game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn giant_growth_targets_an_awakened_land_as_a_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST])
                .hand([COASTAL_DISCOVERY, GIANT_GROWTH])
                .mana_pool(mana![5, U, G]),
            P2,
        ]);
        let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.cast(discovery).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting awaken: {:?}",
            game.last_rejection()
        );
        game.play([
            TestPlayerActions::of(p1).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(forest), Some(crate::pt!(4, 4)));
        assert_eq!(game.priority_player(), Some(p1.id));
        game.play([
            p1.cast(growth).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        assert_eq!(
            game.pt(forest),
            Some(crate::pt!(7, 7)),
            "613.1d: an awakened land is a creature, so Giant Growth can target it"
        );
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn casting_coastal_discovery_for_its_mana_cost_only_draws_two_cards() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([COASTAL_DISCOVERY]).mana_pool(mana![3, U]), P2]);
        let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
        game.play([p1.cast(discovery).decline()])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.113b: no land controlled, so no target is chosen: {:?}",
            game.last_rejection()
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_mulldrifter_for_its_evoke_cost_sacrifices_it_when_it_enters() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([MULLDRIFTER]).mana_pool(mana![2, U]), P2]);
        let [mulldrifter] = game.player(p1).cards_in(HAND).exactly::<1>(MULLDRIFTER)?;
        game.play([p1.cast(mulldrifter).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(game.last_rejection(), None, "accepting evoke");
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to be asked to order their triggers");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<_> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 2);
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
        assert!(game.moved(mulldrifter).to(GRAVEYARD).of(p1));
        game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(MULLDRIFTER)?;
        Ok(())
    }

    #[test]
    fn casting_mulldrifter_for_its_mana_cost_keeps_it_on_the_battlefield() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([MULLDRIFTER]).mana_pool(mana![4, U]), P2]);
        let [mulldrifter] = game.player(p1).cards_in(HAND).exactly::<1>(MULLDRIFTER)?;
        game.play([p1.cast(mulldrifter).decline()])?;
        game.tick();
        game.tick();
        assert_eq!(game.last_rejection(), None, "declining evoke");
        assert_eq!(game.mana_pool(p1), mana![]);
        for _ in 0..10 {
            if game.player(p1).cards_in(BATTLEFIELD).has(MULLDRIFTER)
                && game.trigger_sources().is_empty()
                && !game.stack().has(MULLDRIFTER)
            {
                break;
            }
            game.pass_priority()?;
        }
        game.player(p1).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MULLDRIFTER)?;
        Ok(())
    }

    #[test]
    fn casting_burst_lightning_kicked_deals_four_damage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([BURST_LIGHTNING]).mana_pool(mana![4, R]), P2]);
        let [burst] = game.player(p1).cards_in(HAND).exactly::<1>(BURST_LIGHTNING)?;
        game.play([p1.cast(burst).accept()])?;
        game.play([
            TestPlayerActions::of(p1).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 16);
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_burst_lightning_without_kicker_deals_two_damage() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([BURST_LIGHTNING]).mana_pool(mana![4, R]), P2]);
        let [burst] = game.player(p1).cards_in(HAND).exactly::<1>(BURST_LIGHTNING)?;
        game.play([p1.cast(burst).decline()])?;
        game.play([
            TestPlayerActions::of(p1).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 18);
        assert_eq!(game.mana_pool(p1), mana![4]);
        Ok(())
    }

    #[test]
    fn casting_capsize_with_buyback_returns_it_to_hand_as_it_resolves() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CAPSIZE]).mana_pool(mana![4, U, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [capsize] = game.player(p1).cards_in(HAND).exactly::<1>(CAPSIZE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(capsize).accept()])?;
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(HAND).of(p2));
        assert!(game.moved(capsize).to(HAND).of(p1));
        assert!(!game.card(capsize).is_in(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn casting_capsize_without_buyback_goes_to_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CAPSIZE]).mana_pool(mana![4, U, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [capsize] = game.player(p1).cards_in(HAND).exactly::<1>(CAPSIZE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(capsize).decline()])?;
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(HAND).of(p2));
        assert!(game.moved(capsize).to(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![3]);
        Ok(())
    }

    #[test]
    fn casting_capsize_with_buyback_that_fizzles_stays_in_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CAPSIZE]).mana_pool(mana![4, U, U]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [capsize] = game.player(p1).cards_in(HAND).exactly::<1>(CAPSIZE)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(capsize).accept().targeting(bears).pass_priority(),
            p2.cast(bolt).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.arrange_graveyard([bears_buried, bolt_buried])])?;
        assert!(game.stack().has(CAPSIZE));
        for _ in 0..4 {
            game.pass_priority()?;
        }
        assert!(!game.stack().has(CAPSIZE));
        assert!(game.moved(capsize).to(GRAVEYARD).of(p1));
        assert!(!game.moved(capsize).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn casting_candy_grapple_bargained_by_sacrificing_an_artifact_gives_minus_five_minus_five()
    -> TestResult {
        const FROST_GIANT: Card = Card::from_reference(vocabulary::testing::FROST_GIANT);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, GRIZZLY_BEARS])
                .hand([CANDY_GRAPPLE])
                .mana_pool(mana![1, B]),
            P2.battlefield([FROST_GIANT]),
        ]);
        let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
        let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
        game.play([p1.cast(candy_grapple).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        assert!(
            game.last_rejection().is_some(),
            "702.166a: a nontoken creature is no bargain"
        );
        game.play([p1.sacrifice([ornithopter])])?;
        assert!(game.moved(ornithopter).to(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![]);
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        assert!(game.moved(frost_giant).to(GRAVEYARD).of(p2));
        game.tick();
        game.tick();
        assert!(game.player(p2).cards_in(GRAVEYARD).has(FROST_GIANT));
        Ok(())
    }

    #[test]
    fn casting_candy_grapple_without_bargain_gives_minus_three_minus_three() -> TestResult {
        const FROST_GIANT: Card = Card::from_reference(vocabulary::testing::FROST_GIANT);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER]).hand([CANDY_GRAPPLE]).mana_pool(mana![1, B]),
            P2.battlefield([FROST_GIANT]),
        ]);
        let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
        let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
        let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
        game.play([p1.cast(candy_grapple).decline()])?;
        game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert!(game.card(ornithopter).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.pt(frost_giant), Some(crate::pt!(1, 1)));
        assert!(game.card(frost_giant).is_in(BATTLEFIELD).of(p2));
        Ok(())
    }

    #[test]
    fn casting_candy_grapple_bargained_by_sacrificing_a_token_gives_minus_five_minus_five()
    -> TestResult {
        const FROST_GIANT: Card = Card::from_reference(vocabulary::testing::FROST_GIANT);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([DECAYED_ZOMBIE_TOKEN]).hand([CANDY_GRAPPLE]).mana_pool(mana![1, B]),
            P2.battlefield([FROST_GIANT]),
        ]);
        let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
        let [token] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DECAYED_ZOMBIE_TOKEN)?;
        let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
        game.play([p1.cast(candy_grapple).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
        game.play([p1.sacrifice([token])])?;
        assert!(
            game.last_rejection().is_none(),
            "702.166a: a token is a bargain: {:?}",
            game.last_rejection()
        );
        assert!(!game.card(token).is_in(BATTLEFIELD).of(p1));
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert!(game.moved(frost_giant).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn casting_candy_grapple_bargained_by_sacrificing_an_enchantment_gives_minus_five_minus_five()
    -> TestResult {
        const FROST_GIANT: Card = Card::from_reference(vocabulary::testing::FROST_GIANT);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ENCHANTRESS_PRESENCE]).hand([CANDY_GRAPPLE]).mana_pool(mana![1, B]),
            P2.battlefield([FROST_GIANT]),
        ]);
        let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
        let [enchantment] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ENCHANTRESS_PRESENCE)?;
        let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
        game.play([p1.cast(candy_grapple).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
        game.play([p1.sacrifice([enchantment])])?;
        assert!(
            game.last_rejection().is_none(),
            "702.166a: an enchantment is a bargain: {:?}",
            game.last_rejection()
        );
        assert!(!game.card(enchantment).is_in(BATTLEFIELD).of(p1));
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert!(game.moved(frost_giant).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn sacrificing_perilous_myr_for_bargain_puts_its_dies_trigger_on_the_stack_after_the_spell_is_cast()
    -> TestResult {
        const FROST_GIANT: Card = Card::from_reference(vocabulary::testing::FROST_GIANT);
        const MONASTERY_SWIFTSPEAR: Card =
            Card::from_reference(vocabulary::testing::MONASTERY_SWIFTSPEAR);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([PERILOUS_MYR, MONASTERY_SWIFTSPEAR])
                .hand([CANDY_GRAPPLE])
                .mana_pool(mana![1, B]),
            P2.battlefield([FROST_GIANT]),
        ]);
        let [candy_grapple] = game.player(p1).cards_in(HAND).exactly::<1>(CANDY_GRAPPLE)?;
        let [perilous_myr] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
        let [swiftspear] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MONASTERY_SWIFTSPEAR)?;
        let [frost_giant] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FROST_GIANT)?;
        game.play([p1.cast(candy_grapple).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(frost_giant)])?;
        game.play([p1.sacrifice([perilous_myr])])?;
        assert!(
            game.moved(perilous_myr).to(GRAVEYARD).of(p1),
            "601.2h: the sacrifice is paid as a cost while the spell is still on the stack"
        );
        assert!(game.stack().has(CANDY_GRAPPLE));
        assert!(game.card(frost_giant).is_in(BATTLEFIELD).of(p2));
        let sources = game.trigger_sources();
        assert!(
            sources.contains(&perilous_myr.into()),
            "dies trigger queued: {sources:?}"
        );
        assert!(
            sources.contains(&swiftspear.into()),
            "cast trigger queued: {sources:?}"
        );
        game.play([p1.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        for _ in 0..10 {
            if game.stack().count() == 0 && game.trigger_sources().is_empty() {
                break;
            }
            game.pass_priority_all()?;
            game.tick();
        }
        game.tick();
        game.tick();
        assert_eq!(game.life(p2), 18);
        assert!(game.moved(frost_giant).to(GRAVEYARD).of(p2));
        assert!(game.player(p2).cards_in(GRAVEYARD).has(FROST_GIANT));
        Ok(())
    }

    #[test]
    fn casting_into_the_flood_maw_without_promising_gift_returns_the_target_creature_to_hand()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(maw).decline()])?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert!(game.moved(bears).to(HAND).of(p2));
        assert_eq!(game.player(p2).cards_in(BATTLEFIELD).count(), 0);
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 0);
        Ok(())
    }

    #[test]
    fn casting_into_the_flood_maw_promising_gift_creates_a_tapped_fish_for_the_chosen_opponent()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
            P2.battlefield([SOUL_WARDEN, GRIZZLY_BEARS]),
        ]);
        let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(maw).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        let [fish] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FISH_TOKEN)?;
        assert!(
            game.has::<cards::Tapped>(fish),
            "702.174f: the Fish enters tapped"
        );
        assert_eq!(game.life(p2), 21);
        assert!(game.moved(bears).to(HAND).of(p2));
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 0);
        Ok(())
    }

    #[test]
    fn promising_gift_to_a_warden_that_the_spell_bounces_still_gains_the_life() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
            P2.battlefield([SOUL_WARDEN]),
        ]);
        let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
        let [warden] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SOUL_WARDEN)?;
        game.play([p1.cast(maw).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(warden)])?;
        game.act(p1, actions::Action::Choose(vec![p2.into()]))?;
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert_eq!(game.life(p2), 21);
        assert!(game.moved(warden).to(HAND).of(p2));
        Ok(())
    }

    #[test]
    fn casting_into_the_flood_maw_in_a_three_player_game_gifts_the_chosen_opponent() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::builder().players([
            P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
            P2.battlefield([GRIZZLY_BEARS]),
            P3,
        ]);
        let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(maw).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.act(p1, actions::Action::Choose(vec![p3.into()]))?;
        for _ in 0..4 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert!(game.moved(bears).to(HAND).of(p2));
        game.player(p3).cards_in(BATTLEFIELD).exactly::<1>(FISH_TOKEN)?;
        assert_eq!(game.player(p2).cards_in(BATTLEFIELD).count(), 0);
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 0);
        Ok(())
    }

    #[test]
    #[ignore = "known bug: Into the Flood Maw's target filter is the wider gift filter, so a noncreature permanent can be targeted without promising the gift; expected: 702.174b/m target a creature unless the gift was promised, then a nonland permanent; fix: branch-aware target asking in r601_2c or a conditional filter atom in the pick program"]
    fn casting_into_the_flood_maw_without_gift_cannot_target_an_artifact() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([INTO_THE_FLOOD_MAW]).mana_pool(mana![U]),
            P2.battlefield([ORNITHOPTER]),
        ]);
        let [maw] = game.player(p1).cards_in(HAND).exactly::<1>(INTO_THE_FLOOD_MAW)?;
        let [ornithopter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
        game.play([p1.cast(maw).decline()])?;
        game.play([TestPlayerActions::of(p1).targeting(ornithopter)])?;
        assert!(
            game.last_rejection().is_some(),
            "702.174m: without the gift, only a creature can be targeted"
        );
        Ok(())
    }

    #[test]
    fn casting_join_the_maestros_with_casualty_copies_the_spell() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([JOIN_THE_MAESTROS]).mana_pool(mana![4, B]),
            P2,
        ]);
        let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(join).accept()])?;
        game.play([p1.sacrifice([bears])])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![]);
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [_one, _two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(OGRE_WARRIOR_TOKEN)?;
        Ok(())
    }

    #[test]
    fn casting_join_the_maestros_without_casualty_is_not_copied() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([JOIN_THE_MAESTROS]).mana_pool(mana![4, B]),
            P2,
        ]);
        let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(join).decline()])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [_one] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OGRE_WARRIOR_TOKEN)?;
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn multiple_instances_of_casualty_each_pay_separately() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([GARY_MAESTRO])
                .mana_pool(mana![4, B]),
            P2,
        ]);
        let [maestro] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_MAESTRO)?;
        let [bear_one, bear_two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([p1.cast(maestro).accept()])?;
        game.play([p1.decline()])?;
        game.play([p1.sacrifice([bear_one])])?;
        assert!(game.moved(bear_one).to(GRAVEYARD).of(p1));
        assert!(game.card(bear_two).is_in(BATTLEFIELD).of(p1));
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [_one, _two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(OGRE_WARRIOR_TOKEN)?;
        Ok(())
    }

    #[test]
    fn casualty_rejects_a_creature_with_power_less_than_two() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, GRIZZLY_BEARS])
                .hand([JOIN_THE_MAESTROS])
                .mana_pool(mana![4, B]),
            P2,
        ]);
        let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
        let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(join).accept()])?;
        game.act(p1, actions::Action::Choose(vec![ornithopter.into()]))?;
        assert!(
            game.last_rejection().is_some(),
            "702.153a: a creature with power 0 cannot pay casualty 2"
        );
        game.play([p1.sacrifice([bears])])?;
        assert!(
            game.moved(bears).to(GRAVEYARD).of(p1),
            "702.153a: a 2/2 pays casualty 2 after the rejected creature"
        );
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [_one, _two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(OGRE_WARRIOR_TOKEN)?;
        assert!(game.card(ornithopter).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn casualty_reads_the_creature_s_current_power() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER])
                .hand([GIANT_GROWTH, JOIN_THE_MAESTROS])
                .mana_pool(mana![G, 4, B]),
            P2,
        ]);
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
        let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
        game.play([
            p1.cast(growth).targeting(ornithopter).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.cast(join).accept()])?;
        game.play([p1.sacrifice([ornithopter])])?;
        assert!(
            game.last_rejection().is_none(),
            "702.153a: a 0/2 pumped to 3/5 pays casualty 2: {:?}",
            game.last_rejection()
        );
        assert!(game.moved(ornithopter).to(GRAVEYARD).of(p1));
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [_one, _two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(OGRE_WARRIOR_TOKEN)?;
        Ok(())
    }

    #[test]
    fn casualty_copies_a_spell_countered_in_response() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([JOIN_THE_MAESTROS]).mana_pool(mana![4, B]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [join] = game.player(p1).cards_in(HAND).exactly::<1>(JOIN_THE_MAESTROS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast(join).accept()])?;
        game.play([p1.sacrifice([bears])])?;
        game.play([p1.pass_priority()])?;
        let [join_on_stack] = game.stack().exactly::<1>(JOIN_THE_MAESTROS)?;
        game.play([p2.cast(cancel).targeting(join_on_stack)])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        let [_one] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OGRE_WARRIOR_TOKEN)?;
        assert!(game.moved(join).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn casualty_copy_may_choose_a_new_target() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([LIGHT_EM_UP]).mana_pool(mana![1, R]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [light] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHT_EM_UP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [target_one, target_two] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([p1.cast(light).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(target_one)])?;
        game.play([p1.sacrifice([bears])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(target_two)])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert!(
            game.moved(target_one).to(GRAVEYARD).of(p2),
            "702.153a: the original spell dealt 2 damage to its target"
        );
        assert!(
            game.moved(target_two).to(GRAVEYARD).of(p2),
            "707.10c: the copy dealt 2 damage to its new target"
        );
        Ok(())
    }

    #[test]
    fn conspire_taps_two_creatures_sharing_a_color_and_copies_with_a_new_target() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS])
                .hand([GLEEFUL_SABOTAGE, GRIZZLY_BEARS])
                .mana_pool(mana![1, G, 1, G]),
            P2.battlefield([CAPRICHROME, ENCHANTRESS_PRESENCE]),
        ]);
        let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        let [bear_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [bear_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
        let [enchantment] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ENCHANTRESS_PRESENCE)?;
        game.play([p1.cast(bear_in_hand).pass_priority(), p2.pass_priority()])?;
        let _ = bear_on_battlefield;
        let [bear_one, bear_two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let bears = [bear_one, bear_two];
        let sick_bears =
            bears.iter().filter(|card| game.has::<cards::SummoningSick>(**card)).count();
        assert_eq!(
            sick_bears, 1,
            "302.6: the creature cast this turn is summoning sick"
        );
        game.play([p1.cast(gleeful).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
        game.play([p1.tap(bears)])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.78a: conspire taps two creatures"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "702.78a: no harmonize-style generic reduction for a tapped creature"
        );
        for bear in &bears {
            assert!(
                game.is_tapped(*bear),
                "702.78a: each creature tapped for conspire"
            );
        }
        assert_eq!(
            bears.iter().filter(|card| game.has::<cards::SummoningSick>(**card)).count(),
            1,
            "302.6: the creature tapped for conspire is still summoning sick"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(enchantment)])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert!(
            game.moved(artifact).to(GRAVEYARD).of(p2),
            "702.78a: the original spell destroys its target"
        );
        assert!(
            game.moved(enchantment).to(GRAVEYARD).of(p2),
            "707.10c: the copy destroys its new target"
        );
        assert!(game.moved(gleeful).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn multiple_instances_of_conspire_each_pay_separately() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([GARY_CONSPIRATOR])
                .mana_pool(mana![1, G]),
            P2,
        ]);
        let [conspirator] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_CONSPIRATOR)?;
        let [bear_one, bear_two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([p1.cast(conspirator).decline()])?;
        game.play([p1.accept()])?;
        game.play([p1.tap([bear_one, bear_two])])?;
        assert_eq!(game.last_rejection(), None, "702.78b: second conspire paid");
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [_one, _two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(OGRE_WARRIOR_TOKEN)?;
        Ok(())
    }

    #[test]
    fn conspire_cannot_be_paid_twice_with_the_same_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([GLEEFUL_SABOTAGE])
                .mana_pool(mana![1, G]),
            P2.battlefield([CAPRICHROME]),
        ]);
        let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        let [bear_one, bear_two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
        game.play([p1.cast(gleeful).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
        game.play([p1.tap([bear_one])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.78a: the first creature is tapped"
        );
        game.tick();
        game.tick();
        game.act(p1, actions::Action::Choose(vec![bear_one.into()]))?;
        assert!(
            game.last_rejection().is_some(),
            "702.78a: the same creature cannot be tapped twice for one conspire payment: {:?}",
            game.last_rejection()
        );
        game.play([p1.tap([bear_two])])?;
        assert!(game.is_tapped(bear_one));
        assert!(game.is_tapped(bear_two));
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert!(game.moved(artifact).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn conspire_with_one_creature_sharing_a_color_cannot_be_paid() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GOBLIN_ARSONIST])
                .hand([GLEEFUL_SABOTAGE])
                .mana_pool(mana![1, G]),
            P2.battlefield([CAPRICHROME]),
        ]);
        let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [arsonist] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GOBLIN_ARSONIST)?;
        let err = game.play([p1.cast(gleeful).accept()]).unwrap_err();
        let [gleeful_back] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: gleeful_back.into()
            }),
            "601.2h: an unpayable conspire cost returns the spell to before the cast"
        );
        assert!(game.card(gleeful_back).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![1, G]);
        assert!(!game.is_tapped(bears));
        assert!(!game.is_tapped(arsonist));
        Ok(())
    }

    #[test]
    fn a_phased_out_creature_cannot_be_picked_for_conspire() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([GLEEFUL_SABOTAGE, REALITY_RIPPLE])
                .mana_pool(mana![1, G, 1, U]),
            P2.battlefield([CAPRICHROME]),
        ]);
        let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        let [ripple] = game.player(p1).cards_in(HAND).exactly::<1>(REALITY_RIPPLE)?;
        let [bear_one, bear_two] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(ripple).targeting(bear_one).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(
            game.has::<cards::PhasedOut>(bear_one),
            "702.26b: the first Bear is phased out"
        );
        let err = game.play([p1.cast(gleeful).accept()]).unwrap_err();
        let [gleeful_back] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: gleeful_back.into()
            }),
            "702.26b: a phased-out creature cannot be picked for conspire, so only one legal creature remains"
        );
        assert!(game.card(gleeful_back).is_in(HAND).of(p1));
        assert!(!game.is_tapped(bear_one));
        assert!(!game.is_tapped(bear_two));
        Ok(())
    }

    #[test]
    fn a_creature_tapped_for_conspire_gives_no_mana_for_the_same_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LLANOWAR_ELVES, GRIZZLY_BEARS, FOREST])
                .hand([GLEEFUL_SABOTAGE])
                .mana_pool(mana![1]),
            P2.battlefield([CAPRICHROME]),
        ]);
        let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
        game.play([p1.cast(gleeful).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
        game.play([p1.tap([elves, bears])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.78a: both creatures chosen"
        );
        assert!(
            game.is_tapped(elves),
            "702.78a: a creature is tapped when picked for the cost, before the 601.2g mana window"
        );
        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: elves.into(),
                produces: cards::ManaType::from(cards::Color::Green),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateManaAbility {
                permanent: elves.into()
            }),
            "601.2g: a creature tapped for conspire gives no mana for this spell"
        );
        assert_eq!(game.mana_pool(p1), mana![1]);
        game.play([p1.activate_ability(forest.ability())])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "the Forest's mana pays the green mana"
        );
        assert!(game.is_tapped(bears));
        assert!(game.stack().has(GLEEFUL_SABOTAGE));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        assert!(game.moved(artifact).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn a_creature_tapped_for_harmonize_gives_no_mana_for_the_same_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LLANOWAR_ELVES, FOREST])
                .graveyard([CHANNELED_DRAGONFIRE])
                .mana_pool(mana![3, R, R]),
            P2,
        ]);
        let [dragonfire] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
        let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        game.play([p1.cast_in_form(
            dragonfire,
            terms::CastForm::Alternative(terms::KeywordId("702.180a/harmonize"), 0),
        )])?;
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.tap([elves])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.180a: the Elves are chosen"
        );
        assert!(
            game.is_tapped(elves),
            "702.180a: the creature is tapped when picked for the cost, before the 601.2g mana window"
        );
        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: elves.into(),
                produces: cards::ManaType::from(cards::Color::Green),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateManaAbility {
                permanent: elves.into()
            }),
            "601.2g: a creature tapped for harmonize gives no mana for this spell"
        );
        assert_eq!(game.mana_pool(p1), mana![3, R, R]);
        let err = game.play([p1.pass_priority()]).unwrap_err();
        let [back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CHANNELED_DRAGONFIRE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay { spell: back.into() }),
            "732.1: passing abandons the cast"
        );
        assert!(
            !game.is_tapped(elves),
            "732.1: the creature tapped for the cost is untapped again when the cast is returned"
        );
        assert_eq!(game.mana_pool(p1), mana![3, R, R]);
        Ok(())
    }

    #[test]
    fn conspire_creature_is_untapped_when_the_cast_is_returned_for_want_of_mana() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LLANOWAR_ELVES, GRIZZLY_BEARS])
                .hand([GLEEFUL_SABOTAGE])
                .mana_pool(mana![1]),
            P2.battlefield([CAPRICHROME]),
        ]);
        let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
        game.play([p1.cast(gleeful).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
        let err = game.play([p1.tap([elves, bears])]).unwrap_err();
        let [gleeful_back] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: gleeful_back.into()
            }),
            "601.2h: with no untapped mana source left the cast is returned"
        );
        assert!(
            !game.is_tapped(elves),
            "732.1: the creature tapped for the cost is untapped again"
        );
        assert!(
            !game.is_tapped(bears),
            "732.1: the creature tapped for the cost is untapped again"
        );
        assert_eq!(game.mana_pool(p1), mana![1]);
        Ok(())
    }

    #[test]
    fn a_creature_chosen_for_a_sacrifice_cost_can_still_tap_for_mana_at_601_2g() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LLANOWAR_ELVES, MOUNTAIN])
                .hand([LIGHT_EM_UP, GIANT_GROWTH])
                .mana_pool(mana![1, G]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [light] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHT_EM_UP)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [elves] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        let [target] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(growth).targeting(elves),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(
            game.pt(elves),
            Some(crate::pt!(4, 4)),
            "702.153a: casualty 2 needs a creature with power 2 or greater"
        );
        game.play([p1.cast(light).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(target)])?;
        game.play([p1.sacrifice([elves])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "702.153a: the Elves are chosen for casualty"
        );
        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: elves.into(),
                produces: cards::ManaType::from(cards::Color::Green),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            None,
            "601.2g: a creature chosen for a sacrifice cost keeps its mana ability"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![1, G],
            "the Elves' mana is still waiting for the red mana"
        );
        game.act(
            p1,
            actions::Action::ActivateManaAbility {
                source: mountain.into(),
                produces: cards::ManaType::from(cards::Color::Red),
            },
        )?;
        assert_eq!(
            game.mana_pool(p1),
            mana![G],
            "the Mountain's red mana pays, the Elves' green mana is left over"
        );
        assert!(
            game.moved(elves).to(GRAVEYARD).of(p1),
            "701.21a: the chosen creature is sacrificed to pay"
        );
        assert!(game.stack().has(LIGHT_EM_UP));
        Ok(())
    }

    #[test]
    fn conspire_multicoloured_creature_shares_a_colour_with_the_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([WATCHWOLF, GRIZZLY_BEARS])
                .hand([GLEEFUL_SABOTAGE])
                .mana_pool(mana![1, G]),
            P2.battlefield([CAPRICHROME]),
        ]);
        let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [artifact] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
        game.play([p1.cast(gleeful).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(artifact)])?;
        game.play([p1.tap([wolf, bears])])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "105.2b: the green/white Watchwolf shares green with Gleeful Sabotage"
        );
        assert!(game.is_tapped(wolf));
        assert!(game.is_tapped(bears));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;
        for _ in 0..6 {
            game.pass_priority_all()?;
        }
        game.tick();
        assert!(game.moved(artifact).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn conspire_colourless_creature_shares_no_colour_with_the_spell() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([WATCHWOLF, ORNITHOPTER])
                .hand([GLEEFUL_SABOTAGE])
                .mana_pool(mana![1, G]),
            P2.battlefield([CAPRICHROME]),
        ]);
        let [gleeful] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let [thopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
        let err = game.play([p1.cast(gleeful).accept()]).unwrap_err();
        let [gleeful_back] = game.player(p1).cards_in(HAND).exactly::<1>(GLEEFUL_SABOTAGE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: gleeful_back.into()
            }),
            "105.2c: the colourless Ornithopter shares no colour, so only one creature can pay"
        );
        assert!(!game.is_tapped(wolf));
        assert!(!game.is_tapped(thopter));
        assert_eq!(game.mana_pool(p1), mana![1, G]);
        Ok(())
    }

    #[test]
    fn harmonize_reduction_comes_from_the_alternative_costs_tapped_creature_only() {
        let entry = |part, origin| stack::UnpaidCastCostPart { part, origin };
        let harmonize = entry(
            terms::CostPart::tap_up_to(1, vocabulary::card_text::creature()),
            stack::CastCostOrigin::Alternative,
        );
        let bears = bevy::prelude::Entity::from_bits(1);
        let creature_a = bevy::prelude::Entity::from_bits(2);
        let creature_b = bevy::prelude::Entity::from_bits(3);
        assert_eq!(
            harmonize_tapped_creature(std::slice::from_ref(&harmonize), &[bears]),
            Some(bears),
            "702.180a: the alternative tap creature reduces"
        );
        assert_eq!(
            harmonize_tapped_creature(
                &[entry(
                    terms::CostPart::tap_exactly(2, vocabulary::card_text::creature()),
                    stack::CastCostOrigin::Additional,
                )],
                &[creature_a, creature_b],
            ),
            None,
            "702.78a: an additional tap part reduces nothing, even after the alternative part was removed"
        );
        assert_eq!(
            harmonize_tapped_creature(
                &[
                    harmonize,
                    entry(
                        terms::CostPart::tap_exactly(2, vocabulary::card_text::creature()),
                        stack::CastCostOrigin::Additional,
                    )
                ],
                &[bears, creature_a, creature_b],
            ),
            Some(bears)
        );
    }

    #[test]
    fn casualty_copy_fizzles_when_its_only_target_becomes_illegal_but_the_original_resolves()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([LIGHT_EM_UP]).mana_pool(mana![1, R]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([LIGHTNING_BOLT])
                .mana_pool(mana![R]),
        ]);
        let [light] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHT_EM_UP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [target_one, target_two] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(light).accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(target_one)])?;
        game.play([p1.sacrifice([bears])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([TestPlayerActions::of(p1).targeting(target_two)])?;
        game.play([
            p1.pass_priority(),
            p2.cast(bolt).targeting(target_two).pass_priority(),
            p1.pass_priority(),
        ])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        let [bolt_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
        let [bear_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p2.arrange_graveyard([bolt_buried, bear_buried])])?;
        for _ in 0..8 {
            game.pass_priority_all()?;
        }
        game.tick();
        game.tick();
        game.tick();
        assert!(
            game.moved(target_two).to(GRAVEYARD).of(p2),
            "608.2b: Lightning Bolt removes the copy's only target"
        );
        assert!(
            game.moved(target_one).to(GRAVEYARD).of(p2),
            "608.2b: the original, with a legal target, resolves and deals 2 damage"
        );
        assert!(game.moved(light).to(GRAVEYARD).of(p1));
        game.player(p1).cards_in(GRAVEYARD).exactly::<1>(LIGHT_EM_UP)?;
        game.player(p1).cards_in(HAND).exactly::<0>(LIGHT_EM_UP)?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(LIGHT_EM_UP)?;
        assert!(
            game.stack().exactly::<0>(LIGHT_EM_UP).is_ok(),
            "704.5e: the fizzled copy is in no zone afterwards"
        );
        Ok(())
    }

    #[test]
    fn casting_brave_the_wilds_bargained_asks_for_a_land_target_and_animates_it() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST, ORNITHOPTER])
                .hand([BRAVE_THE_WILDS])
                .library([FOREST])
                .mana_pool(mana![G]),
            P2,
        ]);
        let [brave] = game.player(p1).cards_in(HAND).exactly::<1>(BRAVE_THE_WILDS)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [forest_in_library] = game.player(p1).cards_in(LIBRARY).exactly::<1>(FOREST)?;
        let [ornithopter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ORNITHOPTER)?;
        game.play([p1.cast(brave).accept()])?;
        assert_eq!(
            game.target_choice(),
            Some(pick(1).from([forest.into()])),
            "702.166d: bargained asks for the land target"
        );
        game.play([TestPlayerActions::of(p1).targeting(forest)])?;
        game.play([p1.sacrifice([ornithopter])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        for _ in 0..20 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.act(p1, actions::Action::Choose(vec![forest_in_library.into()]))?;
        assert!(
            game.last_rejection().is_none(),
            "search pick: {:?}",
            game.last_rejection()
        );
        game.tick();
        game.tick();
        assert!(game.has::<cards::Creature>(forest));
        assert_eq!(game.pt(forest), Some(crate::pt!(3, 3)));
        assert!(game.card(forest).is_in(BATTLEFIELD).of(p1));
        game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        Ok(())
    }

    #[test]
    fn casting_brave_the_wilds_without_bargain_has_no_target_and_searches() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([BRAVE_THE_WILDS]).library([FOREST]).mana_pool(mana![G]),
            P2,
        ]);
        let [brave] = game.player(p1).cards_in(HAND).exactly::<1>(BRAVE_THE_WILDS)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [forest_in_library] = game.player(p1).cards_in(LIBRARY).exactly::<1>(FOREST)?;
        game.play([p1.cast(brave).decline()])?;
        assert_eq!(
            game.target_choice(),
            None,
            "702.166d: unbargained, the spell is cast as if it did not have that target"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        for _ in 0..20 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.act(p1, actions::Action::Choose(vec![forest_in_library.into()]))?;
        assert!(
            game.last_rejection().is_none(),
            "search pick: {:?}",
            game.last_rejection()
        );
        game.tick();
        game.tick();
        assert_eq!(game.pt(forest), None);
        assert!(game.card(forest).is_in(BATTLEFIELD).of(p1));
        game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        Ok(())
    }

    #[test]
    fn casting_lightkeeper_of_emeria_kicked_twice_gains_four_life() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTKEEPER_OF_EMERIA]).mana_pool(mana![3, W, W, W]),
            P2,
        ]);
        let [keeper] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTKEEPER_OF_EMERIA)?;
        game.play([p1.cast(keeper).accept()])?;
        game.play([p1.accept()])?;
        game.play([p1.decline()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LIGHTKEEPER_OF_EMERIA)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 24);
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_gary_clone_with_squad_paid_twice_creates_two_copy_tokens() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GARY_CLONE]).mana_pool(mana![5, W]), P2]);
        let [gary] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_CLONE)?;
        game.play([p1.cast(gary).accept()])?;
        game.play([p1.accept()])?;
        game.play([p1.decline()])?;
        game.play([p1.decline()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_CLONE)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(GARY_CLONE)?;
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn multiple_instances_of_squad_each_pay_separately() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GARY_CLONE]).mana_pool(mana![6, W]), P2]);
        let [gary] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_CLONE)?;
        game.play([p1.cast(gary).accept()])?;
        game.play([p1.decline()])?;
        game.play([p1.accept()])?;
        game.play([p1.decline()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_CLONE)?;
        let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        else {
            panic!("expected P1 to be asked to order their triggers");
        };
        assert_eq!(choice.id, ORDER_TRIGGERS);
        let instances: Vec<_> = choice.fixed().unwrap().iter().copied().collect();
        assert_eq!(instances.len(), 2);
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(GARY_CLONE)?;
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_brotherhood_ambushers_for_its_freerunning_cost_after_your_commander_dealt_combat_damage()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS])
                .mana_pool(mana![1, G])
                .battlefield([MOUNTAIN, SWAMP, SWAMP, SWAMP])
                .hand([BROTHERHOOD_AMBUSHERS]),
            P2,
        ]);
        let [bears_in_command_zone] =
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(bears_in_command_zone).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.advance_to_next_turn_of(p1, 1)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        let [swamp1, swamp2, swamp3] = game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(SWAMP)?;
        let [ambushers_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(
            game.life(p2),
            18,
            "the commander dealt 2 combat damage to P2"
        );
        game.play([p1
            .activate_ability(mountain.ability())
            .activate_ability(swamp1.ability())
            .activate_ability(swamp2.ability())
            .activate_ability(swamp3.ability())])?;
        game.tick();
        game.assert_legal_actions_agree()?;
        game.play([p1.cast(ambushers_in_hand).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "702.173a: a commander under your control dealt combat damage this turn, so freerunning is offered: {:?}",
            game.last_rejection()
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        Ok(())
    }

    #[test]
    fn casting_brotherhood_ambushers_for_its_freerunning_cost_after_your_commander_that_dealt_combat_damage_died()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.commanders([GRIZZLY_BEARS])
                .mana_pool(mana![1, G])
                .battlefield([MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
                .hand([BROTHERHOOD_AMBUSHERS, LIGHTNING_BOLT]),
            P2,
        ]);
        let [bears_in_command_zone] =
            game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(bears_in_command_zone).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.advance_to_next_turn_of(p1, 1)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [mountain1, mountain2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(MOUNTAIN)?;
        let [swamp1, swamp2, swamp3] = game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(SWAMP)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [ambushers_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(
            game.life(p2),
            18,
            "the commander dealt 2 combat damage to P2"
        );
        game.play([p1.activate_ability(mountain1.ability())])?;
        game.play([
            p1.cast(bolt).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(GRIZZLY_BEARS)?;
        if game.pending_choice().is_some() {
            game.play([p1.choose([])])?;
        }
        if let Some(actions::Choice::Pick(choice)) =
            game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
        {
            let fixed: Vec<bevy::prelude::Entity> =
                choice.fixed().expect("fixed graveyard order").iter().copied().collect();
            game.play([p1.arrange_graveyard([TestCard(fixed[0]), TestCard(fixed[1])])])?;
        }
        game.tick();
        assert!(
            game.moved(bears).to(GRAVEYARD).of(p1),
            "the commander has died since"
        );
        game.play([p1
            .activate_ability(mountain2.ability())
            .activate_ability(swamp1.ability())
            .activate_ability(swamp2.ability())
            .activate_ability(swamp3.ability())])?;
        game.tick();
        game.assert_legal_actions_agree()?;
        game.play([p1.cast(ambushers_in_hand).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "702.173a: the commander dealt combat damage this turn while under your control, so freerunning is offered: {:?}",
            game.last_rejection()
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        Ok(())
    }

    #[test]
    fn freerunning_is_refused_after_an_opponents_commander_dealt_combat_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                LEYLINE_OF_ANTICIPATION,
                MOUNTAIN,
                SWAMP,
                SWAMP,
                SWAMP,
                SWAMP,
            ])
            .hand([BROTHERHOOD_AMBUSHERS]),
            P2.commanders([GRIZZLY_BEARS]).battlefield([FOREST, FOREST]),
        ]);
        game.advance_to_next_turn_of(p2, 1)?;
        game.play([
            p1.pass_to(turns::Step::PrecombatMain),
            p2.pass_to(turns::Step::PrecombatMain),
        ])?;
        let [bears_in_command_zone] =
            game.player(p2).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest1, forest2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
        game.play([p2.activate_ability(forest1.ability()).activate_ability(forest2.ability())])?;
        game.play([
            p2.cast(bears_in_command_zone).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.advance_to_next_turn_of(p2, 2)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.declare_attackers([bears]),
            p2.pass_to(turns::Step::PostcombatMain),
            p1.pass_to(turns::Step::PostcombatMain),
        ])?;
        assert_eq!(
            game.life(p1),
            18,
            "the opponent's commander dealt 2 combat damage to P1"
        );
        let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        let [swamp1, swamp2, swamp3, swamp4] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(SWAMP)?;
        let [ambushers_in_hand] =
            game.player(p1).cards_in(HAND).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
        game.play([p2.pass_priority()])?;
        game.play([p1
            .activate_ability(mountain.ability())
            .activate_ability(swamp1.ability())
            .activate_ability(swamp2.ability())
            .activate_ability(swamp3.ability())
            .activate_ability(swamp4.ability())])?;
        game.tick();
        game.assert_legal_actions_agree()?;
        let not_offered = game.play([p1.cast(ambushers_in_hand).accept()]).unwrap_err();
        assert_eq!(
            not_offered.rejection(),
            Some(&actions::Rejected::NothingToChoose { player: p1.id }),
            "702.173a: an opponent's commander does not enable freerunning, so the 'you may pay' question is never asked"
        );
        Ok(())
    }

    #[test]
    fn another_player_pays_part_of_the_generic_cost_with_assist() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CHARGING_BINOX]).mana_pool(mana![6, G]),
            P2.battlefield([FOREST]),
        ]);
        let [binox] = game.player(p1).cards_in(HAND).exactly::<1>(CHARGING_BINOX)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;

        game.play([p1.cast(binox)])?;
        game.act(p1, actions::Action::Choose(vec![*p2]))?;
        game.play([p2.activate_ability(forest.ability())])?;
        game.play([TestPlayerActions::of(p2).choose_number(1)])?;

        assert!(game.stack().has(CHARGING_BINOX), "the spell is cast");
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert_eq!(game.mana_pool(p2), cards::ManaPool::EMPTY);
        assert!(game.is_tapped(forest));
        Ok(())
    }

    #[test]
    fn declining_an_assisting_player_casts_the_spell_at_full_price() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([CHARGING_BINOX]).mana_pool(mana![7, G]), P2]);
        let [binox] = game.player(p1).cards_in(HAND).exactly::<1>(CHARGING_BINOX)?;

        game.play([p1.cast(binox)])?;
        game.act(p1, actions::Action::Choose(vec![]))?;

        assert!(game.stack().has(CHARGING_BINOX), "the spell is cast");
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn casting_flowerfoot_swordmaster_with_offspring_paid_creates_a_one_one_copy() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([FLOWERFOOT_SWORDMASTER]).mana_pool(mana![2, W]), P2]);
        let [swordmaster] = game.player(p1).cards_in(HAND).exactly::<1>(FLOWERFOOT_SWORDMASTER)?;
        game.play([p1.cast(swordmaster).accept()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FLOWERFOOT_SWORDMASTER)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(FLOWERFOOT_SWORDMASTER)?;
        assert!(copies.iter().any(|copy| game.pt(*copy) == Some(crate::pt!(1, 1))));
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn multiple_instances_of_offspring_each_pay_separately() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GARY_PARENT]).mana_pool(mana![3, W]), P2]);
        let [parent] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_PARENT)?;
        game.play([p1.cast(parent).decline()])?;
        game.play([p1.accept()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_PARENT)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let copies = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GARY_PARENT)?;
        assert_eq!(
            copies.iter().filter(|copy| game.pt(**copy) == Some(crate::pt!(1, 1))).count(),
            1,
            "702.175b: only the second offspring instance was paid, so one 1/1 copy"
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_gary_burst_kicked_with_its_second_kicker_deals_four() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GARY_BURST]).mana_pool(mana![2, R]), P2]);
        let [burst] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_BURST)?;
        game.play([p1.cast(burst).decline()])?;
        game.play([p1.accept()])?;
        game.play([
            TestPlayerActions::of(p1).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 16, "702.33d: kicked with its second kicker");
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn casting_gary_lightkeeper_kicked_once_with_its_second_kicker_gains_two_life() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GARY_LIGHTKEEPER]).mana_pool(mana![5, W]), P2]);
        let [keeper] = game.player(p1).cards_in(HAND).exactly::<1>(GARY_LIGHTKEEPER)?;
        game.play([p1.cast(keeper).decline()])?;
        game.play([p1.accept()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARY_LIGHTKEEPER)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.life(p1),
            22,
            "702.33d: kicked once, with its second kicker"
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }
}
