use bevy::prelude::{Commands, Entity, Query, ResMut, With};

use crate::BATTLEFIELD;
use crate::cards;
use crate::counters;
use crate::effects;
use crate::zones;

type LayerCard<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static cards::CardDefinition,
        &'static zones::InZone,
        cards::CurrentMarkers<'static>,
        Option<&'static counters::Counters>,
        Option<&'static cards::Controller>,
        Option<&'static cards::EnteredUnder>,
        Option<&'static cards::FaceDown>,
        Option<&'static cards::Bestowed>,
        Option<&'static cards::Prototyped>,
        Option<&'static cards::SplitCast>,
        Option<&'static cards::MergedComponents>,
    ),
>;

/// 613.1. The values of an object’s characteristics are determined by starting with the actual
/// object. For a card, that means the values of the characteristics printed on that card. For a
/// token or a copy of a spell or card, that means the values of the characteristics defined by the
/// effect that created it. Then all applicable continuous effects are applied in a series of layers
/// in the following order:
///
/// 613.4c Layer 7c: Effects and counters that modify power and/or toughness (but don’t set power
/// and/or toughness to a specific number or value) are applied.
///
/// # See also
///
/// 613.2b Layer 1b: Face-down spells and permanents have their characteristics modified as defined
/// in rule 708.2.
///
/// 613.1d Layer 4: Type-changing effects are applied. These include effects that change
/// an object’s card type, subtype, and/or supertype.
///
/// 613.4b Layer 7b: Effects that set power and/or toughness to a specific number or
/// value are applied. Effects that refer to the base power and/or toughness of a
/// creature apply in this layer.
///
/// 613.1e Layer 5: Color-changing effects are applied.
///
/// 613.1f Layer 6: Ability-adding effects, keyword counters, ability-removing effects, and
/// effects that say an object can’t have an ability are applied.
///
/// 613.5. The application of continuous effects as described by the layer system is continually and
/// automatically performed by the game. All resulting changes to an object’s characteristics are
/// instantaneous.
///
/// 613.7. Within a layer or sublayer, determining which order effects are applied in is usually
/// done using a timestamp system. An effect with an earlier timestamp is applied before an effect
/// with a later timestamp.
///
/// 613.1b Layer 2: Control-changing effects are applied.
///
/// 110.2. A permanent’s owner is the same as the owner of the card that represents it (unless
/// it’s a token; see rule 111.2). A permanent’s controller is, by default, the player under whose
/// control it entered the battlefield. Every permanent has a controller.
///
/// 603.10d Abilities that trigger when a player loses control of an object or when a player’s
/// opponent gains control of an object from that player look back in time.
///
/// 506.4. A permanent is removed from combat if it leaves the battlefield, if its controller
/// changes, if it phases out, if an effect specifically removes it from combat, if it’s a
/// planeswalker that’s being attacked and stops being a planeswalker, if it’s a battle that’s being
/// attacked and stops being a battle, or if it’s an attacking or blocking creature that regenerates
/// (see rule 701.19), stops being a creature, or becomes a battle. A creature that’s removed from
/// combat stops being an attacking, blocking, blocked, and/or unblocked creature. A planeswalker or
/// battle that’s removed from combat stops being attacked.
///
/// 302.6. A creature’s activated ability with the tap symbol or the untap symbol in its activation
/// cost can’t be activated unless the creature has been under its controller’s control
/// continuously since their most recent turn began. A creature can’t attack unless it has been
/// under its controller’s control continuously since their most recent turn began. This rule is
/// informally called the “summoning sickness” rule.
///
/// 702.10b If a creature has haste, it can attack even if it hasn’t been controlled by its
/// controller continuously since their most recent turn began. (See rule 302.6.)
///
/// 514.2. Second, the following actions happen simultaneously: all damage marked on permanents
/// (including phased-out permanents) is removed and all “until end of turn” and “this turn” effects
/// end. This turn-based action doesn’t use the stack.
///
/// 701.26b To untap a permanent, rotate it back to the upright position from a sideways position.
/// Only tapped permanents can be untapped.
///
/// # Notes
///
/// 613.1f: a keyword's triggered abilities are abilities the permanent has, so this layer pass
/// includes them (`with_keyword_abilities`), exactly as `rules::characteristics` does.
///
/// 113.2c: "If an object has multiple instances of the same ability, each instance functions
/// independently." `with_ability`, the `GainKeyword` arm of `with_layered` and
/// `with_merged_components` keep a second equal keyword unless `Keyword::is_redundant`
/// (`redundant()`). Only the keywords whose CR text says "redundant" are marked, e.g. flying
/// 702.9c, deathtouch 702.2f, lifelink 702.15f, wither 702.80d: their second copy is dropped.
/// Every other keyword keeps each copy, tested by `gaining_counting_keyword_twice_counts_twice`
/// (prowess 702.108b and the rest), `gaining_affinity_twice_counts_twice` (702.41b),
/// `gaining_enters_with_keyword_twice_keeps_both_instances` (amplify 702.38b, sunburst 702.44d,
/// bloodthirst 702.54c) and `gaining_unmarked_keyword_twice_keeps_both_copies` (vanishing
/// 702.63c, modular 702.43b, graft 702.58b, absorb 702.64c), and the redundant ones by
/// `gaining_redundant_keyword_twice_keeps_one`, all in `with_layered.rs`.
/// Amplify, sunburst and bloodthirst: their second instance reaches the replacement pass as a
/// second equal change from the same source; `mtds/rules/replacements.rs` lets a source apply a
/// change once per matching instance of it (702.38b "each one works separately", 702.44d,
/// 702.54c) and never more, so the same change consulted under two references still applies
/// once. No card in the pool grants amplify, sunburst or bloodthirst, so no `MockGame` test
/// reaches a second instance; the layer test above is the only check.
///
/// Not checked after the default changed: a granted second copy of modular 702.43b, graft
/// 702.58b and absorb 702.64c now reaches the layer pass, but their effects come from
/// enters-with, replacement and cost-reduction modifications, which `with_keyword_abilities`
/// does not expand. The reader that sees a second instance was not checked. 702.63c vanishing
/// ("each works separately") is a trigger and is covered above. Undaunted 702.125c ("each of
/// them applies"), riot 702.136b and enlist 702.154d were deduplicated before and now keep
/// their copies at this layer; their readers are checked in `r508_1a` (enlist tests) and
/// `r614_1a` (riot tests). Undaunted 702.125c is read by
/// `sublime_exhalation_costs_one_less_for_each_opponent` in `r601_2f_total_cost.rs` (Double
/// Daunt, two instances), and toxic 702.164b (sum of all N values) by
/// `damage_is_announced_so_a_damage_trigger_fires` in `r120_3_damage_results.rs` (Test
/// Double Toxic, two toxic 1 instances).
/// Keywords whose CR text says multiple instances are redundant (flying 702.9c,
/// deathtouch 702.2f, trample 702.19g, vigilance 702.20c and the like) are correctly deduped.
///
/// Card-type filters (`creature()`) now read an object's current type: the layered value
/// on the battlefield, last known information when looking back (603.10a), and the printed
/// value everywhere else. Supertypes, name and mana value are `Characteristics` fields too
/// (printed values, cleared by the face-down step of 613.2b; no layer changes them), so
/// `legendary()` and the world rule (704.5k) read them from `Rules::characteristics`, as do
/// 704.5m ("If an Aura is attached to an illegal object or
/// player, or is not attached to an object or player, that Aura is put into its owner’s
/// graveyard"), 704.5n ("If an Equipment or Fortification is attached to an illegal
/// permanent or to a player, it becomes unattached from that permanent or player") and
/// 305.6 ("An object with the land card type and
/// a basic land type has the intrinsic ability") for their subtypes and types. Dryad Arbor's green
/// is likewise not modelled in its fixture: a land has no mana cost to derive it from, and no
/// builder states a land's colour. Subtype look-back (`eval_subtype`'s `LastKnown` branch) is
/// defensive and not proven red by any test: the `EffectiveSubtypes` marker and last known
/// information derive from the same effects in the same settle, so no reachable line of play
/// separates them.
///
/// 613.5's continual application also covers a static ability granted by another static ability:
/// this pass records each object's layer output in `effects::LayerChanged`, and the settle loop
/// runs another pass only when that output really changed, so 611.3a spawns the granted ability's
/// effect in the same settle. A resolving ability can grant a static ability (Backup, 702.165:
/// Chomping Kavu's granted "can't be blocked" ability, proved in `r611_3a_static_effects`); a
/// static ability granting another static ability still has no game test, so the loop itself is
/// proved by the stub tests in `mtds/rules_plugin/settle_pipeline.rs`.
///
/// 613.6. If an effect starts to apply in one layer and/or sublayer, it will continue to be applied
/// to the same set of objects in each other applicable layer and/or sublayer, even if the ability
/// generating the effect is removed during this process. Within one layer pass the locked affected
/// set in `r611_3a` is that set; whether the effect still applies in a later pass is 611.3a.
///
/// Phased-out permanents (702.26d): "The phasing event doesn’t actually cause a permanent to
/// change zones or control" — but this pass applies no effects to a phased-out permanent, so a
/// stolen permanent's derived `Controller` component transiently reverts to the player it
/// entered under while it is phased out. That revert announces nothing (702.26b: the permanent
/// does not exist, and `r613_1b` requires `OnBattlefield`), and 502.1 does not read it: the
/// controller when it phased out is recorded on `PhasedOut` by 702.26b. What is not modelled:
/// if a permanent (not until-end-of-turn) control effect survives the phase-out, this pass
/// writes the thief back at phase-in and `r613_1b` would announce that restoration as a gain
/// of control — the words it misses are the 702.26d quote above.
///
/// Awakening of Vitu-Ghazi: the printed text also says the awakened land is a creature
/// “with haste named Vitu-Ghazi”. That name change is not modelled (there are no
/// name-changing effects, and this pass derives the name from the printed card), so
/// two awakened lands that began with different names do not yet share a name for the
/// legend rule: 704.5j “If two or more legendary permanents with the same name are
/// controlled by the same player, that player chooses one of them, and the rest are put
/// into their owners’ graveyards. This is called the “legend rule.”” The ignored test
/// `two_awakened_lands_share_the_name_and_the_legend_rule_applies` below is the real
/// scenario (a Forest and a Mountain, both awakened).
pub fn r613_1_r613_4c_layers(
    mut commands: Commands,
    cards: LayerCard<'_, '_>,
    definitions: Query<&'static cards::CardDefinition>,
    locked: Query<&effects::ContinuousEffect>,
    phased_out_sources: Query<(), With<cards::PhasedOut>>,
    zones: zones::ZoneLookup,
    mut layer_changed: ResMut<effects::LayerChanged>,
) {
    for (
        card,
        definition,
        in_zone,
        current,
        held,
        controller,
        entered_under,
        face_down,
        bestowed,
        prototyped,
        split_cast,
        merged,
    ) in cards.iter()
    {
        let on_battlefield = zones.contains(BATTLEFIELD, **in_zone);
        let applicable: Vec<effects::ContinuousEffect> = if current.phased_out {
            Vec::new()
        } else {
            locked
                .iter()
                .filter(|effect| effect.affected == card)
                .filter(|effect| {
                    effect.source.is_none_or(|source| phased_out_sources.get(source).is_err())
                })
                .cloned()
                .collect()
        };
        let merged_top = merged
            .and_then(|held| held.first().copied())
            .filter(|top| *top != card)
            .and_then(|top| definitions.get(top).ok());
        let considered = merged_top.map_or_else(
            || {
                prototyped.map_or_else(
                    || {
                        bestowed.map_or_else(
                            || {
                                split_cast.map_or_else(
                                    || {
                                        vocabulary::terms::CastForm::Normal
                                            .considered_definition(definition)
                                    },
                                    |split_cast| (**split_cast).considered_definition(definition),
                                )
                            },
                            |bestowed| {
                                vocabulary::terms::CastForm::Bestowed(**bestowed)
                                    .considered_definition(definition)
                            },
                        )
                    },
                    |prototyped| {
                        vocabulary::terms::CastForm::Prototype(**prototyped)
                            .considered_definition(definition)
                    },
                )
            },
            |top_definition| {
                vocabulary::terms::CastForm::Normal.considered_definition(top_definition)
            },
        );
        let characteristics = cards::Characteristics::from_printed(&considered, on_battlefield)
            .with_face_down(face_down)
            .with_effects(&applicable)
            .with_counters(held);
        let characteristics = with_merged_components(characteristics, merged, card, &definitions);
        let characteristics = characteristics
            .with_keyword_abilities()
            .with_default_controller(entered_under.map(|under| **under));
        bevy::log::trace!(
            target: "verdigris::613.1",
            card = ?card,
            on_battlefield,
            applicable = ?applicable,
            types = ?characteristics.types,
            power_toughness = ?characteristics.power_toughness,
            ?controller,
            ?entered_under,
            derived_controller = ?characteristics.controller,
            "layer pass"
        );
        characteristics.write_markers(&mut commands.entity(card), current);
        if characteristics.on_battlefield
            && characteristics.controller != controller.map(|held| **held)
            && let Some(player) = characteristics.controller
        {
            commands.entity(card).insert(cards::Controller(player));
        }
        layer_changed.record(card, &characteristics);
    }
}

