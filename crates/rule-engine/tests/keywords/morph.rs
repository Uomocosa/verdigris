use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::events;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::turns;

#[test]
fn without_the_morph_cost_turning_face_up_is_not_listed_as_legal_and_is_refused() -> TestResult {
    let morph = magic_vocabulary::terms::CastForm::FaceDown(magic_vocabulary::terms::KeywordId(
        "702.37a/morph",
    ));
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
fn zoetic_cavern_cast_face_down_is_a_face_down_creature_spell() -> TestResult {
    let morph = magic_vocabulary::terms::CastForm::FaceDown(magic_vocabulary::terms::KeywordId(
        "702.37a/morph",
    ));
    let (mut game, [p1, p2]) = MockGame::new([P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3, 2]), P2]);
    let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
    game.play([p1.cast_in_form(cavern, morph)])?;
    let [on_stack] = game.stack().exactly::<1>(ZOETIC_CAVERN)?;
    assert_eq!(game.mana_pool(p1), mana![2], "702.37a: morph cost was paid");
    assert!(
        game.has::<cards::FaceDown>(*on_stack),
        "708.4: turned face down before the stack"
    );
    game.read_rules(|answers, _legal| {
        assert_eq!(answers.rules.announced_form(*on_stack), morph);
        let spell = answers.rules.characteristics(*on_stack, false);
        assert_eq!(
            spell.types,
            vec![cards::CardType::Creature],
            "708.4: a creature spell"
        );
        assert!(spell.name.is_empty(), "702.37a: no name");
        assert_eq!(
            spell.subtypes,
            cards::Subtypes::EMPTY,
            "702.37a: no subtypes"
        );
        assert!(spell.colors.is_empty(), "702.37a: no colour");
        assert_eq!(spell.mana_value, 0, "702.37a: no mana cost");
        assert_eq!(spell.power_toughness, Some(crate::pt!(2, 2)));
        assert!(
            spell.activated_abilities.is_empty(),
            "702.37a: no text on the stack spell"
        );
        assert!(spell.spell_ability.is_none(), "708.2: no targets");
    })
    .unwrap();
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZOETIC_CAVERN)?;
    assert!(
        game.has::<cards::FaceDown>(*on_battlefield),
        "708.4: the permanent it becomes is face down"
    );
    assert_eq!(game.pt(on_battlefield), Some(crate::pt!(2, 2)));
    game.read_rules(|answers, _legal| {
        let permanent = answers.rules.characteristics(*on_battlefield, false);
        assert_eq!(permanent.types, vec![cards::CardType::Creature]);
        assert!(permanent.name.is_empty(), "702.37a: no name");
        assert_eq!(permanent.mana_value, 0, "702.37a: no mana cost");
    })
    .unwrap();
    game.play([p1.turn_face_up(on_battlefield)])?;
    assert_eq!(
        game.mana_pool(p1),
        cards::ManaPool::EMPTY,
        "702.37e: the morph cost was paid to turn it face up"
    );
    assert!(
        game.last_rejection().is_none(),
        "702.37e: turn face up accepted"
    );
    assert!(
        !game.has::<cards::FaceDown>(*on_battlefield),
        "702.37e: the morph effect ends, face up"
    );
    assert_eq!(
        game.pt(on_battlefield),
        None,
        "702.37e: a land again, no P/T"
    );
    game.read_rules(|answers, _legal| {
        let permanent = answers.rules.characteristics(*on_battlefield, false);
        assert_eq!(permanent.types, vec![cards::CardType::Land]);
        assert_eq!(&*permanent.name, "Zoetic Cavern");
    })
    .unwrap();
    Ok(())
}

#[test]
fn a_face_down_cast_must_obey_creature_spell_timing() -> TestResult {
    let morph = magic_vocabulary::terms::CastForm::FaceDown(magic_vocabulary::terms::KeywordId(
        "702.37a/morph",
    ));
    let (mut game, [p1, p2]) = MockGame::builder()
        .turn(2, turns::Step::PrecombatMain)
        .players([P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3]), P2.active()]);
    let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
    game.play([p2.pass_priority()])?;
    let err = game.play([p1.cast_in_form(cavern, morph)]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotCast {
            spell: cavern.into()
        }),
        "702.37c: effects that would apply to casting a creature spell apply (601.3e)"
    );
    assert!(game.card(cavern).is_in(HAND).of(p1));
    assert_eq!(game.mana_pool(p1), mana![3]);
    Ok(())
}
