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
use crate::effects;
use crate::events;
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
    let stack::PaymentChoice { colors, with } = kind;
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
                cost: None,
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
            (choice.id == datalog::Solver::DELVE_CARDS).then(|| stack::PaymentChoice {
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

fn paid_with_object(
    parts: &[stack::UnpaidCastCostPart],
    chosen: &[Entity],
    paid_with: terms::PaidWith,
) -> Option<Entity> {
    let mut segments = chosen.iter();
    for entry in parts {
        let count = usize::try_from(entry.part.count()).unwrap_or(usize::MAX);
        let segment: Vec<Entity> = segments.by_ref().take(count).copied().collect();
        if entry.cost == Some((paid_with.id, paid_with.instance)) {
            return segment.first().copied();
        }
    }
    None
}

fn cost_reduced_by_paid_with(
    spell: Entity,
    mana: cards::Mana,
    parts: &[stack::UnpaidCastCostPart],
    chosen: &[Entity],
    mods: &[effects::Modification],
    permanents: &Query<Option<&cards::EffectivePT>>,
    definitions: &Query<Option<&cards::CardDefinition>>,
) -> cards::Mana {
    let mut mana = mana;
    for modification in mods {
        let effects::Modification::Rule(rule) = modification else {
            continue;
        };
        let rules::Change::CostReduction { amount } = &rule.change else {
            continue;
        };
        let Some(paid_with) = amount.paid_with else {
            continue;
        };
        let Some(object) = paid_with_object(parts, chosen, paid_with.paid_with) else {
            bevy::log::trace!(
                target: "verdigris::601.2h",
                ?spell,
                ?paid_with,
                "no object was chosen for this cost, so its reduction is zero"
            );
            continue;
        };
        let reduction = match paid_with.kind {
            terms::PaidWithKind::Power => {
                let power = permanents
                    .get(object)
                    .map_or(0, |effective| {
                        effective.map_or(0, |effective| effective.power)
                    })
                    .max(0);
                cards::Mana {
                    generic: u32::try_from(power).unwrap_or(u32::MAX),
                    ..cards::Mana::default()
                }
            }
            terms::PaidWithKind::ManaValue => cards::Mana {
                generic: mana_cost_of(definitions, object).mana_value(),
                ..cards::Mana::default()
            },
            terms::PaidWithKind::ManaCost => mana_cost_of(definitions, object),
        };
        bevy::log::trace!(
            target: "verdigris::601.2h",
            ?spell,
            ?object,
            ?paid_with,
            ?reduction,
            "total cost reduced by the object paid with this cost"
        );
        mana = mana.reduced_by(reduction);
    }
    mana
}

fn mana_cost_of(
    definitions: &Query<Option<&cards::CardDefinition>>,
    object: Entity,
) -> cards::Mana {
    match definitions.get(object) {
        Ok(Some(definition)) => definition.cost,
        _ => cards::Mana::default(),
    }
}

fn take_the_chosen_cost_cards(
    mut answered: MessageReader<actions::Answered>,
    mut commands: Commands,
    datalog_answers: datalog::Answers,
    cards: AskedSpell<'_, '_>,
    extras: Query<(
        Option<&stack::UnpaidCastCostParts>,
        Option<&stack::CastWithAlternativeCost>,
        Option<&stack::CastWithAdditionalCosts>,
    )>,
    permanents: Query<Option<&cards::EffectivePT>>,
    sacrificed_definitions: Query<Option<&cards::CardDefinition>>,
) {
    for answered in answered.read() {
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
        let mods = datalog_answers.rules.mods(spell);
        mana = cost_reduced_by_paid_with(
            spell,
            mana,
            &parts,
            &chosen,
            &mods,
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
/// harmonize's own sentence (702.180a), written in its keyword as
/// `THIS.costs_less(paid_with(ID).power())` and applied here, before 601.2f locks the total
/// in, to the object chosen for that named cost only; another cost's tap part
/// (conspire, 702.78a) reduces nothing. Emerge's reduction (702.119a: generic mana equal to the
/// sacrificed creature's mana value) and offering's (702.48a/c: the sacrificed permanent's mana
/// cost, read through rule 118.7) are written the same way in their keywords
/// (`paid_with(ID).mana_value()`, `paid_with(ID).mana_cost()`) and applied here when the
/// sacrifice answer is taken, for the instance that was paid; a bargain sacrifice
/// (702.166a) reduces nothing. Known bug:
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
/// itself (`UnpaidCastCostPart.cost`, with its `origin`: `Alternative`, `Additional` or
/// `Base`) when the parts are flattened, and the record goes with an answered-empty part
/// when it is removed, so a later additional tap part cannot slide into the removed part's
/// place and reduce by its power.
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
/// A cast's hybrid symbols are announced here, at payment, as the Phyrexian announcement is
/// (`r119_4`): 601.2b orders the announcement (“the player announces the nonhybrid equivalent cost
/// they intend to pay”) before the total is locked in (601.2f), and taking it here means convoke
/// and delve picks (601.2f) have already removed the symbols they pay, so only the symbols the
/// pool must pay are announced. One question per symbol (`ManaPool::hybrid_color_question`,
/// shared with the resolution payment in `r608_2`): only when both colours leave the remaining
/// cost payable, where payable is the Phyrexian announcement's test — the pool can pay the whole
/// remaining cost, or the caster has a mana source (the announcement precedes the 601.2g mana
/// window). With one possible colour the silent recolouring in that shared question fixes the
/// cost and no question is asked; the pool still assigns any symbol this announcement did not
/// reach. An activated ability's hybrid activation cost is announced here the same way
/// (602.2b: “The remainder of the process for activating an ability is identical to the
/// process for casting a spell listed in rules 601.2b–i.”): the ability object carries
/// `CastingStage::AwaitingPayment` from `r602_2_activate_ability` until its cost is paid —
/// its tap-others, return-to-hand and materials answers leave it at `AwaitingPayment`
/// instead of clearing the stage — so this announcement, the 601.2g mana window and
/// `Did<Activate>` at payment all treat it as the spell process treats a spell; only
/// becoming cast (601.2i) does not, because it reads `AbilityOnStack`. Special actions
/// that pay a mana cost synchronously without putting an object with `UnpaidCost` on the
/// stack (foretell, plot, companion and suspend in `r116_*`, and turning a face-down
/// permanent face up in `r116_2b`) are not announced here and pay from the pool as
/// before; no card in the testing pool has a hybrid cost for any of them (foretell is
/// {2} and companion {3} by their keyword definitions, and no testing card writes a
/// hybrid plot, suspend or turn-up cost), so no payer hangs and none loses a question.
/// {2/B} and the colorless
/// hybrids are not modelled at all (`logic::Mana::with_hybrid`).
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
        take_the_hybrid_announcement,
        ask_for_hybrid_colours,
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

type HybridAnnouncedSpell<'w, 's> = Query<
    'w,
    's,
    (
        &'static stack::UnpaidCost,
        Option<&'static stack::CastingStage>,
        Option<&'static stack::AwaitingHybridColor>,
    ),
>;

fn take_the_hybrid_announcement(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    spells: HybridAnnouncedSpell<'_, '_>,
) {
    for answered in answers.read() {
        let actions::Choice::Modes(choice) = &answered.choice else {
            continue;
        };
        let actions::Action::ChooseModes(modes) = &answered.answer else {
            continue;
        };
        let spell = choice.source;
        let Ok((unpaid, stage, awaiting)) = spells.get(spell) else {
            continue;
        };
        if stage != Some(&stack::CastingStage::AwaitingHybridChoice) {
            continue;
        }
        let Some(awaiting) = awaiting else {
            continue;
        };
        let Some(mode) = modes.first().copied() else {
            continue;
        };
        let Some((first, second)) = vocabulary::logic::hybrid_pair(**awaiting) else {
            continue;
        };
        let color = if mode == 0 { first } else { second };
        let mana = unpaid.mana.paying_one_hybrid_with(**awaiting, color);
        bevy::log::trace!(
            target: "verdigris::601.2b",
            ?spell,
            slot = **awaiting,
            ?color,
            "601.2b: the caster announced which colour pays this hybrid symbol"
        );
        commands
            .entity(spell)
            .insert((
                stack::UnpaidCost {
                    mana,
                    ..unpaid.clone()
                },
                stack::CastingStage::AwaitingPayment,
            ))
            .remove::<stack::AwaitingHybridColor>();
    }
}

fn ask_for_hybrid_colours(
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    cards: PayingObject<'_, '_>,
    pools: Query<'_, '_, &'static cards::ManaPool>,
    phyrexian_announced: Query<'_, '_, (), bevy::prelude::With<stack::PhyrexianLifeAnnounced>>,
    answers: rules::Rules<'_, '_>,
) {
    for (
        object,
        unpaid,
        controller,
        _owner,
        definition,
        _ability,
        _cast_from,
        _paid_parts,
        _payment_choices,
        _has_token,
        stage,
        _tap_others,
        _outcome,
        _returned,
        assist_resolved,
    ) in cards.iter()
    {
        if stage != Some(&stack::CastingStage::AwaitingPayment)
            || phyrexian_announced.get(object).is_ok()
            || assist_payment_pending(definition, unpaid.mana.generic, assist_resolved)
        {
            continue;
        }
        let Ok(pool) = pools.get(***controller) else {
            continue;
        };
        let has_mana_source = answers.has_mana_source(**controller);
        let Some(choice) = pool.hybrid_color_question(unpaid.mana, has_mana_source) else {
            continue;
        };
        bevy::log::trace!(
            target: "verdigris::601.2b",
            ?object,
            slot = choice.slot,
            has_mana_source,
            "601.2b: both colours leave the cost payable, so the caster announces which colour pays this hybrid symbol"
        );
        asks.write(actions::Ask(actions::Choice::Modes(actions::ModeChoice {
            player: **controller,
            source: object,
            legal: [0, 1].into_iter().collect(),
            total: 2,
            count: actions::Count::exactly(1),
        })));
        commands.entity(object).insert((
            stack::UnpaidCost {
                mana: choice.cost,
                ..unpaid.clone()
            },
            stack::AwaitingHybridColor(choice.slot),
            stack::CastingStage::AwaitingHybridChoice,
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
                    | stack::CastingStage::AwaitingHybridChoice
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
        && definition.is_some_and(|definition| definition.may_pay_generic_by().is_some())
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
                    from: outcome.from,
                    payment: outcome.payment.clone(),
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
    use super::paid_with_object;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::stack;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD};
    use vocabulary::terms;

    #[test]
    fn pays_the_cost_and_casts_the_spell() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt).targeting(p2)])?;
        assert!(game.last_rejection().is_none());
        game.expect([P1.empty_hand().mana_pool(mana![])])?;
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
        game.expect([P1.hand([LIGHTNING_BOLT])])?;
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
    fn paid_with_reads_only_the_named_costs_chosen_object() {
        let entry = |part, origin, cost| stack::UnpaidCastCostPart { part, origin, cost };
        let harmonize_id = terms::KeywordId("702.180a/harmonize");
        let offering_id = terms::KeywordId("702.48a/offering");
        let harmonize = entry(
            terms::CostPart::tap_up_to(1, vocabulary::card_text::creature()),
            stack::CastCostOrigin::Alternative,
            Some((harmonize_id, 0)),
        );
        let bears = bevy::prelude::Entity::from_bits(1);
        let creature_a = bevy::prelude::Entity::from_bits(2);
        let creature_b = bevy::prelude::Entity::from_bits(3);
        assert_eq!(
            paid_with_object(
                std::slice::from_ref(&harmonize),
                &[bears],
                terms::PaidWith {
                    id: harmonize_id,
                    instance: 0
                },
            ),
            Some(bears),
            "702.180a: harmonize's tapped creature is the object paid with"
        );
        assert_eq!(
            paid_with_object(
                &[entry(
                    terms::CostPart::tap_exactly(2, vocabulary::card_text::creature()),
                    stack::CastCostOrigin::Additional,
                    Some((terms::KeywordId("702.78a/conspire"), 0)),
                )],
                &[creature_a, creature_b],
                terms::PaidWith {
                    id: harmonize_id,
                    instance: 0
                },
            ),
            None,
            "702.78a: another cost's tap part is not harmonize's paid-with object"
        );
        assert_eq!(
            paid_with_object(
                &[
                    harmonize,
                    entry(
                        terms::CostPart::tap_exactly(2, vocabulary::card_text::creature()),
                        stack::CastCostOrigin::Additional,
                        Some((terms::KeywordId("702.78a/conspire"), 0)),
                    )
                ],
                &[bears, creature_a, creature_b],
                terms::PaidWith {
                    id: harmonize_id,
                    instance: 0
                },
            ),
            Some(bears)
        );
        let offering = |instance| {
            entry(
                terms::CostPart::tap_exactly(1, vocabulary::card_text::permanent()),
                stack::CastCostOrigin::Additional,
                Some((offering_id, instance)),
            )
        };
        assert_eq!(
            paid_with_object(
                &[offering(0), offering(1)],
                &[creature_a, creature_b],
                terms::PaidWith {
                    id: offering_id,
                    instance: 1
                },
            ),
            Some(creature_b),
            "702.48a: the second offering instance reads its own sacrificed permanent"
        );
    }

    #[test]
    fn activating_parapet_watchers_announces_the_colour_paying_its_hybrid_cost() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([PARAPET_WATCHERS]).mana_pool(mana![W, U]),
            P2,
        ]);
        let [watchers] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PARAPET_WATCHERS)?;
        game.play([p1.activate_ability(watchers.activated_ability())])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "602.2b: Parapet Watchers' ability can be activated with either colour in the pool"
        );
        let mut announced = false;
        for _ in 0..20 {
            if matches!(game.pending_choice(), Some(actions::Choice::Modes(_))) {
                announced = true;
                break;
            }
            game.tick();
        }
        assert!(
            announced,
            "602.2b: activating an ability follows 601.2b, so the player announces the nonhybrid equivalent cost they intend to pay for {{W/U}}"
        );
        game.play([TestPlayerActions::of(p1).choose_modes(&[0])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(
            game.pt(watchers),
            Some(crate::pt!(2, 3)),
            "602.2: Parapet Watchers gets +0/+1 from its ability once the announced colour pays"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![U],
            "601.2b: mode 0 pays the {{W/U}} with white, so the blue mana is left over"
        );
        Ok(())
    }

    #[test]
    fn activating_parapet_watchers_with_only_white_in_the_pool_asks_nothing() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([PARAPET_WATCHERS]).mana_pool(mana![W]), P2]);
        let [watchers] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(PARAPET_WATCHERS)?;
        game.play([p1.activate_ability(watchers.activated_ability())])?;
        assert_eq!(
            game.last_rejection(),
            None,
            "602.2b: Parapet Watchers' ability can be activated with white mana in the pool"
        );
        for _ in 0..20 {
            assert!(
                !matches!(game.pending_choice(), Some(actions::Choice::Modes(_))),
                "602.2b/601.2b: with only white payable, the {{W/U}} is silently recoloured and no colour is announced"
            );
            game.tick();
        }
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert_eq!(
            game.pt(watchers),
            Some(crate::pt!(2, 3)),
            "602.2: Parapet Watchers gets +0/+1 from its ability once the white mana pays"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "107.4e: the only white mana pays the {{W/U}}"
        );
        Ok(())
    }
}
