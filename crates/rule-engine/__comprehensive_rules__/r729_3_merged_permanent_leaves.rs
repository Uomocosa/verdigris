use bevy::prelude::{MessageReader, MessageWriter, Query};

use crate::Attempt;
use crate::Resolve;
use crate::cards;
use crate::events;
use crate::rules;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("729.3/components-leave");

/// 729.3. If a merged permanent leaves the battlefield, one permanent leaves the battlefield and
/// each of the individual components are put into the appropriate zone.
///
/// # See also
///
/// 729.3a If a merged permanent is put into its owner’s graveyard or library, that player may
/// arrange the new objects in any order. If it’s put into its owner’s library, that player
/// doesn’t reveal the order.
///
/// 729.3b If a player exiles a merged permanent, that player determines the relative timestamp
/// order of the cards at that time. This is an exception to the procedure described in rule
/// 613.7m.
///
/// 729.3c If an effect can find the new object that a merged permanent becomes as it leaves the
/// battlefield, it finds all of those objects. (See rule 400.7.) If that effect causes actions
/// to be taken upon those objects, the same actions are taken upon each of them.
///
/// 729.3d If multiple replacement effects could be applied to the event of a merged permanent
/// leaving the battlefield or being put into the new zone, applying one of those replacement
/// effects to the object applies it to all components of the object. If the merged permanent is
/// a commander, it may be exempt from this rule; see rules 903.9b–c.
///
/// 729.3e If a replacement effect applies to a “card” being put into a zone without also
/// including tokens, that effect applies to all components of the merged permanent if it’s not a
/// token, including components that are tokens. If the merged permanent is a token but some of
/// its components are cards, the merged permanent and its token components are put into the
/// appropriate zone, and the components that are cards are moved by the replacement effect.
///
/// # Notes
///
/// Each other component is announced as its own `MoveToZone` to the same kind of zone for its
/// owner, so the pipeline's replacements see every component (729.3c, in part). Applying one
/// replacement to the merged permanent does not by itself move the components to the replaced
/// destination beyond the resolved destination read here (729.3d), a replacement that applies
/// to “a card” does not separately reach token components (729.3e), and no choice of order or
/// timestamps is asked (729.3a–b: the order components enter a shared zone is the merged list's
/// order, topmost first). Those differences are recorded, not modelled. A token component moves
/// like a card here and is removed by 704.5d in the next state-based check, as a token put into
/// a graveyard is.
pub fn r729_3_merged_permanent_leaves(
    mut moves: MessageReader<Resolve<events::MoveToZone>>,
    mut components_moves: MessageWriter<Attempt<events::MoveToZone>>,
    merged: Query<&cards::MergedComponents>,
    owners: Query<&cards::Owner>,
    left: Query<&zones::LeftZone>,
    zones: zones::ZoneLookup,
) {
    for event in moves.read() {
        let Some(from) = event.from else {
            continue;
        };
        if !zones.contains(magic_vocabulary::terms::ZoneName::Battlefield, from) {
            continue;
        }
        let Ok(components) = merged.get(event.object) else {
            continue;
        };
        let Ok((_, zone_name, _)) = zones.get(event.to) else {
            continue;
        };
        let zone_name = *zone_name;
        for component in components.iter().copied().filter(|component| *component != event.object) {
            if left.get(component).is_ok() {
                continue;
            }
            let Ok(owner) = owners.get(component) else {
                continue;
            };
            let Some(to) = zones.find(zone_name, Some(**owner)) else {
                bevy::log::trace!(
                    target: "verdigris::729.3",
                    component = ?component,
                    ?zone_name,
                    owner = ?**owner,
                    "merged component has no destination zone for its owner; it does not move"
                );
                continue;
            };
            bevy::log::debug!(
                target: "verdigris::729.3",
                permanent = ?event.object,
                component = ?component,
                to = ?to,
                "one permanent leaves the battlefield and each component is put into the appropriate zone"
            );
            components_moves.write(Attempt(events::MoveToZone {
                exiled_by: None,
                object: component,
                to,
                from: None,
                cause: CAUSE,
                counters: Vec::new(),
                is_entering_tapped: false,
                enters_face: None,
                library_position: None,
                then: None,
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, GRAVEYARD, HAND};
    use magic_vocabulary::terms;

    #[test]
    fn a_merged_permanent_destroyed_puts_each_component_into_its_owners_graveyard() -> TestResult {
        let mutate = terms::CastForm::Mutating(terms::KeywordId("702.140a/mutate"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GEMRAZER, MURDER])
                .battlefield([GRIZZLY_BEARS])
                .mana_pool(mana![1, G, G, 1, B, B]),
            P2,
        ]);
        let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [murder] = game.player(p1).cards_in(HAND).exactly::<1>(MURDER)?;

        game.play([p1.cast_in_form(gemrazer, mutate).targeting(bears)])?;
        let [gemrazer_on_stack] = game.stack().exactly::<1>(GEMRAZER)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.choose([gemrazer_on_stack])])?;
        for _ in 0..40 {
            if game.get::<cards::MergedComponents>(bears).is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.get::<cards::MergedComponents>(bears).is_some(),
            "702.140c: the spell merged with the target creature"
        );

        let [merged] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.mana_pool(p1),
            mana![1, B, B],
            "only the mutate cost was spent"
        );
        game.play([
            p1.cast(murder).targeting(merged).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).count(),
            0,
            "729.3: one permanent leaves the battlefield"
        );
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has(GRIZZLY_BEARS),
            "729.3: each individual component is put into the appropriate zone"
        );
        assert!(
            game.player(p1).cards_in(GRAVEYARD).has(GEMRAZER),
            "729.3: the mutating card is put into its owner's graveyard too"
        );
        Ok(())
    }
}
