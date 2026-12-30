use crate::rules;
use vocabulary::logic;
use vocabulary::logic::event::Event;
use vocabulary::terms;

pub fn perform<E: Event>(
    performer: &rules::EffectPerformer,
    effect: &logic::Effect,
    context: &rules::EffectContext<'_, E>,
) -> Vec<rules::EffectOutput> {
    let (affected, permanent_target, _) = performer.resolve_effect_inputs(effect, context);
    let names_unresolved_top_card = effect
        .object
        .is_some_and(|object| matches!(object, terms::ArgRef::TopCardOfLibrary { .. }))
        && permanent_target.is_none();
    let amount = |amount: terms::Amount| performer.resolve_amount(&amount, context);
    let then = effect.then.as_deref();
    if rules::EffectPerformer::names_players_for_an_object_verb(effect) {
        bevy::log::warn!(
            target: "verdigris::effect",
            kind = ?effect.kind,
            "a verb for objects was given a group of players; it acts on no object"
        );
    }
    let named_subject = performer.named_subject(effect, context);
    let mut outputs = Vec::new();
    let mut kinds: Vec<terms::EffectKind> = std::iter::once(effect.kind.clone())
        .chain(effect.follow_ups.iter().flatten().cloned())
        .collect();
    let mut index = 0;
    while let Some(kind) = kinds.get(index).cloned() {
        index = index.saturating_add(1);
        if let terms::EffectKind::Conditional {
            when,
            then,
            otherwise,
        } = kind
        {
            let chosen = if context.answers.eval(&when, context.event, context.battlefield_target) {
                then
            } else {
                otherwise
            };
            kinds.insert(index, *chosen);
            continue;
        }
        if let terms::EffectKind::ForEachPlayers {
            players,
            effect: inner,
        } = &kind
        {
            outputs.extend(performer.perform_for_each(*players, inner, context));
            continue;
        }
        let from_a_group = matches!(kind, terms::EffectKind::Each(..));
        let Some((kind, targets)) =
            performer.kind_and_targets(kind, effect, context, permanent_target)
        else {
            continue;
        };
        for (target, cause) in targets.into_iter().map(|target| (target, context.cause)) {
            let object = target.or(context.chosen_target);
            outputs.extend(performer.perform_attach_effect(&kind, context, object, cause));
            outputs.extend(performer.perform_detach_effect(&kind, context, object, cause));
            outputs.extend(performer.perform_exchange_effect(&kind, context, object, cause));
            outputs.extend(
                performer.perform_life_effects(&kind, context, &affected, cause, amount, then),
            );
            outputs.extend(performer.perform_card_effects(
                &kind, context, &affected, target, effect.may, cause, amount, then,
            ));
            outputs.extend(performer.perform_game_effects(&kind, context, &affected, cause));
            outputs.extend(performer.perform_destruction_effects(
                &kind,
                context,
                target,
                if from_a_group {
                    rules::NamedSubject::Named(target)
                } else {
                    named_subject
                },
                names_unresolved_top_card,
                cause,
                effect.then.as_deref(),
            ));
            outputs.extend(performer.perform_status_effects(&kind, context, target, cause));
            outputs.extend(performer.perform_damage_effect(&kind, context, object, cause, amount));
            outputs.extend(performer.perform_special_effects(
                &kind,
                context,
                &affected,
                target,
                cause,
                effect.then.as_deref(),
            ));
            outputs.extend(performer.perform_continuous_effects(
                &kind,
                effect,
                target,
                &affected,
                cause,
                amount,
                context.controller,
                context.source,
            ));
        }
    }
    outputs
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::effects;
    use crate::events;
    use crate::mana;
    use crate::rules;
    use crate::rules::EffectContext;
    use crate::testing::*;
    use crate::turns;
    use vocabulary::THIS;
    use vocabulary::card_text;
    use vocabulary::logic;
    use vocabulary::terms::arg_ref::HOOKED_PLAYER;

    use super::perform;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([GRIZZLY_BEARS]), P2]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let other_player = *p2.id;
        let player = p1.id;
        let event = events::Draw {
            drawn: Vec::new(),
            player,
            amount: 1,
            cause: rules::EventId("121.1/draw"),
        };
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let context = EffectContext::for_event(&event, &answers, &[], &[]);
                let outputs = perform(&rules::EffectPerformer, &effects::draw(1), &context);
                assert_eq!(
                    context.answers.resolve(HOOKED_PLAYER, &event),
                    Some(rules::ArgValue::Player(player))
                );
                assert_eq!(outputs.len(), 1);
                for destroy in [
                    card_text::destroy(card_text::all(card_text::creature())),
                    card_text::destroy(card_text::each(card_text::creature())),
                ] {
                    let outputs = perform(&rules::EffectPerformer, &destroy, &context);
                    assert_eq!(outputs.len(), 1);
                    assert!(matches!(
                        &outputs[0],
                        rules::EffectOutput::Event(rules::AnyEvent::Destroy(destroyed))
                            if destroyed.permanent == *bears
                    ));
                }
                let mut targeted = context.clone();
                targeted.chosen_target = Some(other_player);
                let exile: logic::Effect =
                    card_text::exile(card_text::each(card_text::creature())).into();
                let outputs = perform(&rules::EffectPerformer, &exile, &targeted);
                assert_eq!(outputs.len(), 1);
                assert!(matches!(
                    &outputs[0],
                    rules::EffectOutput::Event(rules::AnyEvent::MoveToZone(moved))
                        if moved.object == *bears
                ));
            })
            .unwrap();

        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([TEST_LAST_STAND]).library([LIGHTNING_BOLT]),
                P2.active().hand([DISFIGURE, LIGHTNING_BOLT]).mana_pool(mana![B, R]),
            ]);
        let [stand] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TEST_LAST_STAND)?;
        let [disfigure] = game.player(p2).cards_in(HAND).exactly::<1>(DISFIGURE)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p2.cast(disfigure).targeting(stand).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.tick();
        game.play([
            p2.cast(bolt).targeting(stand).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(stand).to(GRAVEYARD).of(p1));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let event = events::AbilityContext {
                    spell_or_ability: *stand,
                };
                let mut context = EffectContext::for_event(&event, &answers, &[], &[]);
                context.chosen_target = Some(*p2.id);
                let effect = THIS
                    .deal(card_text::damage(card_text::power().of(THIS)))
                    .to(card_text::target(1, card_text::any_target()));
                let outputs = perform(&rules::EffectPerformer, &effect, &context);
                assert_eq!(outputs.len(), 1);
                let rules::EffectOutput::Event(rules::AnyEvent::DealDamage(dealt)) = &outputs[0]
                else {
                    panic!("expected one damage output");
                };
                assert_eq!(dealt.source, *stand);
                assert_eq!(dealt.amount, 1);
            })
            .unwrap();
        Ok(())
    }
}
