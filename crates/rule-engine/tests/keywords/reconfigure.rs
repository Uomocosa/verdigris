use crate::BATTLEFIELD;
use crate::GRAVEYARD;
use crate::HAND;
use crate::actions;
use crate::cards;
use crate::effects;
use crate::events;
use crate::mana;
use crate::testing::*;
use bevy::ecs::system::RunSystemOnce;
use magic_vocabulary::terms;

#[test]
fn unattached_a_reconfigure_equipment_is_a_creature_again_with_its_printed_characteristics()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R, R]),
        P2,
    ]);
    let [rabbit_battery] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
            .targeting(bears),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(!game.has::<cards::Creature>(rabbit_battery));

    game.play([p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(1)))])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.last_rejection().is_none());
    assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
    assert!(game.has::<cards::Creature>(rabbit_battery));
    assert_eq!(game.pt(rabbit_battery), Some(crate::pt!(1, 1)));
    assert!(
        game.get::<cards::EffectiveSubtypes>(rabbit_battery)
            .is_some_and(|subtypes| subtypes.contains(magic_vocabulary::RABBIT)),
        "702.151b: unattached, it has its printed creature subtype again"
    );
    assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
    assert_eq!(
        game.did_rows::<events::Detach>()
            .iter()
            .filter(|row| row.arg == *events::Detach::OBJECT)
            .count(),
        1,
        "701.3d: exactly one Detach happened"
    );
    Ok(())
}

#[test]
fn the_unattach_half_cannot_be_activated_while_unattached() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
        P2,
    ]);
    let [rabbit_battery] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: rabbit_battery.into(),
            ability: terms::AbilityIndex(1),
        },
    )?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::CannotActivateAbility {
            permanent: rabbit_battery.into()
        })
    );
    assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
    Ok(())
}

