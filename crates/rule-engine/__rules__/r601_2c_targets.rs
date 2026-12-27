use std::collections::BTreeSet;

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query, ResMut, With};

use crate::Did;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::turns;
use crate::zones;
use crate::{EXILE, GRAVEYARD, HAND, MAY, SPLICE, STACK, TARGET};
use vocabulary::terms;

const fn with_announced_x(mana: cards::Mana, chosen_x: Option<u32>) -> cards::Mana {
    let mut mana = mana;
    if let Some(x) = chosen_x {
        mana.generic = mana.generic.saturating_add(x.saturating_mul(mana.variable));
    }
    mana
}

fn cast_costs(
    considered: &cards::CardDefinition,
    alternative: Option<&stack::CastWithAlternativeCost>,
    additional: Option<&stack::CastWithAdditionalCosts>,
    chosen_x: Option<u32>,
) -> (cards::Mana, Vec<stack::UnpaidCastCostPart>) {
    let base_mana = with_announced_x(
        alternative.map_or(considered.cost, |alternative| alternative.pay.mana),
        chosen_x,
    );
    let mana = additional.map_or(base_mana, |additional| {
        base_mana.increased_by(additional.mana)
    });
    let mut parts: Vec<stack::UnpaidCastCostPart> = alternative.map_or_else(Vec::new, |alt| {
        unpaid_cast_cost_parts(&alt.pay.parts, stack::CastCostOrigin::Alternative)
    });
    if let Some(additional) = additional {
        parts.extend(unpaid_cast_cost_parts(
            &additional.parts,
            stack::CastCostOrigin::Additional,
        ));
    }
    (mana, parts)
}

fn unpaid_cast_cost_parts(
    parts: &[terms::CostPart],
    origin: stack::CastCostOrigin,
) -> Vec<stack::UnpaidCastCostPart> {
    parts.iter().cloned().map(|part| stack::UnpaidCastCostPart { part, origin }).collect()
}

fn alternative_cast_costs(
    answers: &datalog::Answers,
    _definition: &cards::CardDefinition,
    spell: Entity,
    controller: players::PlayerId,
    origin: Option<Entity>,
    hand: Option<Entity>,
    graveyard: Option<Entity>,
    exile: Option<Entity>,
) -> Vec<terms::ActionCost> {
    let zone = if origin.is_some() && origin == hand {
        Some(terms::ZoneName::Hand)
    } else if origin.is_some() && origin == graveyard {
        Some(terms::ZoneName::Graveyard)
    } else if origin.is_some() && origin == exile {
        Some(terms::ZoneName::Exile)
    } else {
        None
    };
    zone.map_or_else(Vec::new, |zone| {
        answers
            .rules
            .alternative_cast_costs(spell, zone)
            .into_iter()
            .filter(|alternative| {
                alternative.condition.as_ref().is_none_or(|condition| {
                    answers.rules.eval(
                        condition,
                        &events::Cast {
                            spell,
                            caster: controller,
                        },
                        Some(spell),
                    )
                })
            })
            .collect()
    })
}

fn return_to_before_the_cast(
    commands: &mut Commands,
    rejected: &mut MessageWriter<actions::Rejected>,
    outcome: Option<&stack::CastDuringResolutionOutcome>,
    lookups: &stack::CastLookup<'_, '_>,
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
    let destination = lookups.cast_from.get(spell).ok().map(|zone| **zone).or_else(|| {
        bevy::log::warn!(
            target: "verdigris::732.1",
            ?spell,
            "missing CastFromZone on illegally cast spell; falling back to hand"
        );
        zones.find(HAND, Some(*owner))
    });
    if let Some(destination) = destination {
        let printed = lookups
            .spliced
            .get(spell)
            .map_or_else(|_| definition.clone(), |mark| mark.printed.clone());
        let moved = zones::move_object(
            commands,
            spell,
            printed,
            owner,
            has_token.then_some(cards::Token),
            destination,
        );
        rejected.write(rejection(moved));
    } else {
        rejected.write(rejection(spell));
    }
}

fn return_no_legal_targets(
    commands: &mut Commands,
    rejected: &mut MessageWriter<actions::Rejected>,
    outcome: Option<&stack::CastDuringResolutionOutcome>,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup,
    spell: Entity,
    definition: &cards::CardDefinition,
    owner: cards::Owner,
    has_token: bool,
) {
    return_to_before_the_cast(
        commands,
        rejected,
        outcome,
        lookups,
        zones,
        spell,
        definition,
        owner,
        has_token,
        |spell| actions::Rejected::NoLegalTargets { spell },
    );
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
        Option<&'static stack::CastDuringResolutionOutcome>,
        Option<&'static stack::CastWithAlternativeCost>,
        Option<&'static stack::CastingStage>,
        Option<&'static stack::ChosenModes>,
        Option<&'static stack::ChosenX>,
    ),
>;

fn next_chosen_mode_target(
    answers: &datalog::Answers,
    considered: &cards::CardDefinition,
    form: terms::CastForm,
    chosen: Option<&stack::ChosenModes>,
    spell: Entity,
    controller: players::PlayerId,
    paid_alternative: stack::PaidAlternative,
    paid_additional: stack::PaidAdditional<'_>,
) -> Option<effects::Target> {
    let modes = considered.spell_ability().and_then(|effect| effect.modes());
    match (modes, chosen) {
        (Some(modes), Some(chosen)) => {
            chosen.entries.iter().filter(|entry| entry.target.is_none()).find_map(|entry| {
                modes.modes.get(entry.mode).and_then(|mode| mode.target.clone()).filter(|target| {
                    answers.rules.target_required(
                        target,
                        spell,
                        controller,
                        paid_alternative,
                        paid_additional,
                    )
                })
            })
        }
        (Some(_), None) => None,
        _ if chained_targets(answers, form, spell, considered) => {
            spell_requirements(answers, form, spell, considered)
                .into_iter()
                .next()
                .or_else(|| spell_target(considered, form))
        }
        _ => spell_target(considered, form),
    }
}

fn chained_targets(
    answers: &datalog::Answers,
    form: terms::CastForm,
    spell: Entity,
    considered: &cards::CardDefinition,
) -> bool {
    form == terms::CastForm::Fused
        || answers
            .rules
            .entities
            .get(spell)
            .is_ok_and(|found| found.get::<stack::SplicedCards>().is_some())
        || targets_beyond_head(answers, form, spell, considered)
}

fn spell_chain(
    answers: &datalog::Answers,
    form: terms::CastForm,
    spell: Entity,
    considered: &cards::CardDefinition,
) -> Option<vocabulary::logic::Effect> {
    let spliced = answers
        .rules
        .entities
        .get(spell)
        .is_ok_and(|found| found.get::<stack::SplicedCards>().is_some());
    if form == terms::CastForm::Fused && !spliced {
        considered.spell_ability().cloned()
    } else {
        answers.rules.characteristics(spell, false).spell_ability
    }
}

fn spell_requirements(
    answers: &datalog::Answers,
    form: terms::CastForm,
    spell: Entity,
    considered: &cards::CardDefinition,
) -> Vec<effects::Target> {
    let spliced = answers
        .rules
        .entities
        .get(spell)
        .is_ok_and(|found| found.get::<stack::SplicedCards>().is_some());
    let chain = spell_chain(answers, form, spell, considered);
    let Some(effect) = chain else {
        return Vec::new();
    };
    let requirements = terms::fused_target_requirements(&effect);
    if form == terms::CastForm::Fused || spliced {
        requirements
    } else {
        distinct_requirements(&requirements)
    }
}

fn distinct_requirements(requirements: &[effects::Target]) -> Vec<effects::Target> {
    let mut distinct: Vec<effects::Target> = Vec::new();
    for requirement in requirements {
        if !distinct.contains(requirement) {
            distinct.push(requirement.clone());
        }
    }
    distinct
}

fn targets_beyond_head(
    answers: &datalog::Answers,
    form: terms::CastForm,
    spell: Entity,
    considered: &cards::CardDefinition,
) -> bool {
    let Some(effect) = spell_chain(answers, form, spell, considered) else {
        return false;
    };
    let head = usize::from(effect.target.is_some());
    distinct_requirements(&terms::fused_target_requirements(&effect)).len() > head
}

fn fused_requirements(considered: &cards::CardDefinition) -> Vec<effects::Target> {
    considered.spell_ability().map_or_else(Vec::new, terms::fused_target_requirements)
}

fn next_fused_requirement(
    requirements: &[effects::Target],
    assigned: usize,
) -> Option<effects::Target> {
    let mut span_end = 0usize;
    for requirement in requirements {
        span_end =
            span_end.saturating_add(usize::try_from(requirement.count).unwrap_or(usize::MAX));
        if assigned < span_end {
            return Some(requirement.clone());
        }
    }
    None
}

fn fused_half_without_a_legal_target(
    answers: &datalog::Answers,
    failures: &mut datalog::TranslationFailures,
    considered: &cards::CardDefinition,
    form: terms::CastForm,
    spell: Entity,
    controller: players::PlayerId,
    paid_alternative: stack::PaidAlternative,
    paid_additional: stack::PaidAdditional<'_>,
) -> bool {
    chained_targets(answers, form, spell, considered)
        && !datalog::Solver::fused_targets_legal(
            answers,
            spell,
            controller,
            considered,
            paid_alternative,
            paid_additional,
            failures,
        )
}

fn ask_first_target_or_refuse(
    commands: &mut Commands,
    rejected: &mut MessageWriter<actions::Rejected>,
    asks: &mut MessageWriter<actions::Ask>,
    answers: &datalog::Answers,
    failures: &mut datalog::TranslationFailures,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup,
    ask: &stack::FirstTargetAsk<'_>,
) {
    let considered = ask.form.considered_definition(ask.definition);
    let choice = target_choice(ask.spell, ask.controller, ask.target);
    let has_legal = has_a_legal_target(answers, failures, &choice);
    let fused_refused = fused_half_without_a_legal_target(
        answers,
        failures,
        &considered,
        ask.form,
        ask.spell,
        ask.controller,
        ask.paid_alternative,
        ask.paid_additional,
    );
    if (!has_legal && ask.target.min > 0) || fused_refused {
        return_no_legal_targets(
            commands,
            rejected,
            ask.outcome,
            lookups,
            zones,
            ask.spell,
            ask.definition,
            ask.owner,
            ask.has_token,
        );
        return;
    }
    asks.write(actions::Ask(actions::Choice::Pick(choice)));
    commands.entity(ask.spell).insert(stack::CastingStage::AwaitingTargets);
}

fn pending_mode_entry(
    answers: &datalog::Answers,
    considered: &cards::CardDefinition,
    chosen: &stack::ChosenModes,
    spell: Entity,
    controller: players::PlayerId,
) -> Option<usize> {
    let modes = considered.spell_ability().and_then(|effect| effect.modes())?;
    chosen.entries.iter().position(|entry| {
        entry.target.is_none()
            && modes.modes.get(entry.mode).is_some_and(|mode| {
                mode.target.as_ref().is_some_and(|target| {
                    answers.rules.target_required(
                        target,
                        spell,
                        controller,
                        stack::PaidAlternative::InWorld,
                        stack::PaidAdditional::InWorld,
                    )
                })
            })
    })
}

fn record_mode_target(
    answers: &datalog::Answers,
    considered: &cards::CardDefinition,
    chosen: Option<&stack::ChosenModes>,
    spell: Entity,
    controller: players::PlayerId,
    target: Entity,
) -> (Option<stack::ChosenModes>, Option<effects::Target>) {
    let updated = chosen.map(|modes| {
        let mut modes = modes.clone();
        if let Some(entry) = pending_mode_entry(answers, considered, &modes, spell, controller)
            .and_then(|index| modes.entries.get_mut(index))
        {
            entry.target = Some(target);
        }
        modes
    });
    let next = updated.as_ref().and_then(|modes| {
        next_chosen_mode_target(
            answers,
            considered,
            terms::CastForm::Normal,
            Some(modes),
            spell,
            controller,
            stack::PaidAlternative::InWorld,
            stack::PaidAdditional::InWorld,
        )
    });
    (updated, next)
}

