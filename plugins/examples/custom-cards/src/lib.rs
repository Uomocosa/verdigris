use magic_vocabulary::prelude::*;

mod overgrow;

struct Plugin;

verdigris_plugin::wit::export!(Plugin);

impl verdigris_plugin::wit::Guest for Plugin {
    fn answer(rule: String, _call: Vec<u8>) -> Result<Vec<u8>, String> {
        match rule.as_str() {
            verdigris_plugin::CARDS_RULE => {
                let mut cards = Cards::default();
                crate::cards(&mut cards);
                postcard::to_allocvec(&cards)
                    .map_err(|error| format!("cards: cannot encode the reply: {error}"))
            }
            "test/loop-forever" => loop {
                std::hint::spin_loop();
            },
            "test/panic" => std::process::abort(),
            "test/first-card" => {
                let mut cards = Cards::default();
                crate::cards(&mut cards);
                cards.requests.truncate(1);
                postcard::to_allocvec(&cards)
                    .map_err(|error| format!("cards: cannot encode the reply: {error}"))
            }
            other => Err(format!("unknown rule: {other}")),
        }
    }
}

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
        whenever(YOU.provided(GAIN_LIFE), |_| put_counters(magic_vocabulary::terms::CounterAmount { count: magic_vocabulary::terms::Amount::Fixed(1), kind: PLUS_ONE_PLUS_ONE }).on(THIS)),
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
