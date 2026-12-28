---
name: propose-next-keywords
description: Use when the user invokes /propose-next-keywords [--out dir] [notes] in verdigris to find the next keyword abilities (CR 702) and keyword actions (CR 701) worth implementing, grouped by the NEW card-syntax building block each group needs, with code previews of the keyword files and of the syntax/struct changes that also unlock future keywords. PROPOSAL ONLY — the one file it writes is its own report under .local-run/.
---

# propose-next-keywords

Find the next keywords worth implementing in verdigris and write a plan the user can approve
in one read. The unit of a proposal is a **building block** (a new piece of card syntax or
engine seam), not a single keyword: each block lists the keywords it unlocks now and later.

Request: $ARGUMENTS

**Where to work:** always the shared folder `/home/uomocosa/Syncthing/[R] Rust/verdigris-delta`,
branch `delta`. `cd` there first, check `git branch --show-current` prints `delta`, and run every
read, `ls`, `git log` and the output below from that dir, whatever the session's starting
directory is.

**Checklist:** `KEYWORDS.md` next to this file lists every CR 702 keyword with its rules text,
`[x]` done / `[ ]` to do. Read it first instead of re-deriving the list. After your report,
regenerate it (from the repo root):
`python3 -I .opencode/skills/propose-next-keywords/gen_keywords.py > .opencode/skills/propose-next-keywords/KEYWORDS.md`

**No edits to the repo.** The only files you may write are the report (see "Output") and
the regenerated `KEYWORDS.md`.

## With Delta workers

When the user wants workers to do the reading: load `delta-plan` and follow it; the goal is this proposal. The survey worker's
brief says: follow this skill, except
- work in your own Delta copy, not in the shared folder;
- run `gen_keywords.py` first to see what is done; don't trust the saved `KEYWORDS.md`, and don't regenerate it;
- decision page with only what is needed to decide: keywords grouped by building block, order, what can run in parallel, risks,
  questions. Code previews and rule quotes go in the `-details` file;
- final message: only the two file paths.

## 0. Load and read first

1. Load `lele-rs`, then read `.opencode/skills/verdigris-vocabulary/SKILL.md` in full
   (especially "Syntax preferences" and §3 step 1, the rules check) and
   `.opencode/skills/verdigris-style/references/RATIONALE.md` + `SMELLS.md`.
2. Read `AGENTS.md` "Verdigris rules" 1–12: card text is the syntax (rule 2), red first (6–8).
3. List what exists: `ls crates/vocabulary/src/keywords/`, and read 4–6 keyword files of
   different shapes (static restriction, trigger with roles, KeywordAmount param, dies trigger,
   whole-declaration check). Note their `abilities()` bodies; they are the syntax you extend.
4. Read the newest plan(s) in `.local-run/orchestrator/*keyword*/PLAN.md` and their "Parked"
   lists, and `git log --oneline -30 -- crates/vocabulary/src/keywords`. Never propose a keyword
   that already has a file, and re-judge parked items against what exists now.
5. Map the building blocks that exist today, each with a `file:line` you read: amounts
   (`terms/amount.rs`), comparisons (`card_text/conditions.rs`), restrictions (`cant_be`,
   `except_by`, `by`, `unless`), activation costs (`logic::Cost`), effects, events
   (`src/events/`), designations, choices.

## 1. Candidates

Rules text: `docs/MagicCompRules-20250919.txt`, sections 701 (keyword actions) and 702
(keyword abilities). Every keyword you propose is quoted verbatim with all its sub-rules.

Prefer, in order:

1. keywords that need **no** new block (only a new file) — list them first, they are free;
2. blocks that unlock **several** keywords (now + later) over one-keyword blocks;
3. keywords common on real, simple cards (evergreen and frequent deciduous first);
4. small engine changes.

A block that needs a big new engine concept (alternative costs, protection DEBT, ward's
payment choice, modal choices on non-spells, transform, the stack for a new object kind) is
**Parked** with one line: what is missing and which keywords wait on it. Do not propose it
unless the user's notes ask for it.

## 2. Write each block

Every claim about existing code cites a `file:line` you actually read. Code is proposed
syntax, mark guesses `// ?`.

