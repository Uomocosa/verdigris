use crate::HAND;
use crate::actions;
use crate::cards;
use crate::mana;
use crate::testing::*;
use crate::turns;
use crate::{BATTLEFIELD, COMMAND_ZONE, GRAVEYARD};

#[derive(Clone, Copy)]
enum CommanderOwner {
    Yours,
    Opponents,
}

struct CommanderDealtDamage {
    game: MockGame,
    p1: TestPlayer,
    p2: TestPlayer,
    commander: TestCard,
    mountains: Vec<TestCard>,
    swamps: Vec<TestCard>,
    bolt: Option<TestCard>,
    ambushers_in_hand: TestCard,
}

fn commander_dealt_combat_damage(owner: CommanderOwner) -> Result<CommanderDealtDamage, TestError> {
    match owner {
        CommanderOwner::Yours => {
            let (mut game, [p1, p2]) = MockGame::new([
                P1.commanders([GRIZZLY_BEARS])
                    .mana_pool(mana![1, G])
                    .battlefield([MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP])
                    .hand([BROTHERHOOD_AMBUSHERS, LIGHTNING_BOLT]),
                P2,
            ]);
            let [bears_in_command_zone] =
                game.player(p1).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
            game.play([
                p1.cast(bears_in_command_zone).pass_priority(),
                p2.pass_priority(),
            ])?;
            game.advance_to_next_turn_of(p1, 1)?;
            let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
            let [mountain_1, mountain_2] =
                game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(MOUNTAIN)?;
            let [swamp_1, swamp_2, swamp_3] =
                game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(SWAMP)?;
            let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
            let [ambushers_in_hand] =
                game.player(p1).cards_in(HAND).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
            game.play([
                p1.pass_to(turns::Step::DeclareAttackers),
                p2.pass_to(turns::Step::DeclareAttackers),
                p1.declare_attackers([bears]),
                p1.pass_to(turns::Step::PostcombatMain),
                p2.pass_to(turns::Step::PostcombatMain),
            ])?;
            Ok(CommanderDealtDamage {
                game,
                p1,
                p2,
                commander: bears,
                mountains: vec![mountain_1, mountain_2],
                swamps: vec![swamp_1, swamp_2, swamp_3],
                bolt: Some(bolt),
                ambushers_in_hand,
            })
        }
        CommanderOwner::Opponents => {
            let (mut game, [p1, p2]) = MockGame::new([
                P1.battlefield([
                    LEYLINE_OF_ANTICIPATION,
                    MOUNTAIN,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                ])
                .hand([BROTHERHOOD_AMBUSHERS]),
                P2.commanders([GRIZZLY_BEARS]).battlefield([FOREST, FOREST]),
            ]);
            game.advance_to_next_turn_of(p2, 1)?;
            game.play([
                p1.pass_to(turns::Step::PrecombatMain),
                p2.pass_to(turns::Step::PrecombatMain),
            ])?;
            let [bears_in_command_zone] =
                game.player(p2).cards_in(COMMAND_ZONE).exactly::<1>(GRIZZLY_BEARS)?;
            let [forest_1, forest_2] =
                game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(FOREST)?;
            game.play([p2
                .activate_ability(forest_1.ability())
                .activate_ability(forest_2.ability())])?;
            game.play([
                p2.cast(bears_in_command_zone).pass_priority(),
                p1.pass_priority(),
            ])?;
            game.advance_to_next_turn_of(p2, 2)?;
            let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
            let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
            let [swamp_1, swamp_2, swamp_3, swamp_4] =
                game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(SWAMP)?;
            let [ambushers_in_hand] =
                game.player(p1).cards_in(HAND).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
            game.play([
                p2.pass_to(turns::Step::DeclareAttackers),
                p1.pass_to(turns::Step::DeclareAttackers),
                p2.declare_attackers([bears]),
                p2.pass_to(turns::Step::PostcombatMain),
                p1.pass_to(turns::Step::PostcombatMain),
            ])?;
            Ok(CommanderDealtDamage {
                game,
                p1,
                p2,
                commander: bears,
                mountains: vec![mountain],
                swamps: vec![swamp_1, swamp_2, swamp_3, swamp_4],
                bolt: None,
                ambushers_in_hand,
            })
        }
    }
}

