use magic_vocabulary::prelude::*;

mod overgrow;
mod wire;

use overgrow::{OVERGROW, OVERGROWS, overgrow};

pub fn cards(cards: &mut Cards) {
    cards.add(moss_librarian());
    cards.add(quiet_lantern());
    cards.replace(lightning_bolt());
}

fn moss_librarian() -> CardDefinition {
    card! {
        cards::creature("Moss Librarian", cost![1, G], pt!(1, 3));
        overgrow(2),
        when(THIS.provided(ENTER), |_| YOU.mill(3)),
        whenever(YOU.provided(OVERGROWS), |_| YOU.gain_life(1)),
        whenever(YOU.provided(GAIN_LIFE), |_| put_counters(1 * PLUS_ONE_PLUS_ONE).on(THIS)),
    }
}

fn quiet_lantern() -> CardDefinition {
    card! {
        CardDefinition::from_artifact("Quiet Lantern", cost![2]);
        all(creature() & controlled_by(YOU) & with(OVERGROW)).get(pt!(+1, +1)),
        activated(tap(THIS), YOU.gain_life(1)),
    }
}

fn lightning_bolt() -> CardDefinition {
    card! {
        cards::instant("Lightning Bolt", cost![R])
            .spell(THIS.deal(damage(4)).to(target(1, any_target())));
    }
}
