#!/usr/bin/env python3
"""Download Scryfall's card-symbol SVGs into crates/ui/assets/symbols/.

Manual maintenance only: run `python3 scripts/fetch_symbols.py` from the repo root
when the symbology changes. No build, test, justfile or git-hook task runs it.
"""

from __future__ import annotations

import json
import time
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

SYMBOLOGY_URL = "https://api.scryfall.com/symbology"
USER_AGENT = "verdigris/0.0.2"
DELAY_SECONDS = 0.1
ASSETS = Path("crates/ui/assets/symbols")
ALLOWED = frozenset("ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789_½∞-")

_last_request: float | None = None


def get(url: str, accept: str) -> bytes:
    """GET one URL with 100 ms spacing; stop on a network or HTTP error."""
    global _last_request
    if _last_request is not None:
        time.sleep(DELAY_SECONDS)
    request = urllib.request.Request(
        url,
        headers={"User-Agent": USER_AGENT, "Accept": accept},
    )
    try:
        with urllib.request.urlopen(request, timeout=30) as response:
            body = response.read()
    except (urllib.error.HTTPError, urllib.error.URLError, OSError) as error:
        raise SystemExit(f"fetch_symbols: GET {url} failed: {error}") from error
    finally:
        _last_request = time.monotonic()
    return body


def file_name(symbol: str) -> str:
    """Map an API symbol such as {2/W} to its file name (2_W.svg)."""
    name = symbol.strip("{}").replace("/", "_")
    escaped = "".join(char if char in ALLOWED else f"u{ord(char):04x}" for char in name)
    return f"{escaped}.svg"


def write_source(fetch_date: str) -> None:
    """Write credits and the file-name rule next to the SVGs."""
    text = "\n".join(
        [
            f"Card-symbol SVGs from the Scryfall symbology API ({SYMBOLOGY_URL}), fetched {fetch_date}.",
            "<token>.svg = Scryfall symbol SVG. File name from the API `symbol` field: strip the",
            "braces, replace `/` with `_`, keep the rest ({W} -> W.svg, {W/U} -> W_U.svg, {2/W} ->",
            "2_W.svg, {W/P} -> W_P.svg, {T} -> T.svg); any character not in [A-Za-z0-9_½∞-] is",
            "hex-escaped (e.g. u2009). symbols.json maps each symbol to its file and English name.",
            "Symbols are property of Wizards of the Coast; unofficial Fan Content under the Wizards of the Coast Fan Content Policy. Data courtesy of Scryfall (https://scryfall.com).",
            "",
        ]
    )
    (ASSETS / "SOURCE.txt").write_text(text, encoding="utf-8")


def main() -> None:
    ASSETS.mkdir(parents=True, exist_ok=True)
    symbology = json.loads(get(SYMBOLOGY_URL, "application/json"))
    if symbology.get("has_more"):
        raise SystemExit("fetch_symbols: paginated symbology response; handle has_more")

    entries: list[dict[str, str]] = []
    for item in symbology["data"]:
        symbol = item["symbol"]
        uri = item.get("svg_uri")
        if not uri:
            print(f"SKIP {symbol}: no svg_uri")
            continue
        name = file_name(symbol)
        print(f"{symbol} -> {name}")
        svg = get(uri, "*/*")
        if not svg.lstrip().startswith((b"<svg", b"<?xml")):
            raise SystemExit(f"fetch_symbols: {uri}: response is not an SVG")
        (ASSETS / name).write_bytes(svg)
        entries.append({"symbol": symbol, "file": name, "english": item["english"]})

    write_source(datetime.now(timezone.utc).date().isoformat())
    (ASSETS / "symbols.json").write_text(
        json.dumps(entries, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"Wrote {len(entries)} SVGs, SOURCE.txt and symbols.json to {ASSETS}")


if __name__ == "__main__":
    main()
