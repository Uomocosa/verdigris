use vocabulary::terms;

use crate::abilities;
use crate::actions;
use crate::cards;
use crate::events;
use crate::legality;
use crate::players;
use crate::rules;
use crate::zones;

#[rustfmt::skip]
pub fn push_activate_actions(
    answers: &rules::Rules,
    viewer: players::PlayerId,
    legal: &mut actions::LegalActions,
    facts: &frogmyr::Facts,
) -> Result<(), legality::TranslationError> {
    for entity in answers.entities.iter() {
        let source = entity.id();
        let Ok(found) = answers.entities.get(source) else { continue; };
        let Some(definition) = found.get::<cards::CardDefinition>() else { continue; };
        let Some(in_zone) = found.get::<zones::InZone>() else { continue; };
        for (index, ability) in legality::DatalogLegality::ordered_activated_abilities(definition).iter().enumerate() {
            let (zone, permanent_symbols, is_mana) = match ability {
                abilities::ActivatedAbility::Mana { zone, cost, .. } => (*zone, u32::from(cost.permanent.is_some()), true),
                abilities::ActivatedAbility::Effect { zone, cost, .. } => (*zone, u32::from(cost.permanent.is_some()), false),
            };
            if is_mana || !answers.zones.contains(zone, **in_zone) { continue; }
            let Ok(index_u32) = u32::try_from(index) else { continue; };
            let event = events::Activate { permanent: source, player: viewer, permanent_symbols, ability: index_u32 };
            let Some(verdict) = legality::DatalogLegality::legality_with_facts(answers, &event, viewer, facts)? else { continue; };
            legal.actions.push((actions::Action::ActivateAbility { source, ability: terms::AbilityIndex(index_u32) }, verdict));
        }
    }
    Ok(())
}

// no test_usage necessary
