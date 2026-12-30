use std::collections::BTreeSet;

use bevy::ecs::schedule::{IntoScheduleConfigs, ScheduleConfigs};
use bevy::ecs::system::ScheduleSystem;
use bevy::prelude::{Commands, Has, MessageReader, MessageWriter, Query, With, Without};

use crate::Attempt;
use crate::Did;
use crate::Resolve;
use crate::actions;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;
use crate::zones;

const CAUSE: rules::EventId = rules::EventId("608.3a/permanent-enters");
const TOP_OR_BOTTOM: actions::ChoiceId = actions::ChoiceId("702.140c/top-or-bottom");

/// 729.2. To merge an object with a permanent, place that object on top of or under that
/// permanent. That permanent becomes a merged permanent represented by the card or copy that
/// represented that object in addition to any other components that were representing it.
///
/// # See also
///
/// 729.2e If a merged permanent contains face-up and face-down components, the permanent’s
/// status is determined by its topmost component. If a face-down permanent becomes a face-up
/// permanent as a result of an object merging with it, other effects don’t count it as being
/// turned face up.
///
/// 729.2f If a merged permanent is turned face down, each face-up component that represents it
/// is turned face down. If a face-down merged permanent is turned face up, each face-down
/// component that represents it is turned face up.
///
/// 702.140c As a mutating creature spell resolves, if its target is legal, it doesn’t enter the
/// battlefield. Rather, it merges with the target creature and becomes one object represented by
/// more than one card or token (see rule 729, “Merging with Permanents”). The spell’s controller
/// chooses whether the spell is put on top of the creature or on the bottom. The resulting
/// permanent is a mutated permanent.
///
/// # Notes
///
/// The permanent keeps its entity: it is the same object it was before (729.2c), so its
/// counters, continuous effects and summoning sickness stay on it, and it isn’t considered to
/// have just entered the battlefield (729.2b). The merging object’s entity leaves the stack and
/// has no zone while it is a component; `cards::MergedComponents` on the permanent lists every
/// component entity, topmost first. The choice is answered by picking the component that ends
/// on top.
///
/// 729.2a’s copiable-effect timestamp (“the time the objects merged”) is not stamped: no effect
/// copies a merged permanent today, and copying reads the merged characteristics directly.
///
/// Difference: 729.2d (a token topmost component) is modelled by moving the `Token` marker to
/// match the topmost component at merge time, and 729.2e’s status is modelled the same way: the
/// permanent’s `FaceDown` becomes the topmost component’s, without counting as being turned
/// face up. Not modelled: 729.2f (turning a merged permanent face down or up flips each
/// component — the turn-face-up/down systems touch only the permanent), 729.2g (a face-down
/// merged permanent containing an instant or sorcery can’t be turned face up), a flip component
/// (729.2h) and double-faced components (729.2i–j); no such mutate target or mutating spell is
/// in the pool.
pub fn r729_2_merge() -> ScheduleConfigs<ScheduleSystem> {
    (
        Attempt::<events::Merge>::resolved_by(ask_top_or_bottom),
        perform_merge,
    )
        .chain()
}

fn ask_top_or_bottom(
    mut merges: MessageReader<Resolve<events::Merge>>,
    mut asks: MessageWriter<actions::Ask>,
    controllers: Query<&cards::Controller>,
) {
    for merge in merges.read() {
        let Ok(controller) = controllers.get(merge.object) else {
            bevy::log::trace!(
                target: "verdigris::702.140c",
                object = ?merge.object,
                permanent = ?merge.permanent,
                "merge announced without a controller for the merging object; no top-or-bottom choice"
            );
            continue;
        };
        bevy::log::debug!(
            target: "verdigris::702.140c",
            ?merge,
            controller = ?**controller,
            "the spell's controller chooses whether the spell is put on top of the creature or on the bottom"
        );
        asks.write(actions::Ask(actions::Choice::Pick(actions::PickChoice {
            id: TOP_OR_BOTTOM,
            player: **controller,
            source: Some(merge.object),
            among: actions::Candidates::Fixed(BTreeSet::from([merge.permanent, merge.object])),
            count: actions::Count::exactly(1),
            ordered: false,
        })));
    }
}

