use crate::card_text;
use crate::logic;
use crate::terms;

pub fn tap_others(cost: &logic::Cost) -> Option<terms::TapOthers> {
    cost.parts.iter().find_map(|part| match part {
        terms::CostPart::TapOthers(tap_others) => Some(*tap_others),
        terms::CostPart::Tap {
            count: 1,
            minimum: 1,
            filter,
        } if *filter == card_text::another_creature() => Some(terms::TapOthers::OneOther),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text::{another_creature, one, tap};
    use crate::logic;
    use crate::terms;

    use super::tap_others;

    #[test]
    fn test_usage() {
        let station = logic::Cost::from(terms::TapOthers::OneOther);
        assert_eq!(tap_others(&station), Some(terms::TapOthers::OneOther));
        let spelled_out: logic::Cost = tap(one(another_creature())).into();
        assert_eq!(tap_others(&spelled_out), Some(terms::TapOthers::OneOther));
        assert_eq!(tap_others(&logic::Cost::from(crate::cost![1])), None);
    }
}
