use bevy::prelude::{Entity, MessageReader, Query, ResMut, With};

use crate::Did;
use crate::cards;
use crate::events;
use crate::rules;
use crate::stack;

/// 702.140d
///
/// An ability that triggers whenever a creature mutates triggers when a spell merges with a
/// creature as a result of a resolving mutating creature spell.
pub fn r702_140d_mutate_triggers(
    mut merges: MessageReader<Did<events::Merge>>,
    mut queue: ResMut<stack::TriggerQueue>,
    sources: Query<Entity, (With<cards::CardDefinition>, With<cards::OnBattlefield>)>,
    answers: rules::Rules,
) {
    let mut count = 0usize;
    for merge in merges.read() {
        count = count.saturating_add(1);
        queue.push_provided(&**merge, sources.iter(), &answers);
    }
    bevy::log::trace!(
        target: "verdigris::702.140d",
        event = "Merge",
        count,
        "detector"
    );
}

#[cfg(test)]
mod tests {
    use crate::mana;
    use crate::testing::*;
    use crate::{BATTLEFIELD, HAND};
    use magic_vocabulary::terms;

    #[test]
    fn gemrazer_merging_under_a_creature_destroys_an_opponents_enchantment() -> TestResult {
        let mutate = terms::CastForm::Mutating(terms::KeywordId("702.140a/mutate"));
        let (mut game, [p1, p2]) = MockGame::new([
            P1.hand([GEMRAZER]).battlefield([GRIZZLY_BEARS]).mana_pool(mana![1, G, G]),
            P2.battlefield([RULE_OF_LAW]),
        ]);
        let [gemrazer] = game.player(p1).cards_in(HAND).exactly::<1>(GEMRAZER)?;
        let [bears] = game.player(p1).cards_in(BATTLEFIELD).exactly::<1>(GRIZZLY_BEARS)?;
        let [rule_of_law] = game.player(p2).cards_in(BATTLEFIELD).exactly::<1>(RULE_OF_LAW)?;

        game.play([p1.cast_in_form(gemrazer, mutate).targeting(bears)])?;
        game.play([p1.pass_priority(), p2.pass_priority()])?;
        game.play([p1.choose([bears])])?;
        for _ in 0..40 {
            if game.pending_choice().is_some() {
                break;
            }
            game.tick();
        }
        assert!(
            game.pending_choice().is_some(),
            "702.140d: the mutate trigger asks for its target"
        );
        game.play([
            TestPlayerActions::of(p1).targeting(rule_of_law).pass_priority(),
            p2.pass_priority(),
        ])?;

        assert_eq!(
            game.player(p1).cards_in(BATTLEFIELD).count(),
            1,
            "702.140c: one merged permanent"
        );
        assert!(
            game.moved(rule_of_law).to(crate::GRAVEYARD).of(p2),
            "Gemrazer's printed text: whenever this creature mutates, destroy target artifact or enchantment an opponent controls"
        );
        Ok(())
    }
}
