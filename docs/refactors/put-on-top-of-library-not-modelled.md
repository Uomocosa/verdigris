# Put on top of a library is not modelled (new arrivals append at the bottom)

Seen: 2026-12-29, c6 commander job (Time Ebb fixture)
Where: crates/vocabulary/src/events/put_on_bottom.rs (401.4); crates/rule-engine/__comprehensive_rules__/r401_4_put_on_bottom.rs ("A library takes new cards at its bottom")
Why: cards that put a card on top of a library (Time Ebb, Excommunicate, Memory Lapse's library) cannot be written with a top position: the only library-put event is `PutOnBottom`, and a plain put into the library appends via the zone move. No test fixture puts a card on top today: the c6 test2 job replaced the Time Ebb fixture (which silently put the card on the bottom) with Banishing Stroke, whose printed "on the bottom" the engine writes correctly. What is left: modelling the top position itself, for the first card that needs it.

Before: `put(target(1, creature())).into(LIBRARY.of(OWNER))` — the card lands at the bottom.
After: a put-on-top builder/event (401.4 "in a specific position in a library") that inserts the card as the library's top card, and a card printed with "on top" (e.g. Time Ebb) written as printed.
