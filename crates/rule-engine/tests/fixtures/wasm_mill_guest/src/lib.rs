use bevy::prelude::Entity;
use magic_vocabulary::events::{GainLife, LoseLife, Mill, Untap};
use magic_vocabulary::logic::{Action, EventById, Outcome};
use magic_vocabulary::prelude::{
    EXILE, GRAVEYARD, LEGENDARY, LIBRARY, OWNER, creature, permanent, put, top,
};
use magic_vocabulary::terms::{ComponentId, EventId, PlayerId, Subject, Zone};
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
    Ok(game
        .each(creature())
        .with(|creature| creature.toughness() <= 0)
        .put_into(GRAVEYARD.of(OWNER)))
}

#[must_use]
pub fn tapped_creatures(game: &magic_engine::Game) -> Outcome {
    game.each(creature() & magic_vocabulary::card_text::tapped())
        .with(magic_engine::Object::tapped)
        .put_into(GRAVEYARD.of(OWNER))
}

#[must_use]
pub fn untapped_creatures(game: &magic_engine::Game) -> Outcome {
    game.each(creature() & !magic_vocabulary::card_text::tapped())
        .with(|creature| !creature.tapped())
        .put_into(GRAVEYARD.of(OWNER))
}

pub fn legend_rule(game: &magic_engine::Game) -> Result<Outcome, verdigris_plugin::Waiting> {
    let copies = game
        .all(permanent() & LEGENDARY)
        .group_by(|a, b| a.name() == b.name() && a.controller() == b.controller());
    let kept = game.ask(&magic_vocabulary::CONTROLLER.choose(1, &copies))?;
    Ok(put(copies.except(&kept)).into(GRAVEYARD.of(OWNER)))
}

pub fn zero_life_rule(game: &magic_engine::Game) -> Result<Outcome, verdigris_plugin::Waiting> {
    Ok(game.each(magic_vocabulary::PLAYER).with(|player| player.life() <= 0).lose_the_game())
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
    use magic_vocabulary::logic::{Becomes as _, Choose as _, Step};
    if game.step != Some(Step::BeginningOfCombat) {
        return Ok(Outcome::nothing());
    }
    let attacking_player = game.active_player().map(|player| player.id);
    let chosen = game.ask(attacking_player.choose(1, magic_vocabulary::OPPONENT))?;
    Ok(chosen.becomes(magic_vocabulary::DEFENDING_PLAYER_STATE))
}

pub fn mill_asking_rule(
    game: &magic_engine::Game,
    events: &verdigris_plugin::Events,
) -> Result<Outcome, verdigris_plugin::Waiting> {
    let mut outcomes: Vec<Outcome> = Vec::new();
    for mill in events.resolve::<Mill>() {
        let permanents = game.all(permanent());
        if permanents.cards.is_empty() {
            continue;
        }
        let groups = magic_vocabulary::logic::Groups {
            groups: vec![permanents.cards],
        };
        let chooser = magic_vocabulary::logic::Chooser::Player(mill.player);
        let chosen = game.ask(&chooser.choose(1, &groups))?;
        let chosen: Vec<Entity> = chosen.iter().map(|card| card.entity).collect();
        outcomes.push(put(chosen).into(EXILE.of(OWNER)));
    }
    Ok(outcomes.into_iter().collect())
}

pub fn mill_asking_twice_rule(
    game: &magic_engine::Game,
    events: &verdigris_plugin::Events,
) -> Result<Outcome, verdigris_plugin::Waiting> {
    let mut outcomes: Vec<Outcome> = Vec::new();
    for mill in events.resolve::<Mill>() {
        let permanents = game.all(permanent());
        if permanents.cards.len() < 2 {
            continue;
        }
        let chooser = magic_vocabulary::logic::Chooser::Player(mill.player);
        let first_group = magic_vocabulary::logic::Groups {
            groups: vec![permanents.cards.clone()],
        };
        let first = game.ask(&chooser.choose(1, &first_group))?;
        let first_exiled: Vec<Entity> = first.iter().map(|card| card.entity).collect();
        let rest: Vec<magic_vocabulary::terms::Card> = permanents
            .cards
            .iter()
            .filter(|card| !first_exiled.contains(&card.entity))
            .cloned()
            .collect();
        let rest_group = magic_vocabulary::logic::Groups { groups: vec![rest] };
        let second = game.ask(&chooser.choose(1, &rest_group))?;
        let mut exiled = first_exiled;
        exiled.extend(second.iter().map(|card| card.entity));
        outcomes.push(put(exiled).into(EXILE.of(OWNER)));
    }
    Ok(outcomes.into_iter().collect())
}

pub fn life_asking_rule(
    game: &magic_engine::Game,
    events: &verdigris_plugin::Events,
) -> Result<Outcome, verdigris_plugin::Waiting> {
    let mut outcomes: Vec<Outcome> = Vec::new();
    for loss in events.resolve::<LoseLife>() {
        outcomes.push(loss.player.life().decrease(loss.amount));
        let permanents = game.all(permanent());
        if permanents.cards.is_empty() {
            continue;
        }
        let groups = magic_vocabulary::logic::Groups {
            groups: vec![permanents.cards],
        };
        let chooser = magic_vocabulary::logic::Chooser::Player(loss.player);
        let chosen = game.ask(&chooser.choose(1, &groups))?;
        outcomes.push(
            put(chosen.iter().map(|card| card.entity).collect::<Vec<Entity>>())
                .into(EXILE.of(OWNER)),
        );
    }
    for gain in events.resolve::<GainLife>() {
        outcomes.push(gain.player.life().increase(gain.amount));
    }
    Ok(outcomes.into_iter().collect())
}

pub fn untap_asking_rule(
    game: &magic_engine::Game,
    events: &verdigris_plugin::Events,
) -> Result<Outcome, verdigris_plugin::Waiting> {
    let mut outcomes: Vec<Outcome> = Vec::new();
    for untap in events.resolve::<Untap>() {
        let Some(tapped) = game
            .permanents
            .iter()
            .find(|permanent| u64::from(permanent.handle) == untap.permanent.to_bits())
        else {
            continue;
        };
        let permanents = game.all(permanent());
        if permanents.cards.is_empty() {
            continue;
        }
        let groups = magic_vocabulary::logic::Groups {
            groups: vec![permanents.cards],
        };
        let chooser = magic_vocabulary::logic::Chooser::Player(PlayerId(Entity::from_bits(
            u64::from(tapped.controller),
        )));
        let chosen = game.ask(&chooser.choose(1, &groups))?;
        outcomes.push(
            put(chosen.iter().map(|card| card.entity).collect::<Vec<Entity>>())
                .into(EXILE.of(OWNER)),
        );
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
    "119.3" => life_asking_rule,
    "added:life" => lose_life_rule,
    "704.5f" => zero_toughness,
    "test/tapped-creatures" => tapped_creatures,
    "test/untapped-creatures" => untapped_creatures,
    "704.5j" => legend_rule,
    "704.5a" => zero_life_rule,
    "704.5k" => world_rule,
    "507.1" => defending_player_rule,
    "test/mill-asking" => mill_asking_rule,
    "test/mill-asking-twice" => mill_asking_twice_rule,
    "test/life-asking" => life_asking_rule,
    "added:untap" => untap_asking_rule,
    "test/loop-forever" => loop_forever,
    "test/panic" => panics,
    "test/too-much-memory" => too_much_memory,
    "test/unknown-handle" => unknown_handle,
    "test/bogus-event" => bogus_event,
    "test/bogus-number" => bogus_number,
    "test/bogus-state" => bogus_state,
}
