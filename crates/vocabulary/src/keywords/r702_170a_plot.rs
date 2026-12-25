use crate::events;
use crate::prelude::*;

/// 702.170a
///
/// Plot is a keyword ability that functions while the card with plot is in a player’s hand.
/// “Plot [cost]” means “Any time you have priority during your main phase while the stack is
/// empty, you may exile this card from your hand and pay [cost]. It becomes a plotted card.”
///
/// # See also
///
/// 702.170b Exiling a card using its plot ability is a special action, which doesn’t use the
/// stack. See rule 116, “Special Actions.”
///
/// 702.170c In addition to the plot special action, some spells and abilities cause a card in
/// exile to become plotted.
///
/// 702.170d A plotted card’s owner may cast it from exile without paying its mana cost during
/// their main phase while the stack is empty during any turn after the turn in which it became
/// plotted. Casting a spell this way follows the rules for paying alternative costs in rules
/// 601.2b and 601.2f–h. A plotted card may be cast this way even if it doesn’t have the plot
/// ability while in exile.
///
/// 702.170e If an effect refers to plotting a card, it means performing the special action
/// associated with a plot ability.
///
/// 702.170f An effect may allow the plot ability of a card to function in a zone other than a
/// player’s hand. In that case, the card is exiled from the zone it is in as the action is taken
/// rather than from its owner’s hand.
///
/// # Notes
///
/// The plot cost and the free cast are carried together as keyword data
/// (`terms::PlotAbility`, read back by `CardDefinition::plot_abilities`): the special action
/// (`r116_2k_plot_special_action`) pays `plot_cost` and exiles the card, marking the new object
/// [`PLOTTED`]; the cast from exile is the alternative cost in `cast` (mana {0}, from exile,
/// 702.170d's timing as its condition), taken through the ordinary announced-alternative-cost
/// path (601.2b, 601.2f–h), with a waiver on `events::cast::NOT_IN_HAND` while the card is
/// plotted in the caster's exile (the escape shape, 702.138a).
///
/// Rule 116.2k states the special-action timing without “main phase” (“any time they have
/// priority during their own turn while the stack is empty”); 702.170a's keyword text adds
/// “during your main phase”, and the special action enforces both (its timing is the
/// intersection), as the 2024-04-12 ruling on Plot states it.
///
/// 702.170c and 702.170f are not modelled: no effect makes an exiled card plotted, and plot
/// functions only in hand. 702.170d's “even if it doesn’t have the plot ability while in exile”
/// needs no extra code for a plotted card: the alternative cost is read from the printed card,
/// which keeps its plot keyword in exile. An effect that removed the keyword in exile would
/// also remove the cost here — no such card is modelled.
#[must_use]
pub fn plot(plot_cost: logic::Cost) -> logic::Keyword {
    logic::Keyword::from_params(
        ID,
        terms::PlotAbility {
            id: ID,
            plot_cost,
            cast: terms::AlternativeCost {
                id: ID,
                instance: 0,
                mana: logic::Cost::default(),
                parts: Vec::new(),
                condition: Some(plotted_castable()),
                from: terms::ZoneName::Exile,
                to_graveyard_if_not_cast: false,
            },
        },
        |_ability| abilities(),
    )
}

const ID: terms::KeywordId = terms::KeywordId("702.170a/plot");

/// 702.170a/170d: a plotted card is one exiled by the plot special action (or made plotted by
/// an effect, 702.170c), marked on the new object the exile move creates.
pub const PLOTTED: terms::Designation = terms::Designation("702.170d/plotted");

fn abilities() -> Vec<terms::Modification> {
    vec![terms::Modification::Rule(terms::RuleChange {
        target: terms::Target::Restriction(events::cast::NOT_IN_HAND),
        change: terms::Change::Allow {
            holder: events::Cast::SPELL.into(),
            when: plotted_castable(),
        },
    })]
}

/// 702.170d: “cast it from exile … during their main phase while the stack is empty during any
/// turn after the turn in which it became plotted”, resolved against the cast.
fn plotted_castable() -> logic::Condition {
    events::Cast::SPELL
        .is_in(terms::OwnedZoneName::new(terms::ZoneName::Exile).of(events::Cast::CASTER))
        & logic::Condition::HasDesignation(PLOTTED).of(events::Cast::SPELL)
        & !plotted_this_turn()
        & main_phase()
        & stack_empty()
        & events::Cast::CASTER.is_active()
}

fn plotted_this_turn() -> logic::Condition {
    happened(MOVE_TO_ZONE & zone_is(EXILE).of(events::MoveToZone::TO))
        .at(events::MoveToZone::OBJECT)
        .this_turn()
        .of(events::Cast::SPELL)
}
