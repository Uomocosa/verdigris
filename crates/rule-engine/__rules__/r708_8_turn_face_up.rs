use bevy::prelude::{Commands, MessageReader, MessageWriter, Query, With};

use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;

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
/// 1b is the base the later layers apply on top of. 708.11 (“As [this permanent] is turned face
/// up” abilities, applied while being turned face up) is the megamorph job (J08.8); turning
/// face up triggers (“whenever … is turned face up”, 702.37e’s own words in card text) are
/// J08.5b — this system writes `Did<TurnFaceUp>` for them to read.
pub fn r708_8_turn_face_up(
    mut turns: MessageReader<Resolve<events::TurnFaceUp>>,
    mut did_turns: MessageWriter<Did<events::TurnFaceUp>>,
    mut commands: Commands,
    face_down: Query<(), With<cards::FaceDown>>,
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
        bevy::log::trace!(
            target: "verdigris::708.8",
            permanent = ?turn.permanent,
            cause = ?turn.cause,
            "turned face up: copiable values revert, effects already applied still apply"
        );
        commands.entity(turn.permanent).remove::<cards::FaceDown>();
        did_turns.write(Did(**turn));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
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
}
