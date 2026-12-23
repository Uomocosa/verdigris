use std::collections::{BTreeMap, BTreeSet};

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, ResMut};

use crate::actions;
#[cfg(test)]
use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
#[cfg(test)]
use crate::testing::{MockGame, TestCard, TestPlayer, TestResult};
#[cfg(test)]
use crate::turns;
#[cfg(test)]
use crate::{EXILE, GRAVEYARD};
use vocabulary::logic;

/// 608.2d If an effect of a spell or ability offers any choices other than choices already made as
/// part of casting the spell, activating the ability, or otherwise putting the spell or ability on
/// the stack, the player announces these while applying the effect. The player can’t choose an
/// option that’s illegal or impossible, with the exception that having a library with no cards in
/// it doesn’t make drawing a card an impossible action (see rule 121.3). If an effect divides or
/// distributes something, such as damage or counters, as a player chooses among any number of
/// untargeted players and/or objects, the player chooses the amount and division such that each
/// chosen player or object receives at least one of whatever is being divided. (Note that if an
/// effect divides or distributes something, such as damage or counters, as a player chooses among
/// some number of target objects and/or players, the amount and division were determined as the
/// spell or ability was put onto the stack rather than at this time; see rule 601.2d.)
///
/// # Notes
///
/// A choice whose effect carries a `then` is applied here, to each chosen object. A choice
/// with a purpose but no `then` is still asked here; the rule that owns the purpose reads
/// the `Answered` itself (and, when the legal objects are exactly the count and nothing is
/// asked, reads the `ChooseRequest`).
///
/// While a choice is unanswered, the rest of the resolving effect waits (608.2c, "follows
/// its instructions in the order written"): `r608_2_r608_2c_resolve` holds the instructions
/// after the choice and resumes them only after the answer is applied here. A `Choose`
/// nested inside another kind (a conditional branch, `Each`) is not split that way, so
/// instructions after it can still settle first. The same waiting is missing for the older
/// request kinds (sacrifice, discard, exchange, search): their siblings settle before the
/// answer, differing from 608.2c's "follows its instructions in the order written".
///
/// "If an effect divides or distributes something, such as damage or counters, as a player
/// chooses among any number of untargeted players and/or objects, the player chooses the
/// amount and division such that each chosen player or object receives at least one of
/// whatever is being divided" (608.2d) is not covered: `Choose` picks whole objects only,
/// so no amount or division can be expressed yet. No card in the pool divides this way.
///
/// The chooser is the player the text names: a `may` subject is resolved and carried on the
/// request, never replaced by the controller; with no named subject, the affected players
/// choose, or the controller when the text names nobody (as Kor Skyfisher's "a permanent
/// you control" names its controller). No card text today names a non-controller `may`
/// chooser (`You::may` is the only may builder), so that path is exercised only by the
/// performer's unit test. A cantrip like protection or a generic filter naming no zone
/// still rechecks the filter at apply time (400.7: the same object only).
///
/// # See also
///
/// 115.10a Just because an object or player is being affected by a spell or ability doesn’t make
/// that object or player a target of that spell or ability. Unless that object or player is
/// identified by the word “target” in the text of that spell or ability, or the rule for that
/// keyword ability, it’s not a target.
///
/// 118.12a Some spells, activated abilities, and triggered abilities read, “[Do something] unless
/// [a player does something else].” This means the same thing as “[A player may do something
/// else]. If [that player doesn’t], [do something].”
pub fn r608_2d_choose_on_resolution() -> ScheduleConfigs<ScheduleSystem> {
    (ask_which_objects, apply_chosen_objects).chain()
}

fn release_choose(
    may: &mut stack::ResolutionMayState,
    resolutions: &mut MessageWriter<stack::Resolution>,
    spell: Entity,
) {
    if may.choose_pending == Some(spell) && may.choose_outstanding > 0 {
        may.choose_outstanding = may.choose_outstanding.saturating_sub(1);
        if may.choose_outstanding == 0 {
            resolutions.write(stack::Resolution(spell));
        }
    }
}

fn still_chosen(
    chosen: Entity,
    filter: &logic::Filter,
    zones: &BTreeMap<Entity, Entity>,
    source: Entity,
    answers: &rules::Rules,
) -> bool {
    if answers.entities.get(chosen).is_err() {
        return false;
    }
    let Some(snapshot) = zones.get(&chosen) else {
        return false;
    };
    let current = answers.in_zone.get(chosen).map_or(Entity::PLACEHOLDER, |zone| **zone);
    if current != *snapshot {
        return false;
    }
    let context = events::AbilityContext {
        spell_or_ability: source,
    };
    answers.eval(filter, &context, Some(chosen))
}

