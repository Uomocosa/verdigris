use bevy::prelude::Entity;

use crate::testing;

pub struct SnapshotA {
    pub game: testing::MockGame,
    pub bears: Entity,
    pub elves: Entity,
    pub azusa: Entity,
    pub drake: Entity,
    pub wolf: Entity,
    pub forest: Entity,
    pub corpse: Entity,
    pub feeder: Entity,
    pub p1: testing::TestPlayer,
    pub p2: testing::TestPlayer,
}

pub struct SnapshotAPrime {
    pub game: testing::MockGame,
    pub bears: Entity,
    pub wolf: Entity,
    pub p1: testing::TestPlayer,
    pub p2: testing::TestPlayer,
}

pub struct SnapshotB {
    pub game: testing::MockGame,
    pub bolt: Entity,
    pub bears: Entity,
    pub p1: testing::TestPlayer,
    pub p2: testing::TestPlayer,
}

pub struct SnapshotC {
    pub game: testing::MockGame,
    pub elves: Entity,
    pub ancestor: Entity,
    pub hateflayer: Entity,
    pub usher: Entity,
    pub hazard: Entity,
    pub bears: Entity,
    pub p1: testing::TestPlayer,
    pub p2: testing::TestPlayer,
}

pub struct SnapshotCombat {
    pub game: testing::MockGame,
    pub rats: Entity,
    pub blocker: Entity,
    pub bystander: Entity,
    pub p1: testing::TestPlayer,
}
