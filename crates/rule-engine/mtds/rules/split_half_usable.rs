use bevy::prelude::Entity;
use vocabulary::terms;

use crate::cards;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

pub fn split_half_usable(
    answers: &rules::Rules,
    spell: Entity,
    caster: players::PlayerId,
    face: terms::Face,
) -> bool {
    let Ok(definition) = answers.definitions.get(spell) else {
        return false;
    };
    if !definition.is_split() {
        return false;
    }
    let in_zone_of_caster = |name: zones::ZoneName| {
        answers.entities.get(spell).ok().and_then(|found| found.get::<zones::InZone>()).is_some_and(
            |in_zone| {
                answers.zones.get(**in_zone).is_ok_and(|(_, zone_name, owner)| {
                    *zone_name == name && owner.is_some_and(|owner| ***owner == *caster)
                })
            },
        )
    };
    let event = events::Cast { spell, caster };
    let considered = terms::CastForm::SplitHalf(face).considered_definition(definition);
    let mut waived = false;
    let mut forbidden = false;
    for keyword in considered.keywords() {
        for modification in keyword.abilities() {
            let terms::Modification::Rule(change) = modification else {
                continue;
            };
            match (&change.target, &change.change) {
                (rules::Target::Restriction(id), rules::Change::Allow { holder, when })
                    if *id == events::cast::NOT_IN_HAND
                        && *holder == events::Cast::SPELL.into() =>
                {
                    waived |=
                        answers.eval_with_proposal(&when.bind(&event), &event, None, None, false);
                }
                (
                    rules::Target::Event(_),
                    rules::Change::Restrict {
                        holder,
                        restriction,
                    },
                ) if change.target == rules::Target::event::<events::Cast>()
                    && *holder == events::Cast::SPELL.into() =>
                {
                    forbidden |= !answers.eval_with_proposal(
                        &restriction.condition.bind(&event),
                        &event,
                        None,
                        None,
                        false,
                    );
                }
                _ => {}
            }
        }
    }
    let is_commander =
        answers.entities.get(spell).is_ok_and(|found| found.get::<cards::Commander>().is_some());
    let permission = in_zone_of_caster(zones::ZoneName::Hand)
        || (is_commander && in_zone_of_caster(zones::ZoneName::Command))
        || (waived && answers.usable_alternative_costs(spell, caster).is_empty());
    bevy::log::trace!(
        target: "verdigris::709.3a",
        ?spell,
        caster = ?caster,
        ?face,
        permission,
        forbidden,
        waived,
        "split-half usable: only the chosen half's changes are evaluated, and can't beats can (101.2)"
    );
    permission && !forbidden
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::rules;
    use crate::testing::ALIVE_WELL;
    use crate::testing::CONSIGN_OBLIVION;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::TestResult;
    use bevy::ecs::system::RunSystemOnce;
    use vocabulary::terms;

    use super::split_half_usable;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([
            P1.hand([ALIVE_WELL, GRIZZLY_BEARS, CONSIGN_OBLIVION]).graveyard([CONSIGN_OBLIVION]),
            P2,
        ]);
        let [alive_well] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        let [consign_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(CONSIGN_OBLIVION)?;
        let [consign_in_graveyard] =
            game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CONSIGN_OBLIVION)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(split_half_usable(&answers, *alive_well, p1.id, terms::Face::Front));
                assert!(split_half_usable(&answers, *alive_well, p1.id, terms::Face::Back));
                assert!(!split_half_usable(&answers, *bears, p1.id, terms::Face::Front));
                assert!(
                    split_half_usable(&answers, *consign_in_hand, p1.id, terms::Face::Front),
                    "702.127a: the half without aftermath casts from hand as usual"
                );
                assert!(
                    !split_half_usable(&answers, *consign_in_hand, p1.id, terms::Face::Back),
                    "702.127a: the aftermath half can't be cast from any zone other than a graveyard"
                );
                assert!(
                    split_half_usable(
                        &answers,
                        *consign_in_graveyard,
                        p1.id,
                        terms::Face::Back
                    ),
                    "702.127a: you may cast this half from your graveyard"
                );
                assert!(
                    !split_half_usable(
                        &answers,
                        *consign_in_graveyard,
                        p1.id,
                        terms::Face::Front
                    ),
                    "702.127a: aftermath's own waiver does not admit the other half"
                );
            })
            .unwrap();
        Ok(())
    }
}
