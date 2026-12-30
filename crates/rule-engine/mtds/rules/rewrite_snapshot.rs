use bevy::prelude::Entity;
use frogmyr::Value;

use crate::events;
use crate::history;
use crate::players;
use crate::rules;

pub fn rewrite_snapshot(
    answers: &rules::Rules,
    condition: &rules::Condition,
    rows: &[&history::WasRow],
    you: Option<players::PlayerId>,
    seq: u32,
    subject: Entity,
    spell: Option<Entity>,
) -> rules::Condition {
    let no = || {
        bevy::log::trace!(
            target: "verdigris::702.76a",
            ?seq,
            ?subject,
            "snapshot cannot answer subject atom, answering false"
        );
        rules::Condition::Not(Box::new(rules::Condition::True))
    };
    match condition {
        rules::Condition::All(children) => rules::Condition::All(
            children
                .iter()
                .map(|child| answers.rewrite_snapshot(child, rows, you, seq, subject, spell))
                .collect(),
        ),
        rules::Condition::Any(children) => rules::Condition::Any(
            children
                .iter()
                .map(|child| answers.rewrite_snapshot(child, rows, you, seq, subject, spell))
                .collect(),
        ),
        rules::Condition::Not(inner) => rules::Condition::Not(Box::new(
            answers.rewrite_snapshot(inner, rows, you, seq, subject, spell),
        )),
        rules::Condition::Of(reference, inner)
            if *reference == rules::ArgRef::SourceOf(events::AbilityContext::SPELL_OR_ABILITY) =>
        {
            match &**inner {
                rules::Condition::Subtype(subtype) => {
                    if spell.is_some_and(|spell| answers.eval_subtype(*subtype, Some(spell), false))
                    {
                        rules::Condition::True
                    } else {
                        no()
                    }
                }
                _ => condition.clone(),
            }
        }
        #[rustfmt::skip]
        rules::Condition::IsOneOfThesePlayers(set) => if answers.entities.get(subject).is_ok_and(|entity| entity.get::<players::Player>().is_some()) && answers.players_in_game(*set, you).contains(&players::PlayerId(subject)) { rules::Condition::True } else { no() },
        rules::Condition::ControlledBy(set) => {
            let controller = rows.iter().find_map(|row| match (row.characteristic, row.value) {
                ("Controller", Value::Entity(bits)) => {
                    Some(players::PlayerId(Entity::from_bits(bits)))
                }
                _ => None,
            });
            controller
                .filter(|controller| answers.players_in_game(*set, you).contains(controller))
                .map_or_else(no, |_| rules::Condition::True)
        }
        rules::Condition::Subtype(subtype) => {
            let every = rows.iter().any(|row| row.characteristic == "EveryCreatureType");
            let listed = rows
                .iter()
                .any(|row| row.characteristic == "Subtype" && row.value == Value::Sym(subtype));
            if every || listed {
                rules::Condition::True
            } else {
                no()
            }
        }
        rules::Condition::CardType(card) => {
            let listed = rows.iter().any(|row| {
                row.characteristic == "CardType"
                    && row.value
                        == Value::Sym(match *card {
                            magic_vocabulary::terms::CardType::Creature => "Creature",
                            magic_vocabulary::terms::CardType::Instant => "Instant",
                            magic_vocabulary::terms::CardType::Sorcery => "Sorcery",
                            magic_vocabulary::terms::CardType::Land => "Land",
                            magic_vocabulary::terms::CardType::Artifact => "Artifact",
                            magic_vocabulary::terms::CardType::Enchantment => "Enchantment",
                            magic_vocabulary::terms::CardType::Planeswalker => "Planeswalker",
                            magic_vocabulary::terms::CardType::Conspiracy => "Conspiracy",
                            magic_vocabulary::terms::CardType::Kindred => "Kindred",
                        })
            });
            if listed { rules::Condition::True } else { no() }
        }
        #[rustfmt::skip]
        rules::Condition::Has(component) if *component == rules::ComponentRef::of::<magic_vocabulary::terms::Commander>() => if rows.iter().any(|row| row.characteristic == "Commander") { rules::Condition::True } else { no() },
        rules::Condition::Has(component)
            if *component
                == rules::ComponentRef::of::<magic_vocabulary::terms::OnBattlefield>() =>
        {
            let zone = rows.iter().find_map(|row| match (row.characteristic, row.value) {
                ("Zone", Value::Sym(name)) => Some(name),
                _ => None,
            });
            match zone {
                Some("Battlefield") => rules::Condition::True,
                Some(_) | None => no(),
            }
        }
        _ => condition.clone(),
    }
}

// no test_usage necessary
