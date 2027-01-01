---
name: verdigris-style
description: Use before writing, editing or reviewing any Rust code or test in verdigris (rule engine, cards, MockGame tests). Repo-specific code-style choices of the user that the general lele-rs / lele-syntax-rs skills do not cover. Read together with lele-syntax-rs RATIONALE.md and SMELLS.md.
---

# verdigris-style

## 0. Load first

1. Load `lele-rs` (binds `lele-syntax-rs`) and `bevy-rs`.
2. Read `lele-syntax-rs/references/RATIONALE.md` and `lele-syntax-rs/references/SMELLS.md`
   **in full** — actually open the files, do not rely on the skill summary. Before card
   definitions or domain items, also read this skill's own `references/RATIONALE.md` and
   `references/SMELLS.md` (verdigris-specific; they extend the fleet ones).
3. Read `AGENTS.md` "Verdigris rules" 1–12.
4. For rule systems, game actions, card effects and rule-changing cards: `verdigris-rules-style`.
   For a rule already converted to `plugins/magic/rules/__comprehensive_rules__/` (or being
   converted): `verdigris-convert-rule`, which also says when a rule counts as converted.
5. For any new card, effect, keyword, trigger or static: `verdigris-vocabulary` (which building
   blocks to mix, and when a new event / definition / filter is allowed).
6. For any test (writing, moving, merging, deleting or reviewing): `verdigris-testing`
   (the only home for test rules).

This file only adds what is specific to verdigris. When it conflicts with the linter, the
linter wins; when it conflicts with an AGENTS rule, stop and ask.

## 1. Model the game the way the Comprehensive Rules describe it

Correctness to the CR comes first, over shortcuts and over "simpler for now". When the CR says
where a behaviour comes from, the engine puts it there: if a rule grants an ability, the rule
grants it, through the layers (§5) (305.6 gives a basic land "{T}: Add {G}" even if its text box is empty), and
the card does not repeat it. Name things with the CR's own words (`ActivateManaAbility`, not
`TapForMana`; supertype `Basic`, not a `basic_land` constructor).

**Why:** the user believes a game described exactly as the rules describe it is easier to
implement and extend: each new rule slots into the place the CR already gives it, and cards
never have to fight the engine.

**How to apply:** before designing, find the CR rule that owns the behaviour and quote it. If
the simple design and the CR disagree, follow the CR, or stop and ask.

## 2. Named values over `Default`

When a value means "empty", "none" or "zero", name it with an associated constant and use the
constant, in code and in asserts. `Default::default()` hides the meaning.

```rust
// Good
assert_eq!(game.mana_pool(p1), cards::ManaPool::EMPTY);

// Bad
assert_eq!(game.mana_pool(p1), cards::ManaPool::default());
```

If a type needs `Default` (derives, builders), make `default()` return the named constant.

## 3. MockGame tests

Tests live in `verdigris-testing` §1-2.

## 4. Test levels and fixtures

Levels, names and fixtures live in `verdigris-testing` §3.

## 5. Derived characteristics (CR 613)

Still-in-engine rules: the examples and smells below are Bevy systems with `Query` filters. A
converted rule never writes a query: it receives `&Game` (or an event, or `&Events`) and reads
characteristics through the Game's words (filters like `creature() & toughness().is(at_most(0))`),
which the engine translates (`verdigris-convert-rule`). The invariant below — derived components are
written only by the layers — holds for both forms.

Game objects have SOURCE components (written by actions/effects: `CardDefinition`, `InZone`,
`Owner`, `Controller`, `Damage`, `Tapped`, `Counters`, `ContinuousEffect` entities) and
DERIVED components (`EffectivePT`, type markers like `Creature`, `OnBattlefield`,
`StaticAbilities`, `TriggeredAbilities`). Derived components are written
only by the `r613_1_layers` system, `OnBattlefield` included. Rules filter on
them with `With<>`/`Without<>` and never re-derive them. Keywords live only in
characteristics: a condition asks `rules::has_keyword(..)`, a rule body asks
`Rules::characteristics(..)`.

Static abilities apply live (CR 611.3a); effects from a resolving spell are
`ContinuousEffect` entities whose affected set is fixed at resolution (CR 611.2c).

One game event = one message stage; layers recompute after each event and inside the
117.5 priority loop. A Bevy frame means nothing in game terms.

Invariant: removing all derived components and re-running layers yields the same world.

Observers/hooks only maintain structural invariants, never CR rules (triggers, SBAs,
replacement effects), because observers fire immediately and break the simultaneity of
704.3 / 510.2 and the "triggers wait for priority" timing of 603.3.

**Why:** Bevy does the filtering, and a rule stays correct when a new card grants or
removes an ability (e.g. Jump: "Target creature gains flying until end of turn").

