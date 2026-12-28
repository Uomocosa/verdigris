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
    use bevy::prelude::Entity;

    use crate::prelude::*;
    use vocabulary::ASSASSIN;
    use vocabulary::CAT;
    use vocabulary::ELF;
    use vocabulary::ZOMBIE;
    use vocabulary::card_text::activated;
    use vocabulary::card_text::{another_creature, one, sacrifice};
    use vocabulary::keywords::unearth;
    use vocabulary::prelude::VEHICLE;
    use vocabulary::terms;

    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::LIBRARY;
    use crate::MINUS_ONE_MINUS_ONE;
    use crate::MONSTROUS;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::SADDLED;
    use bevy::ecs::system::RunSystemOnce;

    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::datalog;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::rust;
    use crate::stack;
    use crate::testing::*;
    use crate::turns;
    use crate::zones;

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
    fn backup_grants_scorn_blade_berserkers_activated_ability_to_another_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SCORN_BLADE_BERSERKER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![B, 1]),
            P2,
        ]);
        let [berserker_card] =
            game.player(p1).cards_in(HAND).exactly::<1>(SCORN_BLADE_BERSERKER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(berserker_card).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        for _ in 0..5 {
            game.tick();
        }
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(PLUS_ONE_PLUS_ONE)),
            Some(1),
            "702.165a setup: the target got its counter"
        );
        game.play([p1.activate_ability(bears.activated_ability_at(terms::AbilityIndex(0)))])?;
        assert!(
            game.last_rejection().is_none(),
            "602.2a/613.1f: the granted activated ability can be activated, got {:?}",
            game.last_rejection()
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.moved(bears).to(GRAVEYARD).of(p1),
            "702.165a: the granted ability sacrifices its own creature"
        );
        assert!(
            game.player(p1).cards_in(HAND).has(GRIZZLY_BEARS),
            "702.165a: the granted ability draws a card"
        );
        let activations = game.did_rows::<events::Activate>();
        assert!(
            activations.iter().any(|row| row.arg == *events::Activate::PERMANENT
                && row.value == frogmyr::Value::Entity(bears.to_bits())),
            "602.2a: the activation names the creature with the granted ability"
        );
        assert!(
            activations
                .iter()
                .any(|row| row.arg == *events::Activate::ABILITY
                    && row.value == frogmyr::Value::Int(0)),
            "602.5c: the granted ability is its own entry in the creature's list"
        );
        Ok(())
    }

    const USHER_OF_THE_FALLEN: Card =
        Card::from_reference(vocabulary::testing::USHER_OF_THE_FALLEN);
    const HUMAN_WARRIOR_TOKEN: Card =
        Card::from_reference(vocabulary::testing::tokens::HUMAN_WARRIOR_TOKEN);
    const HAZARD_OF_THE_DUNES: Card =
        Card::from_reference(vocabulary::testing::HAZARD_OF_THE_DUNES);

    #[test]
    fn boast_only_after_attacking_and_once_each_turn() -> TestResult {
        fn listed_action(game: &MockGame, action: &actions::Action) -> Option<rules::Legality> {
            game.app
                .world()
                .resource::<actions::LegalActions>()
                .actions
                .iter()
                .find(|(a, _)| a == action)
                .map(|(_, l)| l.clone())
        }
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([USHER_OF_THE_FALLEN, TUNDRA, TUNDRA, TUNDRA, TUNDRA])
                .mana_pool(mana![1, W]),
            P2,
        ]);
        let [usher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(USHER_OF_THE_FALLEN)?;
        let [tundra_1, tundra_2, tundra_3, tundra_4] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(TUNDRA)?;
        let ability = actions::Action::ActivateAbility {
            source: usher.into(),
            ability: terms::AbilityIndex(0),
        };
        game.act(p1, ability.clone())?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: usher.into()
            })
        );
        let before = listed_action(&game, &ability);
        assert!(
            matches!(&before, Some(rules::Legality::Illegal(reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::ONLY_IF))),
            "the boast ability is listed as illegal before the creature attacked: {before:?}"
        );

        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([usher]),
        ])?;
        game.play([p1
            .activate_ability(tundra_1.mana_ability(cards::ManaType::from(cards::Color::White)))
            .activate_ability(tundra_2.mana_ability(cards::ManaType::from(cards::Color::White)))])?;
        assert_eq!(
            listed_action(&game, &ability),
            Some(rules::Legality::Legal),
            "the boast ability is listed as legal after the creature attacked"
        );
        game.play([p1.activate_ability(usher.activated_ability())])?;

        assert!(game.last_rejection().is_none());
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [human_warrior] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HUMAN_WARRIOR_TOKEN)?;
        assert!(game.has::<cards::Token>(human_warrior));
        assert_eq!(game.pt(human_warrior), Some(crate::pt!(1, 1)));
        assert_eq!(
            game.did_rows::<events::Activate>()
                .iter()
                .filter(|row| row.arg == *events::Activate::PERMANENT)
                .count(),
            1
        );

        game.play([p1
            .activate_ability(tundra_3.mana_ability(cards::ManaType::from(cards::Color::White)))
            .activate_ability(tundra_4.mana_ability(cards::ManaType::from(cards::Color::White)))])?;
        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: usher.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: usher.into()
            })
        );
        assert!(game.read_rules(|answers, _legal| {
            let event = events::Activate { permanent: *usher, player: p1.id, permanent_symbols: 0, ability: 0 };
            datalog::Solver::legality(answers, &event, p1.id).unwrap()
        }).is_some_and(|verdict| matches!(verdict, Some(rules::Legality::Illegal(ref reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::ONCE_EACH_TURN)))),
            "the second boast is the Datalog 602.5b once-each-turn restriction");
        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).matching(HUMAN_WARRIOR_TOKEN).len(),
            1
        );
        assert_eq!(
            game.did_rows::<events::Activate>()
                .iter()
                .filter(|row| row.arg == *events::Activate::PERMANENT)
                .count(),
            1
        );
        Ok(())
    }

    #[test]
    fn exhaust_activates_only_once() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([HAZARD_OF_THE_DUNES]).mana_pool(mana![12, G, G]),
            P2,
        ]);
        let [hazard] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HAZARD_OF_THE_DUNES)?;

        game.play([p1.activate_ability(hazard.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 3);
        assert_eq!(
            game.get::<counters::Counters>(hazard),
            Some(expected.clone())
        );
        assert_eq!(game.pt(hazard), Some(crate::pt!(7, 7)));

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: hazard.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: hazard.into()
            })
        );
        assert!(
            game.read_rules(|answers, _legal| {
                let event = events::Activate {
                    permanent: *hazard,
                    player: p1.id,
                    permanent_symbols: 0,
                    ability: 0,
                };
                datalog::Solver::legality(answers, &event, p1.id).unwrap()
            })
            .is_some_and(|verdict| matches!(verdict,
                Some(rules::Legality::Illegal(ref reasons))
                    if reasons.contains(&rules::Why::Restriction(events::activate::ONCE)))),
            "the second exhaust is the Datalog 602.5b once restriction"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(game.get::<counters::Counters>(hazard), Some(expected));
        assert_eq!(
            game.did_rows::<events::Activate>()
                .iter()
                .filter(|row| row.arg == *events::Activate::PERMANENT)
                .count(),
            1
        );
        Ok(())
    }

    #[test]
    fn monstrosity_adds_counters_and_marks_the_permanent_only_once() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([NESSIAN_ASP]).mana_pool(mana![19, G, G, G]), P2]);
        let [asp_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(NESSIAN_ASP)?;

        game.play([p1.cast(asp_in_hand).pass_priority(), p2.pass_priority()])?;
        let [asp] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NESSIAN_ASP)?;
        assert!(game.has::<cards::SummoningSick>(asp));

        game.play([p1.activate_ability(asp.activated_ability())])?;
        assert!(game.last_rejection().is_none());
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let mut monstrous = counters::Counters::default();
        monstrous.add(PLUS_ONE_PLUS_ONE, 4);
        assert_eq!(game.get::<counters::Counters>(asp), Some(monstrous.clone()));
        assert_eq!(game.pt(asp), Some(crate::pt!(8, 9)));
        assert!(game.get::<cards::Designations>(asp).is_some_and(|held| held.contains(MONSTROUS)));

        game.play([p1.activate_ability(asp.activated_ability())])?;
        assert!(
            game.last_rejection().is_none(),
            "701.37a: monstrosity has no use limit, so the second activation is legal and does nothing"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.get::<counters::Counters>(asp), Some(monstrous));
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
    fn cycling_from_hand_discards_itself_as_a_cost_and_draws_a_card() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SECLUDED_STEPPE]).library([GRIZZLY_BEARS]).mana_pool(mana![W]),
            P2,
        ]);
        let [steppe] = game.player(p1).cards_in(HAND).exactly::<1>(SECLUDED_STEPPE)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(steppe.activated_ability())])?;
        game.tick();

        assert!(game.last_rejection().is_none());
        assert!(game.stack().has_trigger(SECLUDED_STEPPE.trigger()));
        assert!(game.moved(steppe).to(GRAVEYARD).of(p1));
        assert!(game.card(bears).is_in(LIBRARY).of(p1));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        let [ability] = game.stack().exactly_trigger::<1>(SECLUDED_STEPPE.trigger())?;
        assert!(game.get::<stack::UnpaidCost>(ability).is_none());

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();

        assert!(game.stack().is_empty());
        assert!(game.moved(bears).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn cycling_cannot_be_activated_from_the_battlefield() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([SECLUDED_STEPPE]).mana_pool(mana![W]), P2]);
        let [steppe] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SECLUDED_STEPPE)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: steppe.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: steppe.into()
            })
        );
        assert!(game.stack().is_empty());
        Ok(())
    }

    #[test]
    fn mountaincycling_discards_itself_and_puts_a_mountain_from_the_library_into_hand() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::builder().seed(7).players([
            P1.hand([BEDHEAD_BEASTIE])
                .library([MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
                .mana_pool(mana![2]),
            P2,
        ]);
        let [beastie] = game.player(p1).cards_in(HAND).exactly::<1>(BEDHEAD_BEASTIE)?;
        let [chosen, other_mountain] = game.player(p1).cards_in(LIBRARY).exactly::<2>(MOUNTAIN)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(beastie.activated_ability())])?;
        game.tick();
        assert!(game.moved(beastie).to(GRAVEYARD).of(p1));
        assert!(game.stack().has_trigger(BEDHEAD_BEASTIE.trigger()));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();

        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        assert!(
            game.last_rejection().is_some(),
            "a non-Mountain cannot be found: {:?}",
            game.last_rejection()
        );
        game.act(p1, actions::Action::Choose(vec![chosen.into()]))?;
        game.tick();
        game.tick();

        assert!(game.moved(chosen).to(HAND).of(p1));
        assert!(game.card(other_mountain).is_in(LIBRARY).of(p1));
        assert!(game.card(bears).is_in(LIBRARY).of(p1));
        assert!(game.moved(beastie).to(GRAVEYARD).of(p1));

        assert!(
            !game.did_rows::<events::Shuffle>().is_empty(),
            "701.24: a shuffle happened"
        );
        let library = game.zone_entity(p1, LIBRARY).expect("p1 library");
        let order = game.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
            contents.get(library).map_or_default(|cards| cards.iter().copied().collect())
        });
        let mut expected = vec![Entity::from(other_mountain), Entity::from(bears)];
        let mut rng = rules::GameRng::seeded(7);
        for i in (1..expected.len()).rev() {
            let j = rng.next_below(i + 1);
            expected.swap(i, j);
        }
        assert_eq!(order, expected, "701.24a: the order is what the seed gives");

        let (mut game2, [p1b, p2b]) = MockGame::builder().seed(7).players([
            P1.hand([BEDHEAD_BEASTIE])
                .library([MOUNTAIN, MOUNTAIN, GRIZZLY_BEARS])
                .mana_pool(mana![2]),
            P2,
        ]);
        let [beastieb] = game2.player(p1b).cards_in(HAND).exactly::<1>(BEDHEAD_BEASTIE)?;
        let [chosenb, otherb] = game2.player(p1b).cards_in(LIBRARY).exactly::<2>(MOUNTAIN)?;
        let [bearsb] = game2.player(p1b).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;
        game2.play([p1b.activate_ability(beastieb.activated_ability())])?;
        game2.tick();
        game2.play([p1b.pass_priority(), p2b.pass_priority()])?;
        game2.tick();
        game2.tick();
        game2.act(p1b, actions::Action::Choose(vec![chosenb.into()]))?;
        game2.tick();
        game2.tick();
        let libraryb = game2.zone_entity(p1b, LIBRARY).expect("p1 library");
        let orderb = game2.with_query::<&zones::ZoneContents, Vec<Entity>>(|contents| {
            contents.get(libraryb).map_or_default(|cards| cards.iter().copied().collect())
        });
        let tags = |order: Vec<Entity>, mountain: Entity, bear: Entity| -> Vec<&'static str> {
            order
                .iter()
                .map(|e| {
                    if *e == mountain {
                        "mountain"
                    } else if *e == bear {
                        "bears"
                    } else {
                        "other"
                    }
                })
                .collect()
        };
        assert_eq!(
            tags(orderb, Entity::from(otherb), Entity::from(bearsb)),
            tags(order, Entity::from(other_mountain), Entity::from(bears)),
            "the same seed gives the same shuffle in a second game"
        );
        Ok(())
    }

    #[test]
    fn mountaincycling_may_find_nothing_even_though_a_mountain_is_in_the_library() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BEDHEAD_BEASTIE]).library([MOUNTAIN]).mana_pool(mana![2]),
            P2,
        ]);
        let [beastie] = game.player(p1).cards_in(HAND).exactly::<1>(BEDHEAD_BEASTIE)?;
        let [mountain] = game.player(p1).cards_in(LIBRARY).exactly::<1>(MOUNTAIN)?;

        game.play([p1.activate_ability(beastie.activated_ability())])?;
        game.tick();
        assert!(game.moved(beastie).to(GRAVEYARD).of(p1));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        game.act(p1, actions::Action::Choose(Vec::new()))?;
        game.tick();
        game.tick();

        assert!(game.card(mountain).is_in(LIBRARY).of(p1));
        assert!(!game.card(mountain).is_in(HAND).of(p1));
        assert!(game.moved(beastie).to(GRAVEYARD).of(p1));
        assert!(game.stack().is_empty());
        assert!(
            !game.did_rows::<events::Shuffle>().is_empty(),
            "701.24e: a shuffle of a one-card library still happens"
        );
        Ok(())
    }

    #[test]
    fn transmute_discards_itself_searches_for_the_same_mana_value_and_shuffles() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([DIMIR_INFILTRATOR])
                .library([MOUNTAIN, GRIZZLY_BEARS, MOUNTAIN])
                .mana_pool(mana![1, U, B]),
            P2,
        ]);
        let [infiltrator] = game.player(p1).cards_in(HAND).exactly::<1>(DIMIR_INFILTRATOR)?;
        let [mountain_a, mountain_b] = game.player(p1).cards_in(LIBRARY).exactly::<2>(MOUNTAIN)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(infiltrator.activated_ability())])?;
        game.tick();
        assert!(game.moved(infiltrator).to(GRAVEYARD).of(p1));
        assert!(game.stack().has_trigger(DIMIR_INFILTRATOR.trigger()));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();

        game.act(p1, actions::Action::Choose(vec![mountain_a.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(mountain_a.into()),
            }),
            "a card with a different mana value cannot be found: {:?}",
            game.last_rejection()
        );
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "the Grizzly Bears (mana value 2, same as the discarded card) can be found: {:?}",
            game.last_rejection()
        );
        game.tick();
        game.tick();

        assert!(game.moved(bears).to(HAND).of(p1));
        assert!(game.card(mountain_a).is_in(LIBRARY).of(p1));
        assert!(game.card(mountain_b).is_in(LIBRARY).of(p1));
        assert!(game.moved(infiltrator).to(GRAVEYARD).of(p1));
        assert!(
            !game.did_rows::<events::Shuffle>().is_empty(),
            "701.24: a shuffle happened"
        );

        let (mut upkeep, [p1, _p2]) = MockGame::builder().turn(1, turns::Step::Upkeep).players([
            P1.hand([DIMIR_INFILTRATOR]).library([GRIZZLY_BEARS]).mana_pool(mana![1, U, B]),
            P2,
        ]);
        let [infiltrator] = upkeep.player(p1).cards_in(HAND).exactly::<1>(DIMIR_INFILTRATOR)?;
        upkeep.act(
            p1,
            actions::Action::ActivateAbility {
                source: infiltrator.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            upkeep.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: infiltrator.into()
            }),
            "702.53a: transmute only as a sorcery, not in the upkeep"
        );
        assert!(upkeep.stack().is_empty());
        assert!(upkeep.card(infiltrator).is_in(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn transfigure_sacrifices_itself_searches_for_a_creature_of_the_same_mana_value_and_shuffles()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FLESHWRITHER])
                .library([LEYLINE_OF_THE_VOID, MURK_DWELLERS, GRIZZLY_BEARS])
                .mana_pool(mana![1, B, B]),
            P2,
        ]);
        let [writher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FLESHWRITHER)?;
        let [leyline] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LEYLINE_OF_THE_VOID)?;
        let [dwellers] = game.player(p1).cards_in(LIBRARY).exactly::<1>(MURK_DWELLERS)?;
        let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(writher.activated_ability())])?;
        game.tick();
        assert!(game.moved(writher).to(GRAVEYARD).of(p1));
        assert!(game.stack().has_trigger(FLESHWRITHER.trigger()));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();

        game.act(p1, actions::Action::Choose(vec![leyline.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(leyline.into()),
            }),
            "a non-creature card cannot be found: {:?}",
            game.last_rejection()
        );
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(bears.into()),
            }),
            "a creature with a different mana value cannot be found: {:?}",
            game.last_rejection()
        );
        game.act(p1, actions::Action::Choose(vec![dwellers.into()]))?;
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "the Murk Dwellers (mana value 4, same as the sacrificed permanent) can be found: {:?}",
            game.last_rejection()
        );
        game.tick();
        game.tick();

        assert!(game.moved(dwellers).to(BATTLEFIELD).of(p1));
        assert!(game.card(leyline).is_in(LIBRARY).of(p1));
        assert!(game.card(bears).is_in(LIBRARY).of(p1));
        assert!(game.moved(writher).to(GRAVEYARD).of(p1));
        assert!(
            !game.did_rows::<events::Shuffle>().is_empty(),
            "701.24: a shuffle happened"
        );
        Ok(())
    }

    #[test]
    fn steeling_stance_forecasts_only_during_its_owners_upkeep_once() -> TestResult {
        let (mut main_phase, [p1, _p2]) = MockGame::new([
            P1.hand([STEELING_STANCE]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![W]),
            P2,
        ]);
        let [stance] = main_phase.player(p1).cards_in(HAND).exactly::<1>(STEELING_STANCE)?;
        let [bears] = main_phase.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        main_phase.act(
            p1,
            actions::Action::ActivateAbility {
                source: stance.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            main_phase.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: stance.into()
            })
        );
        assert_eq!(main_phase.pt(bears), Some(crate::pt!(2, 2)));

        let (mut upkeep, [p1, p2]) = MockGame::builder().turn(1, turns::Step::Upkeep).players([
            P1.hand([STEELING_STANCE]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![W]),
            P2,
        ]);
        let [stance] = upkeep.player(p1).cards_in(HAND).exactly::<1>(STEELING_STANCE)?;
        let [bears] = upkeep.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        upkeep.play([p1.activate_ability(stance.activated_ability()).targeting(bears)])?;
        upkeep.play([p1.pass_priority(), p2.pass_priority()])?;
        upkeep.tick();
        upkeep.tick();

        assert!(upkeep.last_rejection().is_none());
        assert_eq!(upkeep.pt(bears), Some(crate::pt!(3, 3)));
        assert!(upkeep.card(stance).is_in(HAND).of(p1));
        assert_eq!(upkeep.mana_pool(p1), cards::ManaPool::EMPTY);

        upkeep.act(
            p1,
            actions::Action::ActivateAbility {
                source: stance.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            upkeep.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: stance.into()
            })
        );
        assert!(
            upkeep.read_rules(|answers, _legal| {
                let event = events::Activate {
                    permanent: *stance,
                    player: p1.id,
                    permanent_symbols: 0,
                    ability: 0,
                };
                datalog::Solver::legality(answers, &event, p1.id).unwrap()
            })
            .is_some_and(|verdict| matches!(verdict,
                Some(rules::Legality::Illegal(ref reasons))
                    if reasons.contains(&rules::Why::Restriction(events::activate::ONCE_EACH_TURN)))),
            "the second forecast is the Datalog 602.5b once-each-turn restriction"
        );
        assert_eq!(upkeep.pt(bears), Some(crate::pt!(3, 3)));
        assert_eq!(
            upkeep
                .did_rows::<events::Activate>()
                .iter()
                .filter(|row| row.arg == *events::Activate::PERMANENT)
                .count(),
            1
        );
        Ok(())
    }

    #[test]
    fn steeling_stance_forecast_out_of_turn_is_rejected_for_priority() -> TestResult {
        let (mut other_upkeep, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::Upkeep)
            .players([P1.hand([STEELING_STANCE]).mana_pool(mana![W]), P2.active()]);
        let [stance] = other_upkeep.player(p1).cards_in(HAND).exactly::<1>(STEELING_STANCE)?;

        assert_eq!(other_upkeep.turn().active, p2.id);
        other_upkeep.act(
            p1,
            actions::Action::ActivateAbility {
                source: stance.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            other_upkeep.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: stance.into()
            })
        );
        let verdict = other_upkeep.read_rules(|answers, _legal| {
            let event = events::Activate {
                permanent: *stance,
                player: p1.id,
                permanent_symbols: 0,
                ability: 0,
            };
            datalog::Solver::legality(answers, &event, p1.id).unwrap()
        });
        assert_eq!(
            verdict,
            Some(Some(rules::Legality::Illegal(vec![
                rules::Why::Restriction(events::activate::NO_PRIORITY),
                rules::Why::Restriction(events::activate::ONLY_IF),
            ]))),
            "out of turn the forecast lacks priority (117.1b) and fails its only_if (702.57b/602.1b): activate only during your upkeep"
        );
        Ok(())
    }

    #[test]
    fn scavenge_exiles_from_the_graveyard_and_puts_counters_equal_to_last_known_power() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([DREG_MANGLER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![3, B, G]),
            P2,
        ]);
        let [mangler] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREG_MANGLER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(mangler.activated_ability()).targeting(bears)])?;
        game.tick();

        assert!(game.last_rejection().is_none());
        assert!(game.stack().has_trigger(DREG_MANGLER.trigger()));
        assert!(game.moved(mangler).to(EXILE).of(p1));
        assert!(!game.card(mangler).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        let [ability] = game.stack().exactly_trigger::<1>(DREG_MANGLER.trigger())?;
        assert!(game.get::<stack::UnpaidCost>(ability).is_none());
        assert_eq!(game.get::<stack::ChosenTarget>(ability).unwrap().0, *bears);
        assert!(game.get::<zones::LastKnown>(mangler).is_some());

        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let mut expected = counters::Counters::default();
        expected.add(PLUS_ONE_PLUS_ONE, 3);
        assert_eq!(game.get::<counters::Counters>(bears), Some(expected));
        assert_eq!(game.pt(bears), Some(crate::pt!(5, 5)));
        assert!(
            game.did_rows::<events::PutCounters>()
                .iter()
                .any(|row| row.arg == *events::PutCounters::AMOUNT
                    && row.value == frogmyr::Value::Int(3))
        );
        Ok(())
    }

    #[test]
    fn scavenge_cannot_be_activated_from_the_battlefield() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([DREG_MANGLER]).mana_pool(mana![3, B, G]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [mangler] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREG_MANGLER)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: mangler.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: mangler.into()
            })
        );
        assert!(game.stack().is_empty());
        Ok(())
    }

    #[test]
    fn scavenge_cannot_be_activated_at_instant_speed() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
                P1.graveyard([DREG_MANGLER]).mana_pool(mana![3, B, G]),
                P2.battlefield([GRIZZLY_BEARS]),
            ]);
        let [mangler] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREG_MANGLER)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: mangler.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: mangler.into()
            })
        );
        assert!(game.stack().is_empty());
        assert!(
            game.read_rules(|answers, _legal| {
                let event = events::Activate {
                    permanent: *mangler,
                    player: p1.id,
                    permanent_symbols: 0,
                    ability: 0,
                };
                datalog::Solver::legality(answers, &event, p1.id).unwrap()
            })
            .is_some_and(|verdict| matches!(verdict,
                Some(rules::Legality::Illegal(ref reasons))
                    if reasons.contains(&rules::Why::Restriction(events::activate::SORCERY_TIMING)))),
            "the timing rejection is the Datalog 602.5d restriction"
        );
        assert!(
            game.read_rules(|answers, _legal| {
                let event = events::Activate {
                    permanent: *mangler,
                    player: p1.id,
                    permanent_symbols: 0,
                    ability: 0,
                };
                rust::Evaluator::illegal_reasons(&answers.rules, &event, None)
                    .contains(&rules::Why::Restriction(events::activate::SORCERY_TIMING))
            })
            .unwrap_or(false),
            "the timing rejection is also the Rust-path 602.5d restriction"
        );
        Ok(())
    }

    #[test]
    fn embalm_exiles_the_cat_and_creates_a_white_zombie_cat_token_with_lifelink_and_no_mana_cost()
    -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.graveyard([SACRED_CAT]).mana_pool(mana![W]), P2]);
        let [cat] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(SACRED_CAT)?;

        game.play([p1.activate_ability(cat.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.moved(cat).to(EXILE).of(p1));
        assert!(game.player(p1).cards_in(GRAVEYARD).has_no(SACRED_CAT));
        let [token] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SACRED_CAT)?;
        assert!(game.has::<cards::Token>(token));
        let definition = game.get::<cards::CardDefinition>(token).unwrap();
        assert_eq!(definition.name, "Sacred Cat".into());
        assert_eq!(definition.cost, cards::Mana::default());
        assert_eq!(
            game.get::<cards::EffectiveColors>(token).unwrap().to_vec(),
            vec![cards::Color::White]
        );
        assert!(definition.type_line.subtypes.contains(&CAT));
        assert!(definition.type_line.subtypes.contains(&ZOMBIE));
        assert_eq!(
            game.pt(token),
            Some(cards::PowerToughness {
                power: 1,
                toughness: 1,
            })
        );
        assert!(
            definition.keywords().any(|keyword| keyword == vocabulary::keywords::lifelink()),
            "the token is a copy, so it keeps lifelink"
        );
        Ok(())
    }

    #[test]
    fn eternalize_exiles_the_pouncer_and_creates_a_black_4_4_zombie_cat_token_with_double_strike_and_no_mana_cost()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([ADORNED_POUNCER]).mana_pool(mana![3, W, W]),
            P2,
        ]);
        let [pouncer] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ADORNED_POUNCER)?;

        game.play([p1.activate_ability(pouncer.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.moved(pouncer).to(EXILE).of(p1));
        assert!(game.player(p1).cards_in(GRAVEYARD).has_no(ADORNED_POUNCER));
        let [token] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ADORNED_POUNCER)?;
        assert!(game.has::<cards::Token>(token));
        let definition = game.get::<cards::CardDefinition>(token).unwrap();
        assert_eq!(definition.name, "Adorned Pouncer".into());
        assert_eq!(definition.cost, cards::Mana::default());
        assert_eq!(
            game.get::<cards::EffectiveColors>(token).unwrap().to_vec(),
            vec![cards::Color::Black]
        );
        assert!(definition.type_line.subtypes.contains(&CAT));
        assert!(definition.type_line.subtypes.contains(&ZOMBIE));
        assert_eq!(
            game.pt(token),
            Some(cards::PowerToughness {
                power: 4,
                toughness: 4,
            })
        );
        assert!(
            definition.keywords().any(|keyword| keyword == vocabulary::keywords::double_strike()),
            "the token is a copy, so it keeps double strike"
        );
        Ok(())
    }

    #[test]
    fn encore_exiles_the_adept_and_creates_a_hasty_copy_per_opponent_that_must_attack_and_is_sacrificed_at_the_next_end_step()
    -> TestResult {
        use crate::events;

        let (mut game, [p1, p2, p3]) = MockGame::new([
            P1.graveyard([BRIARBLADE_ADEPT]).mana_pool(mana![3, B]),
            P2,
            P3,
        ]);
        let [adept] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BRIARBLADE_ADEPT)?;

        game.play([p1.activate_ability(adept.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;

        assert!(game.moved(adept).to(EXILE).of(p1));
        assert!(game.player(p1).cards_in(GRAVEYARD).has_no(BRIARBLADE_ADEPT));
        let [token_a, token_b] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(BRIARBLADE_ADEPT)?;
        for token in [token_a, token_b] {
            assert!(game.has::<cards::Token>(token));
            let definition = game.get::<cards::CardDefinition>(token).unwrap();
            assert_eq!(definition.name, "Briarblade Adept".into());
            assert_eq!(
                game.get::<cards::EffectiveColors>(token).unwrap().to_vec(),
                vec![cards::Color::Black]
            );
            assert!(definition.type_line.subtypes.contains(&ELF));
            assert!(definition.type_line.subtypes.contains(&ASSASSIN));
            assert_eq!(
                game.pt(token),
                Some(cards::PowerToughness {
                    power: 3,
                    toughness: 4,
                })
            );
        }
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            for token in [token_a, token_b] {
                assert!(
                    answers
                        .rules
                        .characteristics(token.into(), true)
                        .keywords
                        .contains(&vocabulary::keywords::haste()),
                    "encore copies gain haste"
                );
                assert!(
                    answers.rules.required::<events::Attack>(token.into()),
                    "encore copies must attack this turn"
                );
            }
        })
        .unwrap();

        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p3.pass_to(turns::Step::DeclareAttackers),
        ])?;
        game.play([p1.choose_defending_player(p2)])?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p3.pass_to(turns::Step::DeclareAttackers),
        ])?;
        game.act(p1, actions::Action::DeclareAttackers(vec![]))?;
        let Some(actions::Rejected::CannotAttack { why, .. }) = game.last_rejection() else {
            panic!("declaring no attackers is illegal while the tokens can attack");
        };
        for token in [token_a, token_b] {
            assert!(
                why.contains(&actions::DeclarationWhy {
                    creature: Some(token.into()),
                    why: rules::Why::Required,
                }),
                "leaving a token out disobeys its attack requirement"
            );
            assert!(!game.is_attacking(token));
        }
        game.play([
            p1.pass_to(turns::Step::End),
            p2.pass_to(turns::Step::End),
            p3.pass_to(turns::Step::End),
        ])?;
        game.pass_priority()?;
        game.pass_priority_all()?;
        assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(BRIARBLADE_ADEPT));
        Ok(())
    }

    #[test]
    #[ignore = "needs a card that waives an activation restriction: 602.5d/sorcery-timing"]
    fn a_card_can_waive_the_sorcery_timing_restriction() {}

    const DREGSCAPE_ZOMBIE: Card = Card {
        name: TestCardName("Dregscape Zombie"),
        definition: || {
            card! {
                cards::creature("Dregscape Zombie", cost![1, B], pt!(2, 1)).subtype(ZOMBIE);
                unearth(cost![B]),
            }
        },
    };

    #[test]
    fn unearth_returns_a_graveyard_creature_with_haste_and_exiles_it_at_the_next_end_step()
    -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.graveyard([DREGSCAPE_ZOMBIE]).mana_pool(mana![B]), P2]);
        let [zombie] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

        game.play([p1.activate_ability(zombie.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.last_rejection().is_none());
        assert!(game.moved(zombie).to(BATTLEFIELD).of(p1));
        let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([returned]),
        ])?;
        assert!(game.is_attacking(returned));
        let delayed = game.with_query::<&stack::DelayedTrigger, _>(|found| {
            found
                .iter()
                .map(|trigger| (trigger.controller, trigger.objects.clone()))
                .collect::<Vec<_>>()
        });
        assert_eq!(delayed, [(p1.id, vec![Entity::from(returned)])]);

        game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
        game.pass_priority()?;
        assert!(
            game.trigger_sources().contains(&zombie.into()),
            "603.7e: the delayed trigger's source is the same as the source of the unearth ability, the card in the graveyard"
        );
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(game.moved(returned).to(EXILE).of(p1));
        Ok(())
    }

    #[test]
    fn unearth_exiles_a_returned_creature_destroyed_before_the_end_step() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([DREGSCAPE_ZOMBIE]).hand([MURDER]).mana_pool(mana![B, 1, B, B]),
            P2,
        ]);
        let [zombie] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREGSCAPE_ZOMBIE)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([p1.activate_ability(zombie.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

        game.play([
            p1.cast(murder).targeting(returned).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(returned).to(EXILE).of(p1));
        assert!(game.player(p1).cards_in(GRAVEYARD).has_no(DREGSCAPE_ZOMBIE));
        Ok(())
    }

    #[test]
    fn unearth_exiles_a_returned_creature_bounced_before_the_end_step() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([DREGSCAPE_ZOMBIE]).hand([UNSUMMON]).mana_pool(mana![B, U]),
            P2,
        ]);
        let [zombie] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREGSCAPE_ZOMBIE)?;
        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;

        game.play([p1.activate_ability(zombie.activated_ability())])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [returned] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

        game.play([
            p1.cast(unsummon).targeting(returned).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert!(game.moved(returned).to(EXILE).of(p1));
        assert!(game.player(p1).cards_in(HAND).has_no(DREGSCAPE_ZOMBIE));
        Ok(())
    }

    #[test]
    fn unearth_cannot_be_activated_from_the_battlefield() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([DREGSCAPE_ZOMBIE]).mana_pool(mana![B]), P2]);
        let [zombie] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: zombie.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: zombie.into()
            })
        );
        assert!(game.stack().is_empty());
        Ok(())
    }

    #[test]
    fn unearth_cannot_be_activated_at_instant_speed() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.graveyard([DREGSCAPE_ZOMBIE]).mana_pool(mana![B]), P2]);
        let [zombie] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(DREGSCAPE_ZOMBIE)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: zombie.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: zombie.into()
            })
        );
        assert!(game.stack().is_empty());
        Ok(())
    }

    #[test]
    fn equip_cannot_be_activated_during_combat() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
                P1.battlefield([BONESPLITTER, GRIZZLY_BEARS]).mana_pool(mana![1]),
                P2,
            ]);
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: bonesplitter.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: bonesplitter.into()
            })
        );
        assert!(game.stack().is_empty());
        assert!(
            game.read_rules(|answers, _legal| {
                let event = events::Activate {
                    permanent: *bonesplitter,
                    player: p1.id,
                    permanent_symbols: 0,
                    ability: 0,
                };
                datalog::Solver::legality(answers, &event, p1.id).unwrap()
            })
            .is_some_and(|verdict| matches!(verdict,
                Some(rules::Legality::Illegal(ref reasons))
                    if reasons.contains(&rules::Why::Restriction(events::activate::SORCERY_TIMING)))),
            "the timing rejection is the Datalog 602.5d restriction"
        );
        Ok(())
    }

    #[test]
    fn equip_cannot_be_activated_while_the_stack_is_not_empty() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BONESPLITTER, GRIZZLY_BEARS])
                .hand([LIGHTNING_BOLT])
                .mana_pool(mana![1, R]),
            P2,
        ]);
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(bolt).targeting(p2)])?;
        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: bonesplitter.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: bonesplitter.into()
            })
        );
        assert!(
            game.read_rules(|answers, _legal| {
                let event = events::Activate {
                    permanent: *bonesplitter,
                    player: p1.id,
                    permanent_symbols: 0,
                    ability: 0,
                };
                datalog::Solver::legality(answers, &event, p1.id).unwrap()
            })
            .is_some_and(|verdict| matches!(verdict,
                Some(rules::Legality::Illegal(ref reasons))
                    if reasons.contains(&rules::Why::Restriction(events::activate::SORCERY_TIMING)))),
            "the nonempty-stack rejection is the Datalog 307.5 restriction"
        );
        Ok(())
    }

    #[test]
    fn equip_cannot_target_an_opponents_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BONESPLITTER, GRIZZLY_BEARS]).mana_pool(mana![1]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bonesplitter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BONESPLITTER)?;
        let [opponent_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        let err = game
            .play([p1.activate_ability(bonesplitter.activated_ability()).targeting(opponent_bears)])
            .unwrap_err();

        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(opponent_bears.into())
            })
        );
        Ok(())
    }

    #[test]
    fn outlast_pays_cost_taps_and_puts_a_plus_one_plus_one_counter_on_resolution() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([DISOWNED_ANCESTOR]).mana_pool(mana![1, B]),
            P2,
        ]);
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;

        game.play([p1.activate_ability(ancestor.activated_ability())])?;
        game.tick();

        assert!(game.last_rejection().is_none());
        assert!(game.is_tapped(ancestor));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        assert!(game.stack().has_trigger(DISOWNED_ANCESTOR.trigger()));

        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let mut counters = counters::Counters::default();
        counters.add(PLUS_ONE_PLUS_ONE, 1);
        assert_eq!(game.get::<counters::Counters>(ancestor), Some(counters));
        assert_eq!(game.pt(ancestor), Some(crate::pt!(1, 5)));
        Ok(())
    }

    #[test]
    fn outlast_cannot_be_activated_during_combat() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
                P1.battlefield([DISOWNED_ANCESTOR]).mana_pool(mana![1, B]),
                P2,
            ]);
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: ancestor.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: ancestor.into()
            })
        );
        assert!(game.stack().is_empty());
        Ok(())
    }

    #[test]
    fn level_up_puts_a_level_counter_on_resolution_but_is_refused_outside_sorcery_timing()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_LEVELER]).hand([LIGHTNING_BOLT]).mana_pool(mana![1, R]),
            P2,
        ]);
        let [leveler] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_LEVELER)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(bolt).targeting(p2)])?;
        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: leveler.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: leveler.into()
            }),
            "702.87a: level up only as a sorcery, and the stack is not empty"
        );
        assert!(game.stack().has(LIGHTNING_BOLT));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 17);
        game.play([p1.activate_ability(leveler.activated_ability())])?;
        assert_eq!(game.last_rejection(), None);
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let mut counters = counters::Counters::default();
        counters.add(vocabulary::LEVEL, 1);
        assert_eq!(game.get::<counters::Counters>(leveler), Some(counters));
        assert_eq!(game.mana_pool(p1), mana![]);
        Ok(())
    }

    #[test]
    fn outlast_cannot_be_activated_when_tapped() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield_tapped([DISOWNED_ANCESTOR]).mana_pool(mana![1, B]),
            P2,
        ]);
        let [ancestor] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: ancestor.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: ancestor.into()
            })
        );
        assert!(game.stack().is_empty());
        assert!(game.is_tapped(ancestor));
        assert!(
            game.read_rules(|answers, _legal| {
                let event = events::Activate {
                    permanent: *ancestor,
                    player: p1.id,
                    permanent_symbols: 1,
                    ability: 0,
                };
                datalog::Solver::legality(answers, &event, p1.id).unwrap()
            })
            .is_some_and(|verdict| matches!(verdict,
                Some(rules::Legality::Illegal(ref reasons))
                    if reasons.contains(&rules::Why::Restriction(events::activate::TAP_SYMBOL_ON_TAPPED)))),
            "the tapped rejection is the Datalog 107.5 restriction"
        );
        Ok(())
    }

    #[test]
    fn reinforce_from_hand_discards_itself_and_puts_counters_on_target_on_resolution() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BURRENTON_BOMBARDIER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![2, W]),
            P2,
        ]);
        let [bombardier] = game.player(p1).cards_in(HAND).exactly::<1>(BURRENTON_BOMBARDIER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(bombardier.activated_ability()).targeting(bears)])?;
        game.tick();

        assert!(game.last_rejection().is_none());
        assert!(game.stack().has_trigger(BURRENTON_BOMBARDIER.trigger()));
        assert!(game.moved(bombardier).to(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
        let [ability] = game.stack().exactly_trigger::<1>(BURRENTON_BOMBARDIER.trigger())?;
        assert!(game.get::<stack::UnpaidCost>(ability).is_none());
        assert_eq!(game.get::<stack::ChosenTarget>(ability).unwrap().0, *bears);

        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let mut counters = counters::Counters::default();
        counters.add(PLUS_ONE_PLUS_ONE, 2);
        assert_eq!(game.get::<counters::Counters>(bears), Some(counters));
        assert_eq!(game.pt(bears), Some(crate::pt!(4, 4)));
        Ok(())
    }

    #[test]
    fn reinforce_cannot_be_activated_from_the_battlefield() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([BURRENTON_BOMBARDIER]).mana_pool(mana![2, W]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bombardier] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BURRENTON_BOMBARDIER)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: bombardier.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: bombardier.into()
            })
        );
        assert!(game.stack().is_empty());
        Ok(())
    }

    #[test]
    fn split_second_prevents_non_mana_activations_but_allows_mana_abilities() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KROSAN_GRIP]).battlefield([TUNDRA]).mana_pool(mana![2, G]),
            P2.battlefield([RULE_OF_LAW, DISOWNED_ANCESTOR, SCORN_BLADE_BERSERKER])
                .mana_pool(mana![1, B]),
        ]);
        let [grip] = game.player(p1).cards_in(HAND).exactly::<1>(KROSAN_GRIP)?;
        let [rule] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
        let [ancestor] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
        let [berserker] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SCORN_BLADE_BERSERKER)?;
        let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;

        game.play([p1.cast(grip).targeting(rule).pass_priority()])?;
        assert!(game.stack().has(KROSAN_GRIP));
        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            !legal.actions.iter().any(|(action, legality)| {
                matches!(action, actions::Action::ActivateAbility { source, .. } if *source == *ancestor)
                    && *legality == rules::Legality::Legal
            }),
            "702.61a: while split second is on the stack, the non-mana ability is not listed as activatable, got {:?}",
            legal.actions
        );

        let err = game.play([p2.activate_ability(ancestor.activated_ability())]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: ancestor.into()
            })
        );

        let err = game.play([p2.activate_ability(berserker.activated_ability())]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: berserker.into()
            }),
            "702.61a: split second stops a non-mana activated ability with no timing restriction"
        );

        game.play([
            p2.pass_priority(),
            p1.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::Blue))),
        ])?;
        assert!(game.last_rejection().is_none());
        assert_eq!(game.mana_pool(p1), mana![U]);
        Ok(())
    }

    #[test]
    fn crew_taps_another_creature_and_the_vehicle_becomes_a_creature_until_end_of_turn()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS]), P2]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.pt(skiff),
            None,
            "301.7a: a Vehicle that is not a creature has no P/T"
        );

        game.play([p1.activate_ability(skiff.activated_ability())])?;
        assert!(
            game.pending_choice().is_some(),
            "702.122a: choosing who crews is asked"
        );
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        let rejection_after_act = game.last_rejection().cloned();
        game.tick();
        game.tick();
        assert_eq!(rejection_after_act, None, "the crew choice was rejected");
        assert_eq!(
            game.pending_choice(),
            None,
            "the crew choice is still pending"
        );
        assert!(game.is_tapped(bears));
        assert!(!game.is_tapped(skiff));

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));
        assert!(game.has::<cards::Creature>(skiff));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let types = answers.characteristics(*skiff, false).types;
                assert!(types.contains(&cards::CardType::Artifact));
                assert!(types.contains(&cards::CardType::Creature));
                assert!(answers.characteristics(*skiff, false).subtypes.contains(VEHICLE));
            })
            .unwrap();

        game.play([p1.end_turn(), p2.end_turn()])?;
        assert_eq!(game.pt(skiff), None, "until end of turn");
        assert!(!game.has::<cards::Creature>(skiff));
        Ok(())
    }

    #[test]
    fn an_animated_vehicle_can_crew_another_vehicle() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([SKY_SKIFF, SKY_SKIFF, GRIZZLY_BEARS]), P2]);
        let [skiff_1, skiff_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SKY_SKIFF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(skiff_1.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(skiff_1), Some(crate::pt!(2, 3)));
        assert!(game.has::<cards::Creature>(skiff_1));

        game.play([p1.activate_ability(skiff_2.activated_ability())])?;
        assert_eq!(game.last_rejection().cloned(), None);
        game.act(p1, actions::Action::Choose(vec![skiff_1.into()]))?;
        let rejection = game.last_rejection().cloned();
        game.tick();
        game.tick();
        assert_eq!(
            rejection, None,
            "an animated Vehicle may crew another Vehicle"
        );
        assert!(game.is_tapped(skiff_1));
        assert!(!game.is_tapped(skiff_2));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(skiff_2), Some(crate::pt!(2, 3)));
        assert!(game.has::<cards::Creature>(skiff_2));
        Ok(())
    }

    #[test]
    fn choosing_too_little_total_power_is_rejected_and_the_pick_stays_open() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS]), P2]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(skiff.activated_ability())])?;
        game.act(p1, actions::Action::Choose(Vec::new()))?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::TotalPowerTooLow {
                    at_least: 1,
                    total: 0
                },
            })
        );
        assert!(game.pending_choice().is_some());
        assert!(!game.is_tapped(bears));

        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        game.tick();
        assert!(game.is_tapped(bears));
        Ok(())
    }

    #[test]
    fn crew_without_enough_total_power_cannot_be_activated() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([SKY_SKIFF]), P2]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let skiff_ability = actions::Action::ActivateAbility {
            source: skiff.into(),
            ability: terms::AbilityIndex(0),
        };

        game.act(p1, skiff_ability.clone())?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::CannotActivateAbility {
                permanent: skiff.into()
            })
        );
        assert!(game.stack().is_empty());
        assert!(game.pending_choice().is_none());
        let listed = game
            .app
            .world()
            .resource::<actions::LegalActions>()
            .actions
            .iter()
            .find(|(action, _)| action == &skiff_ability)
            .map(|(_, legality)| legality.clone());
        assert!(
            matches!(&listed, Some(rules::Legality::Illegal(reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::TAP_OTHERS_UNPAYABLE))),
            "the crew activation is listed illegal with no creature to tap: {listed:?}"
        );
        Ok(())
    }

    #[test]
    fn a_summoning_sick_creature_may_crew_a_vehicle() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SKY_SKIFF]).hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]),
            P2,
        ]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bears_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(bears_in_hand).pass_priority(), p2.pass_priority()])?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert!(game.has::<cards::SummoningSick>(bears));

        game.play([p1.activate_ability(skiff.activated_ability())])?;
        assert_eq!(game.last_rejection().cloned(), None);
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        game.tick();
        assert!(
            game.is_tapped(bears),
            "302.6 only restricts tap-symbol abilities and attacking"
        );
        Ok(())
    }

    #[test]
    fn crewing_twice_is_legal_and_the_vehicle_stays_a_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2,
        ]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(skiff.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![bears_1.into()]))?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));

        game.play([p1.activate_ability(skiff.activated_ability())])?;
        assert_eq!(game.last_rejection().cloned(), None);
        game.act(p1, actions::Action::Choose(vec![bears_2.into()]))?;
        game.tick();
        game.tick();
        assert!(game.is_tapped(bears_2));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));
        Ok(())
    }

    #[test]
    fn a_vehicle_cannot_crew_itself() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS, GRIZZLY_BEARS]),
            P2,
        ]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bears_1, bears_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(skiff.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![bears_1.into()]))?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));

        game.play([p1.activate_ability(skiff.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![skiff.into()]))?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(skiff.into()),
            }),
            "702.122a: tap any number of *other* creatures"
        );
        assert!(game.pending_choice().is_some());
        assert!(!game.is_tapped(skiff));

        game.act(p1, actions::Action::Choose(vec![bears_2.into()]))?;
        game.tick();
        game.tick();
        assert!(game.is_tapped(bears_2));
        Ok(())
    }

    #[test]
    fn giant_growth_on_a_crewed_vehicle_gives_5_6_until_end_of_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([SKY_SKIFF, GRIZZLY_BEARS]).hand([GIANT_GROWTH]).mana_pool(mana![G]),
            P2,
        ]);
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;

        game.play([p1.activate_ability(skiff.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(skiff), Some(crate::pt!(2, 3)));

        game.play([
            p1.cast(growth).targeting(skiff).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(skiff), Some(crate::pt!(5, 6)));

        game.play([p1.end_turn(), p2.end_turn()])?;
        assert_eq!(game.pt(skiff), None);
        assert!(!game.has::<cards::Creature>(skiff));
        Ok(())
    }

    #[test]
    fn saddle_cannot_be_activated_during_combat_but_is_legal_in_the_main_phase() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.battlefield([ALACRIAN_JAGUAR, GRIZZLY_BEARS]), P2]);
        let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: jaguar.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::CannotActivateAbility {
                permanent: jaguar.into()
            }),
            "702.171a: saddle only as a sorcery, and DeclareAttackers is not a main phase"
        );
        assert!(game.stack().is_empty());
        assert!(!game.is_tapped(bears));
        assert!(game.pending_choice().is_none());

        game.play([
            p1.pass_to(turns::Step::PostcombatMain),
            p2.pass_to(turns::Step::PostcombatMain),
            p1.activate_ability(jaguar.activated_ability()),
        ])?;
        assert_eq!(game.last_rejection().cloned(), None);
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        game.tick();
        assert!(game.is_tapped(bears));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert!(
            game.get::<cards::Designations>(jaguar).is_some_and(|held| held.contains(SADDLED)),
            "702.171a: in a main phase with an empty stack, saddle makes the Jaguar saddled"
        );
        Ok(())
    }

    #[test]
    fn saddle_without_any_other_creature_cannot_be_activated() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([ALACRIAN_JAGUAR]), P2]);
        let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
        let jaguar_ability = actions::Action::ActivateAbility {
            source: jaguar.into(),
            ability: terms::AbilityIndex(0),
        };

        game.act(p1, jaguar_ability.clone())?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::CannotActivateAbility {
                permanent: jaguar.into()
            }),
            "702.171a/118.3: no other creature, so nobody can pay the tap-others cost"
        );
        assert!(game.stack().is_empty());
        assert!(game.pending_choice().is_none());
        let listed = game
            .app
            .world()
            .resource::<actions::LegalActions>()
            .actions
            .iter()
            .find(|(action, _)| action == &jaguar_ability)
            .map(|(_, legality)| legality.clone());
        assert!(
            matches!(&listed, Some(rules::Legality::Illegal(reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::TAP_OTHERS_UNPAYABLE))),
            "the saddle activation is listed illegal with no creature to tap: {listed:?}"
        );
        Ok(())
    }

    #[test]
    fn a_mount_cannot_saddle_itself() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([ALACRIAN_JAGUAR, GRIZZLY_BEARS]), P2]);
        let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(jaguar.activated_ability())])?;
        assert!(game.pending_choice().is_some());
        game.act(p1, actions::Action::Choose(vec![jaguar.into()]))?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::NotAllowed(jaguar.into()),
            }),
            "702.171a: tap any number of *other* creatures, though the Jaguar is an untapped creature with power 4"
        );
        assert!(game.pending_choice().is_some());
        assert!(!game.is_tapped(jaguar));

        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        game.tick();
        assert!(game.is_tapped(bears));
        assert!(!game.is_tapped(jaguar));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert!(
            game.get::<cards::Designations>(jaguar).is_some_and(|held| held.contains(SADDLED)),
            "702.171a: paying with another creature saddles the Jaguar"
        );
        Ok(())
    }

    #[test]
    fn ninjutsu_returns_the_unblocked_attacker_and_the_ninja_deals_combat_damage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, ISLAND, ISLAND]).hand([NINJA_OF_THE_DEEP_HOURS]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [island_1, island_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISLAND)?;
        let [ninja] = game.player(p1).cards_in(HAND).exactly::<1>(NINJA_OF_THE_DEEP_HOURS)?;

        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.assert_legal_actions_agree()?;
        game.play([p1.activate_ability(ninja.activated_ability())])?;
        assert!(
            game.pending_choice().is_some(),
            "702.49a: choosing the unblocked attacker to return is asked"
        );
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        game.tick();
        game.play([
            p1.activate_ability(island_1.ability()),
            p1.activate_ability(island_2.ability()),
        ])?;
        game.tick();
        game.tick();
        assert!(
            game.moved(bears).to(HAND).of(p1),
            "702.49a: the returned attacker is in its owner's hand"
        );
        assert!(game.is_tapped(island_1) && game.is_tapped(island_2));
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.49a: the {{1}}{{U}} ninjutsu cost was paid"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [ninja] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NINJA_OF_THE_DEEP_HOURS)?;
        assert!(game.is_tapped(ninja), "702.49a: the ninja enters tapped");
        assert!(
            game.is_attacking(ninja),
            "702.49a: the ninja enters attacking"
        );
        assert_eq!(
            game.get::<cards::Attacking>(ninja).map(|attacking| *attacking),
            Some(p2.id),
            "702.49c: the ninja attacks the same player as the returned creature"
        );
        let attacks = game
            .did_rows::<events::Attack>()
            .into_iter()
            .filter(|row| row.arg == *events::Attack::ATTACKER)
            .count();
        assert_eq!(
            attacks, 1,
            "508.4: the ninja was never declared as an attacker, so no attacks trigger for it"
        );

        assert_eq!(
            game.life(p2),
            18,
            "702.49c: base 510.1b, the unblocked ninja deals its 2 combat damage to the defending player"
        );
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        Ok(())
    }

    #[test]
    fn ninjutsu_cannot_be_activated_before_blockers_are_declared() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([NINJA_OF_THE_DEEP_HOURS]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [ninja] = game.player(p1).cards_in(HAND).exactly::<1>(NINJA_OF_THE_DEEP_HOURS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: ninja.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: ninja.into()
            }),
            "702.49c: before blockers are declared an attacking creature is neither blocked nor unblocked"
        );
        assert!(game.card(ninja).is_in(HAND).of(p1));
        assert!(game.is_attacking(bears));
        Ok(())
    }

    #[test]
    fn ninjutsu_cannot_be_activated_with_only_a_blocked_attacker() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([NINJA_OF_THE_DEEP_HOURS]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [ninja] = game.player(p1).cards_in(HAND).exactly::<1>(NINJA_OF_THE_DEEP_HOURS)?;
        let [blocker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        game.play([
            p1.pass_to(turns::Step::DeclareBlockers),
            p2.pass_to(turns::Step::DeclareBlockers),
        ])?;
        game.play([p1.pass_priority(), p2.declare_blockers([(blocker, bears)])])?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: ninja.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotActivateAbility {
                permanent: ninja.into()
            }),
            "702.49a: no unblocked attacking creature you control can be returned"
        );
        assert!(game.card(ninja).is_in(HAND).of(p1));
        assert!(game.is_attacking(bears));
        Ok(())
    }

    #[test]
    fn stationing_puts_charge_counters_equal_to_the_tapped_creatures_power() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([BORG_SCOUT_SPHERE, GRIZZLY_BEARS, ALACRIAN_JAGUAR]),
            P2,
        ]);
        let [borg] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BORG_SCOUT_SPHERE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [jaguar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALACRIAN_JAGUAR)?;
        assert_eq!(game.pt(borg), None, "721.2c: not a creature below 6+");

        game.play([p1.activate_ability(borg.activated_ability())])?;
        assert!(
            game.pending_choice().is_some(),
            "702.184a: choosing who stations is asked"
        );
        game.act(p1, actions::Action::Choose(Vec::new()))?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::InvalidChoice {
                player: p1.id,
                why: actions::ChoiceWhy::TooFew { min: 1 },
            }),
            "702.184a: station taps another creature, not none"
        );
        assert!(game.pending_choice().is_some());
        game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
        game.tick();
        game.tick();
        assert!(game.is_tapped(bears));
        assert!(!game.is_tapped(borg));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        let mut two = counters::Counters::default();
        two.add(counters::CHARGE, 2);
        assert_eq!(game.get::<counters::Counters>(borg), Some(two));
        assert_eq!(
            game.pt(borg),
            None,
            "721.2b: below 6 charge counters it is not a creature"
        );
        assert!(!game.has::<cards::Creature>(borg));

        game.play([p1.activate_ability(borg.activated_ability())])?;
        game.act(p1, actions::Action::Choose(vec![jaguar.into()]))?;
        game.tick();
        game.tick();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        let mut six = counters::Counters::default();
        six.add(counters::CHARGE, 6);
        assert_eq!(game.get::<counters::Counters>(borg), Some(six));
        assert_eq!(
            game.pt(borg),
            Some(crate::pt!(5, 5)),
            "721.2b: at 6+ it is a creature with its printed P/T"
        );
        assert!(game.has::<cards::Creature>(borg));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*borg, false)
                        .keywords
                        .contains(&vocabulary::keywords::flying()),
                    "721.2a: at 6+ artifact creatures it controls have flying"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn station_cannot_be_activated_at_instant_speed() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.battlefield([BORG_SCOUT_SPHERE, GRIZZLY_BEARS]), P2]);
        let [borg] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BORG_SCOUT_SPHERE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: borg.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::CannotActivateAbility {
                permanent: borg.into()
            }),
            "702.184a: station only as a sorcery, and DeclareAttackers is not a main phase"
        );
        assert!(game.stack().is_empty());
        assert!(!game.is_tapped(bears));
        assert!(game.pending_choice().is_none());
        Ok(())
    }

    #[test]
    fn station_without_another_creature_cannot_be_activated() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.battlefield([BORG_SCOUT_SPHERE]), P2]);
        let [borg] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BORG_SCOUT_SPHERE)?;
        let borg_ability = actions::Action::ActivateAbility {
            source: borg.into(),
            ability: terms::AbilityIndex(0),
        };

        game.act(p1, borg_ability.clone())?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::CannotActivateAbility {
                permanent: borg.into()
            }),
            "702.184a/118.3: no other creature to tap, so the cost cannot be paid"
        );
        assert!(game.stack().is_empty());
        assert!(game.pending_choice().is_none());
        let listed = game
            .app
            .world()
            .resource::<actions::LegalActions>()
            .actions
            .iter()
            .find(|(action, _)| action == &borg_ability)
            .map(|(_, legality)| legality.clone());
        assert!(
            matches!(&listed, Some(rules::Legality::Illegal(reasons)) if reasons.contains(&rules::Why::Restriction(events::activate::TAP_OTHERS_UNPAYABLE))),
            "the station activation is listed illegal with no creature to tap: {listed:?}"
        );
        Ok(())
    }

    #[test]
    fn craft_exiles_the_permanent_and_a_material_and_returns_it_transformed() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([IDOL_OF_THE_DEEP_KING, SKY_SKIFF, GRIZZLY_BEARS])
                .mana_pool(mana![2, R]),
            P2,
        ]);
        let [idol] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(IDOL_OF_THE_DEEP_KING)?;
        let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.activate_ability(idol.activated_ability())])?;
        assert!(
            game.pending_choice().is_some(),
            "702.167a: choosing the material is asked while activating"
        );
        game.act(p1, actions::Action::Choose(vec![skiff.into()]))?;
        assert_eq!(
            game.last_rejection().cloned(),
            None,
            "the material choice is legal"
        );
        game.tick();
        game.tick();
        assert!(
            game.moved(idol).to(EXILE).of(p1),
            "702.167a: exile this permanent"
        );
        assert!(
            game.moved(skiff).to(EXILE).of(p1),
            "702.167a: exile the material"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        let crafted: Vec<_> = game
            .player(p1)
            .cards_in(BATTLEFIELD)
            .objects
            .iter()
            .filter_map(|object| match object {
                ZoneObject::Card { card, .. } => Some(*card),
                ZoneObject::Trigger { .. } => None,
            })
            .filter(|card| {
                game.get::<cards::CardDefinition>(*card)
                    .is_some_and(|definition| definition.up() == terms::Face::Back)
            })
            .collect();
        assert_eq!(crafted.len(), 1, "702.167a: the card returned transformed");
        let crafted = crafted[0];
        let definition = game.get::<cards::CardDefinition>(crafted).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Back,
            "702.167a/712.14a: returned transformed, back face up"
        );
        assert_eq!(*definition.name, "Sovereign's Macuahuitl");

        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.get::<cards::Enchanting>(crafted),
            Some(cards::Enchanting(*bears)),
            "the back face's enters trigger attaches it"
        );
        assert_eq!(
            game.pt(bears),
            Some(crate::pt!(4, 2)),
            "equipped creature gets +2/+0"
        );
        Ok(())
    }

    #[test]
    fn craft_exiles_a_graveyard_card_as_the_material() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([IDOL_OF_THE_DEEP_KING])
                .graveyard([BONESPLITTER])
                .mana_pool(mana![2, R]),
            P2,
        ]);
        let [idol] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(IDOL_OF_THE_DEEP_KING)?;
        let [bonesplitter] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BONESPLITTER)?;

        game.play([p1.activate_ability(idol.activated_ability())])?;
        assert!(
            game.pending_choice().is_some(),
            "702.167b: a graveyard card is a material"
        );
        game.act(p1, actions::Action::Choose(vec![bonesplitter.into()]))?;
        assert_eq!(
            game.last_rejection().cloned(),
            None,
            "the graveyard material is legal"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.tick();
        game.tick();

        assert!(
            game.moved(bonesplitter).to(EXILE).of(p1),
            "the graveyard material is exiled"
        );
        let crafted: Vec<_> = game
            .player(p1)
            .cards_in(BATTLEFIELD)
            .objects
            .iter()
            .filter_map(|object| match object {
                ZoneObject::Card { card, .. } => Some(*card),
                ZoneObject::Trigger { .. } => None,
            })
            .filter(|card| {
                game.get::<cards::CardDefinition>(*card)
                    .is_some_and(|definition| definition.up() == terms::Face::Back)
            })
            .collect();
        assert_eq!(crafted.len(), 1, "702.167a: returned transformed");
        Ok(())
    }

    #[test]
    fn craft_without_materials_cannot_be_activated() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([IDOL_OF_THE_DEEP_KING]).mana_pool(mana![2, R]),
            P2,
        ]);
        let [idol] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(IDOL_OF_THE_DEEP_KING)?;

        game.act(
            p1,
            actions::Action::ActivateAbility {
                source: idol.into(),
                ability: terms::AbilityIndex(0),
            },
        )?;
        assert_eq!(
            game.last_rejection().cloned(),
            Some(actions::Rejected::CannotActivateAbility {
                permanent: idol.into()
            }),
            "702.167a/118.3: no other artifact to exile, so the cost cannot be paid"
        );
        assert!(game.stack().is_empty());
        assert!(game.card(idol).is_in(BATTLEFIELD).of(p1));
        assert!(game.pending_choice().is_none());
        Ok(())
    }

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
