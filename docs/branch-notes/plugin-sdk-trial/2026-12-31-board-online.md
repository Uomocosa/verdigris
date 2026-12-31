## 2026-12-31 (board-online: two pages, two players)

### Agreed with the user

- The connection is the second source of the board, beside the local match, behind the interface of `board-moves`; the desktop keeps the local match and has no start page, in the browser the connection replaces the local game. Browser glue has no new dependency: the page script owns the socket and the page elements, Rust only exports `#[wasm_bindgen]` functions the script calls, and the message logic is ordinary Rust without browser code so native tests drive it. Named page elements sit over the canvas (invisible buttons per clickable thing, clicks pass through to the canvas), plus one state element and the compared zones as non-buttons. The first commit of this job is the `board-moves` leftovers (`2026-12-31-board-moves-leftovers.md`).

### Changed

- Second source: `Session` (`crates/ui/src/online/session.rs`, bodies in `mtds/session/`) holds the screen (start/waiting/board/closed), the seat credentials, the current server `View`, the outgoing queue, reconnect timing (1s, 2s, 4s, then 5s, clock passed in) and the exported page state. `BoardView` in online mode syncs its view from the session (rotated so the viewer is the local player), queues its takes/new-game/auto-pass there instead of the local match, and publishes its clickables into the session on every render. Desktop mode is unchanged.
- Page: `crates/server/assets/index.html` is now the start page (format tiles, ready decks, waiting games with Join), the waiting page (link, Copy with the plain-http fallback, Back), the closed panel and the connection-lost pill, styled from the mock-up; the script owns the socket, `sessionStorage` (code/seat/token), the address change to `/<secret>/game/<code>`, the named elements/state element, and fetches what Rust queued (bytes to send, copy text, seat to store, address, clickable list) right after each call in and on a 200 ms timer. Page files load from `/game/<code>` too: the script derives the secret from the path and fetches the board files from `/<secret>/…`.
- Server, only what the brief needs: `ClientMessage::LeaveGame` + `Lobby::leave_waiting_game` (Back while waiting removes the game; before this it stayed joinable until the 15-minute idle cleanup), postcard helpers `ClientMessage::to_bytes`/`ServerMessage::from_bytes` (the UI crate has no postcard dependency), and shutdown now actually delivers `Closed` (the socket sends the queued `Closed` before ending instead of breaking on the stopping flag first).

### Touched outside the home area

- `crates/server` messages (new `LeaveGame` variant — both sides are built together), lobby and socket handling as above. `BoardView` gains `source_kind`/`online_*` fields and two delegate methods; the desktop path is unchanged.

### Heads-up for other branches

- A view no longer moves the game (leftovers commit); callers must settle themselves.
- `ClientMessage` gained a variant: exhaustive matches on it elsewhere must add `LeaveGame`.
