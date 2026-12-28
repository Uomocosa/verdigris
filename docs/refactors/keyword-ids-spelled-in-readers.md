# Keyword ids are typed again as strings in the readers

Seen: 2026-12-27, kr4 milestone review (report-advisor, Refactor 3), recorded by the b10fix job
Seen: 2026-12-28, m2enchant job — the enchant reader no longer spells an id; it reads the `Targets` modification the keyword writes, so its entry is removed below.
Seen: 2026-12-28, m9splice job — the splice reader no longer spells an id; it reads the `Splice` modification the keyword writes, so its entry is removed below.
Seen: 2026-12-28, m8companion job — the companion reader no longer spells an id; it reads the `RevealCompanion` modification the keyword writes, so its entry is removed below.
Seen: 2026-12-28, kw8-test2 job — the face-down reader (morph, megamorph, disguise) and `alternative_cost` no longer spell a keyword id in production code: `face_down_abilities.rs` reads the `Cost` modifications each keyword writes and takes `keyword.id` as data, and `alternative_cost.rs` reads the cost/plot/foretell carriers, so their entries are removed below. Only the prototype reader is left.
Where: crates/vocabulary/mtds/card_definition/prototype_abilities.rs:7 (`"702.160a/prototype"`)
Why: the keyword file already names its id once (`pub const ID` in `r702_160a_prototype.rs:69`). The reader retypes the string, so renaming the keyword's id in its own file silently breaks the reader instead of failing to compile.

Before: `keyword.id == terms::KeywordId("702.160a/prototype")`
After: `keyword.id == keywords::r702_160a_prototype::ID`.
