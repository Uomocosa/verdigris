use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Entity, MessageReader, MessageWriter, Query, ResMut, With};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::counters;
use crate::events;
use crate::rules;
use crate::stack;

/// 708.8. As a face-down permanent is turned face up, its copiable values revert to its normal
/// copiable values. Any effects that have been applied to the face-down permanent still apply to
/// the face-up permanent. Any abilities relating to the permanent entering the battlefield don’t
/// trigger and don’t have any effect, because the permanent has already entered the battlefield.
///
/// # See also
///
/// 702.37e Any time you have priority, you may turn a face-down permanent you control with a
/// morph ability face up. This is a special action; it doesn’t use the stack (see rule 116). To
/// do this, show all players what the permanent’s morph cost would be if it were face up, pay
/// that cost, then turn the permanent face up. (If the permanent wouldn’t have a morph cost if
/// it were face up, it can’t be turned face up this way.) The morph effect on it ends, and it
/// regains its normal characteristics. Any abilities relating to the permanent entering the
/// battlefield don’t trigger when it’s turned face up and don’t have any effect, because the
/// permanent has already entered the battlefield.
///
/// 708.11. If a face-down permanent would have an “As [this permanent] is turned face up . . .”
/// ability after it’s turned face up, that ability is applied while that permanent is being
/// turned face up, not afterward.
///
/// 613.7f A permanent receives a new timestamp each time it turns face up or face down.
///
/// # Notes
///
/// Turning face up is removing the `FaceDown` status: the layer 1b step
/// (`crates/rule-engine/mtds/characteristics/with_face_down.rs`, 613.2b) then stops applying, so
/// the permanent reads its printed definition again — its normal copiable values — on the same
/// entity, so counters, damage, attachments and continuous effects already applied stay.
///
/// 603.2. Whenever a game event or game state matches a triggered ability’s trigger event, that
/// ability automatically triggers. The ability doesn’t do anything at this point.
///
/// 603.3. Once an ability has triggered, its controller puts it on the stack as an object that’s
/// not a card the next time a player would receive priority. See rule 117, “Timing and Priority.”
/// The ability becomes the topmost object on the stack. It has the text of the ability that
/// created it, and no other characteristics. It remains on the stack until it’s countered, it
/// resolves, a rule causes it to be removed from the stack, or an effect moves it elsewhere.
///
/// 603.10. Normally, objects that exist immediately after an event are checked to see if the
/// event matched any trigger conditions, and continuous effects that exist at that time are used
/// to determine what the trigger conditions are and what the objects involved in the event look
/// like.
///
/// 708.10. If a face-down permanent becomes a copy of another permanent, its copiable values
/// become the copiable values of that permanent, as modified by its face-down status. Its
/// characteristics therefore remain the same: the characteristics listed by the ability or rules
/// that allowed it to be turned face down. However, if it is turned face up, its copiable values
/// become the values it copied from the other permanent. See rule 707.3.
///
/// A face-down permanent becoming a copy has no permanent-copy effect to perform it with today
/// (the same gap `r708_2a_r708_2b_turn_face_down` records), so this system’s “normal copiable
/// values” are the printed ones. 613.7f (“A permanent receives a new timestamp each time it
/// turns face up or face down.”) has no separate timestamp here, as in the turn-face-down rule:
/// 1b is the base the later layers apply on top of. Turning face up triggers (“whenever … is
/// turned face up”, 702.37e’s own words in card text) are J08.5b — this system writes
/// `Did<TurnFaceUp>` for them to read.
///
/// 708.11. If a face-down permanent would have an “As [this permanent] is turned face up . . .”
/// ability after it’s turned face up, that ability is applied while that permanent is being
/// turned face up, not afterward.
///
/// 614.1e Effects that read “As [this permanent] is turned face up . . . ,” are replacement
/// effects.
///
/// 702.37b “As this permanent is turned face up, put a +1/+1 counter on it if its megamorph
/// cost was paid to turn it face up.”
///
/// 122.6. Some spells and abilities refer to counters being put on an object. This refers to
/// putting counters on that object while it’s on the battlefield and also to an object that’s
/// given counters as it enters the battlefield.
///
/// The counters are put on in `turn_face_up` itself, before `FaceDown` is removed and before
/// `Did<TurnFaceUp>` is written, so there is no moment in which the permanent is face up
/// without them and a trigger that looks at the permanent sees them. They arrive with the
/// turn-up event (`TurnFaceUp::counters`, as entering counters arrive with `MoveToZone`) and
/// write no separate `PutCounters` event, as entering counters do not. A non-fixed counter
/// amount resolves to 0 here (the `MoveToZone::modified` note: only a `Fixed` amount is applied
/// when the event is performed), and no card in the pool has one on a turn-up today.
///
/// 614.1e makes “As [this permanent] is turned face up” a replacement effect, but the event
/// pipeline cannot read this permanent's own such replacement while it is face down: its
/// characteristics carry no text (708.2), so `Rules::replacements` does not see it. This system
/// therefore reads the printed definition itself (`turned_up_modifications`, gated for
/// megamorph on the `TurnFaceUp` cause — “if its megamorph cost was paid”, 702.37b — and
/// unconditional for a printed replacement) before removing `FaceDown`. A printed replacement
/// whose `when` is not `Condition::True` is not collected; no pool card has one. Whether the
/// counters count as “put on” for a 122.6 reader (a “whenever counters are put on” trigger)
/// is not modelled: entering counters write no `PutCounters` event either.
///
/// Turning face up is not one of 603.10’s look-back exceptions, so its triggers are checked on
/// the permanent immediately after it is face up: the detector chained after the performer reads
/// `Did<TurnFaceUp>` with the `FaceDown` status already removed, so a “when this creature is
/// turned face up” ability exists on its source again at that point (603.10, 603.2). Putting the
/// trigger on the stack and choosing its targets is the shared 603.3 machinery, at the next
/// priority (603.3, 116.3), not part of the special action.
pub fn r708_8_turn_face_up() -> ScheduleConfigs<ScheduleSystem> {
    Attempt::<events::TurnFaceUp>::resolved_by((turn_face_up, push_turn_face_up_triggers).chain())
}

