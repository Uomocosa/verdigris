use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;

use crate::events;
use crate::legality;
use crate::players;
use crate::rules;

#[rustfmt::skip]
pub fn add_untranslated_only_if_violation(
    answers: &rules::Rules,
    facts: &mut Facts,
    card: Entity,
    player: players::PlayerId,
    activate: &events::Activate,
    ability_index: u32,
    only_if: Option<&rules::Condition>,
) {
    let Some(condition) = only_if else { return; };
    let mut next_hold = 0;
    if legality::DatalogLegality::activation_only_if_rules(condition, activate, &mut next_hold).is_ok() { return; }
    let context = events::AbilityContext { spell_or_ability: card };
    if answers.eval(condition, &context, None) { return; }
    bevy::log::trace!(
        target: "verdigris::datalog::fallback",
        restriction = %events::activate::ONLY_IF,
        ?card,
        ability = ability_index,
        condition = ?condition,
        fact = "ADDED_ACTIVATE",
        "activation only_if is not translatable to Datalog; evaluated in Rust"
    );
    let _ = facts.add(
        legality::DatalogLegality::ADDED_ACTIVATE,
        vec![
            Value::Entity(card.to_bits()),
            Value::Entity(player.to_bits()),
            Value::Int(i64::from(ability_index)),
            Value::from(events::activate::ONLY_IF),
        ],
    );
}

// no test_usage necessary
