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
