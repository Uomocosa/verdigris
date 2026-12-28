use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut};

use crate::abilities;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;

type ActivatedSource<'w, 's> = Query<'w, 's, &'static zones::InZone>;

const TAP_OTHERS: actions::ChoiceId = actions::ChoiceId("602.2/tap-others");

type CostChoices = (
    Option<(vocabulary::terms::TapOthers, u32)>,
    Option<vocabulary::logic::Filter>,
    Option<vocabulary::terms::ExileMaterials>,
);
const RETURN_TO_HAND: actions::ChoiceId = actions::ChoiceId("602.2/return-to-hand");
const MATERIALS: actions::ChoiceId = actions::ChoiceId("702.167a/materials");

/// 602.2. To activate an ability is to put it onto the stack and pay its costs, so that it will
/// eventually resolve and have its effect. Only an object’s controller (or its owner, if it doesn’t
/// have a controller) can activate its activated ability unless the object specifically says
/// otherwise. Activating an ability follows the steps listed below, in order. If, at any point
/// during the activation of an ability, a player is unable to comply with any of those steps, the
/// activation is illegal; the game returns to the moment before that ability started to be
/// activated (see rule 732, “Handling Illegal Actions”). Announcements and payments can’t be
/// altered after they’ve been made.
///
/// # See also
///
/// 602.1b Some text after the colon of an activated ability states instructions that must be
/// followed while activating that ability. Such text may state which players can activate that
/// ability, may restrict when a player can activate the ability, or may define some aspect of the
/// activation cost. This text is not part of the ability’s effect. It functions at all times. If an
/// activated ability has any activation instructions, they appear last, after the ability’s effect.
///
/// 602.2a The player announces that they are activating the ability. If an activated ability is
/// being activated from a hidden zone, the card that has that ability is revealed (see rule
/// 701.20a). That ability is created on the stack as an object that’s not a card. It becomes the
/// topmost object on the stack. It has the text of the ability that created it, and no other
/// characteristics. Its controller is the player who activated the ability. The ability remains
/// on the stack until it’s countered, it resolves, or an effect moves it elsewhere.
///
/// 602.2b The remainder of the process for activating an ability is identical to the process for
/// casting a spell listed in rules 601.2b–i. Those rules apply to activating an ability just as
/// they apply to casting a spell. An activated ability’s analog to a spell’s mana cost (as
/// referenced in rule 601.2f) is its activation cost.
///
/// 602.5d Activated abilities that read “Activate only as a sorcery” mean the player must follow
/// the timing rules for casting a sorcery spell, though the ability isn’t actually a sorcery. The
/// player doesn’t actually need to have a sorcery card that they could cast.
///
/// 307.5. If a spell, ability, or effect states that a player can do something only “any time they
/// could cast a sorcery” or “only as a sorcery,” it means only that the player must have priority,
/// it must be during the main phase of their turn, and the stack must be empty. The player doesn’t
/// need to have a sorcery card they could cast. Effects that would preclude that player from
/// casting a sorcery spell don’t affect the player’s capability to perform that action (unless the
/// action is actually casting a sorcery spell).
///
/// 602.5b If an activated ability has a restriction on its use (for example, “Activate only once
/// each turn”), the restriction continues to apply to that object even if its controller changes.
///
/// 602.5c If an object acquires an activated ability with a restriction on its use from another
/// object, that restriction applies only to that ability as acquired from that object. It doesn’t
/// apply to other, identically worded abilities.
///
/// 602.5a A creature’s activated ability with the tap symbol ({T}) or the untap symbol ({Q}) in its
/// activation cost can’t be activated unless the creature has been under its controller’s control
/// since the start of their most recent turn. Ignore this rule for creatures with haste (see rule
/// 702.10).
///
/// 107.6. The untap symbol is {Q}. The untap symbol in an activation cost means “Untap this
/// permanent.” A permanent that’s already untapped can’t be untapped again to pay the cost. A
/// creature’s activated ability with the untap symbol in its activation cost can’t be activated
/// unless the creature has been under its controller’s control continuously since their most
/// recent turn began. See rule 302.6.
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its activation
/// cost can’t be activated unless the creature has been under its controller’s control continuously
/// since their most recent turn began. A creature can’t attack unless it has been under its
/// controller’s control continuously since their most recent turn began. This rule is informally
/// called the “summoning sickness” rule.
///
/// 117.3c If a player has priority when they cast a spell, activate an ability, or take a special
/// action, that player receives priority afterward.
///
/// # Notes
///
/// An activation pays the parts an activation can pay: `{T}`/`{Q}` on the source, this
/// card, tap others, one return to hand and craft materials. A cost carrying any other
/// part, or two parts of one such kind, cannot be activated: 118.3 “A player can’t pay a
/// cost without having the necessary resources to pay it fully.”
///
/// The mana part of the activation cost is paid by 601.2g/h from the `UnpaidCost` marker placed on
/// the stack object. The `{Q}` payment removes `Tapped` directly, mirroring how `r605_3a` pays
/// `{T}` rather than announcing an `Untap` event, whose pipeline is registered only for the untap
/// step. 701.26b says "To untap a permanent, rotate it back to the upright position from a sideways
/// position. Only tapped permanents can be untapped." Both cost symbols therefore skip the event
/// pipeline, so a "whenever ... becomes untapped" trigger does not fire for either today.
/// A card outside the battlefield has no controller, only an owner (108.4), so an ability that
/// functions in another zone is activated by that card's owner (108.4a, 602.2). The zone is
/// already matched by the ability's own `.from(zone)`, so the owner rule applies to every
/// non-battlefield zone: cycling (702.29a) from a hand and scavenge (702.97a) from a graveyard.
///
/// The use limit (`ActivationLimit`) is a Datalog restriction (`r602_5b_activate_ability`) over
/// `activation_limit` and the `did_activate` history view, keyed by the ability index. `only_if`
/// is translated when `translate_holds` can express the bound condition; when it cannot, fact
/// projection evaluates the bound condition in Rust
/// (`verdigris::datalog::fallback`) and adds `ADDED_ACTIVATE(..., ONLY_IF)` so
/// the Datalog verdict owns the rejection. The ability index is the position in the object's
/// ordered list; 602.5c means a gained ability can shift a later index while its restriction
/// belongs to the old ability, which is a known limitation until an object can gain an activated
/// ability. A completed activation is recorded as `Did<Activate>` only after 601.2h pays, so
/// 702.177b's "begun to activate" is not modelled: an unpaid activation and a mana ability never
/// leave a history row.
///
/// 702.61a (split second): while a spell with split second is on the stack, players can’t
/// activate abilities that aren’t mana abilities. That restriction is the keyword's `cant`
/// modification (`r702_61a_split_second`), which the legality verdict reads; this system does
/// not check split second itself. Mana abilities never reach this system (605.3a, a separate
/// action).
///
/// A return-to-hand cost (702.49a) likewise has no legal activation without a permanent
/// matching its filter to return, so this system asks `Solver::return_candidates` before
/// putting the ability on the stack and again at payment (`return_still_payable`). The chosen
/// creature is left on the stack object as `ReturnedChosen` and returned to its owner’s hand
/// only when the cost is paid: if it leaves the battlefield or stops being an unblocked
/// attacking creature you control before payment, the activation is illegal and rolls back
/// (732). The pick’s candidates preview individually legal; exactly one must be chosen.
///
/// A tap-others cost (702.122a, 702.171a) has no legal activation without enough total power
/// among other untapped creatures the activator controls (118.3), so this system asks that
/// before putting the ability on the stack, and again in the legal-action listing
/// (`Solver::enough_tap_others_candidates`, the one sum both share). The pick’s filter context
/// is the source permanent, not the stack object: `!source()` must exclude the source itself
/// (even once it is a creature) and `YOU` must resolve to its controller, while the pick’s
/// `source` still points at the stack object so the answer routes back here. The chosen
/// creatures are tapped only when the cost is paid at 601.2h, never when chosen. The pick’s
/// candidates preview individually legal even when their total is short; the total power is
/// enforced at submit (`mtds/pick_choice/check.rs`). Whether enough power is available
/// counts only positive powers, while the submitted pick is summed as it is; both give the
/// same answer, because leaving a negative-power creature out is always allowed.
///
/// A craft cost's materials (702.167a: “Exile [materials] from among permanents you control
/// and/or cards in your graveyard”) likewise have no legal activation without enough of them,
/// so this system asks `Solver::enough_exile_materials_candidates` before putting the ability
/// on the stack. The chosen materials are left on the stack object as `ExiledMaterialsChosen`
/// and exiled only when the cost is paid at 601.2h, together with the source itself
/// (`SelfCost::Exile`). The source is never a material (`!source()` in the pick), even when
/// it matches the description. If a chosen material stops being exilable before payment, the
/// activation is illegal and rolls back (732).
pub fn r602_2_activate_ability() -> ScheduleConfigs<ScheduleSystem> {
    (
        activate_ability,
        take_the_chosen_tap_others,
        take_the_chosen_return_to_hand,
        take_the_chosen_materials,
    )
        .chain()
}

