use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;

#[test]
fn without_the_disguise_cost_turning_face_up_is_not_listed_as_legal_and_is_refused() -> TestResult {
    let disguise = magic_vocabulary::terms::CastForm::FaceDown(magic_vocabulary::terms::KeywordId(
        "702.168a/disguise",
    ));
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![3]), P2]);
    let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
    game.play([
        p1.cast_in_form(alley, disguise).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "cast face down"
    );
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "the disguise cast cost was paid"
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
        "702.168d: pay that cost \u{2014} without the mana it is not listed as legal, got {:?}",
        legal.actions
    );
    game.assert_legal_actions_agree()?;

    game.act(p1, actions::Action::TurnFaceUp(*on_battlefield))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotTurnFaceUp {
            permanent: *on_battlefield
        }),
        "702.168d: refused without the disguise cost"
    );
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "still face down"
    );
    Ok(())
}

#[test]
fn alley_assailant_cast_face_down_has_ward_and_its_turn_up_trigger_resolves() -> TestResult {
    let disguise = magic_vocabulary::terms::CastForm::FaceDown(magic_vocabulary::terms::KeywordId(
        "702.168a/disguise",
    ));
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![3, 4, B, B]), P2]);
    let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
    game.play([p1.cast_in_form(alley, disguise)])?;
    let [on_stack] = game.stack().exactly::<1>(ALLEY_ASSAILANT)?;
    assert!(
        game.has::<cards::FaceDown>(*on_stack),
        "702.168b: face down on the stack"
    );
    game.read_rules(|answers, _legal| {
        let spell = answers.rules.characteristics(*on_stack, false);
        assert!(spell.name.is_empty(), "702.168a: no name on the stack");
        assert_eq!(
            spell.power_toughness,
            Some(crate::pt!(2, 2)),
            "702.168a: 2/2 on the stack"
        );
        assert_eq!(spell.mana_value, 0, "702.168a: no mana cost on the stack");
        assert!(
            spell.keywords.contains(&magic_vocabulary::keywords::ward(magic_vocabulary::cost![
                2
            ])),
            "702.168a: ward {{2}} on the stack, got {:?}",
            spell.keywords
        );
    })
    .unwrap();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "cast face down"
    );
    assert_eq!(
        game.pt(on_battlefield),
        Some(crate::pt!(2, 2)),
        "708.2a: 2/2 face down"
    );
    assert!(
        !game.is_tapped(*on_battlefield),
        "708.3: \"enters tapped\" is text a face-down permanent does not have"
    );
    game.read_rules(|answers, _legal| {
        let permanent = answers.rules.characteristics(*on_battlefield, false);
        assert!(permanent.name.is_empty(), "702.168a: no name face down");
        assert!(
            permanent.subtypes.listed.is_empty(),
            "702.168a: no subtypes face down"
        );
        assert!(
            permanent.keywords.contains(&magic_vocabulary::keywords::ward(
                magic_vocabulary::cost![2]
            )),
            "702.168a: ward {{2}} on the battlefield, got {:?}",
            permanent.keywords
        );
    })
    .unwrap();

    game.play([p1.turn_face_up(on_battlefield)])?;
    assert!(game.last_rejection().is_none(), "702.168d: accepted");
    assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
    assert_eq!(
        game.pt(on_battlefield),
        Some(crate::pt!(3, 3)),
        "printed 3/3 face up"
    );
    game.read_rules(|answers, _legal| {
        let permanent = answers.rules.characteristics(*on_battlefield, false);
        assert_eq!(
            &*permanent.name, "Alley Assailant",
            "702.168d: normal characteristics again"
        );
        assert!(
            !permanent.keywords.contains(&magic_vocabulary::keywords::ward(
                magic_vocabulary::cost![2]
            )),
            "708.2a: the listed ward {{2}} ends when turned face up, got {:?}",
            permanent.keywords
        );
    })
    .unwrap();
    assert_eq!(
        game.stack().count(),
        1,
        "603.3: the turned-face-up trigger is on the stack"
    );
    assert_eq!(game.life(p1), 20, "the trigger has not resolved yet");
    assert_eq!(game.life(p2), 20, "the trigger has not resolved yet");

    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.life(p2),
        17,
        "702.168d trigger: target opponent loses 3 life"
    );
    assert_eq!(game.life(p1), 23, "702.168d trigger: you gain 3 life");
    Ok(())
}

#[test]
fn bubble_smuggler_turned_face_up_puts_four_plus_one_plus_one_counters_on_it() -> TestResult {
    let disguise = magic_vocabulary::terms::CastForm::FaceDown(magic_vocabulary::terms::KeywordId(
        "702.168a/disguise",
    ));
    let (mut game, [p1, p2]) =
        MockGame::new([P1.hand([BUBBLE_SMUGGLER]).mana_pool(mana![3, 5, U]), P2]);
    let [smuggler] = game.player(p1).cards_in(HAND).exactly::<1>(BUBBLE_SMUGGLER)?;
    game.play([
        p1.cast_in_form(smuggler, disguise).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BUBBLE_SMUGGLER)?;
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "cast face down"
    );

    game.play([p1.turn_face_up(on_battlefield)])?;
    assert!(game.last_rejection().is_none(), "702.168d: accepted");
    assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
    assert_eq!(
        game.get::<crate::counters::Counters>(on_battlefield)
            .map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
        Some(4),
        "708.11: As this creature is turned face up, put four +1/+1 counters on it"
    );
    assert_eq!(
        game.pt(on_battlefield),
        Some(crate::pt!(6, 5)),
        "printed 2/1 plus four +1/+1 counters"
    );
    Ok(())
}