fn turn_face_up(
    mut turns: MessageReader<Resolve<events::TurnFaceUp>>,
    mut did_turns: MessageWriter<Did<events::TurnFaceUp>>,
    mut commands: Commands,
    face_down: Query<(), With<cards::FaceDown>>,
    definitions: Query<&cards::CardDefinition>,
    mut counted: Query<&mut counters::Counters>,
) {
    for turn in turns.read() {
        if face_down.get(turn.permanent).is_err() {
            bevy::log::trace!(
                target: "verdigris::708.8",
                permanent = ?turn.permanent,
                "not face down: nothing happens"
            );
            continue;
        }
        let mut turned_up = (**turn).clone();
        if let Ok(definition) = definitions.get(turn.permanent) {
            for modification in definition.turned_up_modifications(&turn.cause) {
                match modification {
                    vocabulary::terms::TurnedUpModification::PutCounters(amount) => {
                        turned_up.counters.push(amount);
                    }
                }
            }
        }
        let mut totals: Vec<(vocabulary::terms::CounterId, u32)> = Vec::new();
        for amount in &turned_up.counters {
            let count = match &amount.count {
                vocabulary::terms::Amount::Fixed(count) => *count,
                other => {
                    bevy::log::trace!(
                        target: "verdigris::708.8",
                        permanent = ?turn.permanent,
                        kind = ?amount.kind,
                        amount = ?other,
                        "708.11: a non-fixed counter amount on a turn-up resolves to 0"
                    );
                    0
                }
            };
            if let Some((_, total)) = totals.iter_mut().find(|(kind, _)| *kind == amount.kind) {
                *total = total.saturating_add(count);
            } else {
                totals.push((amount.kind, count));
            }
        }
        if !totals.is_empty() {
            if let Ok(mut held) = counted.get_mut(turn.permanent) {
                for (kind, count) in &totals {
                    held.add(*kind, *count);
                }
            } else {
                let mut held = counters::Counters::default();
                for (kind, count) in &totals {
                    held.add(*kind, *count);
                }
                commands.entity(turn.permanent).insert(held);
            }
        }
        bevy::log::trace!(
            target: "verdigris::708.8",
            permanent = ?turn.permanent,
            cause = ?turn.cause,
            counters = ?turned_up.counters,
            "turned face up: copiable values revert, effects already applied still apply"
        );
        commands.entity(turn.permanent).remove::<cards::FaceDown>();
        did_turns.write(Did(turned_up));
    }
}

