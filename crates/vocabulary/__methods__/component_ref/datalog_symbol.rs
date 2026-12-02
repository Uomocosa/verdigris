use std::any::TypeId;

use crate::cards;
use crate::datalog;
use crate::rules;

pub fn datalog_symbol(component: rules::ComponentRef) -> Option<&'static str> {
    [
        (
            TypeId::of::<cards::Creature>(),
            datalog::constants::CREATURE,
        ),
        (
            TypeId::of::<cards::OnBattlefield>(),
            datalog::constants::ON_BATTLEFIELD,
        ),
        (TypeId::of::<cards::Tapped>(), datalog::constants::TAPPED),
        (
            TypeId::of::<cards::SummoningSick>(),
            datalog::constants::SUMMONING_SICK,
        ),
        (TypeId::of::<cards::Token>(), datalog::constants::TOKEN),
        (
            TypeId::of::<cards::Attacking>(),
            datalog::constants::ATTACKING,
        ),
    ]
    .into_iter()
    .find(|(type_id, _)| *type_id == component.type_id)
    .map(|(_, symbol)| symbol)
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::rules;

    use super::datalog_symbol;

    #[test]
    fn test_usage() {
        assert_eq!(
            datalog_symbol(rules::ComponentRef::of::<cards::Creature>()),
            Some("creature")
        );
        assert_eq!(
            datalog_symbol(rules::ComponentRef::of::<cards::Owner>()),
            None
        );
    }
}
