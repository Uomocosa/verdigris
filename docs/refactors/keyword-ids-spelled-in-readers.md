# Keyword ids are typed again as strings in the readers

Seen: 2026-12-27, kr4 milestone review (report-advisor, Refactor 3), recorded by the b10fix job
Seen: 2026-12-28, m2enchant job — the enchant reader no longer spells an id; it reads the `Targets` modification the keyword writes, so its entry is removed below.
Seen: 2026-12-28, m9splice job — the splice reader no longer spells an id; it reads the `Splice` modification the keyword writes, so its entry is removed below.
Seen: 2026-12-28, m8companion job — the companion reader no longer spells an id; it reads the `RevealCompanion` modification the keyword writes, so its entry is removed below.
Where: crates/vocabulary/mtds/card_definition/face_down_abilities.rs:10-16 (morph, megamorph, disguise); crates/vocabulary/mtds/card_definition/prototype_abilities.rs:7 (`"702.160a/prototype"`); crates/vocabulary/mtds/keyword/alternative_cost.rs:11 (`"702.160a/prototype"`)
Why: each keyword file already names its id once (`pub const ID` in `r702_160a_prototype.rs:55`, `r702_47a_splice.rs:48`, `r702_37a_morph.rs:39`, `r702_37b_megamorph.rs:52`, `r702_168a_disguise.rs:54`). The readers retype the string, so renaming a keyword's id in its own file silently breaks the reader instead of failing to compile.

Before: `keyword.id == terms::KeywordId("702.160a/prototype")`
After: `keyword.id == keywords::r702_160a_prototype::ID`.
