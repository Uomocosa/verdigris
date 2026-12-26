use crate::prelude::*;

/// 702.88a
///
/// Rebound appears on some instants and sorceries. It represents a static ability that functions
/// while the spell is on the stack and may create a delayed triggered ability. “Rebound” means
/// “If this spell was cast from your hand, instead of putting it into your graveyard as it
/// resolves, exile it and, at the beginning of your next upkeep, you may cast this card from exile
/// without paying its mana cost.”
///
/// # Restates
///
/// 702.88b Casting a spell as an effect of its rebound ability follows the rules for paying
/// alternative costs in rules 601.2b and 601.2f–h.
///
/// 702.88c Multiple instances of rebound on the same spell are redundant.
///
/// # Notes
///
/// 614.1a: “Effects that use the word “instead” are replacement effects.” The exile replaces
/// the put into the graveyard during resolution (608.2n), gated on the spell having been cast
/// from its controller's hand (601.2a). It is a continuous replacement (614.1a); with no zone
/// stated it functions from the battlefield and the stack (113.6), so it is read from the spell
/// on the stack. The
/// delayed triggered ability is a follow-up of the exile move itself, so it is created on the
/// new object the card became in exile (400.7j, 603.7a): the follow-up names that exiled card,
/// and casting it at the next upkeep is the cast-during-resolution offer (608.2d, 608.2g) whose
/// yes/no is that offer. If the card is no longer in exile when the delayed triggered ability
/// resolves, it is not cast (603.7c).
#[keyword("702.88a/rebound", redundant)]
pub fn rebound() -> logic::Keyword {
    // 702.88a: "If this spell was cast from your hand, instead of putting it into your
    // graveyard as it resolves, exile it and, at the beginning of your next upkeep, you may
    // cast this card from exile without paying its mana cost."
    if_(THIS)
        .would(PUT_INTO_GRAVEYARD_DURING_RESOLUTION)
        .when(was_cast_from(HAND).of(THIS))
        .instead(exile(THIS).then(|exiled| {
            delayed(at(the_next(UPKEEP).of(YOU), |_| {
                cast_without_paying(exiled)
            }))
        }))
}

#[cfg(test)]
mod tests {
    use crate::terms;

    use super::rebound;

    #[test]
    fn test_usage() {
        let keyword = rebound();
        assert_eq!(keyword.id, terms::KeywordId("702.88a/rebound"));
        assert_eq!(keyword.abilities().len(), 1, "702.88a: the exile instead");
        assert!(
            matches!(
                &keyword.abilities()[0],
                terms::Modification::Continuous(continuous)
                    if matches!(
                        &continuous.modification,
                        terms::Modification::Rule(terms::RuleChange {
                            target: terms::Target::Event(_),
                            ..
                        })
                    )
            ),
            "702.88a: a continuous replacement, read from the spell on the stack: {:?}",
            keyword.abilities()
        );
    }
}
