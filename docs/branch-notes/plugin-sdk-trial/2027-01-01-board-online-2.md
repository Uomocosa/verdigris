## 2027-01-01 (board-online round 2: one UI, card pictures, direct redraw, phone buttons)

### Agreed with the user

- One UI: the start, waiting, closed and connection-lost screens and the toast are drawn by `crates/ui` with gpui, like the board; the mock-up is only the source of sizes and colours. The page script keeps its names and data attributes (`data-action="create"`, `format`, `deck`, `join`, `copy`, `back` with `data-code` and `data-name`, `#game-state`) for the job running beside this one. Behind the start, waiting and closed-before-a-game screens stands only the empty table (no made-up game, none of it in the element list); after a game was closed its last board may stay.
- Redraw: a server message notifies the board view directly; no made-up `resize` event from the page.

### Changed

- gpui screens: `BoardView::online_overlay` (dispatch in `mtds/board_view/online_overlay.rs`) draws the shade, the panels (start with format/deck tiles and mana pips, waiting with link/copy/back, closed), the toast and the connection-lost pill, reusing the board's table/brass edge (`mat`), panel colours, orange primary and quiet buttons, mana symbols, and the built-in Alegreya/Cinzel fonts. `Session` stays the state; the screens' clickables are published into the same element list as the board's with their rectangles (`publish_screen_elements`), and a click on the canvas is hit-tested by the page script against those rectangles and calls the same Rust exports as before. The old HTML screens, CSS and script rendering are gone; the page keeps loading/error, socket, storage, address, copying and the invisible elements.
- Empty table: on the start, waiting and closed-before-a-game screens the board render is replaced by the table alone (`online_empty_root`); the dummy game's cards, buttons and elements are not drawn or published. Closed after a game keeps the last board behind the panel.
- Card pictures: the browser fetch used the relative `cards/by-name/...`, which on a `/game/<code>` page resolves under `/<secret>/game/` and misses the server route. `run_browser_requests` now builds the source per request from the session's absolute base (`<origin>/<secret>/cards/by-name/`). Downloaded art then lands in the cache's memory store and the existing ready-notify redraws the card with its art.
- Direct redraw: `Session` carries a `change_serial` bumped by every state-changing message/action; the board registers its `WeakEntity` and `AsyncApp` at startup (`start_online_notify`), and each wasm export calls `notify_board`, which `cx.notify()`s the view when the serial moved. The page's synthetic `resize` dispatch is deleted.
- Phone buttons: portrait info/New game/Concede are 86 design px high (`PORTRAIT_MIDLINE_BUTTON_HEIGHT`; about 42 real px at 390 wide), the info button square, New game right of it; Concede (below New game) moves down with it.

### Touched outside the home area

- `crates/ui` layout constants and the portrait info/New game rects. `Session` gains the notify fields and screen-element fields on `PageElement` (additive; board elements carry `None`).

### Heads-up for other branches

- `#game-state` now always carries `data-screen` (also before any view exists) and `data-connection-lost` / `data-closed-text`; screen buttons are `#elements button[data-action=...]` with `data-index`/`data-code`/`data-name`, published from gpui rects. `online_poll` JSON gained `action`/`index`/`code`/`data_name` per element and always carries `board.elements` (screen elements included).
