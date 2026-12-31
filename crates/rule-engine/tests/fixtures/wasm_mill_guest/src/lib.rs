use bevy::prelude::Entity;
use magic_vocabulary::events::{GainLife, LoseLife, Mill};
use magic_vocabulary::logic::{Action, EventById, Outcome};
use magic_vocabulary::prelude::{
    EXILE, GRAVEYARD, LEGENDARY, LIBRARY, OWNER, at_most, creature, permanent, put, top, toughness,
};
use magic_vocabulary::terms::{ComponentId, EventId, Subject, Zone};
use verdigris_plugin::Events;

#[must_use]
pub fn mill_into_exile(mill: Mill) -> Outcome {
    put(top(mill.amount).of(LIBRARY.of(mill.player))).into(EXILE.of(mill.player))
}

#[must_use]
pub fn lose_life_rule(events: &Events) -> Outcome {
    let mut losses: Outcome = events
        .resolve::<LoseLife>()
        .into_iter()
        .map(|loss| {
            let LoseLife {
                player,
                amount,
                then,
                ..
            } = loss;
            drop(then);
            player.life().decrease(amount)
        })
        .collect();
    let gains: Outcome = events
        .resolve::<GainLife>()
        .into_iter()
        .map(|gain| {
            let GainLife { player, amount } = gain;
            player.life().increase(amount)
        })
        .collect();
    losses.actions.extend(gains.actions);
    losses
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

pub fn world_rule(game: &magic_engine::Game) -> Result<Outcome, verdigris_plugin::Waiting> {
    let worlds: Vec<Entity> = game
        .permanents
        .iter()
        .filter(|permanent| {
            permanent.supertypes.contains(&magic_vocabulary::terms::Supertype::World)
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
    let chosen = game.ask_one_of(
        magic_vocabulary::terms::ChoiceId("507.1"),
        active.id,
        &opponents,
    )?;
    Ok(Outcome {
        actions: vec![magic_vocabulary::logic::Action::becomes(
            chosen.0,
            magic_vocabulary::terms::DefendingPlayer::ID,
            true,
        )],
    })
}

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
        let chosen = game.ask_one_of(
            magic_vocabulary::terms::ChoiceId("test/mill-choice"),
            mill.player,
            &among,
        )?;
        outcomes.push(put(vec![chosen.0]).into(EXILE.of(OWNER)));
    }
    Ok(outcomes.into_iter().collect())
}

#[must_use]
pub fn loop_forever(_events: &Events) -> Outcome {
    loop {
        std::hint::spin_loop();
    }
}

#[must_use]
pub fn panics(_events: &Events) -> Outcome {
    std::process::abort()
}

#[must_use]
pub fn too_much_memory(_events: &Events) -> Outcome {
    let huge = vec![1_u8; 64 * 1024 * 1024];
    std::hint::black_box(huge.iter().sum::<u8>());
    Outcome::nothing()
}

#[must_use]
pub fn unknown_handle(mill: Mill) -> Outcome {
    let mut outcome = mill_into_exile(mill);
    for action in &mut outcome.actions {
        if let Action::Put {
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
    outcome
}

#[must_use]
pub fn bogus_event(_events: &Events) -> Outcome {
    Outcome {
        actions: vec![Action::Event {
            event: EventById {
                id: EventId("999.9/bogus"),
                args: Vec::new(),
            },
        }],
    }
}

#[must_use]
pub fn bogus_number(_events: &Events) -> Outcome {
    Outcome {
        actions: vec![Action::ChangeNumber {
            subject: Entity::from_bits(1),
            number: ComponentId("999/bogus"),
            delta: 1,
        }],
    }
}

#[must_use]
pub fn bogus_state(_events: &Events) -> Outcome {
    Outcome {
        actions: vec![Action::Becomes {
            subject: Entity::from_bits(1),
            state: ComponentId("999/bogus"),
            held: true,
        }],
    }
}

verdigris_plugin::wasm_rules! {
    game: magic_engine::Game;
    "701.17a" => mill_into_exile,
    "119.3" => lose_life_rule,
    "added:life" => lose_life_rule,
    "704.5f" => zero_toughness,
    "704.5j" => legend_rule,
    "704.5a" => zero_life_rule,
    "704.5k" => world_rule,
    "507.1" => defending_player_rule,
    "test/mill-asking" => mill_asking_rule,
    "test/loop-forever" => loop_forever,
    "test/panic" => panics,
    "test/too-much-memory" => too_much_memory,
    "test/unknown-handle" => unknown_handle,
    "test/bogus-event" => bogus_event,
    "test/bogus-number" => bogus_number,
    "test/bogus-state" => bogus_state,
}
