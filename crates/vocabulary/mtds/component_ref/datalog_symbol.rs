use crate::datalog;
use crate::logic;
use crate::terms;

use std::any::TypeId;

pub fn datalog_symbol(component: logic::ComponentRef) -> Option<&'static str> {
    [
        (
            TypeId::of::<terms::Creature>(),
            datalog::constants::CREATURE,
        ),
        (
            TypeId::of::<terms::OnBattlefield>(),
            datalog::constants::ON_BATTLEFIELD,
        ),
        (TypeId::of::<terms::Tapped>(), datalog::constants::TAPPED),
        (
            TypeId::of::<terms::SummoningSick>(),
            datalog::constants::SUMMONING_SICK,
        ),
        (TypeId::of::<terms::Token>(), datalog::constants::TOKEN),
        (
            TypeId::of::<terms::Commander>(),
            datalog::constants::COMMANDER,
        ),
        (
            TypeId::of::<terms::Attacking>(),
            datalog::constants::ATTACKING,
        ),
        (TypeId::of::<terms::Blocked>(), datalog::constants::BLOCKED),
        (
            TypeId::of::<terms::PhasedOut>(),
            datalog::constants::PHASED_OUT,
        ),
        (
            TypeId::of::<terms::ChosenToAttack>(),
            datalog::constants::CHOSEN_TO_ATTACK,
        ),
    ]
    .into_iter()
    .find(|(type_id, _)| *type_id == component.type_id)
    .map(|(_, symbol)| symbol)
}

#[cfg(test)]
mod tests {
    use crate::logic;
    use crate::terms;

    use super::datalog_symbol;

    #[test]
    fn test_usage() {
        assert_eq!(
            datalog_symbol(logic::ComponentRef::of::<terms::Creature>()),
            Some("creature")
        );
        assert_eq!(
            datalog_symbol(logic::ComponentRef::of::<terms::Owner>()),
            None
        );
    }
}
