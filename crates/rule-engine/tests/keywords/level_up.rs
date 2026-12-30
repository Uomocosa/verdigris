use crate::actions;
use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::{BATTLEFIELD, HAND};
use magic_vocabulary::terms;

#[test]
fn level_up_puts_a_level_counter_on_resolution_but_is_refused_outside_sorcery_timing() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([TEST_LEVELER]).hand([LIGHTNING_BOLT]).mana_pool(mana![1, R]),
        P2,
    ]);
    let [leveler] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_LEVELER)?;
    let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(bolt).targeting(p2)])?;
    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: leveler.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: leveler.into()
        }),
        "702.87a: level up only as a sorcery, and the stack is not empty"
    );
    assert!(game.stack().has(LIGHTNING_BOLT));

    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.life(p2), 17);
    game.play([p1.activate_ability(leveler.activated_ability())])?;
    assert_eq!(game.last_rejection(), None);
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let mut counters = counters::Counters::default();
    counters.add(magic_vocabulary::LEVEL, 1);
    assert_eq!(game.get::<counters::Counters>(leveler), Some(counters));
    assert_eq!(game.mana_pool(p1), mana![]);
    Ok(())
}
