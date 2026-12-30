use bevy::prelude::{MessageReader, MessageWriter, Query, With};

use crate::BATTLEFIELD;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::zones;

/// 701.28a To convert a permanent, turn it so that its other face is up. This follows rules
/// 701.27a–f, 712.9–10, and 712.18. Those rules apply to converting a permanent just as they
/// apply to transforming a permanent.
///
/// # See also
///
/// 701.28b Although converting a permanent uses the same physical action as turning a permanent
/// face up or face down, they are different game actions. Abilities that trigger when a permanent
/// is turned face down won’t trigger when that permanent converts, and so on.
///
/// 701.28c If a spell or ability instructs a player to convert a permanent that isn’t represented
/// by a double-faced token or a double-faced card, nothing happens.
///
/// 701.28d If a spell or ability instructs a player to convert a permanent, and the face that
/// permanent would convert into is an instant or sorcery face, nothing happens.
///
/// 701.28e If an activated or triggered ability of a permanent that isn’t a delayed triggered
/// ability of that permanent tries to convert it, the permanent does so only if it hasn’t
/// converted or transformed since the ability was put onto the stack. If a delayed triggered
/// ability of a permanent tries to convert that permanent, the permanent does so only if it
/// hasn’t converted or transformed since that delayed triggered ability was created. In both
/// cases, if the permanent has already transformed or converted, an instruction to do either is
/// ignored.
///
/// 701.28f If a spell or ability states that a permanent can’t transform, that permanent also
/// can’t convert.
///
/// # Notes
///
/// The turn itself is `CardDefinition::turn_over`, shared with transform (701.27a–d, 712.9–10
/// there); this system only turns permanents, so the same entity keeps its counters, damage,
/// attachments, tapped status and effects (712.18, via 701.28a). Converting is not turning face
/// up or face down (701.28b): no `FaceDown` marker is written or removed and no 708 event is
/// announced. 701.28e is J14.5 (with 701.27f); 701.28f needs a “can’t transform” card, which no
/// fixture has yet. No card in the pool converts a permanent whose whole text this job can
/// model (the converting cards are the Transformers, which also need More Than Meets the Eye
/// and living metal), so there is no `MockGame` scenario for convert yet; `turn_over`’s unit
/// tests and the performer test cover the shared turn.
pub fn r701_28a_convert(
    mut converts: MessageReader<Resolve<events::Convert>>,
    mut did_converts: MessageWriter<Did<events::Convert>>,
    mut definitions: Query<&mut cards::CardDefinition>,
    in_zone: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
    phased_out: Query<(), With<cards::PhasedOut>>,
) {
    for convert in converts.read() {
        bevy::log::trace!(
            target: "verdigris::701.28a",
            permanent = ?convert.permanent,
            cause = ?convert.cause,
            "converts"
        );
        if phased_out.get(convert.permanent).is_ok() {
            bevy::log::trace!(
                target: "verdigris::702.26b",
                permanent = ?convert.permanent,
                "phased out: treated as though it does not exist"
            );
            continue;
        }
        let Ok(zone) = in_zone.get(convert.permanent) else {
            continue;
        };
        if !zones.contains(BATTLEFIELD, **zone) {
            continue;
        }
        let Ok(mut definition) = definitions.get_mut(convert.permanent) else {
            continue;
        };
        if definition.turn_over() {
            did_converts.write(Did(**convert));
        }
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
    use magic_vocabulary::terms;

    #[test]
    fn turning_face_down_is_not_converting() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LUDEVICS_TEST_SUBJECT]).hand([CYBER_CONVERSION]).mana_pool(mana![U, U]),
            P2,
        ]);
        let [ludevic] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LUDEVICS_TEST_SUBJECT)?;
        let [conversion] = game.player(p1).cards_in(HAND).exactly::<1>(CYBER_CONVERSION)?;
        game.play([
            p1.cast(conversion).targeting(ludevic).pass_priority(),
            p2.pass_priority(),
        ])?;
        let definition = game.get::<cards::CardDefinition>(ludevic).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Front,
            "701.28b: turning face down does not turn the other face up"
        );
        assert_eq!(
            game.did_rows::<events::Convert>().len(),
            0,
            "701.28b: no conversion happened"
        );
        Ok(())
    }
}
