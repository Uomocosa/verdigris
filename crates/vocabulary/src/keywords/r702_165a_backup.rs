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
/// The triggered ability is synthesized from the printed text in
/// `CardDefinition::triggered_abilities`: for a backup at text index `i`, the abilities at
/// `i + 1..` (with backup keywords removed) are baked into the trigger's effect, so the granted
/// list is fixed as the ability is put on the stack (702.165d). Reading the printed
/// `CardDefinition`, never the object's current characteristics, is 702.165c. A copy clones the
/// definition, so its printed order is maintained (702.165b).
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
/// Sledge-Captain's "put that many +1/+1 counters on it") currently reads 0 at resolution: the
/// amount is resolved against the resolving ability, not the stored triggering event, where
/// 608.2h says "the answer is determined only once, when the effect is applied." The grant
/// itself works (the ability is on the target and triggers); only the amount is wrong. This is
/// the same for the printed ability on its own card today.
#[must_use]
pub fn backup(n: i32) -> logic::Keyword {
    logic::Keyword::from_params(ID, terms::KeywordAmount(n), |_| Vec::new())
}

const ID: terms::KeywordId = terms::KeywordId("702.165/backup");

fn is_backup(ability: &logic::Ability) -> bool {
    matches!(
        ability,
        logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) if keyword.id == ID
    )
}

/// The triggered ability of a printed backup keyword, granting the non-backup abilities printed
/// below it (702.165a).
pub(crate) fn trigger_of(
    ability: &logic::Ability,
    printed_below: Vec<logic::Ability>,
) -> Option<terms::TriggeredAbility> {
    let logic::Ability::Static(terms::StaticAbility::Keyword(keyword)) = ability else {
        return None;
    };
    if keyword.id != ID {
        return None;
    }
    let amount = keyword.params::<terms::KeywordAmount>()?;
    Some(trigger(*amount, printed_below))
}

fn trigger(
    amount: terms::KeywordAmount,
    printed_below: Vec<logic::Ability>,
) -> terms::TriggeredAbility {
    let granted: Vec<logic::Ability> =
        printed_below.into_iter().filter(|ability| !is_backup(ability)).collect();
    let chosen = target(1, creature());
    let nothing = logic::Effect::from_kind(terms::EffectKind::Nothing);
    let grant = logic::Effect::from_kind(terms::EffectKind::ApplyModification(
        terms::Modification::Characteristic(terms::Layered::GainAbilities(granted)),
    ))
    .to(chosen.clone())
    .if_(logic::Condition::CardType(terms::CardType::Creature) & !is(THIS))
    .otherwise(nothing);
    let mut counters = chosen.get(amount * PLUS_ONE_PLUS_ONE);
    counters.duration = terms::Duration::UntilEndOfTurn;
    when(THIS.provided(ENTER), move |_| counters & grant)
}

#[cfg(test)]
mod tests {
    use crate::prelude::*;

    use super::{backup, trigger_of};

    #[test]
    fn test_usage() {
        let keyword = backup(1);
        assert_eq!(keyword.id, terms::KeywordId("702.165/backup"));
        assert_eq!(keyword.abilities(), Vec::<terms::Modification>::new());
        let below = vec![
            logic::Ability::from(vigilance()),
            logic::Ability::from(backup(1)),
        ];
        let trigger = trigger_of(&logic::Ability::from(keyword), below)
            .expect("backup synthesizes its triggered ability");
        assert_eq!(trigger.event, THIS.provided(ENTER).into());
        assert!(trigger.intervening_if.is_none());
    }
}
