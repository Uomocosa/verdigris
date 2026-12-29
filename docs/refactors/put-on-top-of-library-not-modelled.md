# Put on top of a library is not modelled (new arrivals append at the bottom)

Seen: 2026-12-29, c6 commander job (Time Ebb fixture)
Where: crates/vocabulary/src/events/put_on_bottom.rs (401.4); crates/rule-engine/__comprehensive_rules__/r401_4_put_on_bottom.rs ("A library takes new cards at its bottom"); crates/vocabulary/src/testing/cards/time_ebb.rs
Why: cards that put a card on top of a library (Time Ebb, Excommunicate, Memory Lapse's library) cannot be written with a top position: the only library-put event is `PutOnBottom`, and a plain put into the library appends via the zone move. The Time Ebb fixture therefore puts the card into the library without stating "top", which is wrong whenever the next draw matters.

Before: `put(target(1, creature())).into(LIBRARY.of(OWNER))` — the card lands at the bottom.
After: a put-on-top builder/event (401.4 "in a specific position in a library") that inserts the card as the library's top card, and Time Ebb written as printed.