/// 601.2c The player announces their choice of an appropriate object or player for each target the
/// spell requires. A spell may require some targets only if an alternative or additional cost (such
/// as a kicker cost) or a particular mode was chosen for it; otherwise, the spell is cast as though
/// it did not require those targets. Similarly, a spell may require alternative targets only if an
/// alternative or additional cost was chosen for it. If the spell has a variable number of targets,
/// the player announces how many targets they will choose before they announce those targets. In
/// some cases, the number of targets will be defined by the spell’s text. Once the number of
/// targets the spell has is determined, that number doesn’t change, even if the information used to
/// determine the number of targets does. The same target can’t be chosen multiple times for any one
/// instance of the word “target” on the spell. However, if the spell uses the word “target” in
/// multiple places, the same object or player can be chosen once for each instance of the word
/// “target” (as long as it fits the targeting criteria). If any effects say that an object or
/// player must be chosen as a target, the player chooses targets so that they obey the maximum
/// possible number of such effects without violating any rules or effects that say that an object
/// or player can’t be chosen as a target. The chosen objects and/or players each become a target of
/// that spell. (Any abilities that trigger when those objects and/or players become the target of a
/// spell trigger at this point; they’ll wait to be put on the stack until the spell has finished
/// being cast.)
///
/// # Notes
///
/// Activated abilities choose no targets through a separate path yet; when one exists it must write
/// the same `Did<events::BecomeTarget>` event as the spell and triggered-ability target choices.
///
/// The variable announcement of 601.2b is asked here too, with the mode choice (the same
/// recorded ordering difference as the mode and additional-cost announcements): “If the
/// spell has a variable cost that will be paid as it’s being cast (such as an {X} in its
/// mana cost; see rule 107.3), the player announces the value of that variable.” The
/// announced value folds into the generic part of the base mana cost in `cast_costs` and
/// `continue_casting` (107.4b: “variable symbols (such as {X}) represent generic mana in
/// costs”), each variable symbol taking the same announced value, and is recorded as
/// `stack::ChosenX` for 107.3m. The announcement (601.2b) precedes the chance to activate
/// mana abilities (601.2g: “If the total cost includes a mana payment, the player then has a
/// chance to activate mana abilities”), so the Number choice is not bounded by the pool alone:
/// its maximum is the pool total plus one mana per untapped permanent the caster controls
/// that could activate a tap-cost mana ability at 601.2g (a land, 305.6, or a tap mana
/// ability, 605.3a), the candidates `has_mana_source` asks about. A Number choice needs a
/// finite maximum (its choices are enumerated), and one mana per source is every mana
/// ability's amount in the pool today; a source that could produce more, or repeatedly
/// without tapping, would need its amount counted instead. An announced X the caster then
/// cannot pay returns the cast at 601.2h (732.1), as a kicker or mode announcement the pool
/// cannot cover already does. With no mana in the pool and no untapped source, X is 0
/// without asking. A spell cast for an alternative cost announces no variable
/// (its mana cost is replaced), and a spell cast during resolution or an activated ability
/// with {X} announces none either: no card in the pool reaches those (grep `cost!\[X` over
/// the fixtures: Endless One and Jacked Rabbit, both cast from hand for their mana cost).
///
/// A non-mana part of an alternative/additional cast cost (601.2f, e.g. escape's "Exile eight
/// other cards", 702.138a) is recorded here (`UnpaidCastCostParts`, flattened in part order),
/// with the targets at 601.2c and before 601.2f locks the total cost in; whether the part can be
/// paid, and returning an illegal spell to the moment before it was proposed (732.1), is
/// 601.2e, and choosing and paying the cards is 601.2h. An alternative cost whose condition does
/// not hold now is not available; the spell is cast for its mana cost only when a rule or effect
/// allows a normal cast from its zone (601.3: “A player can begin to cast a spell only if a rule
/// or effect allows that player to cast it and no rule or effect prohibits that player from
/// casting it.”), whose permission is independent of any alternative cost. A conditional
/// alternative cost whose condition holds now (spectacle: “you may pay”, 702.137a) is put to
/// the caster as the shared yes/no pick (`MAY`) before targets are asked; declining it casts
/// for the mana cost whenever `normal_zone_permission` admits the cast from its zone —
/// announcing no intention to pay the alternative cost leaves the mana cost (601.2b: “the
/// player announces their intentions to pay any or all of those costs”; 601.2f: “The total cost
/// is the mana cost or alternative cost (as determined in rule 601.2b), plus all additional
/// costs and cost increases, and minus all cost reductions”). Declining every alternative cost
/// offered from a zone no plain permission admits aborts the cast (`Rejected::CannotCast`,
/// returned to before the cast): the only permission to cast from that zone was the
/// alternative-cost ability itself, which allows casting “rather than paying its mana cost”
/// (702.187b, 702.34a), so declining it leaves no permission (601.3). A `Normal` cast from a
/// zone where only an alternative cost allows casting never reaches here: `r601_2a` refuses it
/// in the announced form (601.3e). An unconditional alternative cost usable from hand
/// (702.74a/702.109a/702.152a) is put the same way.
/// A spell cast in an announced `Alternative` form carries that cost as
/// `stack::CastWithAlternativeCost`, recorded in `r601_2a` (601.2b: “the player announces
/// their intentions to pay any or all of those costs”); this system then takes exactly
/// that cost — no `MAY` re-ask, no other alternative cost, and no fall back to the mana
/// cost — and the usual insufficient-payment and no-legal-target returns below apply to
/// it (732.1) rather than casting the card another way. The MAY question described here is
/// the `CastForm::Normal` path only. The spell's targets,
/// base mana cost and additional costs are read from the announced form's
/// `CastForm::considered_definition` (601.3e), the form derived from that same marker:
/// `Alternative(id)` when a `CastWithAlternativeCost` stands on the spell, `Normal`
/// otherwise. Both forms existing today consider the printed card, and an alternative
/// cost still supplies the mana to pay (118.9c: “An alternative cost doesn’t change a
/// spell’s mana cost, only what its controller has to pay to cast it”), so these reads
/// change no behaviour until a form whose considered definition differs exists.
/// Several available
/// costs from one zone (118.9a) cannot be inferred, so they are put one at a
/// time in printed order (declining one offers the next, recomputed from the definition):
/// accepting one applies only that cost, declining every one follows the rule above for its
/// origin zone. No test card has two alternative costs usable from the same zone at the same
/// time yet, so that sequential offer has no `MockGame` test card yet.
/// Additional costs are announced the same way (601.2b: “the player announces their intentions
/// to pay any or all of those costs”): each is put to the caster as a `MAY` pick before targets
/// are asked, a repeatable one (multikicker, 702.33c; squad, 702.157a) is asked again after
/// each payment until declined, and accepted mana and parts are added to the spell's total
/// (601.2f) and paid marker (`stack::CastWithAdditionalCosts`, 702.33d). An additional cost
/// tied to a zone (`ActionCost::from`, retrace 702.81a and jump-start 702.133a from the
/// graveyard) is offered only when the spell is cast from that zone, and declining it on such
/// a cast that paid no alternative cost returns the cast (`CannotCast`, 601.3): the permission
/// to cast from that zone was the ability that grants the cost. Declining offering
/// (702.48a) at a moment sorcery timing forbids returns the cast (`CannotCast`, 601.2e/732.1):
/// its instant-speed permission applies only “[i]f you chose to pay the additional cost”.
/// The return is skipped in a sorcery window (main phase, active player, no other stack
/// object), for an instant, or when another timing waiver already permits the cast. A target
/// written `only_if` a condition (702.113b's awaken land, 702.33g's kicked target)
/// is asked only when the condition holds at 601.2c
/// (`Rules::target_required`); otherwise the spell is cast as though it
/// did not require that target and goes straight to payment. `requirement_holds` reads such a
/// paid condition by stripping its `Of(..)` subject and checking the bare paid condition at
/// the spell: it assumes the subject is the spell itself (`Paid…of(THIS)`, as every existing
/// paid `only_if` target has). A paid condition on a non-spell subject would be silently
/// reinterpreted as the spell's own payment; no card has one today, and one landing must
/// rework those arms rather than rely on them.
///
/// The legal-actions listing sees no colour for a spell on the stack (its colour facts
/// come only from last-known information or `EffectiveColors`), so a black spell whose
/// only target has protection from black (702.16b: “A permanent or player with protection
/// can’t be targeted by spells with the stated quality”) is listed as castable and is
/// refused only when the target is chosen, although 601.2c asks for “an appropriate
/// object or player for each target the spell requires”. Reading a stack spell's colours
/// from `Rules::characteristics` (as its card types already are) is the fix.
///
/// Modal triggered and activated abilities are not in this job: 700.2b says “The controller of
/// a modal triggered ability chooses the mode(s) as part of putting that ability on the
/// stack", but no mode is asked for an ability here, and a modal ability's effect finds no
/// `ChosenModes` on resolution and so performs nothing. Entwine (702.42a: "You may choose all modes
/// of this spell instead of just the number specified. If you do, you pay an additional [cost].”)
/// is modelled as an additional cost whose `when` is `ToChooseAllModes`: choosing all modes is the
/// announcement, so no `MAY` is asked for it; when every mode is chosen (and the printed count
/// allowed fewer), its mana and parts join the paid marker before any alternative cost is put and
/// before any announced additional cost (kicker, 702.33a) is put (the alternative answer then
/// merges announced costs into the same marker instead of replacing it),
/// so 601.2f locks the total in with the usual increases and reductions and 608.2b drops only
/// the modes whose targets became illegal. All modes are offered whenever every mode is legal
/// (700.2a), whatever the pool holds, as kicker is always offered: the announcement (601.2b)
/// precedes the chance to activate mana abilities (601.2g), and a total that cannot be paid
/// returns the whole cast at payment (601.2h, 732.1). Escalate (702.120a: “For each mode
/// you choose beyond the first as you cast this spell, you pay an additional [cost].”) is
/// charged in the same place (`charged_mode_costs`), once per mode beyond the first:
/// choosing more modes is itself the announcement, so no `MAY` is asked for it either, and
/// its mana and non-mana parts repeat per payment in the same marker. A mode with a cost
/// listed before its effect (700.2h: “Some modal spells have
/// one or more modes with a cost listed before the effect of that mode”) is charged in the same
/// place, from `Modes::mode_costs` at the chosen mode's own index, once per chosen mode:
/// choosing the mode is itself the announcement, so no `MAY` is asked for it either, and spree
/// (702.172a: “Choose one or more modes. As an additional cost to cast this spell, pay the costs
/// associated with those modes.”) is that cost with the printed count `one or more`, while
/// tiered (702.183a: “Choose one. As an additional cost to cast this spell, pay the cost
/// associated with that mode”) is that cost with the printed count `one`. Each
/// chosen mode's target is asked in turn, in the order the modes are written
/// (700.2c above; the mode answer is sorted before it is stored): a mode that needs no target,
/// or none that is required now, is skipped, and the same object may be chosen for several
/// modes (700.2d: “If that mode requires a target, the same player or object may be chosen as
/// the target for each of those modes, or different targets may be chosen.”). One target is
/// stored per mode entry, as today only the first picked target of a mode is kept
/// (`ChosenTarget` holds the most recently chosen one for the readers that still read the
/// single component; resolution follows each entry's own target). A fused split spell
/// (702.102) asks a target for each half that has one, in the halves’ order, each against
/// its own half’s restriction: the first ask reads the left half’s requirement, each
/// answer is appended to `ChosenTargets`, and the next half’s requirement is asked until
/// every half’s `count` is met (see `next_fused_requirement`); only then does payment begin.
/// A target requirement on an instruction after the head (a keyword's contributed spell
/// ability, appended after the card's own instructions: awaken's land, 702.113a) is asked
/// the same way, one requirement at a time down the chain; a fused cast reads its
/// considered definition for them, any other cast (a spliced one included, 702.47c)
/// reads the spell's characteristics, which carry the keyword's instructions — the
/// printed definition does not have them yet.
/// Before the first ask, every half’s required target must have a legal candidate
/// (`fused_half_without_a_legal_target`): a fused spell with no legal target for a
/// later half is refused with `NoLegalTargets` and never asks the earlier halves.
/// Outside modes every picked
/// target is kept in `ChosenTargets`, and “up to” targets (`Target.min` 0) accept zero
/// choices; a modal “up to” target still needs an asked-marker on its mode entry. A later mode's
/// target is asked without re-checking that a legal target exists: the mode was legal when chosen
/// (700.2a), and nothing changes the game between the asks of one cast, so its choice opens
/// with the same candidates. Checking several chosen
/// modes' targets for legality on resolution, and dropping only the illegal ones, is in
/// `r608_2b`'s notes.
///
/// Known bug: a spell already on the stack is listed among the Play/Cast candidates, and
/// trying its Illegal cast starts a new cast of that spell object instead of rejecting it
/// without changing state, although 601.2a says a spell is cast by moving a card “from
/// where it is to the stack” and “The spell remains on the stack until it resolves, it’s
/// countered, or a rule or effect moves it elsewhere.” The ignored tests
/// `red_elemental_blast_listing_agrees_while_a_blue_spell_is_on_the_stack` and
/// `gainsay_listing_agrees_while_a_blue_spell_is_on_the_stack` record it.
///
/// Known bug: a spell with two different targets and a choice-asking cost never asks its
/// second target. After the first target, `take_the_chosen_targets` goes to the cost choice
/// and skips `ask_next_target`, so the spell is cast without that target. That misses
/// 601.2c's “for each target the spell requires” and, for a gift-only target, 702.174m's
/// “the spell’s controller chooses those targets only if the gift was promised”. The ignored
/// test `gift_spell_with_a_gift_only_second_target_asks_both_targets` records it. Fix: ask
/// the next target before the cost choice.
///
/// Known bug: two instances of the word “target” with the same filter in one spell are asked
/// once, because `distinct_requirements` deduplicates equal requirements. That misses
/// 115.3's “the same object or player can be chosen once for each instance of the word
/// “target””. The ignored test
/// `spell_with_the_same_target_word_twice_asks_a_target_for_each_instance` records it. Fix:
/// give each printed “target” its own identity.
///
/// Known bug: with two instances of retrace, accepting the first and declining the second
/// returns the cast (`CannotCast`), because `additional_decline_returns_cast` only looks at
/// the instance just declined. That misses 601.3's “A player can begin to cast a spell only
/// if a rule or effect allows that player to cast it” with 702.81a's permission: “You may
/// cast this card from your graveyard by discarding a land card as an additional cost to
/// cast it.” The ignored test
/// `two_retraces_accepting_the_first_and_declining_the_second_still_casts` records it. Fix:
/// return the cast only if no cost tied to that zone was paid and none is still to be asked.
///
/// # See also
///
/// 702.11b “Hexproof” on a permanent means “This permanent can’t be the target of spells or
/// abilities your opponents control.”
///
/// 702.18a Shroud is a static ability. “Shroud” means “This permanent or player can’t be the
/// target of spells or abilities.”
///
/// 700.2a The controller of a modal spell or activated ability chooses the mode(s) as part of
/// casting that spell or activating that ability. If one of the modes would be illegal (due to
/// an inability to choose legal targets, for example), that mode can’t be chosen. (See rule
/// 601.2b.)
///
/// 700.2c If a spell or ability targets one or more targets only if a particular mode is chosen
/// for it, its controller will need to choose those targets only if they chose that mode.
/// Otherwise, the spell or ability is treated as though it did not have those targets. (See rule
/// 601.2c.)
///
/// 700.2f Modal spells and abilities may have different targeting requirements for each mode.
/// Changing a spell or ability’s target can’t change its mode.
pub fn r601_2c_targets() -> ScheduleConfigs<ScheduleSystem> {
    (
        ask_for_targets,
        take_the_mode_answer,
        take_the_variable_answer,
        take_the_splice_answer,
        take_the_alternative_cost_answer,
        take_the_additional_cost_answer,
        take_the_chosen_targets,
        become_target_triggers,
    )
        .chain()
}

fn has_a_legal_target(
    answers: &datalog::Answers,
    failures: &mut datalog::TranslationFailures,
    choice: &actions::PickChoice,
) -> bool {
    match datalog::Solver::pick_candidates(answers, choice, choice.player) {
        Ok(listed) => {
            bevy::log::trace!(
                target: "verdigris::601.2c",
                ?listed,
                "601.2c: target candidates for the spell being cast"
            );
            listed.iter().any(|(_, legality)| *legality == rules::Legality::Legal)
        }
        Err(error) => {
            bevy::log::trace!(
                target: "verdigris::601.2c",
                ?error,
                "601.2c: target candidates could not be computed"
            );
            failures.push(error);
            false
        }
    }
}

type AlternativeCostSpell<'w, 's> = Query<
    'w,
    's,
    (
        &'static cards::CardDefinition,
        &'static cards::Controller,
        &'static cards::Owner,
        Has<cards::Token>,
        Option<&'static stack::CastingStage>,
        Option<&'static stack::CastWithAlternativeCost>,
        Option<&'static stack::CastWithAdditionalCosts>,
        Option<&'static stack::CastDuringResolutionOutcome>,
        Option<&'static stack::ChosenModes>,
        Option<&'static stack::ChosenX>,
        Option<&'static stack::NormalZonePermission>,
    ),
>;

fn form_of_paid_alternative(
    definition: &cards::CardDefinition,
    paid_alternative: Option<(terms::KeywordId, u32)>,
) -> terms::CastForm {
    paid_alternative.map_or(terms::CastForm::Normal, |(id, instance)| {
        terms::CastForm::for_alternative_cost(definition, id, instance)
    })
}

fn form_for_cast(
    answers: &datalog::Answers,
    spell: Entity,
    definition: &cards::CardDefinition,
    paid_alternative: Option<(terms::KeywordId, u32)>,
) -> terms::CastForm {
    if let Some(split) = answers
        .rules
        .entities
        .get(spell)
        .ok()
        .and_then(|found| found.get::<cards::SplitCast>())
        .copied()
    {
        return *split;
    }
    form_of_paid_alternative(definition, paid_alternative)
}

fn alternative_and_target(
    commands: &mut Commands,
    answers: &datalog::Answers,
    definition: &cards::CardDefinition,
    spell: Entity,
    controller: players::PlayerId,
    marker: Option<stack::CastWithAlternativeCost>,
    declined: bool,
    chosen_modes: Option<&stack::ChosenModes>,
    chosen_x: Option<u32>,
    additional_mana: cards::Mana,
) -> (
    Option<terms::ActionCost>,
    Option<effects::Target>,
    cards::Mana,
    Option<Vec<terms::CostPart>>,
) {
    let alternative =
        marker.filter(|_| !declined).map(|stack::CastWithAlternativeCost(alternative)| alternative);
    commands.entity(spell).remove::<stack::CastWithAlternativeCost>();
    let form = form_for_cast(
        answers,
        spell,
        definition,
        alternative.as_ref().map(|a| (a.id, a.instance)),
    );
    let considered = form.considered_definition(definition);
    let target = next_chosen_mode_target(
        answers,
        &considered,
        form,
        chosen_modes,
        spell,
        controller,
        stack::PaidAlternative::Settled(
            alternative.as_ref().map(|alternative| (alternative.id, alternative.instance)),
        ),
        stack::PaidAdditional::InWorld,
    );
    let mana = with_announced_x(
        alternative.as_ref().map_or(considered.cost, |alternative| alternative.pay.mana),
        chosen_x,
    )
    .increased_by(additional_mana);
    let cost_parts = alternative.as_ref().map(|alternative| alternative.pay.parts.clone());
    let target = required_target(
        answers,
        target,
        spell,
        controller,
        stack::PaidAlternative::Settled(
            alternative.as_ref().map(|alternative| (alternative.id, alternative.instance)),
        ),
        stack::PaidAdditional::InWorld,
    );
    if let Some(alternative) = &alternative {
        commands.entity(spell).insert(stack::CastWithAlternativeCost(alternative.clone()));
    }
    (alternative, target, mana, cost_parts)
}

fn hold_for_cost_parts_or_payment(
    commands: &mut Commands,
    spell: Entity,
    cost_parts: Option<&Vec<terms::CostPart>>,
    target: Option<effects::Target>,
    mana: cards::Mana,
) -> Option<effects::Target> {
    if let Some(parts) = cost_parts.filter(|parts| !parts.is_empty()) {
        commands.entity(spell).insert(stack::UnpaidCastCostParts {
            parts: unpaid_cast_cost_parts(parts, stack::CastCostOrigin::Alternative),
            chosen: Vec::new(),
        });
        return None;
    }
    if target.is_none() {
        commands.entity(spell).insert((
            stack::CastingStage::AwaitingPayment,
            stack::UnpaidCost {
                mana,
                ..Default::default()
            },
        ));
        return None;
    }
    target
}

fn take_the_alternative_cost_answer(
    mut answered: MessageReader<actions::Answered>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    cards: AlternativeCostSpell<'_, '_>,
    lookups: stack::CastLookup<'_, '_>,
    zones: zones::ZoneLookup,
    answers: datalog::Answers,
) {
    for answer in answered.read() {
        let Some((spell, picked)) = may_pick(answer) else {
            continue;
        };
        let Ok((
            definition,
            controller,
            owner,
            has_token,
            stage,
            marker,
            additional_marker,
            outcome,
            chosen_modes,
            chosen_x,
            _normal_permission,
        )) = cards.get(spell)
        else {
            continue;
        };
        if stage != Some(&stack::CastingStage::AwaitingAlternativeCostChoice) {
            continue;
        }
        let controller = **controller;
        if picked.is_empty()
            && handle_declined_alternative_cost(
                &mut commands,
                &mut rejected,
                &mut asks,
                &answers,
                &cards,
                &lookups,
                &zones,
                spell,
            )
        {
            continue;
        }
        let (alternative, target, mana, cost_parts) = alternative_and_target(
            &mut commands,
            &answers,
            definition,
            spell,
            controller,
            marker.cloned(),
            picked.is_empty(),
            chosen_modes,
            chosen_x.map(|chosen| **chosen),
            additional_marker.as_ref().map_or_default(|marker| marker.mana),
        );
        if additional_marker.is_none_or(|marker| marker.pending.is_empty())
            && offer_additional_costs(
                &mut asks,
                &mut commands,
                spell,
                controller,
                additional_marker.cloned(),
                &answers.rules.additional_cast_costs(spell),
                cast_from_zone_name(&lookups, &zones, spell),
            )
        {
            continue;
        }
        let Some(target) =
            hold_for_cost_parts_or_payment(&mut commands, spell, cost_parts.as_ref(), target, mana)
        else {
            continue;
        };
        let form = form_for_cast(
            &answers,
            spell,
            definition,
            alternative.as_ref().map(|alternative| (alternative.id, alternative.instance)),
        );
        ask_first_target_or_refuse(
            &mut commands,
            &mut rejected,
            &mut asks,
            &answers,
            &mut failures,
            &lookups,
            &zones,
            &stack::FirstTargetAsk {
                spell,
                definition,
                controller,
                owner: *owner,
                has_token,
                outcome,
                target: &target,
                form,
                paid_alternative: stack::PaidAlternative::Settled(
                    alternative.as_ref().map(|alternative| (alternative.id, alternative.instance)),
                ),
                paid_additional: stack::PaidAdditional::InWorld,
            },
        );
    }
}

