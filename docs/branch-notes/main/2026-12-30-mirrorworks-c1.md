## 2026-12-30 (mirrorworks-c1: new crate draws a card as a picture)

### Agreed with the user

- Brief `mw/brief-c1.md`: new library crate `crates/mirrorworks` (card data in, picture out, no engine/gpui/board knowledge); shared ground only — types, fonts, pipeline, plain battlefield and full shapes — with `battlefield/`, `full/` and `text_box/` left as the later jobs' own files. Report first: commit in the worker copy, do not land, because the crate's `lele.toml` and justfile entries still wait for the user.

### Changed

- New crate `mirrorworks`: `CardFace`, `Frame`, `TextLine`, `Change`, `Badge`, `Counter`, `Credits`, `Shape`, `Pictures`; `draw(shape, width_px, pictures)` and a bounded `cached_picture` (64 entries, oldest evicted); one SVG per picture through `resvg` as `field_tile_face` did, art passed in as JPEG bytes, mana/set symbols passed in as SVG text or a folder; fonts Alegreya, STIX Two Text (+italic) and Inter copied with their OFL licences. Plain battlefield (140×110) and full (744×1040) shapes, plain text box with wrapping, `{SYMBOL}` inlines, gained/lost colours and flavour line.
- Font check first: `font-weight` 400/700/800 on the variable Alegreya differ through the pinned `resvg` 0.49 (test `font_weights_differ_through_resvg`); `font-variation-settings: 'wght'` is also emitted and also moves the axis.
- Root `Cargo.toml`: only the `mirrorworks` member and its workspace path entry; `Cargo.lock` follows. No `crates/ui` file touched.
- Not landed: waits for lele.toml (and justfile entries).

### Touched outside the home area

- Root `Cargo.toml`/`Cargo.lock` as above. New public types and their call sites are listed in the job report; field-name changes from the brief's sketch are listed there too.

### Heads-up for other branches

- C2 owns `crates/mirrorworks/src/battlefield/` and `mtds/battlefield_card/`; C3 owns `src/full/` and `mtds/full_card/`; C4 owns `src/text_box/` and `mtds/text_box/`. None of them needs to edit the types (`src/__basic__/`, `card_face.rs`, `pictures.rs`, `shape.rs`) or the pipeline (`mtds/card_face/`, `mtds/pictures/`).
- Measured cost: the `feTurbulence` noise rect is most of a draw (full card at 300 px: 33.8 ms dev / 27.4 ms release with it against 10.8/7.8 ms render-only without; battlefield at 161 px: 4.5/3.5 ms against 1.2/0.7 ms). Proposal recorded in the job report: render each frame's noise once into a tile and reuse it.
- Full-card colours for White, Red, Gold, Artifact and Land are the battlefield colours for now; C3 measures them on scans. The battlefield Land colours are a first guess (no measured row exists yet).
