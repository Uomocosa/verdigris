use crate::logic;
use crate::terms::{
    Amount, ArgRef, CostAmount, CostPart, EnteringModification, EventId, PaidSymbol, Restriction,
    Then,
};

/// How a rule changes the event it applies to.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Change {
    AsThough {
        holder: ArgRef,
    },
    Allow {
        holder: ArgRef,
        when: logic::Condition,
    },
    Restrict {
        holder: ArgRef,
        restriction: Restriction,
    },
    Must,
    /// The carrying creature must attack the named player this turn if able (508.1d,
    /// 702.141a: “that opponent”; a requirement naming one player, unlike `Must`).
    MustAttack {
        defender: ArgRef,
    },
    /// The carrying creature must block the named attacker this combat if able
    /// (509.1c, 702.39a; a requirement naming one creature, unlike `Must`).
    MustBlock {
        attacker: ArgRef,
    },
    Skip {
        when: logic::Condition,
    },
    Perform {
        when: logic::Condition,
    },
    Set(u32),
    Increase(u32),
    Decrease(u32),
    NoMaximum,
    /// A cost increase: add mana to the total cost of casting or activating, once, or once
    /// per matching object when the amount counts (601.2f).
    CostIncrease {
        amount: CostAmount,
    },
    /// A cost reduction: subtract mana from the total cost, once, or once per matching
    /// object when the amount counts (601.2f, 118.7, 702.41a affinity).
    CostReduction {
        amount: CostAmount,
    },
    Instead {
        holder: ArgRef,
        when: logic::Condition,
        then: Then,
    },
    /// 614.1c/d/614.12. Keep the event and change how it happens (616.1f).
    Modify {
        holder: ArgRef,
        when: logic::Condition,
        modification: EnteringModification,
    },
    /// 615.1a/615.6/702.64a. A prevention effect: reduce the damage the event would deal.
    /// It is applied in the 616.1 loop alongside replacements, and 616.1f repeats it.
    Prevent {
        holder: ArgRef,
        when: logic::Condition,
        amount: Amount,
    },
    Hook {
        holder: ArgRef,
        when: logic::Condition,
        then: Then,
        /// The cause the performed effects announce (empty: the hooked event's own).
        cause: EventId,
    },
    /// 702.51a, 702.66a, 702.126a. For each mana of `symbol` in the total cost, the caster may
    /// pay it with `with` instead (601.2f, 601.2h). A payment option, not a cost change.
    MayPay {
        symbol: PaidSymbol,
        with: CostPart,
    },
}