fn take_the_chosen_materials(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != MATERIALS {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let Some(ability) = choice.source else {
            continue;
        };
        bevy::log::trace!(target: "verdigris::702.167a", ?ability, ?chosen, "craft materials chosen; recorded for payment at 601.2h");
        commands
            .entity(ability)
            .insert(stack::ExiledMaterialsChosen {
                objects: chosen.clone(),
            })
            .remove::<stack::CastingStage>();
    }
}

fn take_the_chosen_return_to_hand(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != RETURN_TO_HAND {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let Some(ability) = choice.source else {
            continue;
        };
        let Some(creature) = chosen.first().copied() else {
            continue;
        };
        bevy::log::trace!(target: "verdigris::602.2", ?ability, ?creature, "return-to-hand chosen; recorded for payment at 601.2h");
        commands
            .entity(ability)
            .insert(stack::ReturnedChosen(creature))
            .remove::<stack::CastingStage>();
    }
}

fn take_the_chosen_tap_others(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != TAP_OTHERS {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let Some(ability) = choice.source else {
            continue;
        };
        bevy::log::trace!(target: "verdigris::602.2", ?ability, ?chosen, "tap-others chosen; recorded for payment at 601.2h");
        commands
            .entity(ability)
            .insert(stack::TapOthersChosen {
                creatures: chosen.clone(),
            })
            .remove::<stack::CastingStage>();
    }
}

