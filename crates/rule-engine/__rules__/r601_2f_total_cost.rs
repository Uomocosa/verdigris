use bevy::prelude::{Commands, Entity, MessageWriter, Query, ResMut, Without};

use crate::actions;
use crate::cards;
use crate::datalog;
use crate::effects;
use crate::events;
use crate::keywords;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;
use vocabulary::terms;

const ASSIST: actions::ChoiceId = actions::ChoiceId("702.132a/assist");

type LockingInTheTotalCost<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static stack::UnpaidCost,
        &'static cards::CardDefinition,
        &'static cards::Controller,
        Option<&'static cards::Commander>,
        Option<&'static cards::CommanderCastsFromCommandZone>,
        Option<&'static stack::CastFromZone>,
    ),
    (
        Without<stack::TotalCostLockedIn>,
        Without<stack::AbilityOnStack>,
    ),
>;

/// 601.2f The player determines the total cost of the spell. Usually this is just the mana cost.
/// Some spells have additional or alternative costs. Some effects may increase or reduce the cost
/// to pay, or may provide other alternative costs. Costs may include paying mana, tapping
/// permanents, sacrificing permanents, discarding cards, and so on. The total cost is the mana
/// cost or alternative cost (as determined in rule 601.2b), plus all additional costs and cost
/// increases, and minus all cost reductions. If multiple cost reductions apply, the player may
/// apply them in any order. If the mana component of the total cost is reduced to nothing by cost
/// reduction effects, it is considered to be {0}. It can’t be reduced to less than {0}. Once the
/// total cost is determined, any effects that directly affect the total cost are applied. Then the
/// resulting total cost becomes “locked in.” If effects would change the total cost after this
/// time, they have no effect.
///
/// # Notes
///
/// A payment option (702.51a, 702.66a, 702.126a) is read from the spell's keywords and from
/// granted changes. Each colored mana of the locked-in total, a hybrid symbol included (107.4e,
/// `Cost::hybrid` in `logic::hybrid_index` order), gets one option per colored `MayPay`; each
/// generic mana gets one pick per generic `MayPay`. A repeated instance is redundant (702.51d,
/// 702.66c, 702.126c), so each is read once.
///
/// The base cost a spell carries into this step is the printed mana cost, or the alternative cost
/// where one was chosen (601.2c), so an alternative cost is the base the increases and reductions
/// below apply to (118.9d: “If an alternative cost is being paid to cast a spell, any additional
/// costs, cost increases, and cost reductions that affect that spell are applied to that
/// alternative cost.”). Increases are added before reductions are subtracted, as the sentence
/// orders them. Reductions are applied in the order Datalog answers them: under 118.7a-d every
/// order gives the same total, so the player’s choice of order (601.2f: “the player may apply them
/// in any order”) cannot change what must be paid.
///
/// Locking in is a marker component on the stack object, never a recomputation: once
/// `stack::TotalCostLockedIn` is present this rule never touches the spell again, which is
/// 601.2f’s “If effects would change the total cost after this time, they have no effect.” The
/// marker cannot outlive the cast it locked: a stack entity is spawned fresh for every zone
/// change (`zones::move_object`), payment rejects a spell by moving it to a new entity, and a
/// paid spell keeps no `UnpaidCost`, so no later cast of the same card ever sees the marker.
///
/// When Datalog cannot translate a cost change, the error is pushed to
/// `datalog::TranslationFailures`, traced at
/// `verdigris::datalog::fallback`, and the base cost is locked in unchanged; the
/// gap is a translation gap, not a silent drop.
///
/// Activated abilities are not locked in here although 602.2b makes the steps of 601.2b-i apply to
/// activating an ability: the Datalog cost-change compiler compiles only changes aimed at casting
/// a spell, so it does not yet answer “which changes apply to this ability object, and how many
/// times”, and no card changes an activation cost yet. A cost pattern may now name activating
/// (`activate()`, 602.2b) as data, but this rule still applies cost changes only to casting.
/// A pattern narrowed by origin zone (`cast().from(..)`, 601.2a) is answered through the
/// `cast_from` fact: the Datalog side charges origin-gated cost changes matching that origin,
/// and the Rust path (`Rules::changes`) evaluates the origin zone the same way.
///
/// A delve, convoke or improvise spell's total is locked in here like any other (702.66b:
/// "The delve ability isn’t an additional or alternative cost and applies only after the total
/// cost of the spell with delve is determined"; 702.51b and 702.126b say the same for convoke
/// and improvise), and only then is the caster asked the payment picks in order: one tap pick
/// per colored symbol for convoke (702.51a), then one generic pick each for delve (702.66a),
/// convoke and improvise (702.126a), each capped at the generic mana still unpaid when it is
/// asked. The answers are taken and paid at 601.2h, and multiple instances of a keyword ask
/// once (702.51d, 702.66c, 702.126c). Colorless mana gets no pick: "The colorless mana symbol
/// {C} is used to represent one colorless mana" (107.4c) and is neither colored nor generic.
/// A hybrid symbol has one slot per pair of colors in `HYBRID_PAIRS` (107.4e: "A hybrid symbol
/// such as {W/U} can be paid with either white or blue mana"), so each unit may pay either half.
/// A Phyrexian symbol is counted in its color field so convoke may pay it with a tap (107.4f:
/// "Phyrexian mana symbols are colored mana symbols"), but a Phyrexian symbol paid by convoke
/// could still be charged as life:
/// the life-payment path (r119) reads the printed cost, not the locked-in total reduced by
/// the tap, so it is not yet reconciled with a convoke-paid Phyrexian symbol. No card reaches
/// it (no convoke spell here has a Phyrexian symbol). {X} has already been folded into
/// generic mana by the variable announcement in `r601_2c` (601.2b, 107.4b), so the
/// `variable` count locked in here adds nothing to pay.
///
/// Emerge (702.119a) and offering (702.48a) reductions are not cost changes answered here:
/// they read the permanent the caster chose for the sacrifice part, whose answer is taken in
/// `r601_2h_pay` (`take_the_chosen_cost_cards`, the harmonize shape) and folded into
/// `UnpaidCost.mana` before payment, so the total locked in here carries them into 601.2h
/// unchanged.
///
/// The picks are asked here, before 601.2g's chance ("If the total cost includes a mana
/// payment, the player then has a chance to activate mana abilities") and payment (601.2h:
/// "The player pays the total cost"): this ordering difference from 601.2g/601.2h is the
/// recorded simplification, following the delve precedent. A creature tapped for a pick is
/// tapped when its answer is taken, so it cannot also activate a mana ability for this spell;
/// declining a pick leaves the creature free at 601.2g.
///
/// A spell with assist (702.132a) whose locked-in total includes generic mana is asked its
/// assist choice here instead of its payment picks: “before you activate mana abilities while
/// casting it, you may choose another player.” The answer is taken at 601.2h
/// (`r601_2h_pay`), where the chosen player's payment lowers the generic total before the
/// rest is paid; no payment picks are asked for such a spell, and no assist card in the
/// pool has delve, convoke or improvise (see the assist keyword's # Notes).
///
/// 903.8's commander tax is an additional cost folded into the base before increases and
/// reductions: {2} for each previous time this commander was cast from the command zone,
/// recorded on the spell at 601.2i by `r903_8`.
pub fn r601_2f_total_cost(
    mut commands: Commands,
    mut asks: MessageWriter<actions::Ask>,
    mut failures: ResMut<datalog::TranslationFailures>,
    answers: datalog::Answers,
    objects: LockingInTheTotalCost<'_, '_>,
) {
    for (spell, unpaid, definition, controller, commander, commander_casts, cast_from) in
        objects.iter()
    {
        let base = unpaid.mana;
        let commander_tax = commander_tax(&answers, commander, commander_casts, cast_from);
        let base = cards::Cost {
            generic: base.generic.saturating_add(commander_tax),
            ..base
        };
        let total = locked_in_total(&answers, &mut failures, spell, base);
        commands.entity(spell).insert((
            stack::UnpaidCost {
                mana: total,
                ..unpaid.clone()
            },
            stack::TotalCostLockedIn,
        ));
        if total.generic > 0 && definition.has_keyword(&keywords::assist()) {
            ask_for_an_assisting_player(
                &mut asks,
                &mut commands,
                spell,
                **controller,
                total.generic,
            );
            continue;
        }
        let (first_choice, remaining) =
            first_payment_choice(&answers, &mut failures, spell, **controller, &total);
        if let Some(choice) = first_choice {
            asks.write(actions::Ask(actions::Choice::Pick(choice)));
            commands.entity(spell).insert((
                stack::CastingStage::AwaitingPaymentChoice,
                stack::UnpaidPaymentChoices {
                    remaining,
                    tapped: Vec::new(),
                },
            ));
        }
    }
}

