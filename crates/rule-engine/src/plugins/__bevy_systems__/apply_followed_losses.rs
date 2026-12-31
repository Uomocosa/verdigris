use bevy::prelude::{Commands, Entity, MessageReader};

use crate::Did;
use crate::events;
use crate::players;
use crate::rules;

pub fn apply_followed_losses(
    mut losses: MessageReader<Did<events::LoseLife>>,
    mut commands: Commands,
    answers: rules::Rules,
) {
    let mut followed_losses: Vec<HeldFollowUp> = Vec::new();
    for loss in losses.read() {
        let Some(then) = &loss.then else {
            continue;
        };
        let held = followed_losses.iter_mut().find(|held| {
            held.spell == loss.spell
                && held.source == loss.source
                && held.controller == loss.controller
                && held.cause == loss.cause
                && loss.then.as_deref().is_some_and(|then| &held.then == then)
        });
        match held {
            Some(held) => held.lost = held.lost.saturating_add(loss.amount),
            None => followed_losses.push(HeldFollowUp {
                spell: loss.spell,
                source: loss.source,
                controller: loss.controller,
                cause: loss.cause,
                then: (**then).clone(),
                lost: loss.amount,
            }),
        }
    }
    for held in followed_losses {
        bevy::log::trace!(
            target: "verdigris::119.3",
            source = ?held.source,
            lost = held.lost,
            "applying the follow-up after the losses it followed are lost"
        );
        let follow_up = rules::FollowUp::new(held.source, held.controller, held.cause, Vec::new());
        let event = events::AbilityContext {
            spell_or_ability: held.spell,
        };
        let mut context = follow_up.context(&event, &answers);
        context.life_lost_by_previous_effect = held.lost;
        follow_up.perform_with_context(&held.then, &context, &mut commands);
    }
}

struct HeldFollowUp {
    spell: Entity,
    source: Entity,
    controller: players::PlayerId,
    cause: rules::EventId,
    then: magic_vocabulary::logic::Effect,
    lost: u32,
}
