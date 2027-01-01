---
name: verdigris-vocabulary
description: Use before adding or reviewing ANY card, card effect, keyword, trigger, static ability, replacement or rule-changing card in verdigris. The workflow for writing new text by mixing the existing building blocks (events, definitions, filters, conditions, effects, rule changes) and the decision rules for when a NEW block is allowed. Read before verdigris-style §8/§10 and verdigris-rules-style CHANGEABLE_RULES.
---

# verdigris-vocabulary

Card text is written by **mixing a small set of general building blocks**. A new card, keyword or
rule almost never needs a new helper: it needs the right blocks combined. This skill lists the
blocks, says which Oracle words map to which block, and says when (rarely) a new block is allowed.

Load with `verdigris-style` (code style, §8 Filter, §10 Definitions) and `verdigris-rules-style`
(`references/CHANGEABLE_RULES.md`: the event pipeline). When this file and the linter disagree, the
linter wins; when it disagrees with the CR, the CR wins (`verdigris-style` §1).

## 0. Model the real game (IMPORTANT)

Every change and every new block mirrors how the Comprehensive Rules and the printed cards describe
the game, as closely as possible. When the CR names a state change, a term or a moment, the code has
exactly that thing under the CR's name, and a card is written with its own Oracle words.

- **Follow the CR's own model, not a shortcut that happens to work today.** Example: 509.3a says
  "blocks" triggers once per combat, 509.3b says "blocks a creature" triggers once per attacking
  creature, 509.3c says "becomes blocked" triggers once per combat. The CR explains why: they are
  three different state changes (509.1g "becomes a blocking creature", the declaration of each
  blocker, 509.1h "becomes a blocked / unblocked creature"). So the code has three events
  (`BecomeBlocking`, `DeclareBlocker`, `BecomeBlocked` / `BecomeUnblocked`) and three definitions on
  them, not one event plus a "fire once" set in a trigger rule. Effects that make a creature block
  then trigger correctly for free.
- **One printed ability = one ability in code.** Chub Toad "blocks or becomes blocked" is
  `THIS.provided(BLOCK | BECOME_BLOCKED)`, not two abilities.
- **Name things with the CR's words** (`ATTACK_ALONE`, `BecomeBlocked`, `CAST` for 601.2i "the
  spell becomes cast"), never with an engine word.
- **Before designing, do the rules check (§3 step 1, MANDATORY).** Never model from memory or
  from the card text alone. If the simple design and the CR disagree, follow the CR or ask
  (`verdigris-style` §1).

- **Card text uses bare words.** Fixtures, keyword files and definition files start with
  `use crate::prelude::*;` and write `whenever`, `draw`, `creature()`, `DEFENDING_PLAYER`, never
  `card_text::whenever` (lele.toml `glob_import` allows the prelude there).

## 0b. Syntax preferences (user-decided, 2026-12-04)

1. **First-person verbs, always.** Methods and builders use the base form: `.lose_life(n)`,
   `.sacrifice(one(creature()))`, `.get(..)`, `.deal(..)`, `.gain_life(..)`. Never `.loses_life`/`.sacrifices`.
2. **General over specific.** One shared piece beats several specific ones: every "keyword N"
   uses `terms::KeywordAmount(N)` (no `BushidoN`); zone moves use `put(x).into(ZONE)`.
   A keyword-only type or verb is a smell (§6).
3. **"Return" is `put`.** "Return" is not a CR term (not in 701, no glossary); it is a zone
   change. `put(x).into(BATTLEFIELD)`, plus `.under(OWNER)` for 610.3c. "Is returned to a hand"
   triggers are zone-change definitions.
