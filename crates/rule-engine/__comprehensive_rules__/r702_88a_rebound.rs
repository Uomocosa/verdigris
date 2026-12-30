use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut};

use crate::Did;
use crate::MAY;
use crate::Resolve;
use crate::STACK;
use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::stack;
use crate::zones;
use magic_vocabulary::terms;

/// 702.88a Rebound appears on some instants and sorceries. It represents a static ability that
/// functions while the spell is on the stack and may create a delayed triggered ability.
/// “Rebound” means “If this spell was cast from your hand, instead of putting it into your
/// graveyard as it resolves, exile it and, at the beginning of your next upkeep, you may cast
/// this card from exile without paying its mana cost.”
///
/// # See also
///
/// 603.7c A delayed triggered ability that refers to a particular object still affects it even
/// if the object changes characteristics. However, if that object is no longer in the zone it’s
/// expected to be in at the time the delayed triggered ability resolves, the ability won’t
/// affect it. (Note that if that object left that zone and then returned, it’s a new object and
/// thus won’t be affected. See rule 400.7.)
///
/// 608.2g If an effect gives a player the option to pay mana, they may activate mana abilities
/// before taking that action. If an effect specifically instructs or allows a player to cast a
/// spell during resolution, they do so by following the steps in rules 601.2a–i, except no
/// player receives priority after it’s cast. That spell becomes the topmost object on the stack,
/// and the currently resolving spell or ability continues to resolve, which may include casting
/// other spells this way. No other spells can normally be cast and no other abilities can
/// normally be activated during resolution.
///
/// # Notes
///
/// This rule performs the general cast-during-resolution effect
/// (`events::CastDuringResolution`) that rebound’s delayed triggered ability announces: it
/// offers the cast during resolution (608.2d), and on a yes casts the card following rules
/// 601.2a–i with no priority afterwards (608.2g), marking the spell with the announced
/// alternative cost (118.9) or the rebound free cost (702.88b). The outcome is readable by
/// the rest of the effect as `Did`’s `cast`: a decline, a card no longer in exile (603.7c),
/// a proposal with no legal target (601.2e), and a cast returned before it completes
/// (732.1) all report `cast: false`; only a completed cast (601.2i) reports `cast: true`.
/// On a no, and when the card is no longer in exile at resolution (603.7c), nothing happens
/// and the card stays where it is. The delayed triggered ability itself is created by the
/// rebound keyword's replacement: the exile move's follow-up effect (603.7a, 400.7j).
///
/// The zone the card must still be in is the cast’s `from`: the zone the card is in when
/// the effect announces the cast. Rebound and madness cast from exile, miracle (702.94a)
/// from hand. `603.7c`’s words (“expected to be in”) are that zone’s words. A cast without
/// paying its mana cost (118.9) takes its alternative-cost keyword id from the cast’s
/// `cause`, never a hard-coded rebound label.
pub fn r702_88a_rebound() -> ScheduleConfigs<ScheduleSystem> {
    (ask_about_the_card, take_the_cast_answer).chain()
}

fn ask_about_the_card(
    mut casts: MessageReader<Resolve<events::CastDuringResolution>>,
    mut asks: MessageWriter<actions::Ask>,
    mut answered: MessageWriter<actions::Answered>,
    mut did_casts: MessageWriter<Did<events::CastDuringResolution>>,
    mut pending_casts: ResMut<stack::PendingFreeCasts>,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
) {
    for cast in casts.read() {
        let cast = (**cast).clone();
        let expected = cast.from;
        let still_there =
            in_zones.get(cast.card).is_ok_and(|zone| lookup.contains(expected, **zone));
        bevy::log::debug!(
            target: "verdigris::702.88a",
            card = ?cast.card,
            player = ?cast.player,
            expected = ?expected,
            still_there,
            "702.88a: offering the cast during resolution"
        );
        if !still_there {
            did_casts.write(Did(events::CastDuringResolution {
                cast: false,
                ..cast
            }));
            continue;
        }
        let may = actions::Choice::Pick(actions::PickChoice::from_may(
            cast.player,
            cast.card,
            Some(cast.card),
        ));
        if cast.agreed {
            answered.write(actions::Answered {
                choice: may,
                answer: actions::Action::Choose(vec![cast.card]),
            });
        } else {
            asks.write(actions::Ask(may));
        }
        pending_casts.push(stack::PendingFreeCast {
            player: cast.player,
            cause: cast.cause,
            source: cast.source,
            cards: vec![cast.card],
            found: Some(cast.card),
            amount: 0,
            from: cast.from,
            payment: cast.payment,
        });
    }
}

fn card_parts(
    answers: &datalog::Answers,
    card: Entity,
) -> Option<(cards::CardDefinition, cards::Owner, bool)> {
    let definition = answers.rules.definitions.get(card).ok()?.clone();
    let entity = answers.rules.entities.get(card).ok()?;
    let owner = *entity.get::<cards::Owner>()?;
    let has_token = entity.get::<cards::Token>().is_some();
    Some((definition, owner, has_token))
}

