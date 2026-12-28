use crate::actions;
use crate::events;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, LIBRARY};

#[test]
fn transfigure_sacrifices_itself_searches_for_a_creature_of_the_same_mana_value_and_shuffles()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([FLESHWRITHER])
            .library([LEYLINE_OF_THE_VOID, MURK_DWELLERS, GRIZZLY_BEARS])
            .mana_pool(mana![1, B, B]),
        P2,
    ]);
    let [writher] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FLESHWRITHER)?;
    let [leyline] = game.player(p1).cards_in(LIBRARY).exactly::<1>(LEYLINE_OF_THE_VOID)?;
    let [dwellers] = game.player(p1).cards_in(LIBRARY).exactly::<1>(MURK_DWELLERS)?;
    let [bears] = game.player(p1).cards_in(LIBRARY).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(writher.activated_ability())])?;
    game.tick();
    assert!(game.moved(writher).to(GRAVEYARD).of(p1));
    assert!(game.stack().has_trigger(FLESHWRITHER.trigger()));
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.tick();
    game.tick();

    game.act(p1, actions::Action::Choose(vec![leyline.into()]))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::NotAllowed(leyline.into()),
        }),
        "a non-creature card cannot be found: {:?}",
        game.last_rejection()
    );
    game.act(p1, actions::Action::Choose(vec![bears.into()]))?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::NotAllowed(bears.into()),
        }),
        "a creature with a different mana value cannot be found: {:?}",
        game.last_rejection()
    );
    game.act(p1, actions::Action::Choose(vec![dwellers.into()]))?;
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "the Murk Dwellers (mana value 4, same as the sacrificed permanent) can be found: {:?}",
        game.last_rejection()
    );
    game.tick();
    game.tick();

    assert!(game.moved(dwellers).to(BATTLEFIELD).of(p1));
    assert!(game.card(leyline).is_in(LIBRARY).of(p1));
    assert!(game.card(bears).is_in(LIBRARY).of(p1));
    assert!(game.moved(writher).to(GRAVEYARD).of(p1));
    assert!(
        !game.did_rows::<events::Shuffle>().is_empty(),
        "701.24: a shuffle happened"
    );
    Ok(())
}
