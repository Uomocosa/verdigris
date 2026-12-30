# RATIONALE — card definitions and domains (verdigris-specific)

Extends the fleet `lele-syntax-rs` RATIONALE; it does not replace it. Read both before
writing or reviewing card definitions or adding domain items.

**0. Map Magic as faithfully as possible.** (user, 2026-12-06)
The engine is a model of the Comprehensive Rules, not a convenient approximation of them. Before
proposing a design, quote the CR rules that define its shape (events, timing, who chooses) and make
the design mirror them. One CR event is one engine event; CR phrases ("is put into a graveyard",
"dies", "leaves the battlefield") are definitions on that event, never extra events (400.6, 700.4,
603.6c). A cheaper shape that passes the tests is a simplification: name it as a CR difference in the
rule's `# Notes` (repo rule 12), never present it as an equal option.

**1. Cards read like the printed card: one `card! { base; abilities }` block.**
One base card, then one ability per line, in printed order, so the definition can be
checked against the Oracle text line by line.

```rust
card! {
    cards::creature("Soul Warden", cost![W], pt!(1, 1)).subtype(HUMAN);
    whenever(another(creature()).provided(ENTER), |_| YOU.gain_life(1)),
}
```

**2. A domain is named after what its items return.**
Each domain owns one return type, so there is exactly one place to look for each kind of item. Card text uses the
items by their bare names (6).

**5. CardDefinition mirrors the printed card.**
A card is stored as the five things printed on it: its name, mana cost (CR 202), type line
(205 — supertypes, types, subtypes), text box (207 — `text: Vec<Ability>` in printed order)
and power/toughness (208). `Ability` has only the CR 113.3 categories: `Spell` (113.3a),
`Triggered` (113.3c) and `Static` (113.3d) today, `Activated` (113.3b) when a card needs one.
Nothing else is a top-level card field.

```rust
pub struct CardDefinition {
    pub name: cards::CardName,
    pub cost: cards::Cost,
    pub type_line: cards::TypeLine,
    pub power_toughness: Option<cards::PowerToughness>,
    pub text: Vec<abilities::Ability>, // printed order
}
```

Everything else lives at the level the CR gives it. Keywords (702) are static abilities in
`StaticAbility::Keyword`, not a separate `keywords` field or an `Ability` category of their own.
"Enters tapped" is a static replacement ability (`StaticAbility::Replacement`, 614.1c), not a
bool. An Aura's "Enchant creature" is the `Enchant` keyword (702.5) and its "Enchanted creature
gets +1/+2" is a continuous ability on the enchanted object (303.4); there is no `aura` field.
"Attacks/blocks each combat if able" are continuous rule abilities (`Change::Rule`), not
keywords. A basic land's "{T}: Add {G}" is not printed at all: rule 305.6 derives it from the
land subtype.

**Why:** the card text maps 1:1 to the struct, so a definition can be checked line by line
against the Oracle text. The CR is the spec: every field and every `Ability` variant has a
printed counterpart or a CR rule that owns it, and no field exists without one.

**6. Card fixtures read like oracle text.**
In fixtures the prelude carries the domains,
so the fixture reads like the printed card. A fixture starts with
`use crate::testing::prelude::*;` and uses DSL names bare; the only prefix left is
`cards::` on the card builder (`cards::creature(...)`,
`cards::Supertype::Legendary`), because the bare `creature()` is the filter. Filters,
effects and conditions combine with operators, never with methods: `a & b`, `a | b`,
`!a`. Card text stays as close as possible to the oracle text: repeat a condition
rather than binding it with `let`. A name a fixture needs goes into
`crates/rule-engine/src/prelude/mod.rs`, listed by name; testing-only items go into
`src/testing/prelude/mod.rs`. A name clash is decided by the user.

```rust
// crates/rule-engine/src/testing/cards/always_watching.rs:1-9
use crate::testing::prelude::*;

card! {
    cards::CardDefinition::from_enchantment("Always Watching", cost![1, W, W]);
    all(creature() & controlled_by(YOU) & !token()).get(pt!(1, 1)),
    all(creature() & controlled_by(YOU) & !token()).gain(vigilance()),
}
```

**Why:** shorter code reads clearer.

**7. Pronouns follow the oracle: "you" → `YOU`, "that player" / "it" → the event role.**
When the oracle text says "you", the fixture writes `YOU`; when it says "that player"
or "it", the fixture writes the event's role (`Draw::PLAYER`,
`MoveToZone::OBJECT`). No player named in a verb means YOU (`draw(1)`,
`search(LIBRARY.of(YOU))`, `sacrifice(..)`): write `YOU.` only where the printed
text says "you" — “You and target opponent each draw two cards” keeps `YOU.draw(2)`.

```rust
// Good: "If you would draw a card while your library has no cards in it, you win
// the game instead" (Laboratory Maniac).
if_you().would(DRAW_FROM_EMPTY_LIBRARY).instead(YOU.win_the_game()),
// Bad: spelling out the role where the oracle says "you".
if_you().would(DRAW_FROM_EMPTY_LIBRARY).instead(events::DrawFromEmptyLibrary::PLAYER.win_the_game()),
```

