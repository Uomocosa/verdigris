# SMELLS — card definitions and domains (verdigris-specific)

Extends the fleet `lele-syntax-rs` SMELLS; it does not replace it. Each smell shows the
bad shape, then the good shape.

**A card definition chaining `.keyword(..)` / `.whenever(..)` instead of `card!`.**
The chain hides the base/abilities split and invites logic between calls.

```rust
// Bad
cards::creature("Soul Warden", cost![W], pt!(1, 1)).whenever(another(creature()).provided(ENTER), |_| YOU.gain_life(1))
// Good
card! {
    cards::creature("Soul Warden", cost![W], pt!(1, 1));
    whenever(another(creature()).provided(ENTER), |_| YOU.gain_life(1)),
}
```

**A line inside `card!` over 100 chars.**
rustfmt does not format macro bodies, so long lines never get wrapped for you; split
one argument per line with trailing commas (as in
`crates/rule-engine/src/testing/cards/felidar_sovereign.rs:20`).

```rust
// Bad: one 100+ char line rustfmt will not split.
at(beginning_of(UPKEEP).of(YOU).if_(life().of(YOU).is(at_least(40))), |_| win_the_game()),
// Good
at(
    beginning_of(UPKEEP).of(YOU).if_(life().of(YOU).is(at_least(40))),
    |_| win_the_game(),
),
```

**Two abilities on one line, or abilities out of printed order.**
One ability per line in Oracle order keeps the definition checkable against the card.

```rust
// Bad
vigilance(), lifelink(),
// Good
vigilance(),
lifelink(),
```

**Logic inside `card!` (`if`, `let`, loops, `match`).**
The body is data only; branching belongs in the engine or a domain constructor.

```rust
// Bad
card! {
    cards::creature("Soul Warden", cost![W], pt!(1, 1));
    if lifegain { whenever(another(creature()).provided(ENTER), |_| YOU.gain_life(1)) },
}
// Good: pick the data before the block, or add a domain item.
card! {
    cards::creature("Soul Warden", cost![W], pt!(1, 1));
    whenever(another(creature()).provided(ENTER), |_| YOU.gain_life(1)),
}
```

**A new domain that near-duplicates an existing one.**
`timing` vs `turns`, or `keyword` vs `keywords`, splits one concept across two homes;
extend the existing domain instead.

```rust
// Bad: new `timing` domain next to `turns`.
timing::beginning_of(UPKEEP)
// Good
turns::beginning_of(UPKEEP)
```

**New test cards outside `src/testing/cards/`.**
Stray fixture locations make cards undiscoverable; every test card lives in
`crates/rule-engine/src/testing/cards/`.

**A test binding named for its role instead of the card it holds.**
`kept`, `buried`, `attacking`, `blocker`, `dead` say what the scenario expects, not which
permanent the test is about: the binding cannot be grepped by card, and it goes stale as soon as
the assertion changes. Keep the card name as the stem; add a suffix only to tell two of the same
card apart (`_1`/`_2`, `_opponent`, `_blocking`). The zone or the assertion already carries the
role.

```rust
// Bad: which Isamaru is which, and what happens when the assertion changes?
let [kept, buried] =
    game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
game.act(p1, actions::Action::ChooseLegendary(kept.into()));
assert!(game.player(p1).cards_in(GRAVEYARD).has(buried));
// Good
let [isamaru_1, isamaru_2] =
    game.player(p1).cards_in(BATTLEFIELD).exactly::<2>(ISAMARU_HOUND_OF_KONDA)?;
game.act(p1, actions::Action::ChooseLegendary(isamaru_1.into()));
assert!(game.player(p1).cards_in(GRAVEYARD).has(isamaru_2));
```

Also good: `bolt`, `bolt_opponent`, `rats_1`, `bears_blocking`. Not a card, so the role stays:
`let [p1, p2] = ..`, `let zone = game.zone_entity(..)`.

