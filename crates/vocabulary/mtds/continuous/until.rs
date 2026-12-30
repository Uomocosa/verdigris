use crate::logic;
use crate::terms;

pub fn until(continuous: terms::Continuous, duration: terms::Duration) -> logic::Effect {
    let terms::Continuous {
        filter,
        modification,
        as_long_as,
        ..
    } = continuous;
    let kind = match modification {
        terms::Modification::Characteristic(terms::Layered::ModifyPT { power, toughness }) => {
            terms::EffectKind::ModifyPowerToughness {
                power: terms::Amount::SignedFixed(power),
                toughness: terms::Amount::SignedFixed(toughness),
            }
        }
        terms::Modification::Characteristic(terms::Layered::GainKeyword(keyword)) => {
            terms::EffectKind::GainKeyword(keyword)
        }
        other => terms::EffectKind::ApplyModification(other),
    };
    let kind = match as_long_as {
        Some(when) => terms::EffectKind::Conditional {
            when,
            then: Box::new(kind),
            otherwise: Box::new(terms::EffectKind::Nothing),
        },
        None => kind,
    };
    match &*filter {
        logic::Condition::IsOneOfThesePlayers(players) => logic::Effect {
            affected: Some(terms::Subject::Each(*players)),
            duration,
            ..logic::Effect::from_kind(kind)
        },
        _ => logic::Effect {
            kind: terms::EffectKind::Each(filter, Box::new(kind)),
            duration,
            ..logic::Effect::from_kind(terms::EffectKind::Nothing)
        },
    }
}

#[cfg(test)]
mod tests {
    use crate::card_text;
    use crate::creature;
    use crate::pt;
    use crate::terms;

    use super::until;

    #[test]
    fn test_usage() {
        let effect = until(
            card_text::all(creature()).get(pt!(+1, +1)),
            terms::Duration::UntilEndOfTurn,
        );
        assert_eq!(effect.duration, terms::Duration::UntilEndOfTurn);
        assert_eq!(
            effect.kind,
            terms::EffectKind::Each(
                creature(),
                Box::new(terms::EffectKind::ModifyPowerToughness {
                    power: terms::Amount::SignedFixed(1),
                    toughness: terms::Amount::SignedFixed(1),
                }),
            )
        );
    }
}
