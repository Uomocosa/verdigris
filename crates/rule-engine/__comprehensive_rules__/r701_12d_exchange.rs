use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, With};
use std::collections::BTreeSet;

use crate::Attempt;
use crate::BATTLEFIELD;
use crate::Did;
use crate::Resolve;
use crate::actions;
use crate::cards;
use crate::events;
use crate::rules;
use crate::rust;
use crate::zones;
use vocabulary::logic::event::Event;

/// 701.12d Some spells or abilities may instruct a player to exchange cards in one zone with
/// cards in a different zone (for example, exiled cards and cards in a player’s hand). These
/// spells and abilities work the same as other “exchange” spells and abilities, except they can
/// exchange the cards only if all the cards are owned by the same player, and they can exchange
/// the cards even if one zone is empty.
///
/// # See also
///
/// 701.12a A spell or ability may instruct players to exchange something (for example, life
/// totals or control of two permanents) as part of its resolution. When such a spell or ability
/// resolves, if the entire exchange can’t be completed, no part of the exchange occurs.
///
/// 701.12e If a card in one zone is exchanged with a card in a different zone, and either of them
/// is attached to an object, that card stops being attached to that object and the other card
/// becomes attached to that object.
///
/// # Notes
///
/// 701.12d’s “even if one zone is empty” is a zone-wide exchange (701.12f); this event exchanges
/// one named card with one named card, so a missing card has nothing to exchange with. Control
/// (701.12b), life-total (701.12c) and numerical (701.12g) exchanges are not this event. A
/// replacement effect that redirects one half’s move after the checks below (614.6 “If an event
/// is replaced, it never happens”) is not predicted: the checks read restrictions on both moves
/// beforehand, so a “can’t” on either half stops both halves, but a redirection of one half is
/// not known before the event is announced.
///
/// The instructions after an exchange choice in the same effect settle before the answer:
/// the performer writes the `ExchangeRequest` and the following kinds in one pass, so a
/// following instruction can run before the exchange happens. That differs from 608.2c,
/// "follows its instructions in the order written". The untargeted `Choose` waits for its
/// answer (608.2d, `r608_2d_choose_on_resolution`); exchanging does not yet.
/// No ignored test stands for it yet: no pool card writes an exchange choice with a following
/// instruction in the same effect, so no `MockGame` scenario reaches it.
///
/// Both halves are planned before either card moves: the same-owner check, each card taking
/// over the other’s attachment (checked against its enchant filter and the attach restrictions),
/// refusal of an Aura that would enter the battlefield unattached, and a restriction check on
/// both moves. The entering card’s attachment is set before its move, so it is never an
/// unattached Aura on the battlefield.
pub fn r701_12d_exchange() -> ScheduleConfigs<ScheduleSystem> {
    (
        ask_which_card,
        exchange_chosen_card,
        Attempt::<events::Exchange>::resolved_by(perform_exchange),
    )
        .chain()
}

type ExchangePlan = (
    Entity,
    Entity,
    Entity,
    Entity,
    Option<Entity>,
    Option<Entity>,
);

