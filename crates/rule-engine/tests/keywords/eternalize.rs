use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD};
use magic_vocabulary::{CAT, ZOMBIE};

#[test]
fn eternalize_exiles_the_pouncer_and_creates_a_black_4_4_zombie_cat_token_with_double_strike_and_no_mana_cost()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.graveyard([ADORNED_POUNCER]).mana_pool(mana![3, W, W]),
        P2,
    ]);
    let [pouncer] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ADORNED_POUNCER)?;

    game.play([p1.activate_ability(pouncer.activated_ability())])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.moved(pouncer).to(EXILE).of(p1));
    assert!(game.player(p1).cards_in(GRAVEYARD).has_no(ADORNED_POUNCER));
    let [token] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ADORNED_POUNCER)?;
    assert!(game.has::<cards::Token>(token));
    let definition = game.get::<cards::CardDefinition>(token).unwrap();
    assert_eq!(definition.name, "Adorned Pouncer".into());
    assert_eq!(definition.cost, cards::Mana::default());
    assert_eq!(
        game.get::<cards::EffectiveColors>(token).unwrap().to_vec(),
        vec![cards::Color::Black]
    );
    assert!(definition.type_line.subtypes.contains(&CAT));
    assert!(definition.type_line.subtypes.contains(&ZOMBIE));
    assert_eq!(
        game.pt(token),
        Some(cards::PowerToughness {
            power: 4,
            toughness: 4,
        })
    );
    assert!(
        definition.keywords().any(|keyword| keyword == magic_vocabulary::keywords::double_strike()),
        "the token is a copy, so it keeps double strike"
    );
    Ok(())
}
