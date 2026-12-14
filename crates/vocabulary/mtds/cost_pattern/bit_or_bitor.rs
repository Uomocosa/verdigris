use crate::events;
use crate::logic::event::Event;
use crate::terms;

pub fn bit_or_bitor(pattern: terms::CostPattern, other: terms::CostPattern) -> terms::CostPattern {
    let from = match (pattern.from, other.from) {
        (Some(left), Some(right)) => {
            assert_eq!(
                left, right,
                "cast patterns with different origin zones do not combine"
            );
            Some(left)
        }
        (Some(from), None) if !other.events.covers(events::Cast::ID) => Some(from),
        (None, Some(from)) if !pattern.events.covers(events::Cast::ID) => Some(from),
        _ => None,
    };
    terms::CostPattern {
        events: pattern.events | other.events,
        from,
    }
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::terms;

    use super::bit_or_bitor;

    #[test]
    fn test_usage() {
        assert_eq!(
            bit_or_bitor(terms::cast(), terms::activate()),
            terms::CostPattern {
                events: terms::CostEvents::CastAndActivate,
                from: None,
            }
        );
        assert_eq!(
            bit_or_bitor(terms::cast().from(crate::GRAVEYARD), terms::activate()),
            terms::CostPattern {
                events: terms::CostEvents::CastAndActivate,
                from: Some(terms::OriginZone::In(terms::ZoneName::Graveyard)),
            }
        );
        assert_eq!(
            bit_or_bitor(terms::cast().from(!HAND), terms::cast()),
            terms::cast()
        );
    }
}
