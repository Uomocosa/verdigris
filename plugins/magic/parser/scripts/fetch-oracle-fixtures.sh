#!/usr/bin/env bash
# Downloads Scryfall's oracle-cards bulk data and extracts the parser fixture cards.
# Data is already committed at plugins/magic/parser/tests/data/oracle_fixture_cards.json;
# run this only to refresh it. Uses curl + python3, no jq.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/../../../.." && pwd)"
SCRIPTS="$REPO_ROOT/plugins/magic/parser/scripts"
OUT_DIR="$REPO_ROOT/.local-run/scryfall"
DATA_OUT="$REPO_ROOT/plugins/magic/parser/tests/data/oracle_fixture_cards.json"

mkdir -p "$OUT_DIR"
INDEX="$OUT_DIR/oracle-cards-index.json"
curl -fsSL "https://api.scryfall.com/bulk-data/oracle-cards" -o "$INDEX"
JSONL_URI="$(python3 -I -c "import json; print(json.load(open('$INDEX'))['jsonl_download_uri'])")"
JSONL_GZ="$OUT_DIR/oracle-cards.jsonl.gz"
JSONL="$OUT_DIR/oracle-cards.jsonl"
curl -fsSL "$JSONL_URI" -o "$JSONL_GZ"
gunzip -f "$JSONL_GZ"
python3 -I "$SCRIPTS/extract_fixtures.py" "$JSONL" "$SCRIPTS/fixture-names.txt" "$DATA_OUT"
