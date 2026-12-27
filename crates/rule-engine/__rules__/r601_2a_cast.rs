use crate::STACK;
use bevy::prelude::{Commands, Entity, Has, MessageReader, MessageWriter, Query, ResMut};

use crate::actions;
use crate::cards;
use crate::datalog;
use crate::events;
use crate::players;
use crate::rules;
use crate::stack;
use crate::zones;

/// 601.2a To propose the casting of a spell, a player first moves that card (or that copy of a
/// card) from where it is to the stack. It becomes the topmost object on the stack. It has all the
/// characteristics of the card (or the copy of a card) associated with it, and that player becomes
/// its controller. Any continuous effects that modify the characteristics of the spell as you start
/// casting it begin as it is put on the stack (see rule 611.2f). The spell remains on the stack
/// until it resolves, it’s countered, or a rule or effect moves it elsewhere.
///
/// # See also
///
/// 305.9. If an object is both a land and another card type, it can be played only as a land. It
/// can’t be cast as a spell.
///
/// 300.2a An object that’s both a land and another card type (for example, an artifact land) can
/// only be played as a land. It can’t be cast as a spell.
///
/// 202.1b Some objects have no mana cost. This normally includes all land cards, any other cards
/// that have no mana symbols where their mana cost would appear, tokens (unless the effect that
/// creates them specifies otherwise), and nontraditional Magic cards. Having no mana cost
/// represents an unpayable cost (see rule 118.6). Note that lands are played without paying any
/// costs (see rule 305, “Lands”).
///
/// 118.6. Some objects have no mana cost. This represents an unpayable cost. An ability can also
/// have an unpayable cost if its cost is based on the mana cost of an object with no mana cost.
/// Attempting to cast a spell or activate an ability that has an unpayable cost is a legal
/// action. However, attempting to pay an unpayable cost is an illegal action.
///
/// # Notes
///
/// 702.61a (split second): while a spell with split second is on the stack, "players can’t cast
/// other spells". That restriction is the keyword's `cant` modification (`r702_61a_split_second`),
/// which the legality verdict reads; this system does not check split second itself. Mana
/// abilities and special actions (702.61b) are not casts and are unaffected.
///
/// Known bug (702.50b, “A player can’t cast spells once a spell with epic they control
/// resolves”): the cast that 702.88a offers at the upkeep (rebound) takes a path other than
/// this 601.2a check, so it is still offered while the controller is epic-locked. The red test
/// is `a_rebound_spell_is_not_cast_at_upkeep_once_epic_locks_its_controller`.
///
/// The form announced on `Action::Cast` (601.2b) is checked here, before the move to the
/// stack, and an announced `Alternative` is kept on the spell: its alternative cost is
/// recorded as `stack::CastWithAlternativeCost` when the card goes to the stack, and
/// `r601_2c` takes exactly that cost — no second question, no other cost, no fall back to
/// the mana cost (118.9a: “Only one alternative cost can be applied to any one spell as
/// it’s being cast. The controller of the spell announces their intentions to pay that
/// cost as described in rule 601.2b.”). An `Alternative` for which the card has no
/// alternative cost usable from the zone it is cast from is refused (`CannotCast`), never
/// silently cast another way. If that cost then can't be paid, or a target is missing, the
/// cast is returned as any cast is (732.1), not cast another way. Legality is judged
/// in the announced form (601.3e: “These alternative characteristics replace the
/// object’s characteristics for this determination. Continuous effects that would
/// apply to that object once it has those characteristics are also considered.”):
/// the verdict is `legality_or_illegal_in_form`, whose considered characteristics
/// come from `CastForm::considered_definition` (the printed card for `Normal` and
/// `Alternative`; the listed 708.2a definition for `FaceDown`, 702.37a) with continuous
/// effects applied, exactly as the listing and the Rust
/// evaluator judge the same form. A `Normal` cast from a zone where only an
/// alternative cost allows casting (flashback from the graveyard, 702.34a) is
/// refused there; the announced `Alternative` form is the cast that zone allows. A
/// `Normal` cast from hand still has its optional alternative costs put to it in
/// `r601_2c`, which differs from the CR — 601.2b says the player “announces their
/// intentions to pay any or all of those costs” as the cast begins — and the
/// zone-inference fallback there remains for a `Normal` cast another effect permits
/// from a non-hand zone; every `NOT_IN_HAND` cast waiver in the vocabulary today
/// belongs to the casting card itself (retrace's and jump-start's additional-cost
/// permissions, aftermath, warp from exile), so no such cast exists yet. A `FaceDown`
/// cast (702.37a) records its ability's cast cost in the same
/// `stack::CastWithAlternativeCost` marker (702.37c: “This follows the rules for
/// paying alternative costs.”) and is turned face down before it goes on the stack
/// (708.4: “Objects that are cast face down are turned face down before they are
/// put onto the stack”), carrying its listed characteristics onto the spell. A
/// `BackFace` cast (disturb, 702.146a) records its cost in the same marker and is
/// put on the stack with its back face up (712.11a: “it’s put on the stack with
/// its back face up”). A split card announced as a chosen half
/// (`CastForm::SplitHalf`, 709.3a) or fused (`CastForm::Fused`, 702.102a) carries
/// that form on the spell as `cards::SplitCast`; a split card announced with no
/// half, or a half/fused form on a card that is not split, is refused here. A half
/// with aftermath (702.127a) is announced the same way; its zone rule is judged in
/// `split_half_usable`, which evaluates only the chosen half (709.3a): the half’s
/// graveyard waiver admits it from a graveyard, and its “can’t be cast from any zone
/// other than a graveyard” restriction forbids it elsewhere (101.2).
///
/// Known bug, by reading: a split card ignores every “can’t be cast” restriction held by
/// the spell, also one held by another card. The legality paths skip a `Cast` restriction
/// whenever the spell's definition `is_split` (`mtds/rules/holder_changes.rs`,
/// `mtds/solver/holder_changes.rs`, `mtds/solver/compile_card_restrictions.rs`), although
/// 601.3 applies: “A player can begin to cast a spell only if a rule or effect allows that
/// player to cast it and no rule or effect prohibits that player from casting it”, and
/// 601.2e: “The game checks to see if the proposed spell can legally be cast.” Skipping the
/// unchosen half's own restriction is 709.3a; skipping another card's is not. No card in
/// the pool holds such a restriction on a split spell, so no `MockGame` test reaches it;
/// recorded here, not chased (rule 12). Proposal: skip only restrictions from the card's
/// own keywords, still applying restrictions held by other objects.
pub fn r601_2a_cast(
    mut actions: MessageReader<actions::PlayerAction>,
    mut rejected: MessageWriter<actions::Rejected>,
    mut commands: Commands,
    mut failures: ResMut<datalog::TranslationFailures>,
    answers: datalog::Answers,
    zone_lookup: zones::ZoneLookup,
    spells: Query<(
        &cards::CardDefinition,
        &cards::Owner,
        &zones::InZone,
        Has<cards::Token>,
    )>,
) {
    for action in actions.read() {
        let actions::Action::Cast { spell, form } = &action.action else {
            continue;
        };
        let spell = *spell;
        let form = *form;
        if refuse_misannounced_split_form(&mut rejected, &spells, spell, action.player, form) {
            continue;
        }
        let announced =
            announced_alternative_cost(&spells, &zone_lookup, &answers, spell, action.player, form);
        if matches!(
            form,
            vocabulary::terms::CastForm::Alternative(..)
                | vocabulary::terms::CastForm::FaceDown(_)
                | vocabulary::terms::CastForm::Bestowed(_)
                | vocabulary::terms::CastForm::BackFace(_)
                | vocabulary::terms::CastForm::Prototype(_)
                | vocabulary::terms::CastForm::Mutating(_)
        ) && announced.is_none()
        {
            bevy::log::trace!(
                target: "verdigris::601.2b",
                ?spell,
                player = ?action.player,
                ?form,
                "601.2b: announced alternative cost is not usable for this spell from its zone; refused rather than cast another way"
            );
            rejected.write(actions::Rejected::CannotCast { spell });
            continue;
        }
        let permission = datalog::Solver::legality_or_illegal_in_form(
            &answers,
            &events::Cast {
                spell,
                caster: action.player,
            },
            action.player,
            &mut failures,
            form,
        );
        bevy::log::trace!(
            target: "verdigris::601.2a",
            ?spell,
            player = ?action.player,
            ?permission,
            ?failures,
            "cast permission"
        );
        if permission != Some(rules::Legality::Legal) {
            bevy::log::debug!(
                target: "verdigris::117.2e",
                ?spell,
                player = ?action.player,
                ?permission,
                ?failures,
                "cast rejected: no player has priority while a spell or ability resolves"
            );
            rejected.write(actions::Rejected::CannotCast { spell });
            continue;
        }
        let Some(stack) = answers.rules.zones.find(STACK, None) else {
            rejected.write(actions::Rejected::CannotCast { spell });
            continue;
        };
        let Ok((definition, owner, in_zone, has_token)) = spells.get(spell) else {
            rejected.write(actions::Rejected::CannotCast { spell });
            continue;
        };
        let moved = zones::move_object(
            &mut commands,
            spell,
            definition.clone(),
            *owner,
            has_token.then_some(cards::Token),
            stack,
        );
        commands.entity(moved).insert((
            cards::Controller(action.player),
            stack::CastFromZone(**in_zone),
        ));
        insert_commander_designation_on_stack(&mut commands, moved, spell, &answers);
        if let Some(alternative) = announced {
            commands.entity(moved).insert(stack::CastWithAlternativeCost(alternative));
        }
        if answers.rules.normal_zone_permission(spell, action.player) {
            commands.entity(moved).insert(stack::NormalZonePermission);
        }
        insert_cast_form(&mut commands, moved, definition, form);
        if let vocabulary::terms::CastForm::FaceDown(_) = form
            && let Some(ability) = form.face_down_ability(definition)
        {
            commands.entity(moved).insert(cards::FaceDown::new(ability.listed));
        }
    }
}
fn insert_commander_designation_on_stack(
    commands: &mut Commands,
    moved: Entity,
    spell: Entity,
    answers: &datalog::Answers,
) {
    if let Ok(found) = answers.rules.entities.get(spell) {
        if let Some(commander) = found.get::<cards::Commander>().copied() {
            commands.entity(moved).insert(commander);
        }
        if let Some(casts) = found.get::<cards::CommanderCastsFromCommandZone>().copied() {
            commands.entity(moved).insert(casts);
        }
    }
}

