use crate::players;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::logic::event::Event;
use magic_vocabulary::terms;

pub fn perform_for_each<E: Event>(
    performer: &rules::EffectPerformer,
    players: logic::Players,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
) -> Vec<rules::EffectOutput> {
    let rounds = context.resolve_subject(&terms::Subject::Each(players));
    bevy::log::trace!(
        target: "verdigris::608.2c",
        ?rounds,
        effect = ?effect.kind,
        "for_each: applying the effect once per named player"
    );
    let mut outputs = Vec::new();
    let no_players: &[players::PlayerId] = &[];
    for player in rounds {
        let round_context = rules::EffectContext {
            players: no_players,
            ..context.clone()
        };
        let bound = performer.bind_each_player(effect, player);
        outputs.extend(performer.perform(&bound, &round_context));
    }
    outputs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::events;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::OPPONENT;
    use magic_vocabulary::card_text;

    use super::perform_for_each;

    #[test]
    fn test_usage() {
        let (mut game, [_, p2, _]) = MockGame::new([P1, P2, P3]);
        let event = events::Draw {
            drawn: Vec::new(),
            player: p2.id,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = rules::EffectContext::for_event(&event, &answers, &[], &[]);
                let effect =
                    card_text::draw(1).affected_by(magic_vocabulary::terms::ArgRef::EachPlayer);
                let outputs =
                    perform_for_each(&rules::EffectPerformer, OPPONENT, &effect, &context);
                assert_eq!(outputs.len(), 2, "one round per opponent");
            })
            .unwrap();
    }
}
