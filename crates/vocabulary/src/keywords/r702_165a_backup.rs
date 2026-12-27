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
/// The triggered ability is written in [`with_printed_below`] below, in this file, with
/// [`abilities_printed_below`] as the list the card fills in (as cipher's `ENCODED_CARD` is
/// a placeholder the granting card fills in): `CardDefinition::triggered_abilities` gives
/// it the printed text below the backup — the abilities at `i + 1..` for a backup at text
/// index `i`, with backup keywords removed — so the granted list is fixed as the ability is
/// put on the stack (702.165d). It is not in the keyword's own abilities: keyword expansion
/// (`with_keyword_abilities`) would add it again beside the synthesized one. Reading the
/// printed `CardDefinition`, never the object's current characteristics, is 702.165c. A
/// copy clones the definition, so its printed order is maintained (702.165b).
///
/// Not modelled: a copy effect that appends keyword grants to the copied text
/// (`copied_definition.rs` in the rule engine extends `text` with `keyword_grants`) would make
/// those granted keywords part of the printed suffix above, where 702.165c says "Any abilities
/// gained by a permanent, whether due to a copy effect ... are not granted by a backup ability."
/// No card reaches it today. Text-changing effects are likewise not modelled, so a source that
/// loses abilities after the trigger is put on the stack needs no special case: the list is
/// already baked (702.165d).
///
/// A granted triggered ability that reads the triggering event's amount (Conclave
/// Sledge-Captain's "put that many +1/+1 counters on it") reads it from the stored
/// triggering event at resolution, as every other `TriggerArg` role does.
#[keyword(ID)]
pub fn backup(n: i32) -> logic::Keyword {}

const ID: terms::KeywordId = terms::KeywordId("702.165/backup");

/// The abilities printed below this backup (702.165a), as the one `GainAbilities` list the
/// chosen creature gains, backup keywords removed ("the non-backup abilities … printed
/// below this one"). The card fills it in: `CardDefinition::triggered_abilities` passes
/// the printed text below the backup, where the granting card is known, as cipher's
/// `ENCODED_CARD` is filled in where its granting card is known.
fn abilities_printed_below(printed_below: Vec<logic::Ability>) -> terms::Modification {
    terms::Modification::Characteristic(terms::Layered::GainAbilities(
        printed_below.into_iter().filter(|ability| !is_backup(ability)).collect(),
    ))
}

fn is_backup(ability: &logic::Ability) -> bool {
    matches!(
        ability,
        logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) if keyword.id == ID
    )
}

/// Backup's triggered ability (702.165a): "When this creature enters, put N +1/+1 counters
/// on target creature. If that's another creature, it also gains the non-backup abilities
/// of this creature printed below this one until end of turn." `target` is a creature, so
/// no second creature-type condition is needed on the gain.
pub(crate) fn with_printed_below(
    ability: &logic::Ability,
    printed_below: Vec<logic::Ability>,
) -> Option<terms::TriggeredAbility> {
    let logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) = ability else {
        return None;
    };
    if keyword.id != ID {
        return None;
    }
    let (n,) = *keyword.params::<(i32,)>()?;
    let chosen = target(1, creature());
    Some(when(THIS.provided(ENTER), |_| {
        put_counters(n * PLUS_ONE_PLUS_ONE).to(chosen.clone())
            & chosen
                .clone()
                .apply(abilities_printed_below(printed_below))
                .until_end_of_turn()
                .if_(!is(THIS))
    }))
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    use super::{backup, with_printed_below};

    #[test]
    fn test_usage() {
        let keyword = backup(1);
        assert_eq!(keyword.id, terms::KeywordId("702.165/backup"));
        assert_eq!(keyword.params::<(i32,)>(), Some(&(1,)));
        assert_eq!(keyword.abilities(), Vec::<terms::Modification>::new());
        let below = vec![
            logic::Ability::from(vigilance()),
            logic::Ability::from(backup(1)),
        ];
        let trigger = with_printed_below(&logic::Ability::from(keyword), below)
            .expect("backup fills its triggered ability from the printed text below it");
        assert_eq!(trigger.event, THIS.provided(ENTER).into());
        assert!(trigger.intervening_if.is_none());
        assert_ne!(
            trigger.effect.follow_ups[0], None,
            "702.165a: the printed-below abilities are filled in"
        );
    }
}