**8. Replacement effects ("If … would …, … instead") read `if … would … instead`.**
The only form is `if_you()` / `if_a_player()` / `if_an_opponent()` / `if_(filter)` (a `THIS` filter is `if_(THIS)`)
→ `.would(DEFINITION)` → optional `.if_(..)` / `.to(..)` / `.by(..)` → `.instead(..)`.
Replacements take a definition, like triggers' `provided(DEFINITION)`: one form for both, and a
definition narrows with `&` (`DIE = LEAVE_THE_BATTLEFIELD & to a graveyard`, 700.4).
Each event's `HOLDER` is the subject of "If X would …", so the common case names no
holder. A bare effect is mandatory; only `may(..)` makes it optional.

```rust
// Good: "If a player would draw two or more cards, instead that player loses that
// much life" — recipient is the event role, condition is the oracle's "two or more".
if_a_player().would(DRAW)
    .if_(Draw::AMOUNT.is(at_least(2)))
    .instead(Draw::PLAYER.lose_life(Draw::AMOUNT)),
// Bad: the old four-argument form, removed in favour of the sentence above.
all(player()).instead(Draw, Draw::PLAYER, Draw::AMOUNT.is(at_least(2)), vec![..]),
```

**9. `card()` is a card in any zone, never a token; ownership off the battlefield is `owned_by`.**
`card()` matches `has::<CardDefinition> & !token()` (CR 111.1, 108.1). Outside the
stack and battlefield a card has no controller, only an owner (CR 400.3, 109.4), so
ownership questions use `owned_by`, never `controlled_by`.

```rust
// Good: "If a card would be put into an opponent's graveyard from anywhere, exile
// it instead" (Leyline of the Void) — the card goes to its owner's graveyard.
if_(card() & owned_by(OPPONENT)).would(PUT_INTO_GRAVEYARD)
    .instead(events::MoveToZone::OBJECT.exile()),
// Bad: the graveyard owner is not whoever controls the card today.
if_(card() & controlled_by(OPPONENT)).would(PUT_INTO_GRAVEYARD)
    .instead(events::MoveToZone::OBJECT.exile()),
```

**10. Card restrictions take no `RestrictionId`; `card!` derives `card/kind/event`.**
`cant::<E>()` / `restriction::<E>()` stamp `kind` and `event`; `card!` fills in the
card name from the fixture module. Two restrictions with the same kind and event on
one card are a compile error asking for a manual ID. Rule IDs stay hand-written
through `RestrictionId::rule("…")`.

```rust
// Good: resolves to `test_safe_haven/cant/701.8a/destroy` and siblings.
all(creature() & controlled_by(YOU)).cant::<Destroy>(Destroy::PERMANENT),
// Bad: hand-written ID in a fixture.
all(creature() & controlled_by(YOU)).cant::<Destroy>(
    Destroy::PERMANENT,
    RestrictionId("test/test-safe-haven"),
),
// Rule IDs stay hand-written: `RestrictionId::rule("509.1a/untapped")`.
```

