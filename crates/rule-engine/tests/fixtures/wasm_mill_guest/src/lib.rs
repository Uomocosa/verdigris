//! Guest side of the wasm-mill trial, generalised: one guest that runs any
//! rule the host hands it events for, through the `verdigris-plugin` author
//! API (`Guest::per_event` fans the moment's events out inside the plugin).
//!
//! Wire: input `(switch, Call)` postcard bytes — `Call` is
//! `{ events: Vec<EventById>, game }`, each event naming its player (or
//! object) by the handle the host issued; output `Reply` postcard bytes.
//!
//! `switch` is host-supplied for the misbehaving-plugin tests only: 0 run
//! the rule, 1 loop forever, 2 panic, 3 return an unknown player handle, 4
//! allocate far more memory than the host allows, 5 run the rule (the
//! lose-life pilot), 6 return an unknown event id, 7 return an unknown
//! number id, 8 return an unknown state id.

use bevy::prelude::Entity;
use magic_vocabulary::events::{GainLife, LoseLife, Mill};
use magic_vocabulary::logic::event::Event as _;
use magic_vocabulary::logic::{Action, EventById, Outcome};
use magic_vocabulary::prelude::{EXILE, GRAVEYARD, LEGENDARY, LIBRARY, OWNER, at_most, creature, permanent, put, top, toughness};
use magic_vocabulary::terms::{ComponentId, EventId, Subject, Zone};
use verdigris_plugin::{Call, Guest, Reply};

pub fn mill_into_exile(mill: Mill) -> Outcome {
    put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player))
}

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

pub fn zero_toughness(game: &magic_engine::Game) -> Result<Outcome, verdigris_plugin::Waiting> {
    Ok(put(game.all(creature() & toughness().is(at_most(0)))).into(GRAVEYARD.of(OWNER)))
}

pub fn legend_rule(game: &magic_engine::Game) -> Result<Outcome, verdigris_plugin::Waiting> {
    let copies = game
        .all(permanent() & LEGENDARY)
        .group_by(|a, b| a.name() == b.name() && a.controller() == b.controller());
    let kept = game.ask(&magic_vocabulary::CONTROLLER.choose(1, &copies))?;
    Ok(put(copies.except(&kept)).into(GRAVEYARD.of(OWNER)))
}

pub fn zero_life_rule(game: &magic_engine::Game) -> Result<Outcome, verdigris_plugin::Waiting> {
    Ok(game.each_player(|player| player.lose_the_game().when(player.life() <= 0)))
}

/// The filled snapshot carries no entered-the-battlefield time, so this guest buries every
/// world permanent when there are two or more: right for the tie case the test uses, and a
/// named approximation until the snapshot carries the time (see report-onegame.md).
pub fn world_rule(game: &magic_engine::Game) -> Result<Outcome, verdigris_plugin::Waiting> {
    let worlds: Vec<Entity> = game
        .permanents
        .iter()
        .filter(|permanent| {
            permanent
                .supertypes
                .contains(&magic_vocabulary::terms::Supertype::World)
        })
        .map(|permanent| Entity::from_bits(u64::from(permanent.handle)))
        .collect();
    if worlds.len() < 2 {
        return Ok(Outcome::nothing());
    }
    Ok(put(worlds).into(GRAVEYARD.of(OWNER)))
}

pub fn defending_player_rule(
    game: &magic_engine::Game,
) -> Result<Outcome, verdigris_plugin::Waiting> {
    use magic_vocabulary::logic::{ComponentIdentity as _, Step};
    if game.step != Some(Step::BeginningOfCombat) {
        return Ok(Outcome::nothing());
    }
    let Some(active) = game.active_player() else {
        return Ok(Outcome::nothing());
    };
    let opponents = game.opponents_of(active.id);
    if opponents.len() < 2 {
        return Ok(Outcome::nothing());
    }
    let chosen = game.ask_one_of(magic_vocabulary::terms::ChoiceId("507.1"), active.id, &opponents)?;
    Ok(Outcome {
        actions: vec![magic_vocabulary::logic::Action::becomes(
            chosen.0,
            magic_vocabulary::terms::DefendingPlayer::ID,
            true,
        )],
    })
}