fn commander_tax(
    answers: &datalog::Answers,
    commander: Option<&cards::Commander>,
    commander_casts: Option<&cards::CommanderCastsFromCommandZone>,
    cast_from: Option<&stack::CastFromZone>,
) -> u32 {
    if commander.is_none() {
        return 0;
    }
    let Some(cast_from) = cast_from else {
        return 0;
    };
    let Ok((_, zone_name, _)) = answers.rules.zones.get(**cast_from) else {
        return 0;
    };
    if *zone_name != zones::ZoneName::Command {
        return 0;
    }
    let previous = commander_casts.map_or(0, |count| **count);
    let tax = 2u32.saturating_mul(previous);
    bevy::log::trace!(
        target: "verdigris::903.8",
        previous_casts_from_command_zone = previous,
        tax,
        "903.8: additional cost for casting this commander from the command zone"
    );
    tax
}

fn locked_in_total(
    answers: &datalog::Answers,
    failures: &mut datalog::TranslationFailures,
    spell: Entity,
    base: cards::Cost,
) -> cards::Cost {
    let mut total = base;
    let mut increases: Vec<cards::Cost> = Vec::new();
    let mut reductions: Vec<cards::Cost> = Vec::new();
    match datalog::Solver::cost_changes(answers, spell) {
        Ok(changes) => {
            let mut every_answer_read_back = true;
            for (source, ordinal, times) in changes {
                let entries = datalog::Solver::ordered_cost_changes(
                    &answers.rules.characteristics(source, false),
                );
                let change = entries.get(ordinal).and_then(|entry| match entry {
                    effects::Modification::Continuous(continuous) => {
                        match &continuous.modification {
                            effects::Modification::Rule(rule) => Some(rule.change.clone()),
                            _ => None,
                        }
                    }
                    effects::Modification::Rule(rule) => Some(rule.change.clone()),
                    _ => None,
                });
                let Some(change) = change else {
                    bevy::log::trace!(
                        target: "verdigris::datalog::fallback",
                        ?spell,
                        ?source,
                        ordinal,
                        times,
                        "cost change answer cannot be read back from its source; locking in the base cost"
                    );
                    every_answer_read_back = false;
                    break;
                };
                match change {
                    rules::Change::CostIncrease { amount } => {
                        increases.push(amount.mana.times(times));
                    }
                    rules::Change::CostReduction { amount } => {
                        reductions.push(amount.mana.times(times));
                    }
                    _ => {}
                }
            }
            if every_answer_read_back {
                total = datalog::Solver::total_mana_cost(base, &increases, &reductions);
            }
        }
        Err(error) => {
            bevy::log::trace!(
                target: "verdigris::datalog::fallback",
                ?spell,
                ?error,
                "cost changes are untranslatable; locking in the base cost"
            );
            failures.push(error);
        }
    }
    bevy::log::trace!(
        target: "verdigris::601.2f",
        ?spell,
        ?base,
        ?total,
        increases = increases.len(),
        reductions = reductions.len(),
        "total cost locked in"
    );
    total
}