**A field or ability variant with no CR counterpart.**
A `CardDefinition` field or an `Ability`/`StaticAbility` variant that neither appears on the
printed card nor belongs to a CR rule is a second source of truth: it must be kept in sync with
the text box, and nothing in the type says which rule owns it. `does_enter_tapped: bool`
duplicates "enters tapped" (614.1c); `aura: Option<Effect>` duplicates "Enchant creature" plus a
continuous ability on the enchanted object (702.5, 303.4); a separate `keywords` vec duplicates
the text box; `Keyword` as its own `Ability` category puts a 702 ability outside 113.3; a
"keyword" absent from CR 702 is just an effect with a misleading name. Parallel bools on one
axis of `Filter` (`is_this_object`, `is_enchanted_object`) also belong here: they make
impossible combinations representable.

```rust
// Bad — fields that repeat the card text or invent categories
struct CardDefinition {
    name: cards::CardName,
    does_enter_tapped: bool,
    aura: Option<effects::Effect>,
    keywords: Vec<keywords::StaticKeyword>,
}

// Good — one text box, each line an ability in its CR 113.3 category
card! {
    cards::CardDefinition::from_enchantment("Holy Strength", cost![W])
        .subtype(cards::EnchantmentType::Aura.into());
    enchant(creature()),               // 702.5, a static ability
    statics::enchanted().get(pt!(1, 2)), // 303.4, a continuous ability
}
```

**Fix:** model it as a type-line entry (a supertype or subtype under 205), or as an `Ability` of
the right CR 113.3 category — `StaticAbility::Keyword`, `StaticAbility::Replacement` or
`StaticAbility::Continuous`. For filter flags on one axis, use one enum-valued field such as
`object: Option<effects::ObjectRelation>` instead of parallel bools.

**Domain prefixes in a card fixture.**
The testing prelude already carries the domains (RATIONALE §6); a prefix in a fixture is
noise. The only prefix left is `cards::` on the card builder.

```rust
// Bad
statics::all(creature() & controlled_by(YOU)).gain(keywords::vigilance()),
// Good
all(creature() & controlled_by(YOU)).gain(vigilance()),
```

**Word combinators on filters, effects or conditions.**
Filters, effects and conditions combine with `&` `|` `!`, never with methods; words read
like engine code, not card text.

```rust
// Bad
all(creature().and(controlled_by(YOU)).and(not(token()))).gain(vigilance()),
// Good
all(creature() & controlled_by(YOU) & !token()).gain(vigilance()),
```

**A `let` that hides oracle wording.**
Binding a repeated condition gives it a name the card never uses; repeat the condition
the way the oracle text repeats it (as in
`crates/rule-engine/src/testing/cards/always_watching.rs:8-9`).

```rust
// Bad
let nontoken = !token();
all(creature() & controlled_by(YOU) & nontoken).get(pt!(1, 1)),
all(creature() & controlled_by(YOU) & nontoken).gain(vigilance()),
// Good
all(creature() & controlled_by(YOU) & !token()).get(pt!(1, 1)),
all(creature() & controlled_by(YOU) & !token()).gain(vigilance()),
```

**The old four-argument `instead`.**
Replacement effects read as one sentence now (RATIONALE §8); the positional
`instead(event, holder, cond, vec![..])` hid which part was which.

```rust
// Bad
all(player()).instead(Draw, Draw::PLAYER, cond, vec![lose_life]),
// Good
if_a_player().would(DRAW).if_(cond).instead(Draw::PLAYER.lose_life(Draw::AMOUNT)),
```

**`controlled_by` for a graveyard owner.**
Outside the battlefield a card has an owner, not a controller (RATIONALE §9, CR
400.3); asking who controls it names the wrong player.

```rust
// Bad
if_(card() & controlled_by(OPPONENT)).would(PUT_INTO_GRAVEYARD)
    .instead(events::MoveToZone::OBJECT.exile()),
// Good
if_(card() & owned_by(OPPONENT)).would(PUT_INTO_GRAVEYARD)
    .instead(events::MoveToZone::OBJECT.exile()),
```

