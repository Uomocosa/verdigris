use crate::datalog;
use crate::events;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;
use vocabulary::terms::ZoneName;

pub fn translate_pick_in_zone_of(
    answers: &rules::Rules,
    zone: ZoneName,
    set: rules::Players,
    context: events::AbilityContext,
) -> Result<Vec<Vec<Literal>>, datalog::TranslationError> {
    let untranslatable =
        || datalog::TranslationError::Untranslatable(rules::Condition::InZoneOf(zone, set));
    match set {
        rules::Players::You => {
            let holder = match answers.resolve(rules::ArgRef::from(rules::YOU), &context) {
                Some(rules::ArgValue::Entity(found)) => found,
                Some(rules::ArgValue::ObjectOrPlayer(found)) => found.entity(),
                Some(rules::ArgValue::Player(player)) => *player,
                _ => return Err(untranslatable()),
            };
            Ok(vec![vec![Literal::Pos(Atom {
                rel: datalog::Solver::IN_ZONE,
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Val(Value::Sym(datalog::Solver::zone_name(zone))),
                    Term::Val(Value::Entity(holder.to_bits())),
                ],
            })]])
        }
        rules::Players::All if matches!(zone, ZoneName::Exile | ZoneName::Stack) => {
            Ok(vec![datalog::Solver::shared_zone_literals(
                zone,
                datalog::Solver::X_VAR,
            )])
        }
        _ => Err(untranslatable()),
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;
    use frogmyr::Value;
    use vocabulary::terms::ZoneName;

    use super::translate_pick_in_zone_of;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS).unwrap();
        let context = events::AbilityContext {
            spell_or_ability: *bears,
        };
        game.read_rules(|answers, _| {
            assert_eq!(
                translate_pick_in_zone_of(
                    &answers.rules,
                    ZoneName::Graveyard,
                    rules::Players::You,
                    context,
                ),
                Ok(vec![vec![Literal::Pos(Atom {
                    rel: datalog::Solver::IN_ZONE,
                    terms: vec![
                        Term::Var(datalog::Solver::X_VAR),
                        Term::Val(Value::Sym("Graveyard")),
                        Term::Val(Value::Entity(p1.id.to_bits())),
                    ],
                })]])
            );
            assert_eq!(
                translate_pick_in_zone_of(
                    &answers.rules,
                    ZoneName::Hand,
                    rules::Players::All,
                    context,
                ),
                Err(datalog::TranslationError::Untranslatable(
                    rules::Condition::InZoneOf(ZoneName::Hand, rules::Players::All,)
                ))
            );
        })
        .unwrap();
    }
}