fn activate_ability(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    answers: datalog::Answers,
    sources: ActivatedSource<'_, '_>,
    zones: zones::ZoneLookup,
) {
    let Some(stack) = zones.find(zones::ZoneName::Stack, None) else {
        return;
    };
    for action in actions.read() {
        let actions::Action::ActivateAbility {
            source,
            ability: index,
        } = &action.action
        else {
            continue;
        };
        let permanent = *source;
        let reject = || actions::Rejected::CannotActivateAbility { permanent };
        let Ok(in_zone) = sources.get(permanent) else {
            rejected.write(reject());
            continue;
        };
        let current = answers.rules.activated_abilities(permanent);
        let Some(ability) = current.get(usize::try_from(**index).unwrap_or(usize::MAX)) else {
            rejected.write(reject());
            continue;
        };
        let (cost, effect) = match ability {
            abilities::ActivatedAbility::Effect {
                cost, effect, zone, ..
            } if zones.contains(*zone, **in_zone) => (cost, effect),
            _ => {
                rejected.write(reject());
                continue;
            }
        };
        let uses_tap_symbol = cost.permanent().is_some();
        let activate = events::Activate {
            permanent,
            player: action.player,
            permanent_symbols: u32::from(uses_tap_symbol),
            ability: **index,
        };
        let permission =
            datalog::Solver::legality_or_illegal(&answers, &activate, action.player, &mut failures);
        bevy::log::trace!(target: "verdigris::602.2", ?permanent, ?activate, ?permission, "activate");
        if permission != Some(rules::Legality::Legal) {
            rejected.write(reject());
            continue;
        }
        let Some((tap_others, return_to_hand, materials)) =
            activation_choices(&answers, permanent, action.player, cost)
        else {
            rejected.write(reject());
            continue;
        };
        let ability = put_ability_on_stack(
            &mut commands,
            stack,
            permanent,
            action.player,
            cost,
            effect,
            activate,
        );
        ask_cost_choices(
            &mut asks,
            action.player,
            ability,
            permanent,
            tap_others,
            return_to_hand,
            materials,
        );
    }
}

