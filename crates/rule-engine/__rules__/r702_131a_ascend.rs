use bevy::prelude::{Entity, MessageReader, MessageWriter, Query, With};

use crate::Attempt;
use crate::CITYS_BLESSING;
use crate::STACK;
use crate::cards;
use crate::events;
use crate::keywords;
use crate::rules;
use crate::stack;
use crate::zones;

/// 702.131a
///
/// Ascend on an instant or sorcery spell represents a spell ability. It means “If you
/// control ten or more permanents and you don’t have the city’s blessing, you get the city’s
/// blessing for the rest of the game.”
///
/// # Notes
///
/// Runs in the resolution pipeline after the settle that performs 608.2b's
/// burial and before a second settle, so a spell whose targets are all illegal
/// (“the spell doesn’t resolve”, 608.2b) is already in its owner's graveyard and
/// grants nothing, while a resolving spell's blessing is held before
/// `r608_2_r608_2c_resolve` reads it ("If you have the city's blessing, draw three cards instead").
/// It checks the ascend keyword and the STACK zone but not the instant or sorcery card type named
/// in “Ascend on an instant or sorcery spell represents a spell ability”, so a permanent spell
/// carrying ascend would also grant the blessing, and no such card exists.
pub fn r702_131a_ascend(
    mut resolutions: MessageReader<stack::Resolution>,
    mut blessings: MessageWriter<Attempt<events::BecomeDesignation>>,
    spells: Query<(&cards::Controller, &zones::InZone)>,
    permanents: Query<&cards::Controller, With<cards::OnBattlefield>>,
    designated: Query<&cards::Designations>,
    zones: zones::ZoneLookup,
    answers: rules::Rules,
) {
    let resolving: Vec<Entity> = resolutions.read().map(|resolution| **resolution).collect();
    for spell in resolving {
        let Ok((controller, in_zone)) = spells.get(spell) else {
            continue;
        };
        let has_ascend =
            answers.characteristics(spell, false).keywords.contains(&keywords::ascend());
        if !has_ascend || !zones.contains(STACK, **in_zone) {
            continue;
        }
        let controller_id = **controller;
        let controlled_count = permanents
            .iter()
            .filter(|permanent_controller| ***permanent_controller == controller_id)
            .count();
        let blessed =
            designated.get(*controller_id).is_ok_and(|held| held.contains(CITYS_BLESSING));
        bevy::log::trace!(
            target: "verdigris::702.131a",
            ?spell,
            controller = ?controller_id,
            controlled_count,
            blessed,
            "ascend spell check"
        );
        if controlled_count >= 10 && !blessed {
            blessings.write(Attempt(events::BecomeDesignation {
                object: *controller_id,
                designation: CITYS_BLESSING,
                cause: rules::EventId("702.131a/ascend"),
            }));
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::BATTLEFIELD;
    use crate::CITYS_BLESSING;
    use crate::GRAVEYARD;
    use crate::HAND;
    use crate::cards;
    use crate::mana;
    use crate::testing::prelude::*;
    use crate::testing::*;
    use vocabulary::prelude::put;
    use vocabulary::terms::arg_ref::OWNER;

    const EXPEL_PROBE: Card = Card {
        name: TestCardName("Expel from Orazca"),
        definition: || {
            cards::instant("Expel from Orazca", cost![1, U])
                .keyword(ascend())
                .spell(put(target(1, creature())).into(HAND.of(OWNER)))
        },
    };

    #[test]
    #[ignore = "needs 'on top of its owner's library' and a nonland target filter: Expel from Orazca's \"you may put that permanent on top of its owner's library instead\" has no destination position in PutIntoZone/MoveToZone, and permanent() & !land() as a target was rejected NoLegalTargets, so the real card cannot be fixtured yet; EXPEL_PROBE stands in for its first sentence only"]
    fn a_fizzled_ascend_spell_gives_no_blessing_but_a_legal_target_does() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .hand([EXPEL_PROBE, EXPEL_PROBE, LIGHTNING_BOLT])
            .mana_pool(mana![1, 1, U, U, R]),
            P2.battlefield([GRIZZLY_BEARS, GRIZZLY_BEARS])
                .hand([LIGHTNING_BOLT])
                .mana_pool(mana![R]),
        ]);
        let [expel_1, expel_2] = game.player(p1).cards_in(HAND).exactly::<2>(EXPEL_PROBE)?;
        let [bolt] = game.player(p2).cards_in(HAND).exactly::<1>(LIGHTNING_BOLT)?;
        let [bears_1, bears_2] =
            game.player(p2).cards_in(BATTLEFIELD).exactly::<2>(GRIZZLY_BEARS)?;

        game.play([
            p1.cast(expel_1).targeting(bears_1).pass_priority(),
            p2.cast(bolt).targeting(bears_1).pass_priority(),
            p1.pass_priority(),
        ])?;
        assert!(game.moved(bears_1).to(GRAVEYARD).of(p2));
        assert!(game.stack().has(EXPEL_PROBE));
        game.tick();
        let [bears_1_grave] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(GRIZZLY_BEARS)?;
        let [bolt_grave] = game.player(p2).cards_in(GRAVEYARD).exactly::<1>(LIGHTNING_BOLT)?;
        game.play([p2.arrange_graveyard([bears_1_grave, bolt_grave])])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        assert!(
            !game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
            "a spell whose targets are all illegal does not resolve, so ascend gives no blessing"
        );
        assert!(game.moved(expel_1).to(GRAVEYARD).of(p1));

        game.play([
            p1.cast(expel_2).targeting(bears_2).pass_priority(),
            p2.pass_priority(),
        ])?;
        assert!(
            game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING)),
            "a legal target resolves and gives the blessing"
        );
        assert!(game.moved(bears_2).to(HAND).of(p2));
        Ok(())
    }

    #[test]
    fn a_resolving_ascend_spell_grants_the_blessing_before_its_effect() -> TestResult {
        let (mut game, [p1, p2]) = MockGame::new([
            P1.battlefield([
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
                GRIZZLY_BEARS,
            ])
            .hand([SECRETS_OF_THE_GOLDEN_CITY])
            .mana_pool(mana![1, U, U]),
            P2,
        ]);
        let [secrets] = game.player(p1).cards_in(HAND).exactly::<1>(SECRETS_OF_THE_GOLDEN_CITY)?;
        game.play([p1.cast(secrets).pass_priority(), p2.pass_priority()])?;
        assert!(
            game.get::<cards::Designations>(*p1).is_some_and(|held| held.contains(CITYS_BLESSING))
        );
        assert_eq!(game.player(p1).cards_in(HAND).count(), 3);
        Ok(())
    }
}
