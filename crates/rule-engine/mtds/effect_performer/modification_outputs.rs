use crate::events;
use crate::players;
use crate::rules;
use magic_vocabulary::terms;

pub fn modification_outputs(
    _performer: &rules::EffectPerformer,
    modification: &terms::Modification,
    duration: terms::Duration,
    affected: &[players::PlayerId],
    cause: rules::EventId,
) -> Vec<rules::EffectOutput> {
    affected
        .iter()
        .map(|player| {
            rules::EffectOutput::Event(rules::AnyEvent::ApplyModification(
                events::ApplyModification {
                    target: terms::ObjectOrPlayer::Player(*player),
                    modification: modification.clone(),
                    duration,
                    cause,
                },
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::effects;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::modification_outputs;

    #[test]
    fn test_usage() {
        let (_game, [p1, _]) = MockGame::new([P1, P2]);
        let modification = terms::Modification::Spell(Box::new(effects::draw(1)));
        let outputs = modification_outputs(
            &rules::EffectPerformer,
            &modification,
            terms::Duration::Instant,
            &[p1.id],
            rules::EventId("608.2/resolve"),
        );
        assert_eq!(outputs.len(), 1);
    }
}
