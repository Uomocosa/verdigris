use crate::BATTLEFIELD;
use crate::EXILE;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::stack;
use crate::testing::*;
use crate::turns;
use crate::zones;

#[test]
fn a_decayed_attacker_is_sacrificed_when_the_end_of_combat_step_begins() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([DECAYED_ZOMBIE_TOKEN]), P2]);
    let [zombie] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DECAYED_ZOMBIE_TOKEN)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([zombie]),
    ])?;
    assert!(game.trigger_sources().contains(&zombie.into()));

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.pass_priority()?;
    assert!(game.card(zombie).is_in(BATTLEFIELD).of(p1));
    let before = game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count());
    assert_eq!(before, 1);

    game.play([
        p1.pass_to(turns::Step::EndOfCombat),
        p2.pass_to(turns::Step::EndOfCombat),
    ])?;
    assert!(game.card(zombie).is_in(BATTLEFIELD).of(p1));

    game.pass_priority()?;
    assert!(game.trigger_sources().contains(&zombie.into()));
    game.play([p2.pass_priority(), p1.pass_priority()])?;

    let rows = game.did_rows::<events::Sacrifice>();
    assert!(
        rows.iter().any(|row| row.arg == *events::Sacrifice::PERMANENT
            && row.value == frogmyr::Value::Entity((*zombie).to_bits())),
        "the decayed attacker was sacrificed when the end of combat step began"
    );
    assert!(
        !game.card(zombie).is_in(BATTLEFIELD).of(p1)
            && !game.card(zombie).is_in(GRAVEYARD).of(p1)
            && !game.card(zombie).is_in(HAND).of(p1)
            && !game.card(zombie).is_in(EXILE).of(p1)
            && !game.has::<zones::InZone>(zombie),
        "704.5d: a sacrificed token ceases to exist, so it is in no zone"
    );
    let rows = game.did_rows::<events::Sacrifice>();
    let sequences: std::collections::BTreeSet<u32> = rows.iter().map(|row| row.seq).collect();
    assert_eq!(sequences.len(), 1);
    let sacrifices: Vec<_> =
        rows.iter().filter(|row| row.arg == *events::Sacrifice::PERMANENT).collect();
    assert_eq!(sacrifices.len(), 1);
    assert_eq!(
        sacrifices[0].value,
        frogmyr::Value::Entity((*zombie).to_bits())
    );
    let after = game.with_query::<&stack::DelayedTrigger, _>(|found| found.iter().count());
    assert_eq!(after, 0);
    Ok(())
}

#[test]
fn a_decayed_creature_cant_block() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]),
        P2.battlefield([DECAYED_ZOMBIE_TOKEN]),
    ]);
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [zombie] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DECAYED_ZOMBIE_TOKEN)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([bears]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
        p1.pass_priority(),
    ])?;
    let assignments = vec![actions::BlockAssignment {
        blocker: zombie.into(),
        attacker: bears.into(),
    }];
    game.act(p2, actions::Action::DeclareBlockers(assignments.clone()))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotBlock {
            assignments,
            why: vec![actions::DeclarationWhy {
                creature: Some(zombie.into()),
                why: rules::Why::Restriction(keywords::decayed::CANT_BLOCK),
            }],
        })
    );
    Ok(())
}