fn handle_declined_alternative_cost(
    commands: &mut Commands,
    rejected: &mut MessageWriter<actions::Rejected>,
    asks: &mut MessageWriter<actions::Ask>,
    answers: &datalog::Answers,
    cards: &AlternativeCostSpell<'_, '_>,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup,
    spell: Entity,
) -> bool {
    let Ok((
        definition,
        controller,
        owner,
        has_token,
        _,
        marker,
        _,
        outcome,
        _,
        _,
        normal_permission,
    )) = cards.get(spell)
    else {
        return false;
    };
    let controller = **controller;
    if let Some(next) = marker.and_then(|stack::CastWithAlternativeCost(current)| {
        next_alternative_cost(
            answers,
            definition,
            spell,
            controller,
            current,
            &lookups.cast_from,
            zones,
            **owner,
        )
    }) {
        commands.entity(spell).insert((
            stack::CastWithAlternativeCost(next),
            stack::CastingStage::AwaitingAlternativeCostChoice,
        ));
        asks.write(actions::Ask(actions::Choice::Pick(
            actions::PickChoice::from_may(controller, spell, Some(spell)),
        )));
        return true;
    }
    if normal_permission.is_some() {
        return false;
    }
    return_to_before_the_cast(
        commands,
        rejected,
        outcome,
        lookups,
        zones,
        spell,
        definition,
        *owner,
        has_token,
        |spell| actions::Rejected::CannotCast { spell },
    );
    true
}

fn may_pick(answered: &actions::Answered) -> Option<(Entity, &Vec<Entity>)> {
    let actions::Choice::Pick(choice) = &answered.choice else {
        return None;
    };
    if choice.id != MAY {
        return None;
    }
    let actions::Action::Choose(picked) = &answered.answer else {
        return None;
    };
    choice.source.map(|spell| (spell, picked))
}

fn next_alternative_cost(
    answers: &datalog::Answers,
    definition: &cards::CardDefinition,
    spell: Entity,
    controller: players::PlayerId,
    current: &terms::ActionCost,
    cast_from: &Query<&stack::CastFromZone>,
    zones: &zones::ZoneLookup,
    owner: players::PlayerId,
) -> Option<terms::ActionCost> {
    let origin = cast_from.get(spell).ok().map(|zone| **zone);
    let alternatives = alternative_cast_costs(
        answers,
        definition,
        spell,
        controller,
        origin,
        zones.find(HAND, Some(owner)),
        zones.find(GRAVEYARD, Some(owner)),
        zones.find(EXILE, None),
    );
    let offered = alternatives.iter().position(|alternative| {
        alternative.id == current.id && alternative.instance == current.instance
    })?;
    alternatives.into_iter().nth(offered.saturating_add(1))
}

fn required_first_target(
    answers: &datalog::Answers,
    considered: &cards::CardDefinition,
    form: terms::CastForm,
    chosen_modes: Option<&stack::ChosenModes>,
    spell: Entity,
    controller: players::PlayerId,
    paid_alternative: stack::PaidAlternative,
    paid_additional: stack::PaidAdditional<'_>,
) -> Option<effects::Target> {
    let target = next_chosen_mode_target(
        answers,
        considered,
        form,
        chosen_modes,
        spell,
        controller,
        paid_alternative,
        paid_additional,
    );
    required_target(
        answers,
        target,
        spell,
        controller,
        paid_alternative,
        paid_additional,
    )
}

fn required_target(
    answers: &datalog::Answers,
    target: Option<effects::Target>,
    spell: Entity,
    controller: players::PlayerId,
    paid_alternative: stack::PaidAlternative,
    paid_additional: stack::PaidAdditional<'_>,
) -> Option<effects::Target> {
    target.filter(|target| {
        answers.rules.target_required(target, spell, controller, paid_alternative, paid_additional)
    })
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

fn offer_alternative_costs(
    asks: &mut MessageWriter<actions::Ask>,
    commands: &mut Commands,
    spell: Entity,
    controller: players::PlayerId,
    alternatives: Vec<terms::ActionCost>,
) -> bool {
    let mut alternatives = alternatives.into_iter();
    let Some(first) = alternatives.next() else {
        return false;
    };
    if alternatives.next().is_none() {
        return offer_alternative_cost(asks, commands, spell, controller, &first);
    }
    commands.entity(spell).insert((
        stack::CastWithAlternativeCost(first),
        stack::CastingStage::AwaitingAlternativeCostChoice,
    ));
    asks.write(actions::Ask(actions::Choice::Pick(
        actions::PickChoice::from_may(controller, spell, Some(spell)),
    )));
    true
}

fn offer_alternative_cost(
    asks: &mut MessageWriter<actions::Ask>,
    commands: &mut Commands,
    spell: Entity,
    controller: players::PlayerId,
    alternative: &terms::ActionCost,
) -> bool {
    if alternative.condition.is_none() && alternative.from != Some(terms::ZoneName::Hand) {
        return false;
    }
    commands.entity(spell).insert((
        stack::CastWithAlternativeCost(alternative.clone()),
        stack::CastingStage::AwaitingAlternativeCostChoice,
    ));
    asks.write(actions::Ask(actions::Choice::Pick(
        actions::PickChoice::from_may(controller, spell, Some(spell)),
    )));
    true
}

fn cast_from_zone_name(
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup<'_, '_>,
    spell: Entity,
) -> Option<terms::ZoneName> {
    let zone_entity = lookups.cast_from.get(spell).ok().map(|zone| **zone)?;
    zones.get(zone_entity).ok().map(|(_, name, _)| *name)
}

fn offer_additional_costs(
    asks: &mut MessageWriter<actions::Ask>,
    commands: &mut Commands,
    spell: Entity,
    controller: players::PlayerId,
    existing: Option<stack::CastWithAdditionalCosts>,
    costs: &[terms::ActionCost],
    origin: Option<terms::ZoneName>,
) -> bool {
    let announced: Vec<terms::ActionCost> = costs
        .iter()
        .filter(|cost| {
            cost.when == terms::AdditionalCostWhen::Announced
                && cost.from.is_none_or(|from| Some(from) == origin)
        })
        .cloned()
        .collect();
    if announced.is_empty() {
        return false;
    }
    let mut marker = existing.unwrap_or_else(|| stack::CastWithAdditionalCosts {
        paid: Vec::new(),
        mana: cards::Mana::default(),
        parts: Vec::new(),
        pending: Vec::new(),
    });
    marker.pending = announced;
    commands.entity(spell).insert((marker, stack::CastingStage::AwaitingAdditionalCostChoice));
    asks.write(actions::Ask(actions::Choice::Pick(
        actions::PickChoice::from_may(controller, spell, Some(spell)),
    )));
    true
}

type HandCards<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::CardDefinition,
        &'static zones::InZone,
    ),
>;

fn splice_candidates(
    answers: &datalog::Answers,
    failures: &mut datalog::TranslationFailures,
    hand_cards: &HandCards<'_, '_>,
    hand_zone: Entity,
    spell: Entity,
    controller: players::PlayerId,
) -> Vec<(Entity, terms::SpliceAbility)> {
    let mut candidates = Vec::new();
    for (card, definition, in_zone) in hand_cards.iter() {
        if card == spell || **in_zone != hand_zone {
            continue;
        }
        let Some(ability) = definition.splice_abilities().into_iter().find(|ability| {
            answers.rules.eval(
                &ability.quality,
                &events::AbilityContext {
                    spell_or_ability: spell,
                },
                Some(spell),
            )
        }) else {
            continue;
        };
        let can_choose = definition.spell_ability().is_none_or(|effect| {
            terms::fused_target_requirements(effect)
                .iter()
                .filter(|requirement| requirement.min > 0)
                .all(|requirement| {
                    has_a_legal_target(
                        answers,
                        failures,
                        &target_choice(spell, controller, requirement),
                    )
                })
        });
        if can_choose {
            candidates.push((card, ability));
        }
    }
    candidates
}

fn offer_splice_choice(
    commands: &mut Commands,
    asks: &mut MessageWriter<actions::Ask>,
    answers: &datalog::Answers,
    failures: &mut ResMut<datalog::TranslationFailures>,
    hand_cards: &HandCards<'_, '_>,
    zones: &zones::ZoneLookup,
    cast: &stack::ContinuingCast<'_>,
) -> bool {
    if cast.splice_settled {
        return false;
    }
    let Some(hand_zone) = zones.find(HAND, Some(*cast.owner)) else {
        return false;
    };
    let candidates = splice_candidates(
        answers,
        failures,
        hand_cards,
        hand_zone,
        cast.spell,
        cast.controller,
    );
    if candidates.is_empty() {
        return false;
    }
    let names: Vec<Entity> = candidates.iter().map(|(card, _)| *card).collect();
    bevy::log::trace!(
        target: "verdigris::702.47a",
        spell = ?cast.spell,
        candidates = ?names,
        "702.47a/601.2b: the caster may reveal a card from their hand to splice onto this spell"
    );
    commands.entity(cast.spell).insert((
        stack::SplicedCards {
            cards: Vec::new(),
            printed: cast.definition.clone(),
        },
        stack::CastingStage::AwaitingSpliceChoice,
    ));
    asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
        id: SPLICE,
        player: cast.controller,
        source: Some(cast.spell),
        among: actions::Candidates::Fixed(names.iter().copied().collect::<BTreeSet<_>>()),
        count: actions::Count::up_to(u32::try_from(names.len()).unwrap_or(u32::MAX)),
        ordered: false,
    })));
    true
}

fn chain_after(head: &mut vocabulary::logic::Effect, tail: vocabulary::logic::Effect) {
    match head.then.as_deref_mut() {
        Some(then) => chain_after(then, tail),
        None => head.then = Some(Box::new(tail)),
    }
}

fn append_spliced_cards(
    spliced_definition: &mut cards::CardDefinition,
    marker: &mut stack::CastWithAdditionalCosts,
    answers: &datalog::Answers,
    lookups: &stack::CastLookup<'_, '_>,
    spell: Entity,
    picked: &[Entity],
) {
    for card in picked.iter().copied() {
        let Ok((_, spliced_card, _)) = lookups.hand_cards.get(card) else {
            continue;
        };
        let Some(effect) = spliced_card.spell_ability().cloned() else {
            continue;
        };
        let ability = spliced_card.splice_abilities().into_iter().find(|ability| {
            answers.rules.eval(
                &ability.quality,
                &events::AbilityContext {
                    spell_or_ability: spell,
                },
                Some(spell),
            )
        });
        if let Some(ability) = ability {
            bevy::log::trace!(
                target: "verdigris::702.47a",
                ?card,
                ?spell,
                cost = ?ability.cost,
                "702.47a: revealed from hand and spliced onto the spell; it stays in hand"
            );
            marker.paid.push((ability.id, 0));
            marker.mana = marker.mana.increased_by(ability.cost);
        }
        for text_ability in &mut spliced_definition.text {
            if let vocabulary::logic::Ability::Spell(spell_effect) = text_ability {
                chain_after(spell_effect, effect);
                break;
            }
        }
    }
}

fn take_the_splice_answer(
    mut answered: MessageReader<actions::Answered>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    cards: AskedSpell<'_, '_>,
    lookups: stack::CastLookup<'_, '_>,
    zones: zones::ZoneLookup,
    answers: datalog::Answers,
) {
    for answer in answered.read() {
        let actions::Choice::Pick(choice) = &answer.choice else {
            continue;
        };
        if choice.id != SPLICE {
            continue;
        }
        let actions::Action::Choose(picked) = &answer.answer else {
            continue;
        };
        let Some(spell) = choice.source else {
            continue;
        };
        let Ok((
            _,
            definition,
            controller,
            owner,
            _in_zone,
            has_token,
            outcome,
            announced,
            stage,
            chosen_modes,
            chosen_x,
        )) = cards.get(spell)
        else {
            continue;
        };
        if stage != Some(&stack::CastingStage::AwaitingSpliceChoice) {
            continue;
        }
        let controller_id = **controller;
        let printed = lookups
            .spliced
            .get(spell)
            .map_or_else(|_| definition.clone(), |mark| mark.printed.clone());
        let mut spliced_definition = printed.clone();
        let mut marker = lookups.additional.get(spell).map_or_else(
            |_| stack::CastWithAdditionalCosts {
                paid: Vec::new(),
                mana: cards::Mana::default(),
                parts: Vec::new(),
                pending: Vec::new(),
            },
            std::clone::Clone::clone,
        );
        append_spliced_cards(
            &mut spliced_definition,
            &mut marker,
            &answers,
            &lookups,
            spell,
            picked,
        );
        commands
            .entity(spell)
            .insert((
                spliced_definition.clone(),
                stack::SplicedCards {
                    cards: picked.clone(),
                    printed,
                },
                marker.clone(),
            ))
            .remove::<stack::CastingStage>();
        continue_casting(
            &mut rejected,
            &mut asks,
            &mut commands,
            &mut failures,
            &answers,
            &lookups,
            &zones,
            stack::ContinuingCast {
                spell,
                definition: &spliced_definition,
                controller: controller_id,
                owner: *owner,
                has_token,
                outcome,
                announced: announced.cloned(),
                chosen_modes,
                chosen_x: chosen_x.map(|chosen| **chosen),
                splice_settled: true,
                additional: Some(marker.clone()),
            },
        );
    }
}

fn entwine_cost(costs: &[terms::ActionCost]) -> Option<terms::ActionCost> {
    costs.iter().find(|cost| cost.when == terms::AdditionalCostWhen::ToChooseAllModes).cloned()
}

fn charged_mode_costs(
    answers: &datalog::Answers,
    spell: Entity,
    considered: &cards::CardDefinition,
    costs: &[terms::ActionCost],
    chosen_modes: Option<&stack::ChosenModes>,
) -> Option<stack::CastWithAdditionalCosts> {
    let modes = considered.spell_ability().and_then(|effect| effect.modes())?;
    let mode_count = answers.rules.mode_count(spell, modes);
    let chosen = chosen_modes?;
    let total = u32::try_from(modes.modes.len()).unwrap_or(u32::MAX);
    let count = u32::try_from(chosen.entries.len()).unwrap_or(u32::MAX);
    let mut marker = stack::CastWithAdditionalCosts {
        paid: Vec::new(),
        mana: cards::Mana::default(),
        parts: Vec::new(),
        pending: Vec::new(),
    };
    let mut charged = false;
    for cost in costs {
        let times = match cost.when {
            terms::AdditionalCostWhen::ToChooseAllModes
                if count == total && count > mode_count.resolved_max(total) =>
            {
                1
            }
            terms::AdditionalCostWhen::ForEachModeBeyondFirst => count.saturating_sub(1),
            _ => 0,
        };
        if times == 0 {
            continue;
        }
        charged = true;
        bevy::log::trace!(
            target: "verdigris::702.120a",
            id = ?cost.id,
            when = ?cost.when,
            times,
            mana = ?cost.pay.mana,
            parts = cost.pay.parts.len(),
            "702.42a/702.120a: the chosen modes charge this additional cost as part of casting"
        );
        for _ in 0..times {
            marker.paid.push((cost.id, cost.instance));
            marker.parts.extend(cost.pay.parts.iter().cloned());
        }
        marker.mana = marker.mana.increased_by(cost.pay.mana.times(times));
    }
    let mut drivers: Vec<(terms::KeywordId, u32)> = costs
        .iter()
        .filter(|cost| cost.when == terms::AdditionalCostWhen::ForChosenMode)
        .map(|cost| (cost.id, cost.instance))
        .collect();
    if drivers.is_empty() {
        drivers.push((terms::KeywordId(""), 0));
    }
    for (driver_id, driver_instance) in drivers {
        for (mode_index, cost) in modes.mode_costs.iter().enumerate() {
            if cost.when != terms::AdditionalCostWhen::ForChosenMode
                || !chosen.entries.iter().any(|entry| entry.mode == mode_index)
            {
                continue;
            }
            let (id, instance) = if driver_id.is_empty() {
                (cost.id, cost.instance)
            } else {
                (driver_id, driver_instance)
            };
            charged = true;
            bevy::log::trace!(
                target: "verdigris::700.2h",
                ?id,
                mode = mode_index,
                mana = ?cost.pay.mana,
                parts = cost.pay.parts.len(),
                "700.2h: the chosen mode's own cost is charged as part of casting"
            );
            marker.paid.push((id, instance));
            marker.parts.extend(cost.pay.parts.iter().cloned());
            marker.mana = marker.mana.increased_by(cost.pay.mana);
        }
    }
    charged.then_some(marker)
}

fn mode_choice_count(
    costs: &[terms::ActionCost],
    count: terms::ModeCount,
    legal_count: u32,
    total: usize,
) -> actions::Count {
    let resolved_max = count.resolved_max(u32::try_from(total).unwrap_or(u32::MAX));
    let all_modes =
        entwine_cost(costs).is_some() && legal_count == u32::try_from(total).unwrap_or(u32::MAX);
    actions::Count {
        min: count.min,
        max: if all_modes {
            u32::try_from(total).unwrap_or(u32::MAX)
        } else {
            resolved_max.min(legal_count)
        },
    }
}

type AdditionalCostSpell<'w, 's> = Query<
    'w,
    's,
    (
        &'static cards::CardDefinition,
        &'static cards::Controller,
        &'static cards::Owner,
        Has<cards::Token>,
        Option<&'static stack::CastingStage>,
        Option<&'static stack::CastWithAlternativeCost>,
        &'static stack::CastWithAdditionalCosts,
        Option<&'static stack::CastDuringResolutionOutcome>,
    ),
>;

fn offering_decline_returns_the_cast(
    answers: &datalog::Answers,
    definition: &cards::CardDefinition,
    spell: Entity,
    controller: players::PlayerId,
) -> bool {
    if definition.type_line.types.contains(&cards::CardType::Instant) {
        return false;
    }
    let Some(state) = answers.rules.state.single().ok() else {
        return false;
    };
    let only_this_spell_on_the_stack = answers.rules.zones.find(STACK, None).is_some_and(|zone| {
        answers.rules.in_zone.iter().filter(|in_zone| **in_zone == zones::InZone(zone)).count() <= 1
    });
    let in_sorcery_window = matches!(
        state.turn.step,
        turns::Step::PrecombatMain | turns::Step::PostcombatMain
    ) && state.turn.active == controller
        && only_this_spell_on_the_stack;
    !in_sorcery_window && !has_another_timing_waiver(answers, spell, controller)
}

