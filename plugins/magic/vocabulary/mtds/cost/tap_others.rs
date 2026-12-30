use crate::logic;
use crate::terms;

pub fn tap_others(cost: &logic::Cost) -> Option<terms::TapOthers> {
    cost.parts.iter().find_map(|part| match part {
        terms::CostPart::TapOthers(tap_others) => Some(*tap_others),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use crate::YOU;
    use crate::card_text::{another, controlled_by, creature, one, tap};
    use crate::logic;
    use crate::terms;

    use super::tap_others;

    #[test]
    fn test_usage() {
        let station = logic::Cost::from(terms::TapOthers::OneOther);
        assert_eq!(tap_others(&station), Some(terms::TapOthers::OneOther));
        let spelled_out: logic::Cost = tap(one(another(creature()))).into();
        assert_eq!(tap_others(&spelled_out), Some(terms::TapOthers::OneOther));
        let station_spelling: logic::Cost =
            tap(one(another(creature()) & controlled_by(YOU))).into();
        assert_eq!(
            tap_others(&station_spelling),
            Some(terms::TapOthers::OneOther),
            "702.184a: “another untapped creature you control”"
        );
        assert_eq!(tap_others(&logic::Cost::from(crate::cost![1])), None);
    }
}
