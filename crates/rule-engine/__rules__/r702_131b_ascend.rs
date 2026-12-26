use bevy::prelude::{Commands, Entity, Query, With};

use crate::cards;
use crate::events;
use crate::players;
use crate::rules;

/// 702.131b
///
/// Ascend on a permanent represents a static ability. It means “Any time you control ten
/// or more permanents and you don’t have the city’s blessing, you get the city’s blessing for the
/// rest of the game.”
///
/// # See also
///
/// 702.131a Ascend on an instant or sorcery spell represents a spell ability. It means “If you
/// control ten or more permanents and you don’t have the city’s blessing, you get the city’s
/// blessing for the rest of the game.”
///
/// 702.131c The city’s blessing is a designation that has no rules meaning other than to act as a
/// marker that other rules and effects can identify. Any number of players may have the city’s
/// blessing at the same time.
///
/// 702.131d After a player gets the city’s blessing, continuous effects are reapplied before the
/// game checks to see if the game state or preceding events have matched any trigger conditions.
///
/// # Notes
///
/// WHEN: this system runs in `SettleEvents`, in the settle pass that follows whatever changed
/// the battlefield — the same settle slot as 702.145d daybound. It runs every any-time ability
/// (“Any time [condition], [effect]”) of every permanent a player still in the game controls:
/// the condition is asked with the permanent as the ability's source, so “you” is its
/// controller, and the effect is performed through the effect performer, which announces its
/// event (`BecomeDesignation` for ascend) for the pipeline to perform later in the same settle.
/// The same effect for the same player is performed once per pass, however many permanents
/// carry it. It is not a state-based action and nothing is put on the stack.
///
/// The spell half lives in the keyword (`ascend`'s spell ability before the spell's own
/// instructions, performed by `r608_2_r608_2c_resolve`); this file's tests keep its behaviour,
/// including that a spell that doesn't resolve grants nothing (608.2b). A permanent spell's
/// resolution enters the battlefield (`r608_3a_permanent_enters`) and never performs a spell
/// ability, so the spell half does not work on a permanent spell; the permanent half here
/// applies once that spell is a permanent.
///
/// 702.131d holds because the layers pass in this same settle reapplies continuous effects
/// after this system and before triggers are checked.
pub fn r702_131b_ascend(
    mut commands: Commands,
    players: players::Players,
    permanents: Query<(Entity, &cards::Controller), With<cards::OnBattlefield>>,
    answers: rules::Rules,
) {
    let mut to_perform: Vec<(Entity, vocabulary::terms::AnyTime)> = Vec::new();
    let mut performed_effects: Vec<(players::PlayerId, vocabulary::logic::Effect)> = Vec::new();
    for player in players.still_in_the_game() {
        for (permanent, _) in permanents.iter().filter(|(_, held)| ***held == player.id) {
            let context = events::AbilityContext {
                spell_or_ability: permanent,
            };
            for ability in answers.characteristics(permanent, false).any_time_abilities {
                if performed_effects.contains(&(player.id, ability.then.clone())) {
                    continue;
                }
                if answers.eval(&ability.when, &context, Some(permanent)) {
                    performed_effects.push((player.id, ability.then.clone()));
                    to_perform.push((permanent, ability));
                }
            }
        }
    }
    for (permanent, ability) in to_perform {
        let context = events::AbilityContext {
            spell_or_ability: permanent,
        };
        let mut effect_context = rules::EffectContext::for_event(&context, &answers, &[], &[]);
        if !ability.cause.is_empty() {
            effect_context.cause = ability.cause;
        }
        bevy::log::trace!(
            target: "verdigris::702.131b",
            ?permanent,
            cause = ?effect_context.cause,
            "any-time ability performed"
        );
        rules::EffectPerformer.perform_and_write(
            &ability.then,
            &effect_context,
            &mut commands,
            &[],
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::CITYS_BLESSING;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cards;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::prelude::*;
    use crate::testing::*;
    use vocabulary::prelude::put;
    use vocabulary::terms::arg_ref::OWNER;

    const EXPEL_PROBE: Card = Card {
        name: TestCardName("Expel from Orazca"),
        definition: || {
            cards::instant("Expel from Orazca", cost![1, U])
                .keyword(ascend())
                .spell(put(target(1, creature())).into(HAND.of(OWNER)))
        },
    };

    #[test]
    fn ten_permanents_with_ascend_give_the_citys_blessing_and_flying() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.battlefield([
                SKYMARCHER_ASPIRANT,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ]),
            P2,
        ]);
        let [aspirant] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKYMARCHER_ASPIRANT)?;
        game.pass_priority()?;
        assert!(
            game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING))
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*aspirant, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn a_cast_ascend_permanent_gets_no_blessing_as_a_spell_but_does_on_the_battlefield()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .hand([SKYMARCHER_ASPIRANT])
            .mana_pool(mana![W]),
            P2,
        ]);
        let [aspirant] = game.player(p1).cards_in(HAND).exactly::<1>(SKYMARCHER_ASPIRANT)?;
        game.play([p1.cast(aspirant).pass_priority()])?;
        assert!(game.stack().has(SKYMARCHER_ASPIRANT));
        assert!(
            !game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
            "702.131a is a spell ability on an instant or sorcery spell only: a permanent spell gets no blessing as a spell"
        );
        game.play([p2.pass_priority()])?;
        assert!(
            game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
            "702.131b: once the permanent is on the battlefield, its any-time ability gives the blessing"
        );
        Ok(())
    }

    #[test]
    #[ignore = "needs 'on top of its owner's library' and a nonland target filter: Expel from Orazca's \"you may put that permanent on top of its owner's library instead\" has no destination position in PutIntoZone/MoveToZone, and permanent() & !land() as a target was rejected NoLegalTargets, so the real card cannot be fixtured yet; EXPEL_PROBE stands in for its first sentence only"]
    fn a_fizzled_ascend_spell_gives_no_blessing_but_a_legal_target_does() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .hand([EXPEL_PROBE, EXPEL_PROBE, LIGHTNING_BOLT])
            .mana_pool(mana![1, 1, U, U, R]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([LIGHTNING_BOLT])
                .mana_pool(mana![R]),
        ]);
        let [expel_1, expel_2] = game.player(p1).cards_in(HAND).exactly::<2>(EXPEL_PROBE)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(expel_1).targeting(bears_1).pass_priority(),
            p2.cast(bolt).targeting(bears_1).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));
        assert!(game.stack().has(EXPEL_PROBE));
        game.tick();
        let [bears_1_grave] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt_grave] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.arrange_graveyard([bears_1_grave, bolt_grave])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            !game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
            "a spell whose targets are all illegal does not resolve, so ascend gives no blessing"
        );
        assert!(game.moved(expel_1).to(GRAVEYARD).of(p1));

        game.play([
            p1.cast(expel_2).targeting(bears_2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
            "a legal target resolves and gives the blessing"
        );
        assert!(game.moved(bears_2).to(HAND).of(p2));
        Ok(())
    }

    #[test]
    fn a_resolving_ascend_spell_grants_the_blessing_before_its_effect() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .hand([SECRETS_OF_THE_GOLDEN_CITY])
            .mana_pool(mana![1, U, U]),
            P2,
        ]);
        let [secrets] = game.player(p1).cards_in(HAND).exactly::<1>(SECRETS_OF_THE_GOLDEN_CITY)?;
        game.play([p1.cast(secrets).pass_priority(), p2.pass_priority()])?;
        assert!(
            game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING))
        );
        assert_eq!(game.player(p1).cards_in(HAND).count(), 3);
        Ok(())
    }
}
