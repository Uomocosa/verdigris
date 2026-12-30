use crate::PLUS_ONE_PLUS_ONE;
use crate::actions;
use crate::cards;
use crate::counters;
use crate::mana;
use crate::stack;
use crate::testing::*;
use crate::{BATTLEFIELD, GRAVEYARD, HAND};
use magic_vocabulary::terms;

#[test]
fn reinforce_from_hand_discards_itself_and_puts_counters_on_target_on_resolution() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([BURRENTON_BOMBARDIER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![2, W]),
        P2,
    ]);
    let [bombardier] = game.player(p1).cards_in(HAND).exactly::<1>(BURRENTON_BOMBARDIER)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([p1.activate_ability(bombardier.activated_ability()).targeting(bears)])?;
    game.tick();

    assert!(game.last_rejection().is_none());
    assert!(game.stack().has_trigger(BURRENTON_BOMBARDIER.trigger()));
    assert!(game.moved(bombardier).to(GRAVEYARD).of(p1));
    assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);
    let [ability] = game.stack().exactly_trigger::<1>(BURRENTON_BOMBARDIER.trigger())?;
    assert!(game.get::<stack::UnpaidCost>(ability).is_none());
    assert_eq!(game.get::<stack::ChosenTarget>(ability).unwrap().0, *bears);

    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let mut counters = counters::Counters::default();
    counters.add(PLUS_ONE_PLUS_ONE, 2);
    assert_eq!(game.get::<counters::Counters>(bears), Some(counters));
    assert_eq!(game.pt(bears), Some(crate::pt!(4, 4)));
    Ok(())
}

#[test]
fn reinforce_cannot_be_activated_from_the_battlefield() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([BURRENTON_BOMBARDIER]).mana_pool(mana![2, W]),
        P2.battlefield([GRIZZLY_BEARS]),
    ]);
    let [bombardier] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BURRENTON_BOMBARDIER)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: bombardier.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: bombardier.into()
        })
    );
    assert!(game.stack().is_empty());
    Ok(())
}
