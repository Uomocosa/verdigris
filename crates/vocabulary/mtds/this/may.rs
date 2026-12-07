use crate::logic;
use crate::terms;

pub const fn may(_: terms::This, verb: &logic::CantRestriction) -> logic::MayPermission {
    logic::MayPermission {
        holder: verb.subject,
        other: verb.other,
        restriction: verb.citation,
    }
}

#[cfg(test)]
mod tests {
    use crate::THIS;
    use crate::card_text;
    use crate::events;

    use super::may;

    #[test]
    fn test_usage() {
        let permission = may(THIS, &card_text::assign_combat_damage());
        assert_eq!(permission.holder, events::AssignCombatDamage::SOURCE);
        assert_eq!(permission.other, events::AssignCombatDamage::TARGET);
        assert_eq!(
            permission.restriction,
            events::assign_combat_damage::NOT_A_BLOCKER
        );
    }
}
