#[cfg(test)]
use crate::BATTLEFIELD;
use crate::COMMAND_ZONE;
use crate::HAND;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;

#[test]
fn either_of_two_chosen_names_grants_haste() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.double_agenda(TEST_DOUBLE_AGENDA, ["Grizzly Bears", "Walking Corpse"])
            .hand([WALKING_CORPSE])
            .mana_pool(mana![1, B]),
        P2,
    ]);
    let [conspiracy] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(TEST_DOUBLE_AGENDA)?;
    let [corpse] = game.player(p1).cards_in(HAND).exactly::<1>(WALKING_CORPSE)?;

    game.play([p1.cast(corpse).pass_priority(), p2.pass_priority()])?;
    let [corpse] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WALKING_CORPSE)?;
    game.play([
        p1.turn_conspiracy_face_up(conspiracy).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([corpse]),
    ])?;
    assert!(
        game.is_attacking(corpse),
        "702.106f: each chosen name counts"
    );
    let _ = rules::Legality::Legal;
    Ok(())
}
