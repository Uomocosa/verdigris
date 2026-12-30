use frogmyr::Atom;
use frogmyr::Literal;
use frogmyr::Term;
use frogmyr::Value;

use crate::datalog;

pub fn translate_zone_is(zone: vocabulary::terms::ZoneName) -> Vec<Literal> {
    vec![Literal::Pos(Atom {
        rel: datalog::Solver::ZONE_NAME,
        terms: vec![
            Term::Var(datalog::Solver::Y_VAR),
            Term::Val(Value::Sym(datalog::Solver::zone_name(zone))),
        ],
    })]
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::RESOLUTION_CAUSE;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::EventKind;
    use crate::testing::SnapshotA;
    use crate::testing::TestResult;
    use crate::testing::datalog_derived;
    use crate::testing::sample;
    use crate::testing::snapshot_a;
    use crate::zones;
    use frogmyr::Value;

    use super::translate_zone_is;

    use frogmyr::Atom;
    use frogmyr::Literal;
    use frogmyr::Term;

    #[test]
    fn test_usage() {
        assert_eq!(
            translate_zone_is(zones::ZoneName::Battlefield),
            vec![Literal::Pos(Atom {
                rel: datalog::Solver::ZONE_NAME,
                terms: vec![
                    Term::Var(datalog::Solver::Y_VAR),
                    Term::Val(Value::Sym("Battlefield")),
                ],
            })]
        );
    }

    #[test]
    #[rustfmt::skip]
    fn interpreters_agree_on_zone_is_for_move_to_zone() -> TestResult {
        let SnapshotA { mut game, bears, p1, .. } = snapshot_a()?;
        let battlefield_zone = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let graveyard_zone = game.zone_entity(p1, GRAVEYARD).unwrap();
        let hand_zone = game.zone_entity(p1, HAND).unwrap();
        let sampled = sample(&rules::Condition::ZoneIs(zones::ZoneName::Battlefield));
        assert_eq!(sampled.event, EventKind::MoveToZone, "ZoneIs: the sample for this variant must be a MoveToZone condition");
        assert_eq!(sampled.known_gap, None, "ZoneIs: this agree kind has no known gap");
        let condition = sampled.condition;
        game.read_rules(|answers, _legal| {
            for (to, expected) in [(battlefield_zone, true), (graveyard_zone, false), (hand_zone, false)] {
                let event = events::MoveToZone { exiled_by: None, object: bears, to, from: Some(hand_zone), cause: RESOLUTION_CAUSE, counters: vec![], is_entering_tapped: false, enters_face: None, library_position: None, then: None };
                let rust = answers.rules.eval(&condition, &event, Some(bears));
                let (derived, root) = match datalog_derived::<events::MoveToZone>(answers, &event, p1.id, &condition) {
                    Ok(found) => found,
                    Err(error) => panic!("ZoneIs: datalog translation failed: {error:?}"),
                };
                let in_datalog = derived.contains(&root.rel, &[Value::Entity(bears.to_bits()), Value::Entity(to.to_bits())]);
                assert_eq!(rust, in_datalog, "ZoneIs: Rust and Datalog disagree for destination {to:?}");
                assert_eq!(rust, expected, "ZoneIs: unexpected value for destination {to:?}");
            }
        }).unwrap();
        Ok(())
    }
}
