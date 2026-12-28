use crate::BATTLEFIELD;
use crate::actions;
use crate::counters;
use crate::testing::*;
use crate::turns;

#[test]
fn poisonous_creature_gives_poison_counters_when_its_combat_damage_trigger_resolves() -> TestResult
{
    let (mut game, [p1, p2]) =
        MockGame::new([P1.battlefield([VIRULENT_SLIVER, WOODLAND_CHANGELING]), P2]);
    let [sliver] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(VIRULENT_SLIVER)?;
    let [changeling] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(WOODLAND_CHANGELING)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([sliver, changeling]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
    ])?;

    assert_eq!(game.life(p2), 17);
    let instances: Vec<_> = game
        .pending_choice()
        .and_then(|choice| match choice {
            actions::Choice::Pick(pick) => pick.fixed().map(|set| set.iter().copied().collect()),
            _ => None,
        })
        .unwrap_or_default();
    assert_eq!(
        instances.len(),
        2,
        "603.3b: P1 orders both poisonous triggers"
    );
    game.play([p1.order_triggers([instances[0], instances[1]])])?;
    assert!(game.trigger_sources().contains(&sliver.into()));
    assert!(game.trigger_sources().contains(&changeling.into()));
    game.play([p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    let mut expected = counters::Counters::default();
    expected.add(counters::POISON, 2);
    assert_eq!(game.get::<counters::Counters>(p2), Some(expected));
    Ok(())
}
