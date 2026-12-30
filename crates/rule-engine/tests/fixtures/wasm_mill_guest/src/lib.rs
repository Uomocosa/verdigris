//! Guest side of the wasm-mill trial: a plugin rule written with `magic-vocabulary`, plus
//! the wire shim the host calls.
//!
//! Wire, both ways postcard bytes:
//! input:  `(switch, Vec<Mill>)` — the mill events, each naming its player by the
//!         handle the host issued (a `PlayerId` whose entity bits are the handle;
//!         the guest never sees a real entity)
//! output: `magic_vocabulary::logic::Outcome`
//!
//! `switch` is host-supplied for the misbehaving-plugin tests only: 0 run the rule,
//! 1 loop forever, 2 panic, 3 return an unknown player handle, 4 allocate far more
//! memory than the host allows.

use bevy::prelude::Entity;
use magic_vocabulary::events::{LoseLife, Mill};
use magic_vocabulary::logic::Outcome;
use magic_vocabulary::prelude::{put, top, EXILE, LIBRARY};
use magic_vocabulary::terms::{Subject, Zone};

/// What the host handed the guest: the mill events to resolve. (In a plugin `Events`
/// cannot be the engine's Bevy type; this small one holds what the host sends.)
pub struct Events {
    mills: Vec<Mill>,
}

pub trait EventList: Sized {
    fn take(events: &Events) -> Vec<Self>;
}

impl EventList for Mill {
    fn take(events: &Events) -> Vec<Self> {
        events.mills.clone()
    }
}

impl Events {
    pub fn resolve<E: EventList>(&mut self) -> Vec<E> {
        E::take(self)
    }
}

/// The rule an author writes. Mill, but into exile.
pub fn mill_into_exile(mut events: Events) -> Outcome {
    events
        .resolve::<Mill>()
        .into_iter()
        .map(|mill| put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player)))
        .collect()
}

/// The rule an author writes for 119.3: it receives its event as a plain parameter.
pub fn lose_life_rule(loss: LoseLife) -> Outcome {
    let LoseLife {
        player,
        amount,
        then,
        ..
    } = loss;
    drop(then);
    player.life().decrease(amount)
}

#[no_mangle]
pub extern "C" fn verdigris_alloc(len: u32) -> u32 {
    let layout = std::alloc::Layout::from_size_align((len as usize).max(1), 8)
        .unwrap_or(std::alloc::Layout::new::<u8>());
    let ptr = unsafe { std::alloc::alloc(layout) };
    ptr as u32
}

#[no_mangle]
pub extern "C" fn verdigris_run(ptr: u32, len: u32) -> u64 {
    let input = unsafe { std::slice::from_raw_parts(ptr as *const u8, len as usize) };
    let (switch, mills, losses): (u32, Vec<Mill>, Vec<magic_vocabulary::logic::EventById>) =
        postcard::from_bytes(input).unwrap_or_default();
    match switch {
        1 => loop {
            std::hint::spin_loop();
        },
        2 => panic!("guest panic (trial switch 2)"),
        4 => {
            // 64 MiB, four times the host's 16 MiB memory limit.
            let huge = vec![1_u8; 64 * 1024 * 1024];
            std::hint::black_box(huge.iter().sum::<u8>());
        }
        _ => {}
    }
    let mut outcome = if switch == 5 {
        losses
            .into_iter()
            .filter_map(|event| match (event.player(), event.amount()) {
                (Some(player), Some(amount)) => Some(lose_life_rule(LoseLife::by(player, amount))),
                _ => None,
            })
            .collect()
    } else {
        mill_into_exile(Events { mills })
    };
    if switch == 3 {
        for action in &mut outcome.actions {
            if let magic_vocabulary::logic::Action::Put {
                zone:
                    Zone::Owned {
                        of: Subject::One(entity),
                        ..
                    },
                ..
            } = action
            {
                *entity = magic_vocabulary::terms::ArgRef::Entity(Entity::from_bits(424_242));
            }
        }
    }
    let out = postcard::to_allocvec(&outcome).unwrap_or_default();
    let out_len = out.len() as u64;
    let boxed = out.into_boxed_slice();
    let out_ptr = Box::leak(boxed).as_ptr() as u64;
    out_ptr | (out_len << 32)
}
