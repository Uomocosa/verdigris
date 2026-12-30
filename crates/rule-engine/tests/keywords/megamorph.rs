use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;

#[test]
fn without_the_megamorph_cost_turning_face_up_is_not_listed_as_legal_and_is_refused() -> TestResult
{
    let megamorph = magic_vocabulary::terms::CastForm::FaceDown(
        magic_vocabulary::terms::KeywordId("702.37b/megamorph"),
    );
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([AINOK_SURVIVALIST]).mana_pool(mana![3]), P2]);
    let [ainok] = game.player(p1).cards_in(HAND).exactly::<1>(AINOK_SURVIVALIST)?;
    game.play([
        p1.cast_in_form(ainok, megamorph).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AINOK_SURVIVALIST)?;
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "cast face down"
    );

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(
        legal.actions.contains(&(
            actions::Action::TurnFaceUp(*on_battlefield),
            rules::Legality::Illegal(vec![rules::Why::Restriction(
                events::turn_face_up::CANNOT_PAY
            )]),
        )),
        "702.37b: pay its megamorph cost \u{2014} without the mana it is not listed as legal, got {:?}",
        legal.actions
    );
    game.assert_legal_actions_agree()?;

    game.act(p1, actions::Action::TurnFaceUp(*on_battlefield))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotTurnFaceUp {
            permanent: *on_battlefield
        }),
        "702.37b: refused without the megamorph cost"
    );
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "still face down"
    );
    Ok(())
}

#[test]
fn ainok_survivalist_turned_face_up_for_its_megamorph_cost_has_a_counter_before_its_trigger_resolves()
-> TestResult {
    let megamorph = magic_vocabulary::terms::CastForm::FaceDown(
        magic_vocabulary::terms::KeywordId("702.37b/megamorph"),
    );
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([AINOK_SURVIVALIST]).mana_pool(mana![3, 1, G]),
        P2.battlefield([RULE_OF_LAW]),
    ]);
    let [ainok] = game.player(p1).cards_in(HAND).exactly::<1>(AINOK_SURVIVALIST)?;
    let [rule_of_law] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
    game.play([
        p1.cast_in_form(ainok, megamorph).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AINOK_SURVIVALIST)?;
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "cast face down"
    );
    assert_eq!(
        game.pt(on_battlefield),
        Some(crate::pt!(2, 2)),
        "702.37b: 2/2 face down"
    );

    game.play([p1.turn_face_up(on_battlefield)])?;
    assert!(
        game.last_rejection().is_none(),
        "702.37b: accepted for its megamorph cost"
    );
    assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
    assert_eq!(
        game.get::<crate::counters::Counters>(on_battlefield)
            .map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(1),
        "702.37b: one +1/+1 counter the moment it is face up, before its trigger resolves"
    );
    assert_eq!(
        game.pt(on_battlefield),
        Some(crate::pt!(3, 2)),
        "702.37b: printed 2/1 plus the megamorph counter"
    );
    assert_eq!(
        game.stack().count(),
        1,
        "603.3: the turned-face-up trigger is on the stack"
    );
    assert!(
        game.player(p2).cards_in(BATTLEFIELD).has(RULE_OF_LAW),
        "the trigger has not resolved yet"
    );

    game.play([TestPlayerActions::of(p1).targeting(rule_of_law)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        game.player(p2).cards_in(GRAVEYARD).has(RULE_OF_LAW),
        "Ainok Survivalist: when this creature is turned face up, destroy target artifact or enchantment an opponent controls"
    );
    Ok(())
}
