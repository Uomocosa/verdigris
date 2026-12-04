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
    }
}
