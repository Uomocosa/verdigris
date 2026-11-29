# Parallel branches

verdigris is developed on several branches at once, one per domain. Each branch lives in its
own clone under `/home/uomocosa/Syncthing/[R] Rust/` and has its own build cache
(`~/.cache/cargo-target/<folder>`, set by the justfile from the folder name).

Find your branch with `git branch --show-current` before you change anything.

## Ownership

| Branch | Folder | Owns |
|---|---|---|
| `main` | `verdigris/` | nothing directly: only the user merges here |
| `verdigris-rule-engine` | `verdigris-rule-engine/` | `crates/rule-engine/` except the legality paths below |
| `verdigris-datalog` | `verdigris-datalog/` | `crates/frogmyr/`, `crates/frogmyr-macros/`, `crates/rule-engine/__legality_rules__/`, `crates/rule-engine/src/legality/`, `crates/rule-engine/__methods__/datalog_legality/` |
| `verdigris-parser` | `verdigris-parser/` | `crates/parser/` |
| `verdigris-ui` | `verdigris-ui/` | `crates/ui/` |

**Shared** (no owner): `crates/game/`, `crates/event-derive/`, `crates/vocabulary/`,
`crates/verdigris-lint/`, root `Cargo.toml` / `Cargo.lock`, `justfile`, `AGENTS.md`, `docs/`,
`.opencode/skills/`. Touch a shared path only when your own work needs it, keep the change
small, and list every shared file you changed in your report.

## Rules

1. Work and commit only inside the paths your branch owns, plus shared paths as above.
2. A change needed in a path another branch owns is not made: describe it in your report.
3. **Legality bugs.** Only `verdigris-datalog` writes the legality paths. When another branch
   finds a legality bug, it writes the failing scenario as a test in its own paths, marked
   `#[ignore = "legality bug: <CR rule>, owned by verdigris-datalog"]`, and lists it in its
   report. Datalog fixes it; the test is un-ignored at the next lock.
4. The types one crate hands to another (parser output read by the rule engine, engine state
   read by the UI) change only at a lock, never in the middle of a branch's work.
5. Branches never merge into each other.

## Lock cycle

1. The user decides a branch has reached a good state.
2. The user merges it into `main` (the "lock").
3. Every other branch rebases onto `main` before its next task.
