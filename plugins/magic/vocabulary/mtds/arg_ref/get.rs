use crate::card_text;
use crate::creature;
use crate::logic;
use crate::terms;

pub fn get<G: logic::Gets>(who: terms::ArgRef, got: G) -> G::Output {
    G::build(logic::Effect::from_kind(got.kind()).to(logic::Target {
        min: 1,
        count: 1,
        filter: creature() & logic::Filter::from_condition(card_text::is(who)),
        when: None,
    }))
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
        let role = attack::AttackRoles.attacker();
        assert_eq!(role, terms::ArgRef::TriggerArg(events::Attack::ATTACKER));
        assert_eq!(
            get(role, pt!(-1, -1)).target,
            Some(logic::Target {
                min: 1,
                count: 1,
                filter: creature() & logic::Filter::from_condition(card_text::is(role)),
                when: None,
            })
        );
    }
}
