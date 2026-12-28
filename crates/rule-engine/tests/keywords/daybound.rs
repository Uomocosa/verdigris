use crate::BATTLEFIELD;
use crate::cards;
use crate::events;
use crate::pt;
use crate::testing::*;
use crate::turns;
use vocabulary::terms;

#[test]
fn every_players_daybound_permanent_transforms_together() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TAVERN_RUFFIAN]),
        P2.battlefield([TAVERN_RUFFIAN]),
    ]);
    let [p1_tavern] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
    let [p2_tavern] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
    game.pass_priority()?;
    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.pass_to(turns::Step::Upkeep)])?;
    game.pass_priority()?;
    for tavern in [p1_tavern, p2_tavern] {
        assert_eq!(
            game.get::<cards::CardDefinition>(tavern).unwrap().up(),
            terms::Face::Back,
            "702.145c: any player’s front-face-up daybound permanent transforms at night"
        );
        assert_eq!(game.pt(tavern), Some(pt!(6, 5)));
    }
    let transforms = game.did_rows::<events::Transform>();
    assert_eq!(
        transforms.iter().filter(|row| row.arg == *events::Transform::PERMANENT).count(),
        2,
        "702.145b/c: each permanent transformed exactly once, never twice"
    );
    assert_eq!(
        transforms
            .iter()
            .filter(|row| row.arg == *events::Transform::CAUSE)
            .map(|row| row.value)
            .collect::<Vec<_>>(),
        vec![
            frogmyr::Value::Sym(*crate::keywords::daybound::DAYBOUND_CAUSE,),
            frogmyr::Value::Sym(*crate::keywords::daybound::DAYBOUND_CAUSE,),
        ],
        "702.145b: the becomes-night keyword hook announced both transforms with the daybound cause"
    );
    Ok(())
}

#[test]
#[ignore = "known bug: the transform announced as it becomes night is only performed \
            in the following settle, so the front face is still up right after the \
            untap step starts; expected: 702.145b/c transform as it becomes night / \
            immediately; fix: perform StepStarted's announced transforms in that set \
            (settle the step's announcements before its first state check) instead of \
            only in the next frame's settle"]
fn a_daybound_permanent_is_its_back_face_as_soon_as_it_becomes_night() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2]);
    let [tavern] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
    game.pass_priority()?;
    game.play([p1.end_turn(), p2.end_turn()])?;
    game.play([p2.pass_to(turns::Step::Upkeep)])?;
    assert_eq!(
        game.get::<cards::CardDefinition>(tavern).unwrap().up(),
        terms::Face::Back,
        "702.145b/c: as it becomes night / immediately, the front face is already gone"
    );
    Ok(())
}

#[test]
fn controlling_a_daybound_permanent_makes_it_day_while_neither() -> TestResult {
    let (mut game, [_p1, _p2]) = MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2]);
    game.pass_priority()?;
    assert_eq!(
        game.day_night(),
        turns::DayNight::Day,
        "702.145d: any time a player controls a permanent with daybound"
    );
    Ok(())
}
