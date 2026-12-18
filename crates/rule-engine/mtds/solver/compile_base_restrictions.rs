use crate::datalog;
use crate::datalog::traits::datalog_event::DatalogEvent;
use crate::rules;
use frogmyr::Atom;

pub fn compile_base_restrictions<E: DatalogEvent>(
    event: &E,
    candidate: &Atom,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    is_activation: bool,
) -> Result<(datalog::CompiledRestrictions, usize), datalog::TranslationError> {
    let mut compiled = Vec::new();
    let mut base_next = 0;
    for restriction in rules::Rules::base_restrictions::<E>() {
        let mut scratch = Vec::new();
        let mut scratch_next = base_next;
        #[rustfmt::skip]
        let shape = if is_activation { restriction.condition.clone() } else { restriction.condition.bind(event) };
        let root = datalog::Solver::translate_holds(
            &shape,
            card,
            holder,
            datalog::Solver::X_VAR,
            candidate,
            &mut scratch,
            &mut scratch_next,
        )?;
        base_next = scratch_next;
        compiled.push((restriction, scratch, root));
    }
    Ok((compiled, base_next))
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::datalog;
    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use frogmyr::Atom;
    use frogmyr::Rel;
    use frogmyr::Term;

    use super::compile_base_restrictions;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|_answers, _legal| {
            let event = events::Play {
                card: *forest,
                player: players::PlayerId(*p1),
            };
            let candidate = Atom {
                rel: Rel("candidate"),
                terms: vec![
                    Term::Var(datalog::Solver::X_VAR),
                    Term::Var(datalog::Solver::Y_VAR),
                ],
            };
            let (compiled, base_next) = compile_base_restrictions(
                &event,
                &candidate,
                &rules::ArgRef::Arg(events::Play::CARD),
                &rules::ArgRef::Arg(events::Play::PLAYER),
                false,
            )
            .unwrap();
            assert_eq!(compiled.first().map(|_| 1), Some(1));
            assert!(base_next > 0);
        })
        .unwrap();
    }
}