fn take_the_cast_answer(
    mut answers: MessageReader<actions::Answered>,
    mut asks: MessageWriter<actions::Ask>,
    mut failures: ResMut<datalog::TranslationFailures>,
    mut did_casts: MessageWriter<Did<events::CastDuringResolution>>,
    mut pending_casts: ResMut<stack::PendingFreeCasts>,
    datalog_answers: datalog::Answers,
    lookup: zones::ZoneLookup,
    in_zones: Query<&zones::InZone>,
    mut commands: Commands,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != MAY {
            continue;
        }
        let Some(position) = pending_casts.iter().position(|pending| {
            (pending.player, pending.found) == (choice.player, choice.source)
                && pending.found.is_some_and(|found| {
                    choice.fixed().is_some_and(|candidates| candidates.contains(&found))
                })
        }) else {
            continue;
        };
        let pending = pending_casts.remove(position);
        let Some(found) = pending.found else {
            continue;
        };
        let accepted =
            matches!(&answered.answer, actions::Action::Choose(picked) if !picked.is_empty());
        let expected = pending.from;
        let still_there = in_zones.get(found).is_ok_and(|zone| lookup.contains(expected, **zone));
        let mut proposed = false;
        if accepted && still_there {
            let zones = &datalog_answers.rules.zones;
            let from_zone =
                zones.find(expected, Some(pending.player)).or_else(|| zones.find(expected, None));
            if let (Some(from_zone), Some(stack_zone)) = (from_zone, zones.find(STACK, None))
                && let Some((definition, owner, has_token)) = card_parts(&datalog_answers, found)
            {
                let alternative = match &pending.payment {
                    terms::Payment::WithoutPayingManaCost => terms::ActionCost::mana_only(
                        terms::KeywordId(*pending.cause),
                        cards::Mana::default(),
                        expected,
                    ),
                    terms::Payment::Instead(cost) => (**cost).clone(),
                };
                proposed = pending.cast_during_resolution(
                    &mut commands,
                    &mut asks,
                    &mut failures,
                    &datalog_answers,
                    &stack::FreeCast {
                        card: found,
                        definition,
                        owner,
                        has_token,
                        stack_zone,
                        from_zone,
                        from: expected,
                        alternative,
                        outcome: Some(stack::CastDuringResolutionOutcome {
                            card: found,
                            player: pending.player,
                            cause: pending.cause,
                            source: pending.source,
                            from: pending.from,
                            payment: pending.payment.clone(),
                        }),
                    },
                );
            }
        }
        if !proposed {
            did_casts.write(Did(events::CastDuringResolution {
                card: found,
                player: pending.player,
                cause: pending.cause,
                source: pending.source,
                from: pending.from,
                payment: pending.payment,
                cast: false,
                agreed: false,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND, MAY, ORDER_TRIGGERS, actions};

    #[test]
    fn faithless_salvaging_and_preys_vengeance_cast_from_hand_may_be_cast_free_from_exile_at_the_next_upkeep()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS])
                .hand([FAITHLESS_SALVAGING, PREYS_VENGEANCE, GRIZZLY_BEARS])
                .mana_pool(mana![1, R, G]),
            P2,
        ]);
        let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
        let [prey] = game.player(p1).cards_in(HAND).exactly::<1>(PREYS_VENGEANCE)?;
        let [battlefield_bears] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [discarded] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([p1.discard([discarded])])?;
        game.tick();
        game.tick();
        assert!(
            game.moved(salvaging).to(EXILE).of(p1),
            "702.88a rebound exiles it"
        );
        let [drawn] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.mana_pool(p1),
            mana![G],
            "the {{1}}{{R}} salvaging cost"
        );

        game.play([
            p1.cast(prey).targeting(battlefield_bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert!(
            game.moved(prey).to(EXILE).of(p1),
            "702.88a: the targeted rebound spell is exiled too"
        );
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "the {{G}} Prey's Vengeance cost"
        );

        let mut saw_free_cast = false;
        for _ in 0..200 {
            if game.moved(salvaging).to(GRAVEYARD).of(p1)
                && game.moved(prey).to(GRAVEYARD).of(p1)
                && game.pending_choice().is_none()
                && game.stack().count() == 0
            {
                break;
            }
            let Some(actions::Choice::Pick(choice)) = game.pending_choice() else {
                game.pass_priority_all()?;
                continue;
            };
            if choice.id == ORDER_TRIGGERS {
                let instances: Vec<Entity> = choice.fixed().unwrap().iter().copied().collect();
                assert_eq!(instances.len(), 2, "both rebound triggers are ordered");
                game.play([p1.order_triggers([instances[0], instances[1]])])?;
            } else if choice.id == MAY {
                game.play([p1.accept()])?;
                assert!(
                    game.stack().has(FAITHLESS_SALVAGING) || game.stack().has(PREYS_VENGEANCE),
                    "702.88a: each accepted rebound cast is on the stack at once"
                );
                saw_free_cast =
                    game.stack().has(FAITHLESS_SALVAGING) || game.stack().has(PREYS_VENGEANCE);
            } else if choice.id == actions::ChoiceId("701.9b/discard") {
                game.play([p1.discard([drawn])])?;
            } else {
                game.play([p1.choose([battlefield_bears])])?;
            }
        }
        assert!(saw_free_cast, "702.88a: cast for free at the upkeep");
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "no mana cost is paid for a rebound cast"
        );
        assert!(game.moved(salvaging).to(GRAVEYARD).of(p1));
        assert!(game.moved(prey).to(GRAVEYARD).of(p1));
        assert!(game.moved(drawn).to(GRAVEYARD).of(p1));
        assert_eq!(
            game.pt(battlefield_bears),
            Some(crate::pt!(4, 4)),
            "702.88a: the rebound cast of Prey's Vengeance targets the creature again"
        );
        game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        Ok(())
    }
}