fn ask_which_objects(
    mut requests: MessageReader<events::ChooseRequest>,
    mut asks: MessageWriter<actions::Ask>,
    mut commands: Commands,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    players: players::Players,
    answers: rules::Rules,
) {
    let may = may.as_mut();
    for request in requests.read() {
        let Some(affected) =
            players.still_in_the_game().into_iter().find(|player| player.id == request.player)
        else {
            release_choose(may, &mut resolutions, request.spell);
            continue;
        };
        let context = events::AbilityContext {
            spell_or_ability: request.source,
        };
        let candidates: Vec<Entity> = answers
            .entities
            .iter()
            .map(|entity| entity.id())
            .filter(|candidate| answers.eval(&request.filter, &context, Some(*candidate)))
            .collect();
        bevy::log::debug!(
            target: "verdigris::608.2d",
            player = ?request.player,
            purpose = %request.purpose.0,
            candidates = ?candidates,
            count = request.count,
            "untargeted choice candidates (608.2d)"
        );
        let wanted = usize::try_from(request.count).unwrap_or(usize::MAX);
        if candidates.len() < wanted {
            release_choose(may, &mut resolutions, request.spell);
            continue;
        }
        let zones: BTreeMap<Entity, Entity> = candidates
            .iter()
            .map(|candidate| {
                (
                    *candidate,
                    answers.in_zone.get(*candidate).map_or(Entity::PLACEHOLDER, |zone| **zone),
                )
            })
            .collect();
        if candidates.len() == wanted {
            for chosen in &candidates {
                if still_chosen(*chosen, &request.filter, &zones, request.source, &answers) {
                    apply_then(
                        request.then.as_deref(),
                        *chosen,
                        request.source,
                        affected.id,
                        request.cause,
                        &answers,
                        &mut commands,
                        ability_pair(&answers, request.spell),
                    );
                }
            }
            release_choose(may, &mut resolutions, request.spell);
            continue;
        }
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: request.purpose,
            player: affected.id,
            source: Some(request.source),
            among: actions::Candidates::Checked {
                candidates: candidates.into_iter().collect::<BTreeSet<_>>(),
                check: actions::CandidateCheck::Choose {
                    cause: request.cause,
                    then: request.then.clone(),
                    filter: Box::new(request.filter.clone()),
                    spell: request.spell,
                    zones: Box::new(zones),
                    pair: ability_pair(&answers, request.spell),
                },
            },
            count: actions::Count::exactly(request.count),
            ordered: false,
        })));
    }
}

fn apply_chosen_objects(
    mut answers: MessageReader<actions::Answered>,
    mut commands: Commands,
    mut resolutions: MessageWriter<stack::Resolution>,
    mut may: ResMut<stack::ResolutionMayState>,
    rules: rules::Rules,
) {
    let may = may.as_mut();
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        let actions::Candidates::Checked {
            check:
                actions::CandidateCheck::Choose {
                    cause,
                    then,
                    filter,
                    spell,
                    zones,
                    pair,
                },
            ..
        } = &choice.among
        else {
            continue;
        };
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let source = choice.source.unwrap_or(Entity::PLACEHOLDER);
        if let Some(then) = then {
            for object in chosen {
                if still_chosen(*object, filter, zones, source, &rules) {
                    apply_then(
                        Some(then),
                        *object,
                        source,
                        choice.player,
                        *cause,
                        &rules,
                        &mut commands,
                        *pair,
                    );
                }
            }
        }
        release_choose(may, &mut resolutions, *spell);
    }
}

fn ability_pair(answers: &rules::Rules, spell: Entity) -> Option<vocabulary::terms::LinkPair> {
    answers
        .entities
        .get(spell)
        .ok()
        .and_then(|found| found.get::<stack::AbilityOnStack>())
        .and_then(|ability| ability.pair)
}

fn apply_then(
    then: Option<&logic::Effect>,
    chosen: Entity,
    source: Entity,
    player: players::PlayerId,
    cause: rules::EventId,
    answers: &rules::Rules,
    commands: &mut Commands,
    pair: Option<vocabulary::terms::LinkPair>,
) {
    let Some(then) = then else {
        return;
    };
    let event = events::AbilityContext {
        spell_or_ability: source,
    };
    let mut context = rules::EffectContext::for_event(&event, answers, &[], &[]);
    context.source = source;
    context.pair = pair;
    if context.controller == players::PlayerId(Entity::PLACEHOLDER) {
        context.controller = player;
    }
    context.cause = cause;
    let context = context.with_created(vec![chosen]);
    rules::EffectPerformer.perform_and_write(then, &context, commands, &[]);
}

