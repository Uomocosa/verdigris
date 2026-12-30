use crate::card_text;
use crate::logic;
use crate::terms;

/// A pattern describing which past event a condition is about.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum EventPattern {
    Cast {
        caster: logic::Players,
    },
    Died {
        subject: Box<logic::Filter>,
    },
    /// A past event that met a definition; `subject` is checked on the event's holder.
    Provided(Box<terms::ProvidedEvent>),
    /// A step moment is not a past event, so it never matches history.
    Never,
    Count {
        of: Box<Self>,
        comparison: logic::Comparison,
    },
}

impl<E: logic::RoleSet> From<logic::Definition<E>> for EventPattern {
    fn from(definition: logic::Definition<E>) -> Self {
        Self::Provided(Box::new(terms::ProvidedEvent {
            definition: logic::Condition::from(definition),
            subject: logic::Filter::from(logic::Condition::True),
            at: None,
        }))
    }
}

impl<E: logic::RoleSet> From<card_text::abilities::typed_trigger::TypedTrigger<E>>
    for EventPattern
{
    fn from(trigger: card_text::abilities::typed_trigger::TypedTrigger<E>) -> Self {
        match trigger.trigger.event {
            terms::TriggerEvent::Provided {
                subject,
                definition,
            } => Self::Provided(Box::new(terms::ProvidedEvent {
                definition,
                subject,
                at: None,
            })),
            _ => Self::Never,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::DEAL_DAMAGE;
    use crate::DIE;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::EventPattern;

    #[test]
    fn test_usage() {
        let died = card_text::happened(card_text::creature().provided(DIE));
        let EventPattern::Provided(provided) = &*died else {
            panic!("provided(DIE) builds a Provided pattern");
        };
        assert_eq!(provided.definition, logic::Condition::from(DIE));
        let provided = card_text::happened(card_text::creature().provided(ATTACK));
        assert_eq!(
            *provided,
            EventPattern::Provided(Box::new(terms::ProvidedEvent {
                definition: logic::Condition::from(ATTACK),
                subject: card_text::creature(),
                at: None,
            }))
        );
        let damaged = logic::Condition::from(
            card_text::happened(DEAL_DAMAGE).at(events::DealDamage::RECIPIENT).this_turn(),
        );
        let logic::Condition::Happened(pattern, _) = damaged else {
            panic!("this_turn builds a Happened condition");
        };
        assert_eq!(
            pattern,
            EventPattern::Provided(Box::new(terms::ProvidedEvent {
                definition: logic::Condition::from(DEAL_DAMAGE),
                subject: logic::Filter::from(logic::Condition::True),
                at: Some(terms::ArgRef::Arg(events::DealDamage::RECIPIENT)),
            }))
        );
    }
}