fn additional_decline_returns_cast(
    answers: &datalog::Answers,
    cards: &AdditionalCostSpell<'_, '_>,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup<'_, '_>,
    spell: Entity,
    current: &terms::ActionCost,
    picked_empty: bool,
    alternative_paid: bool,
    paid: &[(terms::KeywordId, u32)],
) -> bool {
    if !picked_empty {
        return false;
    }
    if current.id == terms::KeywordId("702.48a/offering") {
        let Ok((definition, controller, ..)) = cards.get(spell) else {
            return false;
        };
        return offering_decline_returns_the_cast(answers, definition, spell, **controller);
    }
    !alternative_paid
        && current.from.is_some()
        && current.from == cast_from_zone_name(lookups, zones, spell)
        && !paid.contains(&(current.id, current.instance))
}

fn handle_declined_additional_cost(
    commands: &mut Commands,
    rejected: &mut MessageWriter<actions::Rejected>,
    cards: &AdditionalCostSpell<'_, '_>,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup,
    spell: Entity,
    declined_returns_cast: bool,
    offering: bool,
) -> bool {
    if !declined_returns_cast {
        return false;
    }
    let Ok((definition, _, owner, has_token, _, _, _, outcome)) = cards.get(spell) else {
        return false;
    };
    if offering {
        bevy::log::trace!(
            target: "verdigris::702.48a",
            ?spell,
            "702.48a: offering declined where sorcery timing forbids the cast, so the cast is returned"
        );
    } else {
        bevy::log::trace!(
            target: "verdigris::601.3",
            ?spell,
            "601.3: the additional cost tied to the zone the spell is cast from was declined and no alternative cost was paid, so no rule or effect allows the cast and it is returned"
        );
    }
    return_to_before_the_cast(
        commands,
        rejected,
        outcome,
        lookups,
        zones,
        spell,
        definition,
        *owner,
        has_token,
        |spell| actions::Rejected::CannotCast { spell },
    );
    true
}

fn reask_additional_costs(
    commands: &mut Commands,
    asks: &mut MessageWriter<actions::Ask>,
    spell: Entity,
    controller: players::PlayerId,
    additional: &stack::CastWithAdditionalCosts,
) -> bool {
    commands.entity(spell).insert(additional.clone());
    asks.write(actions::Ask(actions::Choice::Pick(
        actions::PickChoice::from_may(controller, spell, Some(spell)),
    )));
    true
}

fn waives_timing(modification: &effects::Modification) -> bool {
    matches!(
        modification,
        effects::Modification::Rule(change)
            if change.target == rules::Target::Restriction(events::cast::SORCERY_TIMING)
                && matches!(change.change, rules::Change::AsThough { .. } | rules::Change::Allow { .. })
    )
}

fn has_another_timing_waiver(
    answers: &datalog::Answers,
    spell: Entity,
    controller: players::PlayerId,
) -> bool {
    answers.rules.mods(*controller).iter().any(waives_timing)
        || answers.rules.mods(spell).iter().filter(|m| waives_timing(m)).count() > 1
}

fn record_unpaid_parts(
    commands: &mut Commands,
    spell: Entity,
    parts: Vec<stack::UnpaidCastCostPart>,
) -> bool {
    if parts.is_empty() {
        return false;
    }
    commands.entity(spell).insert(stack::UnpaidCastCostParts {
        parts,
        chosen: Vec::new(),
    });
    commands.entity(spell).remove::<stack::CastingStage>();
    true
}

fn continue_after_additional_costs(
    commands: &mut Commands,
    rejected: &mut MessageWriter<actions::Rejected>,
    asks: &mut MessageWriter<actions::Ask>,
    failures: &mut ResMut<datalog::TranslationFailures>,
    answers: &datalog::Answers,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup<'_, '_>,
    cast: stack::AfterAdditionalCosts<'_>,
) {
    let stack::AfterAdditionalCosts {
        spell,
        definition,
        controller,
        owner,
        has_token,
        outcome,
        alternative,
        additional,
        chosen_modes,
        chosen_x,
    } = cast;
    let paid_alternative = alternative.as_ref().map(|a| (a.id, a.instance));
    let paid_additional = additional.paid.clone();
    let form_id = paid_alternative;
    let form = form_for_cast(answers, spell, definition, form_id);
    let considered = form.considered_definition(definition);
    let (mana, parts) = cast_costs(&considered, alternative, Some(&additional), chosen_x);
    commands.entity(spell).insert(additional);
    if record_unpaid_parts(commands, spell, parts) {
        return;
    }
    let target = required_first_target(
        answers,
        &considered,
        form,
        chosen_modes,
        spell,
        controller,
        stack::PaidAlternative::Settled(paid_alternative),
        stack::PaidAdditional::Settled(&paid_additional),
    );
    let Some(target) = target else {
        commands.entity(spell).insert((
            stack::CastingStage::AwaitingPayment,
            stack::UnpaidCost {
                mana,
                ..Default::default()
            },
        ));
        return;
    };
    ask_first_target_or_refuse(
        commands,
        rejected,
        asks,
        answers,
        failures,
        lookups,
        zones,
        &stack::FirstTargetAsk {
            spell,
            definition,
            controller,
            owner,
            has_token,
            outcome,
            target: &target,
            form,
            paid_alternative: stack::PaidAlternative::Settled(paid_alternative),
            paid_additional: stack::PaidAdditional::Settled(&paid_additional),
        },
    );
}

fn take_the_additional_cost_answer(
    mut answered: MessageReader<actions::Answered>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    cards: AdditionalCostSpell<'_, '_>,
    lookups: stack::CastLookup<'_, '_>,
    zones: zones::ZoneLookup,
    answers: datalog::Answers,
    chosen_spells: Query<(
        Option<&'static stack::ChosenModes>,
        Option<&'static stack::ChosenX>,
    )>,
) {
    for answer in answered.read() {
        let Some((spell, picked)) = may_pick(answer) else {
            continue;
        };
        let Ok((definition, controller, owner, has_token, stage, alternative, additional, outcome)) =
            cards.get(spell)
        else {
            continue;
        };
        let (chosen_modes, chosen_x) = chosen_spells
            .get(spell)
            .map_or((None, None), |(modes, x)| (modes, x.map(|chosen| **chosen)));
        if stage != Some(&stack::CastingStage::AwaitingAdditionalCostChoice) {
            continue;
        }
        let controller = **controller;
        let mut additional = additional.clone();
        let Some(current) = additional.pending.first().cloned() else {
            continue;
        };
        additional.pending.remove(0);
        if handle_declined_additional_cost(
            &mut commands,
            &mut rejected,
            &cards,
            &lookups,
            &zones,
            spell,
            additional_decline_returns_cast(
                &answers,
                &cards,
                &lookups,
                &zones,
                spell,
                &current,
                picked.is_empty(),
                alternative.is_some(),
                &additional.paid,
            ),
            current.id == terms::KeywordId("702.48a/offering"),
        ) {
            continue;
        }
        if !picked.is_empty() {
            additional.paid.push((current.id, current.instance));
            additional.mana = additional.mana.increased_by(current.pay.mana);
            additional.parts.extend(current.pay.parts.iter().cloned());
            if current.repeatable {
                additional.pending.insert(0, current);
            }
        }
        if !additional.pending.is_empty()
            && reask_additional_costs(&mut commands, &mut asks, spell, controller, &additional)
        {
            continue;
        }
        continue_after_additional_costs(
            &mut commands,
            &mut rejected,
            &mut asks,
            &mut failures,
            &answers,
            &lookups,
            &zones,
            stack::AfterAdditionalCosts {
                spell,
                definition,
                controller,
                owner: *owner,
                has_token,
                outcome,
                alternative,
                additional,
                chosen_modes,
                chosen_x,
            },
        );
    }
}
fn spell_target(
    considered: &cards::CardDefinition,
    form: terms::CastForm,
) -> Option<effects::Target> {
    fused_requirements(considered)
        .into_iter()
        .next()
        .or_else(|| form.mutate_target(considered))
        .or_else(|| considered.enchant().map(|filter| effects::target(1, filter)))
}

fn ask_for_targets(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    cards: AskedSpell<'_, '_>,
    moved: Query<&zones::LeftZone>,
    lookups: stack::CastLookup<'_, '_>,
    zones: zones::ZoneLookup,
    answers: datalog::Answers,
) {
    for action in actions.read() {
        let actions::Action::Cast { spell, .. } = &action.action else {
            continue;
        };
        let mut spell = *spell;
        while let Ok(next) = moved.get(spell) {
            spell = **next;
        }
        let Ok((
            _,
            definition,
            controller,
            owner,
            in_zone,
            has_token,
            outcome,
            announced,
            stage,
            chosen_modes,
            chosen_x,
        )) = cards.get(spell)
        else {
            continue;
        };
        if !zones.contains(STACK, **in_zone) {
            continue;
        }
        let controller = **controller;
        if chosen_modes.is_none() && stage != Some(&stack::CastingStage::AwaitingModeChoice) {
            let announced_id = announced.map(|alternative| (alternative.id, alternative.instance));
            let form = form_for_cast(&answers, spell, definition, announced_id);
            let considered = form.considered_definition(definition);
            let cast = stack::ContinuingCast {
                spell,
                definition,
                controller,
                owner: *owner,
                has_token,
                outcome,
                announced: announced.cloned(),
                chosen_modes,
                chosen_x: chosen_x.map(|chosen| **chosen),
                splice_settled: lookups.spliced.get(spell).is_ok(),
                additional: lookups.additional.get(spell).ok().cloned(),
            };
            if offer_mode_choice(
                &mut commands,
                &mut asks,
                &mut rejected,
                &answers,
                &mut failures,
                &lookups,
                &zones,
                &cast,
                &considered,
                form,
            ) {
                continue;
            }
        }
        continue_casting(
            &mut rejected,
            &mut asks,
            &mut commands,
            &mut failures,
            &answers,
            &lookups,
            &zones,
            stack::ContinuingCast {
                spell,
                definition,
                controller,
                owner: *owner,
                has_token,
                outcome,
                announced: announced.cloned(),
                chosen_modes,
                chosen_x: chosen_x.map(|chosen| **chosen),
                splice_settled: lookups.spliced.get(spell).is_ok(),
                additional: lookups.additional.get(spell).ok().cloned(),
            },
        );
    }
}

fn offer_mode_choice(
    commands: &mut Commands,
    asks: &mut MessageWriter<actions::Ask>,
    rejected: &mut MessageWriter<actions::Rejected>,
    answers: &datalog::Answers,
    failures: &mut ResMut<datalog::TranslationFailures>,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup,
    cast: &stack::ContinuingCast<'_>,
    considered: &cards::CardDefinition,
    form: terms::CastForm,
) -> bool {
    let spell = cast.spell;
    let definition = cast.definition;
    let controller = cast.controller;
    let owner = cast.owner;
    let has_token = cast.has_token;
    let outcome = cast.outcome;
    let Some(modes) = considered.spell_ability().and_then(|effect| effect.modes()) else {
        return false;
    };
    let legal = datalog::Solver::legal_modes(answers, spell, controller, form, modes, failures);
    let total = modes.modes.len();
    let mode_count = answers.rules.mode_count(spell, modes);
    if u32::try_from(legal.len()).unwrap_or(u32::MAX) < mode_count.min {
        bevy::log::trace!(
            target: "verdigris::700.2a",
            ?spell,
            ?legal,
            min = mode_count.min,
            "700.2a: no mode can be chosen, so the spell cannot be cast"
        );
        return_no_legal_targets(
            commands, rejected, outcome, lookups, zones, spell, definition, owner, has_token,
        );
        return true;
    }
    let legal_count = u32::try_from(legal.len()).unwrap_or(u32::MAX);
    let count = mode_choice_count(
        &answers.rules.additional_cast_costs(spell),
        mode_count,
        legal_count,
        total,
    );
    asks.write(actions::Ask(actions::Choice::Modes(actions::ModeChoice {
        player: controller,
        source: spell,
        legal,
        total,
        count,
    })));
    commands.entity(spell).insert(stack::CastingStage::AwaitingModeChoice);
    true
}

fn take_the_mode_answer(
    mut answers: MessageReader<actions::Answered>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    cards: AskedSpell<'_, '_>,
    lookups: stack::CastLookup<'_, '_>,
    zones: zones::ZoneLookup,
    answers_param: datalog::Answers,
) {
    for answered in answers.read() {
        let actions::Choice::Modes(choice) = &answered.choice else {
            continue;
        };
        let actions::Action::ChooseModes(picked) = &answered.answer else {
            continue;
        };
        let spell = choice.source;
        let Ok((
            _,
            definition,
            controller,
            owner,
            _in_zone,
            has_token,
            outcome,
            announced,
            stage,
            _chosen_modes,
            chosen_x,
        )) = cards.get(spell)
        else {
            continue;
        };
        if stage != Some(&stack::CastingStage::AwaitingModeChoice) {
            continue;
        }
        let controller = **controller;
        let mut picked = picked.clone();
        picked.sort_unstable();
        bevy::log::trace!(
            target: "verdigris::700.2a",
            ?spell,
            modes = ?picked,
            "700.2a: the controller announced the mode choice as part of casting the spell"
        );
        let chosen_modes = stack::ChosenModes {
            entries: picked.iter().map(|&mode| stack::ChosenMode { mode, target: None }).collect(),
        };
        commands.entity(spell).insert(chosen_modes.clone()).remove::<stack::CastingStage>();
        continue_casting(
            &mut rejected,
            &mut asks,
            &mut commands,
            &mut failures,
            &answers_param,
            &lookups,
            &zones,
            stack::ContinuingCast {
                spell,
                definition,
                controller,
                owner: *owner,
                has_token,
                outcome,
                announced: announced.cloned(),
                chosen_modes: Some(&chosen_modes),
                chosen_x: chosen_x.map(|chosen| **chosen),
                splice_settled: lookups.spliced.get(spell).is_ok(),
                additional: lookups.additional.get(spell).ok().cloned(),
            },
        );
    }
}

fn take_the_variable_answer(
    mut answers: MessageReader<actions::Answered>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    cards: AskedSpell<'_, '_>,
    lookups: stack::CastLookup<'_, '_>,
    zones: zones::ZoneLookup,
    answers_param: datalog::Answers,
) {
    for answered in answers.read() {
        let actions::Choice::Number(choice) = &answered.choice else {
            continue;
        };
        let actions::Action::ChooseNumber(value) = &answered.answer else {
            continue;
        };
        let spell = choice.source;
        let Ok((
            _,
            definition,
            controller,
            owner,
            _in_zone,
            has_token,
            outcome,
            announced,
            stage,
            chosen_modes,
            _chosen_x,
        )) = cards.get(spell)
        else {
            continue;
        };
        if stage != Some(&stack::CastingStage::AwaitingVariableChoice) {
            continue;
        }
        let controller = **controller;
        bevy::log::trace!(
            target: "verdigris::601.2b",
            ?spell,
            value,
            "601.2b: the controller announced the value of the variable as part of casting the spell"
        );
        commands.entity(spell).insert(stack::ChosenX(*value)).remove::<stack::CastingStage>();
        continue_casting(
            &mut rejected,
            &mut asks,
            &mut commands,
            &mut failures,
            &answers_param,
            &lookups,
            &zones,
            stack::ContinuingCast {
                spell,
                definition,
                controller,
                owner: *owner,
                has_token,
                outcome,
                announced: announced.cloned(),
                chosen_modes,
                chosen_x: Some(*value),
                splice_settled: lookups.spliced.get(spell).is_ok(),
                additional: lookups.additional.get(spell).ok().cloned(),
            },
        );
    }
}

fn untapped_mana_sources(rules: &rules::Rules, controller: players::PlayerId) -> u32 {
    let mut producible = 0u32;
    for entity in rules.entities.iter() {
        let caster_controls = entity.get::<cards::Controller>().is_some_and(|c| **c == controller);
        let on_battlefield = entity.contains::<cards::OnBattlefield>();
        let untapped = !entity.contains::<cards::Tapped>();
        if !(caster_controls && on_battlefield && untapped) {
            continue;
        }
        let characteristics = rules.characteristics(entity.id(), false);
        let has_mana_ability = characteristics
            .subtypes
            .iter_known()
            .any(|subtype| vocabulary::logic::LandType::from_subtype(subtype).is_some())
            || characteristics.activated_abilities.iter().any(|ability| {
                matches!(
                    ability,
                    crate::abilities::ActivatedAbility::Mana { cost, .. }
                        if cost.permanent() == Some(crate::abilities::PermanentActivation::Tap)
                )
            });
        if has_mana_ability {
            producible = producible.saturating_add(1);
        }
    }
    bevy::log::trace!(
        target: "verdigris::601.2b",
        controller = ?controller,
        producible,
        "601.2b: mana the caster could produce at 601.2g, one per untapped mana source"
    );
    producible
}

fn offer_variable_choice(
    commands: &mut Commands,
    asks: &mut MessageWriter<actions::Ask>,
    rules: &rules::Rules,
    cast: &stack::ContinuingCast<'_>,
) -> bool {
    if cast.chosen_x.is_some() || cast.announced.is_some() || cast.definition.cost.variable == 0 {
        return false;
    }
    let spell = cast.spell;
    let controller = cast.controller;
    let in_pool = rules
        .entities
        .get(*controller)
        .ok()
        .and_then(|entity| entity.get::<cards::ManaPool>())
        .map_or(0, |pool| {
            pool.white
                .saturating_add(pool.blue)
                .saturating_add(pool.black)
                .saturating_add(pool.red)
                .saturating_add(pool.green)
                .saturating_add(pool.colorless)
        });
    let producible = untapped_mana_sources(rules, controller);
    let maximum = in_pool.saturating_add(producible);
    if maximum == 0 {
        bevy::log::trace!(
            target: "verdigris::601.2b",
            ?spell,
            "601.2b: no mana in the caster's pool, so the announced value of the variable is 0"
        );
        commands.entity(spell).insert(stack::ChosenX(0));
        return false;
    }
    bevy::log::trace!(
        target: "verdigris::601.2b",
        ?spell,
        in_pool,
        producible,
        maximum,
        "601.2b: the caster announces the value of the variable"
    );
    asks.write(actions::Ask(actions::Choice::Number(
        actions::NumberChoice {
            player: controller,
            source: spell,
            maximum,
        },
    )));
    commands.entity(spell).insert(stack::CastingStage::AwaitingVariableChoice);
    true
}

