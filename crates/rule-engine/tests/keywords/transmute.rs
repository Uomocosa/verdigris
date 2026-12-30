use crate::actions;
use crate::events;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{GRAVEYARD, HAND, LIBRARY};
use magic_vocabulary::terms;

#[test]
fn transmute_discards_itself_searches_for_the_same_mana_value_and_shuffles() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([DIMIR_INFILTRATOR])
            .library([MOUNTAIN, GRIZZLY_BEARS, MOUNTAIN])
            .mana_pool(mana![1, U, B]),
        P2,
    ]);
    let [infiltrator] = game.player(p1).cards_in(HAND).exactly::<1>(DIMIR_INFILTRATOR)?;
    let [mountain_a, mountain_b] = game.player(p1).cards_in(LIBRARY).exactly::<2>(MOUNTAIN)?;
    let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(infiltrator.activated_ability())])?;
    game.tick();
    assert!(game.moved(infiltrator).to(GRAVEYARD).of(p1));
    assert!(game.stack().has_trigger(DIMIR_INFILTRATOR.trigger()));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();

    game.act(p1, actions::Action::Choose(vec![mountain_a.into()]))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::NotAllowed(mountain_a.into()),
        }),
        "a card with a different mana value cannot be found: {:?}",
        game.last_rejection()
    );
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "the Grizzly Bears (mana value 2, same as the discarded card) can be found: {:?}",
        game.last_rejection()
    );
    game.tick();
    game.tick();

    assert!(game.moved(bears).to(HAND).of(p1));
    assert!(
        game.did_rows::<events::Reveal>().iter().any(|row| {
            row.arg == *events::Reveal::CARDS
                && row.value == frogmyr::Value::Entity(bears.to_bits())
        }),
        "702.53a: 'search your library …, reveal that card, and put it into your hand'"
    );
    assert!(game.card(mountain_a).is_in(LIBRARY).of(p1));
    assert!(game.card(mountain_b).is_in(LIBRARY).of(p1));
    assert!(game.moved(infiltrator).to(GRAVEYARD).of(p1));
    assert!(
        !game.did_rows::<events::Shuffle>().is_empty(),
        "701.24: a shuffle happened"
    );

    let (mut upkeep, [p1, _p2]) = MockGame::builder().turn(1, turns::Step::Upkeep).players([
        P1.hand([DIMIR_INFILTRATOR]).library([GRIZZLY_BEARS]).mana_pool(mana![1, U, B]),
        P2,
    ]);
    let [infiltrator] = upkeep.player(p1).cards_in(HAND).exactly::<1>(DIMIR_INFILTRATOR)?;
    upkeep.act(
        p1,
        actions::Action::ActivateAbility {
            source: infiltrator.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    assert_eq!(
        upkeep.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: infiltrator.into()
        }),
        "702.53a: transmute only as a sorcery, not in the upkeep"
    );
    assert!(upkeep.stack().is_empty());
    assert!(upkeep.card(infiltrator).is_in(HAND).of(p1));
    Ok(())
}