fn refuse_misannounced_split_form(
    rejected: &mut MessageWriter<actions::Rejected>,
    spells: &Query<(
        &cards::CardDefinition,
        &cards::Owner,
        &zones::InZone,
        Has<cards::Token>,
    )>,
    spell: bevy::prelude::Entity,
    player: players::PlayerId,
    form: vocabulary::terms::CastForm,
) -> bool {
    let definition_is_split =
        spells.get(spell).is_ok_and(|(definition, _, _, _)| definition.is_split());
    let split_form_announced_correctly = match form {
        vocabulary::terms::CastForm::Normal
        | vocabulary::terms::CastForm::Alternative(..)
        | vocabulary::terms::CastForm::FaceDown(_)
        | vocabulary::terms::CastForm::Bestowed(_)
        | vocabulary::terms::CastForm::BackFace(_)
        | vocabulary::terms::CastForm::Prototype(_)
        | vocabulary::terms::CastForm::Mutating(_) => !definition_is_split,
        vocabulary::terms::CastForm::SplitHalf(_) | vocabulary::terms::CastForm::Fused => {
            definition_is_split
        }
    };
    if split_form_announced_correctly {
        return false;
    }
    bevy::log::trace!(
        target: "verdigris::709.3",
        ?spell,
        ?player,
        ?form,
        "709.3/702.102a: the announced form does not choose a half of a split card, or names a half of a card that is not split; refused"
    );
    rejected.write(actions::Rejected::CannotCast { spell });
    true
}

