## 2026-12-28 (git-landing: workers land their own jobs, standing worker rules)

### Agreed with the user
- Workers commit in their own copy and push to the shared folder with git; no fixed number of edit workers.
- Behaviour jobs run their own tests once, at the end. Shared documents are entered by the milestone's test job.
- After a push the land worker builds and runs nothing more.

### Changed
- `AGENTS.md`, `docs/WORKFLOW.md`, `.agents/skills/land`, `.agents/skills/delta-repo-notes`: the rules above; `MEMORY` is 8G.
- New `.agents/skills/delta-repo-notes/references/worker-env.md`: the worker rules every epic used to copy.

### Touched outside the home area
- None. No code changed.

### Heads-up for other branches
- A worker copy loses its git hooks when it is mounted again: install the commit hooks in every round, never the pre-push hook.
