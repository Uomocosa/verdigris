use crate::events;
use crate::legality;
use crate::legality_rules;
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
    if E::ID == events::Play::ID {
        program_rules.extend(legality_rules::r305_1_play::r305_1_play());
        program_rules.extend(legality_rules::r305_2_land_plays::r305_2_land_plays());
        program_rules.extend(legality_rules::r305_3_own_turn::r305_3_own_turn());
    } else if E::ID == events::Cast::ID {
        program_rules.extend(legality_rules::r601_2a_cast::r601_2a_cast());
    } else if E::ID == events::Attack::ID {
        program_rules
            .extend(legality_rules::r508_1a_declare_attackers::r508_1a_declare_attackers());
    } else if E::ID == events::DeclareBlocker::ID {
        program_rules.extend(legality_rules::r509_1a_declare_blockers::r509_1a_declare_blockers());
    } else {
        return Ok(false);
    }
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
