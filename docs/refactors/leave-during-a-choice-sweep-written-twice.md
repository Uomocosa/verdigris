# The sweep for a player who left during a choice is written twice

Seen: 2026-12-29, c6 advisor2 review ("Check of the fix"), confirmed in this job
Where: `crates/rule-engine/__comprehensive_rules__/r701_9b_choose_discards.rs` (`discard_chosen_cards`, from line 117) and `crates/rule-engine/__comprehensive_rules__/r608_2d_choose_on_resolution.rs` (`apply_chosen_objects`, from line 222)
Why: both answering systems scan the `AskQueue` for a pick whose player has left, keep only the held spell of their own choice kind, and then do the same two things: release the hold (`answer_choose` + write `Resolution`) when the spell is still on the stack, or clear the whole `ResolutionMayState` hold when it is not. The two copies differ only in the `CandidateCheck` they match and the log wording. A new held request kind (a search, a may question) needs a third copy — and today has none, which is the two known bugs recorded in this job — so every copy is a place where the release can silently be missing.

Before: the queue scan, the on-stack check and the release-or-clear block written once in `r701_9b` (for `CandidateCheck::Discard`) and again, almost word for word, in `r608_2d` (for `CandidateCheck::Choose`).
After: one general release for every held request whose player has left, used by every answering system (and by the search and may systems), instead of one sweep per rule file.