fn offer_variable_or_splice_choice(
    commands: &mut Commands,
    asks: &mut MessageWriter<actions::Ask>,
    answers: &datalog::Answers,
    failures: &mut ResMut<datalog::TranslationFailures>,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup,
    cast: &stack::ContinuingCast<'_>,
) -> bool {
    offer_variable_choice(commands, asks, &answers.rules, cast)
        || offer_splice_choice(
            commands,
            asks,
            answers,
            failures,
            &lookups.hand_cards,
            zones,
            cast,
        )
}

fn alternatives_for_cast(
    answers: &datalog::Answers,
    definition: &cards::CardDefinition,
    spell: Entity,
    controller: players::PlayerId,
    owner: players::PlayerId,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup,
) -> Vec<terms::ActionCost> {
    let origin = lookups.cast_from.get(spell).ok().map(|cast_from_zone| **cast_from_zone);
    let mut alternatives = alternative_cast_costs(
        answers,
        definition,
        spell,
        controller,
        origin,
        zones.find(HAND, Some(owner)),
        zones.find(GRAVEYARD, Some(owner)),
        zones.find(EXILE, None),
    );
    alternatives.retain(|alternative| alternative.listed.is_none());
    alternatives
}

fn mode_marker_for(
    answers: &datalog::Answers,
    spell: Entity,
    definition: &cards::CardDefinition,
    additional: Option<stack::CastWithAdditionalCosts>,
    chosen_modes: Option<&stack::ChosenModes>,
) -> Option<stack::CastWithAdditionalCosts> {
    merged_mode_marker(
        additional,
        charged_mode_costs(
            answers,
            spell,
            definition,
            &answers.rules.additional_cast_costs(spell),
            chosen_modes,
        ),
    )
}

fn merged_mode_marker(
    additional: Option<stack::CastWithAdditionalCosts>,
    mode_marker: Option<stack::CastWithAdditionalCosts>,
) -> Option<stack::CastWithAdditionalCosts> {
    match (additional, mode_marker) {
        (Some(mut existing), Some(mode)) => {
            existing.paid.extend(mode.paid);
            existing.mana = existing.mana.increased_by(mode.mana);
            existing.parts.extend(mode.parts);
            Some(existing)
        }
        (existing, mode) => existing.or(mode),
    }
}

fn continue_casting(
    rejected: &mut MessageWriter<actions::Rejected>,
    asks: &mut MessageWriter<actions::Ask>,
    commands: &mut Commands,
    failures: &mut ResMut<datalog::TranslationFailures>,
    answers: &datalog::Answers,
    lookups: &stack::CastLookup<'_, '_>,
    zones: &zones::ZoneLookup,
    cast: stack::ContinuingCast<'_>,
) {
    if offer_variable_or_splice_choice(commands, asks, answers, failures, lookups, zones, &cast) {
        return;
    }
    let stack::ContinuingCast {
        spell,
        definition,
        controller,
        owner,
        has_token,
        outcome,
        announced,
        chosen_modes,
        chosen_x,
        splice_settled: _,
        additional,
    } = cast;
    let alternatives = alternatives_for_cast(
        answers, definition, spell, controller, *owner, lookups, zones,
    );
    let announced_alternative =
        announced.map(|stack::CastWithAlternativeCost(alternative)| alternative);
    let mode_marker = mode_marker_for(answers, spell, definition, additional, chosen_modes);
    if let Some(marker) = mode_marker.clone() {
        commands.entity(spell).insert(marker);
    }
    if announced_alternative.is_none()
        && offer_alternative_costs(asks, commands, spell, controller, alternatives.clone())
    {
        return;
    }
    let alternative = announced_alternative.or_else(|| alternatives.into_iter().next());
    let paid_alternative = alternative.as_ref().map(|a| (a.id, a.instance));
    let form_id = paid_alternative;
    let form = form_for_cast(answers, spell, definition, form_id);
    let considered = form.considered_definition(definition);
    let mana = with_announced_x(
        alternative.as_ref().map_or(considered.cost, |alternative| alternative.pay.mana),
        chosen_x,
    );
    let cost_parts = alternative.as_ref().map(|alternative| alternative.pay.parts.clone());
    let target = next_chosen_mode_target(
        answers,
        &considered,
        form,
        chosen_modes,
        spell,
        controller,
        stack::PaidAlternative::Settled(paid_alternative),
        stack::PaidAdditional::Settled(&[]),
    );
    if let Some(alternative) = alternative {
        commands.entity(spell).insert(stack::CastWithAlternativeCost(alternative));
    }
    if offer_additional_costs(
        asks,
        commands,
        spell,
        controller,
        mode_marker,
        &answers.rules.additional_cast_costs(spell),
        cast_from_zone_name(lookups, zones, spell),
    ) {
        return;
    }
    let target = required_target(
        answers,
        target,
        spell,
        controller,
        stack::PaidAlternative::Settled(paid_alternative),
        stack::PaidAdditional::Settled(&[]),
    );
    let Some(target) =
        hold_for_cost_parts_or_payment(commands, spell, cost_parts.as_ref(), target, mana)
    else {
        return;
    };
    ask_first_target_or_refuse(
        commands,
        rejected,
        asks,
        answers,
        failures,
        lookups,
        zones,
        &stack::FirstTargetAsk {
            spell,
            definition,
            controller,
            owner,
            has_token,
            outcome,
            target: &target,
            form,
            paid_alternative: stack::PaidAlternative::Settled(paid_alternative),
            paid_additional: stack::PaidAdditional::Settled(&[]),
        },
    );
}

fn announce_become_target(
    became_target: &mut MessageWriter<Did<events::BecomeTarget>>,
    players: &Query<(), With<players::Player>>,
    spell: Entity,
    targets: &[Entity],
) {
    for chosen in targets {
        let target = if players.get(*chosen).is_ok() {
            terms::ObjectOrPlayer::Player(terms::PlayerId(*chosen))
        } else {
            terms::ObjectOrPlayer::Object(*chosen)
        };
        became_target.write(Did(events::BecomeTarget {
            target,
            targeted_by: spell,
        }));
    }
}

fn fused_after_pick(
    chained: bool,
    form: terms::CastForm,
    previous: &[Entity],
    targets: &[Entity],
    considered: &cards::CardDefinition,
    answers: &datalog::Answers,
    spell: Entity,
    player: players::PlayerId,
) -> (Vec<Entity>, Option<effects::Target>) {
    if !chained {
        return (targets.to_vec(), None);
    }
    let mut merged = previous.to_vec();
    merged.extend(targets.iter().copied());
    let requirements: Vec<effects::Target> = spell_requirements(answers, form, spell, considered)
        .into_iter()
        .filter(|requirement| {
            answers.rules.target_required(
                requirement,
                spell,
                player,
                stack::PaidAlternative::InWorld,
                stack::PaidAdditional::InWorld,
            )
        })
        .collect();
    let next = next_fused_requirement(&requirements, merged.len());
    (merged, next)
}

fn take_the_chosen_targets(
    mut answered_messages: MessageReader<actions::Answered>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut became_target: MessageWriter<Did<events::BecomeTarget>>,
    cards: AskedSpell<'_, '_>,
    additionals: Query<&stack::CastWithAdditionalCosts>,
    players: Query<(), With<players::Player>>,
    copies: Query<(), With<stack::SpellCopy>>,
    previous_targets: Query<&'static stack::ChosenTargets>,
    answers: datalog::Answers,
) {
    for answered in answered_messages.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != TARGET {
            continue;
        }
        let actions::Action::Choose(targets) = &answered.answer else {
            continue;
        };
        let first = targets.first().copied();
        let Some(spell) = choice.source else {
            continue;
        };
        if copies.get(spell).is_ok() {
            continue;
        }
        let Ok((_, definition, _, _, _, _, _, alternative, _, chosen_modes, chosen_x)) =
            cards.get(spell)
        else {
            continue;
        };
        if first.is_none() && chosen_modes.is_some() {
            continue;
        }
        announce_become_target(&mut became_target, &players, spell, targets);
        let form = form_for_cast(
            &answers,
            spell,
            definition,
            alternative.as_ref().map(|alternative| (alternative.id, alternative.instance)),
        );
        let considered = form.considered_definition(definition);
        let (mana, cost_parts) = cast_costs(
            &considered,
            alternative,
            additionals.get(spell).ok(),
            chosen_x.map(|chosen| **chosen),
        );
        let (updated_modes, next_target) = first.map_or((None, None), |first| {
            record_mode_target(
                &answers,
                &considered,
                chosen_modes,
                spell,
                choice.player,
                first,
            )
        });
        let previous = previous_targets
            .get(spell)
            .map_or_else(|_| Vec::new(), |previous| previous.targets.clone());
        let (merged_targets, next_fused) = fused_after_pick(
            chained_targets(&answers, form, spell, &considered),
            form,
            &previous,
            targets,
            &considered,
            &answers,
            spell,
            choice.player,
        );
        let mut entity = commands.entity(spell);
        entity.insert(stack::ChosenTargets {
            targets: merged_targets,
        });
        if let Some(first) = first {
            entity.insert(stack::ChosenTarget(first));
        }
        if record_cost_parts(&mut entity, cost_parts, updated_modes.as_ref()) {
            continue;
        }
        if ask_next_target(
            &mut asks,
            &mut entity,
            spell,
            choice.player,
            next_fused,
            next_target,
            updated_modes.as_ref(),
        ) {
            continue;
        }
        entity.insert((
            stack::CastingStage::AwaitingPayment,
            stack::UnpaidCost {
                mana,
                ..Default::default()
            },
        ));
        if let Some(modes) = updated_modes {
            entity.insert(modes);
        }
    }
}

fn record_cost_parts(
    entity: &mut bevy::prelude::EntityCommands<'_>,
    cost_parts: Vec<stack::UnpaidCastCostPart>,
    updated_modes: Option<&stack::ChosenModes>,
) -> bool {
    if cost_parts.is_empty() {
        return false;
    }
    entity
        .insert((stack::UnpaidCastCostParts {
            parts: cost_parts,
            chosen: Vec::new(),
        },))
        .remove::<stack::CastingStage>();
    if let Some(modes) = updated_modes {
        entity.insert(modes.clone());
    }
    true
}

fn ask_next_target(
    asks: &mut MessageWriter<actions::Ask>,
    entity: &mut bevy::prelude::EntityCommands<'_>,
    spell: Entity,
    player: players::PlayerId,
    next_fused: Option<effects::Target>,
    next_target: Option<effects::Target>,
    updated_modes: Option<&stack::ChosenModes>,
) -> bool {
    if let Some(next_fused) = next_fused {
        bevy::log::trace!(
            target: "verdigris::601.2c",
            ?spell,
            "601.2c/702.102: the next half of the fused spell still needs its target, so it is asked next"
        );
        asks.write(actions::Ask(actions::Choice::Pick(target_choice(
            spell,
            player,
            &next_fused,
        ))));
        entity.insert(stack::CastingStage::AwaitingTargets);
        return true;
    }
    let Some(next_target) = next_target else {
        return false;
    };
    bevy::log::trace!(
        target: "verdigris::700.2c",
        ?spell,
        "700.2c: another chosen mode still needs its target, so it is asked next"
    );
    asks.write(actions::Ask(actions::Choice::Pick(target_choice(
        spell,
        player,
        &next_target,
    ))));
    entity.insert(stack::CastingStage::AwaitingTargets);
    if let Some(modes) = updated_modes {
        entity.insert(modes.clone());
    }
    true
}

