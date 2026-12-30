use bevy::prelude::Entity;

use crate::rules;
use magic_vocabulary::logic;
use magic_vocabulary::terms;

pub fn bind_each_object_kind(
    performer: &rules::EffectPerformer,
    kind: &terms::EffectKind,
    object: Entity,
) -> terms::EffectKind {
    let bind = |reference: terms::ArgRef| {
        if reference == terms::ArgRef::EachObject {
            terms::ArgRef::Entity(object)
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
            *when = performer.bind_each_object_condition(when, object);
            *then = performer.bind_each_object_kind(then, object).into();
            *otherwise = performer.bind_each_object_kind(otherwise, object).into();
        }
        terms::EffectKind::Each(_, nested) => {
            *nested = performer.bind_each_object_kind(nested, object).into();
        }
        terms::EffectKind::ForEachPlayers { players, effect } => {
            if let logic::Players::OtherThan(excluded) = players {
                *excluded = bind(*excluded);
            }
            *effect = performer.bind_each_object(effect, object).into();
        }
        terms::EffectKind::ForEachObjects { filter, effect } => {
            let _ = filter;
            *effect = performer.bind_each_object(effect, object).into();
        }
        terms::EffectKind::MayOrElse { then, otherwise } => {
            *then = performer.bind_each_object(then, object).into();
            *otherwise = performer.bind_each_object(otherwise, object).into();
        }
        terms::EffectKind::CreateDelayedTrigger(ability) => {
            ability.effect = performer.bind_each_object(&ability.effect, object);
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
    use crate::BATTLEFIELD;
    use crate::rules;
    use crate::testing::*;
    use magic_vocabulary::card_text;
    use magic_vocabulary::terms;

    use super::bind_each_object_kind;

    #[test]
    fn test_usage() -> TestResult {
        let (game, [p1, _p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let performer = rules::EffectPerformer;
        let effect = card_text::for_each(card_text::creature(), |it| {
            card_text::create(1, card_text::copy_of(magic_vocabulary::THIS)).attacking(it)
        });
        let terms::EffectKind::ForEachObjects { effect: nested, .. } = &effect.kind else {
            panic!("a for_each effect over objects");
        };
        let bound = bind_each_object_kind(&performer, &nested.kind, *bears);
        let terms::EffectKind::CreateCopyTokens { attacking, .. } = &bound else {
            panic!("a copy-token creation");
        };
        assert_eq!(
            *attacking,
            Some(terms::ArgRef::Entity(*bears)),
            "the round's object replaces EachObject"
        );
        Ok(())
    }
}
