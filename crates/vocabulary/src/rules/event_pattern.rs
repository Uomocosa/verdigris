use crate::logic;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventPattern {
    Cast {
        caster: rules::Players,
    },
    Died {
        subject: Box<logic::Filter>,
    },
    Count {
        of: Box<Self>,
        comparison: rules::Comparison,
    },
}

impl EventPattern {
    #[must_use]
    pub fn count(self) -> Self {
        match self {
            counted @ Self::Count { .. } => counted,
            other => Self::Count {
                of: Box::new(other),
                comparison: rules::Comparison::OrMore(1),
            },
        }
    }

    #[must_use]
    pub fn is(self, comparison: rules::Comparison) -> Self {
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
    use crate::card_text;

    use crate::rules;

    use super::EventPattern;

    #[test]
    fn test_usage() {
        let pattern = rules::cast_by(rules::PLAYER).count().is(rules::Value(2).or_more());
        assert_eq!(
            pattern,
            EventPattern::Count {
                of: Box::new(EventPattern::Cast {
                    caster: rules::Players::All
                }),
                comparison: rules::Comparison::OrMore(2),
            }
        );
        let died = card_text::creature().died();
        let EventPattern::Died { subject } = &died else {
            panic!("died builds a Died pattern");
        };
        assert_eq!(
            ***subject,
            rules::Condition::All(vec![rules::card_type(crate::cards::CardType::Creature)]),
        );
        let counted = rules::cast_by(rules::PLAYER).count();
        assert_eq!(counted.clone().count(), counted);
    }
}
