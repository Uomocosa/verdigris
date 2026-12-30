use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, EXILE, GRAVEYARD};
use magic_vocabulary::{CAT, ZOMBIE};

#[test]
fn embalm_exiles_the_cat_and_creates_a_white_zombie_cat_token_with_lifelink_and_no_mana_cost()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([P1.graveyard([SACRED_CAT]).mana_pool(mana![W]), P2]);
    let [cat] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(SACRED_CAT)?;

    game.play([p1.activate_ability(cat.activated_ability())])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.moved(cat).to(EXILE).of(p1));
    assert!(game.player(p1).cards_in(GRAVEYARD).has_no(SACRED_CAT));
    let [token] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SACRED_CAT)?;
    assert!(game.has::<cards::Token>(token));
    let definition = game.get::<cards::CardDefinition>(token).unwrap();
    assert_eq!(definition.name, "Sacred Cat".into());
    assert_eq!(definition.cost, cards::Mana::default());
    assert_eq!(
        game.get::<cards::EffectiveColors>(token).unwrap().to_vec(),
        vec![cards::Color::White]
    );
    assert!(definition.type_line.subtypes.contains(&CAT));
    assert!(definition.type_line.subtypes.contains(&ZOMBIE));
    assert_eq!(
        game.pt(token),
        Some(cards::PowerToughness {
            power: 1,
            toughness: 1,
        })
    );
    assert!(
        definition.keywords().any(|keyword| keyword == magic_vocabulary::keywords::lifelink()),
        "the token is a copy, so it keeps lifelink"
    );
    Ok(())
}