4. **Build a fix only when a test goes red without it.** Proposed helpers are hypotheses.
5. **References are named values, never global "that" constants** (`THAT_CREATURE` was removed
   2026-12-04):
   - a target is the value `target(..)` returns: `let victim = target(1, creature());` then
     reuse `victim` (each `target(..)` is its own target, in written order, 601.2c);
   - a role of the trigger event is a closure argument:
     `whenever((creature() & !with(flanking())).provided(BLOCK_A_CREATURE & is(THIS).of(BLOCKED_CREATURE)), |block| block.blocker().get(pt!(-1, -1)))`
     (flanking); accessors (`.attacker()`, `.blocker()`) exist only for the event's real roles;
   - nested abilities (delayed, reflexive 603.12, `for_each`) capture outer values as plain Rust
     variables;
   - closures run once when the card is built, with symbolic handles; the card stays data;
   - `whenever` / `when` / `at` ALWAYS take a closure; write `|_|` when no role is used:
     `whenever(YOU.cast(spell() & !CREATURE), |_| THIS.get(pt!(+1, +1)))`;
   - `Definition<E> & condition` keeps the event roles; `|` of different events erases them (`|_|` only);
   - event roles are NOT targets (hexproof, ward and 608.2b apply only to targets): keep them
     separate types.
6. **Multiply instead of `for_each`** when a number scales with a count:
   `THIS.costs_less(cost![1] * count(OPPONENT))` (undaunted).

## 1. The building blocks

