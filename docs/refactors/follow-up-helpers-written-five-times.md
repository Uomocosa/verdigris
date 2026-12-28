# The follow-up helpers (`split_first`, `apply_then`, `current`) are written five times

Seen: 2026-12-25, advisor report 2 (Refactor 1) and its details file ("Duplicates")
Where: `split_first` at crates/rule-engine/__comprehensive_rules__/r701_13a_exile_from_top.rs:139 and r701_20a_reveal_top.rs:81; `nothing` at r701_13a:184 and r701_20a:106; `current` at r701_13a:45, r701_20a:48 and r401_4_put_on_bottom.rs:68; `chain_contains` at r701_13a:286 and r701_20a:367; `apply_then`/`apply_effect` at r701_13a:164, r701_20e_look_at_top.rs:177, r701_23a_r701_23b_r701_23e_search.rs:163, r608_2d_choose_on_resolution.rs:258, and `FollowUp::perform` at r701_20a:127
Why: r701_13a and r701_20a share the same split/nothing/current/chain_contains helpers and the same "hold the rest until the casts end" pending system, and applying a follow-up effect (build an `EffectContext`, `with_created`, perform and write) is written five times. A change to how a follow-up is applied must be made in five places and can drift.

Before: five copies of building the context and performing the follow-up effect.
After: one shared follow-up helper and one pending record for the library-top rules, used by r701_13a, r701_20a, r701_20e, r701_23a and r608_2d.