fn insert_cast_form(
    commands: &mut Commands,
    moved: bevy::prelude::Entity,
    definition: &cards::CardDefinition,
    form: vocabulary::terms::CastForm,
) {
    match form {
        vocabulary::terms::CastForm::Bestowed(keyword) => {
            commands.entity(moved).insert(cards::Bestowed(keyword));
        }
        vocabulary::terms::CastForm::Prototype(keyword) => {
            commands.entity(moved).insert(cards::Prototyped(keyword));
        }
        vocabulary::terms::CastForm::BackFace(_) => {
            let mut back_face_up = definition.clone();
            back_face_up.set_up(vocabulary::terms::Face::Back);
            commands.entity(moved).insert(back_face_up);
        }
        vocabulary::terms::CastForm::SplitHalf(_) | vocabulary::terms::CastForm::Fused => {
            commands.entity(moved).insert(cards::SplitCast(form));
        }
        vocabulary::terms::CastForm::Normal
        | vocabulary::terms::CastForm::Alternative(..)
        | vocabulary::terms::CastForm::Mutating(_)
        | vocabulary::terms::CastForm::FaceDown(_) => {}
    }
}

fn announced_alternative_cost(
    spells: &Query<(
        &cards::CardDefinition,
        &cards::Owner,
        &zones::InZone,
        Has<cards::Token>,
    )>,
    zone_lookup: &zones::ZoneLookup<'_, '_>,
    answers: &datalog::Answers,
    spell: bevy::prelude::Entity,
    caster: players::PlayerId,
    form: vocabulary::terms::CastForm,
) -> Option<vocabulary::terms::ActionCost> {
    if let vocabulary::terms::CastForm::FaceDown(keyword) = form {
        return spells.get(spell).ok().and_then(|(definition, _, in_zone, _)| {
            zone_lookup.get(**in_zone).ok().and_then(|(_, zone_name, _)| {
                definition.face_down_ability(keyword).map(|ability| vocabulary::terms::ActionCost {
                    form: vocabulary::terms::CastFormKind::Alternative,
                    id: keyword,
                    instance: 0,
                    pay: vocabulary::logic::Cost {
                        mana: ability.cast_cost,
                        parts: Vec::new(),
                    },
                    condition: None,
                    from: Some(*zone_name),
                    listed: None,
                    turn_up_cost: None,
                    target: None,
                    to_graveyard_if_not_cast: false,

                    rather_than: Some(vocabulary::terms::MANA_COST),
                    when: vocabulary::terms::AdditionalCostWhen::Announced,
                    repeatable: false,
                })
            })
        });
    }
    let (keyword, instance) = match form {
        vocabulary::terms::CastForm::Alternative(keyword, instance) => (keyword, Some(instance)),
        vocabulary::terms::CastForm::Bestowed(keyword)
        | vocabulary::terms::CastForm::BackFace(keyword)
        | vocabulary::terms::CastForm::Prototype(keyword)
        | vocabulary::terms::CastForm::Mutating(keyword) => (keyword, None),
        vocabulary::terms::CastForm::Normal
        | vocabulary::terms::CastForm::FaceDown(_)
        | vocabulary::terms::CastForm::SplitHalf(_)
        | vocabulary::terms::CastForm::Fused => {
            return None;
        }
    };
    let zone_name = spells.get(spell).ok().and_then(|(_, _, in_zone, _)| {
        zone_lookup.get(**in_zone).ok().map(|(_, zone_name, _)| *zone_name)
    })?;
    answers.rules.alternative_cast_costs(spell, zone_name).into_iter().find(|alternative| {
        alternative.id == keyword
            && instance.is_none_or(|instance| alternative.instance == instance)
            && alternative.condition.as_ref().is_none_or(|condition| {
                answers.rules.eval(condition, &events::Cast { spell, caster }, Some(spell))
            })
    })
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::EXILE;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::actions;
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::turns;

    #[test]
    fn casting_an_instant_moves_it_to_the_stack() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([RULE_OF_LAW])
                .hand([LIGHTNING_BOLT, LIGHTNING_BOLT])
                .mana_pool(mana![R, R]),
            P2,
        ]);
        let [bolt_1, bolt_2] = game.player(p1).cards_in(HAND).exactly::<2>(LIGHTNING_BOLT)?;
        game.play([p1.cast(bolt_1).targeting(p2)])?;
        assert!(game.stack().has(LIGHTNING_BOLT));
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.act(p1, actions::Action::cast(bolt_2.into()))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: bolt_2.into()
            })
        );
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn flash_lets_a_creature_be_cast_on_an_opponents_turn_while_a_sorcery_cannot() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.hand([DIVINATION, AMBUSH_VIPER]).mana_pool(mana![2, U, 1, G]),
                P2.active(),
            ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;
        let [ambush_viper] = game.player(p1).cards_in(HAND).exactly::<1>(AMBUSH_VIPER)?;

        game.play([p2.pass_priority()])?;
        let err = game.play([p1.cast(divination)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: divination.into()
            })
        );
        assert!(game.card(divination).is_in(HAND).of(p1));

        game.play([p1.cast(ambush_viper)])?;
        assert!(game.stack().has(AMBUSH_VIPER));
        Ok(())
    }

    #[test]
    fn sorcery_cannot_be_cast_while_the_stack_is_not_empty() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([LIGHTNING_BOLT, DIVINATION]).mana_pool(mana![R, 2, U]),
            P2,
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;

        game.play([p1.cast(bolt).targeting(p2)])?;
        let err = game.play([p1.cast(divination)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: divination.into()
            })
        );
        assert!(game.card(divination).is_in(HAND).of(p1));
        Ok(())
    }

    #[test]
    fn a_land_cannot_be_cast_as_a_spell() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;

        game.act(p1, actions::Action::cast(forest.into()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: forest.into()
            })
        );
        assert!(game.card(forest).is_in(HAND).of(p1));
        assert!(!game.card(forest).is_on_the_stack());
        Ok(())
    }

    #[test]
    fn zoetic_cavern_cast_face_down_is_a_face_down_creature_spell() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3, 2]), P2]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        game.play([p1.cast_in_form(cavern, morph)])?;
        let [on_stack] = game.stack().exactly::<1>(ZOETIC_CAVERN)?;
        assert_eq!(game.mana_pool(p1), mana![2], "702.37a: morph cost was paid");
        assert!(
            game.has::<cards::FaceDown>(*on_stack),
            "708.4: turned face down before the stack"
        );
        game.read_rules(|answers, _legal| {
            assert_eq!(answers.rules.announced_form(*on_stack), morph);
            let spell = answers.rules.characteristics(*on_stack, false);
            assert_eq!(
                spell.types,
                vec![cards::CardType::Creature],
                "708.4: a creature spell"
            );
            assert!(spell.name.is_empty(), "702.37a: no name");
            assert_eq!(
                spell.subtypes,
                cards::Subtypes::EMPTY,
                "702.37a: no subtypes"
            );
            assert!(spell.colors.is_empty(), "702.37a: no colour");
            assert_eq!(spell.mana_value, 0, "702.37a: no mana cost");
            assert_eq!(spell.power_toughness, Some(crate::pt!(2, 2)));
            assert!(
                spell.activated_abilities.is_empty(),
                "702.37a: no text on the stack spell"
            );
            assert!(spell.spell_ability.is_none(), "708.2: no targets");
        })
        .unwrap();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZOETIC_CAVERN)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "708.4: the permanent it becomes is face down"
        );
        assert_eq!(game.pt(on_battlefield), Some(crate::pt!(2, 2)));
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*on_battlefield, false);
            assert_eq!(permanent.types, vec![cards::CardType::Creature]);
            assert!(permanent.name.is_empty(), "702.37a: no name");
            assert_eq!(permanent.mana_value, 0, "702.37a: no mana cost");
        })
        .unwrap();
        game.play([p1.turn_face_up(on_battlefield)])?;
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.37e: the morph cost was paid to turn it face up"
        );
        assert!(
            game.last_rejection().is_none(),
            "702.37e: turn face up accepted"
        );
        assert!(
            !game.has::<cards::FaceDown>(*on_battlefield),
            "702.37e: the morph effect ends, face up"
        );
        assert_eq!(
            game.pt(on_battlefield),
            None,
            "702.37e: a land again, no P/T"
        );
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*on_battlefield, false);
            assert_eq!(permanent.types, vec![cards::CardType::Land]);
            assert_eq!(&*permanent.name, "Zoetic Cavern");
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn zoetic_cavern_can_still_be_played_as_a_land() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([P1.hand([ZOETIC_CAVERN]), P2]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        game.play([p1.play_land(cavern)])?;
        let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ZOETIC_CAVERN)?;
        assert!(
            !game.has::<cards::FaceDown>(*on_battlefield),
            "played as a land, face up"
        );
        game.read_rules(|answers, _legal| {
            let land = answers.rules.characteristics(*on_battlefield, false);
            assert_eq!(land.types, vec![cards::CardType::Land]);
            assert_eq!(&*land.name, "Zoetic Cavern");
            assert!(
                land.activated_abilities.iter().any(|ability| matches!(
                    ability,
                    vocabulary::terms::ActivatedAbility::Mana { .. }
                )),
                "305.1: the land's own mana ability is there face up"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn a_face_down_cast_must_obey_creature_spell_timing() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3]), P2.active()]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        game.play([p2.pass_priority()])?;
        let err = game.play([p1.cast_in_form(cavern, morph)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: cavern.into()
            }),
            "702.37c: effects that would apply to casting a creature spell apply (601.3e)"
        );
        assert!(game.card(cavern).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![3]);
        Ok(())
    }

    #[test]
    fn a_countered_face_down_spell_is_the_printed_card_in_the_graveyard() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ZOETIC_CAVERN]).mana_pool(mana![3]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [cavern] = game.player(p1).cards_in(HAND).exactly::<1>(ZOETIC_CAVERN)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast_in_form(cavern, morph).pass_priority()])?;
        let [on_stack] = game.stack().exactly::<1>(ZOETIC_CAVERN)?;
        game.play([
            p2.cast(cancel).targeting(on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        let [in_graveyard] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ZOETIC_CAVERN)?;
        assert!(
            !game.has::<cards::FaceDown>(*in_graveyard),
            "400.7: a new object, face up in the graveyard"
        );
        let definition = game.get::<cards::CardDefinition>(*in_graveyard).unwrap();
        assert_eq!(
            &*definition.name, "Zoetic Cavern",
            "708.9: revealed as it moves"
        );
        assert_eq!(definition.type_line.types, vec![cards::CardType::Land]);
        Ok(())
    }

    #[test]
    fn a_sorcery_cannot_be_cast_during_combat() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::builder()
            .turn(1, turns::Step::DeclareAttackers)
            .players([P1.hand([DIVINATION]).mana_pool(mana![2, U]), P2]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;

        game.act(p1, actions::Action::cast(divination.into()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: divination.into()
            })
        );
        assert!(game.card(divination).is_in(HAND).of(p1));
        assert!(!game.card(divination).is_on_the_stack());
        Ok(())
    }

    #[test]
    fn leyline_of_anticipation_lets_a_player_cast_a_sorcery_on_an_opponents_turn() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([LEYLINE_OF_ANTICIPATION]).hand([DIVINATION]).mana_pool(mana![2, U]),
                P2.active(),
            ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;

        game.play([p2.pass_priority()])?;
        game.play([p1.cast(divination)])?;

        assert!(game.stack().has(DIVINATION));
        Ok(())
    }

    #[test]
    fn leyline_of_anticipation_lets_a_player_cast_a_sorcery_during_combat() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::builder().turn(1, turns::Step::DeclareAttackers).players([
                P1.battlefield([LEYLINE_OF_ANTICIPATION]).hand([DIVINATION]).mana_pool(mana![2, U]),
                P2,
            ]);
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;

        game.play([p1.cast(divination)])?;

        assert!(game.stack().has(DIVINATION));
        Ok(())
    }

    #[test]
    fn leyline_of_anticipation_lets_a_player_cast_a_sorcery_while_the_stack_is_not_empty()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LEYLINE_OF_ANTICIPATION])
                .hand([LIGHTNING_BOLT, DIVINATION])
                .mana_pool(mana![R, 2, U]),
            P2.hand([DISPEL]).mana_pool(mana![U]),
        ]);
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [dispel] = game.player(p2).cards_in(HAND).exactly::<1>(DISPEL)?;
        let [divination] = game.player(p1).cards_in(HAND).exactly::<1>(DIVINATION)?;

        game.play([p1.cast(bolt).targeting(p2).pass_priority()])?;
        let [bolt_on_stack] = game.stack().exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.cast(dispel).targeting(bolt_on_stack)])?;
        game.play([p2.pass_priority(), p1.cast(divination)])?;

        assert!(game.stack().has(DIVINATION));
        Ok(())
    }

    #[test]
    fn leyline_of_anticipation_does_not_let_an_opponent_cast_a_sorcery_at_instant_speed()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LEYLINE_OF_ANTICIPATION]),
            P2.hand([DIVINATION]).mana_pool(mana![2, U]),
        ]);
        let [divination] = game.player(p2).cards_in(HAND).exactly::<1>(DIVINATION)?;

        game.play([p1.pass_priority()])?;
        game.act(p2, actions::Action::cast(divination.into()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: divination.into()
            })
        );
        assert!(game.card(divination).is_in(HAND).of(p2));
        assert!(!game.card(divination).is_on_the_stack());
        Ok(())
    }

    #[test]
    fn a_land_cannot_be_cast_as_a_spell_even_with_leyline_of_anticipation() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.battlefield([LEYLINE_OF_ANTICIPATION]).hand([FOREST]), P2]);
        let [forest] = game.player(p1).cards_in(HAND).exactly::<1>(FOREST)?;

        game.act(p1, actions::Action::cast(forest.into()))?;

        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: forest.into()
            })
        );
        assert!(game.card(forest).is_in(HAND).of(p1));
        assert!(!game.card(forest).is_on_the_stack());
        Ok(())
    }

    #[test]
    fn a_spell_with_split_second_prevents_other_spells_being_cast() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([KROSAN_GRIP, LIGHTNING_BOLT]).mana_pool(mana![2, G, R]),
            P2.battlefield([RULE_OF_LAW]).hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [grip] = game.player(p1).cards_in(HAND).exactly::<1>(KROSAN_GRIP)?;
        let [rule] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
        let [bolt_p2] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;

        game.play([p1.cast(grip).targeting(rule).pass_priority()])?;
        assert!(game.stack().has(KROSAN_GRIP));
        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            !legal.actions.contains(&(
                actions::Action::cast(*bolt_p2),
                crate::rules::Legality::Legal
            )),
            "702.61a: while split second is on the stack, no other spell is listed as castable, got {:?}",
            legal.actions
        );

        let err = game.play([p2.cast(bolt_p2).targeting(p1)]).unwrap_err();
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::CannotCast {
                spell: bolt_p2.into()
            })
        );
        assert!(game.card(bolt_p2).is_in(HAND).of(p2));

        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(game.moved(rule).to(GRAVEYARD).of(p2));
        Ok(())
    }

    #[test]
    fn alive_cast_as_the_left_half_creates_a_centaur() -> TestResult {
        let alive = vocabulary::terms::CastForm::SplitHalf(vocabulary::terms::Face::Front);
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([ALIVE_WELL]).mana_pool(mana![3, G]), P2]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
        game.play([p1.cast_in_form(card, alive)])?;
        let [on_stack] = game.stack().exactly::<1>(ALIVE_WELL)?;
        game.read_rules(|answers, _legal| {
            assert_eq!(answers.rules.announced_form(*on_stack), alive);
            let spell = answers.rules.characteristics(*on_stack, false);
            assert_eq!(
                &*spell.name, "Alive",
                "709.3b: only the left half exists on the stack"
            );
            assert_eq!(
                spell.mana_value, 4,
                "709.3a: only the left half is evaluated"
            );
            assert_eq!(spell.colors, vec![cards::Color::Green]);
        })
        .unwrap();
        assert_eq!(game.mana_pool(p1), mana![], "the left half’s cost was paid");
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [centaur] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CENTAUR_TOKEN)?;
        assert_eq!(game.pt(centaur), Some(crate::pt!(3, 3)));
        assert_eq!(game.life(p1), 20, "only the left half resolved");
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn well_cast_as_the_right_half_gains_life_for_creatures_you_control() -> TestResult {
        let well = vocabulary::terms::CastForm::SplitHalf(vocabulary::terms::Face::Back);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS]).hand([ALIVE_WELL]).mana_pool(mana![W]),
            P2,
        ]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
        game.play([p1.cast_in_form(card, well)])?;
        let [on_stack] = game.stack().exactly::<1>(ALIVE_WELL)?;
        game.read_rules(|answers, _legal| {
            assert_eq!(answers.rules.announced_form(*on_stack), well);
            let spell = answers.rules.characteristics(*on_stack, false);
            assert_eq!(
                &*spell.name, "Well",
                "709.3b: only the right half exists on the stack"
            );
            assert_eq!(
                spell.mana_value, 1,
                "709.3a: only the right half is evaluated"
            );
            assert_eq!(spell.colors, vec![cards::Color::White]);
        })
        .unwrap();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 24, "Well: 2 life for each of the two Bears");
        assert!(game.player(p1).cards_in(BATTLEFIELD).has_no(CENTAUR_TOKEN));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn fused_cast_pays_both_halves_and_resolves_left_then_right() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([ALIVE_WELL]).mana_pool(mana![3, G, W]),
            P2,
        ]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
        game.play([p1.cast_in_form(card, vocabulary::terms::CastForm::Fused)])?;
        let [on_stack] = game.stack().exactly::<1>(ALIVE_WELL)?;
        game.read_rules(|answers, _legal| {
            assert_eq!(
                answers.rules.announced_form(*on_stack),
                vocabulary::terms::CastForm::Fused
            );
            let spell = answers.rules.characteristics(*on_stack, false);
            assert_eq!(spell.mana_value, 5, "702.102b/709.4d: both halves combined");
            assert_eq!(
                spell.colors,
                vec![cards::Color::White, cards::Color::Green],
                "702.102c: the total cost includes each half"
            );
        })
        .unwrap();
        assert_eq!(game.mana_pool(p1), mana![], "both halves’ costs were paid");
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [centaur] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(CENTAUR_TOKEN)?;
        assert_eq!(game.pt(centaur), Some(crate::pt!(3, 3)), "Alive resolved");
        assert_eq!(
            game.life(p1),
            24,
            "702.102d: Well resolves after Alive, so it counts the Bear and the new Centaur"
        );
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn fused_left_then_right_counts_the_new_centaur() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([ALIVE_WELL]).mana_pool(mana![3, G, W]),
            P2,
        ]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
        game.play([p1.cast_in_form(card, vocabulary::terms::CastForm::Fused)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.life(p1),
            24,
            "702.102d: left first (the Centaur exists), then Well counts it: 2 x 2 creatures"
        );
        Ok(())
    }

    #[test]
    fn a_split_card_cannot_be_cast_without_choosing_a_half() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.hand([ALIVE_WELL]).mana_pool(mana![3, G, W]), P2]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(ALIVE_WELL)?;
        game.act(p1, actions::Action::cast(card.into()))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast { spell: card.into() }),
            "709.3: a player chooses which half they are casting"
        );
        assert!(game.card(card).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![3, G, W]);
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn a_split_card_cannot_be_cast_fused_from_the_graveyard() -> TestResult {
        let (mut game, [p1, ..]) =
            MockGame::new([P1.graveyard([ALIVE_WELL]).mana_pool(mana![3, G, W]), P2]);
        let [card] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ALIVE_WELL)?;
        game.act(
            p1,
            actions::Action::from_cast_in_form(card.into(), vocabulary::terms::CastForm::Fused),
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast { spell: card.into() }),
            "702.102a: fuse applies while the card is in a player’s hand"
        );
        assert!(game.card(card).is_in(GRAVEYARD).of(p1));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn fused_wear_tear_asks_a_target_for_each_half_and_destroys_both() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WEAR_TEAR]).mana_pool(mana![1, R, W]),
            P2.battlefield([PERILOUS_MYR, RULE_OF_LAW]),
        ]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
        let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
        let [rule] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
        game.play([
            p1.cast_in_form(card, vocabulary::terms::CastForm::Fused)
                .targeting(myr)
                .targeting(rule)
                .pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.moved(myr).to(GRAVEYARD).of(p2),
            "Wear destroyed the artifact"
        );
        assert!(
            game.moved(rule).to(GRAVEYARD).of(p2),
            "Tear destroyed the enchantment"
        );
        assert!(game.moved(card).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn fused_wear_tear_still_destroys_the_enchantment_when_the_artifact_is_gone() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([WEAR_TEAR]).mana_pool(mana![1, R, W]),
            P2.battlefield([PERILOUS_MYR, RULE_OF_LAW]).hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
        let [myr] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(PERILOUS_MYR)?;
        let [rule] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p1.cast_in_form(card, vocabulary::terms::CastForm::Fused)
                .targeting(myr)
                .targeting(rule),
            p1.pass_priority(),
            p2.cast(murder).targeting(myr).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(myr).to(GRAVEYARD).of(p2));
        assert!(
            game.stack().has(WEAR_TEAR),
            "the fused spell is still on the stack"
        );
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        assert!(
            game.moved(rule).to(GRAVEYARD).of(p2),
            "608.2b: one illegal target does not stop the other half"
        );
        assert!(game.moved(card).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn consign_from_hand_then_oblivion_from_the_graveyard_exiles_the_card() -> TestResult {
        let consign = vocabulary::terms::CastForm::SplitHalf(vocabulary::terms::Face::Front);
        let oblivion = vocabulary::terms::CastForm::SplitHalf(vocabulary::terms::Face::Back);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CONSIGN_OBLIVION]).mana_pool(mana![1, U, 4, B]),
            P2.battlefield([GRIZZLY_BEARS]).hand([GRIZZLY_BEARS, GRIZZLY_BEARS]),
        ]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(CONSIGN_OBLIVION)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [discard_1, discard_2] = game.player(p2).cards_in(HAND).exactly::<2>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast_in_form(card, consign).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.moved(bears).to(HAND).of(p2),
            "Consign bounced the Bears"
        );
        assert!(
            game.moved(card).to(GRAVEYARD).of(p1),
            "702.127a: the left half was cast from hand, so it goes to the graveyard"
        );
        let [card] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CONSIGN_OBLIVION)?;
        game.play([
            p1.cast_in_form(card, oblivion).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p2.discard([discard_1, discard_2])])?;
        assert!(
            game.moved(discard_1).to(GRAVEYARD).of(p2),
            "Oblivion resolved"
        );
        assert!(
            game.moved(discard_2).to(GRAVEYARD).of(p2),
            "Oblivion resolved"
        );
        assert!(
            game.moved(card).to(EXILE).of(p1),
            "702.127a: cast from a graveyard, exiled instead of the graveyard"
        );
        assert!(!game.player(p1).cards_in(GRAVEYARD).has(CONSIGN_OBLIVION));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn oblivion_cannot_be_cast_from_hand() -> TestResult {
        let oblivion = vocabulary::terms::CastForm::SplitHalf(vocabulary::terms::Face::Back);
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.hand([CONSIGN_OBLIVION]).mana_pool(mana![4, B]), P2]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(CONSIGN_OBLIVION)?;
        game.act(
            p1,
            actions::Action::from_cast_in_form(card.into(), oblivion),
        )?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast { spell: card.into() }),
            "702.127a: this half can’t be cast from any zone other than a graveyard"
        );
        assert!(game.card(card).is_in(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![4, B]);
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn consign_cannot_be_cast_from_the_graveyard() -> TestResult {
        let consign = vocabulary::terms::CastForm::SplitHalf(vocabulary::terms::Face::Front);
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.graveyard([CONSIGN_OBLIVION]).mana_pool(mana![1, U]), P2]);
        let [card] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CONSIGN_OBLIVION)?;
        game.act(p1, actions::Action::from_cast_in_form(card.into(), consign))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast { spell: card.into() }),
            "702.127a: only the aftermath half may be cast from the graveyard"
        );
        assert!(game.card(card).is_in(GRAVEYARD).of(p1));
        assert_eq!(game.mana_pool(p1), mana![1, U]);
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn a_countered_oblivion_is_exiled_instead_of_the_graveyard() -> TestResult {
        let oblivion = vocabulary::terms::CastForm::SplitHalf(vocabulary::terms::Face::Back);
        let (mut game, [p1, p2]) = MockGame::new([
            P1.graveyard([CONSIGN_OBLIVION]).mana_pool(mana![4, B]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [card] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(CONSIGN_OBLIVION)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast_in_form(card, oblivion).targeting(p2).pass_priority()])?;
        let [on_stack] = game.stack().exactly::<1>(CONSIGN_OBLIVION)?;
        game.play([
            p2.cast(cancel).targeting(on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(
            game.moved(card).to(EXILE).of(p1),
            "702.127a: exiled any time it would leave the stack, countered included"
        );
        assert!(!game.player(p1).cards_in(GRAVEYARD).has(CONSIGN_OBLIVION));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    fn fused_wear_tear_without_an_enchantment_to_target_cannot_be_cast() -> TestResult {
        let (mut game, [p1, ..]) = MockGame::new([
            P1.hand([WEAR_TEAR]).mana_pool(mana![1, R, W]),
            P2.battlefield([PERILOUS_MYR]),
        ]);
        let [card] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
        game.app.update();
        let legal = game.app.world().resource::<actions::LegalActions>().clone();
        assert!(
            legal.actions.iter().any(|(action, legality)| *action
                == actions::Action::from_cast_in_form(
                    card.into(),
                    vocabulary::terms::CastForm::Fused
                )
                && matches!(legality, crate::rules::Legality::Illegal(_))),
            "601.2c/702.102: a fused spell needs a legal target for each half, so it is not listed as castable"
        );
        let err =
            game.play([p1.cast_in_form(card, vocabulary::terms::CastForm::Fused)]).unwrap_err();
        let [card_back] = game.player(p1).cards_in(HAND).exactly::<1>(WEAR_TEAR)?;
        assert_eq!(
            err.rejection(),
            Some(&actions::Rejected::NoLegalTargets {
                spell: card_back.into()
            })
        );
        assert!(game.moved(card).to(HAND).of(p1));
        assert_eq!(game.mana_pool(p1), mana![1, R, W]);
        Ok(())
    }

    #[test]
    fn a_resolved_epic_spell_prevents_its_controller_from_casting_spells() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ENDLESS_SWARM, LIGHTNING_BOLT, GRIZZLY_BEARS]).mana_pool(mana![5, G, G, G, R]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p1.cast(swarm).pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(SNAKE_TOKEN)?;
        assert_eq!(
            game.with_query::<&crate::stack::DelayedTrigger, _>(|found| found.iter().count()),
            1,
            "702.50a: the delayed triggered ability"
        );

        game.act(p1, actions::Action::cast(bolt.into()))?;
        assert_eq!(
            game.last_rejection(),
            Some(&actions::Rejected::CannotCast { spell: bolt.into() }),
            "702.50a: “For the rest of the game, you can’t cast spells”"
        );
        assert!(game.card(bolt).is_in(HAND).of(p1));
        game.assert_legal_actions_agree()?;
        Ok(())
    }

    #[test]
    #[ignore = "known bug: a rebound cast from exile is still offered at the upkeep after the controller's epic spell resolved; expected: 702.50b (\"A player can’t cast spells once a spell with epic they control resolves\"), 702.88a (rebound's cast at the upkeep); fix: the cast-during-resolution path asks the same legality check as 601.2a"]
    fn a_rebound_spell_is_not_cast_at_upkeep_once_epic_locks_its_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([FAITHLESS_SALVAGING, ENDLESS_SWARM, GRIZZLY_BEARS])
                .mana_pool(mana![5, G, G, G, 1, R]),
            P2,
        ]);
        let [salvaging] = game.player(p1).cards_in(HAND).exactly::<1>(FAITHLESS_SALVAGING)?;
        let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
        let [discarded] = game.player(p1).cards_in(HAND).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(salvaging).pass_priority(), p2.pass_priority()])?;
        for _ in 0..10 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        game.play([p1.discard([discarded])])?;
        game.tick();
        game.tick();
        let [exiled] = game.player(p1).cards_in(EXILE).exactly::<1>(FAITHLESS_SALVAGING)?;
        game.play([p1.cast(swarm).pass_priority(), p2.pass_priority()])?;
        game.player(p1).cards_in(GRAVEYARD).exactly::<1>(ENDLESS_SWARM)?;
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority_all()?;
        }
        if let Some(actions::Choice::Pick(choice)) = game.pending_choice() {
            let triggers: Vec<bevy::prelude::Entity> =
                choice.fixed().unwrap().iter().copied().collect();
            game.play([p1.order_triggers([triggers[0], triggers[1]])])?;
        }
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.pass_priority_all()?;
        }
        game.play([p1.accept()])?;
        assert!(
            !game.stack().has(FAITHLESS_SALVAGING),
            "702.50b: the epic-locked controller casts nothing, the rebound cast of {exiled:?} included"
        );
        Ok(())
    }

    #[test]
    fn a_countered_epic_spell_neither_locks_nor_copies_its_controller() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ENDLESS_SWARM, LIGHTNING_BOLT]).mana_pool(mana![3, G, G, G, R, R, R]),
            P2.hand([CANCEL]).mana_pool(mana![1, U, U]),
        ]);
        let [swarm] = game.player(p1).cards_in(HAND).exactly::<1>(ENDLESS_SWARM)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [cancel] = game.player(p2).cards_in(HAND).exactly::<1>(CANCEL)?;
        game.play([p1.cast(swarm).pass_priority()])?;
        let [swarm_on_stack] = game.stack().exactly::<1>(ENDLESS_SWARM)?;
        game.play([
            p2.cast(cancel).targeting(swarm_on_stack).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert_eq!(
            game.with_query::<&crate::stack::DelayedTrigger, _>(|found| found.iter().count()),
            0,
            "702.50b: a countered spell never resolved"
        );
        game.play([
            p1.cast(bolt).targeting(p2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(
            game.life(p2),
            17,
            "the epic controller can still cast spells"
        );
        Ok(())
    }
}