fn exchange_plan(
    object: Entity,
    other: Entity,
    cause: rules::EventId,
    owners: &Query<&cards::Owner>,
    in_zones: &Query<&zones::InZone>,
    enchanting: &Query<&cards::Enchanting>,
    tokens: &Query<(), With<cards::Token>>,
    zones: &zones::ZoneLookup,
    answers: &rules::Rules,
) -> Option<ExchangePlan> {
    if object == other || tokens.contains(object) || tokens.contains(other) {
        return None;
    }
    if owners.get(object).ok()? != owners.get(other).ok()? {
        bevy::log::debug!(
            target: "verdigris::701.12d",
            ?object,
            ?other,
            "exchange refused: different owners"
        );
        return None;
    }
    let object_zone = **in_zones.get(object).ok()?;
    let other_zone = **in_zones.get(other).ok()?;
    if object_zone == other_zone {
        return None;
    }
    let attachment_for_other = enchanting.get(object).ok().map(|held| **held);
    let attachment_for_object = enchanting.get(other).ok().map(|held| **held);
    for (card, attachment, destination) in [
        (object, attachment_for_object, other_zone),
        (other, attachment_for_other, object_zone),
    ] {
        let definition = answers.definitions.get(card).ok()?;
        match attachment {
            Some(target) => {
                let context = events::AbilityContext {
                    spell_or_ability: card,
                };
                let enchant_legal = definition
                    .enchant()
                    .is_none_or(|filter| answers.eval(&filter, &context, Some(target)));
                let attach = events::Attach {
                    object: card,
                    target,
                    cause,
                };
                if !enchant_legal || !rust::Evaluator::legal(answers, &attach) {
                    bevy::log::debug!(
                        target: "verdigris::701.12e",
                        ?card,
                        ?target,
                        "exchange refused: the card cannot be attached to the other card’s object"
                    );
                    return None;
                }
            }
            None => {
                if definition.enchant().is_some() && zones.contains(BATTLEFIELD, destination) {
                    bevy::log::debug!(
                        target: "verdigris::701.12e",
                        ?card,
                        "exchange refused: an Aura would enter the battlefield unattached"
                    );
                    return None;
                }
            }
        }
    }
    for (card, to, from) in [
        (object, other_zone, object_zone),
        (other, object_zone, other_zone),
    ] {
        let movement = events::MoveToZone {
            exiled_by: None,
            object: card,
            to,
            from: Some(from),
            cause,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face: None,
            then: None,
        };
        if !rust::Evaluator::legal(answers, &movement) {
            bevy::log::debug!(
                target: "verdigris::701.12a",
                ?card,
                "exchange refused: one half of the exchange cannot be completed"
            );
            return None;
        }
    }
    Some((
        other_zone,
        object_zone,
        object_zone,
        other_zone,
        attachment_for_other,
        attachment_for_object,
    ))
}

fn ask_which_card(
    mut requests: MessageReader<events::ExchangeRequest>,
    mut asks: MessageWriter<actions::Ask>,
    mut exchanges: MessageWriter<Attempt<events::Exchange>>,
    owners: Query<&cards::Owner>,
    in_zones: Query<&zones::InZone>,
    enchanting: Query<&cards::Enchanting>,
    tokens: Query<(), With<cards::Token>>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for request in requests.read() {
        let context = events::AbilityContext {
            spell_or_ability: request.source,
        };
        let candidates: Vec<Entity> = answers
            .entities
            .iter()
            .map(|entity| entity.id())
            .filter(|candidate| {
                *candidate != request.object
                    && answers.eval(&request.filter, &context, Some(*candidate))
                    && exchange_plan(
                        request.object,
                        *candidate,
                        request.cause,
                        &owners,
                        &in_zones,
                        &enchanting,
                        &tokens,
                        &zones,
                        &answers,
                    )
                    .is_some()
            })
            .collect();
        bevy::log::debug!(
            target: "verdigris::701.12d",
            object = ?request.object,
            candidates = ?candidates,
            "exchange candidates"
        );
        match candidates.as_slice() {
            [] => {}
            [only] => {
                exchanges.write(Attempt(events::Exchange {
                    object: request.object,
                    other: *only,
                    cause: request.cause,
                }));
            }
            many => {
                asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
                    id: events::EXCHANGE,
                    player: request.player,
                    source: Some(request.object),
                    among: actions::Candidates::Checked {
                        candidates: many.iter().copied().collect::<BTreeSet<_>>(),
                        check: actions::CandidateCheck::Exchange {
                            cause: request.cause,
                            object: request.object,
                        },
                    },
                    count: actions::Count::exactly(1),
                    ordered: false,
                })));
            }
        }
    }
}

