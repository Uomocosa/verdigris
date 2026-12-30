use crate::events;
use crate::{BATTLEFIELD, GRAVEYARD, STACK};
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query, With};

use crate::Attempt;
use crate::cards;
use crate::rules;
use crate::stack;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("608.3a/permanent-enters");

type ResolvingPermanent<'w, 's> = Query<
    'w,
    's,
    (
        &'static cards::CardDefinition,
        &'static cards::Controller,
        &'static cards::Owner,
        &'static zones::InZone,
        Option<&'static stack::ChosenTarget>,
        Has<cards::Token>,
        Option<&'static cards::Bestowed>,
    ),
>;

/// 608.3a If the object that’s resolving has no targets, it becomes a permanent and enters the
/// battlefield under the control of the spell’s controller.
///
/// # See also
///
/// 608.3. If the object that’s resolving is a permanent spell, its resolution may involve several
/// steps. The instructions in rules 608.3a and b are always performed first. Then one of the steps
/// in rule 608.3c–e is performed, if appropriate.
///
/// 608.3b If the object that’s resolving has a target, it checks whether the target is still legal,
/// as described in 608.2b. If a spell with an illegal target is a bestowed Aura spell (see rule
/// 702.103e) or a mutating creature spell (see rule 702.140b), it becomes a creature spell and will
/// resolve as described in rule 608.3a. Otherwise, the spell doesn’t resolve. It is removed from
/// the stack and put into its owner’s graveyard.
///
/// # Notes
///
/// 608.3d If the object that’s resolving is a mutating creature spell, the object representing
/// that spell merges with the permanent it is targeting (see rule 729, “Merging with
/// Permanents”).
///
/// A mutating creature spell whose target is legal merges instead of entering (702.140c): the
/// merge is announced here and performed in `r729_2_merge`, where its controller chooses top or
/// bottom. If its target is illegal it ceases to be a mutating creature spell and enters as a
/// creature spell (702.140b, see also 608.3b above).
///
/// A bestowed Aura spell whose target is illegal ceases to be bestowed here (702.103e):
/// `Bestowed` is removed before the permanent enters, so it enters as the printed creature,
/// unattached. A copy of a bestowed spell carries `Bestowed` (702.103c, 707.10), so the state
/// is read from the component or from the announced form.
///
/// 702.146b A resolving double-faced spell that was cast using its disturb ability enters
/// the battlefield with its back face up.
///
/// A spell cast transformed (`CastForm::BackFace`, 702.146a) enters with
/// `enters_face: Some(Back)` here, as 702.146b says; the spell was already put on the stack
/// back face up (712.11a, in `r601_2a_cast`).
pub fn r608_3a_permanent_enters(
    mut resolutions: MessageReader<stack::Resolution>,
    mut entering: MessageWriter<Attempt<events::MoveToZone>>,
    mut merges: MessageWriter<Attempt<events::Merge>>,
    mut commands: Commands,
    cards: ResolvingPermanent<'_, '_>,
    battlefield: Query<Entity, With<cards::OnBattlefield>>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    for resolution in resolutions.read() {
        let spell = **resolution;
        let Ok((definition, _, owner, in_zone, chosen, _, bestowed)) = cards.get(spell) else {
            continue;
        };
        if !zones.contains(STACK, **in_zone) {
            continue;
        }
        let is_permanent = !definition.type_line.types.iter().any(|card_type| {
            matches!(
                card_type,
                cards::CardType::Instant | cards::CardType::Sorcery
            )
        });
        if !is_permanent {
            continue;
        }
        let form = answers.announced_form(spell);
        let bestowed_keyword = bestowed.copied().map(|held| *held).or(match form {
            vocabulary::terms::CastForm::Bestowed(keyword) => Some(keyword),
            _ => None,
        });
        let considered = bestowed_keyword.map_or_else(
            || form.considered_definition(definition),
            |keyword| {
                vocabulary::terms::CastForm::Bestowed(keyword).considered_definition(definition)
            },
        );
        if matches!(form, vocabulary::terms::CastForm::Mutating(_))
            && merge_mutating_spell(
                spell,
                chosen,
                form.mutate_target(definition).map(|target| target.filter),
                &cards,
                &battlefield,
                &answers,
                &mut merges,
            )
        {
            continue;
        }
        if !matches!(form, vocabulary::terms::CastForm::Mutating(_))
            && let Some(enchant_filter) = considered.enchant()
        {
            let context = events::AbilityContext {
                spell_or_ability: spell,
            };
            let is_legal = chosen.is_some_and(|chosen| {
                let target = **chosen;
                let still_matches = cards
                    .get(target)
                    .is_ok_and(|_| answers.eval(&enchant_filter, &context, Some(target)));
                still_matches && battlefield.contains(target)
            });
            if is_legal {
                if let Some(keyword) = bestowed_keyword {
                    commands.entity(spell).insert(cards::Bestowed(keyword));
                }
                if let Some(chosen) = chosen {
                    commands.entity(spell).insert(cards::Enchanting(**chosen));
                }
            } else {
                if bestowed_keyword.is_some() {
                    bevy::log::trace!(
                        target: "verdigris::702.103e",
                        spell = ?spell,
                        "bestowed Aura spell with an illegal target ceases to be bestowed and resolves as a creature spell"
                    );
                    commands.entity(spell).remove::<cards::Bestowed>();
                } else {
                    announce_move(
                        &mut entering,
                        &zones,
                        GRAVEYARD,
                        *owner,
                        spell,
                        *in_zone,
                        None,
                    );
                }
                if bestowed_keyword.is_none() {
                    continue;
                }
            }
        }
        announce_move(
            &mut entering,
            &zones,
            BATTLEFIELD,
            *owner,
            spell,
            *in_zone,
            match form {
                vocabulary::terms::CastForm::BackFace(_) => Some(vocabulary::terms::Face::Back),
                _ => None,
            },
        );
    }
}

