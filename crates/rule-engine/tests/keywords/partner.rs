#[cfg(test)]
use crate::BATTLEFIELD;
use crate::COMMAND_ZONE;
use crate::GRAVEYARD;
use crate::HAND;
use crate::mana;
use crate::testing::*;

#[test]
fn a_partner_pair_begins_in_the_command_zone_and_each_can_be_cast() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.commanders([ROGRAKH_SON_OF_ROHGAHH, ISHAI_OJUTAI_DRAGONSLAYER])
            .mana_pool(mana![2, W, U]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [rograkh] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(ROGRAKH_SON_OF_ROHGAHH)?;
    let [ishai] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(ISHAI_OJUTAI_DRAGONSLAYER)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(rograkh).pass_priority()])?;
    game.pass_priority_all()?;
    game.play([p1.cast(ishai).pass_priority()])?;
    game.pass_priority_all()?;
    assert!(
        game.moved(rograkh).to(BATTLEFIELD).of(p1),
        "702.124h: a card with partner may be designated a commander"
    );
    assert!(
        game.moved(ishai).to(BATTLEFIELD).of(p1),
        "702.124b: both commanders begin in the command zone"
    );

    game.play([
        p1.pass_priority(),
        p2.cast(bolt).targeting(p1).pass_priority(),
    ])?;
    game.pass_priority_all()?;
    let [ishai] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ISHAI_OJUTAI_DRAGONSLAYER)?;
    assert_eq!(
        game.pt(ishai),
        Some(crate::pt!(2, 2)),
        "Ishai: whenever an opponent casts a spell, put a +1/+1 counter on Ishai"
    );
    Ok(())
}

#[test]
#[should_panic(expected = "702.124h")]
fn two_commanders_without_partner_are_rejected_where_mockgame_sets_them() {
    // 702.124h: "You may designate two legendary creature cards as your commander rather
    // than one if each of them has partner" — Grizzly Bears has no partner (and is not
    // legendary), so Rograkh + Grizzly Bears is not a legal pair (702.124a).
    let _ = MockGame::new([P1.commanders([ROGRAKH_SON_OF_ROHGAHH, GRIZZLY_BEARS]), P2]);
}

#[test]
#[should_panic(expected = "702.124i")]
fn partner_with_pair_that_is_not_legendary_is_rejected_where_mockgame_sets_them() {
    // 702.124i: "You may designate two legendary creature cards as your commander rather
    // than one if each has a 'partner with [name]' ability with the other's name" —
    // Ley Weaver and Lore Weaver name each other but neither is legendary, so they
    // cannot be designated as two commanders (Scryfall ruling 2018-06-08: "A
    // nonlegendary creature can't be your commander, even if it has a 'partner with'
    // ability").
    let _ = MockGame::new([P1.commanders([LEY_WEAVER, LORE_WEAVER]), P2]);
}

#[test]
#[should_panic(expected = "702.124i")]
#[ignore = "known bug: a one-sided 'partner with' pair is accepted as two commanders, because the quality written by partner_with asks only for a legendary creature card with the named name and never that the named card has 'partner with' back; expected: 702.124i \"if each has a 'partner with [name]' ability with the other's name\"; fix: add has_keyword of partner with to the quality partner_with writes in r702_124i_partner_with.rs"]
fn partner_with_pair_without_the_reciprocal_ability_is_rejected_where_mockgame_sets_them() {
    // 702.124i: "You may designate two legendary creature cards as your commander rather
    // than one if each has a 'partner with [name]' ability with the other's name" —
    // Test Partner Without Reciprocal names Thalia, Guardian of Thraben, but Thalia
    // has no 'partner with' ability naming it back, so they cannot be designated as
    // two commanders. No real card prints a one-sided 'partner with' pair.
    let _ = MockGame::new([
        P1.commanders([TEST_PARTNER_WITHOUT_RECIPROCAL, THALIA_GUARDIAN_OF_THRABEN]),
        P2,
    ]);
}

#[test]
fn friends_forever_pair_may_be_designated_as_two_commanders() -> TestResult {
    // 702.124j: each of them has friends forever. The setup itself is the check:
    // MockGame rejects a pair no partner ability allows where it places them.
    let (game, [p1, _]) = MockGame::new([
        P1.commanders([BJORNA_NIGHTFALL_ALCHEMIST, HARGILDE_KINDLY_RUNECHANTER]),
        P2,
    ]);
    let [bjorna] =
        game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(BJORNA_NIGHTFALL_ALCHEMIST)?;
    let [hargilde] =
        game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(HARGILDE_KINDLY_RUNECHANTER)?;
    assert!(game.player(p1).cards_in(COMMAND_ZONE).has(BJORNA_NIGHTFALL_ALCHEMIST));
    assert!(game.player(p1).cards_in(COMMAND_ZONE).has(HARGILDE_KINDLY_RUNECHANTER));
    let _ = (bjorna, hargilde);
    Ok(())
}

#[test]
#[should_panic(expected = "702.124j")]
fn friends_forever_cannot_be_combined_with_partner() {
    // 702.124f: different partner abilities cannot be combined — Bjorna has
    // friends forever (702.124j), Ishai has partner (702.124h).
    let _ = MockGame::new([
        P1.commanders([BJORNA_NIGHTFALL_ALCHEMIST, ISHAI_OJUTAI_DRAGONSLAYER]),
        P2,
    ]);
}

