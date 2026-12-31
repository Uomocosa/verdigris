# The linter can't see rules registered from another crate

Seen: 2026-12-31, job `first` of the WASM plan
Where: plugins/magic/rules/lele.toml, crates/rule-engine/lele.toml
Why: two exemptions, accepted by the user for now. No lint checks that each `magic-rules` file is registered, and the test-only cycle between the two crates hides the dependency check for them. Look again once the branch is merged.

Before: `rule_registered` (VRDG004) is exempt in `magic-rules`; `dependency_allowlist` (LELE047) is exempt in both crates.
After: the linter follows registrations across crates and ignores a cycle made only of dev-dependencies, so both exemptions go.