Inside `cant_be(targeted()).by(..)`, “your opponents control” is
`spells_or_abilities().your_opponents_control()` (hexproof, 702.11b: “This permanent
can't be the target of spells or abilities your opponents control”): it is anchored on
this permanent, not `controlled_by(OPPONENT)` asked of the targeting spell, whose
“opponent” would anchor on the spell's own controller.

**11. A fixture's text matches the card's real oracle text.**
Never add an ability the card lacks; each fixture line checks against the printed
card line by line.

```rust
// Good: Laboratory Maniac is one replacement effect, nothing else.
card! {
    cards::creature("Laboratory Maniac", cost![2, U], pt!(2, 2))
        .subtype(cards::HUMAN)
        .subtype(cards::WIZARD);
    if_you().would(DRAW_FROM_EMPTY_LIBRARY).instead(YOU.win_the_game()),
}
// Bad: a stray `begin_the_game_with_it_on_the_battlefield()` on Laboratory Maniac
// — that line belongs to Leyline of the Void, not to this card.
```

**12. Definitions are named in the base form: `ATTACK`, `ENTER`, `DIE`, `GAIN_LIFE`.**
They read in both places a definition goes: `THIS.provided(ATTACK)` and `if_(THIS).would(DIE)`.
Decided 2026-12-06 (rename job R1 migrates `ATTACK`, `DIE`, ...).

**13. Card text never converts types.**
No `.into()`, `ArgRef::from(..)`, `Target::from(..)` or type-annotated `let` in a card or keyword
definition: builders take `impl Into<X>`. A reference ("it", "that creature") is never a target
(115.1d). See SMELLS "A reference turned into a target".

**14. The engine explains itself in its logs; logging is free.** (user, 2026-12-06)
Every event step (`Attempt` / `Resolve` / `Did`), every settle and state-based pass, and every trigger check logs at
`trace`/`debug` (`bevy::log`) what it read, what matched and why not. A red test whose cause is not certain gets more
logging first, then one run with `RUST_LOG=<crate>=trace` and `--no-capture`; the fix follows from the log, not from a
guess. Logs stay in the code: they are how the next person sees the rules engine work.

**15. A CR-defined term is a named `pub const` in `definitions/` — or, when a keyword's own rule (702.x) defines it, in that keyword's file below the keyword fn (`verdigris-style` §10) — with a `DefinitionId` citing the rule that first defines it; anything else is composed from named pieces with `&`.** (decided 2026-12-08, amended 2026-12-23 and 2026-12-30)
A CR-defined term gets a name even when only one ability uses it: any future card may hook or change it (614, 611), and an unnamed definition can't be targeted by a rule change (`mtds/definition/widened.rs:11` falls back to "not-a-named-definition") or found in logs. A phrase the CR does not define as one term is not a new const: it is `&` of named pieces, written in the keyword or card body. A keyword or card body never builds a definition from raw events or `Definition::new`.

**16. A type word means a permanent (109.2). Stating a zone replaces the battlefield.**
`creature()`, `land()`, `artifact()`, `enchantment()` and `planeswalker()` mean a permanent of that type on the battlefield. `creature().in_zone(HAND.of(YOU))` is a creature in hand: the stated zone replaces the battlefield instead of being added to it. For a spell, use the type alone (`spell() & card_type(ARTIFACT)`); for a creature card in another zone, the one form is `creature().in_zone(GRAVEYARD.of(YOU))` (likewise `land().in_zone(..)`, `artifact().in_zone(..)`); plain “a card” in a zone is `card() & in_zone(..)`.

```rust
// Good: "target creature" — a permanent
target(1, creature())
// Good: "creature card in your graveyard" — the zone replaces the battlefield
target(1, creature().in_zone(GRAVEYARD.of(YOU)))
// Bad: a creature on the battlefield and in a graveyard at once — never matches
creature() & in_zone(GRAVEYARD.of(YOU))
```

**17. One meaning, one syntax. Sugar is allowed only when it builds the same data.**
Two data shapes for one meaning are not: a second builder that records the same fact in a different shape (a count inside an event pattern, a named pattern for one event) drifts from the first. Sugar that expands to exactly the general form is fine (`.this_turn()` is `.within(THIS_TURN)`).

```rust
// Good: one form for a past event in a window, the count after it
happened(OPPONENT.provided(LOSE_LIFE)).within(THIS_TURN)
happened(PLAYER.cast(spell())).within(THIS_TURN).count().is(at_least(2))
// Bad: a second shape for the same fact
OPPONENT.was_dealt_damage().this_turn()
happened(cast_by(YOU).count().is(at_least(2))).this_turn()
```

Entering attacking is one modifier on both entry verbs (702.181a, 702.116a, 702.49a;
508.4): `create(n, token).tapped().attacking(player)` and
`put(THIS).from(HAND).tapped().attacking(DEFENDING_PLAYER).into(BATTLEFIELD.under(OWNER))`
say the same thing in the same words. “For each opponent …” (702.116a, 702.141a) is
`for_each(OPPONENT, |player| ..)`; the round's player is the closure argument, and a
`then` after a `for_each` sees every object created in all rounds.

**18. An action's position says whether it is a cost or an effect; the words are the same.**
One verb per action (`sacrifice(..)`, `exile(..)`, `put(..).into(HAND.of(OWNER))` for
"return .. to its owner's hand") returns `logic::CostOrEffect`: where a cost is wanted it
becomes the `logic::Cost`, where an effect is wanted the effect (118.1). A second verb for
the cost position (`return_to_hand(..)`) is a second syntax for one meaning (§17). An
action form with no cost form (`sacrifice(THIS)` of another object, a variable count)
becomes `logic::Cost::not_a_cost()` typed as a cost; no keyword or card definition may
carry one (the keyword translation test and the card-pool compile test assert it).

```rust
// Good: ninjutsu's cost (702.49a) and dash's delayed return (702.109a) are one verb
pay(cost) & reveal(THIS) & put(one(unblocked())).into(HAND.of(OWNER))
put(THIS).from(BATTLEFIELD).into(HAND.of(OWNER))
// Bad: a second verb for the same action in the cost position
pay(cost) & return_to_hand(one(unblocked()))
```

**19. The first word decides the ability type; every condition is `.if_`.**
`whenever` / `when` / `at` only start triggered abilities (113.3c); a condition on an
effect, a cost, a replacement or an “as though” is `.if_(..)` (603.4), never `.when(..)`.
```rust
// Good: “if this spell’s warp cost was paid” (702.185a)
if_(THIS).would(leave(STACK)).if_(cost_of(ID).was_paid()).instead(exile(THIS))
THIS.counts_as(LETHAL_DAMAGE).if_(assigning_combat_damage().greater_than(0)) // 702.2c
// Bad: `.when` for a condition that starts no trigger
if_(THIS).would(leave(STACK)).when(cost_of(ID).was_paid()).instead(exile(THIS))
```
