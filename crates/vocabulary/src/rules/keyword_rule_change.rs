use atomic_delegate_macros::atomic_delegate;
use frogmyr::EngineError;
use frogmyr::Scope;
use frogmyr::traits::to_datalog::ToDatalog;

use crate::keywords;
use crate::rules;

/// A rule change paired with the keyword whose ability owns it.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeywordRuleChange {
    pub keyword: keywords::KeywordId,
    pub change: rules::RuleChange,
}

impl KeywordRuleChange {
    #[must_use]
    pub const fn new(keyword: keywords::KeywordId, change: rules::RuleChange) -> Self {
        Self { keyword, change }
    }
}

impl ToDatalog for KeywordRuleChange {
    type Output = Vec<frogmyr::Rule>;

    #[atomic_delegate(KeywordRuleChange, ToDatalog)]
    fn to_datalog(&self, scope: &mut Scope) -> Result<Self::Output, EngineError> {}
}

#[cfg(test)]
mod tests {
    use frogmyr::Atom;
    use frogmyr::EngineError;
    use frogmyr::Literal;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::Value;
    use frogmyr::traits::to_datalog::ToDatalog;

    use crate::datalog;
    use crate::events;
    use crate::keywords;
    use crate::rules;
    use crate::rules::traits::event::Event;

    use super::KeywordRuleChange;

    const FLYING: keywords::KeywordId = keywords::KeywordId("702.9/flying");

    #[test]
    fn test_usage() {
        let change = rules::RuleChange {
            target: rules::Target::event::<events::Attack>(),
            change: rules::Change::Restrict {
                holder: events::Attack::ATTACKER.into(),
                restriction: rules::RestrictionId::rule("702.3b/defender")
                    .restriction(!rules::Condition::True),
            },
        };
        let keyed = KeywordRuleChange::new(FLYING, change);
        let mut scope = Scope::new(*events::Attack::ID);
        scope.bind(events::Attack::ATTACKER.0, Term::Var("P"));
        let translated = ToDatalog::to_datalog(&keyed, &mut scope);
        let event = Term::Val(Value::from(*events::Attack::ID));
        let card = Term::Val(Value::from(rules::RestrictionId::rule("702.3b/defender")));
        let candidate = Literal::Pos(Atom {
            rel: datalog::constants::CANDIDATE,
            terms: vec![event, scope.subject(), scope.player()],
        });
        let guard = Literal::Pos(Atom {
            rel: datalog::constants::HAS_KEYWORD,
            terms: vec![Term::Var("P"), Term::Val(Value::Sym(*FLYING))],
        });
        let waived = Literal::Neg(Atom {
            rel: datalog::constants::WAIVED,
            terms: vec![event, scope.subject(), scope.player(), card],
        });
        let rule = frogmyr::Rule {
            head: Atom {
                rel: datalog::constants::VIOLATES,
                terms: vec![event, scope.subject(), scope.player(), card],
            },
            body: vec![candidate, guard, waived],
        };
        assert_eq!(translated, Ok(vec![rule]));
    }

    #[test]
    fn unsupported_changes_are_explicitly_untranslatable() {
        let change = rules::RuleChange {
            target: rules::Target::event::<events::Attack>(),
            change: rules::Change::Skip {
                when: rules::Condition::True,
            },
        };
        let keyed = KeywordRuleChange::new(FLYING, change);
        let mut scope = Scope::new(*events::Attack::ID);
        assert_eq!(
            ToDatalog::to_datalog(&keyed, &mut scope),
            Err(EngineError::Untranslatable {
                what: "Change::Skip"
            })
        );
    }
}
