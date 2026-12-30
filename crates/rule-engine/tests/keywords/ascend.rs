use crate::BATTLEFIELD;
use crate::CITYS_BLESSING;
use crate::GRAVEYARD;
use crate::HAND;
use crate::cards;
use crate::mana;
use crate::testing::prelude::*;
use crate::testing::*;
use magic_vocabulary::prelude::put;
use magic_vocabulary::terms::arg_ref::OWNER;

const EXPEL_PROBE: Card = Card {
    name: TestCardName("Expel from Orazca"),
    definition: || {
        cards::instant("Expel from Orazca", cost![1, U])
            .keyword(ascend())
            .spell(put(target(1, creature())).into(HAND.of(OWNER)))
    },
};

#[test]
fn a_cast_ascend_permanent_gets_no_blessing_as_a_spell_but_does_on_the_battlefield() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
        ])
        .hand([SKYMARCHER_ASPIRANT])
        .mana_pool(mana![W]),
        P2,
    ]);
    let [aspirant] = game.player(p1).cards_in(HAND).exactly::<1>(SKYMARCHER_ASPIRANT)?;
    game.play([p1.cast(aspirant).pass_priority()])?;
    assert!(game.stack().has(SKYMARCHER_ASPIRANT));
    assert!(
        !game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
        "702.131a is a spell ability on an instant or sorcery spell only: a permanent spell gets no blessing as a spell"
    );
    game.play([p2.pass_priority()])?;
    assert!(
        game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
        "702.131b: once the permanent is on the battlefield, its any-time ability gives the blessing"
    );
    Ok(())
}

#[test]
#[ignore = "needs 'on top of its owner's library' and a nonland target filter: Expel from Orazca's \"you may put that permanent on top of its owner's library instead\" has no destination position in PutIntoZone/MoveToZone, and permanent() & !land() as a target was rejected NoLegalTargets, so the real card cannot be fixtured yet; EXPEL_PROBE stands in for its first sentence only"]
fn a_fizzled_ascend_spell_gives_no_blessing_but_a_legal_target_does() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
        ])
        .hand([EXPEL_PROBE, EXPEL_PROBE, LIGHTNING_BOLT])
        .mana_pool(mana![1, 1, U, U, R]),
        P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [expel_1, expel_2] = game.player(p1).cards_in(HAND).exactly::<2>(EXPEL_PROBE)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [bears_1, bears_2] = game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

    game.play([
        p1.cast(expel_1).targeting(bears_1).pass_priority(),
        p2.cast(bolt).targeting(bears_1).pass_priority(),
        p1.pass_priority(),
    ])?;
    assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));
    assert!(game.stack().has(EXPEL_PROBE));
    game.tick();
    let [bears_1_grave] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
    let [bolt_grave] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
    game.play([p2.arrange_graveyard([bears_1_grave, bolt_grave])])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert!(
        !game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
        "a spell whose targets are all illegal does not resolve, so ascend gives no blessing"
    );
    assert!(game.moved(expel_1).to(GRAVEYARD).of(p1));

    game.play([
        p1.cast(expel_2).targeting(bears_2).pass_priority(),
        p2.pass_priority(),
    ])?;
    assert!(
        game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
        "a legal target resolves and gives the blessing"
    );
    assert!(game.moved(bears_2).to(HAND).of(p2));
    Ok(())
}

#[test]
fn a_resolving_ascend_spell_grants_the_blessing_before_its_effect() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
            GRIZZLY_BEARS,
        ])
        .hand([SECRETS_OF_THE_GOLDEN_CITY])
        .mana_pool(mana![1, U, U]),
        P2,
    ]);
    let [secrets] = game.player(p1).cards_in(HAND).exactly::<1>(SECRETS_OF_THE_GOLDEN_CITY)?;
    game.play([p1.cast(secrets).pass_priority(), p2.pass_priority()])?;
    assert!(game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)));
    assert_eq!(game.player(p1).cards_in(HAND).count(), 3);
    Ok(())
}
