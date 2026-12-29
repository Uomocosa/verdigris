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
use crate::zones;

#[rustfmt::skip]
pub fn push_three_term_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    derived: &frogmyr::Facts,
    facts: &frogmyr::Facts,
    active: bool,
    step: turns::Step,
    legal: &mut actions::LegalActions,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
) {
    let mut cast_candidates: Vec<Entity> = Vec::new();
    let stack_zone = answers.rules.zones.find(zones::ZoneName::Stack, None);
    let on_stack = |card: &u64| {
        let card = Entity::from_bits(*card);
        stack_zone.is_some_and(|stack_zone| answers.rules.entities.get(card).is_ok_and(|found| found.get::<zones::InZone>().is_some_and(|in_zone| **in_zone == stack_zone)))
    };
    for row in derived.matching(&frogmyr::Rel("candidate"), &[Term::Var("E"), Term::Var(datalog::Solver::X_VAR), Term::Var(datalog::Solver::Y_VAR)]) {
        let (Some(Value::Sym(symbol)), Some(Value::Entity(card)), Some(Value::Entity(who))) = (row.first(), row.get(1), row.get(2)) else { continue; };
        let decide = |ids, performs| datalog::Solver::candidate_legality(derived, symbol, Value::Entity(*card), Value::Entity(*who), ids, performs);
        if (*symbol == *events::Play::ID || *symbol == *events::Cast::ID) && on_stack(card) {
            bevy::log::trace!(
                target: "verdigris::601.2a",
                card = ?card,
                "601.2a: a spell already on the stack is not a Play/Cast candidate; it remains on the stack until it resolves, is countered, or a rule or effect moves it elsewhere"
            );
            continue;
        }
        if *symbol == *events::Play::ID && *who == viewer.to_bits() {
            let event = events::Play { card: Entity::from_bits(*card), player: viewer };
            let (ids, performs) = datalog::Solver::candidate_restriction_ids(&answers.rules, modifications, &event);
            legal.actions.push((actions::Action::Play(event.card), decide(ids, performs)));
        } else if *symbol == *events::Cast::ID && *who == viewer.to_bits() {
            cast_candidates.push(Entity::from_bits(*card));
        } else if *symbol == *events::Attack::ID && *who == viewer.to_bits() && active && step == turns::Step::DeclareAttackers {
            let event = events::Attack { attacker: Entity::from_bits(*card), player: viewer };
            if !datalog::Solver::controls_creature(&answers.rules, event.attacker, viewer) { continue; }
            let (ids, performs) = datalog::Solver::candidate_restriction_ids(&answers.rules, modifications, &event);
            legal.attackers.push((event.attacker, decide(ids, performs)));
        } else if *symbol == *events::DeclareBlocker::ID && !active && step == turns::Step::DeclareBlockers {
            let (blocker, attacker) = (Entity::from_bits(*card), Entity::from_bits(*who));
            if !datalog::Solver::controls_creature(&answers.rules, blocker, viewer) || !answers.rules.entities.get(attacker).is_ok_and(|found| found.contains::<cards::Attacking>()) { continue; }
            let event = events::DeclareBlocker { blocker, attacker, player: viewer };
            let (ids, performs) = datalog::Solver::candidate_restriction_ids(&answers.rules, modifications, &event);
            legal.blocks.push((actions::BlockAssignment { blocker, attacker }, decide(ids, performs)));
        }
    }
    datalog::Solver::push_cast_actions(answers, viewer, facts, &cast_candidates, legal, modifications);
}

// no test_usage necessary