#[test]
fn when_the_host_dies_the_reconfigure_equipment_becomes_a_creature_again() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
        P2.hand([MURDER]).mana_pool(mana![1, B, B]),
    ]);
    let [rabbit_battery] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

    game.play([
        p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
            .targeting(bears),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(!game.has::<cards::Creature>(rabbit_battery));

    game.play([
        p1.pass_priority(),
        p2.cast(murder).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;

    assert!(game.moved(bears).to(GRAVEYARD).of(p1));
    assert!(game.card(rabbit_battery).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
    assert!(game.has::<cards::Creature>(rabbit_battery));
    assert_eq!(game.pt(rabbit_battery), Some(crate::pt!(1, 1)));
    assert!(
        game.get::<cards::EffectiveSubtypes>(rabbit_battery)
            .is_some_and(|subtypes| subtypes.contains(magic_vocabulary::RABBIT))
    );
    Ok(())
}

#[test]
fn reconfiguring_straight_to_another_creature_ends_one_effect_and_starts_another() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS, GRIZZLY_BEARS]).mana_pool(mana![R, R]),
        P2,
    ]);
    let [rabbit_battery] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
    let [bears_1, bears_2] = game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

    game.play([
        p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
            .targeting(bears_1),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(game.pt(bears_1), Some(crate::pt!(3, 3)));
    assert!(!game.has::<cards::Creature>(rabbit_battery));

    game.play([p1
        .activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
        .targeting(bears_2)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;

    assert!(game.last_rejection().is_none());
    assert_eq!(
        game.get::<cards::Enchanting>(rabbit_battery),
        Some(cards::Enchanting(*bears_2))
    );
    assert!(!game.has::<cards::Creature>(rabbit_battery));
    assert_eq!(game.pt(rabbit_battery), None);
    assert_eq!(game.pt(bears_1), Some(crate::pt!(2, 2)));
    assert_eq!(game.pt(bears_2), Some(crate::pt!(3, 3)));
    Ok(())
}

#[test]
fn an_equipment_on_a_host_that_stops_being_a_creature_becomes_unattached() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R, R]),
        P2,
    ]);
    let [rabbit_1, rabbit_2] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(RABBIT_BATTERY)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.activate_ability(rabbit_1.activated_ability_at(terms::AbilityIndex(0)))
            .targeting(rabbit_2),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert_eq!(
        game.get::<cards::Enchanting>(rabbit_1),
        Some(cards::Enchanting(*rabbit_2))
    );
    assert!(!game.has::<cards::Creature>(rabbit_1));

    game.play([
        p1.activate_ability(rabbit_2.activated_ability_at(terms::AbilityIndex(0))).targeting(bears),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(
        game.get::<cards::Enchanting>(rabbit_2),
        Some(cards::Enchanting(*bears))
    );
    assert!(!game.has::<cards::Creature>(rabbit_2));
    assert_eq!(
        game.get::<cards::Enchanting>(rabbit_1),
        None,
        "301.5c/704.5n: an Equipment attached to a permanent that is not a creature becomes unattached"
    );
    assert!(game.has::<cards::Creature>(rabbit_1));
    assert_eq!(game.pt(rabbit_1), Some(crate::pt!(1, 1)));
    assert_eq!(game.pt(bears), Some(crate::pt!(3, 3)));
    Ok(())
}

#[test]
fn when_the_host_is_returned_to_hand_the_reconfigure_equipment_is_a_creature_again() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
        P2.hand([UNSUMMON]).mana_pool(mana![U]),
    ]);
    let [rabbit_battery] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [unsummon] = game.player(p2).cards_in(HAND).exactly::<1>(UNSUMMON)?;

    game.play([
        p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
            .targeting(bears),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(!game.has::<cards::Creature>(rabbit_battery));

    game.play([
        p1.pass_priority(),
        p2.cast(unsummon).targeting(bears).pass_priority(),
        p1.pass_priority(),
    ])?;

    assert!(game.moved(bears).to(HAND).of(p1));
    assert!(game.card(rabbit_battery).is_in(BATTLEFIELD).of(p1));
    assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
    assert!(game.has::<cards::Creature>(rabbit_battery));
    assert_eq!(game.pt(rabbit_battery), Some(crate::pt!(1, 1)));
    Ok(())
}

#[test]
fn two_reconfigure_equipments_on_one_host_each_stop_being_creatures() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R, R, R]),
        P2,
    ]);
    let [rabbit_1, rabbit_2] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(RABBIT_BATTERY)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

    game.play([
        p1.activate_ability(rabbit_1.activated_ability_at(terms::AbilityIndex(0))).targeting(bears),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([
        p1.activate_ability(rabbit_2.activated_ability_at(terms::AbilityIndex(0))).targeting(bears),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(
        game.get::<cards::Enchanting>(rabbit_1),
        Some(cards::Enchanting(*bears))
    );
    assert_eq!(
        game.get::<cards::Enchanting>(rabbit_2),
        Some(cards::Enchanting(*bears))
    );
    assert!(!game.has::<cards::Creature>(rabbit_1));
    assert!(!game.has::<cards::Creature>(rabbit_2));
    assert_eq!(game.pt(bears), Some(crate::pt!(4, 4)));

    game.play([
        p1.activate_ability(rabbit_1.activated_ability_at(terms::AbilityIndex(1))),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;

    assert_eq!(game.get::<cards::Enchanting>(rabbit_1), None);
    assert!(game.has::<cards::Creature>(rabbit_1));
    assert!(!game.has::<cards::Creature>(rabbit_2));
    assert_eq!(game.pt(bears), Some(crate::pt!(3, 3)));
    Ok(())
}

#[test]
fn the_stops_being_a_creature_effect_ends_when_the_equipment_leaves_the_battlefield() -> TestResult
{
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
        P2.hand([KROSAN_GRIP]).mana_pool(mana![2, G, G]),
    ]);
    let [rabbit_battery] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;
    let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
    let [grip] = game.player(p2).cards_in(HAND).exactly::<1>(KROSAN_GRIP)?;
    let rabbit_entity = *rabbit_battery;

    game.play([
        p1.activate_ability(rabbit_battery.activated_ability_at(terms::AbilityIndex(0)))
            .targeting(bears),
        p1.pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(!game.has::<cards::Creature>(rabbit_battery));

    game.play([
        p1.pass_priority(),
        p2.cast(grip).targeting(rabbit_battery).pass_priority(),
        p1.pass_priority(),
    ])?;

    assert!(game.moved(rabbit_battery).to(GRAVEYARD).of(p1));
    let remaining = game
        .app
        .world_mut()
        .run_system_once(
            move |applied: bevy::prelude::Query<&effects::ContinuousEffect>| {
                applied
                    .iter()
                    .filter(|effect| {
                        effect.affected == rabbit_entity
                            && matches!(effect.until, effects::Duration::UntilUnattached(_))
                    })
                    .count()
            },
        )
        .unwrap();
    assert_eq!(
        remaining, 0,
        "701.3d: the Equipment leaving the battlefield counts as becoming unattached, so its effect ends"
    );
    Ok(())
}

#[test]
fn a_reconfigure_equipment_cannot_attach_to_itself() -> TestResult {
    let (mut game, [p1, _p2]) = MockGame::new([
        P1.battlefield([RABBIT_BATTERY, GRIZZLY_BEARS]).mana_pool(mana![R]),
        P2,
    ]);
    let [rabbit_battery] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RABBIT_BATTERY)?;

    game.act(
        p1,
        actions::Action::ActivateAbility {
            source: rabbit_battery.into(),
            ability: terms::AbilityIndex(0),
        },
    )?;
    game.act(p1, actions::Action::Choose(vec![rabbit_battery.into()]))?;

    assert_eq!(
        game.last_rejection(),
        Some(&actions::Rejected::InvalidChoice {
            player: p1.id,
            why: actions::ChoiceWhy::NotAllowed(rabbit_battery.into()),
        })
    );
    assert_eq!(game.get::<cards::Enchanting>(rabbit_battery), None);
    Ok(())
}
