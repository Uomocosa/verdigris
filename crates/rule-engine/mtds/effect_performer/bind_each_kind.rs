use crate::players;
use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

pub fn bind_each_kind(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    player: players::PlayerId,
) -> terms::EffectKind {
    let bind = |reference: terms::ArgRef| {
        if reference == terms::ArgRef::EachPlayer {
            terms::ArgRef::Entity(*player)
        } else {
            reference
        }
    };
    let mut bound = (*kind).clone();
    match &mut bound {
        terms::EffectKind::CreateTokens { attacking, .. }
        | terms::EffectKind::CreateCopyTokens { attacking, .. } => {
            *attacking = attacking.map(bind);
        }
        terms::EffectKind::BecomeAttacking {
            player: attacked, ..
        } => {
            *attacked = bind(*attacked);
        }
        terms::EffectKind::Conditional {
            when,
            then,
            otherwise,
        } => {
            *when = performer.bind_each_condition(when, player);
            *then = performer.bind_each_kind(then, player).into();
            *otherwise = performer.bind_each_kind(otherwise, player).into();
        }
        terms::EffectKind::Each(_, nested) => {
            *nested = performer.bind_each_kind(nested, player).into();
        }
        terms::EffectKind::ForEachPlayers { players, effect } => {
            if let logic::Players::OtherThan(excluded) = players {
                *excluded = bind(*excluded);
            }
            *effect = performer.bind_each_player(effect, player).into();
        }
        terms::EffectKind::ForEachObjects { effect, .. } => {
            *effect = performer.bind_each_player(effect, player).into();
        }
        terms::EffectKind::MayOrElse { then, otherwise } => {
            *then = performer.bind_each_player(then, player).into();
            *otherwise = performer.bind_each_player(otherwise, player).into();
        }
        terms::EffectKind::CreateDelayedTrigger(ability) => {
            ability.effect = performer.bind_each_player(&ability.effect, player);
        }
        terms::EffectKind::ApplyModification(terms::Modification::Rule(change)) => {
            if let terms::Change::MustAttack { defender } = &mut change.change {
                *defender = bind(*defender);
            }
            if let terms::Change::MustBlock { attacker } = &mut change.change {
                *attacker = bind(*attacker);
            }
        }
        _ => {}
    }
    bound
}

#[cfg(test)]
mod tests {
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::terms;

    use super::bind_each_kind;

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
        let bound = bind_each_kind(&performer, &nested.kind, p2.id);
        let terms::EffectKind::CreateCopyTokens { attacking, .. } = &bound else {
            panic!("a copy-token creation");
        };
        assert_eq!(
            *attacking,
            Some(terms::ArgRef::Entity(*p2.id)),
            "the round's player replaces EachPlayer"
        );
    }
}