**How to apply:** when a rule needs a characteristic (power/toughness, types, keywords,
whether something is on the battlefield), read the derived component in the query filter,
never the source component in the body. Type markers exist only for objects on the
battlefield: a rule about a spell on the stack or a card elsewhere still reads `CardDefinition`.
A keyword that changes a rule needs no marker and is never named in a rule body: it is a rule change in
its keyword file's `abilities` (one file per keyword in `__keywords__/`), and `Rules::mods` reads current characteristics, so a granted keyword
works too. Pick the change by what the CR sentence does: "can't" vetoes an event (`Restrict`: indestructible
→ `Destroy`, hexproof → `BecomeTarget`); "may … anyway" waives a restriction (`Allow`/`AsThough`: haste, trample →
510.1c `ONLY_BLOCKERS`); "is considered ..." widens a definition (`Allow` on a `Definition`: deathtouch → `LETHAL_DAMAGE`). The rule asks
`answers.legal(..)` / `answers.defines(..)` / `answers.value::<V>(entity)`, a keyword question
travels as a `rules::has_keyword(..)` condition, never a `has_x: bool` parameter. Switching a
rule from a keyword read to a rule change fixes granted keywords: red first, with a real card that grants it.
If a rule about the battlefield needs a marker that doesn't exist yet, add it to the layers in its
own refactor commit, before the rule reads it: the struct in `cards/__basic__/components.rs` (+ re-export), a
`Has<..>` field in `CurrentMarkers`, a `sync_marker` call in `write_markers`, and its line in that file's
identity test. If reading the marker fixes a bug,
switching the rule to it is the red-first fix commit (`r510_4`: markers, then first strike granted by an effect).

A rule that grants an ability (§1, 305.6) supplies the data; the layers write the marker. No `__comprehensive_rules__`
system inserts a derived marker itself.

```rust
// Good
attackers: Query<(Entity, &cards::Controller), With<cards::Creature>>,

// Bad
attackers: Query<(Entity, &cards::Controller, &cards::CardDefinition)>
// ... in the body:
if !definition.type_line.types.contains(&cards::CardType::Creature) { continue; }
```

(The names above land in later phases; the example shows the target shape.)

### Smells

- Rule reads `definition.keywords` / `definition.types` / `effective_power_toughness` → read the derived marker / `EffectivePT`.
- `if !… { continue }` testing a component's presence or a zone → put it in the query filter.
- Insert/remove of a derived component outside layers → fix: move the write into `r613_1_layers`.
- An effect mutates characteristics directly instead of spawning a `ContinuousEffect` → fix: spawn the effect entity.
- A rule copies the zone-lookup query → fix: use the `ZoneLookup` SystemParam.
- An observer changes game state for a CR rule → fix: emit a message and let the rule system handle it.
- Reading a card that already left its zone through the live entity → fix: use LKI.
- A rule reads derived components where layers may be stale → fix: recompute layers first or read sources.

## 6. When a test is written

When a test is written: see `verdigris-testing` §4.

## 7. Card fixtures read like oracle text

Card fixtures, keyword files and definition files use the prelude and bare DSL names (`whenever`, `draw`, `creature()`, never `card_text::whenever`); filters, effects and
conditions combine with `&` / `|` / `!`, never with methods (RATIONALE §6, SMELLS).
Checklist before committing a fixture:

- Pronouns: oracle "you" → `YOU`, "that player"/"it" → the event role (§7).
- Replacements read `if … would … instead`, bare effect unless `may(..)` (§8).
- `card()` for any-zone cards, never tokens; `owned_by` off the battlefield (§9).
- No `RestrictionId` in a fixture; rule IDs via `RestrictionId::rule` (§10).
- Every line matches the printed oracle text; no extra abilities (§11).

## 8. Filter everywhere — generalize as much as possible (IMPORTANT)

Every place that says *what kind of object or player* takes a `logic::Filter` composed with
`&` / `|` / `!`. Never add a builder method, struct or enum variant that names one quality
(`.artifact()`, `.or_colored(..)`, `CreatureFilter { keywords }`, `AttacksAlone`). Counting,
controlling, casting and restricting all take a Filter too. A CR-defined term ("attacks alone")
is a definition, not a builder (§10).

```rust
// Good
THIS.cant_be(blocked()).except_by(creature() & (artifact() | black())).per(BLOCKERS)
THIS.cant_be(blocked()).except_by(creature() & (has(flying()) | has(reach()))).per(BLOCKERS)
DEFENDING_PLAYER.control(land() & subtype(SWAMP))
count(attacking() & creature()).is(exactly(1))        // "exactly one attacking creature"
YOU.cast(spell() & !creature())
green() & red()   /   green() | red()                 // both colors / either color

// Bad
creatures().artifact().or_colored(Color::Black)
creatures().with(flying::ID).or_with(reach::ID)
a_creature_you_control().attacks_alone()             // a definition: .provided(ATTACK_ALONE), §10
spells().noncreature()
```

