use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, Res, With};

use crate::Attempt;
use crate::Did;
use crate::cards;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::turns;
use vocabulary::terms;

/// 702.145c Any time a player controls a permanent that is front face up with daybound and it’s
/// night, that player transforms that permanent. This happens immediately and isn’t a
/// state-based action.
///
/// # Notes
///
/// WHEN: this system runs in `SettleEvents`, in the settle pass that follows whatever made it
/// night, put a front-face-up permanent with daybound on the battlefield, gave it daybound or
/// changed who controls it — the same settle slot as 702.145d. For a permanent that enters,
/// gains daybound or changes controller, `settle_events` runs to a fixpoint inside the same
/// frame, before the next player action is read; the transform it announces is performed by
/// 701.27a in the same settle pipeline, so all such
/// permanents transform at the same time. The 702.145b sentence lives in the keyword file
/// now: “As it becomes night …” is a `Change::Hook` on `BecomesNight` held by the
/// permanent, performed by `hooks_on_did` in `StepStarted` when `BecomesNight` happens
/// (once, however often the becoming was announced and resolved), so a card that changes
/// the becoming changes the transform too. This system
/// covers only 702.145c’s “any time” cases (enters, gains daybound or changes controller
/// while it is night) and stands down for the one settle pass right after a `BecomesNight`
/// `Did`, where the hook has already announced the same transforms — otherwise 701.27a
/// would turn each permanent over twice in that settle. Nothing is put on the stack and it
/// is not a state-based action. Known timing difference (unchanged): the hook announces
/// the transform in `StepStarted`, but `Transform` is performed by 701.27a in the settle
/// pipeline, so the permanent still shows its front face until the following settle —
/// where 702.145b/c say it transforms as it becomes night / immediately. No player action
/// sits between the announcement and that settle; only a state check right after the step
/// starts can see the front face (the ignored known-bug test below). Mana: at every settle
/// this runs only while it is
/// night, and `characteristics` is recomputed only for a permanent whose up face prints
/// daybound or that a continuous effect or static ability somewhere grants daybound (the
/// same skip as `controls_a_permanent_with`, which 702.145d/g use while neither), so a game
/// with no daybound permanent does no recompute here. The transform’s `cause` is daybound’s
/// own, which is what
/// daybound’s “can’t transform except due to its daybound ability” (702.145b, in the keyword
/// file) excepts; the keyword hook’s transform carries that same `cause` (`.due_to(..)`
/// in the keyword file), so the ban excepts only it. A permanent that enters at night does not
/// reach this system front face up: 702.145b’s “it enters transformed” is a 614.1c `Modify` on its
/// move to the battlefield (in the keyword file), so it enters with its back face up (712.14a), its
/// back face’s own “when this enters” abilities see the entry, and this system then has
/// nothing to do for it (the back face has no daybound). Daybound’s “can’t transform” ban
/// has no live
/// `MockGame` test: no card in the pool transforms a permanent another way while modelling its
/// whole text (the `transform(target)` cards found on Scryfall 2026-12-21 target only Incubator
/// tokens, and Moonmist’s “Transform all Humans” also needs a combat-damage prevention effect
/// the pool cannot model yet); the ban is asserted in the keyword file’s `test_usage`.
pub fn r702_145c_daybound(
    mut transforms: MessageWriter<Attempt<events::Transform>>,
    mut became_night: MessageReader<Did<events::BecomesNight>>,
    day_night: Res<turns::DayNight>,
    permanents: Query<(Entity, &cards::CardDefinition), With<cards::OnBattlefield>>,
    answers: rules::Rules,
) {
    let became_night = became_night.read().count();
    let day_night = day_night.into_inner();
    if *day_night != turns::DayNight::Night {
        return;
    }
    if became_night > 0 {
        bevy::log::trace!(
            target: "verdigris::702.145c",
            became_night,
            "702.145b’s becomes-night hook already announced the transforms; standing down"
        );
        return;
    }
    let keyword = keywords::daybound().id;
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
            definition.is_front_face_up()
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
        target: "verdigris::702.145c",
        granted_somewhere,
        to_transform = ?to_transform,
        "front-face-up permanents with daybound at night transform"
    );
    for permanent in to_transform {
        transforms.write(Attempt(events::Transform {
            permanent,
            cause: keywords::daybound::DAYBOUND_CAUSE,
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
    fn a_daybound_permanent_cast_at_night_is_its_back_face_at_once() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TAVERN_RUFFIAN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
                .hand([TAVERN_RUFFIAN]),
            P2,
        ]);
        let [cast_tavern] = game.player(p1).cards_in(HAND).exactly::<1>(TAVERN_RUFFIAN)?;
        let [mountain_1, mountain_2, mountain_3, mountain_4] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<4>(MOUNTAIN)?;
        game.pass_priority()?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Night,
            "702.145c: it is night"
        );
        game.pass_priority()?;
        game.play([p2.end_turn(), p1.end_turn()])?;
        game.play([
            p1.pass_to(turns::Step::PrecombatMain),
            p2.pass_to(turns::Step::PrecombatMain),
        ])?;
        assert_eq!(
            game.day_night(),
            turns::DayNight::Night,
            "502.2: P2 cast no spells, so it stays night"
        );
        game.play([
            p1.activate_ability(mountain_1.ability()),
            p1.activate_ability(mountain_2.ability()),
            p1.activate_ability(mountain_3.ability()),
            p1.activate_ability(mountain_4.ability()),
            p1.cast(cast_tavern).pass_priority(),
            p2.pass_priority(),
        ])?;
        let [tavern_1, tavern_2] =
            game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(TAVERN_RUFFIAN)?;
        assert_eq!(
            game.did_rows::<crate::events::Transform>()
                .iter()
                .filter(|row| row.arg == *crate::events::Transform::PERMANENT)
                .count(),
            1,
            "702.145b: cast at night, the spell enters transformed (712.14a); only the \
             permanent that was already on the battlefield when it became night transforms"
        );
        for tavern in [tavern_1, tavern_2] {
            let definition = game.get::<cards::CardDefinition>(tavern).unwrap();
            assert_eq!(
                definition.up(),
                terms::Face::Back,
                "702.145b: cast at night, enters with its back face up (712.14a)"
            );
            assert_eq!(*definition.name, "Tavern Smasher");
            assert_eq!(game.pt(tavern), Some(pt!(6, 5)), "Tavern Smasher is 6/5");
        }
        Ok(())
    }

    #[test]
    fn every_players_daybound_permanent_transforms_together() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([TAVERN_RUFFIAN]),
            P2.battlefield([TAVERN_RUFFIAN]),
        ]);
        let [p1_tavern] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
        let [p2_tavern] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
        game.pass_priority()?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        game.pass_priority()?;
        for tavern in [p1_tavern, p2_tavern] {
            assert_eq!(
                game.get::<cards::CardDefinition>(tavern).unwrap().up(),
                terms::Face::Back,
                "702.145c: any player’s front-face-up daybound permanent transforms at night"
            );
            assert_eq!(game.pt(tavern), Some(pt!(6, 5)));
        }
        let transforms = game.did_rows::<events::Transform>();
        assert_eq!(
            transforms.iter().filter(|row| row.arg == *events::Transform::PERMANENT).count(),
            2,
            "702.145b/c: each permanent transformed exactly once, never twice"
        );
        assert_eq!(
            transforms
                .iter()
                .filter(|row| row.arg == *events::Transform::CAUSE)
                .map(|row| row.value)
                .collect::<Vec<_>>(),
            vec![
                frogmyr::Value::Sym(*crate::keywords::daybound::DAYBOUND_CAUSE,),
                frogmyr::Value::Sym(*crate::keywords::daybound::DAYBOUND_CAUSE,),
            ],
            "702.145b: the becomes-night keyword hook announced both transforms with the daybound cause"
        );
        Ok(())
    }

    #[test]
    #[ignore = "known bug: the transform announced as it becomes night is only performed \
                in the following settle, so the front face is still up right after the \
                untap step starts; expected: 702.145b/c transform as it becomes night / \
                immediately; fix: perform StepStarted's announced transforms in that set \
                (settle the step's announcements before its first state check) instead of \
                only in the next frame's settle"]
    fn a_daybound_permanent_is_its_back_face_as_soon_as_it_becomes_night() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([P1.battlefield([TAVERN_RUFFIAN]), P2]);
        let [tavern] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(TAVERN_RUFFIAN)?;
        game.pass_priority()?;
        game.play([p1.end_turn(), p2.end_turn()])?;
        game.play([p2.pass_to(turns::Step::Upkeep)])?;
        assert_eq!(
            game.get::<cards::CardDefinition>(tavern).unwrap().up(),
            terms::Face::Back,
            "702.145b/c: as it becomes night / immediately, the front face is already gone"
        );
        Ok(())
    }
}