fn exchange_chosen_card(
    mut answers: MessageReader<actions::Answered>,
    mut exchanges: MessageWriter<Attempt<events::Exchange>>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != events::EXCHANGE {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let actions::Candidates::Checked {
            check: actions::CandidateCheck::Exchange { cause, .. },
            ..
        } = &choice.among
        else {
            continue;
        };
        let (Some(object), Some(other)) = (choice.source, chosen.first().copied()) else {
            continue;
        };
        exchanges.write(Attempt(events::Exchange {
            object,
            other,
            cause: *cause,
        }));
    }
}

fn perform_exchange(
    mut exchanges: MessageReader<Resolve<events::Exchange>>,
    mut moves: MessageWriter<Attempt<events::MoveToZone>>,
    mut did_exchanges: MessageWriter<Did<events::Exchange>>,
    mut commands: Commands,
    owners: Query<&cards::Owner>,
    in_zones: Query<&zones::InZone>,
    enchanting: Query<&cards::Enchanting>,
    tokens: Query<(), With<cards::Token>>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for exchange in exchanges.read() {
        let Some(plan) = exchange_plan(
            exchange.object,
            exchange.other,
            exchange.cause,
            &owners,
            &in_zones,
            &enchanting,
            &tokens,
            &zones,
            &answers,
        ) else {
            bevy::log::debug!(
                target: "verdigris::701.12a",
                ?exchange,
                "exchange refused: the entire exchange cannot be completed"
            );
            continue;
        };
        let (
            object_to,
            other_to,
            object_zone,
            other_zone,
            attachment_for_other,
            attachment_for_object,
        ) = plan;
        if let Some(target) = attachment_for_other {
            commands.entity(exchange.other).insert(cards::Enchanting(target));
        }
        if let Some(target) = attachment_for_object {
            commands.entity(exchange.object).insert(cards::Enchanting(target));
        }
        let movement = |object: Entity, to: Entity, from: Entity| {
            Attempt(events::MoveToZone {
                exiled_by: None,
                object,
                to,
                from: Some(from),
                cause: events::Exchange::ID,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                then: None,
            })
        };
        moves.write(movement(exchange.object, object_to, object_zone));
        moves.write(movement(exchange.other, other_to, other_zone));
        did_exchanges.write(Did(**exchange));
        bevy::log::trace!(
            target: "verdigris::701.12d",
            ?exchange,
            "exchange performed"
        );
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::pt;
    use crate::testing::*;
    use vocabulary::terms;

    #[test]
    fn aura_swap_exchanges_this_permanent_with_an_aura_card_in_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ARCANUM_WINGS, HOLY_STRENGTH])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![1, U, 2, U]),
            P2,
        ]);
        let [wings] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANUM_WINGS)?;
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(wings).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;
        assert_eq!(
            game.get::<cards::Enchanting>(wings),
            Some(cards::Enchanting(*bears))
        );
        assert_eq!(game.pt(bears), Some(pt!(2, 2)));

        game.play([
            p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.accept()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(game.mana_pool(p1), mana![]);
        let [strength_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HOLY_STRENGTH)?;
        assert_eq!(
            game.get::<cards::Enchanting>(strength_on_battlefield),
            Some(cards::Enchanting(*bears))
        );
        assert!(game.moved(strength).to(BATTLEFIELD).of(p1));
        assert!(game.moved(wings).to(HAND).of(p1));
        assert!(game.player(p1).cards_in(HAND).has(ARCANUM_WINGS));
        assert_eq!(game.pt(bears), Some(pt!(3, 4)));
        assert!(
            game.did_rows::<crate::events::Exchange>()
                .iter()
                .any(|row| row.value == frogmyr::Value::Entity((*wings).to_bits()))
        );
        Ok(())
    }

    #[test]
    fn aura_swap_player_picks_one_of_two_aura_cards_in_hand() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ARCANUM_WINGS, HOLY_STRENGTH, HYENA_UMBRA])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![1, U, 2, U]),
            P2,
        ]);
        let [wings] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANUM_WINGS)?;
        let [hyena] = game.player(p1).cards_in(HAND).exactly::<1>(HYENA_UMBRA)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(wings).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;

        game.play([
            p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.accept()])?;
        game.act(p1, actions::Action::Choose(vec![*hyena]))?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(game.mana_pool(p1), mana![]);
        let [hyena_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HYENA_UMBRA)?;
        assert_eq!(
            game.get::<cards::Enchanting>(hyena_on_battlefield),
            Some(cards::Enchanting(*bears))
        );
        assert!(game.player(p1).cards_in(HAND).has(ARCANUM_WINGS));
        assert!(game.player(p1).cards_in(HAND).has(HOLY_STRENGTH));
        assert_eq!(game.pt(bears), Some(pt!(3, 3)));
        assert!(
            game.did_rows::<crate::events::Exchange>().iter().any(|row| {
                row.arg == *crate::events::Exchange::CAUSE
                    && row.value == frogmyr::Value::from(crate::RESOLUTION_CAUSE)
            })
        );
        Ok(())
    }

    #[test]
    fn aura_swap_does_nothing_when_the_player_declines() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ARCANUM_WINGS, HOLY_STRENGTH])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![1, U, 2, U]),
            P2,
        ]);
        let [wings] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANUM_WINGS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(wings).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;

        game.play([
            p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.decline()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(
            game.get::<cards::Enchanting>(wings),
            Some(cards::Enchanting(*bears))
        );
        assert!(game.card(wings).is_in(BATTLEFIELD).of(p1));
        assert!(game.player(p1).cards_in(HAND).has(HOLY_STRENGTH));
        assert_eq!(game.pt(bears), Some(pt!(2, 2)));
        Ok(())
    }

    #[test]
    fn aura_swap_without_an_aura_card_in_hand_does_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ARCANUM_WINGS, GRIZZLY_BEARS])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![1, U, 2, U]),
            P2,
        ]);
        let [wings] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANUM_WINGS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(wings).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;

        game.play([
            p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.last_rejection().is_none());
        assert_eq!(game.mana_pool(p1), mana![]);
        assert_eq!(
            game.get::<cards::Enchanting>(wings),
            Some(cards::Enchanting(*bears))
        );
        assert!(game.card(wings).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.pt(bears), Some(pt!(2, 2)));
        Ok(())
    }

    #[test]
    fn aura_swap_cannot_exchange_with_an_aura_that_cannot_enchant_that_permanent() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ARCANUM_WINGS, DEAD_WEIGHT]).mana_pool(mana![1, U, B, 2, U]),
            P2.battlefield([WHITE_KNIGHT]),
        ]);
        let [wings] = game.player(p1).cards_in(HAND).exactly::<1>(ARCANUM_WINGS)?;
        let [knight] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(WHITE_KNIGHT)?;

        game.play([
            p1.cast(wings).targeting(knight).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;
        assert_eq!(
            game.get::<cards::Enchanting>(wings),
            Some(cards::Enchanting(*knight))
        );

        game.play([
            p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.accept()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(
            game.get::<cards::Enchanting>(wings),
            Some(cards::Enchanting(*knight))
        );
        assert!(game.card(wings).is_in(BATTLEFIELD).of(p1));
        assert!(game.player(p1).cards_in(HAND).has(DEAD_WEIGHT));
        assert_eq!(game.pt(knight), Some(pt!(2, 2)));
        Ok(())
    }

    #[test]
    #[ignore = "needs a fixture that grants control of an Aura: Act of Treason targets a creature, and MockGame setup cannot attach an Aura its controller does not own"]
    fn aura_swap_cannot_exchange_an_aura_its_controller_does_not_own() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield_owned_by(&P2, [ARCANUM_WINGS])
                .hand([HOLY_STRENGTH])
                .mana_pool(mana![2, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [wings] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ARCANUM_WINGS)?;

        game.play([
            p1.activate_ability(wings.activated_ability_at(terms::AbilityIndex(0))).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.accept()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.card(wings).is_in(BATTLEFIELD).of(p1));
        assert!(game.player(p1).cards_in(HAND).has(HOLY_STRENGTH));
        Ok(())
    }
}
