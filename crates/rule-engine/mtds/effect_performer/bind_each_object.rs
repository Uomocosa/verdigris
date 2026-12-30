use bevy::prelude::Entity;

use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

pub fn bind_each_object(
    performer: &rules::EffectPerformer,
    effect: &logic::Effect,
    object: Entity,
) -> logic::Effect {
    let bind = |reference: terms::ArgRef| {
        if reference == terms::ArgRef::EachObject {
            terms::ArgRef::Entity(object)
        } else {
            reference
        }
    };
    let bound_players = |players: logic::Players| match players {
        logic::Players::OtherThan(excluded) => logic::Players::OtherThan(bind(excluded)),
        other => other,
    };
    let bound_subject = |subject: terms::Subject| match subject {
        terms::Subject::One(reference) => terms::Subject::One(bind(reference)),
        terms::Subject::Each(players) => terms::Subject::Each(bound_players(players)),
        terms::Subject::An(players) => terms::Subject::An(bound_players(players)),
    };
    logic::Effect {
        kind: performer.bind_each_object_kind(&effect.kind, object),
        follow_ups: std::array::from_fn(|i| {
            effect
                .follow_ups
                .get(i)
                .and_then(|kind| kind.as_ref())
                .map(|kind| performer.bind_each_object_kind(kind, object))
        }),
        then: effect.then.as_deref().map(|next| Box::new(performer.bind_each_object(next, object))),
        target: effect.target.clone(),
        affected: effect.affected.map(bound_subject),
        duration: effect.duration,
        may: effect.may,
        object: effect.object.map(bind),
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::card_text;
    use magic_vocabulary::terms;

    use super::bind_each_object;

    #[test]
    fn test_usage() -> TestResult {
        let (game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let performer = rules::EffectPerformer;
        let effect = card_text::for_each(card_text::creature(), card_text::destroy);
        let terms::EffectKind::ForEachObjects { effect: nested, .. } = &effect.kind else {
            panic!("a for_each effect over objects");
        };
        let bound = bind_each_object(&performer, nested, *bears);
        assert_eq!(
            bound.object,
            Some(terms::ArgRef::Entity(*bears)),
            "the round's object replaces EachObject"
        );
        assert_eq!(bound.kind, terms::EffectKind::Destroy);
        Ok(())
    }
}