**Always show code previews — in the report AND in your chat answer.** A block without code is
not a proposal. Every block needs:
- a rust fence with the full keyword file(s): doc comment quoting the CR, `ID`, and the
  `abilities()` body as it would read;
- diff fences (`+`/`-`) for every new/changed type, builder and engine seam (vocabulary AND
  rule-engine side, e.g. the `EffectKind` variant, the `perform_*` arm, the `write` arm), each
  anchored to the `file:line` you read;
- a free keyword gets its full file preview too, not a one-line summary.
Before previewing an engine seam, read where it actually runs (definition time vs `perform` vs
`write`/spawn): definitions are data built before the game, so runtime values (spawned entities,
chosen targets) only exist in the engine.

**Compose with `&`.** Triggers and conditions combine with `&` / `|` / `!` on definitions
(`crates/vocabulary/src/logic/definition.rs:101-122`). Write a compound phrase with `&` unless the
CR defines the whole phrase as one term with its own timing (509.3g "attacks and isn't blocked",
506.5 "attacks alone"). If you use a named definition where a reader might expect `&`, quote that
CR rule next to the preview and say why `&` would be wrong. See verdigris-style SMELLS
"A compound trigger hand-written instead of `&`".

**Rules questions: answer them, don't leave `// ?`.** For last known information, timing,
characteristics in other zones and similar questions, look in
`docs/MagicCompRules-20250919.txt` first (e.g. 608.2h, 113.7a for LKI), then search online
(Gatherer rulings, Scryfall rulings via the `scryfall` skill, judge resources). Write the answer and its source into the
proposal. `// ?` is only for syntax guesses, never for rules questions you could have looked up.
Ask the user a rules question only if the CR and online sources disagree or say nothing.

Use exactly these headings:

```markdown
### B<n>. <block name> → <keywords now>

**Unlocks now** — each keyword: CR number, CR text quoted (with sub-rules), one real test card
(real name + Oracle text copied from Scryfall via the `scryfall` skill; say the source).
**Unlocks later** — keywords/cards that become one-file jobs once this block exists.

**Keyword previews** — each keyword's `abilities()` body as it would read (rust fence). Card
text is the syntax: the code reads like the reminder text, first-person verbs, named values
(see vocabulary "Syntax preferences").

**Code changes** — diff fences (`+`/`-`) of the new/changed types, builder methods and engine
seam (where the rule engine evaluates or the Datalog legality translates it), with `file:line`
of the current code. Existing call sites that must keep compiling unchanged.

**Lint/clippy risks** — what the lints may refuse (e.g. clippy `arithmetic_side_effects` for
operator overloads, pass-by-value), and the fallback spelling.

**Red test** — the existing test to extend (`file:line`) and the added step/assert; a new test
only if none can reach it, with the tests you checked.

**Size** — files touched, new syntax yes/no, depends on blocks B<k>.
```

**Never drop a keyword.** Every CR 702 keyword will be implemented, one by one. A low-value
keyword moves later in the order or is Parked; never propose skipping or dropping it.

## 3. Output

`<out>/proposal.md`, `<out>` = `--out <dir>` or
`.local-run/orchestrator/<YYYY-MM-DD>-propose-next-keywords/` (append `-2`, `-3` if it exists).
A read-only agent that cannot write puts the whole report in its final message.

The report: a one-paragraph "what exists today" with `file:line`s; the free keywords
(no new block); the blocks, best first; the Parked list; a suggested order with one line of
reasoning; then one YAML block:

```yaml
blocks:
  - id: B1
    name: counted amounts
    keywords_now: ["702.23 rampage"]
    keywords_later: ["702.121 melee"]
    depends_on: []
    files_touched: 8
    new_syntax: true
free_keywords: ["702.x name"]
parked:
  - {need: "alternative costs", keywords: ["kicker", "flashback"]}
order: [B1, B3, B2]
```

Final message: the report path, one line per block, and the code previews of **every**
proposed block and free keyword — each keyword's `abilities()` body plus the key struct/enum/
builder/engine diffs. Not only the block the user just asked about, and never a prose summary
standing in for code. Shorten by dropping doc comments, never by dropping blocks. When the user
asks about one block, still re-show the previews of the others that changed.
