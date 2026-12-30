use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, Res, With};

use crate::Attempt;
use crate::Did;
use crate::cards;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::turns;
use magic_vocabulary::terms;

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
/// permanents transform at the same time. The 702.145e sentence lives in the keyword file
/// now: “As it becomes day …” is a `Change::Hook` on `BecomesDay` held by the permanent,
/// performed by `hooks_on_did` in `StepStarted` when `BecomesDay` happens (once, however
/// often the becoming was announced and resolved), so a card that changes the becoming
/// changes the transform too. This system covers only 702.145f’s
/// “any time” cases (enters, gains nightbound or changes controller while it is day) and
/// stands down for the one settle pass right after a `BecomesDay` `Did`, where the hook has
/// already announced the same transforms — otherwise 701.27a would turn each permanent
/// over twice in that settle. Nothing is put on the stack and it is not a state-based
/// action. The hook announces the transform in `StepStarted`; `settle_events`
/// then runs in that same frame, after the two `hooks_on_did` systems and before
/// 502.3 untap, only when it became day or night (`Did<BecomesDay>`/`Did<BecomesNight>`,
/// `add_step_started_systems.rs`), so 701.27a performs the transform as it becomes day
/// (702.145e/f), in the settle right after the becoming where this system stands down;
/// each permanent transforms exactly once. Cost: at every settle this runs only while it is
/// day, and `characteristics` is recomputed only for a permanent whose up face prints
/// nightbound or that a continuous effect or static ability somewhere grants nightbound (the
/// same skip as `controls_a_permanent_with`, which 702.145d/g use while neither), so a game
/// with no nightbound permanent does no recompute here. The transform’s `cause` is
/// nightbound’s own, which is what
/// nightbound’s “can’t transform except due to its nightbound ability” (702.145e, in the
/// keyword file) excepts; the keyword hook’s transform carries that same `cause`
/// (`.due_to(..)` in the keyword file), so the ban excepts only it. Nightbound’s “can’t transform”
/// ban has no live `MockGame` test for the reason given in `r702_145c_daybound`’s `# Notes`; it is
/// asserted in the keyword file’s `test_usage`.
pub fn r702_145f_nightbound(
    mut transforms: MessageWriter<Attempt<events::Transform>>,
    mut became_day: MessageReader<Did<events::BecomesDay>>,
    day_night: Res<turns::DayNight>,
    permanents: Query<(Entity, &cards::CardDefinition), With<cards::OnBattlefield>>,
    answers: rules::Rules,
) {
    let became_day = became_day.read().count();
    let day_night = day_night.into_inner();
    if *day_night != turns::DayNight::Day {
        return;
    }
    if became_day > 0 {
        bevy::log::trace!(
            target: "verdigris::702.145f",
            became_day,
            "702.145e’s becomes-day hook already announced the transforms; standing down"
        );
        return;
    }
    let keyword = keywords::NIGHTBOUND;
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
    use magic_vocabulary::terms;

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
        assert_eq!(
            game.did_rows::<events::Transform>()
                .iter()
                .filter(|row| row.arg == *events::Transform::CAUSE)
                .map(|row| row.value)
                .collect::<Vec<_>>(),
            vec![
                frogmyr::Value::Sym(*crate::keywords::daybound::DAYBOUND_CAUSE,),
                frogmyr::Value::Sym(*crate::keywords::nightbound::NIGHTBOUND_CAUSE,),
            ],
            "702.145b/e: the becomes-night and becomes-day keyword hooks announced \
             the two transforms, each exactly once, with their own causes"
        );
        Ok(())
    }
}
