use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};
use magic_vocabulary::terms;

#[test]
fn cyclonus_cast_converted_enters_with_its_back_face_up() -> TestResult {
    let converted = terms::CastForm::BackFace(terms::KeywordId("702.162a/more-than-meets-the-eye"));
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CYCLONUS_THE_SABOTEUR]).mana_pool(mana![5, U, B]),
        P2,
    ]);
    let [cyclonus] = game.player(p1).cards_in(HAND).exactly::<1>(CYCLONUS_THE_SABOTEUR)?;
    game.assert_legal_actions_agree()?;

    game.play([p1.cast_in_form(cyclonus, converted)])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![],
        "702.162a: the converted cost was paid, not the printed mana cost"
    );
    let [on_stack] = game.stack().exactly::<1>(CYCLONUS_THE_SABOTEUR)?;
    game.read_rules(|answers, _legal| {
        let spell = answers.rules.characteristics(*on_stack, false);
        assert_eq!(
            &*spell.name, "Cyclonus, Cybertronian Fighter",
            "712.8c: the spell has only the characteristics of its back face"
        );
        assert_eq!(spell.power_toughness, Some(crate::pt!(5, 5)));
        assert_eq!(
            spell.mana_value, 4,
            "712.8c: its mana value is calculated using the mana cost of its front face"
        );
        assert!(
            spell.keywords.iter().any(|keyword| keyword.id.0 == "702.9/flying"),
            "712.8c: the back face's flying"
        );
    })
    .unwrap();
    let definition = game.get::<cards::CardDefinition>(*on_stack).unwrap();
    assert_eq!(
        definition.up(),
        terms::Face::Back,
        "712.11a: put on the stack with its back face up"
    );

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    let [fighter] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CYCLONUS_THE_SABOTEUR)?;
    let definition = game.get::<cards::CardDefinition>(*fighter).unwrap();
    assert_eq!(
        definition.up(),
        terms::Face::Back,
        "712.13: enters the battlefield with its back face up"
    );
    assert_eq!(&*definition.name, "Cyclonus, Cybertronian Fighter");
    assert_eq!(game.pt(fighter), Some(crate::pt!(5, 5)));
    game.assert_legal_actions_agree()?;
    Ok(())
}

#[test]
fn cyclonus_cast_normally_is_its_front_face() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([CYCLONUS_THE_SABOTEUR]).mana_pool(mana![2, U, B]),
        P2,
    ]);
    let [cyclonus] = game.player(p1).cards_in(HAND).exactly::<1>(CYCLONUS_THE_SABOTEUR)?;

    game.play([
        p1.cast(cyclonus).decline().pass_priority(),
        p2.pass_priority(),
    ])?;
    let [saboteur] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CYCLONUS_THE_SABOTEUR)?;
    let definition = game.get::<cards::CardDefinition>(*saboteur).unwrap();
    assert_eq!(
        definition.up(),
        terms::Face::Front,
        "712.11: a double-faced spell is cast with its front face up by default"
    );
    assert_eq!(&*definition.name, "Cyclonus, the Saboteur");
    assert_eq!(game.pt(saboteur), Some(crate::pt!(2, 5)));
    Ok(())
}