#[cfg(test)]
fn encode_card(
    game: &mut MockGame,
    p1: TestPlayer,
    p2: TestPlayer,
    card: TestCard,
    creature: TestCard,
    encoded_count: usize,
    targeting: Option<TestPlayer>,
) -> TestResult {
    game.tick();
    for _ in 0..40 {
        if game.priority_player() == Some(p1.id) && game.pending_choice().is_none() {
            break;
        }
        if game.pending_choice().is_some() || game.priority_player().is_none() {
            game.tick();
        } else {
            game.pass_priority()?;
        }
    }
    match targeting {
        Some(player) => {
            game.play([
                p1.cast(card).targeting(player).pass_priority(),
                p2.pass_priority(),
            ])?;
        }
        None => {
            game.play([p1.cast(card).pass_priority(), p2.pass_priority()])?;
        }
    }
    for _ in 0..40 {
        if game.pending_choice().is_some() {
            break;
        }
        game.tick();
    }
    game.play([p1.accept()])?;
    game.play([p1.choose([creature])])?;
    for _ in 0..40 {
        let encoded =
            game.app.world().get::<cards::LinkedObjects>(creature.into()).map_or(0, |linked| {
                linked.linked(vocabulary::keywords::cipher::ENCODED).len()
            });
        if encoded == encoded_count {
            break;
        }
        game.tick();
    }
    let encoded =
        game.app.world().get::<cards::LinkedObjects>(creature.into()).map_or(0, |linked| {
            linked.linked(vocabulary::keywords::cipher::ENCODED).len()
        });
    assert_eq!(
        encoded,
        encoded_count,
        "702.99a: the card is encoded on the creature (exile {} cards, graveyard {} cards, pending {:?}, stack {})",
        game.player(p1).cards_in(EXILE).count(),
        game.player(p1).cards_in(GRAVEYARD).count(),
        game.pending_choice().is_some(),
        game.stack().count()
    );
    Ok(())
}

#[cfg(test)]
fn attack_with(game: &mut MockGame, p1: TestPlayer, p2: TestPlayer, bears: TestCard) -> TestResult {
    for _ in 0..40 {
        if game.priority_player() == Some(p1.id) {
            break;
        }
        game.tick();
    }
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
    ])?;
    Ok(())
}

#[cfg(test)]
fn answer_next_may(game: &mut MockGame, p1: TestPlayer, accept: bool) -> TestResult {
    for _ in 0..80 {
        if game.pending_choice().is_some() {
            if accept {
                game.play([p1.accept()])?;
            } else {
                game.play([p1.decline()])?;
            }
            return Ok(());
        }
        game.pass_priority_all()?;
    }
    Ok(())
}

