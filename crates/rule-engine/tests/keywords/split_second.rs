use crate::actions;
use crate::cards;
use crate::mana;
use crate::rules;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};

#[test]
fn split_second_prevents_non_mana_activations_but_allows_mana_abilities() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([KROSAN_GRIP]).battlefield([TUNDRA]).mana_pool(mana![2, G]),
        P2.battlefield([RULE_OF_LAW, DISOWNED_ANCESTOR, SCORN_BLADE_BERSERKER])
            .mana_pool(mana![1, B]),
    ]);
    let [grip] = game.player(p1).cards_in(HAND).exactly::<1>(KROSAN_GRIP)?;
    let [rule] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
    let [ancestor] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(DISOWNED_ANCESTOR)?;
    let [berserker] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(SCORN_BLADE_BERSERKER)?;
    let [tundra] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TUNDRA)?;

    game.play([p1.cast(grip).targeting(rule).pass_priority()])?;
    assert!(game.stack().has(KROSAN_GRIP));
    game.app.update();
    let legal = game.app.world().resource::<actions::LegalActions>().clone();
    assert!(
        !legal.actions.iter().any(|(action, legality)| {
            matches!(action, actions::Action::ActivateAbility { source, .. } if *source == *ancestor)
                && *legality == rules::Legality::Legal
        }),
        "702.61a: while split second is on the stack, the non-mana ability is not listed as activatable, got {:?}",
        legal.actions
    );

    let err = game.play([p2.activate_ability(ancestor.activated_ability())]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: ancestor.into()
        })
    );

    let err = game.play([p2.activate_ability(berserker.activated_ability())]).unwrap_err();
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: berserker.into()
        }),
        "702.61a: split second stops a non-mana activated ability with no timing restriction"
    );

    game.play([
        p2.pass_priority(),
        p1.activate_ability(tundra.mana_ability(cards::ManaType::from(cards::Color::Blue))),
    ])?;
    assert!(game.last_rejection().is_none());
    assert_eq!(game.mana_pool(p1), mana![U]);
    Ok(())
}
