# put_counters is one form, most callers still write (n * KIND).on

Seen: 2026-12-23, review of milestone m1 (report-review-m1.md, Refactor 6)
Where: 10 calls of `put_counters(` in crates; about 36 `(n * KIND).on(` forms (`grep -rn '(1 \* \|\* KIND).on(' crates`)
Why: plan D3 says `put_counters` is the only form. Only the cumulative-upkeep file and the cu job's callers use it. The rest read as two ways of putting a counter. Open question for the user: does D3 mean every file, or only the files the cu job touched?

Before: `(1 * AGE).on(THIS)`
After: `put_counters(1 * AGE).on(THIS)`. Not done: waits for the user's yes.
