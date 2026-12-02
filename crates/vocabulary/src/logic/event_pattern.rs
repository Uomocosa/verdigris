use crate::logic;

/// A pattern describing which past event a condition is about.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EventPattern {
    Cast {
        caster: logic::Players,
    },
    Died {
        subject: Box<logic::Filter>,
    },
    Count {
        of: Box<Self>,
        comparison: logic::Comparison,
    },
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
    use crate::PLAYER;
    use crate::card_text;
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
    }
}