fn ask_for_an_assisting_player(
    asks: &mut MessageWriter<actions::Ask>,
    commands: &mut Commands,
    spell: Entity,
    controller: players::PlayerId,
    generic: u32,
) {
    bevy::log::trace!(
        target: "verdigris::702.132a",
        ?spell,
        generic,
        "spell with assist: the controller may choose another player before paying"
    );
    asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
        id: ASSIST,
        player: controller,
        source: Some(spell),
        among: actions::Candidates::Matching {
            filter: effects::Filter::player()
                & effects::Filter::controlled_by(rules::Players::Opponents),
            context: events::AbilityContext {
                spell_or_ability: spell,
            },
            check: actions::CandidateCheck::None,
        },
        count: actions::Count::up_to(1),
        ordered: false,
    })));
    commands.entity(spell).insert(stack::CastingStage::AwaitingAssistChoice);
}

const HYBRID_PAIRS: [(terms::Color, terms::Color); 10] = [
    (terms::Color::White, terms::Color::Blue),
    (terms::Color::White, terms::Color::Black),
    (terms::Color::White, terms::Color::Red),
    (terms::Color::White, terms::Color::Green),
    (terms::Color::Blue, terms::Color::Black),
    (terms::Color::Blue, terms::Color::Red),
    (terms::Color::Blue, terms::Color::Green),
    (terms::Color::Black, terms::Color::Red),
    (terms::Color::Black, terms::Color::Green),
    (terms::Color::Red, terms::Color::Green),
];

