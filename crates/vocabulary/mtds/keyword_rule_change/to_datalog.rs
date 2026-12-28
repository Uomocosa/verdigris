use crate::datalog;
use crate::logic;
use crate::terms;

use frogmyr::Atom;
use frogmyr::EngineError;
use frogmyr::Literal;
use frogmyr::Rule;
use frogmyr::Scope;
use frogmyr::Term;
use frogmyr::Value;
use frogmyr::traits::to_datalog::ToDatalog;

pub fn to_datalog(
    keyed: &logic::KeywordRuleChange,
    scope: &mut Scope,
) -> Result<Vec<Rule>, EngineError> {
    match &keyed.change.change {
        terms::Change::Restrict {
            holder,
            restriction,
        } => {
            let rules = ToDatalog::to_datalog(restriction, scope)?;
            let subject = match holder {
                terms::ArgRef::Arg(id) => scope.arg(**id),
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
        terms::Change::AsThough { .. } => Err(EngineError::Untranslatable {
            what: "Change::AsThough",
        }),
        terms::Change::Allow { .. } => Err(EngineError::Untranslatable {
            what: "Change::Allow",
        }),
        terms::Change::MustBlock { .. } => Err(EngineError::Untranslatable {
            what: "Change::MustBlock",
        }),
        terms::Change::MustAttack { .. } => Err(EngineError::Untranslatable {
            what: "Change::MustAttack",
        }),
        terms::Change::Must => Err(EngineError::Untranslatable {
            what: "Change::Must",
        }),
        terms::Change::Skip { .. } => Err(EngineError::Untranslatable {
            what: "Change::Skip",
        }),
        terms::Change::Perform { .. } => Err(EngineError::Untranslatable {
            what: "Change::Perform",
        }),
        terms::Change::Set(_) => Err(EngineError::Untranslatable {
            what: "Change::Set",
        }),
        terms::Change::Increase(_) => Err(EngineError::Untranslatable {
            what: "Change::Increase",
        }),
        terms::Change::Decrease(_) => Err(EngineError::Untranslatable {
            what: "Change::Decrease",
        }),
        terms::Change::CostIncrease { .. } => Err(EngineError::Untranslatable {
            what: "Change::CostIncrease",
        }),
        terms::Change::CostReduction { .. } => Err(EngineError::Untranslatable {
            what: "Change::CostReduction",
        }),
        terms::Change::MayPay { .. } => Err(EngineError::Untranslatable {
            what: "Change::MayPay",
        }),
        terms::Change::NoMaximum => Err(EngineError::Untranslatable {
            what: "Change::NoMaximum",
        }),
        terms::Change::Instead { .. } => Err(EngineError::Untranslatable {
            what: "Change::Instead",
        }),
        terms::Change::Modify { .. } => Err(EngineError::Untranslatable {
            what: "Change::Modify",
        }),
        terms::Change::Prevent { .. } => Err(EngineError::Untranslatable {
            what: "Change::Prevent",
        }),
        terms::Change::Hook { .. } => Err(EngineError::Untranslatable {
            what: "Change::Hook",
        }),
    }
}

#[cfg(test)]
mod tests {
    use crate::datalog;
    use crate::events;
    use crate::logic;
    use crate::logic::event::Event;
    use crate::terms;

    use frogmyr::EngineError;
    use frogmyr::Scope;
    use frogmyr::Term;
    use frogmyr::traits::to_datalog::ToDatalog;

    const FLYING: terms::KeywordId = terms::KeywordId("702.9/flying");

    #[test]
    fn test_usage() {
        let change = terms::RuleChange {
            target: terms::Target::event::<events::Attack>(),
            change: terms::Change::Restrict {
                holder: terms::ArgRef::ControllerOf(events::Attack::ATTACKER),
                restriction: logic::RestrictionId::rule("702.3b/defender")
                    .restriction(!logic::Condition::True),
            },
        };
        let keyed = logic::KeywordRuleChange::new(FLYING, change);
        let mut scope = Scope::new(*events::Attack::ID);
        scope.bind(
            *events::Attack::ATTACKER,
            Term::Var(datalog::constants::Y_VAR),
        );
        assert_eq!(
            ToDatalog::to_datalog(&keyed, &mut scope),
            Err(EngineError::Untranslatable {
                what: "Change::Restrict holder"
            })
        );
    }
}
