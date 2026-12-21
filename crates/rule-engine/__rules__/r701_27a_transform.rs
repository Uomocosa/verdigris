use bevy::prelude::{MessageReader, MessageWriter, Query, With};

use crate::BATTLEFIELD;
use crate::Did;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::zones;

/// 701.27a To transform a permanent, turn it over so that its other face is up. Only permanents
/// represented by double-faced tokens and double-faced cards can transform. (See rule 712,
/// “Double-Faced Cards.”)
///
/// # See also
///
/// 701.27b Although transforming a permanent uses the same physical action as turning a permanent
/// face up or face down, they are different game actions. Abilities that trigger when a permanent
/// is turned face down won’t trigger when that permanent transforms, and so on.
///
/// 701.27c If a spell or ability instructs a player to transform a permanent that isn’t represented
/// by a double-faced token or a double-faced card, nothing happens.
///
/// 701.27d If a spell or ability instructs a player to transform a permanent, and the face that
/// permanent would transform into is an instant or sorcery face nothing happens.
///
/// 712.4c Unlike other double-faced cards, meld cards cannot be transformed or converted. Any
/// instructions to do so are ignored.
///
/// 712.9. Only permanents represented by double-faced tokens and double-faced cards that are not
/// meld cards can transform or convert. (See rule 701.27, “Transform,” and rule 701.28, “Convert.”)
/// If a spell or ability instructs a player to transform or convert any permanent that isn’t
/// represented by a double-faced token or a double-faced card, nothing happens.
///
/// 712.10. If a spell or ability instructs a player to transform or convert a permanent, and the
/// face that permanent would transform or convert into is an instant or sorcery card face, or is
/// a double-faced token that was created with an instant or sorcery face, nothing happens.
///
/// 712.18. When a double-faced permanent transforms or converts, it doesn’t become a new object.
/// Any effects that applied to that permanent will continue to apply to it.
///
/// # Notes
///
/// The turn itself is `CardDefinition::turn_over` (701.27c/d, 712.4c, 712.9, 712.10 there); this
/// system only turns permanents (701.27a), so the same entity keeps its counters, damage,
/// attachments, tapped status and effects (712.18), and the layer pass re-reads the up face
/// (712.8d/e). Turning over is not turning face up or face down (701.27b): no `FaceDown`
/// marker is written or removed and no 708 event is announced.
/// 701.27e (“transforms into” triggers, 701.27g “transformed permanent”) is J14.4b; 701.27f
/// (once per ability on the stack) is J14.5. 712.8a (front face outside the battlefield and
/// stack) is done in `zones::move_object` (quoted in `r400_6_move_to_zone`), and 712.13 (a
/// resolving spell keeps its stack face) in `enter_battlefield`; casting with a back face
/// (712.11a) and entering transformed (712.14a) are J14.6/J14.7a/J20. The mana value of a
/// back face (712.8e: front face’s cost) is J14.7b.
/// 712.15a (a face-down permanent can’t transform) and 712.16 are J14.8. 712.20 (“As [this
/// permanent] transforms …” applies while transforming) has no model yet.
pub fn r701_27a_transform(
    mut transforms: MessageReader<Resolve<events::Transform>>,
    mut did_transforms: MessageWriter<Did<events::Transform>>,
    mut definitions: Query<&mut cards::CardDefinition>,
    in_zone: Query<&zones::InZone>,
    zones: zones::ZoneLookup,
    phased_out: Query<(), With<cards::PhasedOut>>,
) {
    for transform in transforms.read() {
        bevy::log::trace!(
            target: "verdigris::701.27a",
            permanent = ?transform.permanent,
            cause = ?transform.cause,
            "transforms"
        );
        if phased_out.get(transform.permanent).is_ok() {
            bevy::log::trace!(
                target: "verdigris::702.26b",
                permanent = ?transform.permanent,
                "phased out: treated as though it does not exist"
            );
            continue;
        }
        let Ok(zone) = in_zone.get(transform.permanent) else {
            continue;
        };
        if !zones.contains(BATTLEFIELD, **zone) {
            continue;
        }
        let Ok(mut definition) = definitions.get_mut(transform.permanent) else {
            continue;
        };
        if definition.turn_over() {
            did_transforms.write(Did(**transform));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cards;
    use crate::counters;
    use crate::events;
    use crate::keywords;
    use crate::mana;
    use crate::rules;
    use crate::testing::*;
    use crate::zones;
    use bevy::ecs::system::RunSystemOnce;
    use vocabulary::HATCHLING;
    use vocabulary::terms;

    #[test]
    fn fifth_hatchling_counter_transforms_ludevic_in_place() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LUDEVICS_TEST_SUBJECT]).mana_pool(mana![1, 1, 1, 1, 1, U, U, U, U, U]),
            P2,
        ]);
        let [ludevic] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LUDEVICS_TEST_SUBJECT)?;
        for _ in 0..4 {
            game.play([
                p1.activate_ability(ludevic.activated_ability()),
                p1.pass_priority(),
                p2.pass_priority(),
            ])?;
        }
        assert_eq!(
            game.get::<counters::Counters>(ludevic).map(|held| held.get(HATCHLING)),
            Some(4),
            "four activations: four hatchling counters"
        );
        assert_eq!(
            game.get::<cards::CardDefinition>(ludevic).unwrap().up(),
            terms::Face::Front,
            "four counters: not yet five or more"
        );
        game.play([
            p1.activate_ability(ludevic.activated_ability()),
            p1.pass_priority(),
            p2.pass_priority(),
        ])?;
        let definition = game.get::<cards::CardDefinition>(ludevic).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Back,
            "701.27a: the other face is up"
        );
        assert_eq!(
            *definition.name, "Ludevic's Abomination",
            "712.8e: only the back face"
        );
        assert_eq!(
            game.pt(ludevic),
            Some(crate::pt!(13, 13)),
            "712.8e back-face P/T"
        );
        assert_eq!(
            game.get::<counters::Counters>(ludevic).map(|held| held.get(HATCHLING)),
            Some(0),
            "front face: “remove all of them”"
        );
        game.app
            .world_mut()
            .run_system_once(move |answers: rules::Rules| {
                let characteristics = answers.characteristics(*ludevic, false);
                assert!(
                    characteristics
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::trample().id),
                    "back face: trample"
                );
                assert!(
                    !characteristics
                        .keywords
                        .iter()
                        .any(|keyword| keyword.id == keywords::defender().id),
                    "front face gone: no defender"
                );
            })
            .unwrap();
        assert_eq!(
            game.did_rows::<events::Transform>()
                .iter()
                .filter(|row| row.arg == *events::Transform::PERMANENT)
                .count(),
            1,
            "701.27a: one transform"
        );
        assert_eq!(
            game.did_rows::<events::TurnFaceDown>().len(),
            0,
            "701.27b: transforming is not turning face down"
        );
        assert_eq!(
            game.did_rows::<events::TurnFaceUp>().len(),
            0,
            "701.27b: transforming is not turning face up"
        );
        Ok(())
    }

    #[test]
    fn transformed_ludevic_bounces_and_recasts_as_its_front_face() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LUDEVICS_TEST_SUBJECT])
                .hand([UNSUMMON])
                .mana_pool(mana![1, 1, 1, 1, 1, U, U, U, U, U, 1, U, U]),
            P2,
        ]);
        let [ludevic] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LUDEVICS_TEST_SUBJECT)?;
        let [unsummon] = game.player(p1).cards_in(HAND).exactly::<1>(UNSUMMON)?;
        for _ in 0..5 {
            game.play([
                p1.activate_ability(ludevic.activated_ability()),
                p1.pass_priority(),
                p2.pass_priority(),
            ])?;
        }
        assert_eq!(
            game.get::<cards::CardDefinition>(ludevic).unwrap().up(),
            terms::Face::Back,
            "transformed before it bounces"
        );
        game.play([
            p1.cast(unsummon).targeting(ludevic).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [bounced] = game.player(p1).cards_in(HAND).exactly::<1>(LUDEVICS_TEST_SUBJECT)?;
        let in_hand = game.get::<cards::CardDefinition>(bounced).unwrap();
        assert_eq!(
            in_hand.up(),
            terms::Face::Front,
            "712.8a: only the front face in hand"
        );
        assert_eq!(
            *in_hand.name, "Ludevic's Test Subject",
            "712.8a: front face"
        );
        assert_eq!(
            in_hand.power_toughness,
            Some(crate::pt!(0, 3)),
            "712.8a: front 0/3"
        );
        game.play([p1.cast(bounced).pass_priority(), p2.pass_priority()])?;
        let [recast] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LUDEVICS_TEST_SUBJECT)?;
        let entered = game.get::<cards::CardDefinition>(recast).unwrap();
        assert_eq!(
            entered.up(),
            terms::Face::Front,
            "712.14: front face up by default"
        );
        assert_eq!(*entered.name, "Ludevic's Test Subject");
        assert_eq!(
            game.pt(recast),
            Some(crate::pt!(0, 3)),
            "712.8d: front face 0/3"
        );
        Ok(())
    }

    #[test]
    fn transformed_ludevic_dies_as_its_front_face_in_the_graveyard() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LUDEVICS_TEST_SUBJECT]).mana_pool(mana![1, 1, 1, 1, 1, U, U, U, U, U]),
            P2.hand([MURDER]).mana_pool(mana![1, B, B]),
        ]);
        let [ludevic] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LUDEVICS_TEST_SUBJECT)?;
        let [murder] = game.player(p2).cards_in(HAND).exactly::<1>(MURDER)?;
        for _ in 0..5 {
            game.play([
                p1.activate_ability(ludevic.activated_ability()),
                p1.pass_priority(),
                p2.pass_priority(),
            ])?;
        }
        assert_eq!(
            game.get::<cards::CardDefinition>(ludevic).unwrap().up(),
            terms::Face::Back,
            "transformed before it dies"
        );
        game.play([
            p1.pass_priority(),
            p2.cast(murder).targeting(ludevic).pass_priority(),
            p1.pass_priority(),
        ])?;
        let [buried] = game.player(p1).cards_in(GRAVEYARD).exactly::<1>(LUDEVICS_TEST_SUBJECT)?;
        let in_graveyard = game.get::<cards::CardDefinition>(buried).unwrap();
        assert_eq!(
            in_graveyard.up(),
            terms::Face::Front,
            "712.8a: in the graveyard only the front face"
        );
        assert_eq!(
            *in_graveyard.name, "Ludevic's Test Subject",
            "712.8a: front face"
        );
        let last_known = game.get::<zones::LastKnown>(ludevic).unwrap();
        assert_eq!(
            *last_known.characteristics.name, "Ludevic's Abomination",
            "603.10a/608.2h: last known information keeps the back face"
        );
        assert_eq!(
            last_known.characteristics.power_toughness,
            Some(crate::pt!(13, 13)),
            "603.10a: last known 13/13"
        );
        Ok(())
    }

    #[test]
    fn transforming_keeps_damage_an_enchantment_and_a_pump() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([LUDEVICS_TEST_SUBJECT])
                .hand([HOLY_STRENGTH, GIANT_GROWTH, LIGHTNING_BOLT])
                .mana_pool(mana![1, 1, 1, 1, 1, U, U, U, U, U, W, G, R]),
            P2,
        ]);
        let [ludevic] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(LUDEVICS_TEST_SUBJECT)?;
        let [strength] = game.player(p1).cards_in(HAND).exactly::<1>(HOLY_STRENGTH)?;
        let [growth] = game.player(p1).cards_in(HAND).exactly::<1>(GIANT_GROWTH)?;
        let [bolt] = game.player(p1).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([
            p1.cast(strength).targeting(ludevic).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(bolt).targeting(ludevic).pass_priority(),
            p2.pass_priority(),
        ])?;
        game.play([
            p1.cast(growth).targeting(ludevic).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert_eq!(game.damage(ludevic), 3, "damage marked on the front face");
        for _ in 0..5 {
            game.play([
                p1.activate_ability(ludevic.activated_ability()),
                p1.pass_priority(),
                p2.pass_priority(),
            ])?;
        }
        let definition = game.get::<cards::CardDefinition>(ludevic).unwrap();
        assert_eq!(
            definition.up(),
            terms::Face::Back,
            "712.18: same object, other face"
        );
        assert_eq!(
            game.pt(ludevic),
            Some(crate::pt!(17, 18)),
            "712.18: 13/13 + Holy Strength +1/+2 + Giant Growth +3/+3 all still apply"
        );
        assert_eq!(game.damage(ludevic), 3, "712.18: damage stays marked");
        let [aura] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(HOLY_STRENGTH)?;
        assert_eq!(
            game.get::<cards::Enchanting>(aura),
            Some(cards::Enchanting(*ludevic)),
            "712.18: still enchanted"
        );
        Ok(())
    }
}