**`player() & controlled_by(OPPONENT)`: players have no controller.**
Only objects on the stack or on the battlefield have a controller (109.4); “an
opponent” is a player relation (102.2–102.3), not control, and “a player” is
`PLAYER`. The new condition answers “is one of these players” for a player subject;
whether an object is controlled by one of them stays `controlled_by(…)` on the object.

```rust
// Bad
target(1, player() & controlled_by(OPPONENT)).lose_life(3)
// Good
target(1, OPPONENT).lose_life(3)
```

**A hand-written `RestrictionId` in a fixture.**
`card!` derives `card/kind/event` from the module and the `cant`/`restriction` call
(RATIONALE §10); a literal ID repeats that and drifts from it.

```rust
// Bad
all(creature() & controlled_by(YOU)).cant::<Destroy>(
    Destroy::PERMANENT,
    RestrictionId("test/test-safe-haven"),
),
// Good
all(creature() & controlled_by(YOU)).cant::<Destroy>(Destroy::PERMANENT),
```

**An ability the oracle text lacks.**
Every fixture line matches a printed line (RATIONALE §11); an extra ability grants
the card something it never had.

```rust
// Bad: Laboratory Maniac does not begin the game on the battlefield.
card! {
    cards::creature("Laboratory Maniac", cost![2, U], pt!(2, 2));
    begin_the_game_with_it_on_the_battlefield(),
    if_you().would(DRAW_FROM_EMPTY_LIBRARY).instead(YOU.win_the_game()),
}
// Good
card! {
    cards::creature("Laboratory Maniac", cost![2, U], pt!(2, 2));
    if_you().would(DRAW_FROM_EMPTY_LIBRARY).instead(YOU.win_the_game()),
}
```

**A builder that names one quality of a filter.**
A method, struct or variant like `.artifact()`, `.or_colored(..)`, `CreatureFilter`,
`attacks_alone()` or `spells().noncreature()` grows one slot instead of the shared grammar
(SKILL §8). Take a `logic::Filter` and compose it; a CR-defined term is a definition (SKILL §10).

```rust
// Bad
THIS.cant_be(blocked()).except_by(creatures().with(flying::ID).or_with(reach::ID))
// Good
THIS.cant_be(blocked()).except_by(creature() & (has(flying()) | has(reach())))
```

**Reaching into a keyword's module.**
`horsemanship::ID` or `r702_31b_horsemanship()` outside its own file; call `horsemanship()`
(SKILL §9).

**A CR-defined term spelled out in card text, or reached through a builder.**
"Attacks alone", "attacks", "lethal damage" are definitions (`verdigris-style` §10): one const per
file under `src/definitions/` (or below the keyword fn when the keyword's own 702.x rule defines
it), used bare, its meaning in that file's `#[definition]` fn.

```rust
// Bad
(creature() & controlled_by(YOU)).attacks().provided(count(attacking() & creature()).is(exactly(1)))
THIS.attacks_alone()
terms::ATTACK_ALONE
// Good
(creature() & controlled_by(YOU)).provided(ATTACK_ALONE)
THIS.provided(ATTACK_ALONE)
ATTACK_ALONE
```

**Something new built where existing pieces could be reused.**
In general: if a behaviour can be expressed by combining definitions, consts, structs, builders,
filters, conditions or effects that already exist, reuse them. Use `&` / `|` / `!`, `count(..)`,
`.of(..)`, `Amount` arithmetic, existing role handles and so on. Do not add a new definition,
const, variant, field or builder. A new piece is justified only when the composition would be
wrong by the CR (timing, zones, who chooses) or impossible in the current syntax. Say which one,
in one line, where you add it. The `&` case below is the most common instance.

```rust
// Bad: a new variant for something count + comparison already say
terms::Amount::BlockersBeyondFirst
// Good: reuse (rampage)
count(creature_blocking(THIS)) - 1
```

