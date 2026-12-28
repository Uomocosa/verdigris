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
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, EXILE, GRAVEYARD, HAND};
    use vocabulary::terms;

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

    #[test]
    fn nyxborn_wolf_cast_bestowed_enters_attached_as_an_aura() -> TestResult {
        let bestow = terms::CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([NYXBORN_WOLF]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![4, G]),
            P2,
        ]);
        let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.assert_legal_actions_agree()?;

        game.play([p1.cast_in_form(wolf, bestow).targeting(bears)])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "702.103a: the bestow cost was paid, not the printed mana cost"
        );
        let [wolf_on_stack] = game.stack().exactly::<1>(NYXBORN_WOLF)?;
        game.read_rules(|answers, _legal| {
            let spell = answers.rules.characteristics(*wolf_on_stack, false);
            assert_eq!(
                spell.types,
                vec![cards::CardType::Enchantment],
                "702.103b: as it is put on the stack it is an Aura enchantment"
            );
            assert_eq!(spell.power_toughness, None, "702.103b: not a creature");
        })
        .unwrap();

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
        assert!(
            game.has::<cards::Bestowed>(wolf),
            "702.103b: the permanent it becomes is a bestowed Aura"
        );
        assert_eq!(
            game.get::<cards::Enchanting>(wolf).map(|enchanting| enchanting.0),
            Some(*bears),
            "702.103b: it enters attached to the creature it targeted"
        );
        assert!(
            !game.has::<cards::Creature>(wolf),
            "702.103b: a bestowed Aura is not a creature"
        );
        assert_eq!(game.pt(wolf), None, "208.3: a noncreature has no P/T");
        assert_eq!(
            game.pt(bears),
            Some(crate::pt!(5, 3)),
            "Enchanted creature gets +3/+1"
        );
        Ok(())
    }

    #[test]
    fn bestowed_spell_with_an_illegal_target_resolves_as_a_creature() -> TestResult {
        let bestow = terms::CastForm::Bestowed(terms::KeywordId("702.103a/bestow"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([NYXBORN_WOLF]).mana_pool(mana![4, G]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]).battlefield([GRIZZLY_BEARS]),
        ]);
        let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast_in_form(wolf, bestow).targeting(bears).pass_priority(),
            p2.cast(bolt).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p2));

        let [bears_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt_buried] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.arrange_graveyard([bears_buried, bolt_buried])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
        assert!(
            !game.has::<cards::Bestowed>(wolf),
            "702.103e: it ceased to be bestowed as it began resolving"
        );
        assert!(
            game.has::<cards::Creature>(wolf),
            "702.103e: it resolves as a creature spell"
        );
        assert_eq!(game.pt(wolf), Some(crate::pt!(3, 1)));
        Ok(())
    }

    #[test]
    fn nyxborn_wolf_cast_normally_is_a_creature() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([NYXBORN_WOLF]).mana_pool(mana![2, G]), P2]);
        let [wolf] = game.player(p1).cards_in(HAND).exactly::<1>(NYXBORN_WOLF)?;

        game.play([p1.cast(wolf)])?;
        game.play([p1.decline()])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [wolf] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(NYXBORN_WOLF)?;
        assert!(
            !game.has::<cards::Bestowed>(wolf),
            "702.103a: a normal cast is not bestowed"
        );
        assert!(game.has::<cards::Creature>(wolf), "its printed type line");
        assert_eq!(game.pt(wolf), Some(crate::pt!(3, 1)));
        Ok(())
    }

    #[test]
    fn beloved_beggar_cast_with_disturb_enters_with_its_back_face_up() -> TestResult {
        let disturb = terms::CastForm::BackFace(terms::KeywordId("702.146a/disturb"));
        let (mut game, [p1, p2]) =
            MockGame::new([P1.graveyard([BELOVED_BEGGAR]).mana_pool(mana![4, W, W]), P2]);
        let [beggar] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BELOVED_BEGGAR)?;
        game.assert_legal_actions_agree()?;

        game.play([p1.cast_in_form(beggar, disturb)])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "702.146a: the disturb cost was paid, not the printed mana cost"
        );
        let [on_stack] = game.stack().exactly::<1>(BELOVED_BEGGAR)?;
        game.read_rules(|answers, _legal| {
            let spell = answers.rules.characteristics(*on_stack, false);
            assert_eq!(
                &*spell.name, "Generous Soul",
                "712.8c: the spell has only the characteristics of its back face"
            );
            assert_eq!(spell.power_toughness, Some(crate::pt!(4, 4)));
            assert_eq!(
                spell.mana_value, 2,
                "712.8c: its mana value is calculated using the mana cost of its front face"
            );
            assert!(
                spell.keywords.iter().any(|keyword| keyword.id.0 == "702.9/flying"),
                "712.8c: the back face's flying"
            );
        })
        .unwrap();
        let definition = game.get::<cards::CardDefinition>(*on_stack).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Back,
            "712.11a: put on the stack with its back face up"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [soul] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BELOVED_BEGGAR)?;
        let definition = game.get::<cards::CardDefinition>(*soul).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Back,
            "702.146b: enters the battlefield with its back face up"
        );
        assert_eq!(&*definition.name, "Generous Soul");
        assert_eq!(game.pt(soul), Some(crate::pt!(4, 4)));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn beloved_beggar_cannot_be_cast_with_disturb_from_hand() -> TestResult {
        let disturb = terms::CastForm::BackFace(terms::KeywordId("702.146a/disturb"));
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([BELOVED_BEGGAR]).mana_pool(mana![4, W, W]), P2]);
        let [beggar] = game.player(p1).cards_in(HAND).exactly::<1>(BELOVED_BEGGAR)?;
        game.assert_legal_actions_agree()?;

        let err = game.play([p1.cast_in_form(beggar, disturb)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: beggar.into()
            }),
            "702.146a: disturb cast is from your graveyard, not from hand"
        );
        assert!(game.card(beggar).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![4, W, W]);
        Ok(())
    }

    #[test]
    fn beloved_beggar_cast_normally_is_its_front_face_and_dies_to_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BELOVED_BEGGAR]).mana_pool(mana![1, W]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [beggar] = game.player(p1).cards_in(HAND).exactly::<1>(BELOVED_BEGGAR)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([p1.cast(beggar)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [beggar] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BELOVED_BEGGAR)?;
        let definition = game.get::<cards::CardDefinition>(*beggar).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Front,
            "712.11: a double-faced spell is cast with its front face up by default"
        );
        assert_eq!(&*definition.name, "Beloved Beggar");
        assert_eq!(game.pt(beggar), Some(crate::pt!(0, 4)));

        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(beggar).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(
            game.moved(beggar).to(GRAVEYARD).of(p1),
            "the front face has no exile-instead ability"
        );
        Ok(())
    }

    #[test]
    fn generous_soul_is_exiled_instead_of_the_graveyard_when_it_would_die() -> TestResult {
        let disturb = terms::CastForm::BackFace(terms::KeywordId("702.146a/disturb"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([BELOVED_BEGGAR]).mana_pool(mana![4, W, W]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [beggar] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(BELOVED_BEGGAR)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.cast_in_form(beggar, disturb).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [soul] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BELOVED_BEGGAR)?;
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(soul).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(
            game.moved(soul).to(EXILE).of(p1),
            "if Generous Soul would be put into a graveyard from anywhere, exile it instead"
        );
        assert!(!game.card(soul).is_in(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn cyclonus_cast_converted_enters_with_its_back_face_up() -> TestResult {
        let converted =
            terms::CastForm::BackFace(terms::KeywordId("702.162a/more-than-meets-the-eye"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CYCLONUS_THE_SABOTEUR]).mana_pool(mana![5, U, B]),
            P2,
        ]);
        let [cyclonus] = game.player(p1).cards_in(HAND).exactly::<1>(CYCLONUS_THE_SABOTEUR)?;
        game.assert_legal_actions_agree()?;

        game.play([p1.cast_in_form(cyclonus, converted)])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "702.162a: the converted cost was paid, not the printed mana cost"
        );
        let [on_stack] = game.stack().exactly::<1>(CYCLONUS_THE_SABOTEUR)?;
        game.read_rules(|answers, _legal| {
            let spell = answers.rules.characteristics(*on_stack, false);
            assert_eq!(
                &*spell.name, "Cyclonus, Cybertronian Fighter",
                "712.8c: the spell has only the characteristics of its back face"
            );
            assert_eq!(spell.power_toughness, Some(crate::pt!(5, 5)));
            assert_eq!(
                spell.mana_value, 4,
                "712.8c: its mana value is calculated using the mana cost of its front face"
            );
            assert!(
                spell.keywords.iter().any(|keyword| keyword.id.0 == "702.9/flying"),
                "712.8c: the back face's flying"
            );
        })
        .unwrap();
        let definition = game.get::<cards::CardDefinition>(*on_stack).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Back,
            "712.11a: put on the stack with its back face up"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [fighter] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CYCLONUS_THE_SABOTEUR)?;
        let definition = game.get::<cards::CardDefinition>(*fighter).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Back,
            "712.13: enters the battlefield with its back face up"
        );
        assert_eq!(&*definition.name, "Cyclonus, Cybertronian Fighter");
        assert_eq!(game.pt(fighter), Some(crate::pt!(5, 5)));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn rust_goliath_cast_prototyped_uses_the_alternative_characteristics() -> TestResult {
        let prototype = terms::CastForm::Prototype(terms::KeywordId("702.160a/prototype"));
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([RUST_GOLIATH]).mana_pool(mana![3, G, G]), P2]);
        let [goliath] = game.player(p1).cards_in(HAND).exactly::<1>(RUST_GOLIATH)?;
        game.assert_legal_actions_agree()?;

        game.play([p1.cast_in_form(goliath, prototype)])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "702.160a: the prototype cost was paid, not the printed mana cost"
        );
        let [on_stack] = game.stack().exactly::<1>(RUST_GOLIATH)?;
        game.read_rules(|answers, _legal| {
            assert_eq!(answers.rules.announced_form(*on_stack), prototype);
            let spell = answers.rules.characteristics(*on_stack, false);
            assert_eq!(spell.power_toughness, Some(crate::pt!(3, 5)), "718.3b");
            assert_eq!(
                spell.mana_value, 5,
                "718.3a: only the alternative mana cost"
            );
            assert_eq!(spell.colors, vec![cards::Color::Green], "718.3b");
            assert_eq!(
                spell.types,
                vec![cards::CardType::Artifact, cards::CardType::Creature],
                "718.5: types remain the same"
            );
            assert!(
                spell.keywords.iter().any(|keyword| keyword.id.0 == "702.17/reach"),
                "718.5: reach remains"
            );
        })
        .unwrap();
        assert!(
            game.has::<cards::Prototyped>(*on_stack),
            "718.3b: a prototyped spell"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [goliath] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RUST_GOLIATH)?;
        assert_eq!(game.pt(goliath), Some(crate::pt!(3, 5)), "718.3b");
        assert!(
            game.has::<cards::Prototyped>(goliath),
            "718.3b: the permanent it becomes is prototyped"
        );
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*goliath, false);
            assert_eq!(permanent.power_toughness, Some(crate::pt!(3, 5)));
            assert_eq!(permanent.mana_value, 5);
            assert_eq!(permanent.colors, vec![cards::Color::Green]);
        })
        .unwrap();
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn rust_goliath_cast_normally_uses_its_printed_characteristics() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([RUST_GOLIATH]).mana_pool(mana![10]), P2]);
        let [goliath] = game.player(p1).cards_in(HAND).exactly::<1>(RUST_GOLIATH)?;

        game.play([p1.cast(goliath).decline()])?;
        let [on_stack] = game.stack().exactly::<1>(RUST_GOLIATH)?;
        game.read_rules(|answers, _legal| {
            let spell = answers.rules.characteristics(*on_stack, false);
            assert_eq!(spell.power_toughness, Some(crate::pt!(10, 10)));
            assert_eq!(spell.mana_value, 10);
            assert!(spell.colors.is_empty(), "718.4: normal characteristics");
        })
        .unwrap();
        assert!(
            !game.has::<cards::Prototyped>(*on_stack),
            "702.160a: cast normally is not prototyped"
        );

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [goliath] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RUST_GOLIATH)?;
        assert_eq!(game.pt(goliath), Some(crate::pt!(10, 10)));
        Ok(())
    }

    #[test]
    fn a_prototyped_rust_goliath_dies_and_is_normal_in_the_graveyard() -> TestResult {
        let prototype = terms::CastForm::Prototype(terms::KeywordId("702.160a/prototype"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([RUST_GOLIATH]).mana_pool(mana![3, G, G]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [goliath] = game.player(p1).cards_in(HAND).exactly::<1>(RUST_GOLIATH)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([
            p1.cast_in_form(goliath, prototype).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [goliath] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(RUST_GOLIATH)?;
        assert_eq!(game.pt(goliath), Some(crate::pt!(3, 5)));

        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(goliath).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(goliath).to(GRAVEYARD).of(p1));
        let [buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(RUST_GOLIATH)?;
        assert!(
            !game.has::<cards::Prototyped>(buried),
            "718.4: in every zone except the stack or the battlefield, only its normal characteristics"
        );
        let definition = game.get::<cards::CardDefinition>(*buried).unwrap();
        assert_eq!(definition.cost, crate::cost![10]);
        assert_eq!(definition.power_toughness, Some(crate::pt!(10, 10)));
        game.read_rules(|answers, _legal| {
            let buried_card = answers.rules.characteristics(*buried, false);
            assert_eq!(buried_card.power_toughness, Some(crate::pt!(10, 10)));
            assert_eq!(buried_card.mana_value, 10);
            assert!(
                buried_card.colors.is_empty(),
                "718.4: normal characteristics"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn cyclonus_cast_normally_is_its_front_face() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CYCLONUS_THE_SABOTEUR]).mana_pool(mana![2, U, B]),
            P2,
        ]);
        let [cyclonus] = game.player(p1).cards_in(HAND).exactly::<1>(CYCLONUS_THE_SABOTEUR)?;

        game.play([
            p1.cast(cyclonus).decline().pass_priority(),
            p2.pass_priority(),
        ])?;
        let [saboteur] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CYCLONUS_THE_SABOTEUR)?;
        let definition = game.get::<cards::CardDefinition>(*saboteur).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Front,
            "712.11: a double-faced spell is cast with its front face up by default"
        );
        assert_eq!(&*definition.name, "Cyclonus, the Saboteur");
        assert_eq!(game.pt(saboteur), Some(crate::pt!(2, 5)));
        Ok(())
    }

    #[test]
    fn gemrazer_cast_for_mutate_merges_on_top_of_the_target_creature() -> TestResult {
        let mutate = terms::CastForm::Mutating(terms::KeywordId("702.140a/mutate"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GEMRAZER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
            P2,
        ]);
        let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast_in_form(gemrazer, mutate).targeting(bears)])?;
        assert_eq!(
            game.mana_pool(p1),
            mana![],
            "702.140a: the mutate cost was paid, not the printed mana cost"
        );
        let [gemrazer_on_stack] = game.stack().exactly::<1>(GEMRAZER)?;

        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.choose([gemrazer_on_stack])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).count(),
            1,
            "702.140c/729.3: one merged permanent, not two permanents"
        );
        let [merged] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.pt(merged),
            Some(crate::pt!(4, 4)),
            "702.140e: its other characteristics are derived from the topmost card or token"
        );
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*merged, false);
            assert_eq!(
                &*permanent.name, "Gemrazer",
                "729.2a: a merged permanent has only the characteristics of its topmost component"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn gemrazer_with_an_illegal_mutate_target_enters_as_a_creature() -> TestResult {
        let mutate = terms::CastForm::Mutating(terms::KeywordId("702.140a/mutate"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GEMRAZER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([
            p1.cast_in_form(gemrazer, mutate).targeting(bears).pass_priority(),
            p2.cast(bolt).targeting(bears).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears).to(GRAVEYARD).of(p1));

        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let [gemrazer_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GEMRAZER)?;
        assert_eq!(
            game.pt(gemrazer_on_battlefield),
            Some(crate::pt!(4, 4)),
            "702.140b: it ceases to be a mutating creature spell and continues resolving as a creature spell"
        );
        assert!(
            game.get::<cards::MergedComponents>(gemrazer_on_battlefield).is_none(),
            "702.140b: it does not merge, so it is not a merged permanent"
        );
        Ok(())
    }

    #[test]
    fn gemrazer_cast_normally_is_a_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.hand([GEMRAZER]).mana_pool(mana![3, G]), P2]);
        let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;

        game.play([
            p1.cast(gemrazer).decline().pass_priority(),
            p2.pass_priority(),
        ])?;

        let [entered] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GEMRAZER)?;
        assert!(
            game.get::<cards::MergedComponents>(entered).is_none(),
            "702.140a: a normal cast is not a mutating creature spell"
        );
        assert_eq!(game.pt(entered), Some(crate::pt!(4, 4)));
        Ok(())
    }
}
