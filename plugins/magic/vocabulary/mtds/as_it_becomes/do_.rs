use crate::card_text;
use crate::events;
use crate::logic;
use crate::terms;

pub fn do_(
    becomes: card_text::effects::AsItBecomes,
    effect: impl Into<logic::Effect>,
) -> terms::Modification {
    terms::Modification::Rule(terms::RuleChange {
        target: becomes.target,
        change: terms::Change::Hook {
            holder: terms::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY),
            when: becomes.when,
            then: terms::Then::Effects(vec![effect.into()]),
            cause: becomes.cause,
        },
    })
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::events;
    use crate::terms;

    use super::do_;

    #[test]
    fn test_usage() {
        let built = do_(card_text::as_it_becomes_night(), card_text::draw(1));
        let terms::Modification::Rule(change) = built else {
            panic!("as_it_becomes builds a rule change");
        };
        assert_eq!(
            change.target,
            terms::Target::event::<events::BecomesNight>()
        );
        let day = card_text::as_it_becomes_day().do_(card_text::draw(1));
        let terms::Modification::Rule(day_change) = day else {
            panic!("as_it_becomes_day builds a rule change");
        };
        assert_eq!(
            day_change.target,
            terms::Target::event::<events::BecomesDay>()
        );
    }
}
