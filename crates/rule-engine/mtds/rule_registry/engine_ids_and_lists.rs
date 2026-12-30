use crate::events;
use crate::rules;
#[cfg(any(test, feature = "testing"))]
use crate::testing;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::logic::hook_event::HookEvent;

pub fn engine_ids_and_lists() -> (Vec<rules::EventId>, Vec<Vec<rules::Restriction>>) {
    #[rustfmt::skip]
    let ids = vec![
        events::Activate::ID, events::AddPhase::ID, events::AddTurn::ID,
        events::AssignCombatDamage::ID, events::Attack::ID,
        events::Attach::ID, events::BecomeColor::ID, events::BecomeTarget::ID,
        events::BecomesDay::ID, events::BecomesNight::ID, events::Cast::ID,
        events::Counter::ID,
        events::Create::ID, events::DealDamage::ID, events::DeclareAttackers::ID,
        events::DeclareBlocker::ID, events::DeclareBlockers::ID, events::Destroy::ID,
        events::Discard::ID,
        events::Draw::ID, events::DrawFromEmptyLibrary::ID,
        events::GainControl::ID, events::GainKeyword::ID, events::ApplyModification::ID,
        events::GainLife::ID,
        events::JoinCombatDamageStep::ID, events::LoseGame::ID, events::LoseLife::ID,
        events::LoseUnspentMana::ID, events::Mill::ID, events::ModifyPowerToughness::ID,
        events::Play::ID, events::MoveToZone::ID,
        events::Regenerate::ID, events::RegenerationApplied::ID, events::RemoveCounters::ID,
        events::PhaseIn::ID, events::PhaseOut::ID, events::TurnFaceDown::ID, events::TurnFaceUp::ID,
        events::Transform::ID, events::Convert::ID,
        events::RemoveDamage::ID, events::Sacrifice::ID, events::SetLifeTotal::ID, events::Tap::ID,
        events::Untap::ID,
        events::WinGame::ID, events::OpeningHandAction::ID,
        events::BeginTheGameOnTheBattlefield::ID,
    ];
    let mut lists = vec![
        rules::Rules::base_restrictions::<events::Activate>(),
        rules::Rules::base_restrictions::<events::AddPhase>(),
        rules::Rules::base_restrictions::<events::AddTurn>(),
        rules::Rules::base_restrictions::<events::AssignCombatDamage>(),
        rules::Rules::base_restrictions::<events::Attack>(),
        rules::Rules::base_restrictions::<events::Attach>(),
        rules::Rules::base_restrictions::<events::BecomeColor>(),
        rules::Rules::base_restrictions::<events::BecomeTarget>(),
        rules::Rules::base_restrictions::<events::BecomesDay>(),
        rules::Rules::base_restrictions::<events::BecomesNight>(),
        rules::Rules::base_restrictions::<events::Cast>(),
        rules::Rules::base_restrictions::<events::Counter>(),
        rules::Rules::base_restrictions::<events::Create>(),
        rules::Rules::base_restrictions::<events::DealDamage>(),
        rules::Rules::base_restrictions::<events::DeclareAttackers>(),
        rules::Rules::base_restrictions::<events::DeclareBlocker>(),
        rules::Rules::base_restrictions::<events::DeclareBlockers>(),
        rules::Rules::base_restrictions::<events::Destroy>(),
        rules::Rules::base_restrictions::<events::Discard>(),
        rules::Rules::base_restrictions::<events::Draw>(),
        rules::Rules::base_restrictions::<events::DrawFromEmptyLibrary>(),
        rules::Rules::base_restrictions::<events::GainControl>(),
        rules::Rules::base_restrictions::<events::GainKeyword>(),
        rules::Rules::base_restrictions::<events::ApplyModification>(),
        rules::Rules::base_restrictions::<events::GainLife>(),
        rules::Rules::base_restrictions::<events::JoinCombatDamageStep>(),
        rules::Rules::base_restrictions::<events::LoseGame>(),
        rules::Rules::base_restrictions::<events::LoseLife>(),
        rules::Rules::base_restrictions::<events::LoseUnspentMana>(),
        rules::Rules::base_restrictions::<events::Mill>(),
        rules::Rules::base_restrictions::<events::ModifyPowerToughness>(),
        rules::Rules::base_restrictions::<events::Play>(),
        rules::Rules::base_restrictions::<events::MoveToZone>(),
        rules::Rules::base_restrictions::<events::Regenerate>(),
        rules::Rules::base_restrictions::<events::RegenerationApplied>(),
        rules::Rules::base_restrictions::<events::RemoveCounters>(),
        rules::Rules::base_restrictions::<events::RemoveDamage>(),
        rules::Rules::base_restrictions::<events::Sacrifice>(),
        rules::Rules::base_restrictions::<events::SetLifeTotal>(),
        rules::Rules::base_restrictions::<events::Tap>(),
        rules::Rules::base_restrictions::<events::Untap>(),
        rules::Rules::base_restrictions::<events::PhaseOut>(),
        rules::Rules::base_restrictions::<events::PhaseIn>(),
        rules::Rules::base_restrictions::<events::TurnFaceDown>(),
        rules::Rules::base_restrictions::<events::Transform>(),
        rules::Rules::base_restrictions::<events::Convert>(),
        rules::Rules::base_restrictions::<events::TurnFaceUp>(),
        rules::Rules::base_restrictions::<events::WinGame>(),
        rules::Rules::base_hook_restrictions::<events::OpeningHandAction>(),
        rules::Rules::base_restrictions::<events::BeginTheGameOnTheBattlefield>(),
    ];
    #[cfg(any(test, feature = "testing"))]
    {
        lists.push(rules::Rules::base_restrictions::<testing::TestRule>());
        lists.push(rules::Rules::base_restrictions::<testing::AbsoluteRule>());
        lists.push(rules::Rules::base_restrictions::<testing::RestrictedRule>());
        lists.push(rules::Rules::base_restrictions::<testing::TestStep>());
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
    use magic_vocabulary::logic::event::Event;

    use super::engine_ids_and_lists;

    #[test]
    fn test_usage() {
        let (ids, lists) = engine_ids_and_lists();
        assert_eq!(ids.len(), lists.len());
        assert!(ids.contains(&events::Draw::ID));
        assert_eq!(events::Draw::ID, rules::EventId("121.1/draw"));
    }
}
