use std::collections::HashMap;

use bevy::prelude::Entity;

use crate::rules;
use frogmyr::Atom;
use vocabulary::logic::event::Event;

use crate::datalog;

pub fn untranslated_waiver<E: Event>(
    answers: &rules::Rules,
    modifications: &rules::ModificationsCache<'_, '_, '_>,
    event: &E,
    id: rules::RestrictionId,
    card: &rules::ArgRef,
    holder: &rules::ArgRef,
    candidate: &Atom,
    proposal: Option<&HashMap<Entity, u32>>,
) -> bool {
    datalog::Solver::holder_changes(
        answers,
        modifications,
        event,
        rules::Target::Restriction(id),
    )
    .iter()
    .any(|change| match change {
        rules::Change::Allow { when, .. } => {
            let bound = when.bind(event);
            let mut scratch = Vec::new();
            let mut scratch_next = 0;
            let does_rust_hold = datalog::Solver::translate_holds(
                &bound,
                card,
                holder,
                datalog::Solver::X_VAR,
                candidate,
                &mut scratch,
                &mut scratch_next,
            )
            .is_err()
                && answers.eval_with_proposal(&bound, event, None, proposal, false);
            if does_rust_hold {
                bevy::log::trace!(
                    target: "verdigris::datalog::fallback",
                    restriction = %id,
                    condition = ?bound,
                    fact = "WAIVED",
                    "condition not translatable to Datalog; evaluated in Rust"
                );
            }
            does_rust_hold
        }
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::events;
    use crate::players;
    use crate::rules;
    use crate::testing::FOREST;
    use crate::testing::GARRUKS_COMPANION;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::turns;

    use super::untranslated_waiver;
    use crate::testing;

    #[test]
    fn test_usage() {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([FOREST]).battlefield([GARRUKS_COMPANION]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST).unwrap();
        let [companion] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GARRUKS_COMPANION).unwrap();
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([companion]),
        ])
        .unwrap();
        game.read_rules(|answers, _legal| {
            let play = events::Play {
                card: *forest,
                player: players::PlayerId(*p1),
            };
            assert!(!untranslated_waiver(
                &answers.rules,
                &rules::ModificationsCache::new(&answers.rules),
                &play,
                events::play::NOT_IN_HAND,
                &rules::ArgRef::Arg(events::Play::CARD),
                &rules::ArgRef::Arg(events::Play::PLAYER),
                &testing::play_candidate(),
                None,
            ));
            let strike = events::AssignCombatDamage {
                target: *p2,
                source: *companion,
                amount: 3,
            };
            let no_blockers = HashMap::new();
            assert!(!untranslated_waiver(
                &answers.rules,
                &rules::ModificationsCache::new(&answers.rules),
                &strike,
                events::assign_combat_damage::NOT_A_BLOCKER,
                &rules::ArgRef::Arg(events::AssignCombatDamage::SOURCE),
                &rules::ArgRef::Arg(events::AssignCombatDamage::SOURCE),
                &testing::play_candidate(),
                None,
            ));
            assert!(untranslated_waiver(
                &answers.rules,
                &rules::ModificationsCache::new(&answers.rules),
                &strike,
                events::assign_combat_damage::NOT_A_BLOCKER,
                &rules::ArgRef::Arg(events::AssignCombatDamage::SOURCE),
                &rules::ArgRef::Arg(events::AssignCombatDamage::SOURCE),
                &testing::play_candidate(),
                Some(&no_blockers),
            ));
        })
        .unwrap();
    }
}
