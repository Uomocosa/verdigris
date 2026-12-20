use bevy::prelude::Entity;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;
use crate::turns;

#[rustfmt::skip]
pub fn push_three_term_actions(
    answers: &rules::Rules,
    viewer: players::PlayerId,
    derived: &frogmyr::Facts,
    active: bool,
    step: turns::Step,
    legal: &mut actions::LegalActions,
) {
    for row in derived.matching(&frogmyr::Rel("candidate"), &[Term::Var("E"), Term::Var(datalog::Solver::X_VAR), Term::Var(datalog::Solver::Y_VAR)]) {
        let (Some(Value::Sym(symbol)), Some(Value::Entity(card)), Some(Value::Entity(who))) = (row.first(), row.get(1), row.get(2)) else { continue; };
        let decide = |ids, performs| datalog::Solver::candidate_legality(derived, symbol, Value::Entity(*card), Value::Entity(*who), ids, performs);
        if *symbol == *events::Play::ID && *who == viewer.to_bits() {
            let event = events::Play { card: Entity::from_bits(*card), player: viewer };
            let (ids, performs) = datalog::Solver::candidate_restriction_ids(answers, &event);
            legal.actions.push((actions::Action::Play(event.card), decide(ids, performs)));
        } else if *symbol == *events::Cast::ID && *who == viewer.to_bits() {
            let event = events::Cast { spell: Entity::from_bits(*card), caster: viewer };
            let (ids, performs) = datalog::Solver::candidate_restriction_ids(answers, &event);
            legal.actions.push((actions::Action::cast(event.spell), decide(ids, performs)));
        } else if *symbol == *events::Attack::ID && *who == viewer.to_bits() && active && step == turns::Step::DeclareAttackers {
            let event = events::Attack { attacker: Entity::from_bits(*card), player: viewer };
            if !datalog::Solver::controls_creature(answers, event.attacker, viewer) { continue; }
            let (ids, performs) = datalog::Solver::candidate_restriction_ids(answers, &event);
            legal.attackers.push((event.attacker, decide(ids, performs)));
        } else if *symbol == *events::DeclareBlocker::ID && !active && step == turns::Step::DeclareBlockers {
            let (blocker, attacker) = (Entity::from_bits(*card), Entity::from_bits(*who));
            if !datalog::Solver::controls_creature(answers, blocker, viewer) || !answers.entities.get(attacker).is_ok_and(|found| found.contains::<cards::Attacking>()) { continue; }
            let event = events::DeclareBlocker { blocker, attacker, player: viewer };
            let (ids, performs) = datalog::Solver::candidate_restriction_ids(answers, &event);
            legal.blocks.push((actions::BlockAssignment { blocker, attacker }, decide(ids, performs)));
        }
    }
}

// no test_usage necessary
