# verdigris

A Magic: The Gathering rules enforcer and playable game. The rule engine runs the
Comprehensive Rules headlessly on Bevy ECS; the desktop UI is built with gpui. Multiplayer
(2+ players over p2p) is planned; the engine already models any number of players.

## Crates

| Crate | Path | Role |
|---|---|---|
| `vocabulary` | `crates/vocabulary/` | Bottom data layer: MTG vocabulary types, no game orchestration. |
| `verdigris-rule-engine` | `crates/rule-engine/` | Headless CR enforcer: one Bevy system per rule in `__comprehensive_rules__/`, proven by `MockGame` tests. |
| `frogmyr`, `frogmyr-macros` | `crates/frogmyr*/` | Small stratified semi-naive Datalog engine (on datafrog) and its `rules!` macro; answers legality from `crates/rule-engine/__restrictions__/` (CR restrictions as values, read by both the Datalog and the Rust interpreter). |
| `verdigris-parser` | `crates/parser/` | Oracle text (Scryfall cards) to `CardDefinition`; cards are data, not hand-written Rust. |
| `verdigris-ui` | `crates/ui/` | gpui desktop UI: board, cards, choices, hosting the engine. |
| `verdigris-game` | `crates/game/` | The app binary; starts `verdigris_ui::run()`. |
| `vocabulary-macros` | `crates/vocabulary-macros/` | Derive macro for game event arguments. |
| `verdigris-lint` | `crates/verdigris-lint/` | lele-lint plus lele-bevy-lint with verdigris `__comprehensive_rules__` exemptions. |

## Development

```bash
just setup      # install the prek git hooks (one-time per clone)
just build      # build the workspace
just t          # run the tests (nextest, optional name pattern)
just previews   # render the UI preview tests (optional name pattern, --resend)
just ci         # build, then the full prek gate (fmt, clippy, lint, test)
```

The committed Scryfall symbol SVGs in `crates/ui/assets/symbols/` are refreshed by hand with
`python3 scripts/fetch_symbols.py`; no build, test or hook runs it.

`just lint` reads the root `lele.toml` and runs lele-lint, lele-bevy-lint and the verdigris
rules; boundaries are workspace-relative. Work happens on parallel branches, one clone each;
see [`docs/WORKFLOW.md`](docs/WORKFLOW.md).

## Adding a rule

1. Add one file `crates/rule-engine/__comprehensive_rules__/r<num>[_<letter>]_<slug>.rs` (e.g. `r704_5a_...`).
2. Its doc comment quotes the rule text from `docs/MagicCompRules-20250919.txt`; the `pub fn`
   named after the file is the rule's system (or returns several `.chain()`ed).
3. Register it in `RulesPlugin`.
4. Start red: make an existing `MockGame` test fail with one more step or assert, then make it
   green. The full rules are in [`AGENTS.md`](AGENTS.md#verdigris-rules).

Card text is the syntax: a `CardDefinition` uses the card's own words (`YOU`, `target`,
`damage(3)`), never engine terms.

## License and legal

The code is licensed under MIT OR Apache-2.0. Third-party assets are listed in [`NOTICE.md`](NOTICE.md).

verdigris is unofficial Fan Content permitted under the
[Wizards of the Coast Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy).
It is not approved or endorsed by Wizards. Portions of the materials used are property of
Wizards of the Coast. ©Wizards of the Coast LLC.

verdigris is and will stay free and non-commercial. The few card images under
`crates/ui/assets/cards/` are test fixtures from Scryfall (see their `SOURCE.txt`); card
images are not otherwise bundled.
