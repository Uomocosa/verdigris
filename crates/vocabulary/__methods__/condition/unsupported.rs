use frogmyr::EngineError;
use frogmyr::Literal;

use crate::rules;

pub fn unsupported(condition: &rules::Condition) -> Result<Vec<Literal>, EngineError> {
    let error = |what| Err(EngineError::Untranslatable { what });
    match condition {
        rules::Condition::PointsTo(_, _) => error("Condition::PointsTo"),
        rules::Condition::Is(_) => error("Condition::Is"),
        rules::Condition::CardType(_) => error("Condition::CardType"),
        rules::Condition::Color(_) => error("Condition::Color"),
        rules::Condition::Subtype(_) => error("Condition::Subtype"),
        rules::Condition::Supertype(_) => error("Condition::Supertype"),
        rules::Condition::Spell => error("Condition::Spell"),
        rules::Condition::ControlledBy(_) => error("Condition::ControlledBy"),
        rules::Condition::OwnedBy(_) => error("Condition::OwnedBy"),
        rules::Condition::Enchanted => error("Condition::Enchanted"),
        rules::Condition::Characteristic(_, _) => error("Condition::Characteristic"),
        rules::Condition::PlayerValue(_, _) => error("Condition::PlayerValue"),
        rules::Condition::Each(_, _) => error("Condition::Each"),
        rules::Condition::AnyPlayer(_, _) => error("Condition::AnyPlayer"),
        rules::Condition::InZone(_, _) => error("Condition::InZone"),
        rules::Condition::StepIs(_) => error("Condition::StepIs"),
        rules::Condition::StackEmpty => error("Condition::StackEmpty"),
        rules::Condition::ActivePlayer(_) => error("Condition::ActivePlayer"),
        rules::Condition::HasPriority(_) => error("Condition::HasPriority"),
        rules::Condition::ArgAtLeastRemainingToughness(_) => {
            error("Condition::ArgAtLeastRemainingToughness")
        }
        rules::Condition::Count(_, _) => error("Condition::Count"),
        rules::Condition::CausedBy(_) => error("Condition::CausedBy"),
        rules::Condition::Happened(_, _) => error("Condition::Happened"),
        rules::Condition::LandPlayAvailable(_) => error("Condition::LandPlayAvailable"),
        rules::Condition::True
        | rules::Condition::Has(_)
        | rules::Condition::HasKeyword(_)
        | rules::Condition::Of(_, _)
        | rules::Condition::All(_)
        | rules::Condition::Any(_)
        | rules::Condition::Not(_)
        | rules::Condition::ArgAmount(_, _) => error("Condition::unreachable"),
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::EngineError;

    use crate::rules;

    use super::unsupported;

    #[test]
    fn test_usage() {
        assert_eq!(
            unsupported(&rules::Condition::StackEmpty),
            Err(EngineError::Untranslatable {
                what: "Condition::StackEmpty",
            })
        );
    }
}