fn become_target_triggers(
    mut became_target: MessageReader<Did<events::BecomeTarget>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    for event in became_target.read() {
        queue.push_provided(&**event, sources.iter(), &answers);
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::actions;
    use crate::cards;
    use crate::cost;
    use crate::datalog;
    use crate::effects;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND, LIBRARY, TARGET};
    use vocabulary::terms;

    #[test]
    fn bolt_lists_every_legal_target() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS, FOREST]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.cast(bolt)])?;
        assert_eq!(
            game.target_choice(),
            Some(pick(1).from([bears.into(), *p1, *p2]))
        );
        let actions::Choice::Pick(choice) = game
            .app
            .world()
            .get_resource::<actions::PendingChoice>()
            .and_then(|pending| (**pending).clone())
            .expect("a pending target choice")
        else {
            panic!("expected a pick choice");
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                let spell = choice.source.unwrap();
                assert!(listed.iter().any(|(entity, legality)| *entity == spell
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::NotMatching)
                    )));
            })
            .unwrap();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(legal.actions.iter().any(|(action, legality)| *action
            == actions::Action::Choose(vec![forest.into()])
            && matches!(legality, rules::Legality::Illegal(_))));
        assert!(legal.actions.iter().any(|(action, legality)| *action
            == actions::Action::Choose(vec![bears.into()])
            && *legality == rules::Legality::Legal));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn spell_with_no_legal_target_cannot_be_cast() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([MURDER]).mana_pool(mana![1, B, B]), P2]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let err = game.play([p1.cast(murder)]).unwrap_err();
        let [murder_back] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: murder_back.into()
            })
        );
        assert!(game.moved(murder).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn red_elemental_blast_counters_a_blue_spell_in_its_first_mode() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION, RED_ELEMENTAL_BLAST]).mana_pool(mana![2, U, R]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let [blast] = game.player(p1).cards_in(HAND).exactly::<1>(RED_ELEMENTAL_BLAST)?;
        game.play([p1.cast(divination)])?;
        let [divination_on_stack] = game.stack().exactly::<1>(DIVINATION)?;
        game.play([
            p1.cast(blast).choose_modes(&[0]).targeting(divination_on_stack),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(divination).to(GRAVEYARD).of(p1));
        assert!(game.moved(blast).to(GRAVEYARD).of(p1));
        assert!(game.player(p1).cards_in(HAND).has_no(DIVINATION));
        assert_eq!(game.stack().count(), 0);
        Ok(())
    }

    #[test]
    fn red_elemental_blast_destroys_a_blue_permanent_in_its_second_mode() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([RED_ELEMENTAL_BLAST]).mana_pool(mana![R]),
            P2.battlefield([GLACIAL_STALKER]),
        ]);
        let [blast] = game.player(p1).cards_in(HAND).exactly::<1>(RED_ELEMENTAL_BLAST)?;
        let [stalker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GLACIAL_STALKER)?;
        game.assert_legal_actions_agree()?;
        game.play([
            p1.cast(blast).choose_modes(&[1]).targeting(stalker).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(stalker).to(GRAVEYARD).of(p2));
        assert!(game.moved(blast).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn red_elemental_blast_only_offers_the_destroy_mode_without_a_blue_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([RED_ELEMENTAL_BLAST]).mana_pool(mana![R]),
            P2.battlefield([GLACIAL_STALKER]),
        ]);
        let [blast] = game.player(p1).cards_in(HAND).exactly::<1>(RED_ELEMENTAL_BLAST)?;
        let [stalker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GLACIAL_STALKER)?;
        game.play([p1.cast(blast)])?;
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert_eq!(
            legal
                .actions
                .iter()
                .filter(|(action, _)| matches!(action, actions::Action::ChooseModes(_)))
                .cloned()
                .collect::<Vec<_>>(),
            vec![
                (
                    actions::Action::ChooseModes(vec![0]),
                    rules::Legality::Illegal(vec![rules::Why::NotMatching])
                ),
                (
                    actions::Action::ChooseModes(vec![1]),
                    rules::Legality::Legal
                ),
            ]
        );
        game.assert_legal_actions_agree()?;
        game.act(p1, actions::Action::ChooseModes(vec![0]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::IllegalMode(0)
            })
        );
        game.play([
            TestPlayerActions::of(p1).choose_modes(&[1]).targeting(stalker).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(stalker).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn red_elemental_blast_cannot_be_cast_without_a_blue_spell_or_permanent() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.hand([RED_ELEMENTAL_BLAST]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [blast] = game.player(p1).cards_in(HAND).exactly::<1>(RED_ELEMENTAL_BLAST)?;
        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.iter().any(|(action, legality)| *action
                == actions::Action::cast(blast.into())
                && matches!(legality, rules::Legality::Illegal(_))),
            "700.2a: no mode can be chosen, so the spell is not listed as castable"
        );
        let err = game.play([p1.cast(blast)]).unwrap_err();
        let [blast_back] = game.player(p1).cards_in(HAND).exactly::<1>(RED_ELEMENTAL_BLAST)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: blast_back.into()
            })
        );
        assert!(game.moved(blast).to(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![R]);
        Ok(())
    }

    #[test]
    fn applied_biomancy_with_both_modes_targets_two_creatures_in_printed_order() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([APPLIED_BIOMANCY]).mana_pool(mana![G, U]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [biomancy] = game.player(p1).cards_in(HAND).exactly::<1>(APPLIED_BIOMANCY)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.assert_legal_actions_agree()?;
        game.play([
            p1.cast(biomancy)
                .choose_modes(&[1, 0])
                .targeting(bears_1)
                .targeting(bears_2)
                .pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.pt(bears_1), Some(crate::pt!(3, 3)));
        assert!(game.moved(bears_2).to(HAND).of(p2));
        assert!(game.moved(biomancy).to(GRAVEYARD).of(p1));
        assert_eq!(game.stack().count(), 0);
        Ok(())
    }

    #[test]
    fn applied_biomancy_with_both_modes_can_target_the_same_creature_twice() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([APPLIED_BIOMANCY]).mana_pool(mana![G, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [biomancy] = game.player(p1).cards_in(HAND).exactly::<1>(APPLIED_BIOMANCY)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(biomancy)
                .choose_modes(&[0, 1])
                .targeting(bears)
                .targeting(bears)
                .pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(HAND).of(p2));
        assert!(game.moved(biomancy).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn applied_biomancy_with_only_its_second_mode_returns_a_creature_to_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([APPLIED_BIOMANCY]).mana_pool(mana![G, U]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [biomancy] = game.player(p1).cards_in(HAND).exactly::<1>(APPLIED_BIOMANCY)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(biomancy).choose_modes(&[1]).targeting(bears_2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears_2).to(HAND).of(p2));
        assert_eq!(game.pt(bears_1), Some(crate::pt!(2, 2)));
        assert!(game.moved(biomancy).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn barbed_lightning_entwined_deals_damage_with_both_modes_for_the_entwine_cost() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BARBED_LIGHTNING]).mana_pool(mana![2, R, 2]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [lightning] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.assert_legal_actions_agree()?;
        game.play([p1.cast(lightning).choose_modes(&[0, 1])])?;
        let [on_stack] = game.stack().exactly::<1>(BARBED_LIGHTNING)?;
        let additional = game
            .get::<stack::CastWithAdditionalCosts>(on_stack)
            .expect("702.42a: choosing all modes records the entwine cost as paid");
        assert_eq!(
            additional.paid,
            vec![(terms::KeywordId("702.42a/entwine"), 0)]
        );
        assert_eq!(additional.mana, cost![2]);
        game.play([
            TestPlayerActions::of(p1).targeting(bears).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.life(p2), 17);
        assert_eq!(game.mana_pool(p1), mana![]);
        assert!(game.moved(lightning).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn barbed_lightning_with_one_mode_costs_only_its_mana_cost() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BARBED_LIGHTNING]).mana_pool(mana![2, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [lightning] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(lightning).choose_modes(&[0]).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.life(p2), 20);
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn barbed_lightning_entwined_without_mana_to_pay_returns_the_cast() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BARBED_LIGHTNING]).mana_pool(mana![2, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [lightning] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(lightning)])?;
        let Some(actions::Choice::Modes(choice)) = game.pending_choice() else {
            panic!("702.42a: casting Barbed Lightning asks for its modes");
        };
        assert_eq!(
            choice.count,
            actions::Count { min: 1, max: 2 },
            "702.42a: all modes are offered whatever the pool holds, as kicker is"
        );
        let err = game
            .play([TestPlayerActions::of(p1).choose_modes(&[0, 1]).targeting(bears).targeting(p2)])
            .unwrap_err();
        let [back] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay { spell: back.into() }),
            "601.2h/732.1: an entwined cast that cannot be paid is returned whole"
        );
        assert!(game.card(back).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, R]);
        assert_eq!(game.life(p2), 20);
        game.play([
            p1.cast(back).choose_modes(&[1]).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn barbed_lightning_entwined_tapping_mountains_at_601_2g_pays_for_both_modes() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([MOUNTAIN, MOUNTAIN]).hand([BARBED_LIGHTNING]).mana_pool(mana![2, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [lightning] = game.player(p1).cards_in(HAND).exactly::<1>(BARBED_LIGHTNING)?;
        let [mountain_1, mountain_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(MOUNTAIN)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(lightning).choose_modes(&[0, 1])])?;
        game.play([TestPlayerActions::of(p1).targeting(bears).targeting(p2)])?;
        game.play([
            p1.activate_ability(mountain_1.ability()),
            p1.activate_ability(mountain_2.ability()),
        ])?;
        assert!(game.is_tapped(mountain_1));
        assert!(game.is_tapped(mountain_2));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.life(p2), 17);
        assert_eq!(game.mana_pool(p1), mana![]);
        assert!(game.moved(lightning).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn borrowed_hostility_with_one_mode_costs_only_red_and_gets_plus_three_power() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BORROWED_HOSTILITY]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [hostility] = game.player(p1).cards_in(HAND).exactly::<1>(BORROWED_HOSTILITY)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(hostility).choose_modes(&[0]).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.pt(bears), Some(crate::pt!(5, 2)));
        assert_eq!(game.mana_pool(p1), mana![]);
        assert!(game.moved(hostility).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn borrowed_hostility_with_both_modes_costs_escalate_and_grants_first_strike() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([BORROWED_HOSTILITY]).mana_pool(mana![3, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [hostility] = game.player(p1).cards_in(HAND).exactly::<1>(BORROWED_HOSTILITY)?;
        let [attacker] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(hostility).choose_modes(&[0, 1])])?;
        let [on_stack] = game.stack().exactly::<1>(BORROWED_HOSTILITY)?;
        let additional = game
            .get::<stack::CastWithAdditionalCosts>(on_stack)
            .expect("702.120a: choosing a second mode records the escalate cost as paid");
        assert_eq!(
            additional.paid,
            vec![(terms::KeywordId("702.120a/escalate"), 0)]
        );
        assert_eq!(additional.mana, cost![3]);
        game.play([
            TestPlayerActions::of(p1).targeting(attacker).targeting(attacker).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.pt(attacker), Some(crate::pt!(5, 2)));
        assert_eq!(game.mana_pool(p1), mana![]);
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([attacker]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
            p1.pass_priority(),
            p2.declare_blockers([(blocker, attacker)]),
        ])?;
        game.pass_priority_all()?;
        game.tick();
        assert!(
            game.moved(blocker).to(GRAVEYARD).of(p2),
            "702.7b/702.120a: first strike lets the attacker kill the blocker before it deals damage"
        );
        assert!(game.card(attacker).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.life(p2), 20);
        Ok(())
    }

    #[test]
    fn borrowed_hostility_with_both_modes_without_mana_to_pay_returns_the_cast() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BORROWED_HOSTILITY]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [hostility] = game.player(p1).cards_in(HAND).exactly::<1>(BORROWED_HOSTILITY)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let err = game
            .play([p1.cast(hostility).choose_modes(&[0, 1]).targeting(bears).targeting(bears)])
            .unwrap_err();
        let [back] = game.player(p1).cards_in(HAND).exactly::<1>(BORROWED_HOSTILITY)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay { spell: back.into() }),
            "601.2h/732.1: a cast whose escalate cost cannot be paid is returned whole"
        );
        assert!(game.card(back).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![R]);
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        game.play([
            p1.cast(back).choose_modes(&[0]).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.pt(bears), Some(crate::pt!(5, 2)));
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn collective_resistance_with_three_modes_pays_escalate_twice() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS])
                .hand([COLLECTIVE_RESISTANCE, MURDER])
                .mana_pool(mana![2, G, G, G, B, B]),
            P2.battlefield([DARKSTEEL_MYR, HIGH_GROUND]),
        ]);
        let [resistance] = game.player(p1).cards_in(HAND).exactly::<1>(COLLECTIVE_RESISTANCE)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [splitter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DARKSTEEL_MYR)?;
        let [ground] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(HIGH_GROUND)?;
        game.play([p1.cast(resistance).choose_modes(&[0, 1, 2])])?;
        let [on_stack] = game.stack().exactly::<1>(COLLECTIVE_RESISTANCE)?;
        let additional = game
            .get::<stack::CastWithAdditionalCosts>(on_stack)
            .expect("702.120a: three modes record the escalate cost as paid twice");
        assert_eq!(
            additional.paid,
            vec![
                (terms::KeywordId("702.120a/escalate"), 0),
                (terms::KeywordId("702.120a/escalate"), 0),
            ]
        );
        assert_eq!(additional.mana, cost![G, G]);
        game.play([
            TestPlayerActions::of(p1)
                .targeting(splitter)
                .targeting(ground)
                .targeting(bears)
                .pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(
            game.card(splitter).is_in(BATTLEFIELD).of(p2),
            "702.120a/702.9b: Darksteel Myr is indestructible, so the first mode's destroy does nothing to it"
        );
        assert!(game.moved(ground).to(GRAVEYARD).of(p2));
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![1, B, B]);
        game.play([
            p1.cast(murder).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(
            game.card(bears).is_in(BATTLEFIELD).of(p1),
            "702.120a/702.9b: the third mode's indestructible stops Murder"
        );
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn explosive_derailment_with_one_mode_pays_that_modes_cost_and_deals_four_damage() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([EXPLOSIVE_DERAILMENT]).mana_pool(mana![2, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(derailment).choose_modes(&[0])])?;
        let [on_stack] = game.stack().exactly::<1>(EXPLOSIVE_DERAILMENT)?;
        let additional = game
            .get::<stack::CastWithAdditionalCosts>(on_stack)
            .expect("702.172a: choosing the first mode records its spree cost as paid");
        assert_eq!(
            additional.paid,
            vec![(terms::KeywordId("702.172a/spree"), 0)]
        );
        assert_eq!(additional.mana, cost![2]);
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.mana_pool(p1), mana![]);
        assert!(game.moved(derailment).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn explosive_derailment_with_both_modes_pays_both_modes_costs_and_destroys_the_artifact()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([EXPLOSIVE_DERAILMENT]).mana_pool(mana![4, R]),
            P2.battlefield([GRIZZLY_BEARS, BONESPLITTER]),
        ]);
        let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [splitter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        game.play([p1.cast(derailment).choose_modes(&[0, 1])])?;
        let [on_stack] = game.stack().exactly::<1>(EXPLOSIVE_DERAILMENT)?;
        let additional = game
            .get::<stack::CastWithAdditionalCosts>(on_stack)
            .expect("702.172a: choosing both modes records each spree cost as paid");
        assert_eq!(
            additional.paid,
            vec![
                (terms::KeywordId("702.172a/spree"), 0),
                (terms::KeywordId("702.172a/spree"), 0),
            ]
        );
        assert_eq!(additional.mana, cost![4]);
        game.play([
            TestPlayerActions::of(p1).targeting(bears).targeting(splitter).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.moved(splitter).to(GRAVEYARD).of(p2));
        assert_eq!(game.mana_pool(p1), mana![]);
        assert!(game.moved(derailment).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn explosive_derailment_without_mana_for_the_chosen_modes_returns_the_cast() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([EXPLOSIVE_DERAILMENT]).mana_pool(mana![2, R]),
            P2.battlefield([GRIZZLY_BEARS, BONESPLITTER]),
        ]);
        let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [splitter] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        let err = game
            .play([p1.cast(derailment).choose_modes(&[0, 1]).targeting(bears).targeting(splitter)])
            .unwrap_err();
        let [back] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay { spell: back.into() }),
            "601.2h/732.1: a cast whose spree costs cannot be paid is returned whole"
        );
        assert!(game.card(back).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, R]);
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        assert!(game.card(splitter).is_in(BATTLEFIELD).of(p2));
        game.play([
            p1.cast(back).choose_modes(&[0]).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn explosive_derailment_with_no_modes_chosen_is_refused() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([EXPLOSIVE_DERAILMENT]).mana_pool(mana![2, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [derailment] = game.player(p1).cards_in(HAND).exactly::<1>(EXPLOSIVE_DERAILMENT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let err = game.play([p1.cast(derailment).choose_modes(&[])]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::TooFew { min: 1 }
            }),
            "702.172a: spree means choose one or more modes, so zero modes is refused"
        );
        game.play([
            TestPlayerActions::of(p1).choose_modes(&[0]).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn thunder_magic_with_the_cheap_mode_pays_only_the_base_cost_and_deals_two_damage() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([THUNDER_MAGIC]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [thunder_magic] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(thunder_magic).choose_modes(&[0])])?;
        let [on_stack] = game.stack().exactly::<1>(THUNDER_MAGIC)?;
        let additional = game
            .get::<stack::CastWithAdditionalCosts>(on_stack)
            .expect("702.183a: choosing the first mode records its tiered cost as paid");
        assert_eq!(
            additional.paid,
            vec![(terms::KeywordId("702.183a/tiered"), 0)]
        );
        assert_eq!(additional.mana, cost![]);
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.mana_pool(p1), mana![]);
        assert!(game.moved(thunder_magic).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn thunder_magic_with_the_expensive_mode_pays_that_modes_cost_and_deals_eight_damage()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([THUNDER_MAGIC]).mana_pool(mana![5, R, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [thunder_magic] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(thunder_magic).choose_modes(&[2])])?;
        let [on_stack] = game.stack().exactly::<1>(THUNDER_MAGIC)?;
        let additional = game
            .get::<stack::CastWithAdditionalCosts>(on_stack)
            .expect("702.183a: choosing the third mode records its tiered cost as paid");
        assert_eq!(
            additional.paid,
            vec![(terms::KeywordId("702.183a/tiered"), 0)]
        );
        assert_eq!(additional.mana, cost![5, R]);
        game.play([
            TestPlayerActions::of(p1).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.mana_pool(p1), mana![]);
        assert!(game.moved(thunder_magic).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn thunder_magic_without_mana_for_the_chosen_mode_returns_the_cast() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([THUNDER_MAGIC]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [thunder_magic] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let err =
            game.play([p1.cast(thunder_magic).choose_modes(&[1]).targeting(bears)]).unwrap_err();
        let [back] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay { spell: back.into() }),
            "601.2h/732.1: a cast whose tiered cost cannot be paid is returned whole"
        );
        assert!(game.card(back).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![R]);
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        game.play([
            p1.cast(back).choose_modes(&[0]).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn thunder_magic_with_two_modes_chosen_is_refused() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([THUNDER_MAGIC]).mana_pool(mana![R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [thunder_magic] = game.player(p1).cards_in(HAND).exactly::<1>(THUNDER_MAGIC)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let err = game.play([p1.cast(thunder_magic).choose_modes(&[0, 1])]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::TooMany { max: 1 }
            }),
            "702.183a: tiered means choose one, so two modes is refused"
        );
        game.play([
            TestPlayerActions::of(p1).choose_modes(&[0]).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    #[ignore = "known bug: with a blue spell on the stack, assert_legal_actions_agree fails because the stack spell is listed as a Play/Cast candidate and trying its Illegal cast changes state (it starts a new cast of that spell and destroys the stack spell); expected: an Illegal action is rejected without changing state, and a spell already on the stack is not offered as a cast from hand (601.2a, not-in-hand); fix: do not list stack spell objects as Play/Cast candidates, or reject a Cast whose spell is not in a castable zone before creating a new spell object"]
    fn red_elemental_blast_listing_agrees_while_a_blue_spell_is_on_the_stack() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.hand([DIVINATION, RED_ELEMENTAL_BLAST]).mana_pool(mana![2, U, R]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let [blast] = game.player(p1).cards_in(HAND).exactly::<1>(RED_ELEMENTAL_BLAST)?;
        game.play([p1.cast(divination)])?;
        let [divination_on_stack] = game.stack().exactly::<1>(DIVINATION)?;
        let _ = (blast, divination_on_stack);
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    #[ignore = "known bug: with a blue spell on the stack, assert_legal_actions_agree fails because the stack spell is listed as a Play/Cast candidate and trying its Illegal cast changes state (it starts a new cast of that spell and destroys the stack spell); expected: an Illegal action is rejected without changing state, and a spell already on the stack is not offered as a cast from hand (601.2a, not-in-hand); fix: do not list stack spell objects as Play/Cast candidates, or reject a Cast whose spell is not in a castable zone before creating a new spell object"]
    fn gainsay_listing_agrees_while_a_blue_spell_is_on_the_stack() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.hand([DIVINATION, GAINSAY]).mana_pool(mana![2, U, U, U]),
            P2,
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let [gainsay] = game.player(p1).cards_in(HAND).exactly::<1>(GAINSAY)?;
        game.play([p1.cast(divination)])?;
        let _ = gainsay;
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn doom_blade_lists_only_nonblack_creatures() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE, SEA_KINGS_BLESSING]).mana_pool(mana![1, B, U]),
            P2.battlefield([GRIZZLY_BEARS, WALKING_CORPSE, WALKING_CORPSE]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [blessing] = game.player(p1).cards_in(HAND).exactly::<1>(SEA_KINGS_BLESSING)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [corpse_recoloured, corpse_black] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(WALKING_CORPSE)?;
        game.play([
            p1.cast(blessing).targeting(corpse_recoloured).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.cast(blade)])?;
        assert_eq!(
            game.target_choice(),
            Some(pick(1).from([bears.into(), corpse_recoloured.into()]))
        );
        let actions::Choice::Pick(choice) = game
            .app
            .world()
            .get_resource::<actions::PendingChoice>()
            .and_then(|pending| (**pending).clone())
            .expect("a pending target choice")
        else {
            panic!("expected a pick choice");
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *corpse_recoloured
                        && *legality == rules::Legality::Legal)
                );
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *corpse_black
                        && matches!(
                            legality,
                            rules::Legality::Illegal(reasons)
                            if reasons.contains(&rules::Why::NotMatching)
                        ))
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn doom_blade_rejects_a_black_creature_as_target() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
            P2.battlefield([GRIZZLY_BEARS, WALKING_CORPSE]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [corpse] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
        let err = game.play([p1.cast(blade).targeting(corpse)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(corpse.into())
            })
        );
        Ok(())
    }

    #[test]
    fn doom_blade_cannot_be_cast_with_only_black_creatures() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
            P2.battlefield([WALKING_CORPSE]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let err = game.play([p1.cast(blade)]).unwrap_err();
        let [blade_back] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: blade_back.into()
            })
        );
        assert!(game.moved(blade).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn cancel_cannot_target_a_permanent() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, CANCEL]).mana_pool(mana![1, U, U, R]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [cancel] = game.player(p1).cards_in(HAND).exactly::<1>(CANCEL)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(bolt).targeting(p2), p1.cast(cancel)])?;

        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        assert_eq!(
            game.target_choice(),
            Some(pick(1).from([bolt_on_stack.into()]))
        );
        let actions::Choice::Pick(choice) = game
            .app
            .world()
            .get_resource::<actions::PendingChoice>()
            .and_then(|pending| (**pending).clone())
            .expect("a pending target choice")
        else {
            panic!("expected a pick choice");
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                let spell = choice.source.unwrap();
                assert!(listed.iter().any(|(entity, legality)| *entity == spell
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::NotMatching)
                    )));
            })
            .unwrap();

        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(bears.into())
            })
        );
        Ok(())
    }

    #[test]
    fn essence_scatter_cannot_target_a_noncreature_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.hand([ESSENCE_SCATTER]).mana_pool(mana![1, U]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [scatter] = game.player(p2).cards_in(HAND).exactly::<1>(ESSENCE_SCATTER)?;

        let err = game
            .play([
                p1.cast(bolt).targeting(p2).pass_priority(),
                p2.cast(scatter),
            ])
            .unwrap_err();

        let [scatter_back] = game.player(p2).cards_in(HAND).exactly::<1>(ESSENCE_SCATTER)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: scatter_back.into()
            })
        );
        assert!(game.moved(scatter).to(HAND).of(p2));
        assert!(game.stack().has(LIGHTNING_BOLT));
        Ok(())
    }

    #[test]
    fn essence_scatter_can_counter_a_face_down_spell() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3]),
            P2.hand([ESSENCE_SCATTER]).mana_pool(mana![1, U]),
        ]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        let [scatter] = game.player(p2).cards_in(HAND).exactly::<1>(ESSENCE_SCATTER)?;
        game.play([p1.cast_in_form(cavern, morph).pass_priority()])?;
        let [on_stack] = game.stack().exactly::<1>(ZOETIC_CAVERN)?;
        game.play([
            p2.cast(scatter).targeting(on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(
            game.moved(cavern).to(GRAVEYARD).of(p1),
            "708.4: it is a creature spell"
        );
        assert!(game.moved(scatter).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn negate_cannot_counter_a_face_down_creature_spell() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3]),
            P2.hand([NEGATE]).mana_pool(mana![1, U]),
        ]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        let [negate] = game.player(p2).cards_in(HAND).exactly::<1>(NEGATE)?;
        game.play([p1.cast_in_form(cavern, morph).pass_priority()])?;
        let err = game.play([p2.cast(negate)]).unwrap_err();
        let [negate_back] = game.player(p2).cards_in(HAND).exactly::<1>(NEGATE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: negate_back.into()
            }),
            "708.4: a face-down spell is a creature spell, not a noncreature spell"
        );
        assert!(game.moved(negate).to(HAND).of(p2));
        assert!(game.stack().has(ZOETIC_CAVERN));
        Ok(())
    }

    #[test]
    fn gainsay_cannot_counter_a_face_down_glacial_stalker_but_counters_it_face_up() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GLACIAL_STALKER, GLACIAL_STALKER]).mana_pool(mana![9, U, U]),
            P2.hand([GAINSAY, GAINSAY]).mana_pool(mana![1, U]),
        ]);
        let [stalker_down, stalker_up] =
            game.player(p1).cards_in(HAND).exactly::<2>(GLACIAL_STALKER)?;
        let [gainsay_down, gainsay_up] = game.player(p2).cards_in(HAND).exactly::<2>(GAINSAY)?;
        game.play([p1.cast_in_form(stalker_down, morph).pass_priority()])?;
        let err = game.play([p2.cast(gainsay_down)]).unwrap_err();
        assert!(
            matches!(
                err.rejection(),
                Some(&actions::Rejected::NoLegalTargets { .. })
            ),
            "708.4: a face-down spell has no colour, so it is not a blue spell"
        );
        assert_eq!(
            game.player(p2).cards_in(HAND).matching(GAINSAY).len(),
            2,
            "the rejected Gainsay stays in hand (and costs no mana)"
        );
        assert!(game.stack().has(GLACIAL_STALKER));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        game.play([p1.cast(stalker_up).pass_priority()])?;
        let [on_stack] = game.stack().exactly::<1>(GLACIAL_STALKER)?;
        game.play([
            p2.cast(gainsay_up).targeting(on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(
            game.moved(stalker_up).to(GRAVEYARD).of(p1),
            "face up, Glacial Stalker is blue and its spell is countered"
        );
        assert!(game.moved(gainsay_up).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn negate_cannot_target_a_creature_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2.hand([NEGATE]).mana_pool(mana![1, U]),
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [negate] = game.player(p2).cards_in(HAND).exactly::<1>(NEGATE)?;

        let err = game.play([p1.cast(bears).pass_priority(), p2.cast(negate)]).unwrap_err();

        let [negate_back] = game.player(p2).cards_in(HAND).exactly::<1>(NEGATE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: negate_back.into()
            })
        );
        assert!(game.moved(negate).to(HAND).of(p2));
        assert!(game.stack().has(GRIZZLY_BEARS));
        Ok(())
    }

    #[test]
    fn dispel_cannot_target_a_sorcery_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIVINATION]).mana_pool(mana![2, U]),
            P2.hand([DISPEL]).mana_pool(mana![U]),
        ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let [dispel] = game.player(p2).cards_in(HAND).exactly::<1>(DISPEL)?;

        let err = game.play([p1.cast(divination).pass_priority(), p2.cast(dispel)]).unwrap_err();

        let [dispel_back] = game.player(p2).cards_in(HAND).exactly::<1>(DISPEL)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: dispel_back.into()
            })
        );
        assert!(game.moved(dispel).to(HAND).of(p2));
        assert!(game.stack().has(DIVINATION));
        Ok(())
    }

    #[test]
    fn any_target_in_multiplayer() -> TestResult {
        let (mut game, [p1, p2, p3, p4]) =
            MockGame::new([P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]), P2, P3, P4]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt)])?;
        assert_eq!(
            game.target_choice(),
            Some(pick(1).from([*p1, *p2, *p3, *p4]))
        );
        Ok(())
    }

    #[test]
    fn an_opponent_cannot_target_a_creature_with_hexproof() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]),
            P2.hand([RANGERS_GUILE])
                .mana_pool(mana![G])
                .battlefield([GLADECOVER_SCOUT, GRIZZLY_BEARS]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [guile] = game.player(p2).cards_in(HAND).exactly::<1>(RANGERS_GUILE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.pass_priority(),
            p2.cast(guile).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.card(bears).is_in(BATTLEFIELD).of(p2));
        game.tick();

        let err = game.play([p1.cast(blade)]).unwrap_err();
        let [blade_back] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: blade_back.into()
            })
        );
        assert!(game.moved(blade).to(HAND).of(p1));
        let choice = actions::PickChoice {
            id: TARGET,
            player: p1.id,
            source: Some(blade_back.into()),
            among: actions::Candidates::Matching {
                filter: effects::nonblack_creature() & !effects::Filter::source(),
                context: events::AbilityContext {
                    spell_or_ability: blade_back.into(),
                },
                check: actions::CandidateCheck::BecomeTarget,
            },
            count: actions::Count::exactly(1),
            ordered: false,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                assert!(listed.iter().any(|(entity, legality)| *entity == *bears
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::Restriction(
                            keywords::hexproof::CANT_BE_TARGETED
                        ))
                    )));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn an_opponent_cannot_target_a_creature_with_hexproof_from_black() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE, LIGHTNING_BOLT]).mana_pool(mana![1, B, R]),
            P2.battlefield([KNIGHT_OF_GRACE, GRIZZLY_BEARS]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(KNIGHT_OF_GRACE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(blade).targeting(bears)])?;
        let [blade_on_stack] = game.stack().exactly::<1>(DOOM_BLADE)?;
        let choice = actions::PickChoice {
            id: TARGET,
            player: p1.id,
            source: Some(*blade_on_stack),
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *blade_on_stack,
                },
                check: actions::CandidateCheck::BecomeTarget,
            },
            count: actions::Count::exactly(1),
            ordered: false,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                assert!(listed.iter().any(|(entity, legality)| *entity == *knight
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::Restriction(
                            keywords::hexproof::CANT_BE_TARGETED
                        ))
                    )));
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *bears
                        && *legality == rules::Legality::Legal)
                );
            })
            .unwrap();
        game.play([p1.cast(bolt).targeting(bears)])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        let red_choice = actions::PickChoice {
            id: TARGET,
            player: p1.id,
            source: Some(*bolt_on_stack),
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *bolt_on_stack,
                },
                check: actions::CandidateCheck::BecomeTarget,
            },
            count: actions::Count::exactly(1),
            ordered: false,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &red_choice, red_choice.player)
                        .unwrap();
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *knight
                        && *legality == rules::Legality::Legal),
                    "a non-black spell can target hexproof from black"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn white_knight_has_protection_from_black() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]),
            P2.battlefield([WHITE_KNIGHT, GRIZZLY_BEARS]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(murder).targeting(bears)])?;
        let [murder_on_stack] = game.stack().exactly::<1>(MURDER)?;
        let choice = actions::PickChoice {
            id: TARGET,
            player: p1.id,
            source: Some(*murder_on_stack),
            among: actions::Candidates::Matching {
                filter: effects::creature(),
                context: events::AbilityContext {
                    spell_or_ability: *murder_on_stack,
                },
                check: actions::CandidateCheck::BecomeTarget,
            },
            count: actions::Count::exactly(1),
            ordered: false,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *knight
                        && matches!(
                            legality,
                            rules::Legality::Illegal(reasons)
                            if reasons.contains(&rules::Why::Restriction(
                                keywords::protection::CANT_BE_TARGETED
                            ))
                        )),
                    "a black spell cannot target the White Knight"
                );
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *bears
                        && *legality == rules::Legality::Legal),
                    "the same spell can still target an unprotected creature"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_black_spell_cannot_target_a_creature_with_protection_from_black() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]),
            P2.battlefield([WHITE_KNIGHT]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;

        let err = game.play([p1.cast(murder).targeting(knight)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(knight.into()),
            })
        );
        Ok(())
    }

    #[test]
    #[ignore = "known bug: Murder with only a White Knight to target is listed as a legal cast and rejected only at the target choice, because the listing sees no colour for a stack spell; expected: 702.16b (with 601.2c) — no legal target, so the cast is not listed; fix: read an on-stack spell's colours from Rules::characteristics in entity_facts, as its card types already are"]
    fn murder_with_only_a_protected_creature_is_not_listed_as_castable() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.hand([MURDER]).mana_pool(mana![1, B, B]),
            P2.battlefield([WHITE_KNIGHT]),
        ]);
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        let err = game.play([p1.cast(murder)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: murder.into()
            }),
            "702.16b: a permanent with protection can’t be targeted by spells with the stated quality"
        );
        assert!(game.moved(murder).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn a_controller_can_target_their_own_creature_with_hexproof() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE, DOOM_BLADE, DOOM_BLADE])
                .mana_pool(mana![3, B, B, B])
                .battlefield([GLADECOVER_SCOUT, KNIGHT_OF_GRACE]),
            P2.battlefield([TEST_HEXPROOF_WAIVER, TEST_HEXPROOF_WAIVER, GLADECOVER_SCOUT]),
        ]);
        let [blade_first, blade_for_scout, blade_second] =
            game.player(p1).cards_in(HAND).exactly::<3>(DOOM_BLADE)?;
        let [scout] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLADECOVER_SCOUT)?;
        let [knight] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KNIGHT_OF_GRACE)?;
        let [waiver_first, waiver_second] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(TEST_HEXPROOF_WAIVER)?;
        let [plain] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GLADECOVER_SCOUT)?;
        game.play([p1.cast(blade_first)])?;
        let actions::Choice::Pick(first_choice) = game
            .app
            .world()
            .get_resource::<actions::PendingChoice>()
            .and_then(|pending| (**pending).clone())
            .expect("a pending target choice")
        else {
            panic!("expected a pick choice")
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &first_choice, first_choice.player)
                        .unwrap();
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *waiver_first
                        && *legality == rules::Legality::Legal)
                );
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *knight
                        && *legality == rules::Legality::Legal),
                    "a controller's own black spell can target hexproof from black"
                );
                assert!(listed.iter().any(|(entity, legality)| *entity == *plain
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::Restriction(
                            keywords::hexproof::CANT_BE_TARGETED
                        ))
                    )));
            })
            .unwrap();
        game.play([TestPlayerActions::of(p1).targeting(waiver_first)])?;
        game.play([
            p1.cast(blade_for_scout).targeting(scout).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [scout_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(GLADECOVER_SCOUT)?;
        let [blade_buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DOOM_BLADE)?;
        game.play([p1.arrange_graveyard([scout_buried, blade_buried])])?;
        game.play([p1.cast(blade_second)])?;
        let actions::Choice::Pick(second_choice) = game
            .app
            .world()
            .get_resource::<actions::PendingChoice>()
            .and_then(|pending| (**pending).clone())
            .expect("a pending target choice")
        else {
            panic!("expected a pick choice")
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed = datalog::Solver::pick_candidates(
                    &answers,
                    &second_choice,
                    second_choice.player,
                )
                .unwrap();
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *waiver_second
                        && *legality == rules::Legality::Legal)
                );
                assert!(listed.iter().any(|(entity, legality)| *entity == *plain
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::Restriction(
                            keywords::hexproof::CANT_BE_TARGETED
                        ))
                    )));
            })
            .unwrap();
        game.play([TestPlayerActions::of(p1).targeting(waiver_second)])?;
        assert!(game.moved(scout).to(GRAVEYARD).of(p1));
        assert!(game.moved(blade_for_scout).to(GRAVEYARD).of(p1));
        let [_waiver_first, _waiver_second] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(TEST_HEXPROOF_WAIVER)?;
        Ok(())
    }

    #[test]
    fn an_untranslatable_waiver_answers_in_datalog_for_its_own_pair() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DOOM_BLADE]).mana_pool(mana![1, B]).battlefield([FOREST]),
            P2.battlefield([TEST_HEXPROOF_COMPOUND_WAIVER, GLADECOVER_SCOUT]),
        ]);
        let [blade] = game.player(p1).cards_in(HAND).exactly::<1>(DOOM_BLADE)?;
        let [waiver] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_HEXPROOF_COMPOUND_WAIVER)?;
        let [plain] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GLADECOVER_SCOUT)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.activate_ability(forest.ability())])?;
        game.play([p1.cast(blade)])?;
        let actions::Choice::Pick(choice) = game
            .app
            .world()
            .get_resource::<actions::PendingChoice>()
            .and_then(|pending| (**pending).clone())
            .expect("a pending target choice")
        else {
            panic!("expected a pick choice")
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                assert!(
                    listed.iter().any(|(entity, legality)| *entity == *waiver
                        && *legality == rules::Legality::Legal)
                );
                assert!(listed.iter().any(|(entity, legality)| *entity == *plain
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::Restriction(
                            keywords::hexproof::CANT_BE_TARGETED
                        ))
                    )));
            })
            .unwrap();
        game.play([TestPlayerActions::of(p1).targeting(waiver)])?;
        let [_blade_on_stack] = game.stack().exactly::<1>(DOOM_BLADE)?;
        let [_waiver] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TEST_HEXPROOF_COMPOUND_WAIVER)?;
        let [_plain] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GLADECOVER_SCOUT)?;
        Ok(())
    }

    #[test]
    fn an_opponent_cannot_target_a_player_with_hexproof() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2.battlefield([LEYLINE_OF_SANCTITY]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.cast(bolt)])?;
        assert_eq!(game.target_choice(), Some(pick(1).from([*p1])));
        let actions::Choice::Pick(choice) = game
            .app
            .world()
            .get_resource::<actions::PendingChoice>()
            .and_then(|pending| (**pending).clone())
            .expect("a pending target choice")
        else {
            panic!("expected a pick choice");
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                let listed =
                    datalog::Solver::pick_candidates(&answers, &choice, choice.player).unwrap();
                assert!(listed.iter().any(
                    |(entity, legality)| *entity == *p1 && *legality == rules::Legality::Legal
                ));
                assert!(listed.iter().any(|(entity, legality)| *entity == *p2
                    && matches!(
                        legality,
                        rules::Legality::Illegal(reasons)
                        if reasons.contains(&rules::Why::Restriction(
                            keywords::hexproof::CANT_BE_TARGETED
                        ))
                    )));
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_controller_can_target_themself_with_hexproof() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1,
            P2.battlefield([LEYLINE_OF_SANCTITY]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.pass_priority(),
            p2.cast(bolt).targeting(p2).end_turn(),
            p1.end_turn(),
        ])?;
        assert_eq!(game.life(p2), 17);
        Ok(())
    }

    #[test]
    fn a_creature_with_shroud_cannot_be_targeted_by_its_controller() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.hand([GIANT_GROWTH]).mana_pool(mana![G]).battlefield([HUMBLE_BUDOKA]),
            P2,
        ]);
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [budoka] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HUMBLE_BUDOKA)?;

        let err = game.play([p1.cast(growth).targeting(budoka)]).unwrap_err();
        let [growth_back] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: growth_back.into()
            })
        );
        assert!(game.moved(growth).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn an_opponent_cannot_target_a_creature_with_shroud() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([HUMBLE_BUDOKA, GRIZZLY_BEARS]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [budoka] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HUMBLE_BUDOKA)?;

        let err = game.play([p1.pass_priority(), p2.cast(bolt).targeting(budoka)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p2.id,
                why: actions::ChoiceWhy::NotAllowed(budoka.into())
            })
        );
        Ok(())
    }

    #[test]
    fn ward_counters_an_opponents_spell_unless_that_player_pays() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TOMAKUL_HONOR_GUARD, FOREST]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [tomakul] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOMAKUL_HONOR_GUARD)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.pass_priority(), p2.cast(bolt).targeting(tomakul)])?;
        assert!(game.stack().has_trigger(TOMAKUL_HONOR_GUARD.trigger()));
        assert_eq!(game.stack().count(), 2);

        game.play([p2.pass_priority(), p1.pass_priority()])?;

        assert!(
            game.pending_choice().is_none(),
            "608.2d: only P2 can pay, and P2 has no mana source"
        );
        assert!(game.moved(bolt).to(GRAVEYARD).of(p2));
        assert!(game.card(tomakul).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.life(p1), 20);
        assert!(!game.is_tapped(forest));
        Ok(())
    }

    #[test]
    fn ward_resolves_the_spell_when_that_player_pays() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TOMAKUL_HONOR_GUARD]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([FOREST, FOREST]),
        ]);
        let [tomakul] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TOMAKUL_HONOR_GUARD)?;
        let [forest_one, forest_two] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.pass_priority(), p2.cast(bolt).targeting(tomakul)])?;
        assert!(game.stack().has_trigger(TOMAKUL_HONOR_GUARD.trigger()));
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        game.play([p2.accept()])?;
        assert_eq!(game.mana_pool(p2), cards::ManaPool::EMPTY);
        assert!(!game.is_tapped(forest_one));

        game.play([p2.activate_ability(forest_one.ability())])?;
        game.play([p2.activate_ability(forest_two.ability())])?;
        assert!(game.is_tapped(forest_one));
        assert!(game.is_tapped(forest_two));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(tomakul).to(GRAVEYARD).of(p1));
        assert!(game.moved(bolt).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn disguise_ward_counters_an_opponents_bolt_unless_that_player_pays() -> TestResult {
        let disguise = vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId(
            "702.168a/disguise",
        ));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![3]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast_in_form(alley, disguise).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );

        game.play([p1.pass_priority(), p2.cast(bolt).targeting(on_battlefield)])?;
        assert_eq!(
            game.stack().count(),
            2,
            "702.21a: the listed ward triggered on the face-down permanent"
        );

        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(
            game.pending_choice().is_none(),
            "608.2d: P2 has no mana source to pay {{2}}"
        );
        assert!(
            game.moved(bolt).to(GRAVEYARD).of(p2),
            "the Bolt was countered"
        );
        assert!(
            game.player(p1).cards_in(BATTLEFIELD).has(ALLEY_ASSAILANT),
            "Alley Assailant survives face down"
        );
        assert_eq!(game.life(p1), 20, "no damage was dealt");
        Ok(())
    }

    #[test]
    fn disguise_ward_resolves_the_bolt_when_that_player_pays() -> TestResult {
        let disguise = vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId(
            "702.168a/disguise",
        ));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![3]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([FOREST, FOREST]),
        ]);
        let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [forest_one, forest_two] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
        game.play([
            p1.cast_in_form(alley, disguise).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );

        game.play([p1.pass_priority(), p2.cast(bolt).targeting(on_battlefield)])?;
        assert_eq!(game.stack().count(), 2, "702.21a: ward triggered");
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        game.play([p2.accept()])?;
        assert_eq!(game.mana_pool(p2), cards::ManaPool::EMPTY);
        assert!(!game.is_tapped(forest_one));

        game.play([p2.activate_ability(forest_one.ability())])?;
        game.play([p2.activate_ability(forest_two.ability())])?;
        assert!(game.is_tapped(forest_one));
        assert!(game.is_tapped(forest_two));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has(ALLEY_ASSAILANT),
            "the paid-for Bolt resolves and kills the 2/2"
        );
        assert!(game.moved(bolt).to(GRAVEYARD).of(p2));
        assert_eq!(
            game.life(p1),
            20,
            "the Bolt targeted the creature, not its controller"
        );
        Ok(())
    }

    #[test]
    fn casting_a_flashback_spell_from_graveyard_pays_flashback_cost() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.graveyard([THINK_TWICE]).mana_pool(mana![2, U]), P2]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        let err = game.play([p1.cast(think_twice)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: think_twice.into()
            }),
            "601.3e: a Normal cast from the graveyard is refused; only the announced flashback form may cast it"
        );
        assert!(game.card(think_twice).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, U]);
        let err = game
            .play([p1.cast_in_form(
                think_twice,
                terms::CastForm::Alternative(terms::KeywordId("702.185a/warp"), 0),
            )])
            .unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: think_twice.into()
            })
        );
        assert!(game.card(think_twice).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![2, U]);
        game.play([p1.cast_in_form(
            think_twice,
            terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
        )])?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        let [on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("flashback cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.34a/flashback"));
        assert_eq!(alternative.from, Some(terms::ZoneName::Graveyard));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.moved(think_twice).to(EXILE).of(p1));
        assert!(!game.card(think_twice).is_in(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn casting_in_the_warp_form_pays_warp_without_being_asked_again() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.hand([BYGONE_COLOSSUS]).mana_pool(mana![12]), P2]);
        let [colossus] = game.player(p1).cards_in(HAND).exactly::<1>(BYGONE_COLOSSUS)?;
        game.play([p1.cast_in_form(
            colossus,
            terms::CastForm::Alternative(terms::KeywordId("702.185a/warp"), 0),
        )])?;
        assert!(
            game.pending_choice().is_none(),
            "601.2b: the announced warp form is not re-asked"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![9],
            "the {{3}} warp cost, not the {{9}} mana cost"
        );
        let [on_stack] = game.stack().exactly::<1>(BYGONE_COLOSSUS)?;
        let alternative = game
            .app
            .world()
            .get::<stack::CastWithAlternativeCost>(*on_stack)
            .cloned()
            .expect("warp cast should be marked with its alternative cost");
        assert_eq!(alternative.id, terms::KeywordId("702.185a/warp"));
        assert_eq!(alternative.from, Some(terms::ZoneName::Hand));
        Ok(())
    }

    #[test]
    fn casting_a_flashback_spell_from_graveyard_without_enough_mana_returns_it_to_graveyard()
    -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.graveyard([THINK_TWICE]).mana_pool(mana![1, U]), P2]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        let err = game.play([p1.cast(think_twice)]).unwrap_err();
        let [think_twice_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: think_twice_back.into()
            }),
            "601.3e: a Normal cast from the graveyard is refused before the cost is ever reached"
        );
        assert!(game.card(think_twice).is_in(GRAVEYARD).of(p1));
        let err = game
            .play([p1.cast_in_form(
                think_twice_back,
                terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
            )])
            .unwrap_err();
        let [think_twice_back] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: think_twice_back.into()
            }),
            "the announced flashback cost cannot be paid, so the cast is returned, not cast for its mana cost"
        );
        assert_eq!(game.mana_pool(p1), mana![1, U]);
        Ok(())
    }

    #[test]
    fn casting_a_flashback_spell_from_graveyard_and_countering_it_exiles_it() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([THINK_TWICE]).mana_pool(mana![2, U]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;

        game.play([p1
            .cast_in_form(
                think_twice,
                terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0),
            )
            .pass_priority()])?;
        let [think_twice_on_stack] = game.stack().exactly::<1>(THINK_TWICE)?;
        game.play([
            p2.cast(cancel).targeting(think_twice_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;

        assert!(game.moved(think_twice).to(EXILE).of(p1));
        assert!(!game.card(think_twice).is_in(GRAVEYARD).of(p1));
        assert!(game.moved(cancel).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn casting_think_twice_from_hand_puts_it_into_graveyard() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([THINK_TWICE]).mana_pool(mana![1, U]), P2]);
        let [think_twice] = game.player(p1).cards_in(HAND).exactly::<1>(THINK_TWICE)?;
        game.play([p1.cast(think_twice), p1.pass_priority(), p2.pass_priority()])?;
        let [_drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.moved(think_twice).to(GRAVEYARD).of(p1));
        assert!(!game.card(think_twice).is_in(EXILE).of(p1));
        Ok(())
    }

    #[test]
    fn splicing_glacial_ray_onto_reach_through_mists_draws_and_deals_two_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REACH_THROUGH_MISTS, GLACIAL_RAY]).mana_pool(mana![1, U, R]),
            P2,
        ]);
        let [reach] = game.player(p1).cards_in(HAND).exactly::<1>(REACH_THROUGH_MISTS)?;
        let [ray] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_RAY)?;
        game.play([
            p1.cast(reach).choose([ray]).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(
            game.life(p2),
            18,
            "702.47a/c: the spliced text deals 2 damage"
        );
        assert_eq!(
            game.player(p1).cards_in(LIBRARY).count(),
            11,
            "702.47c: the main spell still draws"
        );
        assert!(
            game.card(ray).is_in(HAND).of(p1),
            "702.47a: the spliced card stays in hand"
        );
        assert!(game.moved(reach).to(GRAVEYARD).of(p1));
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "702.47a: the splice cost is paid as an additional cost"
        );
        Ok(())
    }

    #[test]
    fn casting_reach_through_mists_without_splicing_only_draws() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([REACH_THROUGH_MISTS, GLACIAL_RAY]).mana_pool(mana![1, U, R]),
            P2,
        ]);
        let [reach] = game.player(p1).cards_in(HAND).exactly::<1>(REACH_THROUGH_MISTS)?;
        let [ray] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_RAY)?;
        game.play([
            p1.cast(reach).choose([]).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(game.life(p2), 20);
        assert_eq!(game.player(p1).cards_in(LIBRARY).count(), 11);
        assert!(game.card(ray).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![1, R]);
        Ok(())
    }

    #[test]
    fn glacial_ray_cannot_be_spliced_onto_a_non_arcane_spell() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, GLACIAL_RAY]).mana_pool(mana![1, R, R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [ray] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_RAY)?;
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        assert_eq!(
            game.life(p2),
            17,
            "702.47a: splice onto Arcane only, so the bolt is unchanged"
        );
        assert!(game.card(ray).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![1, R]);
        Ok(())
    }

    #[test]
    fn cascaded_x_spell_with_untapped_mana_gets_x_zero_without_asking() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([LET_THE_GALAXY_BURN])
                .battlefield([MOUNTAIN])
                .mana_pool(mana![8, R])
                .library([LET_THE_GALAXY_BURN]),
            P2,
        ]);
        let [burn] = game.player(p1).cards_in(HAND).exactly::<1>(LET_THE_GALAXY_BURN)?;

        game.play([
            p1.cast(burn).choose_number(3).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.play([p1.accept()])?;
        assert!(
            game.pending_choice().is_none(),
            "107.3b: the cascaded spell is cast without paying its mana cost, so X is 0 and not asked"
        );
        let [_original, _copy] = game.stack().exactly::<2>(LET_THE_GALAXY_BURN)?;
        Ok(())
    }

    const ARCANE_AWAKEN: Card = Card {
        name: TestCardName("Arcane Awaken"),
        definition: || {
            cards::instant("Arcane Awaken", cost![U])
                .subtype(vocabulary::prelude::ARCANE)
                .keyword(vocabulary::keywords::awaken(4, cost![1, U]))
                .spell(vocabulary::card_text::draw(1))
        },
    };
    const GIFT_TWO: Card = Card {
        name: TestCardName("Gift Two"),
        definition: || {
            cards::sorcery("Gift Two", cost![B])
                .keyword(vocabulary::keywords::gift(vocabulary::keywords::a_card()))
                .spell(
                    vocabulary::card_text::destroy(vocabulary::card_text::target(
                        1,
                        vocabulary::card_text::creature(),
                    ))
                    .then(|_| {
                        vocabulary::card_text::destroy(
                            vocabulary::card_text::target(1, vocabulary::card_text::land())
                                .only_if(vocabulary::keywords::was_gift_promised()),
                        )
                    }),
                )
        },
    };
    const SAME_TWICE: Card = Card {
        name: TestCardName("Same Twice"),
        definition: || {
            cards::sorcery("Same Twice", cost![B]).spell(
                vocabulary::card_text::destroy(vocabulary::card_text::target(
                    1,
                    vocabulary::card_text::creature(),
                ))
                .then(|_| {
                    vocabulary::card_text::destroy(vocabulary::card_text::target(
                        1,
                        vocabulary::card_text::creature(),
                    ))
                }),
            )
        },
    };
    const RETRACE_TWICE: Card = Card {
        name: TestCardName("Retrace Twice"),
        definition: || {
            cards::sorcery("Retrace Twice", cost![G])
                .keyword(vocabulary::keywords::retrace())
                .keyword(vocabulary::keywords::retrace())
                .spell(vocabulary::card_text::gain_life(3))
        },
    };

    #[test]
    fn splicing_glacial_ray_onto_an_awaken_spell_still_asks_the_awaken_target() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([ARCANE_AWAKEN, GLACIAL_RAY]).mana_pool(mana![2, U, R]),
            P2,
        ]);
        let [arcane] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANE_AWAKEN)?;
        let [ray] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_RAY)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.cast(arcane)])?;
        let mut asked_ray_target = false;
        for _ in 0..8 {
            for _ in 0..12 {
                if game.pending_choice().is_some() {
                    break;
                }
                game.tick();
            }
            let Some(choice) = game.pending_choice().map(|choice| format!("{choice:?}")) else {
                break;
            };
            if choice.contains(&format!("{:?}", *ray)) {
                game.play([p1.choose([ray])])?;
            } else if choice.contains("601.2c") && !asked_ray_target {
                asked_ray_target = true;
                game.play([TestPlayerActions::of(p1).targeting(p2)])?;
            } else if choice.contains("601.2c") {
                game.play([TestPlayerActions::of(p1).targeting(forest)])?;
            } else {
                game.play([p1.accept()])?;
            }
        }
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        for _ in 0..12 {
            game.tick();
        }
        assert_eq!(
            game.life(p2),
            18,
            "702.47a/c: the spliced text deals 2 damage"
        );
        assert_eq!(
            game.pt(forest),
            Some(crate::pt!(4, 4)),
            "702.113a: the awaken target land becomes a 0/0 Elemental with four counters"
        );
        Ok(())
    }

    #[test]
    #[ignore = "known bug: a spell with two different targets and a cost that asks a choice never asks its second target: after the first target, take_the_chosen_targets goes to the cost choice and skips ask_next_target, and the spell is cast without the gift-only land; expected: 601.2c announces a choice \"for each target the spell requires\" and 702.174m \"the spell’s controller chooses those targets only if the gift was promised\"; fix: ask the next target before the cost choice in take_the_chosen_targets"]
    fn gift_spell_with_a_gift_only_second_target_asks_both_targets() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GIFT_TWO]).mana_pool(mana![B]),
            P2.battlefield([GRIZZLY_BEARS, FOREST]),
        ]);
        let [gift_two] = game.player(p1).cards_in(HAND).exactly::<1>(GIFT_TWO)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [forest] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([p1.cast(gift_two).accept()])?;
        for _ in 0..10 {
            for _ in 0..12 {
                if game.pending_choice().is_some() {
                    break;
                }
                game.tick();
            }
            let Some(choice) = game.pending_choice().map(|choice| format!("{choice:?}")) else {
                break;
            };
            if choice.contains("CardType(Land)") {
                game.play([TestPlayerActions::of(p1).targeting(forest)])?;
            } else if choice.contains("CardType(Creature)") {
                game.play([TestPlayerActions::of(p1).targeting(bears)])?;
            } else if choice.contains("Opponents") {
                game.play([TestPlayerActions::of(p1).targeting(p2)])?;
            } else {
                game.play([p1.accept()])?;
            }
        }
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        for _ in 0..12 {
            game.tick();
        }
        assert!(
            game.moved(bears).to(GRAVEYARD).of(p2),
            "the creature target is destroyed"
        );
        assert!(
            game.moved(forest).to(GRAVEYARD).of(p2),
            "702.174m: the gift-only land target is asked and destroyed"
        );
        Ok(())
    }

    #[test]
    #[ignore = "known bug: two instances of the word 'target' with the same filter in one spell are asked once, because distinct_requirements deduplicates equal requirements; expected: 115.3 \"the same object or player can be chosen once for each instance of the word “target”\", with 601.2c; fix: give each printed 'target' its own identity instead of deduplicating by filter"]
    fn spell_with_the_same_target_word_twice_asks_a_target_for_each_instance() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SAME_TWICE]).mana_pool(mana![B]),
            P2.battlefield([GRIZZLY_BEARS, GIANT_SPIDER]),
        ]);
        let [same_twice] = game.player(p1).cards_in(HAND).exactly::<1>(SAME_TWICE)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
        game.play([p1.cast(same_twice)])?;
        for target in [bears, spider] {
            for _ in 0..12 {
                if game.pending_choice().is_some() {
                    break;
                }
                game.tick();
            }
            if game.pending_choice().is_some() {
                game.play([TestPlayerActions::of(p1).targeting(target)])?;
            }
        }
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        for _ in 0..12 {
            game.tick();
        }
        assert!(
            game.moved(bears).to(GRAVEYARD).of(p2),
            "first instance of 'target creature'"
        );
        assert!(
            game.moved(spider).to(GRAVEYARD).of(p2),
            "115.3: a choice for the second instance of 'target creature'"
        );
        Ok(())
    }

    #[test]
    #[ignore = "known bug: with two instances of retrace, accepting the first and declining the second returns the cast with CannotCast, because additional_decline_returns_cast only looks at the instance just declined; expected: 601.3 \"A player can begin to cast a spell only if a rule or effect allows that player to cast it\" with 702.81a \"You may cast this card from your graveyard by discarding a land card\"; fix: return the cast only if no cost tied to that zone was paid and none is still to be asked"]
    fn two_retraces_accepting_the_first_and_declining_the_second_still_casts() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.hand([FOREST]).graveyard([RETRACE_TWICE]).mana_pool(mana![G]),
            P2,
        ]);
        let [retrace_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RETRACE_TWICE)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.play([p1.cast(retrace_twice).accept()])?;
        game.play([p1.decline()])?;
        game.play([p1.discard([forest])])?;
        for _ in 0..12 {
            game.tick();
        }
        assert!(
            game.stack().has(RETRACE_TWICE),
            "601.3: one retrace paid is permission enough"
        );
        Ok(())
    }
}
