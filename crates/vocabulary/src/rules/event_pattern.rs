use atomic_delegate_macros::atomic_delegates;

use crate::effects;
use crate::rules;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventPattern {
    Cast {
        caster: rules::Players,
    },
    Died {
        subject: Box<effects::Filter>,
    },
    Count {
        of: Box<Self>,
        comparison: rules::Comparison,
    },
}

#[atomic_delegates]
impl EventPattern {
    #[must_use]
    pub fn count(self) -> Self {}
}

impl EventPattern {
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
    use crate::effects;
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
        let died = effects::creature().died();
        let EventPattern::Died { subject } = &died else {
            panic!("died builds a Died pattern");
        };
        assert_eq!(
            ***subject,
            rules::Condition::All(vec![rules::card_type(crate::cards::CardType::Creature)]),
        );
    }
}
