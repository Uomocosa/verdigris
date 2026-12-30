use crate::logic;

use frogmyr::EngineError;
use frogmyr::Literal;

pub fn unsupported(condition: &logic::Condition) -> Result<Vec<Literal>, EngineError> {
    let error = |what| Err(EngineError::Untranslatable { what });
    match condition {
        logic::Condition::PointsTo(_, _) => error("Condition::PointsTo"),
        logic::Condition::LinkedTo(_, _) => error("Condition::LinkedTo"),
        logic::Condition::Is(_) => error("Condition::Is"),
        logic::Condition::HasDesignation(_) => error("Condition::HasDesignation"),
        logic::Condition::Spell => error("Condition::Spell"),
        logic::Condition::RepresentedByCard => error("Condition::RepresentedByCard"),
        logic::Condition::IsOneOfThesePlayers(_) => error("Condition::IsOneOfThesePlayers"),
        logic::Condition::ControlledBy(_) => error("Condition::ControlledBy"),
        logic::Condition::ControlledByTarget(_) => error("Condition::ControlledByTarget"),
        logic::Condition::OwnedBy(_) => error("Condition::OwnedBy"),
        logic::Condition::Enchanted => error("Condition::Enchanted"),
        logic::Condition::Characteristic(_, _) => error("Condition::Characteristic"),
        logic::Condition::PlayerValue(_, _) => error("Condition::PlayerValue"),
        logic::Condition::Each(_, _) => error("Condition::Each"),
        logic::Condition::AnyPlayer(_, _) => error("Condition::AnyPlayer"),
        logic::Condition::StepIs(_) => error("Condition::StepIs"),
        logic::Condition::DayNightIs(_) => error("Condition::DayNightIs"),
        logic::Condition::FaceIs(_) => error("Condition::FaceIs"),
        logic::Condition::ArgCounter(_, _) => error("Condition::ArgCounter"),
        logic::Condition::ArgLitUpOn(_, _) => error("Condition::ArgLitUpOn"),
        logic::Condition::ArgAtLeastRemainingToughness(_) => {
            error("Condition::ArgAtLeastRemainingToughness")
        }
        logic::Condition::Count(_, _) => error("Condition::Count"),
        logic::Condition::CountOf(_, _) => error("Condition::CountOf"),
        logic::Condition::CausedBy(_) => error("Condition::CausedBy"),
        logic::Condition::ThisWay => error("Condition::ThisWay"),
        logic::Condition::CouldBeginToCast => error("Condition::CouldBeginToCast"),
        logic::Condition::SameNameAs(_) => error("Condition::SameNameAs"),
        logic::Condition::Happened(_, _) => error("Condition::Happened"),
        logic::Condition::EventIs(_, _) => error("Condition::EventIs"),
        logic::Condition::Defines(_) => error("Condition::Defines"),
        logic::Condition::EachAssigned(_, _) => error("Condition::EachAssigned"),
        logic::Condition::ZoneIs(_) => error("Condition::ZoneIs"),
        logic::Condition::InZoneOf(_, _) => error("Condition::InZoneOf"),
        logic::Condition::ControllerIs(_) => error("Condition::ControllerIs"),
        logic::Condition::ActivationIsManaAbility(_) => error("Condition::ActivationIsManaAbility"),
        logic::Condition::ActivationTiming(_, _) => error("Condition::ActivationTiming"),
        logic::Condition::ActivationPermanentKind(_, _) => {
            error("Condition::ActivationPermanentKind")
        }
        logic::Condition::ActivationLimitIs(_, _) => error("Condition::ActivationLimitIs"),
        logic::Condition::ActivationWasUsed(_, _) => error("Condition::ActivationWasUsed"),
        logic::Condition::PaidAlternativeCost(..) => error("Condition::PaidAlternativeCost"),
        logic::Condition::PaidAdditionalCost(..) => error("Condition::PaidAdditionalCost"),
        logic::Condition::EnteringChoiceMade(..) => error("Condition::EnteringChoiceMade"),
        logic::Condition::CastFromZone(_) => error("Condition::CastFromZone"),
        logic::Condition::ChosenVariable(_, _) => error("Condition::ChosenVariable"),
        logic::Condition::Bracketed(_) => error("Condition::Bracketed"),
        logic::Condition::NameIs(_) => error("Condition::NameIs"),
        logic::Condition::ChosenNameOf(_) => error("Condition::ChosenNameOf"),
        logic::Condition::True
        | logic::Condition::Has(_)
        | logic::Condition::HasKeyword(_)
        | logic::Condition::Of(_, _)
        | logic::Condition::All(_)
        | logic::Condition::Any(_)
        | logic::Condition::Not(_)
        | logic::Condition::Color(_)
        | logic::Condition::Subtype(_)
        | logic::Condition::Supertype(_)
        | logic::Condition::ArgAmount(_, _)
        | logic::Condition::InZone(_, _)
        | logic::Condition::StackEmpty
        | logic::Condition::ActivePlayer(_)
        | logic::Condition::HasPriority(_)
        | logic::Condition::CardType(_)
        | logic::Condition::LandPlayAvailable(_) => error("Condition::unreachable"),
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::card_text;
    use crate::logic;

    use super::unsupported;

    use frogmyr::EngineError;

    #[test]
    fn test_usage() {
        assert_eq!(
            unsupported(&logic::Condition::Enchanted),
            Err(EngineError::Untranslatable {
                what: "Condition::Enchanted",
            })
        );
        let assigned = logic::ObjectsGroup(card_text::attacking()).is_assigned(ATTACK);
        assert_eq!(
            unsupported(&assigned),
            Err(EngineError::Untranslatable {
                what: "Condition::EachAssigned",
            })
        );
        assert_eq!(
            unsupported(&logic::Condition::ZoneIs(crate::terms::ZoneName::Graveyard)),
            Err(EngineError::Untranslatable {
                what: "Condition::ZoneIs",
            })
        );
    }
}