fn push_turn_face_up_triggers(
    mut turns: MessageReader<Did<events::TurnFaceUp>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for turn in turns.read() {
        count = count.saturating_add(1);
        queue.push_provided(&**turn, sources.iter(), &answers);
    }
    bevy::log::trace!(
        target: "verdigris::603.2",
        event = "TurnFaceUp",
        count,
        "detector"
    );
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cards;
    use crate::events;
    use crate::mana;
    use crate::testing::*;
    use vocabulary::logic::event::Event;

    #[test]
    fn a_pump_until_end_of_turn_still_applies_after_turning_face_up() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GLACIAL_STALKER, GIANT_GROWTH]).mana_pool(mana![3, G, 4, U]),
            P2,
        ]);
        let [stalker] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_STALKER)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        game.play([
            p1.cast_in_form(stalker, morph).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLACIAL_STALKER)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(2, 2)),
            "708.2a: 2/2 face down"
        );

        game.play([
            p1.cast(growth).targeting(on_battlefield).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.tick();
        game.tick();
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(5, 5)),
            "Giant Growth on the face-down permanent"
        );

        game.assert_legal_actions_agree()?;
        let rejections_before = game.rejection_count();
        game.play([p1.turn_face_up(on_battlefield)])?;
        assert_eq!(
            game.rejection_count(),
            rejections_before,
            "702.37e: accepted"
        );
        assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
        assert_eq!(
            game.mana_pool(p1),
            cards::ManaPool::EMPTY,
            "702.37e: the morph cost was paid"
        );
        game.tick();
        game.tick();
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(7, 8)),
            "708.8: printed 4/5 plus the pump already applied"
        );
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*on_battlefield, false);
            assert_eq!(
                &*permanent.name, "Glacial Stalker",
                "708.8: normal characteristics again"
            );
        })
        .unwrap();
        let turned_up = game
            .did_rows::<events::TurnFaceUp>()
            .iter()
            .filter(|row| {
                row.event == *events::TurnFaceUp::ID && row.arg == *events::TurnFaceUp::PERMANENT
            })
            .count();
        assert_eq!(turned_up, 1, "702.37e: triggers read Did<TurnFaceUp>");
        Ok(())
    }

    #[test]
    fn echo_tracer_trigger_returns_a_target_creature_to_hand_when_turned_face_up() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ECHO_TRACER]).mana_pool(mana![3, 2, U]),
            P2.battlefield([GRIZZLY_BEARS, SOUL_WARDEN]),
        ]);
        let [tracer] = game.player(p1).cards_in(HAND).exactly::<1>(ECHO_TRACER)?;
        let [bears] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        game.play([
            p1.cast_in_form(tracer, morph).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ECHO_TRACER)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );
        for _ in 0..6 {
            if game.stack().count() == 0 {
                break;
            }
            game.pass_priority_all()?;
        }
        game.app.update();
        assert_eq!(game.stack().count(), 0, "the face-down spell resolved");
        let life_before_turn_up = game.life(p2);

        game.play([p1.turn_face_up(on_battlefield)])?;
        assert!(game.last_rejection().is_none(), "702.37e: accepted");
        assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
        assert_eq!(
            game.stack().count(),
            1,
            "603.3: the turned-face-up trigger is on the stack, not resolved by the special action"
        );
        assert!(
            game.player(p2).cards_in(BATTLEFIELD).has(GRIZZLY_BEARS),
            "603.3: the trigger has not resolved yet"
        );
        game.play([TestPlayerActions::of(p1).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.player(p2).cards_in(HAND).has(GRIZZLY_BEARS),
            "Echo Tracer: the target creature is returned to its owner\'s hand"
        );
        assert_eq!(
            game.life(p2),
            life_before_turn_up,
            "708.8: Soul Warden does not trigger on turning face up"
        );
        Ok(())
    }

    #[test]
    fn echo_tracer_trigger_does_not_fire_when_another_permanent_is_turned_face_up() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ECHO_TRACER, GLACIAL_STALKER]).mana_pool(mana![3, 3, 4, U]),
            P2.battlefield([GRIZZLY_BEARS]),
        ]);
        let [echo_tracer] = game.player(p1).cards_in(HAND).exactly::<1>(ECHO_TRACER)?;
        let [glacial_stalker] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_STALKER)?;
        game.play([
            p1.cast_in_form(echo_tracer, morph).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast_in_form(glacial_stalker, morph).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [stalker_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLACIAL_STALKER)?;
        let [tracer_on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ECHO_TRACER)?;
        for _ in 0..6 {
            if game.stack().count() == 0 {
                break;
            }
            game.pass_priority_all()?;
        }
        game.app.update();
        assert_eq!(game.stack().count(), 0, "both face-down spells resolved");

        game.play([p1.turn_face_up(stalker_on_battlefield)])?;
        assert!(game.last_rejection().is_none(), "702.37e: accepted");
        assert!(
            !game.has::<cards::FaceDown>(*stalker_on_battlefield),
            "stalker face up"
        );
        assert!(
            game.has::<cards::FaceDown>(*tracer_on_battlefield),
            "Echo Tracer is still face down"
        );
        game.tick();
        game.tick();
        assert_eq!(
            game.stack().count(),
            0,
            "603.2: Echo Tracer\'s trigger does not fire for another permanent"
        );
        assert!(
            game.target_choice().is_none(),
            "no trigger asks for a target"
        );
        assert!(
            game.player(p2).cards_in(BATTLEFIELD).has(GRIZZLY_BEARS),
            "nothing was returned to hand"
        );
        Ok(())
    }

    #[test]
    fn turning_face_up_is_not_an_entering_of_the_battlefield() -> TestResult {
        let morph =
            vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId("702.37a/morph"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GLACIAL_STALKER]).mana_pool(mana![3, 4, U]),
            P2.battlefield([SOUL_WARDEN]),
        ]);
        let [stalker] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_STALKER)?;
        game.play([
            p1.cast_in_form(stalker, morph).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLACIAL_STALKER)?;
        for _ in 0..6 {
            if game.stack().count() == 0 {
                break;
            }
            game.pass_priority_all()?;
        }
        game.app.update();
        assert_eq!(game.stack().count(), 0, "everything on the stack resolved");
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );
        let life_before = game.life(p2);

        game.play([p1.turn_face_up(on_battlefield)])?;
        assert!(game.last_rejection().is_none(), "702.37e: accepted");
        assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
        assert_eq!(
            game.life(p2),
            life_before,
            "708.8: Soul Warden does not trigger — it has already entered the battlefield"
        );
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(4, 5)),
            "printed P/T face up"
        );
        Ok(())
    }

    #[test]
    fn alley_assailant_cast_face_down_has_ward_and_its_turn_up_trigger_resolves() -> TestResult {
        let disguise = vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId(
            "702.168a/disguise",
        ));
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![3, 4, B, B]), P2]);
        let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
        game.play([p1.cast_in_form(alley, disguise)])?;
        let [on_stack] = game.stack().exactly::<1>(ALLEY_ASSAILANT)?;
        assert!(
            game.has::<cards::FaceDown>(*on_stack),
            "702.168b: face down on the stack"
        );
        game.read_rules(|answers, _legal| {
            let spell = answers.rules.characteristics(*on_stack, false);
            assert!(spell.name.is_empty(), "702.168a: no name on the stack");
            assert_eq!(
                spell.power_toughness,
                Some(crate::pt!(2, 2)),
                "702.168a: 2/2 on the stack"
            );
            assert_eq!(spell.mana_value, 0, "702.168a: no mana cost on the stack");
            assert!(
                spell.keywords.contains(&vocabulary::keywords::ward(vocabulary::cost![2])),
                "702.168a: ward {{2}} on the stack, got {:?}",
                spell.keywords
            );
        })
        .unwrap();
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(2, 2)),
            "708.2a: 2/2 face down"
        );
        assert!(
            !game.is_tapped(*on_battlefield),
            "708.3: \"enters tapped\" is text a face-down permanent does not have"
        );
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*on_battlefield, false);
            assert!(permanent.name.is_empty(), "702.168a: no name face down");
            assert!(
                permanent.subtypes.listed.is_empty(),
                "702.168a: no subtypes face down"
            );
            assert!(
                permanent.keywords.contains(&vocabulary::keywords::ward(vocabulary::cost![2])),
                "702.168a: ward {{2}} on the battlefield, got {:?}",
                permanent.keywords
            );
        })
        .unwrap();

        game.play([p1.turn_face_up(on_battlefield)])?;
        assert!(game.last_rejection().is_none(), "702.168d: accepted");
        assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(3, 3)),
            "printed 3/3 face up"
        );
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*on_battlefield, false);
            assert_eq!(
                &*permanent.name, "Alley Assailant",
                "702.168d: normal characteristics again"
            );
            assert!(
                !permanent.keywords.contains(&vocabulary::keywords::ward(vocabulary::cost![2])),
                "708.2a: the listed ward {{2}} ends when turned face up, got {:?}",
                permanent.keywords
            );
        })
        .unwrap();
        assert_eq!(
            game.stack().count(),
            1,
            "603.3: the turned-face-up trigger is on the stack"
        );
        assert_eq!(game.life(p1), 20, "the trigger has not resolved yet");
        assert_eq!(game.life(p2), 20, "the trigger has not resolved yet");

        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(
            game.life(p2),
            17,
            "702.168d trigger: target opponent loses 3 life"
        );
        assert_eq!(game.life(p1), 23, "702.168d trigger: you gain 3 life");
        Ok(())
    }

    #[test]
    fn alley_assailant_turned_face_up_is_no_longer_warded() -> TestResult {
        let disguise = vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId(
            "702.168a/disguise",
        ));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![3, 4, B, B]),
            P2.hand([LIGHTNING_BOLT]).mana_pool(mana![R]),
        ]);
        let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast_in_form(alley, disguise).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );

        game.play([p1.turn_face_up(on_battlefield)])?;
        assert!(game.last_rejection().is_none(), "702.168d: accepted");
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p1), 23, "the turned-face-up trigger resolved");
        assert_eq!(game.life(p2), 17, "the turned-face-up trigger resolved");

        game.play([p1.pass_priority(), p2.cast(bolt).targeting(on_battlefield)])?;
        assert_eq!(
            game.stack().count(),
            1,
            "702.168a: ward {{2}} is a listed characteristic of the face-down object only, so no ward trigger face up"
        );
        game.play([p2.pass_priority(), p1.pass_priority()])?;
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has(ALLEY_ASSAILANT),
            "the unwarded Bolt resolves and kills the 3/3"
        );
        assert_eq!(
            game.life(p1),
            23,
            "the Bolt targeted the creature, not its controller"
        );
        Ok(())
    }

    #[test]
    fn alley_assailant_turned_face_down_by_an_effect_has_no_ward_but_turns_up_for_its_disguise_cost()
    -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([ALLEY_ASSAILANT]).mana_pool(mana![2, B, 4, B, B]),
            P2.hand([CYBER_CONVERSION]).mana_pool(mana![U, U]),
        ]);
        let [alley] = game.player(p1).cards_in(HAND).exactly::<1>(ALLEY_ASSAILANT)?;
        let [conversion] = game.player(p2).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        game.play([p1.cast(alley).pass_priority(), p2.pass_priority()])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(ALLEY_ASSAILANT)?;
        assert!(
            game.is_tapped(*on_battlefield),
            "face up, Alley Assailant enters tapped"
        );

        game.play([
            p1.pass_priority(),
            p2.cast(conversion).targeting(on_battlefield).pass_priority(),
            p1.pass_priority(),
        ])?;
        for _ in 0..6 {
            if game.stack().count() == 0 {
                break;
            }
            game.pass_priority_all()?;
        }
        game.app.update();
        assert_eq!(game.stack().count(), 0, "Cyber Conversion resolved");
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "turned face down by an effect"
        );
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*on_battlefield, false);
            assert_eq!(
                permanent.power_toughness,
                Some(crate::pt!(2, 2)),
                "708.2a: 2/2"
            );
            assert!(
                permanent.types.contains(&cards::CardType::Artifact),
                "Cyber Conversion lists artifact, got {:?}",
                permanent.types
            );
            assert_eq!(
                permanent.subtypes.listed,
                vec![vocabulary::CYBERMAN],
                "Cyber Conversion lists Cyberman"
            );
            assert!(
                permanent.keywords.is_empty(),
                "702.168d: an effect turning it face down lists no ward {{2}}, got {:?}",
                permanent.keywords
            );
        })
        .unwrap();

        game.play([p1.turn_face_up(on_battlefield)])?;
        assert!(
            game.last_rejection().is_none(),
            "702.168d: face up for its disguise cost even though an effect turned it face down"
        );
        assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(3, 3)),
            "printed 3/3 face up"
        );
        assert!(
            game.is_tapped(*on_battlefield),
            "turning face up does not untap: it entered tapped and has not untapped since"
        );
        assert_eq!(
            game.stack().count(),
            1,
            "603.3: the turned-face-up trigger is on the stack"
        );
        game.play([TestPlayerActions::of(p1).targeting(p2)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert_eq!(game.life(p2), 17, "target opponent loses 3 life");
        assert_eq!(game.life(p1), 23, "you gain 3 life");
        Ok(())
    }

    #[test]
    fn ainok_survivalist_turned_face_up_for_its_megamorph_cost_has_a_counter_before_its_trigger_resolves()
    -> TestResult {
        let megamorph = vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId(
            "702.37b/megamorph",
        ));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([AINOK_SURVIVALIST]).mana_pool(mana![3, 1, G]),
            P2.battlefield([RULE_OF_LAW]),
        ]);
        let [ainok] = game.player(p1).cards_in(HAND).exactly::<1>(AINOK_SURVIVALIST)?;
        let [rule_of_law] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;
        game.play([
            p1.cast_in_form(ainok, megamorph).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(AINOK_SURVIVALIST)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(2, 2)),
            "702.37b: 2/2 face down"
        );

        game.play([p1.turn_face_up(on_battlefield)])?;
        assert!(
            game.last_rejection().is_none(),
            "702.37b: accepted for its megamorph cost"
        );
        assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
        assert_eq!(
            game.get::<crate::counters::Counters>(on_battlefield)
                .map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(1),
            "702.37b: one +1/+1 counter the moment it is face up, before its trigger resolves"
        );
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(3, 2)),
            "702.37b: printed 2/1 plus the megamorph counter"
        );
        assert_eq!(
            game.stack().count(),
            1,
            "603.3: the turned-face-up trigger is on the stack"
        );
        assert!(
            game.player(p2).cards_in(BATTLEFIELD).has(RULE_OF_LAW),
            "the trigger has not resolved yet"
        );

        game.play([TestPlayerActions::of(p1).targeting(rule_of_law)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            game.player(p2).cards_in(GRAVEYARD).has(RULE_OF_LAW),
            "Ainok Survivalist: when this creature is turned face up, destroy target artifact or enchantment an opponent controls"
        );
        Ok(())
    }

    #[test]
    fn bubble_smuggler_turned_face_up_puts_four_plus_one_plus_one_counters_on_it() -> TestResult {
        let disguise = vocabulary::terms::CastForm::FaceDown(vocabulary::terms::KeywordId(
            "702.168a/disguise",
        ));
        let (mut game, [p1, p2]) =
            MockGame::new([P1.hand([BUBBLE_SMUGGLER]).mana_pool(mana![3, 5, U]), P2]);
        let [smuggler] = game.player(p1).cards_in(HAND).exactly::<1>(BUBBLE_SMUGGLER)?;
        game.play([
            p1.cast_in_form(smuggler, disguise).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [on_battlefield] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(BUBBLE_SMUGGLER)?;
        assert!(
            game.has::<cards::FaceDown>(*on_battlefield),
            "cast face down"
        );

        game.play([p1.turn_face_up(on_battlefield)])?;
        assert!(game.last_rejection().is_none(), "702.168d: accepted");
        assert!(!game.has::<cards::FaceDown>(*on_battlefield), "face up");
        assert_eq!(
            game.get::<crate::counters::Counters>(on_battlefield)
                .map(|held| held.get(crate::PLUS_ONE_PLUS_ONE)),
            Some(4),
            "708.11: As this creature is turned face up, put four +1/+1 counters on it"
        );
        assert_eq!(
            game.pt(on_battlefield),
            Some(crate::pt!(6, 5)),
            "printed 2/1 plus four +1/+1 counters"
        );
        Ok(())
    }
}