**Why:** one small grammar reads like the Oracle text, and every new quality (a colour, a type,
a keyword, a count) works in every slot at once instead of growing one builder per slot.

**How to apply:** before adding a builder, check whether a Filter (plus `count`, `control`,
`has`) already says it. If a slot only takes a special struct, grow the slot to take a Filter.
A relational quality ("shares a color with X") is still one general Filter taking the other
object. Missing translation to Datalog is a reason to add the translation, not a special case.

## 9. Keywords: the fn is the keyword's name, the CR number is in the file name

`keywords/r702_31b_horsemanship.rs` exports `pub fn horsemanship() -> logic::Keyword`; the
doc comment quotes the CR rule(s) in the file name. Its `ID` is private. Everywhere else refers to
the keyword by calling it: `has(horsemanship())`, `.keyword(flying())`, never
`horsemanship::ID` and never a `r702_*` fn name. `keywords/mod.rs` re-exports the fn
(`pub use r702_31b_horsemanship::horsemanship;`); no wrapper fns in `card_text`.
A keyword file has no tests; a game test covers it, meaning the game test fails when that part of the keyword is removed.

**Why:** one name per keyword, reads like the card, and the compiler (private `ID`) stops
callers reaching for internals.

## 10. Definitions are logic units

A CR-defined term ("attacks", "attacks alone", "lethal damage") is a `logic::Definition` const in its
own file, `plugins/magic/vocabulary/src/definitions/<name>.rs`, used bare (`ATTACK_ALONE`, never
`definitions::ATTACK_ALONE` or `terms::…`). An event that a keyword's own rule (702.x) defines
sits in that keyword's file, below the keyword fn; every other definition in `definitions/`, one
per file. The linter doesn't check this, so the reviewer does. The file quotes the CR sentence and
writes the term's default meaning as the body of a `#[definition(..)]` fn — the macro writes the
`pub const` (with its `DefinitionId`) from that fn, built from other definitions and conditions,
starting from `events::X::happens()` and `.with_subject(..)` where the subject is not the event's
subject. List the const in `DEFINITIONS` (`constants.rs`) so the rule registry knows it.

```rust
// src/definitions/attacks_alone.rs
/// 506.5. A creature attacks alone if it’s the only creature declared as an attacker during the
/// declare attackers step.
#[definition("506.5/attack-alone")]
pub fn attack_alone() -> Definition<events::Attack> {
    ATTACK & count(attacking() & creature()).is(exactly(1))
}
```

- Triggers are subject-first: `subject.provided(definition)`. The definition says which event the
  trigger waits for (`ATTACK` → `Attack`), so no `.attacks()` is ever written. Every trigger
  rule calls `TriggerQueue::push_provided` for its event (`verdigris-vocabulary` §7).
- Definitions combine like Filters, with `&` / `|` / `!`, and mix with conditions.
- A card widens a definition with `counts_as`, filtered exactly as its Oracle text says. The widening
  holds only on the definition's own events (attacks alone during an attack, never during a block).

```rust
// Good
whenever(THIS.provided(ATTACK_ALONE), |_| THIS.get(pt!(+2, +0)))                        // Rogue Kavu
whenever((creature() & controlled_by(YOU)).provided(ATTACK_ALONE), |_| effect)          // exalted
whenever(THIS.provided((ATTACK_ALONE & OTHER_DEFINITION) | DEFINITION_2), |_| effect)
all(creature() & controlled_by(YOU) & attacking()).counts_as(ATTACK_ALONE) // "... are considered to attack alone"

// Bad
THIS.attacks().provided(ATTACK_ALONE)                       // .attacks() repeats what ATTACK_ALONE says
creature().attacks_alone()                                   // a builder per defined term
whenever(creature().provided(ATTACK & count(attacking() & creature()).is(exactly(1))), |_| ..) // the default inlined
terms::ATTACK_ALONE                                         // a domain prefix
all(creature() & controlled_by(YOU)).counts_as(ATTACK_ALONE) // Oracle says "attacking creatures"
```

**Why:** one name per CR term, defined once next to its CR quote; a card that changes what the term
means (`counts_as`) reaches every card that uses it, with no engine code.

## Adding rules here

Add a section per decision the user makes about how verdigris code should look: a one-line
rule, a Good/Bad example, and (if it is not obvious) a **Why**. Keep general Rust taste in
`lele-syntax-rs` SMELLS.md instead.
