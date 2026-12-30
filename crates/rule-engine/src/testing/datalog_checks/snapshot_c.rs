#[cfg(test)]
use crate::mana;
#[cfg(test)]
use crate::testing;

#[cfg(test)]
const USHER_OF_THE_FALLEN: testing::Card =
    testing::Card::from_reference(magic_vocabulary::testing::USHER_OF_THE_FALLEN);

#[cfg(test)]
const HAZARD_OF_THE_DUNES: testing::Card =
    testing::Card::from_reference(magic_vocabulary::testing::HAZARD_OF_THE_DUNES);

#[cfg(test)]
pub fn snapshot_c() -> Result<testing::SnapshotC, testing::TestError> {
    let (mut game, [p1, p2]) = testing::MockGame::new([
        testing::P1
            .battlefield([
                testing::LLANOWAR_ELVES,
                testing::DISOWNED_ANCESTOR,
                testing::HATEFLAYER,
                USHER_OF_THE_FALLEN,
                HAZARD_OF_THE_DUNES,
                testing::GRIZZLY_BEARS,
            ])
            .mana_pool(mana![1, B]),
        testing::P2,
    ]);
    let [elves] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::LLANOWAR_ELVES)?;
    let [ancestor] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::DISOWNED_ANCESTOR)?;
    let [hateflayer] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::HATEFLAYER)?;
    let [usher] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(USHER_OF_THE_FALLEN)?;
    let [hazard] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(HAZARD_OF_THE_DUNES)?;
    let [bears] = game
        .player(p1)
        .cards_in(magic_vocabulary::BATTLEFIELD)
        .exactly::<1>(testing::GRIZZLY_BEARS)?;
    game.play([p1.activate_ability(ancestor.activated_ability())])?;
    game.tick();
    Ok(testing::SnapshotC {
        game,
        elves: *elves,
        ancestor: *ancestor,
        hateflayer: *hateflayer,
        usher: *usher,
        hazard: *hazard,
        bears: *bears,
        p1,
        p2,
    })
}

// no test_usage necessary
