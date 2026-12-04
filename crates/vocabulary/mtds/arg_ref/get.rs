use crate::card_text;
use crate::creature;
use crate::logic;
use crate::terms;

pub fn get(who: terms::ArgRef, got: impl logic::Gets) -> logic::Effect {
    card_text::get(got).to(logic::Target {
        count: 1,
        filter: creature() & logic::Filter::from_condition(card_text::is(who)),
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::creature;
    use crate::events;
    use crate::events::attack;
    use crate::logic;
    use crate::pt;
    use crate::terms;

    use super::get;

    #[test]
    fn test_usage() {
        let that = terms::arg_ref::THAT_CREATURE;
        assert_eq!(
            get(that, pt!(+1, +1)).target,
            Some(logic::Target {
                count: 1,
                filter: creature() & logic::Filter::from_condition(card_text::is(that)),
            })
        );
        let role = attack::AttackRoles.attacker();
        assert_eq!(role, terms::ArgRef::TriggerArg(events::Attack::ATTACKER));
        assert_eq!(
            get(role, pt!(-1, -1)).target,
            Some(logic::Target {
                count: 1,
                filter: creature() & logic::Filter::from_condition(card_text::is(role)),
            })
        );
    }
}
