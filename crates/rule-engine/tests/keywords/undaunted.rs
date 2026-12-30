#[cfg(test)]
use crate::BATTLEFIELD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;
use magic_vocabulary::cost;
use magic_vocabulary::keywords;
use magic_vocabulary::prelude::{all, creature, destroy};

#[test]
fn sublime_exhalation_costs_one_less_for_each_opponent() -> TestResult {
    const DOUBLE_DAUNT: Card = Card {
        name: TestCardName("Double Daunt"),
        definition: || {
            cards::sorcery("Double Daunt", cost![6, W])
                .keyword(keywords::undaunted())
                .keyword(keywords::undaunted())
                .spell(destroy(all(creature())))
        },
    };
    let (mut game, [p1, p2, p3]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS]).hand([SUBLIME_EXHALATION]).mana_pool(mana![4, W]),
        P2.battlefield([GRIZZLY_BEARS]),
        P3.battlefield([GRIZZLY_BEARS]),
    ]);
    let [exhalation] = game.player(p1).cards_in(HAND).exactly::<1>(SUBLIME_EXHALATION)?;
    game.play([
        p1.cast(exhalation),
        p1.pass_priority(),
        p2.pass_priority(),
        p3.pass_priority(),
    ])?;
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(GRIZZLY_BEARS)?;
    game.player(p2).cards_in(BATTLEFIELD).exactly::<0>(GRIZZLY_BEARS)?;
    game.player(p3).cards_in(BATTLEFIELD).exactly::<0>(GRIZZLY_BEARS)?;

    let (mut game, [p1, _p2]) =
        MockGame::new([P1.hand([SUBLIME_EXHALATION]).mana_pool(mana![4, W]), P2]);
    let [exhalation] = game.player(p1).cards_in(HAND).exactly::<1>(SUBLIME_EXHALATION)?;
    let err = game.play([p1.cast(exhalation)]).unwrap_err();
    let [exhalation_back] = game.player(p1).cards_in(HAND).exactly::<1>(SUBLIME_EXHALATION)?;
    assert_eq!(
        err.rejection(),
        Some(&actions::Rejected::CannotPay {
            spell: exhalation_back.into()
        }),
        "one opponent reduces {{6}}{{W}} only to {{5}}{{W}}"
    );
    assert_eq!(game.mana_pool(p1), mana![4, W]);

    let (mut game, [p1, _p2, _p3]) =
        MockGame::new([P1.hand([DOUBLE_DAUNT]).mana_pool(mana![2, W]), P2, P3]);
    let [daunt] = game.player(p1).cards_in(HAND).exactly::<1>(DOUBLE_DAUNT)?;
    game.play([p1.cast(daunt)])?;
    assert!(
        game.stack().has(DOUBLE_DAUNT),
        "702.125c: two undaunted instances each take {{2}} off {{6}}{{W}} with two opponents"
    );
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    Ok(())
}
