use crate::events;
use crate::legality;
use crate::rules;
#[cfg(any(test, feature = "testing"))]
use crate::testing;
use vocabulary::logic::event::Event;
use vocabulary::logic::hook_event::HookEvent;

pub fn engine_ids_and_lists() -> (Vec<rules::EventId>, Vec<Vec<rules::Restriction>>) {
    #[rustfmt::skip]
    let ids = vec![
        events::AddPhase::ID, events::AddTurn::ID, events::AssignCombatDamage::ID, events::Attack::ID,
        events::Attach::ID, events::BecomeColor::ID, events::BecomeTarget::ID, events::Cast::ID,
        events::Counter::ID,
        events::Create::ID, events::DealDamage::ID, events::DeclareAttackers::ID,
        events::DeclareBlocker::ID, events::DeclareBlockers::ID, events::Destroy::ID,
        events::Discard::ID,
        events::Draw::ID, events::DrawFromEmptyLibrary::ID, events::EnterTheBattlefield::ID,
        events::Exile::ID, events::GainKeyword::ID, events::GainLife::ID,
        events::JoinCombatDamageStep::ID, events::LoseGame::ID, events::LoseLife::ID,
        events::LoseUnspentMana::ID, events::Mill::ID, events::ModifyPowerToughness::ID,
        events::Play::ID, events::PutIntoGraveyard::ID, events::PutIntoZone::ID,
        events::Regenerate::ID, events::RegenerationApplied::ID, events::RemoveCounters::ID,
        events::Sacrifice::ID, events::SetLifeTotal::ID, events::Tap::ID, events::Untap::ID,
        events::WinGame::ID, events::OpeningHandAction::ID,
        events::BeginTheGameOnTheBattlefield::ID,
    ];
    let mut lists = vec![
        legality::DatalogLegality::restrictions_for::<events::AddPhase>(),
        legality::DatalogLegality::restrictions_for::<events::AddTurn>(),
        legality::DatalogLegality::restrictions_for::<events::AssignCombatDamage>(),
        legality::DatalogLegality::restrictions_for::<events::Attack>(),
        legality::DatalogLegality::restrictions_for::<events::Attach>(),
        legality::DatalogLegality::restrictions_for::<events::BecomeColor>(),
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
        legality::DatalogLegality::restrictions_for::<events::GainKeyword>(),
        legality::DatalogLegality::restrictions_for::<events::GainLife>(),
        legality::DatalogLegality::restrictions_for::<events::JoinCombatDamageStep>(),
        legality::DatalogLegality::restrictions_for::<events::LoseGame>(),
        legality::DatalogLegality::restrictions_for::<events::LoseLife>(),
        legality::DatalogLegality::restrictions_for::<events::LoseUnspentMana>(),
        legality::DatalogLegality::restrictions_for::<events::Mill>(),
        legality::DatalogLegality::restrictions_for::<events::ModifyPowerToughness>(),
        legality::DatalogLegality::restrictions_for::<events::Play>(),
        legality::DatalogLegality::restrictions_for::<events::PutIntoGraveyard>(),
        legality::DatalogLegality::restrictions_for::<events::PutIntoZone>(),
        legality::DatalogLegality::restrictions_for::<events::Regenerate>(),
        legality::DatalogLegality::restrictions_for::<events::RegenerationApplied>(),
        legality::DatalogLegality::restrictions_for::<events::RemoveCounters>(),
        legality::DatalogLegality::restrictions_for::<events::Sacrifice>(),
        legality::DatalogLegality::restrictions_for::<events::SetLifeTotal>(),
        legality::DatalogLegality::restrictions_for::<events::Tap>(),
        legality::DatalogLegality::restrictions_for::<events::Untap>(),
        legality::DatalogLegality::restrictions_for::<events::WinGame>(),
        legality::DatalogLegality::hook_restrictions_for::<events::OpeningHandAction>(),
        legality::DatalogLegality::restrictions_for::<events::BeginTheGameOnTheBattlefield>(),
    ];
    #[cfg(any(test, feature = "testing"))]
    {
        lists.push(legality::DatalogLegality::restrictions_for::<
            testing::TestRule,
        >());
        lists.push(legality::DatalogLegality::restrictions_for::<
            testing::AbsoluteRule,
        >());
        lists.push(legality::DatalogLegality::restrictions_for::<
            testing::RestrictedRule,
        >());
        lists.push(legality::DatalogLegality::restrictions_for::<
            testing::TestStep,
        >());
    }
    #[cfg(any(test, feature = "testing"))]
    let ids = {
        let mut ids = ids;
        ids.extend([
            testing::TestRule::ID,
            testing::AbsoluteRule::ID,
            testing::RestrictedRule::ID,
            testing::TestStep::ID,
        ]);
        ids
    };
    (ids, lists)
}

#[cfg(test)]
mod tests {
    use crate::events;
    use crate::rules;
    use vocabulary::logic::event::Event;

    use super::engine_ids_and_lists;

    #[test]
    fn test_usage() {
        let (ids, lists) = engine_ids_and_lists();
        assert_eq!(ids.len(), lists.len());
        assert!(ids.contains(&events::Draw::ID));
        assert_eq!(events::Draw::ID, rules::EventId("121.1/draw"));
    }
}
