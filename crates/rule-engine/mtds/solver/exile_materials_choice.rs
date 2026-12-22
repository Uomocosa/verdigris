use bevy::prelude::Entity;

use crate::actions;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use vocabulary::terms;

pub fn exile_materials_choice(
    player: players::PlayerId,
    pick_source: Option<Entity>,
    source: Entity,
    spec: &terms::ExileMaterials,
) -> actions::PickChoice {
    let filter = ((*spec.filter).clone()
        & effects::Filter::permanent()
        & effects::Filter::controlled_by(rules::Players::You))
        | ((*spec.filter).clone()
            & effects::Filter::from_in_zone(
                terms::OwnedZoneName::new(terms::ZoneName::Graveyard).of(rules::YOU),
            ));
    actions::PickChoice {
        id: actions::ChoiceId("702.167a/materials"),
        player,
        source: pick_source,
        among: actions::Candidates::Matching {
            filter: filter & !effects::Filter::source(),
            context: events::AbilityContext {
                spell_or_ability: source,
            },
            check: actions::CandidateCheck::None,
        },
        count: actions::Count::from_range(spec.minimum, spec.maximum.unwrap_or(u32::MAX)),
        ordered: false,
    }
}

#[cfg(test)]
mod tests {
    use bevy::prelude::Entity;

    use crate::actions;
    use crate::effects;
    use crate::testing::*;
    use vocabulary::terms;

    use super::exile_materials_choice;

    #[test]
    fn test_usage() {
        let (_game, [p1, _]) = MockGame::new([P1, P2]);
        let source = Entity::from_raw_u32(1).unwrap();
        let spec = terms::ExileMaterials::exactly(
            1,
            effects::Filter::card_type(terms::CardType::Artifact),
        );
        let choice = exile_materials_choice(p1.id, Some(source), source, &spec);
        assert_eq!(choice.id, actions::ChoiceId("702.167a/materials"));
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.source, Some(source));
        assert_eq!(choice.count, actions::Count::exactly(1));
        assert!(!choice.ordered);
        let many = exile_materials_choice(
            p1.id,
            Some(source),
            source,
            &terms::ExileMaterials::one_or_more((*spec.filter).clone()),
        );
        assert_eq!(many.count.min, 1, "702.167a: one or more");
    }
}