#[cfg(test)]
fn settle_stack(game: &mut MockGame) -> TestResult {
    for _ in 0..80 {
        if game.stack().count() == 0 && game.pending_choice().is_none() {
            break;
        }
        if game.pending_choice().is_some() {
            break;
        }
        game.pass_priority_all()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::pt;
    use crate::testing::prelude::*;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND, MAY, TARGET};

    use super::{answer_next_may, attack_with, encode_card, settle_stack};
    use vocabulary::ENTER;
    use vocabulary::card_text::{choose, put};
    use vocabulary::prelude::another_permanent;
    use vocabulary::terms::arg_ref::OWNER;

    const TEST_EACH_OPPONENT_CHOOSES: Card = Card {
        name: TestCardName("Test Each Opponent Chooses"),
        definition: || {
            card! {
                cards::creature("Test Each Opponent Chooses", cost![2, W], pt!(2, 2));
                when(THIS.provided(ENTER), |_| {
                    each(OPPONENT).do_(
                        choose(1, permanent() & controlled_by(YOU)).then(|chosen| {
                            put(chosen.object()).into(HAND.of(OWNER)) & YOU.draw(1)
                        }),
                    )
                }),
            }
        },
    };

    const TEST_TWO_CHOOSES_THEN_DRAW: Card = Card {
        name: TestCardName("Test Two Chooses Then Draw"),
        definition: || {
            card! {
                cards::creature("Test Two Chooses Then Draw", cost![2, W], pt!(2, 2));
                when(THIS.provided(ENTER), |_| {
                    choose(1, another_permanent() & controlled_by(YOU))
                        .then(|chosen| put(chosen.object()).into(HAND.of(OWNER)))
                        & choose(1, another_permanent() & controlled_by(YOU))
                            .then(|chosen| put(chosen.object()).into(HAND.of(OWNER)))
                        & YOU.draw(1)
                }),
            }
        },
    };

    #[test]
    fn kor_skyfisher_returns_a_chosen_permanent_to_its_owners_hand_as_its_ability_resolves()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KOR_SKYFISHER]).mana_pool(mana![1, W]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [kor] = game.player(p1).cards_in(HAND).exactly::<1>(KOR_SKYFISHER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let [p2_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(kor).pass_priority(), p2.pass_priority()])?;
        assert!(game.target_choice().is_none());
        assert!(
            game.app
                .world()
                .get_resource::<actions::PendingChoice>()
                .is_some_and(|pending| pending.is_none())
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOR_SKYFISHER)?;

        game.play([p1.choose([bears])])?;

        assert!(game.moved(bears).to(HAND).of(p1));
        assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(entered).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(p2_bears).is_in(BATTLEFIELD).of(p2));
        Ok(())
    }

    #[test]
    fn kor_skyfisher_can_return_itself_to_its_owners_hand() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([KOR_SKYFISHER]).mana_pool(mana![1, W]), P2]);
        let [kor] = game.player(p1).cards_in(HAND).exactly::<1>(KOR_SKYFISHER)?;

        game.play([p1.cast(kor).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(game.moved(kor).to(HAND).of(p1));
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 0);
        Ok(())
    }

    #[test]
    fn kor_skyfisher_can_return_a_permanent_with_hexproof_because_it_is_not_a_target() -> TestResult
    {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KOR_SKYFISHER]).mana_pool(mana![1, W]).battlefield([GLADECOVER_SCOUT]),
            P2,
        ]);
        let [kor] = game.player(p1).cards_in(HAND).exactly::<1>(KOR_SKYFISHER)?;
        let [scout] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLADECOVER_SCOUT)?;

        game.play([p1.cast(kor).pass_priority(), p2.pass_priority()])?;
        assert!(game.target_choice().is_none());
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.choose([scout])])?;

        assert!(game.moved(scout).to(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn aviary_mechanics_may_return_another_permanent_when_accepted() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([AVIARY_MECHANIC])
                .mana_pool(mana![1, W])
                .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [mechanic] = game.player(p1).cards_in(HAND).exactly::<1>(AVIARY_MECHANIC)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;

        game.play([p1.cast(mechanic).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.play([p1.choose([bears])])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AVIARY_MECHANIC)?;
        assert!(game.moved(bears).to(HAND).of(p1));
        assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));
        assert!(game.card(entered).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn aviary_mechanics_may_returning_nothing_when_declined() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([AVIARY_MECHANIC]).mana_pool(mana![1, W]).battlefield([GRIZZLY_BEARS]),
            P2,
        ]);
        let [mechanic] = game.player(p1).cards_in(HAND).exactly::<1>(AVIARY_MECHANIC)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(mechanic).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;

        assert!(game.card(bears).is_in(BATTLEFIELD).of(p1));
        assert!(game.player(p1).cards_in(HAND).has_no(GRIZZLY_BEARS));
        Ok(())
    }

    #[test]
    fn aviary_mechanics_may_is_not_offered_with_no_other_permanent_to_return() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([AVIARY_MECHANIC]).mana_pool(mana![1, W]), P2]);
        let [mechanic] = game.player(p1).cards_in(HAND).exactly::<1>(AVIARY_MECHANIC)?;

        game.play([p1.cast(mechanic).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert!(
            game.app
                .world()
                .get_resource::<actions::PendingChoice>()
                .is_some_and(|pending| pending.is_none()),
            "608.2d: another permanent is required, so no may is offered"
        );
        Ok(())
    }

    #[test]
    fn last_thoughts_draws_then_may_be_encoded_on_a_chosen_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;

        game.play([p1.cast(thoughts).pass_priority(), p2.pass_priority()])?;
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            1,
            "608.2c: Last Thoughts draws a card before the cipher choice, in text order"
        );
        game.play([p1.accept()])?;
        game.play([p1.choose([bears])])?;
        for _ in 0..40 {
            if game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS) {
                break;
            }
            game.tick();
        }
        assert!(
            game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS),
            "702.99a: accepting exiles the card encoded on the chosen creature"
        );
        assert!(!game.player(p1).cards_in(GRAVEYARD).has(LAST_THOUGHTS));
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(LAST_THOUGHTS)?;
        for _ in 0..40 {
            let linked_to_bears =
                game.app.world().get::<cards::LinkedObjects>(exiled.into()).is_some_and(|linked| {
                    linked.linked(vocabulary::keywords::cipher::ENCODED) == [*bears]
                });
            if linked_to_bears {
                break;
            }
            game.tick();
        }
        let on_exiled = game.app.world().get::<cards::LinkedObjects>(exiled.into());
        assert!(
            on_exiled.is_some_and(
                |linked| linked.linked(vocabulary::keywords::cipher::ENCODED) == [*bears]
            ),
            "702.99b: the exiled card is encoded on the chosen creature"
        );
        let on_bears = game.app.world().get::<cards::LinkedObjects>(bears.into());
        assert!(
            on_bears.is_some_and(
                |linked| linked.linked(vocabulary::keywords::cipher::ENCODED) == [*exiled]
            ),
            "702.99b: the creature knows the card encoded on it"
        );
        assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));

        for _ in 0..40 {
            if game.priority_player() == Some(p1.id) {
                break;
            }
            game.tick();
        }
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;
        assert_eq!(
            game.life(p2),
            18,
            "510.2: the unblocked bears deals combat damage"
        );
        assert_eq!(
            game.trigger_sources(),
            vec![*bears],
            "702.99a: one encoded card gives the creature one granted triggered ability"
        );
        assert_eq!(
            game.stack().count(),
            1,
            "603.3: the granted ability is on the stack"
        );
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        answer_next_may(&mut game, p1, false)?;
        settle_stack(&mut game)?;
        assert_eq!(game.stack().count(), 0);
        assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
        Ok(())
    }

    #[test]
    fn two_encoded_cards_give_the_creature_two_granted_triggers() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS, LAST_THOUGHTS])
                .mana_pool(mana![3, U, 3, U])
                .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [thoughts_1, thoughts_2] =
            game.player(p1).cards_in(HAND).exactly::<2>(LAST_THOUGHTS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        encode_card(&mut game, p1, p2, thoughts_1, bears, 1, None)?;
        encode_card(&mut game, p1, p2, thoughts_2, bears, 2, None)?;
        let on_bears = game.app.world().get::<cards::LinkedObjects>(bears.into());
        assert!(
            on_bears
                .is_some_and(
                    |linked| linked.linked(vocabulary::keywords::cipher::ENCODED).len() == 2
                ),
            "702.99b: several cards can be encoded on one creature"
        );

        for _ in 0..40 {
            if game.priority_player() == Some(p1.id) {
                break;
            }
            game.tick();
        }
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;
        assert_eq!(
            game.life(p2),
            18,
            "510.2: the unblocked bears deals combat damage"
        );
        let instances: Vec<_> = game
            .pending_choice()
            .and_then(|choice| match choice {
                actions::Choice::Pick(pick) => {
                    pick.fixed().map(|set| set.iter().copied().collect())
                }
                _ => None,
            })
            .unwrap_or_default();
        assert_eq!(
            instances.len(),
            2,
            "702.99a: each encoded card gives the creature its own triggered ability"
        );
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        assert_eq!(
            game.trigger_sources(),
            vec![*bears, *bears],
            "702.99a: the creature has the granted ability, from each encoded card"
        );
        assert!(
            instances.iter().all(|instance| game
                .get::<cards::Controller>(*instance)
                .is_some_and(|controller| *controller == p1.id)),
            "603.3a: the granted abilities are controlled by the creature's controller"
        );
        Ok(())
    }

    #[test]
    fn declining_cipher_puts_last_thoughts_into_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS]),
            P2,
        ]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(thoughts).pass_priority(), p2.pass_priority()])?;
        game.play([p1.decline()])?;
        game.tick();
        game.tick();
        assert!(
            game.moved(thoughts).to(GRAVEYARD).of(p1),
            "702.99a: declining the may leaves the card to 608.2n's graveyard"
        );
        assert!(!game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
        let on_bears = game.app.world().get::<cards::LinkedObjects>(bears.into());
        assert!(
            on_bears.is_none_or(|linked| linked
                .linked(vocabulary::keywords::cipher::ENCODED)
                .is_empty()),
            "702.99b: nothing is encoded when the may is declined"
        );
        Ok(())
    }

    #[test]
    fn last_thoughts_with_no_creature_to_encode_on_goes_to_the_graveyard_without_a_choice()
    -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]), P2]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;

        game.play([p1.cast(thoughts).pass_priority(), p2.pass_priority()])?;
        for _ in 0..40 {
            if game.player(p1).cards_in(GRAVEYARD).has(LAST_THOUGHTS) {
                break;
            }
            game.tick();
        }
        assert!(
            game.app
                .world()
                .get_resource::<actions::PendingChoice>()
                .is_some_and(|pending| pending.is_none()),
            "702.99a: no creature you control, so no question is asked"
        );
        assert!(game.moved(thoughts).to(GRAVEYARD).of(p1));
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            1,
            "608.2c: the draw still happened"
        );
        Ok(())
    }

    #[test]
    fn an_encoded_card_stays_exiled_when_the_creature_it_is_encoded_on_leaves_the_battlefield()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS])
                .mana_pool(mana![3, U])
                .library([FOREST; 12])
                .battlefield([LLANOWAR_ELVES, FOREST]),
            P2.hand([UNSUMMON]).battlefield([ISLAND]),
        ]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [unsummon] = game.player(p2).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        let [island] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(ISLAND)?;

        game.play([p1.cast(thoughts).pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        game.tick();
        game.tick();
        assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
        game.play([
            p1.pass_priority(),
            p2.activate_ability(island.mana_ability(cards::ManaType::from(cards::Color::Blue)))
                .cast(unsummon)
                .targeting(bears)
                .pass_priority(),
            p1.pass_priority(),
        ])?;
        for _ in 0..40 {
            if game.moved(bears).to(HAND).of(p1)
                && game.stack().count() == 0
                && game.priority_player() == Some(p1.id)
            {
                break;
            }
            game.tick();
        }
        assert!(game.moved(bears).to(HAND).of(p1));
        assert!(
            game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS),
            "702.99c: the card remains encoded only while the creature remains on the battlefield; leaving ends the link and the card stays exiled"
        );
        let [returned_bears] = game.player(p1).cards_in(HAND).exactly::<1>(LLANOWAR_ELVES)?;
        game.play([p1
            .activate_ability(forest.mana_ability(cards::ManaType::from(cards::Color::Green)))
            .cast(returned_bears)
            .pass_priority()])?;
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        for _ in 0..60 {
            let turn = *game.turn();
            if turn.number > 1 && turn.step == turns::Step::DeclareAttackers && turn.active == p1.id
            {
                break;
            }
            game.pass_priority_all()?;
        }
        let [bears_again] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LLANOWAR_ELVES)?;
        game.play([
            p1.declare_attackers([bears_again]),
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.life(p2),
            19,
            "510.2: the returned elves deals combat damage"
        );
        assert_eq!(
            game.trigger_sources(),
            Vec::<bevy::prelude::Entity>::new(),
            "702.99c: the creature left and came back, so the encoded link is dead and no ability triggers"
        );
        assert_eq!(game.stack().count(), 0);
        Ok(())
    }

    #[test]
    fn encoded_creature_dealing_combat_damage_may_cast_a_copy_of_the_encoded_card() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
        let hand_before = game.player(p1).cards_in(HAND).count();
        attack_with(&mut game, p1, p2, bears)?;
        assert_eq!(
            game.life(p2),
            18,
            "510.2: the unblocked bears deals combat damage"
        );
        answer_next_may(&mut game, p1, true)?;
        answer_next_may(&mut game, p1, true)?;
        settle_stack(&mut game)?;
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            hand_before + 1,
            "702.99a/707.12: the cast copy resolves and draws a card"
        );
        assert!(
            game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS),
            "702.99a: the encoded card stays encoded for the next hit"
        );
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has_no(LAST_THOUGHTS),
            "707.12/704.5e: the copy is gone after resolving, not in a graveyard"
        );
        assert_eq!(
            game.player(p1).cards_in(EXILE).count(),
            1,
            "707.12: only the encoded original is in exile"
        );
        assert!(
            game.pending_choice().is_none(),
            "702.99a: the copy is not represented by a card, so its cipher ability asks nothing"
        );
        Ok(())
    }

    #[test]
    fn declining_to_cast_the_copy_leaves_the_encoded_card_encoded() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
        let hand_before = game.player(p1).cards_in(HAND).count();
        attack_with(&mut game, p1, p2, bears)?;
        answer_next_may(&mut game, p1, true)?;
        answer_next_may(&mut game, p1, false)?;
        settle_stack(&mut game)?;
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            hand_before,
            "702.99a: declining to cast the copy draws nothing"
        );
        assert_eq!(
            game.player(p1).cards_in(EXILE).count(),
            1,
            "707.12/704.5e: the uncast copy ceases to exist; only the encoded original remains"
        );
        assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
        Ok(())
    }

    #[test]
    fn declining_to_copy_the_encoded_card_leaves_it_encoded_and_draws_nothing() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
        let hand_before = game.player(p1).cards_in(HAND).count();
        attack_with(&mut game, p1, p2, bears)?;
        answer_next_may(&mut game, p1, false)?;
        settle_stack(&mut game)?;
        assert_eq!(game.player(p1).cards_in(HAND).count(), hand_before);
        assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
        assert_eq!(game.player(p1).cards_in(EXILE).count(), 1);
        Ok(())
    }

    #[test]
    fn two_different_encoded_cards_each_copy_their_own_card() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS, SHADOW_SLICE])
                .mana_pool(mana![3, U, 4, B])
                .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
        let [slice] = game.player(p1).cards_in(HAND).exactly::<1>(SHADOW_SLICE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
        encode_card(&mut game, p1, p2, slice, bears, 2, Some(p2))?;
        let hand_before = game.player(p1).cards_in(HAND).count();
        attack_with(&mut game, p1, p2, bears)?;
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority_all()?;
        }
        let instances: Vec<_> = game
            .pending_choice()
            .and_then(|choice| match choice {
                actions::Choice::Pick(pick) => {
                    pick.fixed().map(|set| set.iter().copied().collect())
                }
                _ => None,
            })
            .unwrap_or_default();
        assert_eq!(
            instances.len(),
            2,
            "702.99a: each encoded card gives its own trigger"
        );
        game.play([p1.order_triggers([instances[0], instances[1]])])?;
        for _ in 0..200 {
            if game.stack().count() == 0 && game.pending_choice().is_none() {
                break;
            }
            match game.pending_choice() {
                Some(actions::Choice::Pick(pick)) if pick.id == TARGET => {
                    let _ = game.play([TestPlayerActions::of(p1).targeting(p2)]);
                }
                Some(actions::Choice::Pick(pick)) if pick.id == MAY => {
                    let _ = game.play([p1.accept()]);
                }
                Some(_) => game.tick(),
                None => game.pass_priority_all()?,
            }
        }
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            hand_before + 1,
            "707.12: the Last Thoughts copy drew a card"
        );
        assert_eq!(
            game.life(p2),
            12,
            "707.12: combat 2, the original Shadow Slice 3 and its copy 3"
        );
        assert_eq!(
            game.player(p1).cards_in(EXILE).count(),
            2,
            "702.99a: both encoded originals stay"
        );
        assert!(game.player(p1).cards_in(EXILE).has(LAST_THOUGHTS));
        assert!(game.player(p1).cards_in(EXILE).has(SHADOW_SLICE));
        assert!(game.player(p1).cards_in(GRAVEYARD).has_no(LAST_THOUGHTS));
        assert!(game.player(p1).cards_in(GRAVEYARD).has_no(SHADOW_SLICE));
        Ok(())
    }

    #[test]
    fn casting_the_copy_is_seen_by_a_whenever_you_cast_trigger() -> TestResult {
        const MONASTERY_SWIFTSPEAR: Card =
            Card::from_reference(vocabulary::testing::MONASTERY_SWIFTSPEAR);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS, MONASTERY_SWIFTSPEAR])
                .mana_pool(mana![3, U, R])
                .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2,
        ]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [swiftspear_card] =
            game.player(p1).cards_in(HAND).exactly::<1>(MONASTERY_SWIFTSPEAR)?;

        encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
        for _ in 0..40 {
            if game.priority_player() == Some(p1.id)
                && game.pending_choice().is_none()
                && game.stack().count() == 0
            {
                break;
            }
            game.tick();
        }
        game.play([p1.cast(swiftspear_card).pass_priority(), p2.pass_priority()])?;
        for _ in 0..40 {
            if game.stack().count() == 0 && game.priority_player() == Some(p1.id) {
                break;
            }
            game.tick();
        }
        let [swiftspear] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MONASTERY_SWIFTSPEAR)?;
        attack_with(&mut game, p1, p2, bears)?;
        for _ in 0..80 {
            if game.trigger_sources().contains(&*swiftspear)
                || game.pt(swiftspear) == Some(pt!(2, 3))
            {
                break;
            }
            match game.pending_choice() {
                Some(actions::Choice::Pick(pick)) if pick.id == MAY => {
                    let _ = game.play([p1.accept()]);
                }
                Some(_) => game.tick(),
                None => game.pass_priority_all()?,
            }
        }
        settle_stack(&mut game)?;
        assert_eq!(
            game.pt(swiftspear),
            Some(pt!(2, 3)),
            "601.2i/707.12: casting the copy is a cast, so prowess triggers for it too"
        );
        Ok(())
    }

    #[test]
    fn an_encoded_card_that_left_exile_before_the_trigger_resolves_is_not_copied() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LAST_THOUGHTS]).mana_pool(mana![3, U]).battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2.hand([PULL_FROM_ETERNITY]).battlefield([TUNDRA]),
        ]);
        let [thoughts] = game.player(p1).cards_in(HAND).exactly::<1>(LAST_THOUGHTS)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [pull] = game.player(p2).cards_in(HAND).exactly::<1>(PULL_FROM_ETERNITY)?;
        let [tundra] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;
        encode_card(&mut game, p1, p2, thoughts, bears, 1, None)?;
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(LAST_THOUGHTS)?;
        let hand_before = game.player(p1).cards_in(HAND).count();
        attack_with(&mut game, p1, p2, bears)?;
        assert_eq!(game.trigger_sources(), vec![*bears]);
        for _ in 0..40 {
            if game.priority_player() == Some(p2.id) && game.pending_choice().is_none() {
                break;
            }
            if game.pending_choice().is_some() {
                game.tick();
            } else {
                game.pass_priority()?;
            }
        }
        assert_eq!(game.priority_player(), Some(p2.id));
        game.play([
            p2.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::White)))
                .cast(pull)
                .targeting(exiled)
                .pass_priority(),
            p1.pass_priority(),
        ])?;
        settle_stack(&mut game)?;
        assert!(
            game.moved(exiled).to(GRAVEYARD).of(p1),
            "Pull from Eternity moves the encoded card out of exile"
        );
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            hand_before,
            "608.2h: the card is no longer in exile, so there is nothing to copy"
        );
        assert!(
            game.pending_choice().is_none(),
            "608.2h: no copy may is offered for a card that left exile"
        );
        Ok(())
    }

    #[test]
    fn indoctrination_attendants_token_waits_for_the_return_choice() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([INDOCTRINATION_ATTENDANT])
                .mana_pool(mana![3, W])
                .battlefield([GRIZZLY_BEARS, WATCHWOLF]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [attendant] = game.player(p1).cards_in(HAND).exactly::<1>(INDOCTRINATION_ATTENDANT)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WATCHWOLF)?;
        let [p2_bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(attendant).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;

        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).count(),
            3,
            "608.2c: the token instruction follows the choice in the text, so no token exists before the answer"
        );
        game.play([p1.choose([bears])])?;
        game.tick();
        game.tick();

        assert!(game.moved(bears).to(HAND).of(p1));
        assert!(game.card(wolf).is_in(BATTLEFIELD).of(p1));
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 3);

        assert_eq!(
            game.stack().count(),
            0,
            "608.2n: as the final part of its resolution the ability is removed from the stack"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.stack().count(),
            0,
            "608.2n: a full round of passes does not resolve it again"
        );
        assert!(
            game.app
                .world()
                .get_resource::<actions::PendingChoice>()
                .is_some_and(|pending| pending.is_none()),
            "608.2n: nothing is asked again after the ability left the stack"
        );
        assert_eq!(game.player(p1).cards_in(BATTLEFIELD).count(), 3);

        let [mite] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MITE_TOKEN)?;
        game.play([p1.end_turn()])?;
        for _ in 0..60 {
            let turn = *game.turn();
            if turn.step == turns::Step::DeclareAttackers && turn.active == p2.id {
                break;
            }
            game.pass_priority_all()?;
        }
        game.play([p2.declare_attackers([p2_bears])])?;
        for _ in 0..60 {
            let turn = *game.turn();
            if turn.step == turns::Step::DeclareBlockers && turn.active == p2.id {
                break;
            }
            game.pass_priority_all()?;
        }
        game.play([p2.pass_priority()])?;
        let assignments = vec![actions::BlockAssignment {
            blocker: mite.into(),
            attacker: p2_bears.into(),
        }];
        game.act(p1, actions::Action::DeclareBlockers(assignments.clone()))?;
        assert!(
            matches!(
                game.last_rejection(),
                Some(actions::Rejected::CannotBlock { assignments: rejected, .. }) if *rejected == assignments
            ),
            "the Phyrexian Mite token cannot block"
        );
        Ok(())
    }

    #[test]
    fn indoctrination_attendants_rest_runs_and_leaves_the_stack_when_the_return_is_certain()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([INDOCTRINATION_ATTENDANT]).mana_pool(mana![3, W]).battlefield([GRIZZLY_BEARS]),
            P2,
        ]);
        let [attendant] = game.player(p1).cards_in(HAND).exactly::<1>(INDOCTRINATION_ATTENDANT)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(attendant).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.accept()])?;
        for _ in 0..10 {
            game.tick();
        }

        assert!(game.moved(bears).to(HAND).of(p1));
        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).count(),
            2,
            "608.2c: the token is created after the (unasked) return"
        );
        assert_eq!(
            game.stack().count(),
            0,
            "608.2n: the ability leaves the stack"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.stack().count(),
            0,
            "608.2n: passes do not resolve it again"
        );
        assert!(
            game.app
                .world()
                .get_resource::<actions::PendingChoice>()
                .is_some_and(|pending| pending.is_none()),
            "608.2n: nothing is asked again"
        );
        Ok(())
    }

    #[test]
    fn a_held_rest_with_nothing_left_to_choose_runs_and_leaves_the_stack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([TEST_TWO_CHOOSES_THEN_DRAW])
                .mana_pool(mana![2, W])
                .battlefield([GRIZZLY_BEARS]),
            P2,
        ]);
        let [probe] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_TWO_CHOOSES_THEN_DRAW)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast(probe).pass_priority(), p2.pass_priority()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        for _ in 0..10 {
            game.tick();
        }

        assert!(game.moved(bears).to(HAND).of(p1));
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            2,
            "608.2c: the draw follows both choices in the text; the second finds nothing left"
        );
        assert_eq!(
            game.stack().count(),
            0,
            "608.2n: the ability leaves the stack"
        );
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.stack().count(),
            0,
            "608.2n: passes do not resolve it again"
        );
        assert!(
            game.app
                .world()
                .get_resource::<actions::PendingChoice>()
                .is_some_and(|pending| pending.is_none()),
            "608.2n: nothing is asked again"
        );
        Ok(())
    }

    #[test]
    fn a_second_choosers_stale_pick_is_not_applied() -> TestResult {
        let (mut game, [p1, p2, p3]) = MockGame::builder().players([
            P1.hand([TEST_EACH_OPPONENT_CHOOSES])
                .mana_pool(mana![2, W])
                .battlefield([GRIZZLY_BEARS]),
            P2,
            P3,
        ]);
        let [probe] = game.player(p1).cards_in(HAND).exactly::<1>(TEST_EACH_OPPONENT_CHOOSES)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(probe).pass_priority(),
            p2.pass_priority(),
            p3.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority(), p3.pass_priority()])?;
        game.play([p2.choose([bears])])?;
        assert!(game.moved(bears).to(HAND).of(p1));
        game.play([p3.choose([bears])])?;
        for _ in 0..10 {
            game.tick();
        }

        assert!(game.moved(bears).to(HAND).of(p1));
        assert_eq!(
            game.player(p1).cards_in(HAND).count(),
            2,
            "400.7: the same object only, still matching the filter, so the stale pick does not draw a second card"
        );
        Ok(())
    }

    #[test]
    fn kor_skyfishers_ability_does_nothing_when_no_permanent_remains_to_return() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KOR_SKYFISHER]).mana_pool(mana![1, W]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [kor] = game.player(p1).cards_in(HAND).exactly::<1>(KOR_SKYFISHER)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([p1.cast(kor).pass_priority(), p2.pass_priority()])?;
        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(KOR_SKYFISHER)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(entered).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;

        assert!(game.moved(entered).to(GRAVEYARD).of(p1));
        assert_eq!(game.stack().count(), 0);
        assert!(game.player(p1).cards_in(HAND).has_no(KOR_SKYFISHER));
        assert!(
            game.app
                .world()
                .get_resource::<actions::PendingChoice>()
                .is_some_and(|pending| pending.is_none()),
            "no choice is offered when there is nothing to return"
        );
        Ok(())
    }
}