fn payment_queue(
    answers: &datalog::Answers,
    spell: Entity,
    total: &cards::Cost,
) -> Vec<stack::PaymentChoice> {
    let characteristics = answers.rules.characteristics(spell, false);
    let mut colored: Vec<terms::CastCostPart> = Vec::new();
    let mut generic: Vec<terms::CastCostPart> = Vec::new();
    for modification in
        characteristics.keywords.iter().flat_map(vocabulary::logic::Keyword::abilities)
    {
        let effects::Modification::Rule(rule) = modification else {
            continue;
        };
        let rules::Change::MayPay { symbol, with } = rule.change else {
            continue;
        };
        let options = match symbol {
            terms::PaidSymbol::Colored => &mut colored,
            terms::PaidSymbol::Generic => &mut generic,
        };
        if !options.contains(&with) {
            options.push(with);
        }
    }
    let mut mana_units: Vec<Vec<terms::Color>> = Vec::new();
    for (color, count) in [
        (terms::Color::White, total.white),
        (terms::Color::Blue, total.blue),
        (terms::Color::Black, total.black),
        (terms::Color::Red, total.red),
        (terms::Color::Green, total.green),
    ] {
        for _ in 0..count {
            mana_units.push(vec![color]);
        }
    }
    for (slot, (first, second)) in HYBRID_PAIRS.iter().enumerate() {
        let count = total.hybrid.get(slot).copied().unwrap_or(0);
        for _ in 0..count {
            mana_units.push(vec![*first, *second]);
        }
    }
    let mut remaining: Vec<stack::PaymentChoice> = Vec::new();
    for colors in mana_units {
        for with in &colored {
            remaining.push(stack::PaymentChoice::MayPay {
                colors: colors.clone(),
                with: with.clone(),
            });
        }
    }
    if total.generic > 0 {
        for with in generic {
            remaining.push(stack::PaymentChoice::MayPay {
                colors: Vec::new(),
                with,
            });
        }
    }
    remaining
}

