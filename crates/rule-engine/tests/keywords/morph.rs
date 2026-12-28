use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;

#[test]
fn without_the_morph_cost_turning_face_up_is_not_listed_as_legal_and_is_refused() -> TestResult {
    let morph =
        vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3]), P2]);
    let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
    game.play([
        p1.cast_in_form(cavern, morph).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZOETIC_CAVERN)?;
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "cast face down"
    );
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "the cast cost was paid"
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
        "702.37e: pay that cost — without the mana it is not listed as legal, got {:?}",
        legal.actions
    );
    game.assert_legal_actions_agree()?;

    game.act(p1, actions::Action::TurnFaceUp(*on_battlefield))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotTurnFaceUp {
            permanent: *on_battlefield
        }),
        "702.37e: refused without the morph cost"
    );
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "still face down"
    );
    Ok(())
}

#[test]
fn a_face_down_permanent_without_a_morph_cost_cannot_be_turned_face_up() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([WIND_DRAKE]).hand([CYBER_CONVERSION]).mana_pool(mana![U, U, 2]),
        P2,
    ]);
    let [drake] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WIND_DRAKE)?;
    let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
    game.play([
        p1.cast(conversion).targeting(drake).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(
        game.has::<cards::FaceDown>(*drake),
        "turned face down by an effect"
    );
    assert_eq!(
        game.mana_pool(p1),
        mana![2],
        "mana left to (try to) pay with"
    );

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(
        !legal.actions.iter().any(|(action, _)| *action == actions::Action::TurnFaceUp(*drake)),
        "702.37e: no morph cost if it were face up, so not listed, got {:?}",
        legal.actions
    );

    game.act(p1, actions::Action::TurnFaceUp(*drake))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotTurnFaceUp { permanent: *drake }),
        "702.37e: it can’t be turned face up this way"
    );
    assert!(game.has::<cards::FaceDown>(*drake), "still face down");
    assert_eq!(game.mana_pool(p1), mana![2], "nothing was paid");
    Ok(())
}

#[test]
fn a_face_down_spell_on_the_stack_cannot_be_turned_face_up() -> TestResult {
    let morph =
        vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3, 2]), P2]);
    let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
    game.play([p1.cast_in_form(cavern, morph)])?;
    let [on_stack] = game.stack().exactly::<1>(ZOETIC_CAVERN)?;
    assert!(game.has::<cards::FaceDown>(*on_stack), "a face-down spell");

    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(
        !legal.actions.iter().any(|(action, _)| *action == actions::Action::TurnFaceUp(*on_stack)),
        "708.7: spells normally can’t be turned face up, got {:?}",
        legal.actions
    );
    game.act(p1, actions::Action::TurnFaceUp(*on_stack))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotTurnFaceUp {
            permanent: *on_stack
        })
    );
    assert!(
        game.has::<cards::FaceDown>(*on_stack),
        "still face down on the stack"
    );
    assert_eq!(game.mana_pool(p1), mana![2], "nothing was paid");
    Ok(())
}