#[test]
fn choose_a_background_may_be_designated_with_a_legendary_background() -> TestResult {
    // 702.124k: one of them is Erinis (choose a Background) and the other is a
    // legendary Background enchantment card (Inspiring Leader).
    let (game, [p1, _]) =
        MockGame::new([P1.commanders([ERINIS_GLOOM_STALKER, INSPIRING_LEADER]), P2]);
    let [erinis] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(ERINIS_GLOOM_STALKER)?;
    let [leader] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(INSPIRING_LEADER)?;
    assert!(game.player(p1).cards_in(COMMAND_ZONE).has(ERINIS_GLOOM_STALKER));
    assert!(game.player(p1).cards_in(COMMAND_ZONE).has(INSPIRING_LEADER));
    let _ = (erinis, leader);
    Ok(())
}

#[test]
#[should_panic(expected = "702.124k")]
fn a_background_cannot_be_a_commander_without_choose_a_background() {
    // 702.124k: "legendary Background enchantment cards can't be your commander
    // unless you have also designated a commander with 'choose a Background'" —
    // Grizzly Bears has no such ability.
    let _ = MockGame::new([P1.commanders([INSPIRING_LEADER, GRIZZLY_BEARS]), P2]);
}

#[test]
fn doctors_companion_may_be_designated_with_a_time_lord_doctor() -> TestResult {
    // 702.124m: one of them is Barbara Wright (Doctor's companion) and the other
    // is The Third Doctor, a legendary Time Lord Doctor creature card with no
    // other creature types.
    let (game, [p1, _]) = MockGame::new([P1.commanders([BARBARA_WRIGHT, THE_THIRD_DOCTOR]), P2]);
    let [barbara] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(BARBARA_WRIGHT)?;
    let [doctor] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(THE_THIRD_DOCTOR)?;
    assert!(game.player(p1).cards_in(COMMAND_ZONE).has(BARBARA_WRIGHT));
    assert!(game.player(p1).cards_in(COMMAND_ZONE).has(THE_THIRD_DOCTOR));
    let _ = (barbara, doctor);
    Ok(())
}

#[test]
#[should_panic(expected = "702.124m")]
fn doctors_companion_cannot_be_designated_with_another_creature() {
    // 702.124m: the other commander must be a legendary Time Lord Doctor —
    // Grizzly Bears is neither legendary nor a Time Lord Doctor.
    let _ = MockGame::new([P1.commanders([BARBARA_WRIGHT, GRIZZLY_BEARS]), P2]);
}

#[test]
#[ignore = "known bug: Doctor's companion is refused when the Doctor has its own partner ability, because is_legal_commander_pair then wants a match both ways; expected: 702.124m asks only that \"the other is a legendary Time Lord Doctor creature card that has no other creature types\" and nothing more of the Doctor; fix: let a one-sided match from Doctor's companion (and choose a Background, 702.124k) make the pair legal in is_legal_commander_pair.rs without requiring the other side's written quality to match back"]
fn doctors_companion_may_be_designated_with_a_doctor_that_has_its_own_partner_ability() -> TestResult
{
    // 702.124m: "You may designate two legendary creature cards as your commander rather
    // than one if one of them is this card and the other is a legendary Time Lord Doctor
    // creature card that has no other creature types" — the Doctor having its own
    // partner ability asks nothing more of it, so Barbara Wright and Test Doctor With
    // Partner may be designated as two commanders. No real Doctor card has a partner
    // ability of its own.
    let (game, [p1, _]) = MockGame::new([
        P1.commanders([BARBARA_WRIGHT, TEST_DOCTOR_WITH_PARTNER]),
        P2,
    ]);
    let [barbara] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(BARBARA_WRIGHT)?;
    let [doctor] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(TEST_DOCTOR_WITH_PARTNER)?;
    assert!(game.player(p1).cards_in(COMMAND_ZONE).has(BARBARA_WRIGHT));
    assert!(game.player(p1).cards_in(COMMAND_ZONE).has(TEST_DOCTOR_WITH_PARTNER));
    let _ = (barbara, doctor);
    Ok(())
}

#[test]
#[should_panic(expected = "702.124g")]
fn three_commanders_are_rejected_where_mockgame_sets_them() {
    // 702.124g: "no partner ability or combination of partner abilities can ever
    // let a player have more than two commanders".
    let _ = MockGame::new([
        P1.commanders([
            ROGRAKH_SON_OF_ROHGAHH,
            ISHAI_OJUTAI_DRAGONSLAYER,
            AKROMA_VISION_OF_IXIDOR,
        ]),
        P2,
    ]);
}

#[test]
fn partner_commanders_are_taxed_independently() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.commanders([ROGRAKH_SON_OF_ROHGAHH, ISHAI_OJUTAI_DRAGONSLAYER])
            .mana_pool(mana![4, W, U]),
        P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
    ]);
    let [rograkh] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(ROGRAKH_SON_OF_ROHGAHH)?;
    let [ishai] = game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(ISHAI_OJUTAI_DRAGONSLAYER)?;
    let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

    game.play([p1.cast(rograkh).pass_priority(), p2.pass_priority()])?;
    let [rograkh] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ROGRAKH_SON_OF_ROHGAHH)?;
    game.play([
        p1.pass_priority(),
        p2.cast(bolt).targeting(rograkh).pass_priority(),
    ])?;
    game.play([p1.pass_priority()])?;
    let [buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ROGRAKH_SON_OF_ROHGAHH)?;
    game.play([p1.choose([buried])])?;

    game.play([p1.cast(ishai).pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.mana_pool(p1),
        mana![2],
        "702.124d: when casting a commander with partner, ignore how many times the other commander has been cast"
    );
    Ok(())
}
