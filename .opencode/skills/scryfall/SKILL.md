---
name: scryfall
description: Use whenever you need a real card's Oracle text, type line, faces, rulings, or a list of cards matching a search (e.g. "every card with flanking") from Scryfall. The ONLY way that works here — curl to api.scryfall.com with the required headers, rate limits, caching under .local-run/scryfall/, and multi-faced card handling. Never WebFetch scryfall.com.
---

# scryfall

Source: https://scryfall.com/docs/api and /docs/api/rate-limits (read 2026-12-10).

## 0. Why agents fail

- **WebFetch on `scryfall.com` / `api.scryfall.com` returns 403.** Don't retry it. Use `curl` from Bash.
- **Required headers.** Every request to `api.scryfall.com` MUST send a real `User-Agent`
  (an app name, not the library default) AND an `Accept` header. Send both, always.
- **Multi-faced cards** (transform, MDFC, split, adventure, flip) have NO top-level
  `oracle_text`. It's in `card_faces[].oracle_text`. A `null` there doesn't mean the card has
  no text.
- **Rate limits** (hard): `/cards/search`, `/cards/named`, `/cards/collection`, `/cards/random`
  allow 2/s, so `sleep 0.5` between calls. Every other endpoint allows 10/s (`sleep 0.1`). An
  HTTP 429 locks you out for 30 s, and if you keep going you can get banned. On a 429, stop, wait
  30 s, and slow down. Never loop on it.
- **Search returns pages** of 175 cards. Follow `next_page` while `has_more` is true.
- No results gives HTTP 404 with `"object":"error"`. Treat that as "zero cards", not a crash.

## 1. The curl prefix

```bash
SF='curl -sS --fail-with-body -A verdigris-datalog/0.0 -H Accept:application/json'
```

Put each URL in quotes and URL-encode it (`curl -G --data-urlencode` does this for you).

## 2. Recipes

One card by exact name (`fuzzy=` takes partial names):
```bash
$SF -G https://api.scryfall.com/cards/named --data-urlencode 'exact=Delver of Secrets' \
  | jq '{name, type_line, oracle_text, faces: [.card_faces[]?|{name,type_line,oracle_text}], rulings_uri}'
```

Plain text, which is quick to quote in a brief (set `Accept: */*`, because the reply is not JSON):
```bash
curl -sS -A verdigris-datalog/0.0 -H 'Accept: */*' -G https://api.scryfall.com/cards/named \
  --data-urlencode 'exact=Lightning Bolt' --data-urlencode format=text
```

Rulings for a card (use its `rulings_uri`, or `/cards/named?...` then `/cards/{id}/rulings`):
```bash
$SF "$RULINGS_URI" | jq -r '.data[] | "\(.published_at) \(.source): \(.comment)"'
```

Search with Scryfall syntax (https://scryfall.com/docs/syntax). The keyword queries are
`keyword:flanking` and `o:"flanking"`. Add `unique=cards` to drop reprints. Use
`game:paper -is:funny` to skip Un-cards.
```bash
url='https://api.scryfall.com/cards/search?unique=cards&order=name&q='"$(jq -rn --arg q 'keyword:flanking game:paper -is:funny' '$q|@uri')"
while [ -n "$url" ]; do
  page=$($SF "$url") || break
  echo "$page" | jq -r '.data[] | .name'
  url=$(echo "$page" | jq -r 'if .has_more then .next_page else empty end')
  sleep 0.5
done
```
For a count only, read `total_cards` from the first page and stop there.

Many cards by name: `POST /cards/collection` takes up to 75 identifiers per call.
```bash
$SF -X POST -H 'Content-Type: application/json' https://api.scryfall.com/cards/collection \
  -d '{"identifiers":[{"name":"Grizzly Bears"},{"name":"Murder"}]}' | jq '.data[].name, .not_found'
```

## 3. Bulk data (if you need more than ~50 cards, or a whole keyword sweep)

The API forbids large numbers of lookups. Use the daily bulk file instead. `*.scryfall.io` has
no rate limit.
```bash
mkdir -p .local-run/scryfall
f=.local-run/scryfall/oracle-cards.json
if [ ! -f "$f" ] || [ -n "$(find "$f" -mmin +1440)" ]; then
  uri=$($SF https://api.scryfall.com/bulk-data/oracle-cards | jq -r .download_uri)
  curl -sS -A verdigris-datalog/0.0 -H 'Accept: */*' -o "$f" "$uri"
fi
jq -r '.[] | select(.keywords|index("Flanking")) | .name' "$f"
```
`oracle-cards` has one entry per Oracle card (about 160 MB). Others: `default-cards`,
`all-cards`, and `rulings` (every ruling, keyed by `oracle_id`).

## 4. Rules

- Cache everything under `.local-run/scryfall/` (gitignored) and reuse it for 24 h. Never write
  outside the repo (AGENTS shared work directory).
- When you quote Oracle text in a test, proposal or brief, copy it from the response. Never
  type it from memory (AGENTS rule 9).
- Cite rulings as `Scryfall ruling <date>, <source>` next to the CR quote. The CR in
  `docs/MagicCompRules-20250919.txt` still decides. A ruling only settles what the CR doesn't
  cover.
- Keep it to one process that makes requests, run one after another. Don't run parallel curl loops.