fn perform_merge(
    mut answers: MessageReader<actions::Answered>,
    mut did_merges: MessageWriter<Did<events::Merge>>,
    mut commands: Commands,
    permanents: Query<
        (Option<&cards::MergedComponents>, Has<cards::Token>),
        With<cards::OnBattlefield>,
    >,
    merging: Query<Has<cards::Token>, Without<cards::OnBattlefield>>,
    face_down_components: Query<&cards::FaceDown>,
) {
    for answered in answers.read() {
        let actions::Choice::Pick(choice) = &answered.choice else {
            continue;
        };
        if choice.id != TOP_OR_BOTTOM {
            continue;
        }
        let actions::Action::Choose(chosen) = &answered.answer else {
            continue;
        };
        let Some(object) = choice.source else {
            continue;
        };
        let Some(on_top) = chosen.first().copied() else {
            continue;
        };
        let Some(candidates) = choice.fixed() else {
            continue;
        };
        let Some(permanent) = candidates.iter().copied().find(|candidate| *candidate != object)
        else {
            continue;
        };
        let Ok((existing, _)) = permanents.get(permanent) else {
            bevy::log::trace!(
                target: "verdigris::729.2",
                ?permanent,
                ?object,
                "merge target is no longer on the battlefield; the spell does not merge"
            );
            continue;
        };
        let object_is_token = merging.get(object).unwrap_or(false);
        let mut components = existing.map_or_else(|| vec![permanent], |held| (**held).clone());
        if components.contains(&object) {
            continue;
        }
        if on_top == object {
            components.insert(0, object);
        } else {
            components.push(object);
        }
        let topmost_is_token = if components.first() == Some(&object) {
            object_is_token
        } else {
            permanents.get(permanent).is_ok_and(|(_, is_token)| is_token)
        };
        bevy::log::debug!(
            target: "verdigris::729.2",
            ?permanent,
            ?object,
            on_top = ?on_top,
            components = ?components,
            topmost_is_token,
            "merge performed"
        );
        let topmost_component = components.first().copied().unwrap_or(permanent);
        commands.entity(permanent).insert(cards::MergedComponents(components));
        if let Ok(listed) = face_down_components.get(topmost_component) {
            let listed = listed.clone();
            commands.entity(permanent).insert(listed);
        } else {
            commands.entity(permanent).remove::<cards::FaceDown>();
        }
        if topmost_is_token {
            commands.entity(permanent).insert(cards::Token);
        } else {
            commands.entity(permanent).remove::<cards::Token>();
        }
        commands
            .entity(object)
            .remove::<zones::InZone>()
            .remove::<stack::CastingStage>()
            .remove::<stack::UnpaidCost>();
        did_merges.write(Did(events::Merge {
            permanent,
            object,
            cause: CAUSE,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::cards;
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};
    use magic_vocabulary::terms;

    #[test]
    fn gemrazer_merged_under_the_target_gives_it_the_bears_characteristics_and_all_abilities()
    -> TestResult {
        let mutate = terms::CastForm::Mutating(terms::KeywordId("702.140a/mutate"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GEMRAZER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
            P2,
        ]);
        let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;

        game.play([p1.cast_in_form(gemrazer, mutate).targeting(bears)])?;
        let [gemrazer_on_stack] = game.stack().exactly::<1>(GEMRAZER)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.choose([bears])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).count(),
            1,
            "729.2: one merged permanent represented by more than one card"
        );
        let [merged] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        assert_eq!(
            game.pt(merged),
            Some(crate::pt!(2, 2)),
            "729.2a: only the characteristics of its topmost component"
        );
        let components = game.get::<cards::MergedComponents>(merged).unwrap();
        assert_eq!(
            components.len(),
            2,
            "729.2: represented by the card that represented the object in addition to any other components"
        );
        assert_eq!(
            components[0], *bears,
            "702.140c: the spell was put on the bottom, under the creature"
        );
        assert_eq!(components[1], *gemrazer_on_stack);
        game.read_rules(|answers, _legal| {
            let permanent = answers.rules.characteristics(*merged, false);
            assert_eq!(
                &*permanent.name, "Grizzly Bears",
                "729.2a: the topmost component's name"
            );
            assert!(
                permanent.keywords.contains(&magic_vocabulary::keywords::reach()),
                "702.140e: all abilities of each card that represents it (reach)"
            );
            assert!(
                permanent.keywords.contains(&magic_vocabulary::keywords::trample()),
                "702.140e: all abilities of each card that represents it (trample)"
            );
        })
        .unwrap();
        Ok(())
    }

    #[test]
    fn gemrazer_merged_on_top_of_a_face_down_creature_is_face_up() -> TestResult {
        let morph = terms::CastForm::FaceDown(terms::KeywordId("702.37a/morph"));
        let mutate = terms::CastForm::Mutating(terms::KeywordId("702.140a/mutate"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GLACIAL_STALKER, GEMRAZER]).mana_pool(mana![3, 1, G, G]),
            P2,
        ]);
        let [stalker] = game.player(p1).cards_in(HAND).exactly::<1>(GLACIAL_STALKER)?;
        let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;

        game.play([
            p1.cast_in_form(stalker, morph).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [face_down] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLACIAL_STALKER)?;
        assert!(
            game.has::<cards::FaceDown>(face_down),
            "cast face down (708.2)"
        );

        game.play([p1.cast_in_form(gemrazer, mutate).targeting(face_down)])?;
        let [gemrazer_on_stack] = game.stack().exactly::<1>(GEMRAZER)?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.choose([gemrazer_on_stack])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;

        let [merged] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GLACIAL_STALKER)?;
        assert_eq!(
            game.pt(merged),
            Some(crate::pt!(4, 4)),
            "729.2e: the permanent's status is determined by its topmost component"
        );
        Ok(())
    }
}