fn ask_cost_choices(
    asks: &mut MessageWriter<actions::Ask>,
    player: players::PlayerId,
    ability: Entity,
    permanent: Entity,
    tap_others: Option<(vocabulary::terms::TapOthers, u32)>,
    return_to_hand: Option<vocabulary::logic::Filter>,
    materials: Option<vocabulary::terms::ExileMaterials>,
) {
    if let Some((spec, candidates)) = tap_others {
        asks.write(actions::Ask(actions::Choice::Pick(
            datalog::Solver::tap_others_choice(player, Some(ability), permanent, spec, candidates),
        )));
    }
    if let Some(filter) = return_to_hand {
        asks.write(actions::Ask(actions::Choice::Pick(
            datalog::Solver::return_to_hand_choice(player, Some(ability), permanent, filter),
        )));
    }
    if let Some(spec) = materials {
        asks.write(actions::Ask(actions::Choice::Pick(
            datalog::Solver::exile_materials_choice(player, Some(ability), permanent, &spec),
        )));
    }
}

fn activation_choices(
    answers: &datalog::Answers,
    permanent: Entity,
    player: players::PlayerId,
    cost: &abilities::Cost,
) -> Option<CostChoices> {
    if !cost.activation_parts_payable() {
        bevy::log::trace!(target: "verdigris::602.2", ?permanent, ?cost.parts, "activation cost has a part an activation cannot pay, or two of one kind");
        return None;
    }
    let return_to_hand = cost.return_to_hand().as_ref().and_then(|filter| {
        datalog::Solver::return_candidates(answers, permanent, player, filter)
            .map(|_candidates| filter.clone())
    });
    if cost.return_to_hand().is_some() && return_to_hand.is_none() {
        return None;
    }
    let tap_others = cost.tap_others().and_then(|spec| {
        datalog::Solver::enough_tap_others_candidates(answers, permanent, player, spec)
            .map(|candidates| (spec, candidates))
    });
    if cost.tap_others().is_some() && tap_others.is_none() {
        return None;
    }
    let materials = cost.exile_materials().as_ref().and_then(|spec| {
        datalog::Solver::enough_exile_materials_candidates(answers, permanent, player, spec)
            .map(|_candidates| spec.clone())
    });
    if cost.exile_materials().is_some() && materials.is_none() {
        return None;
    }
    Some((tap_others, return_to_hand, materials))
}