/// Switch 9: a performed-event guest that asks (the known-bug test): exile the permanent
/// the milling player chooses among the permanents in the game.
pub fn mill_asking_rule(
    game: &magic_engine::Game,
    events: &verdigris_plugin::Events,
) -> Result<Outcome, verdigris_plugin::Waiting> {
    let mut outcomes: Vec<Outcome> = Vec::new();
    for mill in events.resolve::<Mill>() {
        let among: Vec<magic_vocabulary::terms::PlayerId> = game
            .permanents
            .iter()
            .map(|permanent| {
                magic_vocabulary::terms::PlayerId(Entity::from_bits(u64::from(permanent.handle)))
            })
            .collect();
        if among.is_empty() {
            continue;
        }
        let chosen = game.ask_one_of(magic_vocabulary::terms::ChoiceId("test/mill-choice"), mill.player, &among)?;
        outcomes.push(put(vec![chosen.0]).into(EXILE.of(OWNER)));
    }
    Ok(outcomes.into_iter().collect())
}

pub fn gain_life_rule(gain: GainLife) -> Outcome {
    let GainLife { player, amount } = gain;
    player.life().increase(amount)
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
    let (switch, call): (u32, Call<magic_engine::Game>) =
        postcard::from_bytes(input).unwrap_or((0, Call::default()));
    match switch {
        1 => loop {
            std::hint::spin_loop();
        },
        2 => panic!("guest panic (trial switch 2)"),
        4 => {
            let huge = vec![1_u8; 64 * 1024 * 1024];
            std::hint::black_box(huge.iter().sum::<u8>());
        }
        _ => {}
    }
    let call_bytes = postcard::to_allocvec(&call).unwrap_or_default();
    let mut reply_bytes = match switch {
        6 => postcard::to_allocvec(&Reply {
            outcome: Outcome {
                actions: vec![Action::Event {
                    event: EventById {
                        id: EventId("999.9/bogus"),
                        args: Vec::new(),
                    },
                }],
            },
            questions: Vec::new(),
        })
        .unwrap_or_default(),
        7 => postcard::to_allocvec(&Reply {
            outcome: Outcome {
                actions: vec![Action::ChangeNumber {
                    subject: Entity::from_bits(1),
                    number: ComponentId("999/bogus"),
                    delta: 1,
                }],
            },
            questions: Vec::new(),
        })
        .unwrap_or_default(),
        8 => postcard::to_allocvec(&Reply {
            outcome: Outcome {
                actions: vec![Action::Becomes {
                    subject: Entity::from_bits(1),
                    state: ComponentId("999/bogus"),
                    held: true,
                }],
            },
            questions: Vec::new(),
        })
        .unwrap_or_default(),
        _ if call.events.iter().any(|event| event.id == EventId("704.5f/zero-toughness")) => {
            Guest::game::<magic_engine::Game, _>(&call_bytes, zero_toughness)
        }
        _ if call.events.iter().any(|event| event.id == EventId("704.5j/legend-rule")) => {
            Guest::game::<magic_engine::Game, _>(&call_bytes, legend_rule)
        }
        _ if call.events.iter().any(|event| event.id == EventId("704.5a")) => {
            Guest::game::<magic_engine::Game, _>(&call_bytes, zero_life_rule)
        }
        _ if call.events.iter().any(|event| event.id == EventId("704.5k") || event.id == EventId("704.5k/world-rule")) => {
            Guest::game::<magic_engine::Game, _>(&call_bytes, world_rule)
        }
        _ if call.events.iter().any(|event| event.id == EventId("507.1")) => {
            Guest::game::<magic_engine::Game, _>(&call_bytes, defending_player_rule)
        }
        _ if switch == 9 => Guest::game_and_events::<magic_engine::Game, _>(&call_bytes, mill_asking_rule),
        _ if call.events.iter().any(|event| event.id == Mill::ID) => {
            Guest::per_event::<Mill, magic_engine::Game, _>(&call_bytes, mill_into_exile)
        }
        _ if call.events.iter().any(|event| event.id == GainLife::ID) => {
            Guest::per_event::<GainLife, magic_engine::Game, _>(&call_bytes, gain_life_rule)
        }
        _ => Guest::per_event::<LoseLife, magic_engine::Game, _>(&call_bytes, lose_life_rule),
    };
    if switch == 3 {
        if let Ok(mut reply) = postcard::from_bytes::<Reply>(&reply_bytes) {
            for action in &mut reply.outcome.actions {
                if let Action::Put {
                    zone:
                        Zone::Owned {
                            of: Subject::One(entity),
                            ..
                        },
                    ..
                } = action
                {
                    *entity =
                        magic_vocabulary::terms::ArgRef::Entity(Entity::from_bits(424_242));
                }
            }
            reply_bytes = postcard::to_allocvec(&reply).unwrap_or_default();
        }
    }
    let out_len = reply_bytes.len() as u64;
    let boxed = reply_bytes.into_boxed_slice();
    let out_ptr = Box::leak(boxed).as_ptr() as u64;
    out_ptr | (out_len << 32)
}
