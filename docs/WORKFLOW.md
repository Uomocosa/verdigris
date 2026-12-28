# How work reaches GitHub

| Branch | Folder under `/home/uomocosa/Syncthing/[R] Rust/` | Role |
|---|---|---|
| `delta` | `verdigris-delta/` | the shared folder: all work lands here. Never edited by hand |
| `delta` | `verdigris-push/` | the push clone: takes a fixed commit of the shared folder, runs the full suite, pushes. Never edited |
| `main` | none | the same history as `delta`; moved forward to it when the user says so |

1. A job is written and committed in its own Delta copy; its worker then lands it in the shared folder with a git push
   (`delta-worker` "Landing").
2. A finished milestone goes to GitHub from the push clone, through the pre-push hook (`land`). Nothing else pushes.
3. `main` only moves by fast-forward to `origin/delta`, from the push clone. No force-push.
4. No other branches or clones. Only the user creates one.

Any job may edit any path. The branch notes list, under "Touched outside the home area", every edit outside the job's
own subject and every change to a type another crate reads.

Until 2026-12-28 each domain had its own branch and clone; `docs/branch-notes/` keeps their history.
