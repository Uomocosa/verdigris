use crate::card_text;
use crate::logic;
use crate::terms;

/// A pattern describing which past event a condition is about.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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
                definition: logic::Condition::from(definition),
                subject,
                at: None,
            })),
            _ => Self::Never,
        }
    }
}

impl EventPattern {
    #[must_use]
    pub fn count(self) -> Self {
        match self {
            counted @ Self::Count { .. } => counted,
            other => Self::Count {
                of: Box::new(other),
                comparison: logic::Comparison::OrMore(1),
            },
        }
    }

    #[must_use]
    pub fn is(self, comparison: logic::Comparison) -> Self {
        match self {
            Self::Count { of, .. } => Self::Count { of, comparison },
            other => Self::Count {
                of: Box::new(other),
                comparison,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::ATTACK;
    use crate::DEAL_DAMAGE;
    use crate::PLAYER;
    use crate::card_text;
    use crate::events;
    use crate::logic;
    use crate::terms;

    use super::EventPattern;

    #[test]
    fn test_usage() {
        let pattern = card_text::cast_by(PLAYER).count().is(terms::Value(2).or_more());
        assert_eq!(
            pattern,
            EventPattern::Count {
                of: Box::new(EventPattern::Cast {
                    caster: logic::Players::All
                }),
                comparison: logic::Comparison::OrMore(2),
            }
        );
        let died = card_text::creature().died();
        let EventPattern::Died { subject } = &died else {
            panic!("died builds a Died pattern");
        };
        assert_eq!(
            ***subject,
            logic::Condition::All(vec![card_text::conditions::card_type(
                crate::terms::CardType::Creature
            )]),
        );
        let counted = card_text::cast_by(PLAYER).count();
        assert_eq!(counted.clone().count(), counted);
        let provided = card_text::happened(card_text::creature().provided(ATTACK));
        assert_eq!(
            *provided,
            EventPattern::Provided(Box::new(terms::ProvidedEvent {
                definition: logic::Condition::from(ATTACK),
                subject: card_text::creature(),
                at: None,
            }))
        );
        let damaged =
            card_text::happened(DEAL_DAMAGE).at(events::DealDamage::RECIPIENT).this_turn();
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
