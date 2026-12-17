# Parallel branches

verdigris is developed on several branches at once, one per domain. Each branch lives in its
own clone under `/home/uomocosa/Syncthing/[R] Rust/` and has its own build cache
(`~/.cache/cargo-target/<folder>`, set by the justfile from the folder name).

Find your branch with `git branch --show-current` before you change anything.

## Home areas

| Branch | Folder | Home area (guidance, not a limit) |
|---|---|---|
| `main` | `verdigris/` | only the user merges here |
| `verdigris-rule-engine` | `verdigris-rule-engine/` | rule systems |
| `verdigris-datalog` | `verdigris-datalog/` | datalog legality — `crates/frogmyr/`, `__restrictions__/` (CR restrictions as values, read by both the Datalog and the Rust interpreter), `src/rule_interpreters/datalog/`, `mtds/solver/` |
| `verdigris-parser` | `verdigris-parser/` | `crates/parser/` |
| `verdigris-ui` | `verdigris-ui/` | `crates/ui/` |
| `verdigris-p2p` | `verdigris-p2p/` | `crates/p2p/` (peer-to-peer play, uses ../freenet-libp2p-bevy-plugin) |
| `verdigris-casebook` | `verdigris-casebook/` | `crates/casebook/`, `crates/rule-engine/tests/casebook/` |

## Rules

1. Any branch may edit any path. Every edit outside its home area, and every change to a type
   another crate reads, goes in the branch notes under "Touched outside the home area".
2. Branches never merge into each other; only the user merges into `main`, normally once a day
   with `/merge`.
3. After `/merge` every branch is fast-forwarded to `main` (no rebase, no force push).

## Lock cycle

1. `/merge` is briefed.
2. The user gives the go.
3. The user merges into `main`.
4. One gate runs.
5. The user pushes.
6. Every branch is fast-forwarded to `main`.
7. Branch notes are archived.
