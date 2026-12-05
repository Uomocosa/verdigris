# verdigris-p2p branch notes

## 2026-12-05

### Agreed with the user
- New branch clone `verdigris-p2p/` for peer-to-peer play; p2p comes from `../freenet-libp2p-bevy-plugin` (ECS only, no Bevy UI; UI stays gpui in crates/ui).
- Lockstep: replicate ACTIONS (Op = PlayerAction), every peer runs the rule engine and validates every op (CR-correct; invalid = flagged).
- Hidden information supported (sealed to one player); spectators see public info only; fair shuffles via joint commit-reveal seed.
- Up to 8 players. Disconnect stops the game; resume when all are back: union of histories (kad + each player's local copy) by Lamport order, re-validated.
- Versions must match: refuse start/resume otherwise. State hash after each op (desync check).
- Network and game run in the same Bevy App.

### Changed
- Branch created from main bb6bb493; docs/WORKFLOW.md lists the branch; /merge skill knows it (order 5).

### Touched outside the home area
- docs/WORKFLOW.md (branch table row).

### Heads-up for other branches
- Nothing yet. Plugin pieces available: replica_sync::OpLog, sealing::Sealed, commit_reveal::JointSeed, game_session::SessionGate, testing::sim::Net.

## 2026-12-05 (crates/p2p scaffold + deferred findings)

### Agreed with the user
- Deferred until the rule engine supports them (do NOT rush): (1) hidden information in lockstep, (2) network-stable card ids for actions,
  (3) seeded RNG / shuffle. Findings recorded below so they reach main at the next /merge.

### Changed
- `feat(p2p): scaffold crates/p2p` (this commit): new workspace member `crates/p2p` (package `verdigris-p2p`), depends on
  `freenet-libp2p-bevy-core` (path, `default-features = false`: no Bevy UI/render, checked with cargo tree) and `verdigris-rule-engine`.
  Only item so far: `session_version()` (the `game_session::SessionVersion` every peer must share). No plugin yet: an empty Bevy plugin
  cannot pass LELE032, it comes with its first real system.
- The plugin had to move to libp2p 0.56.0 (plugin commit b5964da): libp2p 0.57.1 -> libp2p-swarm 0.48.0 pins `wasm-bindgen-futures =0.4.58`
  -> `js-sys =0.3.85`, which conflicts with gpui/wgpu's `js-sys ^0.3.104`.

### Touched outside the home area
- `Cargo.toml` (workspace member + `freenet-libp2p-bevy-core` workspace dependency), `justfile` (check-crate/lint entries), `Cargo.lock`.

### Heads-up for other branches
- Findings for the rule engine (from a read-only survey; file:line in `.local-run/orchestrator/2026-12-05-p2p/plan-p2p-result.md`, not committed):
  - Hidden info: there is no unknown/face-down card identity; draw moves a concrete card entity, so with lockstep every peer's engine knows
    every card. Private draws need engine support for unknown objects (or a host-authoritative model). Deferred by the user.
  - `actions::Action` refers to cards/players by Bevy `Entity` (crates/rule-engine/src/actions/action.rs:9-26): not stable across machines.
    Networked play needs a stable card id assigned at game setup + serde for actions. Deferred.
  - No seeded RNG / shuffle exists in rule-engine (library order = setup order), although Verdigris rule 5 expects a seeded `GameRng`.
    Fair shuffles will use the plugin's commit-reveal joint seed once the engine has the hook. Deferred.
  - Determinism caveats for replay: entity ids are allocation-order; no canonical game-state hash yet (needed for the per-op desync check).
