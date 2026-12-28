use frogmyr::{Facts, Term, Value};

use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::datalog;
use crate::events;
use crate::mana;
use crate::mtds::solver::history_facts;
use crate::testing::*;
use crate::turns;
use vocabulary::logic::Event;

#[test]
fn a_persist_return_is_not_a_second_burial() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
        P1.battlefield([SAFEHOLD_ELITE]),
        P2.active().hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [elite] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SAFEHOLD_ELITE)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
    game.play([
        p2.cast(murder).targeting(elite).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(elite).to(GRAVEYARD).of(p1));
    game.play([p2.pass_priority(), p1.pass_priority()])?;
    assert!(game.moved(elite).to(BATTLEFIELD).of(p1));
    assert!(
        game.did_rows::<events::PutCounters>().is_empty(),
        "614.1c/122.6: a persist counter is part of the return move, not a PutCounters event"
    );
    let (burials, return_zone) = game
        .read_rules(|answers, _legal| {
            let mut facts = Facts::default();
            history_facts(&answers.rules, p1.id, &mut facts);
            let history = answers.rules.history.single().expect("the game has a history");
            let return_seq = history
                .happened_rows
                .iter()
                .filter(|row| row.event == *events::MoveToZone::ID)
                .map(|row| row.seq)
                .max()
                .expect("the return was a move event");
            let burials = facts
                .matching(
                    &datalog::Solver::DID_PUT_INTO_GRAVEYARD,
                    &[
                        Term::Var("T"),
                        Term::Val(Value::Int(i64::from(return_seq))),
                        Term::Var("O"),
                        Term::Var(datalog::Solver::X_VAR),
                    ],
                )
                .len();
            let return_zone = history
                .was_rows
                .iter()
                .find(|was| was.seq == return_seq && was.characteristic == "Zone")
                .map(|was| was.value);
            (burials, return_zone)
        })
        .expect("rules are readable in a MockGame");
    assert_eq!(
        burials, 0,
        "700.4: returning to the battlefield is not a burial"
    );
    assert_eq!(
        return_zone,
        Some(Value::Sym("Graveyard")),
        "400.6/603.10a: the Zone an object moved from is the event's from, not its current zone"
    );
    Ok(())
}
