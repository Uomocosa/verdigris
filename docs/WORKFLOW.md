# How work reaches GitHub

| Branch | Folder under `/home/uomocosa/Syncthing/[R] Rust/` | Role |
|---|---|---|
| `main` | `verdigris/` | the shared folder: all work lands here. Never edited by hand |
| `main` | `verdigris-push/` | the push clone: takes a fixed commit of the shared folder, runs the full suite, pushes. Never edited |

1. A job is written and committed in its own Delta copy; its worker then lands it in the shared folder with a git push
   (`delta-worker` "Landing").
2. A finished milestone goes to GitHub from the push clone, through the pre-push hook (`land`). Nothing else pushes.
3. `main` only moves by fast-forward, from the push clone. No force-push.
4. No other branches or clones. Only the user creates one.

The epic branch `plugin-sdk-trial` exists (approved by the user 2026-12-30): its jobs land there, and it goes to GitHub from the push clone after each milestone.

Any job may edit any path. The branch notes list, under "Touched outside the home area", every edit outside the job's
own subject and every change to a type another crate reads.

Until 2026-12-28 each domain had its own branch and clone, and until 2026-12-29 the branch was `delta` and the folder `verdigris-delta/`; `docs/branch-notes/` keeps their history.
