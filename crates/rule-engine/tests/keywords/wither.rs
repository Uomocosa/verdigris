use crate::BATTLEFIELD;
use crate::DAMAGE_MARKED;
use crate::GRAVEYARD;
use crate::MINUS_ONE_MINUS_ONE;
use crate::RESOLUTION_CAUSE;
use crate::counters;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::testing::*;
use crate::turns;
use bevy::ecs::system::RunSystemOnce;

#[test]
fn wither_damage_puts_minus_one_minus_one_counters_instead_of_marking_damage() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([SICKLE_RIPPER]),
        P2.battlefield([GIANT_SPIDER]),
    ]);
    let [ripper] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SICKLE_RIPPER)?;
    let [spider] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GIANT_SPIDER)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([ripper]),
    ])?;
    game.play([
        p1.pass_to(turns::Step::DeclareBlockers),
        p2.pass_to(turns::Step::DeclareBlockers),
    ])?;
    game.play([p1.pass_priority(), p2.declare_blockers([(spider, ripper)])])?;
    game.play([
        p1.pass_to(turns::Step::CombatDamage),
        p2.pass_to(turns::Step::CombatDamage),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    let mut expected = counters::Counters::default();
    expected.add(MINUS_ONE_MINUS_ONE, 2);
    assert_eq!(game.get::<counters::Counters>(spider), Some(expected));
    assert_eq!(game.pt(spider), Some(crate::pt!(0, 2)));
    assert_eq!(game.damage(spider), 0);

    assert!(game.moved(ripper).to(GRAVEYARD).of(p1));
    game.app
        .world_mut()
        .run_system_once(move |answers: rules::Rules| {
            let damage = events::DealDamage {
                source: *ripper,
                recipient: *spider,
                amount: 2,
                cause: RESOLUTION_CAUSE,
            };
            assert!(answers.replaced(DAMAGE_MARKED, &damage).is_some());
            assert!(answers.eval_for_trigger(
                &rules::has_keyword(keywords::wither().id).of(events::DealDamage::SOURCE),
                &damage,
                None,
            ));
            assert!(
                !answers.eval(
                    &rules::has_keyword(keywords::wither().id).of(events::DealDamage::SOURCE),
                    &damage,
                    None,
                ),
                "603.10: a live question must not answer from the dead source's last-known wither"
            );
        })
        .unwrap();
    Ok(())
}
