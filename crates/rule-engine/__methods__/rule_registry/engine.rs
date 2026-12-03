use std::collections::HashSet;

use crate::DAMAGE_MARKED;
use crate::LOSES_LIFE;
use crate::events;
use crate::legality;
use crate::rules;
#[cfg(any(test, feature = "testing"))]
use crate::testing;
use crate::{ASSIGNS_AGAIN, FIRST_COMBAT_DAMAGE_STEP};
use vocabulary::logic::event::Event;
use vocabulary::logic::hook_event::HookEvent;
use vocabulary::logic::value_rule::ValueRule;

pub fn engine() -> rules::RuleRegistry {
    let mut events = HashSet::<rules::EventId>::new();
    let mut restrictions = HashSet::<rules::RestrictionId>::new();
    let mut duplicates = Vec::<rules::EventId>::new();
    #[rustfmt::skip]
    let mut ids = vec![
        events::AddPhase::ID, events::AddTurn::ID, events::AssignCombatDamage::ID, events::Attack::ID,
        events::BecomeTarget::ID, events::Cast::ID, events::Counter::ID,
        events::Create::ID, events::DealDamage::ID, events::DeclareAttackers::ID,
        events::DeclareBlocker::ID, events::DeclareBlockers::ID, events::Destroy::ID,
        events::Discard::ID,
        events::Draw::ID, events::DrawFromEmptyLibrary::ID, events::EnterTheBattlefield::ID,
        events::Exile::ID, events::GainLife::ID, events::JoinCombatDamageStep::ID,
        events::LoseGame::ID, events::LoseLife::ID, events::LoseUnspentMana::ID,
        events::Mill::ID, events::Play::ID, events::PutIntoGraveyard::ID,
        events::Regenerate::ID, events::RegenerationApplied::ID, events::RemoveCounters::ID,
        events::Sacrifice::ID, events::Tap::ID, events::Untap::ID,
        events::WinGame::ID, events::OpeningHandAction::ID,
        events::BeginTheGameOnTheBattlefield::ID,
    ];
    let mut lists = vec![
        legality::DatalogLegality::restrictions_for::<events::AddPhase>(),
        legality::DatalogLegality::restrictions_for::<events::AddTurn>(),
        legality::DatalogLegality::restrictions_for::<events::AssignCombatDamage>(),
        legality::DatalogLegality::restrictions_for::<events::Attack>(),
        legality::DatalogLegality::restrictions_for::<events::BecomeTarget>(),
        legality::DatalogLegality::restrictions_for::<events::Cast>(),
        legality::DatalogLegality::restrictions_for::<events::Counter>(),
        legality::DatalogLegality::restrictions_for::<events::Create>(),
        legality::DatalogLegality::restrictions_for::<events::DealDamage>(),
        legality::DatalogLegality::restrictions_for::<events::DeclareAttackers>(),
        legality::DatalogLegality::restrictions_for::<events::DeclareBlocker>(),
        legality::DatalogLegality::restrictions_for::<events::DeclareBlockers>(),
        legality::DatalogLegality::restrictions_for::<events::Destroy>(),
        legality::DatalogLegality::restrictions_for::<events::Discard>(),
        legality::DatalogLegality::restrictions_for::<events::Draw>(),
        legality::DatalogLegality::restrictions_for::<events::DrawFromEmptyLibrary>(),
        legality::DatalogLegality::restrictions_for::<events::EnterTheBattlefield>(),
        legality::DatalogLegality::restrictions_for::<events::Exile>(),
        legality::DatalogLegality::restrictions_for::<events::GainLife>(),
        legality::DatalogLegality::restrictions_for::<events::JoinCombatDamageStep>(),
        legality::DatalogLegality::restrictions_for::<events::LoseGame>(),
        legality::DatalogLegality::restrictions_for::<events::LoseLife>(),
        legality::DatalogLegality::restrictions_for::<events::LoseUnspentMana>(),
        legality::DatalogLegality::restrictions_for::<events::Mill>(),
        legality::DatalogLegality::restrictions_for::<events::Play>(),
        legality::DatalogLegality::restrictions_for::<events::PutIntoGraveyard>(),
        legality::DatalogLegality::restrictions_for::<events::Regenerate>(),
        legality::DatalogLegality::restrictions_for::<events::RegenerationApplied>(),
        legality::DatalogLegality::restrictions_for::<events::RemoveCounters>(),
        legality::DatalogLegality::restrictions_for::<events::Sacrifice>(),
        legality::DatalogLegality::restrictions_for::<events::Tap>(),
        legality::DatalogLegality::restrictions_for::<events::Untap>(),
        legality::DatalogLegality::restrictions_for::<events::WinGame>(),
        legality::DatalogLegality::hook_restrictions_for::<events::OpeningHandAction>(),
        legality::DatalogLegality::restrictions_for::<events::BeginTheGameOnTheBattlefield>(),
    ];
    #[cfg(any(test, feature = "testing"))]
    {
        ids.push(testing::TestRule::ID);
        lists.push(legality::DatalogLegality::restrictions_for::<
            testing::TestRule,
        >());
        ids.push(testing::AbsoluteRule::ID);
        lists.push(legality::DatalogLegality::restrictions_for::<
            testing::AbsoluteRule,
        >());
        ids.push(testing::RestrictedRule::ID);
        lists.push(legality::DatalogLegality::restrictions_for::<
            testing::RestrictedRule,
        >());
        ids.push(testing::TestStep::ID);
        lists.push(legality::DatalogLegality::restrictions_for::<
            testing::TestStep,
        >());
    }
    for (id, list) in ids.into_iter().zip(lists) {
        duplicates.extend((!events.insert(id)).then_some(id));
        restrictions.extend(list.iter().map(|restriction| restriction.id));
    }
    restrictions.extend(rules::RuleRegistry::keyword_restriction_ids());
    let results = HashSet::from([LOSES_LIFE, DAMAGE_MARKED]);
    let named = vocabulary::DEFINITIONS.iter().filter_map(vocabulary::logic::Definition::named);
    let mut definitions = HashSet::from([rules::LETHAL_DAMAGE]);
    definitions.extend([FIRST_COMBAT_DAMAGE_STEP, ASSIGNS_AGAIN]);
    definitions.extend(named.map(|definition| definition.id));
    let values = HashSet::from([
        rules::LandPlays::ID,
        rules::MaximumHandSize::ID,
        rules::BlocksPerCreature::ID,
        rules::DrawsPerTurn::ID,
    ]);
    rules::RuleRegistry {
        events,
        results,
        restrictions,
        definitions,
        values,
        duplicates,
    }
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;
    use vocabulary::logic::event::Event;
    use vocabulary::logic::value_rule::ValueRule;

    use super::engine;

    #[test]
    fn test_usage() {
        let registry = engine();
        assert!(registry.events.contains(&events::Draw::ID));
        assert!(registry.restrictions.contains(&events::attack::SUMMONING_SICK));
        assert!(registry.values.contains(&rules::LandPlays::ID));
        assert_eq!(events::Draw::ID, rules::EventId("121.1/draw"));
    }
}
