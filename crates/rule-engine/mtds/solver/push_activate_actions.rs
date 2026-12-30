use magic_vocabulary::terms;

use crate::abilities;
use crate::actions;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;
use crate::zones;

#[rustfmt::skip]
pub fn push_activate_actions(
    answers: &datalog::Answers,
    viewer: players::PlayerId,
    legal: &mut actions::LegalActions,
    facts: &frogmyr::Facts,
) -> Result<(), datalog::TranslationError> {
    for entity in answers.rules.entities.iter() {
        let source = entity.id();
        let Ok(found) = answers.rules.entities.get(source) else { continue; };
        let Some(in_zone) = found.get::<zones::InZone>() else { continue; };
        for (index, ability) in answers.rules.activated_abilities(source).iter().enumerate() {
            let (zone, permanent_symbols, is_mana, tap_others, payable) = match ability {
                abilities::ActivatedAbility::Mana { zone, cost, .. } => (*zone, u32::from(cost.permanent().is_some()), true, None, true),
                abilities::ActivatedAbility::Effect { zone, cost, .. } => (*zone, u32::from(cost.permanent().is_some()), false, cost.tap_others(), cost.activation_parts_payable()),
            };
            if is_mana || !answers.rules.zones.contains(zone, **in_zone) { continue; }
            let Ok(index_u32) = u32::try_from(index) else { continue; };
            let event = events::Activate { permanent: source, player: viewer, permanent_symbols, ability: index_u32 };
            let Some(verdict) = datalog::Solver::legality_with_facts(answers, &event, viewer, facts)? else { continue; };
            let verdict = match tap_others {
                Some(total) if datalog::Solver::enough_tap_others_candidates(answers, source, viewer, total).is_none() => rules::Legality::Illegal(vec![rules::Why::Restriction(events::activate::TAP_OTHERS_UNPAYABLE)]),
                _ if !payable => rules::Legality::Illegal(vec![rules::Why::Restriction(events::activate::TAP_OTHERS_UNPAYABLE)]),
                _ => verdict,
            };
            legal.actions.push((actions::Action::ActivateAbility { source, ability: terms::AbilityIndex(index_u32) }, verdict));
        }
    }
    Ok(())
}

// no test_usage necessary
