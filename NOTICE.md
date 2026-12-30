# Third-party notices

## Magic: The Gathering

Magic: The Gathering, its mana symbols, card names, rules text and the Comprehensive Rules
(`docs/MagicCompRules-*.txt`) are property of Wizards of the Coast LLC. verdigris uses them as
unofficial Fan Content under the
[Wizards of the Coast Fan Content Policy](https://company.wizards.com/en/legal/fancontentpolicy).
It is not approved or endorsed by Wizards.

## Card images and symbols

The test-fixture card images in `crates/ui/assets/cards/` come from Scryfall (details in its
`SOURCE.txt`). Symbol SVGs come from the
[Scryfall symbology API](https://api.scryfall.com/symbology). A fallback copy is committed in
`crates/ui/assets/symbols/` (credits and file-name rule in its `SOURCE.txt`); it is refreshed
by hand with `python3 scripts/fetch_symbols.py`. Card art and symbols are property of Wizards of the Coast and the credited artists. Scryfall data is used under the
[Scryfall API terms](https://scryfall.com/docs/api): free use, no paywall, credit to Scryfall.
Data and images courtesy of [Scryfall](https://scryfall.com).

Art crops that are not committed to this repository are downloaded at runtime from the
[Scryfall API](https://scryfall.com/docs/api) into the user's cache directory
(`dirs::cache_dir()/verdigris/cards`). They are stored only in that local cache and are never
redistributed by verdigris. Every card in the app is drawn by verdigris itself (`mirrorworks`)
from the art crop and the printing's data, never from a whole-card scan; the drawing's credits
line shows the artist and the Wizards copyright. The same downloads also keep the printing's
printed text, flavour text, collector number, set code, rarity, year and set icon beside the
art in that cache; the bundled cards' printed data is committed in `crates/ui/assets/cards/`
(`<snake_name>.printed.json`, see its `SOURCE.txt`). The board background pictures in
`crates/ui/assets/table/` are our own work, made for this project.