fn first_payment_choice(
    answers: &datalog::Answers,
    failures: &mut datalog::TranslationFailures,
    spell: Entity,
    controller: players::PlayerId,
    total: &cards::Cost,
) -> (Option<actions::PickChoice>, Vec<stack::PaymentChoice>) {
    let mut remaining = payment_queue(answers, spell, total);
    let mut first_choice = None;
    while let Some(kind) = remaining.first().cloned() {
        if let Some(choice) =
            datalog::Solver::payment_choice(answers, failures, spell, controller, &kind, total)
        {
            first_choice = Some(choice);
            break;
        }
        remaining.remove(0);
    }
    (first_choice, remaining)
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use vocabulary::cost;
    use vocabulary::keywords;
    use vocabulary::prelude::{creature, destroy_all};

    #[test]
    fn noncreature_spells_cost_one_more_with_thalia() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
            P2,
        ]);
        let [_thalia] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(THALIA_GUARDIAN_OF_THRABEN)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let err = game.play([p1.cast(bolt).targeting(p2)]).unwrap_err();
        let [bolt_back] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: bolt_back.into()
            })
        );
        assert_eq!(game.mana_pool(p1), mana![R]);
        assert!(game.player(p1).cards_in(BATTLEFIELD).has(THALIA_GUARDIAN_OF_THRABEN));

        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN])
                .hand([LIGHTNING_BOLT])
                .mana_pool(mana![1, R]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(bolt).targeting(p2),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.life(p2), 17);
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN])
                .hand([GRIZZLY_BEARS])
                .mana_pool(mana![1, G]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears)])?;
        assert!(game.stack().has(GRIZZLY_BEARS));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn thalia_does_not_tax_a_face_down_spell() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([THALIA_GUARDIAN_OF_THRABEN]).hand([ZOETIC_CAVERN]).mana_pool(mana![3]),
            P2,
        ]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        game.play([p1.cast_in_form(cavern, morph)])?;
        assert!(game.stack().has(ZOETIC_CAVERN));
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "morph cost exactly: no tax on a creature spell (601.3e/708.4)"
        );
        Ok(())
    }

    #[test]
    fn sublime_exhalation_costs_one_less_for_each_opponent() -> TestResult {
        const DOUBLE_DAUNT: Card = Card {
            name: TestCardName("Double Daunt"),
            definition: || {
                cards::sorcery("Double Daunt", cost![6, W])
                    .keyword(keywords::undaunted())
                    .keyword(keywords::undaunted())
                    .spell(destroy_all(creature()))
            },
        };
        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([SUBLIME_EXHALATION]).mana_pool(mana![4, W]),
            P2.battlefield([GRIZZLY_BEARS]),
            P3.battlefield([GRIZZLY_BEARS]),
        ]);
        let [exhalation] = game.player(p1).cards_in(HAND).exactly::<1>(SUBLIME_EXHALATION)?;
        game.play([
            p1.cast(exhalation),
            p1.pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(GRIZZLY_BEARS)?;
        game.player(p2).cards_in(BATTLEFIELD).exactly::<0>(GRIZZLY_BEARS)?;
        game.player(p3).cards_in(BATTLEFIELD).exactly::<0>(GRIZZLY_BEARS)?;

        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([SUBLIME_EXHALATION]).mana_pool(mana![4, W]), P2]);
        let [exhalation] = game.player(p1).cards_in(HAND).exactly::<1>(SUBLIME_EXHALATION)?;
        let err = game.play([p1.cast(exhalation)]).unwrap_err();
        let [exhalation_back] = game.player(p1).cards_in(HAND).exactly::<1>(SUBLIME_EXHALATION)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: exhalation_back.into()
            }),
            "one opponent reduces {{6}}{{W}} only to {{5}}{{W}}"
        );
        assert_eq!(game.mana_pool(p1), mana![4, W]);

        let (mut game, [p1, _p2, _p3]) =
            MockGame::new([P1.hand([DOUBLE_DAUNT]).mana_pool(mana![2, W]), P2, P3]);
        let [daunt] = game.player(p1).cards_in(HAND).exactly::<1>(DOUBLE_DAUNT)?;
        game.play([p1.cast(daunt)])?;
        assert!(
            game.stack().has(DOUBLE_DAUNT),
            "702.125c: two undaunted instances each take {{2}} off {{6}}{{W}} with two opponents"
        );
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    fn frogmite_costs_two_less_for_two_artifacts() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]).mana_pool(mana![2]),
            P2,
        ]);
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        game.play([p1.cast(frogmite)])?;
        assert!(game.stack().has(FROGMITE));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]).mana_pool(mana![1]),
            P2,
        ]);
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        let err = game.play([p1.cast(frogmite)]).unwrap_err();
        let [frogmite_back] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotPay {
                spell: frogmite_back.into()
            })
        );
        assert_eq!(game.mana_pool(p1), mana![1]);
        Ok(())
    }

    #[test]
    fn frogmite_gains_a_second_affinity_from_mycosynth_golem() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([MYCOSYNTH_GOLEM, ORNITHOPTER, ORNITHOPTER]).hand([FROGMITE]),
            P2,
        ]);
        let [frogmite] = game.player(p1).cards_in(HAND).exactly::<1>(FROGMITE)?;
        game.play([p1.cast(frogmite)])?;
        assert!(game.stack().has(FROGMITE));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }
}
