## 2026-12-30 (mirrorworks-c7: the image worker keeps a card's printed text and credits)

### Agreed with the user

- `PrintedCard` (oracle text split by `\n`, flavour text, collector number, set code, artist, year from `released_at`, set icon SVG) is kept by the image worker next to the pictures; `cache.printed(name)` returns it, `None` until `request(name)` fills it.
- Two-faced cards take the first face; the set icon is fetched once per set code and kept per set; no icon is `None`, never an error.
- The bundled Forest (MDD 301) and Grizzly Bears (10E 268) carry their printed data in committed `<snake>.printed.json` files, taken from Scryfall by hand.

### Changed

- `crates/ui`: `PrintedCard` on `FetchedCardImage`; `ScryfallImageSource::printed_from` parses the card JSON and `set_symbol_svg` fetches the set icon once per set code; `fetch_printed` gets only the printed data.
- The worker saves the printed data in the manifest entry beside the pictures (`record_fetch` / `record_printed`); an old cache entry (pictures, no printed data) is refilled with `fetch_printed` only, without re-downloading the pictures, and `printed` is `None` until then.
- Round 2: an old cache entry is refilled by asking Scryfall for the card by the id the manifest knows (`/cards/<id>`), and printed data whose id differs is not recorded; `PrintedCard` also keeps the rarity word (plain string, `#[serde(default)]` so round-1 entries still load; both bundled cards are `common`).
- Card requests are spaced by 500 ms (Scryfall allows 2/s on `/cards/named`; the brief's 100 ms would break that — see the report), set/icon requests by 100 ms in between. Downloads off (`DownloadMode::Never`) still fetches nothing.

### Touched outside the home area

- `NOTICE.md` (one sentence on the printed data kept beside the pictures), `crates/ui/assets/cards/SOURCE.txt` and the two new `.printed.json` files. `CardSnapshot::rules_text` and `crates/ui/src/snapshot/**` are untouched (C5/C6).

### Heads-up for other branches

- New public API: `verdigris_ui::PrintedCard`, `CardImageCache::printed(name)`, `FetchedCardImage.printed`, `ManifestEntry.printed` (`#[serde(default)]`, old manifests load as `None`), and `ImageSource::fetch_printed` (default: from `fetch`). Fake image sources in tests need the new `printed` field.
