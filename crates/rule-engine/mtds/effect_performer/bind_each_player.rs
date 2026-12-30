use crate::players;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

pub fn bind_each_player(
    performer: &rules::EffectPerformer,
    effect: &logic::Effect,
    player: players::PlayerId,
) -> logic::Effect {
    let bind = |reference: terms::ArgRef| {
        if reference == terms::ArgRef::EachPlayer {
            terms::ArgRef::Entity(*player)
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
        kind: performer.bind_each_kind(&effect.kind, player),
        follow_ups: std::array::from_fn(|i| {
            effect
                .follow_ups
                .get(i)
                .and_then(|kind| kind.as_ref())
                .map(|kind| performer.bind_each_kind(kind, player))
        }),
        then: effect.then.as_deref().map(|next| Box::new(performer.bind_each_player(next, player))),
        target: effect.target.clone(),
        affected: effect.affected.map(bound_subject),
        duration: effect.duration,
        may: effect.may,
        object: effect.object.map(bind),
    }
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::bind_each_player;

    #[test]
    fn test_usage() {
        let (_game, [_, p2, _]) = MockGame::new([P1, P2, P3]);
        let performer = rules::EffectPerformer;
        let effect =
            magic_vocabulary::card_text::for_each(magic_vocabulary::OPPONENT, |opponent| {
                magic_vocabulary::card_text::create(
                    1,
                    magic_vocabulary::card_text::copy_of(magic_vocabulary::THIS),
                )
                .attacking(opponent)
            });
        let terms::EffectKind::ForEachPlayers { effect: nested, .. } = &effect.kind else {
            panic!("a for_each effect");
        };
        let bound = bind_each_player(&performer, nested, p2.id);
        let terms::EffectKind::CreateCopyTokens { attacking, .. } = &bound.kind else {
            panic!("a copy-token creation");
        };
        assert_eq!(
            *attacking,
            Some(terms::ArgRef::Entity(*p2.id)),
            "the round's player replaces EachPlayer"
        );
    }
}
