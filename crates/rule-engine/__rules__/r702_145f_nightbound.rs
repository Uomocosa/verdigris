use bevy::prelude::{Entity, MessageWriter, Query, Res, With};

use crate::Attempt;
use crate::cards;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::turns;
use vocabulary::terms;

/// 702.145f Any time a player controls a permanent that is back face up with nightbound and it’s
/// day, that player transforms that permanent. This happens immediately and isn’t a
/// state-based action.
///
/// # Notes
///
/// WHEN: this system runs in `SettleEvents`, in the settle pass that follows whatever made it
/// day, put a back-face-up permanent with nightbound on the battlefield, gave it nightbound or
/// changed who controls it — the same settle slot as 702.145g. For a permanent that enters,
/// gains nightbound or changes controller, `settle_events` runs to a fixpoint inside the same
/// frame, before the next player action is read; the transform it announces is performed by
/// 701.27a in the same settle pipeline, so all such
/// permanents transform at the same time. It is the one system for both 702.145f here and
/// 702.145e’s “As it becomes day, if this permanent is back face up, transform it”: running at
/// every settle covers the “becomes day” moment and “enters, gains nightbound or changes
/// controller while it is day” with no second system. Nothing is put on the stack and it is not
/// a state-based action. Known timing difference: “becomes day” at the untap step is
/// performed in `StepStarted`, after that frame’s settle, so the transform runs in the next
/// frame’s settle — the first priority window of the new step can still see the back face,
/// where 702.145f says “This happens immediately”; no card in the pool can act on the
/// difference (no live test reaches it). Cost: at every settle this runs only while it is
/// day, and `characteristics` is recomputed only for a permanent whose up face prints
/// nightbound or that a continuous effect or static ability somewhere grants nightbound (the
/// same skip as `controls_a_permanent_with`, which 702.145d/g use while neither), so a game
/// with no nightbound permanent does no recompute here. The transform’s `cause` is
/// nightbound’s own, which is what
/// nightbound’s “can’t transform except due to its nightbound ability” (702.145e, in the
/// keyword file) excepts. Nightbound’s “can’t transform” ban has no live `MockGame` test for
/// the reason given in `r702_145c_daybound`’s `# Notes`; it is asserted in the keyword file’s
/// `test_usage`.
pub fn r702_145f_nightbound(
    mut transforms: MessageWriter<Attempt<events::Transform>>,
    day_night: Res<turns::DayNight>,
    permanents: Query<(Entity, &cards::CardDefinition), With<cards::OnBattlefield>>,
    answers: rules::Rules,
) {
    let day_night = day_night.into_inner();
    if *day_night != turns::DayNight::Day {
        return;
    }
    let keyword = keywords::nightbound().id;
    let grants = |modification: &terms::Modification| {
        let gained = |modification: &terms::Modification| {
            matches!(
                modification,
                terms::Modification::Characteristic(terms::Layered::GainKeyword(granted))
                    if granted.id == keyword
            )
        };
        gained(modification)
            || matches!(modification, terms::Modification::Continuous(inner) if gained(&inner.modification))
    };
    let granted_somewhere = answers.effects.iter().any(|effect| grants(&effect.modification))
        || permanents.iter().any(|(_, definition)| {
            definition.continuous_abilities().any(|ability| grants(&ability.modification))
                || definition
                    .keywords()
                    .flat_map(|candidate| candidate.abilities())
                    .any(|modification| grants(&modification))
        });
    let to_transform: Vec<Entity> = permanents
        .iter()
        .filter(|(entity, definition)| {
            definition.is_double_faced()
                && !definition.is_front_face_up()
                && (granted_somewhere
                    || definition.keywords().any(|candidate| candidate.id == keyword))
                && answers
                    .characteristics(*entity, false)
                    .keywords
                    .iter()
                    .any(|candidate| candidate.id == keyword)
        })
        .map(|(entity, _)| entity)
        .collect();
    bevy::log::trace!(
        target: "verdigris::702.145f",
        granted_somewhere,
        to_transform = ?to_transform,
        "back-face-up permanents with nightbound at day transform"
    );
    for permanent in to_transform {
        transforms.write(Attempt(events::Transform {
            permanent,
            cause: keywords::nightbound::NIGHTBOUND_CAUSE,
        }));
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::HAND;
    use crate::cards;
    use crate::events;
    use crate::pt;
    use crate::testing::*;
    use crate::turns;
    use vocabulary::terms;

    #[test]
    fn a_nightbound_permanent_transforms_back_when_it_becomes_day() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TAVERN_RUFFIAN]),
            P2.hand([ORNITHOPTER, ORNITHOPTER]),
        ]);
        let [tavern] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
        game.pass_priority()?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        game.pass_priority()?;
        assert_eq!(
            game.get::<cards::CardDefinition>(tavern).unwrap().up(),
            terms::Face::Back,
            "702.145c: at night it is Tavern Smasher"
        );
        let [ornithopter_1, ornithopter_2] =
            game.player(p2).cards_in(HAND).exactly::<2>(ORNITHOPTER)?;
        game.play([
            p1.pass_to(turns::Step::PrecombatMain),
            p2.pass_to(turns::Step::PrecombatMain),
            p2.cast(ornithopter_1).pass_priority(),
            p1.pass_priority(),
        ])?;
        game.play([p2.cast(ornithopter_2).pass_priority(), p1.pass_priority()])?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([p1.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Day,
            "502.2: two spells, it becomes day"
        );
        game.pass_priority()?;
        assert_eq!(
            game.get::<cards::CardDefinition>(tavern).unwrap().up(),
            terms::Face::Front,
            "702.145f: it’s day, so the back-face-up nightbound permanent transforms"
        );
        assert_eq!(
            *game.get::<cards::CardDefinition>(tavern).unwrap().name,
            "Tavern Ruffian"
        );
        assert_eq!(game.pt(tavern), Some(pt!(2, 5)), "Tavern Ruffian is 2/5");
        assert_eq!(
            game.did_rows::<events::Transform>()
                .iter()
                .filter(|row| row.arg == *events::Transform::PERMANENT)
                .count(),
            2,
            "702.145c/f: one transform at night and one back at day, never a settle-loop repeat"
        );
        Ok(())
    }
}
