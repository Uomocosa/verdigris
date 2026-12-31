use bevy::prelude::Entity;
use verdigris_plugin::GuestQuestion;

use crate::players;
use crate::plugins;

pub fn translate_questions(
    wasm: &plugins::WasmRule,
    guest_questions: Vec<GuestQuestion>,
) -> Result<Vec<plugins::PendingQuestion>, String> {
    let mut questions = Vec::new();
    for question in guest_questions {
        let mut among = Vec::new();
        for handle in question.among {
            among.push(wasm.translate_entity(Entity::from_bits(u64::from(handle)))?);
        }
        questions.push(plugins::PendingQuestion {
            id: question.id,
            player: players::PlayerId(
                wasm.translate_entity(Entity::from_bits(u64::from(question.player)))?,
            ),
            count: question.count,
            among,
        });
    }
    Ok(questions)
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;
    use verdigris_plugin::GuestQuestion;

    use crate::players;
    use crate::plugins::WasmRule;

    use super::translate_questions;

    #[test]
    fn test_usage() {
        let player = players::PlayerId(Entity::from_bits(9));
        let mut wasm = WasmRule::from_wasm(&[], 10, 0);
        let handle = wasm.handle_for(player);
        let object_handle = wasm.handle_for_entity(Entity::from_bits(42));
        let questions = translate_questions(
            &wasm,
            vec![GuestQuestion {
                id: magic_vocabulary::terms::ChoiceId("test/choice"),
                player: handle,
                count: 1,
                among: vec![object_handle],
            }],
        )
        .unwrap();
        assert_eq!(questions.len(), 1);
        assert_eq!(
            questions.first().map(|question| question.player),
            Some(player)
        );
        assert_eq!(
            questions.first().map(|question| question.among.clone()),
            Some(vec![Entity::from_bits(42)])
        );
        assert!(
            translate_questions(
                &wasm,
                vec![GuestQuestion {
                    id: magic_vocabulary::terms::ChoiceId("test/choice"),
                    player: 424_242,
                    count: 1,
                    among: Vec::new(),
                }],
            )
            .is_err()
        );
    }
}
