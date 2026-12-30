use crate::cards;
use crate::sdk::{
    Answer, CardId, GameView, PermanentInfo, PlayerId, ViewSource, ZoneCards, ZoneKind,
};
use crate::zones;

pub fn snapshot(source: &ViewSource, answers: Vec<Answer>) -> GameView {
    let mut zone_cards = Vec::new();
    for (entity, kind, owner) in source.zones.iter() {
        let cards = source.contents.get(entity).map_or_else(
            |_| Vec::new(),
            |contents| contents.iter().map(|card| CardId(card.to_bits())).collect(),
        );
        zone_cards.push(ZoneCards {
            owner: owner.map(|owner| PlayerId((**owner).to_bits())),
            kind: match kind {
                zones::ZoneName::Library => ZoneKind::Library,
                zones::ZoneName::Hand => ZoneKind::Hand,
                zones::ZoneName::Battlefield => ZoneKind::Battlefield,
                zones::ZoneName::Graveyard => ZoneKind::Graveyard,
                zones::ZoneName::Exile => ZoneKind::Exile,
                zones::ZoneName::Stack => ZoneKind::Stack,
                zones::ZoneName::Command => ZoneKind::Command,
            },
            cards,
        });
    }
    let mut permanents = Vec::new();
    for (entity, controller) in source.permanents.iter() {
        let current = source.answers.characteristics(entity, false);
        permanents.push(PermanentInfo {
            card: CardId(entity.to_bits()),
            controller: PlayerId((**controller).to_bits()),
            name: current.name.as_str().to_owned(),
            legendary: current.supertypes.contains(&cards::Supertype::Legendary),
        });
    }
    GameView {
        zones: zone_cards,
        permanents,
        answers,
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::sdk::ViewSource;
    use crate::testing::*;

    use super::snapshot;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([ISAMARU_HOUND_OF_KONDA]), P2]);
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.app
            .world_mut()
            .run_system_once(move |source: ViewSource| {
                let view = snapshot(&source, Vec::new());
                assert_eq!(view.permanents.len(), 1);
                assert!(view.permanents[0].legendary);
                assert_eq!(
                    view.permanents[0].controller,
                    crate::sdk::PlayerId(p1.id.to_bits())
                );
                assert!(view.zones.iter().any(|zone| zone.cards.len() == 12));
            })
            .unwrap();
        Ok(())
    }
}