fn announce_move(
    entering: &mut MessageWriter<Attempt<events::MoveToZone>>,
    zones: &zones::ZoneLookup,
    zone: impl Into<vocabulary::terms::ZoneName>,
    owner: cards::Owner,
    spell: Entity,
    in_zone: zones::InZone,
    enters_face: Option<vocabulary::terms::Face>,
) {
    if let Some(to) = zones.find(zone, Some(*owner)) {
        entering.write(Attempt(events::MoveToZone {
            exiled_by: None,
            object: spell,
            to,
            from: Some(*in_zone),
            cause: CAUSE,
            counters: Vec::new(),
            is_entering_tapped: false,
            enters_face,
            library_position: None,
            then: None,
        }));
    }
}

fn merge_mutating_spell(
    spell: Entity,
    chosen: Option<&stack::ChosenTarget>,
    target_filter: Option<vocabulary::logic::Filter>,
    cards: &ResolvingPermanent<'_, '_>,
    battlefield: &Query<Entity, With<cards::OnBattlefield>>,
    answers: &rules::Rules,
    merges: &mut MessageWriter<Attempt<events::Merge>>,
) -> bool {
    let context = events::AbilityContext {
        spell_or_ability: spell,
    };
    let legal_target = target_filter.and_then(|target_filter| {
        chosen.and_then(|chosen| {
            let target = **chosen;
            let still_matches = cards
                .get(target)
                .is_ok_and(|_| answers.eval(&target_filter, &context, Some(target)));
            (still_matches && battlefield.contains(target)).then_some(target)
        })
    });
    let Some(target) = legal_target else {
        bevy::log::debug!(
            target: "verdigris::702.140b",
            spell = ?spell,
            "a mutating creature spell whose target is illegal ceases to be a mutating creature spell and will be put onto the battlefield under the control of the spell's controller"
        );
        return false;
    };
    bevy::log::debug!(
        target: "verdigris::702.140c",
        spell = ?spell,
        target = ?target,
        "a mutating creature spell whose target is legal merges with the target creature instead of entering the battlefield"
    );
    merges.write(Attempt(events::Merge {
        permanent: target,
        object: spell,
        cause: CAUSE,
    }));
    true
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};

    #[test]
    fn cast_bears_enters_the_battlefield() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([GRIZZLY_BEARS]).mana_pool(mana![1, G]), P2]);
        let [bears] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(bears).pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(bears).to(BATTLEFIELD).of(p1));
        Ok(())
    }

    #[test]
    fn aura_with_an_illegal_target_goes_to_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([HOLY_STRENGTH]).mana_pool(mana![W]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(strength).targeting(bears).pass_priority(),
            p2.cast(bolt).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));
        assert!(game.stack().has(HOLY_STRENGTH));

        let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.arrange_graveyard([bears_buried, bolt_buried])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(game.moved(strength).to(GRAVEYARD).of(p1));
        assert!(!game.card(strength).is_in(BATTLEFIELD).of(p1));
        Ok(())
    }
}
