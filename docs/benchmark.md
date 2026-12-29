# Benchmark notes

What was measured about the development cycle, for the next `/agent-benchmark` run. Setups, commands and every single
experiment: `[R] Rust/.local-run/orchestrator/experiments/README.md` (on the user's PC, not in Git).

Main package: `verdigris-rule-engine`. It has 2,226 of the 3,413 fast tests and 96 % of their time.

## Decided by the user, don't propose again

- Tests stay in the same file as the code: no sibling file, no own test crate or target.
- No narrowing of the `project_facts` pair loops and no cache of compiled card fragments (risk of wrong rules or stale data).

## Checks

| Check | Command | Time |
|---|---|---|
| compile while editing | `just clippy` | 9-14 s |
| test build after one changed line in the engine | `just tp verdigris-rule-engine` | 9 s; 19-23 s when a line is added |
| the same after a line in `vocabulary` | same | 11 s |
| test build after a whole job | same | about 37 s, 4.5 GB |
| all engine tests | same | 65 s, 770 s of CPU |

## Results

Engine tests, wall and CPU time, beside a browser and Discord; equal runs differ by about 1 %.

| Date | Change | Wall | CPU |
|---|---|---|---|
| 2026-12-29 | before | 93 s | 1073 s |
| 2026-12-29 | one list of functioning static changes for all entities | 74 s | 881 s |
| 2026-12-29 | loops over several entities share one modifications cache | 68 s | 800 s |
| 2026-12-29 | `stratify` stops when no level changes any more | 65 s | 770 s |
| 2026-12-30 | `bevy_ecs` at `opt-level = 2` | 55 s | 646 s |

Fast suite (`just test`, tests only): 97 s at first, 70 s after the three code changes, 59 s with `bevy_ecs` optimised (one run each).

Memory (168 MB for one test process) and disk (nothing written by the tests) are the same as before.

## Where the time goes now

Share of the CPU time of all engine tests, after the first two changes above:

| Part | Share |
|---|---|
| `legal_actions` after every action, evaluation of its program included | 25 % |
| Bevy builds the schedules of each new game (531 systems in `Update`, 233 in `SettleEvents`), about 68 ms per game | 21 % |
| `characteristics` | 10 % |
| copying memory, spread over many callers | 10 % |
| `compiles_card_pool_part_*`: a new game for every card | 8 % |

## Ideas left

| Idea | Expected gain | State |
|---|---|---|
| `docs/refactors/two-systems-per-event-type.md` | at most 25 of 79 ms at the first action of a game, about 8 % of the CPU | needs a design: the order of history rows must stay |
| `compiles_card_pool_part_*`: several cards in one game | up to 7 % of the CPU | changes tests: the cards of one game influence each other |
| `performs`, `value` and `normal_zone_permission` use the cache of `legal_actions` everywhere | under 4 % | not tried |
| `CardDefinition::text_changes` without building every keyword ability | under 3 % | not tried |
| similar tests (step 7 of the skill) | unknown | not started |

## Tried without enough gain

- `panic = "abort"` for dev and test builds (5 s per test build after a job): with it the unit tests of the macro crate `frogmyr-macros` don't compile
  ("the linked panic runtime `panic_unwind` is not compiled with this crate's panic strategy"), and Cargo can't set it per package. Not applied, 2026-12-30.
- `ambiguous_with_all()` on the per-event systems: 6 ms per game, but it hides them from Bevy's ambiguity check. Undone.
- `bevy_ecs` without debug assertions: 3 ms per game more than opt-level 3 alone.
- Compiler and Cargo settings (Cranelift, codegen units, no debug info, no incremental cache, more jobs): see the experiments log.

## How to profile here

- `perf record --call-graph dwarf` loses the test thread's stack. Build with `RUSTFLAGS="-Cforce-frame-pointers=yes"` in an own build folder and use
  `--call-graph fp --user-callchains`.
- `perf record` also works around the whole `cargo nextest run` (`-F 37`): the ranking of all tests beats that of a few.
- Weigh samples by their period: `perf` takes many tiny samples when a process starts, and counting them overstates the start.
