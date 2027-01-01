use bevy::prelude::Entity;
use frogmyr::Facts;
use frogmyr::Value;

use crate::cards;
use crate::datalog;
use crate::players;
use crate::rules;
use crate::zones;
use magic_vocabulary::terms::CastForm;
use magic_vocabulary::terms::Face;

pub fn form_facts(
    answers: &rules::Rules,
    facts: &mut Facts,
    card: Entity,
    caster: players::PlayerId,
    form: magic_vocabulary::terms::CastForm,
) {
    let card_value = Value::Entity(card.to_bits());
    macro_rules! add {
        ($rel:expr, $tuple:expr $(,)?) => {
            let _ = facts.add($rel, $tuple);
        };
    }
    macro_rules! add_pair {
        ($rel:expr, $second:expr $(,)?) => {
            add!($rel, vec![card_value, $second])
        };
    }
    add!(datalog::Solver::CAST_FORM_CARD, vec![card_value]);
    let form_name = match form {
        CastForm::SplitHalf(Face::Front) => "split-left",
        CastForm::SplitHalf(Face::Back) => "split-right",
        CastForm::Fused => "fused",
        _ => form.keyword_id().map_or("normal", |keyword| *keyword),
    };
    add_pair!(datalog::Solver::CAST_FORM, Value::Sym(form_name));
    let is_split_form = matches!(form, CastForm::SplitHalf(_) | CastForm::Fused);
    if (form == CastForm::Normal || is_split_form) && answers.normal_zone_permission(card, caster) {
        add!(datalog::Solver::NORMAL_ZONE_PERMISSION, vec![card_value]);
    }
    if form != CastForm::Normal {
        add!(datalog::Solver::CAST_FORM_ALTERNATIVE, vec![card_value]);
    }
    datalog::Solver::announced_form_facts(answers, facts, card, caster, form);
    let Ok(definition) = answers.definitions.get(card) else {
        return;
    };
    let considered_definition = form.considered_definition(definition);
    let considered = answers.characteristics_in_form(card, false, form);
    let found = answers.entities.get(card).ok();
    let last_known = found.and_then(|found| found.get::<zones::LastKnown>());
    let card_types = last_known.map_or_else(
        || {
            found.filter(bevy::ecs::world::EntityRef::contains::<cards::OnBattlefield>).map_or_else(
                || considered_definition.type_line.types.clone(),
                |_| considered.types.clone(),
            )
        },
        |known| known.characteristics.types.clone(),
    );
    for card_type in &card_types {
        add_pair!(
            datalog::Solver::CONSIDERED_CARD_TYPE,
            Value::Sym(datalog::Solver::card_type_name(*card_type)),
        );
    }
    for supertype in &considered.supertypes {
        add_pair!(
            datalog::Solver::CONSIDERED_SUPERTYPE,
            Value::Sym(datalog::Solver::supertype_name(*supertype)),
        );
    }
    add!(
        datalog::Solver::CONSIDERED_CHARACTERISTIC,
        vec![
            card_value,
            Value::Sym("ManaValue"),
            Value::Int(i64::from(considered.mana_value)),
        ],
    );
    datalog::Solver::considered_loyalty_fact(facts, card, considered.loyalty);
    let colors = last_known.map_or_else(|| considered.colors.clone(), |known| known.colors.clone());
    for color in &colors {
        add_pair!(
            datalog::Solver::CONSIDERED_COLOR,
            Value::Sym(datalog::Solver::color_name(*color)),
        );
    }
    for subtype in considered.subtypes.iter_known() {
        add_pair!(datalog::Solver::CONSIDERED_SUBTYPE, Value::Sym(subtype.0));
    }
    if found.is_some_and(|found| {
        found.contains::<cards::OnBattlefield>() || found.contains::<zones::LastKnown>()
    }) {
        for keyword in &considered.keywords {
            add_pair!(
                datalog::Solver::CONSIDERED_HAS_KEYWORD,
                Value::Sym(*keyword.id),
            );
        }
    }
    if found.is_some_and(|found| {
        found.contains::<cards::EffectivePT>() || found.contains::<zones::LastKnown>()
    }) && let Some(power_toughness) = considered.power_toughness
    {
        for (name, value) in [
            ("Power", power_toughness.power),
            ("Toughness", power_toughness.toughness),
        ] {
            add!(
                datalog::Solver::CONSIDERED_CHARACTERISTIC,
                vec![card_value, Value::Sym(name), Value::Int(i64::from(value))],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::datalog;
    use crate::testing::GRIZZLY_BEARS;
    use crate::testing::MockGame;
    use crate::testing::P1;
    use crate::testing::P2;
    use crate::testing::THINK_TWICE;
    use crate::testing::TestResult;
    use frogmyr::Facts;
    use frogmyr::Value;
    use magic_vocabulary::terms;

    use super::form_facts;

    #[test]
    fn test_usage() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.graveyard([THINK_TWICE]).hand([GRIZZLY_BEARS]), P2]);
        let [think_twice] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(THINK_TWICE)?;
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.pass_priority()?;
        game.read_rules(|answers, _legal| {
            let flashback = terms::CastForm::Alternative(terms::KeywordId("702.34a/flashback"), 0);
            assert!(answers.rules.announced_form_usable(*think_twice, p1.id, flashback));
            assert!(!answers.rules.announced_form_usable(
                *think_twice,
                p1.id,
                terms::CastForm::Normal
            ));
            assert!(answers.rules.normal_zone_permission(*bears, p1.id));
            let mut facts = Facts::default();
            form_facts(
                &answers.rules,
                &mut facts,
                *think_twice,
                p1.id,
                terms::CastForm::Normal,
            );
            assert!(facts.contains(
                &datalog::Solver::CAST_FORM_CARD,
                &[Value::Entity(think_twice.to_bits())]
            ));
            assert!(!facts.contains(
                &datalog::Solver::NORMAL_ZONE_PERMISSION,
                &[Value::Entity(think_twice.to_bits())]
            ));
            assert!(facts.contains(
                &datalog::Solver::CONSIDERED_CARD_TYPE,
                &[Value::Entity(think_twice.to_bits()), Value::Sym("Instant")]
            ));
        })
        .unwrap();
        Ok(())
    }
}
