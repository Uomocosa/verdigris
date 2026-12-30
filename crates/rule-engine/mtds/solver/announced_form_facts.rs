use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;
use magic_vocabulary::logic::event::Event as _;
use magic_vocabulary::terms::CastForm;

use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;

pub fn announced_form_facts(
    answers: &rules::Rules,
    facts: &mut Facts,
    card: Entity,
    caster: players::PlayerId,
    form: CastForm,
) {
    if form != CastForm::Normal && answers.announced_form_usable(card, caster, form) {
        let card_value = Value::Entity(card.to_bits());
        let _ = facts.add(datalog::Solver::ANNOUNCED_FORM_USABLE, vec![card_value]);
        let _ = facts.add(
            datalog::WAIVED,
            vec![
                Value::Sym(*events::Cast::ID),
                card_value,
                Value::Entity(caster.to_bits()),
                Value::Sym(events::cast::NOT_IN_HAND.card),
            ],
        );
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;
    use frogmyr::Facts;
    use frogmyr::Value;
    use magic_vocabulary::logic::event::Event as _;
    use magic_vocabulary::terms;

    use crate::GRAVEYARD;
    use crate::datalog;
    use crate::events;
    use crate::rules;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;

    use super::announced_form_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) = MockGame::new([P1.graveyard([THINK_TWICE]), P2]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let flashback =
                    terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0);
                let mut facts = Facts::default();
                announced_form_facts(&answers, &mut facts, *think_twice, p1.id, flashback);
                assert!(facts.contains(
                    &datalog::Solver::ANNOUNCED_FORM_USABLE,
                    &[Value::Entity(think_twice.to_bits())]
                ));
                assert!(facts.contains(
                    &datalog::WAIVED,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(think_twice.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::NOT_IN_HAND.card),
                    ]
                ));
                let mut normal_facts = Facts::default();
                announced_form_facts(
                    &answers,
                    &mut normal_facts,
                    *think_twice,
                    p1.id,
                    terms::CastForm::Normal,
                );
                assert!(!normal_facts.contains(
                    &datalog::WAIVED,
                    &[
                        Value::Sym(*events::Cast::ID),
                        Value::Entity(think_twice.to_bits()),
                        Value::Entity(p1.to_bits()),
                        Value::Sym(events::cast::NOT_IN_HAND.card),
                    ]
                ));
            })
            .unwrap();
        Ok(())
    }
}