| Block | What it is | Where it lives | Combines with |
|---|---|---|---|
| **Event** | A CR game action, a struct whose named `#[arg]`s are its roles (`Attack { attacker, player }`). Announced `Attempt<E>` → `Resolve<E>` → `Did<E>`. | `plugins/magic/vocabulary/src/events/` | its roles (`Attack::ATTACKER`) in conditions and holders |
| **Definition** | A CR-defined term or trigger word, a `logic::Definition` const with its default meaning. | `plugins/magic/vocabulary/src/definitions/` (one per file); an event a keyword's own rule (702.x) defines sits in that keyword's file, below the keyword fn (`verdigris-style` §10) | `&` `|` `!`, conditions; `subject.provided(..)`, `counts_as(..)` |
| **Filter** | A quality of an object or player (`creature()`, `controlled_by(YOU)`, `attacking()`). | `logic::Filter`, `card_text/filters.rs` | `&` `|` `!`; every "which objects" slot |
| **Condition** | A question about game state (`count(..).is(..)`, `has::<C>()`, `life().of(YOU).is(..)`, `.of(role)`). | `logic::Condition`, `card_text/conditions.rs` | `&` `|` `!`; `as_long_as`, `if_`, `when`, inside definitions |
| **Role** | A pronoun of the text: `THIS`, `YOU`, `OPPONENT`, `DEFENDING_PLAYER`, an event's `ArgId`; in a trigger, the closure's role handle (`|attack| attack.attacker()`). `YOU`/`THIS` are the card words (`logic::You`/`terms::This`); what they become (`ArgRef`, `Subject`, `Filter`, `Controllers`) comes from their `From` impls, never a second constant. | constants, `terms/arg_ref.rs` (`DEFENDING_PLAYER`) | `.of(role)`, `.get(..)`, `.control(filter)` |
| **Effect** | What a spell or ability does once (`draw(1)`, `destroy(target(1, creature()))`, `THIS.get(pt!(+1, +1))`). | `card_text/effects.rs`, `logic::Effect` | `&` (several effects), durations, targets |
| **Static** | A group change with no time word is a static ability (611.3b); with a time word (`.until_end_of_turn()`, `.for_the_rest_of_the_game()`) the same words are an Effect (611.2a) — time decides, `all`/`each` are synonyms. | `logic::ObjectsGroup` / `logic::PlayersGroup`, `mtds/objects_group/` | any Filter, `.as_long_as(condition)` |
| **Rule change** | `RuleChange { target, change }`: a card changing a rule (can't, may, instead, also, skip, counts as, quantities). | `CHANGEABLE_RULES.md` §1 | targets: event, restriction, definition, result, value |
| **Keyword** | A named bundle of the above, one file per CR keyword. | `plugins/magic/vocabulary/src/keywords/r702_*.rs` | `.keyword(flying())`, `has(flying())` |
| **Special action** | 116.1: taken with priority, doesn’t use the stack (116.2f–k today). Written in the keyword: `special_action(cost, effect)`. | `terms::SpecialAction`, `card_text::special_action` | `.only_if(..)`, `.functions_in(..)`, `exile(THIS).becoming(..)` on its effect |

## 2. Oracle words → blocks

Read the printed sentence, then pick the block for each phrase. Same words, same block, always.

| Oracle phrase | Block | Shape |
|---|---|---|
| "Whenever / When [subject] [trigger word]" | trigger = Filter subject + Definition | `whenever(subject.provided(DEFINITION), |_| effect)` |
| "a creature you control", "nonblack", "with flying" | Filter | `creature() & controlled_by(YOU)`, `!black()`, `has(flying())` |
| "attacks", "attacks alone", "lethal damage" | Definition | `ATTACK`, `ATTACK_ALONE`, `LETHAL_DAMAGE` |
| "as long as defending player controls an Island", "as long as you have 30 or more life" | Condition | `DEFENDING_PLAYER.control(land() & subtype(ISLAND))`, `life().of(YOU).is(terms::Value(30).or_more())` |
| "At the beginning of your upkeep" | step moment | `at(beginning_of(UPKEEP).of(YOU), |_| effect)` |
| "if [condition]" after a trigger (603.4) | intervening if | `event.if_(condition)` |
| "[creatures ...] get +1/+1 / have flying" | Static (no time word) or Effect (time word) | `all(filter).get(pt!(1, 1))`, `all(filter).gain(flying())` |
| "can't [verb]" | rule change `Restrict` | `THIS.cant_be(blocked()).except_by(filter)`, `all(filter).cant::<E>(role)` |
| "can [verb] as though ..." / "may ... anyway" | `AsThough` / `Allow` | `THIS.ignores(restriction).if_(..)`, `all(..).as_though(..)` |
| "is considered to ..." / "counts as ..." | widen a Definition | `THIS.counts_as(LETHAL_DAMAGE).if_(..)`, `all(filter).counts_as(ATTACK_ALONE)` |
| "If ... would ..., ... instead" | `Instead` | `if_you().would(DRAW).instead(..)` (Thought Reflection) |
| "enters tapped", "enters with N counters" | 614.1c `Modify` | `statics::enter_tapped()`, `statics::enters_with(amount)` |
| "enter tapped and attacking [player]" (702.181a, 702.116a, 702.49a, 508.4) | Effect modifier on the entry verb | `create(n, token).tapped().attacking(player)`, `put(THIS).from(HAND).tapped().attacking(DEFENDING_PLAYER).into(BATTLEFIELD.under(OWNER))` |
| "for each [players], [effect]" (702.116a, 702.141a) | Effect | `for_each(OPPONENT, \|player\| ..)`; inside, the round's player is the closure argument; a `then` after it sees every object created in all rounds |
| "[Objects] enter tapped" | 614.1d `Modify` | `all(filter).enter_tapped()` |
| "its total cost is reduced by the sacrificed/tapped permanent's power / mana value / mana cost" (702.119a, 702.48a, 702.180a) | Reduction | `THIS.costs_less(paid_with(ID).power())`, `.mana_value()`, `.mana_cost()`: the object chosen for that cost's part, read when the cost answer is taken (601.2h) |
| "can't enter the battlefield" | rule change `Restrict` | `all(filter).cant::<MoveToZone>(enter_the_battlefield())` |
| "..., and also / additionally" | `Hook` | `THIS.provided(DEAL_DAMAGE).also(|damage| ..)` |
| "doesn't [verb]", "you don't lose ..." | `Skip` | `THIS.doesnt(tap()).when_caused_by(attack())` |
| "maximum hand size", "one additional land" | value rule | `all(..).no_maximum_hand_size()`, `all(..).play_additional_lands(1)` |
| "target creature", "each opponent" | target / roles | `target(1, creature())`, `all(OPPONENT)` |
| "destroy all/each [objects]" (608.2f) | Effect on a group | `destroy(all(creature()))` / `destroy(each(creature()))`: `all` and `each` are synonyms there; the card's printed word chooses |
| "an opponent" (102.2, 102.3) | Filter (one of these players) | `OPPONENT`: `target(1, OPPONENT)`, `recipient().is_a(OPPONENT)`, `OPPONENT.provided(..)`. Never `player() & controlled_by(OPPONENT)` — players have no controller (109.4) |
| "a player" | Filter (one of these players) | `PLAYER`: `target(1, PLAYER)`, `recipient().is_a(PLAYER)`, `PLAYER.provided(..)`, `PLAYER | planeswalker()` |
| "you could begin to cast this card" (702.62a) | Condition (cast timing) | `could_begin_to_cast()` — 117.1a timing with waivers (flash, “cast as though it had flash”); 702.62c prohibitions are judged by the suspend legality, not by this atom |
| "something that happened this turn / this combat" | Condition (history) | `happened(who.provided(EVENT)).within(THIS_TURN)`, `.within(THIS_COMBAT)` (sugar: `.this_turn()`, `.this_combat()` — same data); `.count()` after it for "how many" (`happened(permanent().provided(DIE)).within(THIS_TURN).count()`, 700.4) |
| "as that [keyword] ability resolves" / "as the direct result of a [keyword] ability" | Condition (cause) | `by_ability(EXPLOIT)` (702.110b, 702.72c): the event's `cause` is the resolving keyword ability's id (608.2); a resolving spell or non-keyword ability writes the general resolution cause instead |
| "you may [effect]" (603.5, 608.2d) | optional effect | `YOU.may(effect)` — Goblin Arsonist: "you may have it deal 1 damage to any target" |
| "return .. to its owner's hand" (400.6; "return" is not a CR term) | CostOrEffect (`put`) | `put(x).into(HAND.of(OWNER))` as an effect and as a cost — ninjutsu's cost (702.49a), dash's delayed trigger (702.109a); the position decides (RATIONALE §18) |
| "exile / sacrifice [those objects]" (701.13a, 701.21a) | CostOrEffect of several objects | `create(..).then(\|tokens\| sacrifice(tokens))`, `exile(tokens)`: the bare created-objects value, one verb for one or several objects |
| "exile it haunting / encoded on [object]" (702.55b, 702.99b: a relationship between two objects, not linked abilities, 607) | Effect + Condition (`related_to`) | `exile(it).related_to(target(1, creature()), HAUNTING)`, `created.related_to(chosen.object(), ENCODED)`; asked as `permanent() & related_to(ENCODED, THIS)` |

One idea = one word, two ideas = `&` with the constant (`spell() & CREATURE`, `permanent() & LEGENDARY`, `creature() & !black()`; the constant adds only the type, never a zone) — `.in_zone(..)` only when the card names a zone (109.2a).

Every card word exists once, the short word (`tapped()`, `permanent()`, `controlled_by(YOU)`, …), used everywhere — in cards and in engine code (`!tapped()`, not `has::<Tapped>()`). `has::<C>()` / `points_to::<C>(..)` live inside such a word's definition, and where no word exists yet.

| Case | What to do | Example |
|---|---|---|
| The same constant is needed in a second place | re-export it by name (`pub use`, never `*`), no second `const` | `datalog::OWNER` |
| One idea in several forms | one constant, plus the `From` impls its other forms need | `YOU` |
| Two different ideas | two names | `MUTATE` (the keyword), `MUTATES` (the event) |

An event named like a keyword takes the card's phrase (`EXPLOITS_A_CREATURE`), and a question to a player starts with `CHOOSE_`.

Card text follows the **current Oracle text** only, not an older printing: Ajani's Pridemate's current
text has no "may", so its ability is not written with `YOU.may(..)`. The optional effect's choice and
its "no" behaviour are in `verdigris-rules-style` §19.

## 3. The workflow

For every new card, keyword or rule:

1. **Rules check (mandatory, before any design or code).** Search
   `docs/MagicCompRules-20250919.txt` and quote, in the plan:
   - **the owning rule** and every sub-rule of it (702.83a *and* 702.83b; 509.3a–g, not one letter);
   - **its definitions**: the glossary entry and every "See rule ..." it points to (700.4 "dies",
     glossary "Combat Damage", 506.5 "attacks alone");
   - **the rules that change it**: replacement effects (614, esp. 614.6 "If an event is replaced, it
     never happens"), look-back triggers (603.10), layers (613), removal from combat (506.4),
     control changes, "triggers only once" (603.2c), copies, multiplayer (800s);
   - **interacting cards**: the fixtures that touch the same event or term, plus real cards that
     replace, prevent, copy or "count as" it (e.g. `DIE` + Leyline of the Void: exiled instead, so
     it left the battlefield but never died). For each one, decide: a test now (red first if it
     changes behaviour), or record it as AGENTS rule 12 says;
   - **the online rulings** for the keyword and for every card used in a test (`scryfall` skill), with link and date. The
     rules document wins over a ruling. None found: say where you looked.
   Then quote the card's Oracle text and find the CR rule that owns the behaviour (`verdigris-style` §1).
   Rules questions (how an MTG rule works, current Oracle text) are never asked to the user: settle them from `docs/MagicCompRules-20250919.txt` or online (Scryfall / Gatherer rulings; query Scryfall only as the `scryfall` skill says), cite the rule or source, and continue. Only design/naming choices go to the user.
2. **Split the sentence into phrases** and map each phrase with §2.
3. **Write it with existing blocks first.** Search before adding:
   `src/definitions/`, `card_text/filters.rs`, `card_text/conditions.rs`, `card_text/effects.rs`,
   `terms/all.rs`, `terms/this.rs`, `src/events/`. Compose two blocks before adding one.
4. **Only if a phrase can't be written**, add the smallest missing block, chosen with §4. Add it
   in its own file, quoting the CR, with its `test_usage`.
5. **Engine last.** A new block only needs engine code when it is a new *kind* of thing (a new
   event the pipeline must announce, a new `Condition` atom `eval` must answer, a trigger moment no
   trigger rule reads yet). Never special-case a card in a rule — a converted rule function or a
   still-in-engine system (`verdigris-convert-rule` point 7).
6. **Red first** (`verdigris-style` §6): extend an existing test with the new card, see it fail
   for the right reason, then make it pass.
7. **Report** any new block (event, definition, filter atom, condition atom, builder) so the user
   can review the vocabulary growing.

## 4. When a NEW block is allowed

Ask in this order; stop at the first "yes".

1. **Is it a game action** a card could stop, replace or trigger on (draw, attack, deal damage)?
   → a new **Event** (`CHANGEABLE_RULES` §3, shape rules §6: CR verb, plural, no derivable field,
   `cause`). Never an event for one case of a verb (`PlayLand` → `Play` + `land()` filter).
2. **Is it a term the CR defines, or a trigger word** ("dies", "blocks", "attacks alone", "combat
   damage"), used as a trigger moment or something a card says "counts as"?
   → a new **Definition** (`verdigris-style` §10): one file, CR quote, a `#[definition(..)]` fn
   built from events (`events::E::happens()`, `.with_subject(..)` where the subject is not the
   event's subject), other definitions and conditions.
3. **Is it a new quality of an object or player** (a characteristic, a status, a zone) that no
   filter atom can say? → a new **Filter atom** (one quality, never a combination).
4. **Is it a new kind of question** about game state that no condition atom answers?
   → a new **Condition** variant (plus its `eval` arm and its Datalog translation or `unsupported`).
5. **Is it a new thing a spell does** (a new verb on the stack)? → a new **Effect** that announces
   the matching Event; the event's `__comprehensive_rules__` system performs it.
6. **Is it a new way a card changes a rule?** → first try an existing `Change`
   (`Restrict`, `AsThough`, `Allow`, `Instead`, `Hook`, `Skip`, `Perform`, values). A new `Change`
   variant needs the user's go.
7. **Is it a CR keyword?** → a keyword file whose `abilities()` uses only blocks 1–6. A keyword with
   abilities is written as one `pub fn` under `#[keyword("CR id")]` (`plugins/magic/vocabulary/src/keywords/r702_67a_fortify.rs`):
   the body is its abilities, separated by `;`, with `let` lines allowed before them; the macro builds the
   abilities when the keyword is written (a keyword is plain data: id, abilities, redundant flag) and writes
   the named constant beside the fn (`pub const FLYING: terms::KeywordId`). A keyword that is only named is
   its constant — `with(FLYING)`, `!with(SHADOW)`, `.except(BACKUP)`, `X.has(FLYING)` — and a keyword that
   is given stays a call (`gain(haste())`, `.keyword(flying())`).
   `#[keyword(ID)]` uses a const written by hand; `#[keyword("CR id", no_const)]` writes no
   constant, for a keyword whose id no code names (solved, infinity), so the name stays free for its
   other idea (the `SOLVED` designation, the `INFINITY` artifact type). A keyword whose
   parameter is a filter it restricts to (enchant, 702.5a) writes that filter as data
   (`THIS.targets(quality)`, a `Modification::Targets`) beside its rule change, and the reader
   reads the written data, never the keyword's id. The same shape carries a payment option
   whose payer is another player chosen as the spell is cast (assist, 702.132a):
   `THIS.may_pay(GENERIC).by(another_player())` is a `Modification::MayPayBy` (symbol +
   payer filter, no `.with` part), and `CardDefinition::may_pay_generic_by` reads it. A
   cast-form choice with no cost at all (fuse, 702.102a) likewise writes data:
   `YOU.may(cast_both_halves(THIS).functions_in(HAND))` is a `Modification::CastBothHalves`
   carrier the casting readers read, never the id. A partner ability likewise writes
   the other commander’s quality as data, `THIS.may_be_commander_with(quality)`
   (702.124h–m), a `Modification::MayBeCommanderWith` carrier collected by
   `CardDefinition::may_be_commander_with`; the setup that designates two commanders
   asks whether the pair matches what each card wrote, never a keyword id. A choice
   made before the game begins
   (companion's reveal, 103.2b/702.139a) does the same: `YOU.may(reveal_companion(condition))`
   is a `Modification::RevealCompanion` carrier the placement that puts the chosen card
   outside the game reads (`CardDefinition::companion_condition`), never the id. A secret
   choice made as a card is put into a zone (hidden agenda / double agenda, 702.106a/f)
   likewise writes data: `secretly_choose_names(1).when_put_into(COMMAND).face_down()` is a
   `Modification::SecretlyChosenNames` carrier the placement that puts the card into
   the command zone reads (`CardDefinition::secretly_chosen_names`), never the id. How a
   permanent may attack in a band (banding / “bands with other”, 702.22a/b) likewise writes
   data: `attack_in_a_band()` and `attack_in_a_band_with(quality)` are
   `Modification::Banding` carriers (`terms::Banding`, plain or with a quality) that the
   declare-attackers and combat-damage rules read from the permanent's characteristics,
   never the id. A splice choice made as a spell is cast (splice, 702.47a) likewise writes
   data: `YOU.may(THIS.splice_onto(quality, cost).functions_in(HAND))` is a
   `Modification::Splice` carrier (quality, cost, zone) the casting readers read
   (`CardDefinition::splice_abilities`), never the id.

A **builder method** (`THIS.x()`, `all(..).x()`, `filter.x()`) is only sugar that reads like the
Oracle text and returns a block. It may name a CR verb ("gain_life", "counts_as", "provided"),
never a quality, a count or a card ("attacks_alone", "a_creature_you_control", "noncreature").

Sugar for a very common Oracle phrase is welcome when it is a CR verb and expands to the general
blocks with nothing extra. Example: "you cast" is everywhere, so `YOU.cast(filter)` (also
`OPPONENT.cast(..)`, `PLAYER.cast(..)`) is exactly `(filter & controlled_by(YOU)).provided(CAST)`
(601.2a: the caster becomes the spell's controller; 601.2i: the spell becomes cast):

```rust
// prowess: "Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn."
whenever(YOU.cast(spell() & !CREATURE), |_| THIS.get(pt!(+1, +1)))
// the same trigger, written out
whenever((spell() & !CREATURE & controlled_by(YOU)).provided(CAST), |_| THIS.get(pt!(+1, +1)))
```

The sugar's body is that one line and its test asserts the two are equal.

## 5. Worked examples (all in the code today)

```rust
// Exalted, 702.83a: "Whenever a creature you control attacks alone, that creature gets +1/+1"
whenever(
    (creature() & controlled_by(YOU)).provided(ATTACK_ALONE), // Filter + Definition
    |attack| attack.attacker().get(pt!(+1, +1)),               // Role + Effect
)

// Fear, 702.36b: "can't be blocked except by artifact creatures and/or black creatures"
THIS.cant_be(blocked())
    .except_by(creature() & (artifact() | black()))   // Filter
    .per(BLOCKERS)

// Deathtouch, 702.2c: "any nonzero amount ... is considered to be lethal damage"
THIS.counts_as(LETHAL_DAMAGE).if_(assigning_combat_damage().greater_than(0)) // Definition widened

// Vigilance, 702.20b: "Attacking doesn't cause creatures with vigilance to tap."
THIS.doesnt(tap()).when_caused_by(attack())                      // Skip on Tap, cause = attack

// Lifelink, 702.15b: damage also causes its controller to gain that much life
THIS.provided(DEAL_DAMAGE)
    .also(|damage| damage.source().controller().gain_life(damage.amount())) // Hook

// "Attacking creatures you control are considered to attack alone." (TEST_ATTACK_ALONE)
all(creature() & controlled_by(YOU) & attacking()).counts_as(ATTACK_ALONE)              // Static + Definition
```

A new card that only recombines these ("Whenever a black creature you control attacks alone, draw
a card") needs **no new code**: `(black() & creature() & controlled_by(YOU)).provided(ATTACK_ALONE)`.

## 6. Smells: a too-specific helper

| Smell | Mix instead |
|---|---|
| a builder per quality: `.attacks_alone()`, `.noncreature()`, `CreatureFilter { keywords }` | Filter `&`/`!`, or a Definition |
| a CR term spelled out inline in several cards (`count(attacking() & creature()).is(exactly(1))`) | a Definition |
| a `TriggerEvent` variant per trigger word (`Blocks`, `Dies`, `CreatureAttacks`) | `subject.provided(DEFINITION)` |
| an event per case (`PlayLand`, `TapAttacker`) | the general event + a Filter / `cause` |
| a `bool` parameter (`has_flying: bool`, `combat: bool`) | a Filter, a Condition or a `cause` |
| a rule that names a card or a keyword (a converted function, or a `__comprehensive_rules__` system still in the engine) | a rule change on the card / keyword |
| a helper that returns "everything this rule needs" | `verdigris-rules-style` §14.3 |
| a general helper that behaves differently for one value (`put_into` checking for `BATTLEFIELD`) | the helper does the same for every value; the definition adds the difference with a general word (`.with_subject(..)`) |

## 7. Trigger words

- **Never add a `TriggerEvent` variant for a trigger word: add a definition** (`ATTACK`, `ENTER`, `DIE`, ... in the code).
  `TriggerEvent` holds only what no definition can state: `Provided`, the step moments (`BeginningOfStep`, `BeginningOfNext`;
  `the_next(STEP)` is any player's, `.of(YOU)` the controller's), and `Immediately` (603.12 reflexive delayed triggers from
  an effect's `when_you_do`, checked right after creation because their event already happened).
- A replacement's `Continuous::when_you_do` is a different builder: it hangs a printed linked trigger (607.2b) off the
  replacement, functions in the zone the replacement moved the object to, and adds `this_way()` itself (702.35a madness).
- A trigger rule for event `E` reads `Did<E>` and calls `TriggerQueue::push_provided(&event, sources, &answers)`; a new
  trigger word on an event no rule reads yet needs that one call in the rule that owns the event.
  Leaves-the-battlefield definitions also pass the leaving permanent as a source (603.10a look back).
- A trigger stores its whole event (`TriggerEventArgs`); any role of it is reachable through the closure
  (`|block| block.attacker()`), resolved from that snapshot at resolution. Typed shared definitions (`Definition<E>`)
  give the closure its accessors.