fn put_ability_on_stack(
    commands: &mut Commands,
    stack: Entity,
    source: Entity,
    player: players::PlayerId,
    cost: &abilities::Cost,
    effect: &vocabulary::logic::Effect,
    activation: events::Activate,
) -> Entity {
    let ability = commands.spawn((
        zones::InZone(stack),
        cards::Controller(player),
        stack::AbilityOnStack {
            pair: None,
            source,
            intervening_if: None,
            effect: effect.clone(),
            event_args: stack::TriggerEventArgs::EMPTY,
            looks_back: false,
            activation: Some(activation),
        },
        stack::UnpaidCost {
            mana: cost.mana,
            permanent: cost.permanent(),
            self_cost: cost.self_cost(),
            tap_others: cost.tap_others(),
            exile_materials: cost.exile_materials(),
        },
    ));
    let ability = ability.id();
    if cost.tap_others().is_some() {
        commands.entity(ability).insert(stack::CastingStage::AwaitingTapOthersChoice);
    }
    if cost.return_to_hand().is_some() {
        commands.entity(ability).insert(stack::CastingStage::AwaitingReturnChoice);
    }
    if cost.exile_materials().is_some() {
        commands.entity(ability).insert(stack::CastingStage::AwaitingMaterialsChoice);
    }
    if cost.permanent() == Some(abilities::PermanentActivation::Untap) {
        commands.entity(source).remove::<cards::Tapped>();
    }
    if cost.permanent() == Some(abilities::PermanentActivation::Tap) {
        commands.entity(source).insert(cards::Tapped);
    }
    ability
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use vocabulary::card_text::activated;
    use vocabulary::card_text::{another_creature, one, sacrifice};
    use vocabulary::terms;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::MINUS_ONE_MINUS_ONE;
    use bevy::ecs::system::RunSystemOnce;

    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::datalog;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::stack;
    use crate::testing::*;

    #[test]
    fn an_untapped_permanent_cannot_activate_an_untap_cost_ability() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.battlefield([HATEFLAYER]).mana_pool(mana![2, R]), P2]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: hateflayer.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: hateflayer.into()
            })
        );
        assert!(game.stack().is_empty());
        assert!(!game.is_tapped(hateflayer));
        assert!(
            game.read_rules(|answers, _legal| {
                let event = events::Activate {
                    permanent: *hateflayer,
                    player: p1.id,
                    permanent_symbols: 1,
                    ability: 0,
                };
                datalog::Solver::legality(answers, &event, p1.id).unwrap()
            })
            .is_some_and(|verdict| matches!(verdict,
                Some(rules::Legality::Illegal(ref reasons))
                    if reasons.contains(&rules::Why::Restriction(events::activate::UNTAP_SYMBOL_ON_UNTAPPED)))),
            "the untap rejection is the Datalog 107.6 restriction"
        );
        Ok(())
    }

    #[test]
    fn haste_lets_a_summoning_sick_creature_activate_its_tap_ability() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_HASTY_BANNER]).hand([DISOWNED_ANCESTOR]).mana_pool(mana![2, B, B]),
            P2,
        ]);
        let [ancestor] = game.player(p1).cards_in(HAND).exactly::<1>(DISOWNED_ANCESTOR)?;

        game.play([p1.cast(ancestor).pass_priority(), p2.pass_priority()])?;
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        assert!(game.has::<cards::SummoningSick>(ancestor));

        game.play([p1.activate_ability(ancestor.activated_ability())])?;

        assert!(game.last_rejection().is_none());
        assert!(game.is_tapped(ancestor));
        assert!(game.stack().has_trigger(DISOWNED_ANCESTOR.trigger()));
        Ok(())
    }

    #[test]
    fn a_summoning_sick_tapped_hateflayer_cannot_activate_its_ability() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([HATEFLAYER]).mana_pool(mana![7, R, R, R]),
            P2.battlefield([IMPOSING_SOVEREIGN, GRIZZLY_BEARS]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(HAND).exactly::<1>(HATEFLAYER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(hateflayer).pass_priority(), p2.pass_priority()])?;
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        assert!(game.is_tapped(hateflayer));
        assert!(game.has::<cards::SummoningSick>(hateflayer));

        let err = game
            .play([p1.activate_ability(hateflayer.activated_ability()).targeting(bears)])
            .unwrap_err();

        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: hateflayer.into()
            })
        );
        assert!(game.stack().is_empty());
        assert!(game.is_tapped(hateflayer));
        Ok(())
    }

    #[test]
    fn haste_lets_a_summoning_sick_hateflayer_untap_and_activate() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_HASTY_BANNER]).hand([HATEFLAYER]).mana_pool(mana![7, R, R, R]),
            P2.battlefield([IMPOSING_SOVEREIGN, GRIZZLY_BEARS]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(HAND).exactly::<1>(HATEFLAYER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(hateflayer).pass_priority(), p2.pass_priority()])?;
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        assert!(game.is_tapped(hateflayer));
        assert!(game.has::<cards::SummoningSick>(hateflayer));

        game.play([p1.activate_ability(hateflayer.activated_ability()).targeting(bears)])?;

        assert!(game.last_rejection().is_none());
        assert!(!game.is_tapped(hateflayer));
        assert!(game.stack().has_trigger(HATEFLAYER.trigger()));
        Ok(())
    }

    #[test]
    fn a_tapped_hateflayer_untaps_and_deals_five_wither_counters() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]).mana_pool(mana![2, R]),
            P2.battlefield([SPHINX_OF_THE_SECOND_SUN]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [sphinx] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;

        game.play([p1.activate_ability(hateflayer.activated_ability()).targeting(sphinx)])?;

        assert!(game.last_rejection().is_none());
        assert!(game.stack().has_trigger(HATEFLAYER.trigger()));
        let [ability] = game.stack().exactly_trigger::<1>(HATEFLAYER.trigger())?;
        let instance = game.get::<stack::AbilityOnStack>(ability).unwrap();
        assert_eq!(instance.source, *hateflayer);
        assert_eq!(game.get::<stack::ChosenTarget>(ability).unwrap().0, *sphinx);
        assert_eq!(*game.get::<cards::Controller>(ability).unwrap(), p1.id);
        assert!(!game.is_tapped(hateflayer));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert_eq!(game.priority_player(), Some(p1.id));

        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let mut expected = counters::Counters::default();
        expected.add(MINUS_ONE_MINUS_ONE, 5);
        assert_eq!(game.get::<counters::Counters>(sphinx), Some(expected));
        assert_eq!(game.pt(sphinx), Some(crate::pt!(1, 1)));
        assert_eq!(game.damage(sphinx), 0);
        assert!(
            game.did_rows::<events::PutCounters>()
                .iter()
                .any(|row| row.arg == *events::PutCounters::AMOUNT
                    && row.value == frogmyr::Value::Int(5))
        );
        Ok(())
    }

    const TEST_TWO_ACTIVATED_ABILITIES: Card = Card {
        name: TestCardName("Test Two Activated Abilities"),
        definition: || {
            card! {
                cards::creature("Test Two Activated Abilities", cost![2], pt!(1, 1));
                activated(cost![R], gain_life(1)),
                activated(cost![G], draw(1)),
            }
        },
    };

    #[test]
    fn the_action_names_which_activated_ability() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_TWO_ACTIVATED_ABILITIES])
                .library([GRIZZLY_BEARS])
                .mana_pool(mana![R, G]),
            P2,
        ]);
        let [card] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_TWO_ACTIVATED_ABILITIES)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(card.activated_ability_at(terms::AbilityIndex(1)))])?;

        assert!(game.last_rejection().is_none());
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(HAND).of(p1));
        assert_eq!(game.life(p1), 20);
        let activations = game.did_rows::<events::Activate>();
        assert_eq!(
            activations.iter().filter(|row| row.arg == *events::Activate::PERMANENT).count(),
            1
        );
        assert!(activations.iter().any(|row| {
            row.arg == *events::Activate::ABILITY && row.value == frogmyr::Value::Int(1)
        }));
        Ok(())
    }

    #[test]
    fn hateflayer_deals_its_last_known_power_as_wither_counters_when_destroyed_in_response()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]).mana_pool(mana![2, R]),
            P2.battlefield([SPHINX_OF_THE_SECOND_SUN]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [sphinx] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.activate_ability(hateflayer.activated_ability()).targeting(sphinx).pass_priority(),
            p2.cast(murder).targeting(hateflayer).pass_priority(),
            p1.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(hateflayer).to(GRAVEYARD).of(p1));
        let mut expected = counters::Counters::default();
        expected.add(MINUS_ONE_MINUS_ONE, 5);
        assert_eq!(game.get::<counters::Counters>(sphinx), Some(expected));
        assert_eq!(game.pt(sphinx), Some(crate::pt!(1, 1)));
        assert_eq!(game.damage(sphinx), 0);
        assert!(
            game.did_rows::<events::PutCounters>()
                .iter()
                .any(|row| row.arg == *events::PutCounters::AMOUNT
                    && row.value == frogmyr::Value::Int(5))
        );
        Ok(())
    }

    #[test]
    fn hateflayer_ability_does_nothing_when_its_target_dies_in_response() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]).mana_pool(mana![2, R]),
            P2.battlefield([SPHINX_OF_THE_SECOND_SUN]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [sphinx] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.activate_ability(hateflayer.activated_ability()).targeting(sphinx).pass_priority(),
            p2.cast(murder).targeting(sphinx).pass_priority(),
            p1.pass_priority(),
        ])?;
        let [sphinx_buried] =
            game.player(p2).cards_in(GRAVEYARD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;
        let [murder_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(MURDER)?;
        game.play([p2.arrange_graveyard([sphinx_buried, murder_buried])])?;
        game.pass_priority_all()?;

        assert!(game.card(sphinx_buried).is_in(GRAVEYARD).of(p2));
        assert!(game.moved(sphinx).to(GRAVEYARD).of(p2));
        assert!(game.stack().is_empty());
        assert_eq!(game.did_rows::<events::PutCounters>(), Vec::new());
        assert!(game.card(hateflayer).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        let context = events::AbilityContext {
            spell_or_ability: *sphinx,
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers| {
                assert!(
                    !answers.rules.eval(&has_keyword(flying().id).of(THIS), &context, None),
                    "603.10: live evaluation must not read last-known keywords"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_pumped_hateflayer_deals_its_last_known_power_as_wither_counters_after_dying() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]).hand([GIANT_GROWTH]).mana_pool(mana![2, R, G]),
            P2.battlefield([SPHINX_OF_THE_SECOND_SUN]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [sphinx] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SPHINX_OF_THE_SECOND_SUN)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.cast(growth).targeting(hateflayer).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.activate_ability(hateflayer.activated_ability()).targeting(sphinx).pass_priority(),
            p2.cast(murder).targeting(hateflayer).pass_priority(),
            p1.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(hateflayer).to(GRAVEYARD).of(p1));
        assert!(game.did_rows::<events::PutCounters>().iter().any(|row| {
            row.arg == *events::PutCounters::AMOUNT && row.value == frogmyr::Value::Int(8)
        }));
        Ok(())
    }

    #[test]
    fn an_unpayable_activation_is_illegal_and_leaves_the_permanent_tapped() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_tapped([HATEFLAYER]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [hateflayer] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HATEFLAYER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        let err = game
            .play([p1.activate_ability(hateflayer.activated_ability()).targeting(bears)])
            .unwrap_err();

        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: hateflayer.into()
            })
        );
        assert!(game.stack().is_empty());
        assert!(game.is_tapped(hateflayer));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        Ok(())
    }

    #[test]
    #[ignore = "needs a card that waives an activation restriction: 602.5d/sorcery-timing"]
    fn a_card_can_waive_the_sorcery_timing_restriction() {}

    const TEST_SACRIFICE_TO_DRAW: Card = Card {
        name: TestCardName("Test Sacrifice To Draw"),
        definition: || {
            card! {
                cards::creature("Test Sacrifice To Draw", cost![1, G], pt!(2, 2));
                activated(sacrifice(one(another_creature())), draw(1)),
            }
        },
    };

    #[test]
    fn a_refused_activation_for_a_sacrifice_cost_is_listed_as_illegal() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.battlefield([TEST_SACRIFICE_TO_DRAW, GRIZZLY_BEARS]), P2]);
        let [source] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_SACRIFICE_TO_DRAW)?;
        let action = actions::Action::ActivateAbility {
            source: source.into(),
            ability: terms::AbilityIndex(0),
        };

        game.act(p1, action.clone())?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: source.into()
            })
        );
        assert!(game.stack().is_empty());
        let listed = game
            .app
            .world()
            .resource::<actions::LegalActions>()
            .actions
            .iter()
            .find(|(listed, _)| listed == &action)
            .map(|(_, legality)| legality.clone());
        assert!(
            matches!(&listed, Some(rules::Legality::Illegal(_))),
            "602.2: a refused activation is listed as illegal, got {listed:?}"
        );
        Ok(())
    }
}
