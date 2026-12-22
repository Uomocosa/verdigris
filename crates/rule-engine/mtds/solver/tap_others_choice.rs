use bevy::prelude::Entity;

use crate::actions;
use crate::cards;
use crate::effects;
use crate::events;
use crate::players;
use crate::rules;
use vocabulary::terms;

pub fn tap_others_choice(
    player: players::PlayerId,
    pick_source: Option<Entity>,
    source: Entity,
    spec: terms::TapOthers,
    candidates: u32,
) -> actions::PickChoice {
    let (at_least, count) = match spec {
        terms::TapOthers::TotalPower(total) => (*total, actions::Count::up_to(candidates)),
        terms::TapOthers::OneOther => (0, actions::Count::exactly(1)),
    };
    actions::PickChoice {
        id: actions::ChoiceId("602.2/tap-others"),
        player,
        source: pick_source,
        among: actions::Candidates::Matching {
            filter: effects::Filter::permanent()
                & effects::Filter::card_type(terms::CardType::Creature)
                & effects::Filter::controlled_by(rules::Players::You)
                & !effects::Filter::source()
                & !rules::has::<cards::Tapped>(),
            context: events::AbilityContext {
                spell_or_ability: source,
            },
            check: actions::CandidateCheck::TotalPower { at_least },
        },
        count,
        ordered: false,
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::actions;
    use crate::testing::*;
    use vocabulary::terms;

    use super::tap_others_choice;

    #[test]
    fn test_usage() {
        let (game, [p1, _p2]) = MockGame::new([P1, P2]);
        let source = game.zone_entity(p1, BATTLEFIELD).unwrap();
        let choice = tap_others_choice(
            p1.id,
            Some(source),
            source,
            terms::TapOthers::TotalPower(terms::TotalPower(1)),
            3,
        );
        assert_eq!(choice.id, actions::ChoiceId("602.2/tap-others"));
        assert_eq!(choice.player, p1.id);
        assert_eq!(choice.source, Some(source));
        assert_eq!(choice.count, actions::Count::up_to(3));
        assert!(!choice.ordered);
        let one = tap_others_choice(p1.id, Some(source), source, terms::TapOthers::OneOther, 3);
        assert_eq!(
            one.count,
            actions::Count::exactly(1),
            "702.184a: another creature is one"
        );
    }
}