#[test]
fn casting_brotherhood_ambushers_for_its_freerunning_cost_after_an_assassin_died() -> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([BROTHERHOOD_AMBUSHERS, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP])
            .hand([BROTHERHOOD_AMBUSHERS, LIGHTNING_BOLT]),
        P2,
    ]);
    let [ambushers] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
    let [mountain1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
    let [swamp1, swamp2, swamp3, swamp4] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(SWAMP)?;
    let [bolt1] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
    let [ambushers_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([ambushers]),
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
    ])?;
    assert_eq!(game.life(p2), 14);
    game.play([p1.activate_ability(mountain1.ability())])?;
    game.play([
        p1.cast(bolt1).targeting(ambushers).pass_priority(),
        p2.pass_priority(),
    ])?;
    if let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    {
        let fixed: Vec<bevy::prelude::Entity> =
            choice.fixed().expect("fixed graveyard order").iter().copied().collect();
        assert_eq!(fixed.len(), 2);
        game.play([p1.arrange_graveyard([TestCard(fixed[0]), TestCard(fixed[1])])])?;
    }
    assert!(game.moved(ambushers).to(GRAVEYARD).of(p1));
    game.play([p1
        .activate_ability(swamp1.ability())
        .activate_ability(swamp2.ability())
        .activate_ability(swamp3.ability())
        .activate_ability(swamp4.ability())])?;
    game.play([p1.cast(ambushers_in_hand).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting freerunning: {:?}",
        game.last_rejection()
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
    Ok(())
}

#[test]
fn casting_brotherhood_ambushers_for_its_freerunning_cost_after_the_assassin_dealt_damage_under_your_control()
-> TestResult {
    let (mut game, [p1, p2]) = MockGame::new([
        P1.battlefield([MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP])
            .hand([ACT_OF_TREASON, BROTHERHOOD_AMBUSHERS]),
        P2.battlefield([BROTHERHOOD_AMBUSHERS]),
    ]);
    let [stolen] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
    let [mountain1, mountain2, mountain3] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<3>(MOUNTAIN)?;
    let [swamp1, swamp2, swamp3, swamp4] =
        game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(SWAMP)?;
    let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
    let [ambushers_in_hand] = game.player(p1).cards_in(HAND).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
    game.play([p1
        .activate_ability(mountain1.ability())
        .activate_ability(mountain2.ability())
        .activate_ability(mountain3.ability())])?;
    game.play([
        p1.cast(treason).targeting(stolen).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    assert_eq!(
        game.get::<cards::Controller>(stolen).map(|controller| **controller),
        Some(*p1.id),
        "Act of Treason put the ambushers under P1's control, though P2 owns it"
    );
    game.play([
        p1.pass_to(turns::Step::DeclareAttackers),
        p2.pass_to(turns::Step::DeclareAttackers),
        p1.declare_attackers([stolen]),
        p1.pass_to(turns::Step::PostcombatMain),
        p2.pass_to(turns::Step::PostcombatMain),
    ])?;
    assert_eq!(game.life(p2), 14);
    assert_eq!(
        game.get::<cards::Controller>(stolen).map(|controller| **controller),
        Some(*p1.id),
        "still under P1's control when it is in postcombat main"
    );
    game.play([p1
        .activate_ability(swamp1.ability())
        .activate_ability(swamp2.ability())
        .activate_ability(swamp3.ability())
        .activate_ability(swamp4.ability())])?;
    game.tick();
    game.assert_legal_actions_agree()?;
    game.play([p1.cast(ambushers_in_hand).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "accepting freerunning: {:?}",
        game.last_rejection()
    );
    assert_eq!(game.mana_pool(p1), mana![], "the freerunning cost was paid");
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
    game.play([p1.end_turn(), p2.end_turn()])?;
    game.tick();
    assert_eq!(
        game.get::<cards::Controller>(stolen).map(|controller| **controller),
        Some(*p2.id),
        "the stolen ambushers returns to its owner's control at end of turn"
    );
    Ok(())
}

#[test]
fn casting_brotherhood_ambushers_for_its_freerunning_cost_after_your_commander_dealt_combat_damage()
-> TestResult {
    let CommanderDealtDamage {
        mut game,
        p1,
        p2,
        commander: _commander,
        mountains,
        swamps,
        bolt: _bolt,
        ambushers_in_hand,
    } = commander_dealt_combat_damage(CommanderOwner::Yours)?;
    assert_eq!(
        game.life(p2),
        18,
        "the commander dealt 2 combat damage to P2"
    );
    let lands: Vec<TestCard> =
        std::iter::once(mountains[0]).chain(swamps.iter().copied()).collect();
    game.play(lands.iter().map(|land| p1.activate_ability(land.ability())))?;
    game.tick();
    game.assert_legal_actions_agree()?;
    game.play([p1.cast(ambushers_in_hand).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "702.173a: a commander under your control dealt combat damage this turn, so freerunning is offered: {:?}",
        game.last_rejection()
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
    Ok(())
}

#[test]
fn casting_brotherhood_ambushers_for_its_freerunning_cost_after_your_commander_that_dealt_combat_damage_died()
-> TestResult {
    let CommanderDealtDamage {
        mut game,
        p1,
        p2,
        commander,
        mountains,
        swamps,
        bolt,
        ambushers_in_hand,
    } = commander_dealt_combat_damage(CommanderOwner::Yours)?;
    let bolt = bolt.expect("your commander's setup puts a bolt in hand");
    assert_eq!(
        game.life(p2),
        18,
        "the commander dealt 2 combat damage to P2"
    );
    game.play([p1.activate_ability(mountains[0].ability())])?;
    game.play([
        p1.cast(bolt).targeting(commander).pass_priority(),
        p2.pass_priority(),
    ])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<0>(GRIZZLY_BEARS)?;
    assert!(
        game.pending_choice().is_some(),
        "the dead commander asks a choice before the graveyard order"
    );
    game.play([p1.choose([])])?;
    let Some(actions::Choice::Pick(choice)) =
        game.app.world().resource::<actions::PendingChoice>().as_ref().cloned()
    else {
        panic!("the dead commander asks for a graveyard order");
    };
    let fixed: Vec<bevy::prelude::Entity> =
        choice.fixed().expect("fixed graveyard order").iter().copied().collect();
    game.play([p1.arrange_graveyard([TestCard(fixed[0]), TestCard(fixed[1])])])?;
    game.tick();
    assert!(
        game.moved(commander).to(GRAVEYARD).of(p1),
        "the commander has died since"
    );
    let lands: Vec<TestCard> =
        std::iter::once(mountains[1]).chain(swamps.iter().copied()).collect();
    game.play(lands.iter().map(|land| p1.activate_ability(land.ability())))?;
    game.tick();
    game.assert_legal_actions_agree()?;
    game.play([p1.cast(ambushers_in_hand).accept()])?;
    game.tick();
    game.tick();
    assert_eq!(
        game.last_rejection(),
        None,
        "702.173a: the commander dealt combat damage this turn while under your control, so freerunning is offered: {:?}",
        game.last_rejection()
    );
    assert_eq!(game.mana_pool(p1), mana![]);
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.play([p1.pass_priority(), p2.pass_priority()])?;
    game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BROTHERHOOD_AMBUSHERS)?;
    Ok(())
}

#[test]
fn freerunning_is_refused_after_an_opponents_commander_dealt_combat_damage() -> TestResult {
    let CommanderDealtDamage {
        mut game,
        p1,
        p2,
        commander: _commander,
        mountains,
        swamps,
        bolt: _bolt,
        ambushers_in_hand,
    } = commander_dealt_combat_damage(CommanderOwner::Opponents)?;
    assert_eq!(
        game.life(p1),
        18,
        "the opponent's commander dealt 2 combat damage to P1"
    );
    game.play([p2.pass_priority()])?;
    let lands: Vec<TestCard> = mountains.iter().copied().chain(swamps.iter().copied()).collect();
    game.play(lands.iter().map(|land| p1.activate_ability(land.ability())))?;
    game.tick();
    game.assert_legal_actions_agree()?;
    let not_offered = game.play([p1.cast(ambushers_in_hand).accept()]).unwrap_err();
    assert_eq!(
        not_offered.rejection(),
        Some(&actions::Rejected::NothingToChoose { player: p1.id }),
        "702.173a: an opponent's commander does not enable freerunning, so the 'you may pay' question is never asked"
    );
    Ok(())
}
