## 2027-01-01 (browser-battles: the same battles, clicked in two real browsers)

### Agreed with the user

The battles of `testing/battles` also run in the finished web page: two headless
Chromes, one per seat, play them with real mouse clicks against a server in the same
process, and each run records a video. They are ignored tests, run by hand, because they
need the built page, Chrome and `ffmpeg`. `chromiumoxide` is an approved
dev-dependency.

### Changed

`BrowserBattle` (`crates/ui/src/testing/browser_battle/`) implements `Battle`: it lets
a `MockGame` play the battle first, replays the recorded actions as clicks, and
compares what both pages show with the `MockGame` after each one. `VideoRecorder`
writes both pages side by side with a caption, into `verdigris/browser-battle-videos`
in the user's cache folder. Card pictures stay in the user's cache folder between runs.
The battles run one at a time (`browser-battle` group in `.config/nextest.toml`): side
by side their servers overwrite each other's `manifest.json`, and Scryfall answers that
it gets too many requests. A full Commander game is played by a simple player that only
reads the page.

The page's hidden buttons say with `data-can-act` whether clicking them does something
now, so a test need not try cards that can't be played.

The battles and a try of the finished program found five faults, fixed here:

- Server: a player's move could be refused for good, because an old refusal was
  reported again after every later move. Only a new refusal counts now
  (`EngineHost::submit`).
- Server: a land that makes two colours was counted as paying two mana.
  `mana_plan` now gives each land one mana and keeps the land that alone makes a
  colour for that colour (`assign_mana_source`).
- Server: after a refused move the players got no fresh view, so the page showed
  lands that were already tapped as untapped. The view is sent after a refusal too.
  Still so: a refused cast leaves the lands tapped and the mana in the pool.
- Page: an old message stayed on screen after the game had moved on.
- Page: "Create game" did nothing while the page was still connecting, which takes
  longer over the public link. The click now waits for the connection.

The steps of a move and of a battle are logged:
`RUST_LOG=verdigris_ui=debug,verdigris_server=debug`.

An online game now ends with "You win" or "You lose" for each player; the local board
keeps "Player N wins".

### Touched outside the home area

`crates/server`: `Server::create_prepared_game`, `prepared_game_code` and
`set_seat_auto_pass` start a game from a prepared board. They are Rust functions only;
no web address reaches them. The random-play test takes fewer moves in a Commander
game. Two tests of the picture queue could fail by chance, because the fake download
was sometimes faster than the check; it now waits. `crates/rule-engine`:
`MockGame::rejection_count` is public. `Cargo.lock` moves `hyper-util` to 0.1.23, which
`chromiumoxide`'s `reqwest` needs.

### Heads-up for other branches

`PageElement` in `crates/ui/src/online` has a new field, `can_act`.
