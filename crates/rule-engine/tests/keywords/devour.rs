use crate::HAND;
use crate::actions;
use crate::mana;
use crate::testing::*;

const TWO_DEVOUR_WURMS: Card = Card {
    name: TestCardName("Two Devour Wurms"),
    definition: || {
        use vocabulary::prelude::*;
        cards::sorcery("Two Devour Wurms", cost![R]).spell(create(2, || {
            use crate::pt;
            vocabulary::card_text::cards::token([RED])
                .creature(pt!(5, 5))
                .subtype(GOBLIN)
                .keyword(vocabulary::keywords::devour(1))
        }))
    },
};

#[test]
fn two_devour_tokens_enter_together_with_nothing_to_sacrifice() -> TestResult {
    use crate::BATTLEFIELD;

    let (mut game, [p1, p2]) = MockGame::new([P1.hand([TWO_DEVOUR_WURMS]).mana_pool(mana![R]), P2]);
    let [spell] = game.player(p1).cards_in(HAND).exactly::<1>(TWO_DEVOUR_WURMS)?;
    game.play([p1.cast(spell).pass_priority(), p2.pass_priority()])?;
    for _ in 0..8 {
        if game.pending_choice().is_some() {
            game.act(p1, actions::Action::Choose(vec![]))?;
        }
        game.tick();
    }
    assert_eq!(
        game.player(p1).cards_in(BATTLEFIELD).count(),
        2,
        "702.82a: nothing is sacrificed, and both tokens enter"
    );
    Ok(())
}
