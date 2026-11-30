use crate::legality;
use crate::rules;
use frogmyr::Atom;
use frogmyr::Rule;
use vocabulary::rules::traits::event::Event;

pub fn registry_rules<E: Event>(
    answers: &rules::Rules,
    event: &E,
    candidate: &Atom,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    program_rules: &mut Vec<Rule>,
    next_hold: &mut usize,
) -> Result<bool, legality::TranslationError> {
    let base = legality::DatalogLegality::registry_base::<E>();
    if base.is_empty() {
        return Ok(false);
    }
    program_rules.extend(base);
    for restriction in E::restrictions() {
        if !restriction.unwaivable {
            legality::DatalogLegality::waiver_rules(
                answers,
                event,
                restriction.id,
                candidate,
                card,
                holder,
                *E::ID,
                program_rules,
                next_hold,
            )?;
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use crate::HAND;
    use crate::events;
    use crate::legality;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use frogmyr::Atom;
    use frogmyr::Rel;
    use frogmyr::Term;
    use vocabulary::rules::traits::event::Event;

    use super::registry_rules;

    #[test]
    fn test_usage() {
        let (mut game, [p1, _p2]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        game.read_rules(|answers, _legal| {
            let event = events::Play {
                card: *forest,
                player: players::PlayerId(*p1),
            };
            let candidate = Atom {
                rel: Rel("candidate"),
                terms: vec![
                    Term::Var(legality::DatalogLegality::CARD_VAR),
                    Term::Var(legality::DatalogLegality::PLAYER_VAR),
                ],
            };
            let mut added = Vec::new();
            let mut next_hold = 0;
            assert!(
                registry_rules(
                    answers,
                    &event,
                    &candidate,
                    &rules::ArgRef::Arg(events::Play::CARD),
                    &rules::ArgRef::Arg(events::Play::PLAYER),
                    &mut added,
                    &mut next_hold,
                )
                .unwrap()
            );
            assert_eq!(
                added.iter().filter(|rule| *rule.head.rel == "violates").count(),
                events::Play::restrictions().len(),
                "one hand-written violates rule per Play restriction"
            );
            assert!(added.iter().any(|rule| *rule.head.rel == "candidate"));
        })
        .unwrap();
    }
}
