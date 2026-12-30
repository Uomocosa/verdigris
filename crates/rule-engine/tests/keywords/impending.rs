#[cfg(test)]
use crate::BATTLEFIELD;
use crate::HAND;
use crate::cards;
use crate::counters;
use crate::mana;
use crate::testing::*;
use crate::turns;

const IMPENDING_FORM: magic_vocabulary::terms::CastForm =
    magic_vocabulary::terms::CastForm::Alternative(
        magic_vocabulary::terms::KeywordId("702.176a/impending"),
        0,
    );

#[test]
fn impending_cast_enters_with_time_counters_and_is_not_a_creature_until_the_last_is_removed()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([OVERLORD_OF_THE_BOILERBILGES]).mana_pool(mana![2, R, R]),
        P2,
    ]);
    let [overlord] = game.player(p1).cards_in(HAND).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
    game.play([
        p1.cast_in_form(overlord, IMPENDING_FORM).pass_priority(),
        p2.pass_priority(),
    ])?;
    let [entered] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
    let time_counters = |game: &MockGame| {
        game.get::<counters::Counters>(entered).map_or(0, |held| held.get(magic_vocabulary::TIME))
    };
    assert_eq!(
        time_counters(&game),
        4,
        "702.176a: if you chose to pay this permanent’s impending cost, it enters with four time counters"
    );
    assert!(
        !game.has::<cards::Creature>(entered),
        "702.176a: as long as its impending cost was paid and it has a time counter, it’s not a creature"
    );
    assert_eq!(
        game.pt(entered),
        None,
        "702.176a: not a creature, so no power or toughness"
    );

    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.life(p2),
        16,
        "702.176a: the enters ability still triggers while it is not a creature"
    );

    for remaining in [3, 2, 1, 0] {
        loop {
            game.play([p1.pass_to(turns::Step::End), p2.pass_to(turns::Step::End)])?;
            if game.turn().step == turns::Step::End && game.turn().active == p1.id {
                break;
            }
            game.pass_priority()?;
            game.pass_priority()?;
        }
        game.pass_priority()?;
        game.pass_priority()?;
        assert_eq!(
            time_counters(&game),
            remaining,
            "702.176a: at the beginning of your end step, remove a time counter from it"
        );
    }
    assert!(
        game.has::<cards::Creature>(entered),
        "702.176a: with no time counter left, it is a creature again"
    );
    assert_eq!(game.pt(entered), Some(crate::pt!(5, 5)));
    Ok(())
}

#[test]
fn casting_for_the_mana_cost_enters_as_a_creature_with_no_time_counters() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.hand([OVERLORD_OF_THE_BOILERBILGES]).mana_pool(mana![4, R, R]),
        P2,
    ]);
    let [overlord] = game.player(p1).cards_in(HAND).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
    game.play([p1.cast(overlord).decline()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "702.176a: declining the impending cost"
    );
    for _ in 0..20 {
        if game.stack().has_trigger(OVERLORD_OF_THE_BOILERBILGES.trigger()) {
            break;
        }
        game.pass_priority()?;
    }
    let [entered] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OVERLORD_OF_THE_BOILERBILGES)?;
    assert!(
        game.has::<cards::Creature>(entered),
        "702.176a: cast for its mana cost, it is a creature as it enters"
    );
    assert_eq!(game.pt(entered), Some(crate::pt!(5, 5)));
    assert_eq!(
        game.get::<counters::Counters>(entered).map_or(0, |held| held.get(magic_vocabulary::TIME)),
        0,
        "702.176a: no time counters without paying the impending cost"
    );
    game.play([TestPlayerActions::of(p1).targeting(p2)])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(game.life(p2), 16, "the enters ability deals 4 damage");
    Ok(())
}
