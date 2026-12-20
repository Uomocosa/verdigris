---
name: delta-propose-next-keywords
description: Use when the user invokes /delta-propose-next-keywords [notes] in verdigris with Delta workers, to plan the next keywords with workers doing the reading. Trial since 2026-12-19; the version without Delta is `propose-next-keywords`.
---

# Delta: propose next keywords

Load `delta-plan` and follow it. Goal: the next CR 702 keywords to implement. Notes: $ARGUMENTS

The survey worker's brief says: follow `.opencode/skills/propose-next-keywords/SKILL.md`, except:
- work in your own Delta copy, not in `verdigris-datalog`;
- run its `gen_keywords.py` first to see what is done; don't trust the saved `KEYWORDS.md`, and don't regenerate it;
- decision page with only what is needed to decide: keywords grouped by building block, order, what can run in parallel, risks,
  questions. Code previews and rule quotes go in the `-details` file;
- final message: only the two file paths.

Never drop a keyword, only move it later.
