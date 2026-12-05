---
name: propose-next-keywords
description: Use when the user invokes /propose-next-keywords [--out dir] [notes] in verdigris to find the next keyword abilities (CR 702) and keyword actions (CR 701) worth implementing, grouped by the NEW card-syntax building block each group needs, with code previews of the keyword files and of the syntax/struct changes that also unlock future keywords. PROPOSAL ONLY — the one file it writes is its own report under .local-run/.
---

# propose-next-keywords

Find the next keywords worth implementing in verdigris and write a plan the user can approve
in one read. The unit of a proposal is a **building block** (a new piece of card syntax or
engine seam), not a single keyword: each block lists the keywords it unlocks now and later.

Request: $ARGUMENTS

**No edits to the repo.** The only file you may write is the report (see "Output").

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
   `except_by`, `by`, `unless`), activation costs (`terms::ActivationCost`), effects, events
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
syntax, mark guesses `// ?`. Use exactly these headings:

```markdown
### B<n>. <block name> → <keywords now>

**Unlocks now** — each keyword: CR number, CR text quoted (with sub-rules), one real test card
(real name + Oracle text; say the source).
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

Final message: the report path and one line per block.
