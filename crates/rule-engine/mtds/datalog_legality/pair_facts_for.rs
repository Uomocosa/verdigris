use bevy::prelude::Entity;

use crate::events;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Facts;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::logic::event::Event;

use crate::legality;

pub fn pair_facts_for<E: Event>(
    answers: &rules::Rules,
    facts: &mut Facts,
    event: &E,
    card: Entity,
    holder: Entity,
    event_name: &'static str,
    card_ref: &rules::ArgRef,
    holder_ref: &rules::ArgRef,
) {
    let is_activation = E::ID == events::Activate::ID;
    let candidate = if is_activation {
        legality::DatalogLegality::candidate_for::<E>().head
    } else {
        Atom {
            rel: legality::DatalogLegality::PLAY_CANDIDATE,
            terms: vec![
                Term::Var(legality::DatalogLegality::CARD_VAR),
                Term::Var(legality::DatalogLegality::PLAYER_VAR),
            ],
        }
    };
    let ability = match (is_activation, event.arg(events::Activate::ABILITY)) {
        (true, Some(rules::ArgValue::Amount(index))) => Some(Value::Int(i64::from(index))),
        _ => None,
    };
    #[rustfmt::skip]
    let (waived_rel, waived_prefix) = ability.map_or_else(|| (legality::DatalogLegality::WAIVED, vec![Value::Sym(event_name), Value::Entity(card.to_bits()), Value::Entity(holder.to_bits())]), |index| (legality::DatalogLegality::WAIVED_ACTIVATE, vec![Value::Entity(card.to_bits()), Value::Entity(holder.to_bits()), index]));
    #[rustfmt::skip]
    let (added_rel, added_prefix) = ability.map_or_else(|| (legality::DatalogLegality::ADDED, vec![Value::Entity(card.to_bits()), Value::Entity(holder.to_bits())]), |index| (legality::DatalogLegality::ADDED_ACTIVATE, vec![Value::Entity(card.to_bits()), Value::Entity(holder.to_bits()), index]));
    for restriction in legality::DatalogLegality::restrictions_for::<E>() {
        if !restriction.unwaivable
            && legality::DatalogLegality::untranslated_waiver(
                answers,
                event,
                restriction.id,
                card_ref,
                holder_ref,
                &candidate,
                None,
            )
        {
            let mut terms = waived_prefix.clone();
            terms.push(Value::Sym(restriction.id.card));
            let _ = facts.add(waived_rel, terms);
        }
    }
    for change in
        legality::DatalogLegality::holder_changes(answers, event, rules::Target::event::<E>())
    {
        if let rules::Change::Restrict { restriction, .. } = change
            && !restriction.unwaivable
            && legality::DatalogLegality::untranslated_waiver(
                answers,
                event,
                restriction.id,
                card_ref,
                holder_ref,
                &candidate,
                None,
            )
        {
            let mut terms = waived_prefix.clone();
            terms.push(Value::Sym(restriction.id.card));
            let _ = facts.add(waived_rel, terms);
        }
    }
    for change in
        legality::DatalogLegality::holder_changes(answers, event, rules::Target::event::<E>())
    {
        if let rules::Change::Restrict { restriction, .. } = change
            && !legality::DatalogLegality::translatable_restriction(
                event,
                &restriction,
                card_ref,
                holder_ref,
                &candidate,
            )
        {
            let bound = restriction.condition.bind(event);
            if !answers.eval(&bound, event, None) {
                bevy::log::trace!(
                    target: "verdigris::datalog::fallback",
                    restriction = %restriction.id,
                    condition = ?bound,
                    fact = "ADDED",
                    "condition not translatable to Datalog; evaluated in Rust"
                );
                let mut terms = added_prefix.clone();
                terms.push(Value::Sym(restriction.id.card));
                let _ = facts.add(added_rel, terms);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::events;
    use crate::legality;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::turns;
    use crate::zones;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::prelude::App;
    use frogmyr::Facts;
    use frogmyr::Term;
    use frogmyr::Value;

    use super::pair_facts_for;
    use vocabulary::logic::event::Event;

    #[test]
    fn test_usage() {
        let mut app = App::new();
        let first = players::PlayerId(
            app.world_mut().spawn((players::Player, players::LandsPlayedThisTurn::NONE)).id(),
        );
        let hand = app.world_mut().spawn((zones::ZoneName::Hand, cards::Owner(first))).id();
        let mut state = turns::TurnState::from(turns::Turn {
            number: 1,
            active: first,
            step: turns::Step::PrecombatMain,
        });
        state.priority = turns::Priority::held_by(first);
        app.insert_resource(state);
        let forest = app
            .world_mut()
            .spawn((
                (FOREST.definition)(),
                zones::InZone(hand),
                cards::Owner(first),
            ))
            .id();
        app.world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let mut facts = Facts::default();
                let event = events::Play {
                    card: forest,
                    player: first,
                };
                pair_facts_for(
                    &answers,
                    &mut facts,
                    &event,
                    forest,
                    *first,
                    *events::Play::ID,
                    &rules::ArgRef::Arg(events::Play::CARD),
                    &rules::ArgRef::Arg(events::Play::PLAYER),
                );
                let waived: Vec<&Vec<Value>> = facts.matching(
                    &legality::DatalogLegality::WAIVED,
                    &[
                        Term::Val(Value::Sym(*events::Play::ID)),
                        Term::Val(Value::Entity(forest.to_bits())),
                        Term::Val(Value::Entity(first.to_bits())),
                        Term::Var("I"),
                    ],
                );
                let expected: Vec<&Vec<Value>> = Vec::new();
                assert_eq!(waived, expected);
            })
            .unwrap();
    }
}
