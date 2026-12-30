use vocabulary::prelude::*;

mod wire;

pub fn cards() -> Vec<CardDefinition> {
    vec![moss_librarian(), quiet_lantern()]
}

fn moss_librarian() -> CardDefinition {
    card! {
        cards::creature("Moss Librarian", cost![1, G], pt!(1, 3));
        when(THIS.provided(ENTER), |_| YOU.mill(3)),
        whenever(YOU.provided(GAIN_LIFE), |_| put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS)),
    }
}

fn quiet_lantern() -> CardDefinition {
    card! {
        CardDefinition::from_artifact("Quiet Lantern", cost![2]);
        all(creature() & controlled_by(YOU)).get(pt!(+0, +1)),
        activated(tap(THIS), YOU.gain_life(1)),
    }
}