**A compound trigger hand-written instead of `&`, or `&` that changes the CR timing.**
Definitions compose: `Definition & Definition`, `Definition & Condition`, `!Definition`
(`plugins/magic/vocabulary/src/logic/definition.rs:101-122`). If the Oracle phrase is a conjunction of
terms that hold at the SAME event, write it with `&`. Add a new named definition only when the CR
defines the whole phrase as one term with its own timing. When you keep or propose such a name
instead of `&`, quote that CR rule and say in one line why `&` would be wrong.

```rust
// Good: "deals combat damage to a player" is one event plus a condition on its recipient
THIS.provided(DEAL_COMBAT_DAMAGE & player().of(recipient()))
// Good: "attacks with another creature with greater power" is the attack event plus a count
THIS.provided(ATTACK & count(another(creature()) & attacking() & power().is(greater_than(power().of(THIS)))).is(at_least(1)))
// Good, named on purpose: 509.3g defines "attacks and isn't blocked" as its own trigger. It fires
// when no blockers are declared, even for a creature put onto the battlefield attacking, so it
// cannot be `ATTACK & …`: ATTACK (508.3a) is the declare-attackers event and needs a
// declaration. Same for ATTACK_ALONE (506.5).
THIS.provided(ATTACKING & ISNT_BLOCKED)
// Bad: a new definition for a phrase that is just two existing pieces at one event
THIS.provided(DEAL_COMBAT_DAMAGE_TO_A_PLAYER)
```

**`.into()`, `ArgRef::from(..)` or a type-annotated `let` in card text.**
Card text reads like the printed card; conversions are the builder's job. A builder parameter takes
`impl Into<X>`, so the call site passes the Oracle word as is.

```rust
// Bad
let phyrexian_germ_token: fn() -> logic::CardDefinition = germ_token;
create(1, phyrexian_germ_token.into())
put(terms::ArgRef::from(THIS))
// Good: create(count, token), put(impl Into<logic::PutObject>)
create(1, germ_token)
put(THIS)
```

