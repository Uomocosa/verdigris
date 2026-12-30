use bevy::prelude::Entity;
use magic_vocabulary::logic::event::Event;

use crate::cards;
use crate::datalog;
use crate::players;
use crate::rules;
use crate::zones;

#[rustfmt::skip]
pub fn special_action_whys<E: Event>(
    answers: &rules::Rules,
    card: Entity,
    player: players::PlayerId,
    event: &E,
    subject: magic_vocabulary::terms::ArgId,
    restrictions: &rules::SpecialActionRestrictions,
    keyword: magic_vocabulary::terms::KeywordId,
) -> Vec<rules::Why> {
    let mut why: Vec<rules::Why> = Vec::new();
    let push = |why: &mut Vec<rules::Why>, id: Option<magic_vocabulary::logic::RestrictionId>| {
        if let Some(id) = id
            && !why.contains(&rules::Why::Restriction(id))
        {
            why.push(rules::Why::Restriction(id));
        }
    };
    let found = answers.entities.get(card).ok();
    let is_owned = found.is_some_and(|found| {
        found.get::<cards::Owner>().is_some_and(|owner| **owner == player)
    });
    if !is_owned {
        let id = restrictions.not_owned;
        push(&mut why, id);
    }
    let action = answers
        .definitions
        .get(card)
        .ok()
        .and_then(|definition| definition.special_action_for(keyword));
    let Some(action) = action else {
        let id = Some(restrictions.no_ability);
        push(&mut why, id);
        return why;
    };
    if let Some(zone) = action.functions_in {
        let zone_holder = match zone {
            magic_vocabulary::terms::ZoneName::Exile | magic_vocabulary::terms::ZoneName::Stack => None,
            _ => Some(player),
        };
        let zone_entity = answers.zones.find(zone, zone_holder);
        let in_zone = found.is_some_and(|found| {
            found
                .get::<zones::InZone>()
                .is_some_and(|in_zone| Some(**in_zone) == zone_entity)
        });
        if !in_zone {
            let id = restrictions.not_in_hand;
            push(&mut why, id);
        }
    }
    if let Some(condition) = &action.only_if {
        let substituted = condition.clone().substitute_this(subject);
        why.extend(datalog::Solver::special_action_condition_whys(
            answers,
            card,
            event,
            &substituted,
            restrictions,
        ));
    }
    if action.cost.mana.variable > 0 || !action.cost.parts.is_empty() {
        why.push(rules::Why::NotPerformable);
        return why;
    }
    let mut pool = answers
        .entities
        .get(*player)
        .ok()
        .and_then(|found| found.get::<cards::ManaPool>().copied())
        .unwrap_or_default();
    if !pool.pay(action.cost.mana) {
        let id = Some(restrictions.cannot_pay);
        push(&mut why, id);
    }
    why
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;

    use super::special_action_whys;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([SAW_IT_COMING, FOREST]).mana_pool(mana![2]), P2]);
        let [saw] = game.player(p1).cards_in(HAND).exactly::<1>(SAW_IT_COMING)?;
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;
        game.app.update();
        game.read_rules(|answers, _legal| {
            let restrictions = rules::SpecialActionRestrictions {
                not_own_turn: Some(events::foretell::NOT_OWN_TURN),
                not_main_phase: None,
                stack_not_empty: None,
                not_in_hand: Some(events::foretell::NOT_IN_HAND),
                not_owned: Some(events::foretell::NOT_OWNED),
                no_ability: events::foretell::NO_FORETELL_ABILITY,
                cannot_pay: events::foretell::CANNOT_PAY,
                designation: None,
                cannot_begin_casting: None,
            };
            assert_eq!(
                special_action_whys(
                    &answers.rules,
                    *saw,
                    p1.id,
                    &events::Foretell {
                        card: *saw,
                        player: p1.id
                    },
                    events::Foretell::CARD,
                    &restrictions,
                    magic_vocabulary::terms::KeywordId("702.143a/foretell"),
                ),
                Vec::<rules::Why>::new(),
                "702.143a: the written foretell action reads legal in hand on own turn, paid"
            );
            assert_eq!(
                special_action_whys(
                    &answers.rules,
                    *forest,
                    p1.id,
                    &events::Foretell {
                        card: *forest,
                        player: p1.id
                    },
                    events::Foretell::CARD,
                    &restrictions,
                    magic_vocabulary::terms::KeywordId("702.143a/foretell"),
                ),
                vec![rules::Why::Restriction(
                    events::foretell::NO_FORETELL_ABILITY
                )],
                "702.143a: a card with no written special action has no foretell ability"
            );
        })
        .unwrap();
        Ok(())
    }
}