fn with_merged_components(
    mut characteristics: cards::Characteristics,
    merged: Option<&cards::MergedComponents>,
    card: bevy::prelude::Entity,
    definitions: &bevy::prelude::Query<&'static cards::CardDefinition>,
) -> cards::Characteristics {
    let Some(held) = merged else {
        return characteristics;
    };
    let top = held.first().copied().unwrap_or(card);
    for component in held.iter().copied().filter(|component| *component != top) {
        let Ok(component_definition) = definitions.get(component) else {
            continue;
        };
        for keyword in component_definition.keywords() {
            if !keyword.is_redundant() || !characteristics.keywords.contains(&keyword) {
                characteristics.keywords.push(keyword);
            }
        }
        characteristics.triggered_abilities.extend(component_definition.triggered_abilities());
        characteristics
            .activated_abilities
            .extend(component_definition.activated_abilities().cloned());
        characteristics
            .continuous_abilities
            .extend(component_definition.continuous_abilities().cloned());
        characteristics
            .replacement_abilities
            .extend(component_definition.replacement_abilities().cloned());
    }
    characteristics
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use crate::actions;
    use crate::cards;
    use crate::counters;
    use crate::effects;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::turns;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};
    use vocabulary::prelude::SLIVER;

    #[test]
    fn battlefield_cards_get_derived_markers() -> TestResult {
        let (mut game, [p1, _]) = MockGame::new([
            P1.battlefield([GRIZZLY_BEARS]).hand([
                GIANT_GROWTH,
                SILENT_SKIMMER,
                WOODLAND_CHANGELING,
            ]),
            P2,
        ]);
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [skimmer] = game.player(p1).cards_in(HAND).exactly::<1>(SILENT_SKIMMER)?;
        let [changeling] = game.player(p1).cards_in(HAND).exactly::<1>(WOODLAND_CHANGELING)?;
        game.pass_priority()?;
        assert!(
            game.get::<cards::EffectiveSubtypes>(changeling)
                .is_some_and(|subtypes| subtypes.contains(SLIVER)),
            "604.3: changeling works in every zone"
        );
        assert!(game.has::<cards::OnBattlefield>(bears));
        assert_eq!(game.pt(bears), Some(crate::pt!(2, 2)));
        assert!(!game.has::<cards::OnBattlefield>(growth));
        assert!(game.pt(growth).is_none());
        assert_eq!(
            game.get::<cards::EffectiveColors>(bears).map(|colors| colors.to_vec()),
            Some(vec![cards::Color::Green])
        );
        assert_eq!(
            game.get::<cards::EffectiveColors>(skimmer).map(|colors| colors.to_vec()),
            Some(Vec::new()),
            "604.3: a card's own CDA functions in every zone"
        );
        Ok(())
    }

    #[test]
    fn jump_grants_flying_until_end_of_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JUMP]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![U]),
            P2,
        ]);
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(jump).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        assert!(game.moved(jump).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn flying_stays_while_a_second_jump_is_active() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JUMP, JUMP]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![U, U]),
            P2,
        ]);
        let [jump_1, jump_2] = game.player(p1).cards_in(HAND).exactly::<2>(JUMP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(jump_1).targeting(bears),
            p1.cast(jump_2).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        let grants = game.with_query::<&effects::ContinuousEffect, usize>(|granted| {
            granted
                .iter()
                .filter(|effect| {
                    effect.affected == bears
                        && effect.modification
                            == effects::Modification::Characteristic(effects::Layered::GainKeyword(
                                keywords::flying(),
                            ))
                })
                .count()
        });
        assert_eq!(grants, 2);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn flying_ends_at_cleanup() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([JUMP]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![U]),
            P2,
        ]);
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(jump).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    !answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn backup_grants_vigilance_and_a_counter_to_another_creature_until_end_of_turn() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SIGILED_SENTINEL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![2, W]),
            P2,
        ]);
        let [sentinel_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIGILED_SENTINEL)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(sentinel_card).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(1),
            "702.165a: another creature gets the counter"
        );
        game.pass_priority()?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::vigilance().id),
                    "702.165a/613.1f: another creature gains vigilance until end of turn"
                );
            })
            .unwrap();
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    !answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::vigilance().id),
                    "702.165a: the granted ability ends at cleanup"
                );
            })
            .unwrap();
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(1),
            "702.165a: the counter stays after cleanup"
        );
        Ok(())
    }

    #[test]
    fn backup_targeting_itself_gives_counters_only() -> TestResult {
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([SIGILED_SENTINEL]).mana_pool(mana![2, W]), P2]);
        let [sentinel_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIGILED_SENTINEL)?;
        game.play([p1.cast(sentinel_card).pass_priority(), p2.pass_priority()])?;
        let [sentinel] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SIGILED_SENTINEL)?;
        game.play([TestPlayerActions::of(p1).targeting(sentinel)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.get::<counters::Counters>(sentinel).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(1),
            "702.165a: the creature itself gets the counter"
        );
        let grants = game.with_query::<&effects::ContinuousEffect, usize>(|granted| {
            granted
                .iter()
                .filter(|effect| {
                    effect.affected == sentinel
                        && matches!(
                            effect.modification,
                            effects::Modification::Characteristic(effects::Layered::GainAbilities(
                                _
                            ))
                        )
                })
                .count()
        });
        assert_eq!(
            grants, 0,
            "702.165a: targeting itself gains no additional abilities"
        );
        Ok(())
    }

    #[test]
    #[ignore = "known bug: a backup granted by a static ability is not in the entering creature's characteristics when its ENTER triggers are checked (r611_3a_static_effects spawns its effect a settle after r603_2_r603_6a checks, settle_pipeline.rs:89-94), so the granted backup never triggers; expected: 702.165a counters only for a granted backup; fix: spawn static effects for newcomers before the trigger check (layers/statics order in settle)"]
    fn granted_backup_gives_counters_only() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TEST_BACKUP_GRANT, GRIZZLY_BEARS])
                .hand([TOPAN_FREEBLADE])
                .mana_pool(mana![1, W]),
            P2,
        ]);
        let [topan_card] = game.player(p1).cards_in(HAND).exactly::<1>(TOPAN_FREEBLADE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(topan_card).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(1),
            "702.165a: a granted backup (no printed text) gives its counters"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let held = answers.characteristics(*bears, false).keywords;
                assert!(
                    !held.iter().any(|keyword| keyword.id == keywords::vigilance().id),
                    "702.165a/702.165c: a granted backup grants no printed ability of its source"
                );
                assert!(
                    !held.iter().any(|keyword| keyword.id == vocabulary::keywords::renown(1).id),
                    "702.165a/702.165c: a granted backup grants no printed ability of its source"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn backup_does_not_grant_an_ability_printed_above_it() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CRAGSMASHER_YETI]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![4, R, R]),
            P2,
        ]);
        let [yeti_card] = game.player(p1).cards_in(HAND).exactly::<1>(CRAGSMASHER_YETI)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(yeti_card).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(2),
            "702.165a: Backup 2 puts two counters on another creature"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let characteristics = answers.characteristics(*bears, false);
                assert!(
                    characteristics
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::trample().id),
                    "702.165a: the target gains trample, printed below backup"
                );
                assert!(
                    characteristics.activated_abilities.is_empty(),
                    "702.165a: mountaincycling, printed above backup, is not granted"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "known bug: Gravity Sphere's lose-flying effect is not in Boon-Bringer Valkyrie's characteristics when its ENTER trigger is checked (r611_3a_static_effects spawns its effect for the newcomer a settle after r603_2_r603_6a checks, settle_pipeline.rs:89-94 — the same gap as granted_backup_gives_counters_only), so backup still grants flying; expected: 702.165a grants only the non-backup abilities of this creature printed below, and the creature no longer has flying; fix: spawn static effects for newcomers before the trigger check (layers/statics order in settle), as proposed for the granted-backup case"]
    fn backup_does_not_grant_an_ability_the_creature_has_lost() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([BOON_BRINGER_VALKYRIE]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![3, W, W]),
            P2.battlefield([GRAVITY_SPHERE]),
        ]);
        let [valkyrie_card] = game.player(p1).cards_in(HAND).exactly::<1>(BOON_BRINGER_VALKYRIE)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(valkyrie_card).pass_priority(), p2.pass_priority()])?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(1),
            "702.165a: another creature gets the counter"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let characteristics = answers.characteristics(*bears, false);
                assert!(
                    !characteristics
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id),
                    "702.165a: Boon-Bringer Valkyrie lost flying to Gravity Sphere, so backup does not grant it"
                );
                assert!(
                    characteristics
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::first_strike().id),
                    "702.165a: the target still gains first strike, printed below backup and not lost"
                );
                assert!(
                    characteristics
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::lifelink().id),
                    "702.165a: the target still gains lifelink, printed below backup and not lost"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn backup_grant_still_happens_when_the_source_leaves_in_response() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([SIGILED_SENTINEL]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![2, W]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [sentinel_card] = game.player(p1).cards_in(HAND).exactly::<1>(SIGILED_SENTINEL)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([p1.cast(sentinel_card).pass_priority(), p2.pass_priority()])?;
        let [sentinel] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(SIGILED_SENTINEL)?;
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority()])?;
        game.play([p2.cast(murder).targeting(sentinel).pass_priority()])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.pass_priority()?;
        assert!(
            game.moved(sentinel).to(GRAVEYARD).of(p1),
            "702.165d setup: the source left in response"
        );
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(1),
            "702.165d: the counter still happens"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::vigilance().id),
                    "702.165d: the granted abilities were fixed as the ability was put on the stack"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn each_backup_of_conclave_sledge_captain_grants_its_triggered_ability() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CONCLAVE_SLEDGE_CAPTAIN]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![5, G]),
            P2,
        ]);
        let [captain_card] =
            game.player(p1).cards_in(HAND).exactly::<1>(CONCLAVE_SLEDGE_CAPTAIN)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(captain_card).pass_priority(), p2.pass_priority()])?;
        let instances: Vec<bevy::prelude::Entity> = game
            .pending_choice()
            .and_then(|choice| match choice {
                actions::Choice::Pick(pick) => {
                    pick.fixed().map(|set| set.iter().copied().collect())
                }
                _ => None,
            })
            .unwrap_or_default();
        assert_eq!(
            instances.len(),
            3,
            "702.165a: each backup triggers separately"
        );
        game.play([p1.order_triggers([instances[0], instances[1], instances[2]])])?;
        for _ in 0..3 {
            game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        }
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(3),
            "702.165a: three backups put three counters on another creature"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let characteristics = answers.characteristics(*bears, false);
                assert!(
                    characteristics
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::trample().id),
                    "702.165a: the target gains trample"
                );
                assert_eq!(
                    characteristics.triggered_abilities.len(),
                    3,
                    "702.165a: the target gains one triggered ability per backup"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn granted_conclave_trigger_puts_counters_for_combat_damage_dealt() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([CONCLAVE_SLEDGE_CAPTAIN]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![5, G]),
            P2,
        ]);
        let [captain_card] =
            game.player(p1).cards_in(HAND).exactly::<1>(CONCLAVE_SLEDGE_CAPTAIN)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([p1.cast(captain_card).pass_priority(), p2.pass_priority()])?;
        let instances: Vec<bevy::prelude::Entity> = game
            .pending_choice()
            .and_then(|choice| match choice {
                actions::Choice::Pick(pick) => {
                    pick.fixed().map(|set| set.iter().copied().collect())
                }
                _ => None,
            })
            .unwrap_or_default();
        assert_eq!(
            instances.len(),
            3,
            "702.165a: each backup triggers separately"
        );
        game.play([p1.order_triggers([instances[0], instances[1], instances[2]])])?;
        for _ in 0..3 {
            game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        }
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.pass_priority()?;
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
            p1.pass_to(turns::Step::CombatDamage),
            p2.pass_to(turns::Step::CombatDamage),
            p1.pass_priority(),
        ])?;
        assert_eq!(
            game.life(p2),
            15,
            "510.2: the 5-power bears deals 5 combat damage"
        );
        let instances: Vec<bevy::prelude::Entity> = game
            .pending_choice()
            .and_then(|choice| match choice {
                actions::Choice::Pick(pick) => {
                    pick.fixed().map(|set| set.iter().copied().collect())
                }
                _ => None,
            })
            .unwrap_or_default();
        assert_eq!(
            instances.len(),
            3,
            "603.3b: P1 orders the three granted triggers"
        );
        game.play([p1.order_triggers([instances[0], instances[1], instances[2]])])?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        game.pass_priority_all()?;
        assert_eq!(
            game.get::<counters::Counters>(bears).map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(18),
            "702.165a: each granted triggered ability fires, putting 5 more counters three times"
        );
        Ok(())
    }

    #[test]
    fn later_timestamp_applies_last() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GIANT_GROWTH, JUMP]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![G, U]),
            P2,
        ]);
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [jump] = game.player(p1).cards_in(HAND).exactly::<1>(JUMP)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(growth).targeting(bears),
            p1.cast(jump).targeting(bears).pass_priority(),
            p2.pass_priority(),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        let timestamps = game.with_query::<&effects::ContinuousEffect, Vec<u64>>(|granted| {
            granted.iter().map(|effect| effect.timestamp).collect()
        });
        assert_eq!(timestamps.len(), 2);
        assert!(timestamps[0] < timestamps[1]);
        assert_eq!(game.pt(bears), Some(crate::pt!(5, 5)));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert!(
                    answers
                        .characteristics(*bears, false)
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::flying().id)
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    fn act_of_treason_takes_control_until_cleanup() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ACT_OF_TREASON]).mana_pool(mana![2, R]),
            P2.battlefield_tapped([GRIZZLY_BEARS]),
        ]);
        let [treason] = game.player(p1).cards_in(HAND).exactly::<1>(ACT_OF_TREASON)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast(treason).targeting(bears).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.priority_player(),
            Some(p1.id),
            "608.2c: the spell's instructions resolve before any step change"
        );
        assert_eq!(
            game.get::<cards::Controller>(bears),
            Some(cards::Controller(p1.id))
        );
        assert_eq!(
            game.get::<cards::EnteredUnder>(bears),
            Some(cards::EnteredUnder(p2.id))
        );
        assert!(!game.is_tapped(bears));
        let untaps = game
            .did_rows::<events::Untap>()
            .iter()
            .filter(|row| {
                row.arg == *events::Untap::PERMANENT
                    && row.value == frogmyr::Value::Entity((*bears).to_bits())
            })
            .count();
        assert_eq!(untaps, 1, "one untap event for the stolen creature");
        game.play([
            p1.pass_to(turns::Step::DeclareAttackers),
            p2.pass_to(turns::Step::DeclareAttackers),
            p1.declare_attackers([bears]),
        ])?;
        assert!(game.is_attacking(bears));
        game.play([p1.end_turn(), p2.end_turn()])?;
        assert_eq!(
            game.get::<cards::Controller>(bears),
            Some(cards::Controller(p2.id))
        );
        Ok(())
    }

    #[test]
    fn living_metal_makes_the_vehicle_a_creature_only_during_its_controllers_turn() -> TestResult {
        let (mut game, [p1, _p2]) =
            MockGame::new([P1.battlefield([OPTIMUS_PRIME_AUTOBOT_LEADER]), P2]);
        let [optimus] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OPTIMUS_PRIME_AUTOBOT_LEADER)?;
        game.pass_priority()?;
        assert!(game.has::<cards::Creature>(optimus));
        assert_eq!(game.pt(optimus), Some(crate::pt!(6, 8)));
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let types = answers.characteristics(*optimus, false).types;
                assert!(types.contains(&cards::CardType::Artifact));
                assert!(types.contains(&cards::CardType::Creature));
            })
            .unwrap();
        let (mut game, [p1, _p2]) = MockGame::builder()
            .turn(2, turns::Step::PrecombatMain)
            .players([P1.battlefield([OPTIMUS_PRIME_AUTOBOT_LEADER]), P2.active()]);
        let [optimus] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OPTIMUS_PRIME_AUTOBOT_LEADER)?;
        game.pass_priority()?;
        assert!(!game.has::<cards::Creature>(optimus));
        assert_eq!(game.pt(optimus), None);
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let types = answers.characteristics(*optimus, false).types;
                assert!(types.contains(&cards::CardType::Artifact));
                assert!(!types.contains(&cards::CardType::Creature));
            })
            .unwrap();
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([OPTIMUS_PRIME_AUTOBOT_LEADER])
                .hand([GIANT_GROWTH, MURDER])
                .mana_pool(mana![G, 1, B, B]),
            P2,
        ]);
        let [optimus] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OPTIMUS_PRIME_AUTOBOT_LEADER)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;
        game.play([
            p1.cast(growth).targeting(optimus).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.pt(optimus),
            Some(crate::pt!(9, 11)),
            "613.1d: Living Metal is a creature on its controller's turn, so Giant Growth can target it"
        );
        assert_eq!(game.priority_player(), Some(p1.id));
        game.play([
            p1.cast(murder).targeting(optimus).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert!(game.moved(optimus).to(GRAVEYARD).of(p1));
        let (mut game, [p1, p2]) =
            MockGame::builder().turn(2, turns::Step::PrecombatMain).players([
                P1.battlefield([OPTIMUS_PRIME_AUTOBOT_LEADER]),
                P2.active().hand([GIANT_GROWTH]).mana_pool(mana![G]),
            ]);
        let [optimus] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(OPTIMUS_PRIME_AUTOBOT_LEADER)?;
        let [growth] = game.player(p2).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        game.tick();
        game.tick();
        assert!(!game.has::<cards::Creature>(optimus));
        assert_eq!(game.priority_player(), Some(p2.id));
        let err = game.play([p2.cast(growth)]).unwrap_err();
        let [growth_back] = game.player(p2).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        assert_eq!(
            err.rejection(),
            Some(&crate::actions::Rejected::NoLegalTargets {
                spell: growth_back.into()
            }),
            "613.1d: off-turn Living Metal is not a creature, so target creature has no legal target"
        );
        Ok(())
    }

    #[test]
    fn awakening_of_vitu_ghazi_makes_the_land_a_legendary_elemental_creature() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST]).hand([AWAKENING_OF_VITU_GHAZI]).mana_pool(mana![3, G, G]),
            P2,
        ]);
        let [awakening] = game.player(p1).cards_in(HAND).exactly::<1>(AWAKENING_OF_VITU_GHAZI)?;
        let [forest] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        game.play([
            p1.cast(awakening).targeting(forest).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        assert_eq!(
            game.pt(forest),
            Some(crate::pt!(9, 9)),
            "205.1b: a legendary 0/0 Elemental creature with nine +1/+1 counters is 9/9"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let characteristics = answers.characteristics(*forest, false);
                assert!(
                    characteristics.supertypes.contains(&cards::Supertype::Legendary),
                    "205.1: the land gains the Legendary supertype"
                );
                assert!(characteristics.types.contains(&cards::CardType::Land));
                assert!(characteristics.types.contains(&cards::CardType::Creature));
                assert!(
                    characteristics.subtypes.contains(vocabulary::prelude::ELEMENTAL),
                    "205.1b: the Elemental creature type replaces any existing creature types"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "needs name-changing effects: the card's \"with haste named Vitu-Ghazi\" is not modelled, so two differently named awakened lands never share a name and the legend rule (704.5j) never asks"]
    fn two_awakened_lands_share_the_name_and_the_legend_rule_applies() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([FOREST, MOUNTAIN])
                .hand([AWAKENING_OF_VITU_GHAZI, AWAKENING_OF_VITU_GHAZI])
                .mana_pool(mana![6, G, G, G, G]),
            P2,
        ]);
        let [awakening_1, awakening_2] =
            game.player(p1).cards_in(HAND).exactly::<2>(AWAKENING_OF_VITU_GHAZI)?;
        let [forest_1] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(FOREST)?;
        let [mountain] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(MOUNTAIN)?;
        game.play([
            p1.cast(awakening_1).targeting(forest_1).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(awakening_2).targeting(mountain).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([p1.keep_legendary(forest_1)])?;
        assert!(game.card(forest_1).is_in(BATTLEFIELD).of(p1));
        assert!(game.moved(mountain).to(GRAVEYARD).of(p1));
        Ok(())
    }

    #[test]
    fn set_power_toughness_applies_before_modifies_whatever_the_timestamps() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([DRYAD_ARBOR])
                .hand([GIANT_GROWTH, COASTAL_DISCOVERY])
                .mana_pool(mana![5, U, G]),
            P2,
        ]);
        let [dryad] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(DRYAD_ARBOR)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [discovery] = game.player(p1).cards_in(HAND).exactly::<1>(COASTAL_DISCOVERY)?;
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    answers.characteristics(*dryad, false).power_toughness,
                    Some(crate::pt!(1, 1))
                );
            })
            .unwrap();
        game.play([
            p1.cast(growth).targeting(dryad).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(game.pt(dryad), Some(crate::pt!(4, 4)));
        game.play([p1.cast(discovery).accept()])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.last_rejection(),
            None,
            "accepting awaken: {:?}",
            game.last_rejection()
        );
        game.play([
            TestPlayerActions::of(p1).targeting(dryad).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<crate::counters::Counters>(dryad)
                .map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(4)
        );
        assert_eq!(
            game.pt(dryad),
            Some(crate::pt!(7, 7)),
            "613.4b/613.4c: base 0/0, then +3/+3 and four counters"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                assert_eq!(
                    answers.characteristics(*dryad, false).power_toughness,
                    Some(crate::pt!(7, 7)),
                    "613.4b/613.4c: the characteristics path agrees with the markers"
                );
            })
            .unwrap();
        Ok(())
    }

    #[test]
    #[ignore = "needs a dependency card: 613.8"]
    fn dependency_overrides_timestamp() {}
}