**A reference turned into a target.**
Only the word "target" makes a spell or ability targeted (115.1d). "Exile it", "sacrifice it",
"destroy that creature" name a particular object and target nothing. An object reference goes in
`effect.object`; only `target(..)` fills `effect.target`. A reference stored as a target makes
603.3d remove a triggered ability that has "no legal target" (unearth's delayed exile, 2026-12-06).

```rust
// Bad: From<ArgRef> for Target turns "it" into "target it"
exile(logic::Target::from(it))
// Good: builders take impl Into<logic::EffectSubject>; a reference stays a reference
exile(it)
exile(target(1, creature()))
```

**A token defined again in another test card.**
A token that a keyword creates (Germ, Rebel, Hero, Servo, Spirit, Warrior, Fish, Food,
Octopus, ...) lives once in `plugins/magic/vocabulary/src/tokens/`, one `fn` per file named as the
card says, re-exported by the prelude, so no production code imports `crate::testing`. A token
that only test cards create lives in `plugins/magic/vocabulary/src/testing/tokens/` instead; its
`ReferenceCard` points at the `tokens/` fn when the token came from a keyword. The parser
still builds each token from the card's own text: a printed card states every characteristic
of its token.

**A move that leaves out the zone the Oracle names.**
"Return this card from your graveyard to the battlefield" names the source zone; write it. The move
then does nothing if the object is no longer there when it resolves (400.7). This is separate from
an activated ability's `.from(zone)`, which says where the ability functions (113.6).

```rust
// Bad
put(THIS).into(BATTLEFIELD.under(OWNER))
// Good
put(THIS).from(GRAVEYARD).into(BATTLEFIELD.under(OWNER))
```

**A second verb for "several of them".**
`exile(..)` / `sacrifice(..)` already take several objects (the tokens a `create(..)`
returns, named by the bare value), so a plural twin verb records the same action in a
second shape (RATIONALE §17).

```rust
// Bad
create(1, token).then(|created| exile_objects(created.tokens()))
// Good
create(1, token).then(|created| exile(created))
```

**A fix from a guess, or logging thrown away.**
A system reordered, a schedule moved or a condition changed "to see if it goes green", without a log that shows
what the engine read and decided. Also: `dbg!`/`println!` added to debug, then deleted before the commit, so the
next failure starts blind again (Z5b, 2026-12-06: four attempts, each with temporary prints, none kept).

```rust
// Bad: temporary, removed after the run
dbg!(queue.len());
// Good: permanent, off by default, names the rule and the decision
bevy::log::trace!(target: "verdigris::603.2", ?source, ?event, matched_event, matched_subject, "trigger check");
```
**Fix:** log first (trace/debug, at the deciding systems), run once with `RUST_LOG`, read it, then fix the cause
by the CR rule it names; keep the log.

**An inline definition.**
`events::X::happens()` standing alone as a definition in a keyword or card body, or raw event conditions bound to a `let` or passed inline there, instead of named pieces combined with `&`. A CR-defined term built this way has no `DefinitionId`, so a rule change can't target it and logs can't name it (RATIONALE #15).

```rust
// Bad — plugins/magic/vocabulary/src/keywords/r702_63a_vanishing.rs:38-41 (before 2026-12-08)
let last_time_counter_removed: logic::Definition<events::RemoveCounters> =
    events::RemoveCounters::happens()
        & events::RemoveCounters::KIND.is_counter(TIME)
        & counters(TIME).of(events::RemoveCounters::RECIPIENT).is(exactly(0));
when(THIS.provided(last_time_counter_removed), |_| sacrifice(THIS))

// Good — the keyword names the definition; its meaning lives in definitions/ (or below the keyword fn)
when(THIS.provided(last_counter_removed(TIME)), |_| sacrifice(THIS))
```
**Fix:** a CR-defined term becomes a named definition written with `#[definition(..)]` in `definitions/<name>.rs` (or below the keyword fn when the keyword's own 702.x rule defines it); anything else is composed from named pieces with `&` (RATIONALE #15).

**A named helper for words no card prints.**
`was_kicked` and `was_bargained` name printed Oracle words (702.33d, 702.166b); a helper
for unprinted words (`was_prowled`, `was_awakened`) is a second syntax for
`cost_of(ID).was_paid()` (RATIONALE §17).

```rust
// Bad: no card prints “was prowled” (702.76a prints the cost condition itself)
when(THIS.provided(ENTER).if_(was_prowled()), |_| draw(1))
// Good
when(THIS.provided(ENTER).if_(cost_of(ID).was_paid()), |_| draw(1))
```

**“Linked” for anything but linked abilities (607).**
Haunting (702.55b) and encoding (702.99b) relate two objects; they are not linked
abilities. The relation is `related_to`.

```rust
// Bad: “linked” names 607’s two abilities of one object
all(permanent() & linked_to(ENCODED, THIS)).gain(granted)
// Good
all(permanent() & related_to(ENCODED, THIS)).gain(granted)
```

**A parameter named after its Rust type instead of the CR’s bracket word.**
“[Cost]” is `cost`, “[quality]” is `quality` (702.82c); `mana` and `filter` name the
Rust types (`logic::Mana`, `logic::Filter`) and drift from the printed text.

```rust
// Bad
pub fn warp(mana: logic::Mana) -> logic::Keyword
// Good
pub fn warp(cost: logic::Mana) -> logic::Keyword
```

**Engine words in card text.**
`has::<Blocked>()`, `ArgRef::from(..)` for “it”: card text writes the Oracle words
(`unblocked()`, `THIS`, the role itself, RATIONALE §7).

```rust
// Bad: the component, not the printed words
creature() & controlled_by(YOU) & attacking() & !logic::Filter::from_condition(has::<Blocked>())
// Good
creature() & controlled_by(YOU) & unblocked()
(instant() | sorcery()).of(THIS)
```

Inside a cast permission (`may_be_cast_from(..)`) `THIS` does not resolve today, so the
spell being cast is the one place `spell_being_cast()` is the card's word (flashback,
702.34a): `THIS.may_be_cast_from(GRAVEYARD).if_(spell_being_cast().is_a(instant() | sorcery()))`.
Outside a cast permission, `THIS` is the word, as above.
