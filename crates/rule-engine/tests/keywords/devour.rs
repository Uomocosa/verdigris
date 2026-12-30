use crate::HAND;
use crate::actions;
use crate::mana;
use crate::testing::*;

const TWO_DEVOUR_WURMS: Card = Card {
    name: TestCardName("Two Devour Wurms"),
    definition: || {
        use magic_vocabulary::prelude::*;
        cards::sorcery("Two Devour Wurms", cost![R]).spell(create(2, || {
            use crate::pt;
            magic_vocabulary::card_text::cards::token([RED])
                .creature(pt!(5, 5))
                .subtype(GOBLIN)
                .keyword(magic_vocabulary::keywords::devour(1))
        }))
    },
};

#[test]
fn devour_sacrificing_a_creature_enters_with_a_counter_per_creature() -> TestResult {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::PLUS_ONE_PLUS_ONE;
    use crate::counters;

    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([GRIZZLY_BEARS, SKY_SKIFF])
            .hand([GORGER_WURM, CAPRICHROME])
            .mana_pool(mana![3, 3, R, G, W]),
        P2,
    ]);
    let [wurm] = game.player(p1).cards_in(HAND).exactly::<1>(GORGER_WURM)?;
    let [devourer] = game.player(p1).cards_in(HAND).exactly::<1>(CAPRICHROME)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [skiff] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SKY_SKIFF)?;
    game.play([p1.cast(wurm).pass_priority(), p2.pass_priority()])?;

    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose creatures to devour");
    };
    assert_eq!(choice.player, p1.id);
    assert_eq!(choice.id, actions::ChoiceId("614.12a/sacrifice"));
    assert!(
        matches!(choice.among, actions::Candidates::Matching { .. }),
        "a plain creature() sacrifice goes through the general Matching candidates: {:?}",
        choice.among
    );
    game.play([p1.sacrifice([bears])])?;

    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GORGER_WURM)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    let on_stack = game
        .get::<crate::zones::LeftZone>(wurm)
        .map(|left| *left)
        .expect("the hand card's successor is the spell on the stack");
    assert_eq!(
        game.get::<crate::stack::EnteringChoicesMade>(on_stack)
            .map(|made| made.count(magic_vocabulary::terms::KeywordId("702.82/devour"), 0)),
        Some(1),
        "702.82b: the number sacrificed is recorded under the devour keyword id"
    );
    assert!(game.moved(bears).to(GRAVEYARD).of(p1));

    game.play([p1.cast(devourer).pass_priority(), p2.pass_priority()])?;
    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("expected P1 to choose artifacts to devour");
    };
    assert_eq!(choice.id, actions::ChoiceId("614.12a/sacrifice"));
    assert!(
        matches!(choice.among, actions::Candidates::Matching { .. }),
        "devour quality picks are Matching: {:?}",
        choice.among
    );
    game.play([p1.sacrifice([skiff])])?;
    assert_eq!(game.last_rejection().cloned(), None);
    let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CAPRICHROME)?;
    let mut expected = counters::Counters::default();
    expected.add(PLUS_ONE_PLUS_ONE, 1);
    assert_eq!(game.get::<counters::Counters>(entered), Some(expected));
    assert!(game.moved(skiff).to(GRAVEYARD).of(p1));
    Ok(())
}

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
