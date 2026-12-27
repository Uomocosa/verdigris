use crate::prelude::*;

/// 702.165a Backup is a triggered ability.
///
/// “Backup N” means “When this creature enters, put N +1/+1 counters on target creature. If
/// that’s another creature, it also gains the non-backup abilities of this creature printed
/// below this one until end of turn.” Cards with backup have one or more abilities printed
/// after the backup ability. (Some cards with backup also have abilities printed before the
/// backup ability.)
///
/// # See also
///
/// 702.165b If a permanent enters the battlefield as a copy of a permanent with a backup ability
/// or a token is created that is a copy of that permanent, the order of abilities printed on it
/// is maintained.
///
/// 702.165c Only abilities printed on the object with backup are granted by its backup ability.
/// Any abilities gained by a permanent, whether due to a copy effect, an effect that grants an
/// ability to a permanent, or an effect that creates a token with certain abilities, are not
/// granted by a backup ability.
///
/// 702.165d The abilities that a backup ability grants are determined as the ability is put on
/// the stack. They won’t change if the permanent with backup loses any abilities after the
/// ability is put on the stack but before it resolves.
///
/// # Notes
///
/// The triggered ability is the keyword's own body below. It reads the card's text
/// through the `text` parameter: `CardDefinition::keywords` attaches the object's
/// current text and this backup's position in it (worked out from which occurrence
/// of backup this is) every time the keywords are read, so a copy or a cast form
/// reads its own text and the printed order is maintained (702.165b). The text is
/// not a parameter of the card's `backup(1)`: `backup(1) == backup(1)` either way.
/// The granted list is fixed in the triggered ability as it is put on the stack, so
/// it won't change if the permanent with backup loses abilities after that
/// (702.165d).
///
/// A granted backup carries no text, so it gives its counters and nothing else:
/// 702.165c "Only abilities printed on the object with backup are granted by its
/// backup ability." Reading the current definition's text, never the object's
/// layered characteristics, is the rest of that sentence. (In play today a backup
/// granted by a static ability to a creature as it enters is not yet in its
/// characteristics when its enter triggers are checked — the granting effect spawns
/// a settle later; see `granted_backup_gives_counters_only` in
/// `r613_1_r613_4c_layers.rs`, ignored as a known bug.)
///
/// 702.165c's copy case is modelled: keywords a copy effect adds live in
/// `CardFace::added_keywords`, apart from the text (`copied_definition.rs` in the rule
/// engine puts its `keyword_grants` there), so `text.below()` never returns them, though
/// the copy still has them (707.2). No card reaches a non-empty keyword grant today:
/// `CreateCopyTokens.keyword_grants` is always empty. 702.165a "of this creature": when
/// an object's keywords are expanded in the layers, each keyword's text is trimmed to
/// the abilities still on the object (`CardText::still_on`), so a keyword removed by
/// `Layered::LoseKeyword` (613.1f) is not granted. In play today a static ability that
/// removes one from a creature as it enters is not yet in its characteristics when its
/// ENTER triggers are checked (the effect spawns a settle later; see
/// `backup_does_not_grant_an_ability_the_creature_has_lost` in
/// `r613_1_r613_4c_layers.rs`, ignored as a known bug, the same gap as the
/// granted-backup case above). Not modelled: removing one non-keyword ability, or all
/// abilities — there is no such change, only `LoseKeyword` — so a printed non-keyword
/// ability the creature has lost is still granted, where 702.165a says the other
/// creature gains "the non-backup abilities of this creature printed below this one".
/// Text-changing effects are likewise not modelled, so a source that loses abilities
/// after the trigger is put on the stack needs no special case: the list is already
/// fixed (702.165d).
///
/// A granted triggered ability that reads the triggering event's amount (Conclave
/// Sledge-Captain's "put that many +1/+1 counters on it") reads it from the stored
/// triggering event at resolution, as every other `TriggerArg` role does.
#[keyword(ID)]
pub fn backup(n: i32, text: terms::CardText) -> logic::Keyword {
    let chosen = target(1, creature());
    when(THIS.provided(ENTER), |_| {
        put_counters(n * PLUS_ONE_PLUS_ONE).to(chosen.clone())
            & chosen.clone().gain(text.below().except(backup)).until_end_of_turn().if_(!is(THIS))
    })
}

const ID: terms::KeywordId = terms::KeywordId("702.165/backup");

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    use std::sync::Arc;

    use super::backup;

    #[test]
    fn test_usage() {
        let keyword = backup(1);
        assert_eq!(keyword.id, terms::KeywordId("702.165/backup"));
        assert_eq!(keyword.params::<(i32,)>(), Some(&(1,)));
        let granted = keyword.abilities();
        assert_eq!(granted.len(), 1, "702.165a: backup is a triggered ability");
        let text = terms::CardText::at(
            Arc::new(vec![
                logic::Ability::from(backup(1)),
                logic::Ability::from(vigilance()),
                logic::Ability::from(backup(1)),
            ]),
            0,
        );
        let with_text = backup(1).with_card_text(text);
        assert_eq!(with_text, backup(1), "the text is not a parameter");
        let terms::Modification::Triggered(trigger) =
            with_text.abilities().into_iter().next().expect("backup's trigger")
        else {
            panic!("backup's only modification is its triggered ability");
        };
        assert_eq!(trigger.event, THIS.provided(ENTER).into());
        assert!(trigger.intervening_if.is_none());
        let Some(terms::EffectKind::Conditional { ref then, .. }) = trigger.effect.follow_ups[0]
        else {
            panic!(
                "702.165a: the gain is conditional on the chosen creature being another creature"
            );
        };
        assert_eq!(
            **then,
            terms::EffectKind::ApplyModification(terms::Modification::Characteristic(
                terms::Layered::GainAbilities(vec![logic::Ability::from(vigilance())])
            )),
            "702.165a: chosen.gain(text.below().except(backup)) gains the non-backup abilities below"
        );
        assert_ne!(
            granted,
            with_text.abilities(),
            "702.165a: the text below this backup reaches its triggered ability"
        );
    }
}
