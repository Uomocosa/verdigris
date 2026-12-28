use bevy::prelude::Entity;

use crate::Game;
use crate::actions;
use crate::datalog;
use crate::declarations;
use crate::events;
use crate::players;
use crate::rules;

pub fn validate_attackers_in_bands(
    answers: &datalog::Answers,
    game: &Game,
    player: players::PlayerId,
    attackers: &[Entity],
    bands: &[Vec<Entity>],
) -> Result<(), Vec<actions::DeclarationWhy>> {
    let mut whys: Vec<actions::DeclarationWhy> = Vec::new();
    if let Err(plain) =
        declarations::Declarations::validate_attackers(answers, game, player, attackers)
    {
        whys.extend(plain);
    }
    let plain_banding = |creature: Entity| {
        answers
            .rules
            .characteristics(creature, false)
            .bandings
            .iter()
            .any(|banding| banding.quality.is_none())
    };
    let matches_quality =
        |quality: &vocabulary::logic::Filter, holder: Entity, candidate: Entity| {
            let context = events::AbilityContext {
                spell_or_ability: holder,
            };
            answers.rules.eval(quality, &context, Some(candidate))
        };
    let is_quality_band = |band: &[Entity]| {
        band.iter().any(|holder| {
            answers
                .rules
                .characteristics(*holder, false)
                .bandings
                .iter()
                .filter_map(|banding| banding.quality.as_ref())
                .any(|quality| {
                    matches_quality(quality, *holder, *holder)
                        && band.iter().all(|member| matches_quality(quality, *holder, *member))
                })
        })
    };
    let push = |creature: Entity, whys: &mut Vec<actions::DeclarationWhy>| {
        let why = actions::DeclarationWhy {
            creature: Some(creature),
            why: rules::Why::NotMatching,
        };
        if !whys.contains(&why) {
            whys.push(why);
        }
    };
    let mut seen: Vec<Entity> = Vec::new();
    for band in bands {
        if band.len() < 2 {
            for member in band {
                push(*member, &mut whys);
            }
            continue;
        }
        for member in band {
            if !attackers.contains(member) || seen.contains(member) {
                push(*member, &mut whys);
            }
            seen.push(*member);
        }
        let plain_band = band.iter().any(|member| plain_banding(*member))
            && band.iter().filter(|member| !plain_banding(**member)).count() <= 1;
        if plain_band || is_quality_band(band) {
            continue;
        }
        if band.iter().all(|member| !plain_banding(*member)) {
            for member in band {
                push(*member, &mut whys);
            }
        } else {
            let mut nonbanding_seen = false;
            for member in band.iter().filter(|member| !plain_banding(**member)) {
                if nonbanding_seen {
                    push(*member, &mut whys);
                }
                nonbanding_seen = true;
            }
        }
    }
    bevy::log::trace!(target: "verdigris::702.22c", ?whys, "band composition check");
    if whys.is_empty() { Ok(()) } else { Err(whys) }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::Game;
    use crate::actions;
    use crate::datalog;
    use crate::declarations;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn test_usage() -> TestResult {
        const BENALISH_HERO: Card = Card::from_reference(vocabulary::testing::BENALISH_HERO);
        let (mut game, [p1, p2]) =
            MockGame::new([P1.battlefield([BENALISH_HERO, GRIZZLY_BEARS]), P2]);
        let [hero] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BENALISH_HERO)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
        ])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: datalog::Answers, game: Game| {
                assert_eq!(
                    declarations::Declarations::validate_attackers_in_bands(
                        &answers,
                        &game,
                        p1.id,
                        &[*hero, *bears],
                        &[vec![*hero, *bears]],
                    ),
                    Ok(())
                );
                assert_eq!(
                    declarations::Declarations::validate_attackers_in_bands(
                        &answers,
                        &game,
                        p1.id,
                        &[*bears],
                        &[vec![*bears]],
                    ),
                    Err(vec![actions::DeclarationWhy {
                        creature: Some(*bears),
                        why: rules::Why::NotMatching,
                    }])
                );
            })
            .unwrap();
        Ok(())
    }
}
