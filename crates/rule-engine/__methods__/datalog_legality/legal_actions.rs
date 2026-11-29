use bevy::prelude::Entity;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::rules::traits::event::Event;

use crate::actions;
use crate::cards;
use crate::events;
use crate::legality;
use crate::players;
use crate::rules;
use crate::turns;

pub fn legal_actions(
    answers: &rules::Rules,
    viewer: players::PlayerId,
) -> Result<actions::LegalActions, legality::TranslationError> {
    let Some(state) = answers.state.single().ok().filter(|state| state.priority.holder.is_some())
    else {
        return Ok(actions::LegalActions::default());
    };
    let derived = legality::DatalogLegality::build_all_program(answers)?
        .evaluate(&legality::DatalogLegality::project_facts(answers, viewer))?;
    let active =
        answers.players_in_game(rules::Players::All, Some(viewer)).contains(&state.turn.active);
    let entity_value = Value::Entity;
    let mut legal = actions::LegalActions {
        player: Some(viewer),
        actions: vec![
            (actions::Action::PassPriority, rules::Legality::Legal),
            (actions::Action::Concede, rules::Legality::Legal),
        ],
        attackers: Vec::new(),
        blocks: Vec::new(),
    };
    for row in derived.matching(
        &frogmyr::Rel("candidate"),
        &[Term::Var("E"), Term::Var("C"), Term::Var("P")],
    ) {
        let (Some(Value::Sym(symbol)), Some(Value::Entity(card)), Some(Value::Entity(who))) =
            (row.first(), row.get(1), row.get(2))
        else {
            continue;
        };
        let holder = entity_value(*who);
        let candidate = entity_value(*card);
        if *symbol == *events::Play::ID && *who == viewer.to_bits() {
            let event = events::Play {
                card: Entity::from_bits(*card),
                player: viewer,
            };
            let (ids, performs) =
                legality::DatalogLegality::candidate_restriction_ids(answers, &event);
            legal.actions.push((
                actions::Action::Play(event.card),
                legality::DatalogLegality::candidate_legality(
                    &derived, symbol, candidate, holder, ids, performs,
                ),
            ));
        } else if *symbol == *events::Cast::ID && *who == viewer.to_bits() {
            let event = events::Cast {
                spell: Entity::from_bits(*card),
                caster: viewer,
            };
            let (ids, performs) =
                legality::DatalogLegality::candidate_restriction_ids(answers, &event);
            legal.actions.push((
                actions::Action::Cast(event.spell),
                legality::DatalogLegality::candidate_legality(
                    &derived, symbol, candidate, holder, ids, performs,
                ),
            ));
        } else if *symbol == *events::Attack::ID
            && *who == viewer.to_bits()
            && active
            && state.turn.step == turns::Step::DeclareAttackers
        {
            let event = events::Attack {
                attacker: Entity::from_bits(*card),
            };
            if !legality::DatalogLegality::controls_creature(answers, event.attacker, viewer) {
                continue;
            }
            let (ids, performs) =
                legality::DatalogLegality::candidate_restriction_ids(answers, &event);
            legal.attackers.push((
                event.attacker,
                legality::DatalogLegality::candidate_legality(
                    &derived, symbol, candidate, holder, ids, performs,
                ),
            ));
        } else if *symbol == *events::DeclareBlocker::ID
            && !active
            && state.turn.step == turns::Step::DeclareBlockers
        {
            let (blocker, attacker) = (Entity::from_bits(*card), Entity::from_bits(*who));
            if !legality::DatalogLegality::controls_creature(answers, blocker, viewer)
                || !answers
                    .entities
                    .get(attacker)
                    .is_ok_and(|found| found.contains::<cards::Attacking>())
            {
                continue;
            }
            let event = events::DeclareBlocker { blocker, attacker };
            let (ids, performs) =
                legality::DatalogLegality::candidate_restriction_ids(answers, &event);
            legal.blocks.push((
                actions::BlockAssignment { blocker, attacker },
                legality::DatalogLegality::candidate_legality(
                    &derived, symbol, candidate, holder, ids, performs,
                ),
            ));
        }
    }
    Ok(legal)
}

// no test_usage necessary
