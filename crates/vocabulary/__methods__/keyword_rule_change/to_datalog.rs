use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;
use frogmyr::traits::to_datalog::ToDatalog;

use crate::datalog;
use crate::rules;

pub fn to_datalog(
    keyed: &rules::KeywordRuleChange,
    scope: &mut Scope,
) -> Result<Vec<Rule>, EngineError> {
    match &keyed.change.change {
        rules::Change::Restrict {
            holder,
            restriction,
        } => {
            let rules = ToDatalog::to_datalog(restriction, scope)?;
            let subject = match holder {
                rules::ArgRef::Arg(id) => scope.arg(**id),
                _ => {
                    return Err(EngineError::Untranslatable {
                        what: "Change::Restrict holder",
                    });
                }
            };
            let guard = Literal::Pos(Atom {
                rel: datalog::constants::HAS_KEYWORD,
                terms: vec![subject, Term::Val(Value::Sym(*keyed.keyword))],
            });
            Ok(rules
                .into_iter()
                .map(|mut rule| {
                    if rule.head.rel == datalog::constants::VIOLATES {
                        rule.body.insert(1, guard.clone());
                    }
                    rule
                })
                .collect())
        }
        rules::Change::AsThough { .. } => Err(EngineError::Untranslatable {
            what: "Change::AsThough",
        }),
        rules::Change::Allow { .. } => Err(EngineError::Untranslatable {
            what: "Change::Allow",
        }),
        rules::Change::Must => Err(EngineError::Untranslatable {
            what: "Change::Must",
        }),
        rules::Change::Skip { .. } => Err(EngineError::Untranslatable {
            what: "Change::Skip",
        }),
        rules::Change::Perform { .. } => Err(EngineError::Untranslatable {
            what: "Change::Perform",
        }),
        rules::Change::Set(_) => Err(EngineError::Untranslatable {
            what: "Change::Set",
        }),
        rules::Change::Increase(_) => Err(EngineError::Untranslatable {
            what: "Change::Increase",
        }),
        rules::Change::Decrease(_) => Err(EngineError::Untranslatable {
            what: "Change::Decrease",
        }),
        rules::Change::NoMaximum => Err(EngineError::Untranslatable {
            what: "Change::NoMaximum",
        }),
        rules::Change::Instead { .. } => Err(EngineError::Untranslatable {
            what: "Change::Instead",
        }),
        rules::Change::Hook { .. } => Err(EngineError::Untranslatable {
            what: "Change::Hook",
        }),
    }
}

#[cfg(test)]
mod tests {
    use frogmyr::EngineError;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::traits::to_datalog::ToDatalog;

    use crate::events;
    use crate::keywords;
    use crate::rules;
    use crate::rules::traits::event::Event;

    const FLYING: keywords::KeywordId = keywords::KeywordId("702.9/flying");

    #[test]
    fn test_usage() {
        let change = rules::RuleChange {
            target: rules::Target::event::<events::Attack>(),
            change: rules::Change::Restrict {
                holder: rules::ArgRef::ControllerOf(events::Attack::ATTACKER),
                restriction: rules::RestrictionId::rule("702.3b/defender")
                    .restriction(!rules::Condition::True),
            },
        };
        let keyed = rules::KeywordRuleChange::new(FLYING, change);
        let mut scope = Scope::new(*events::Attack::ID);
        scope.bind(events::Attack::ATTACKER.0, Term::Var("P"));
        assert_eq!(
            ToDatalog::to_datalog(&keyed, &mut scope),
            Err(EngineError::Untranslatable {
                what: "Change::Restrict holder"
            })
        );
    }
}
