import re, os, sys
cr = open("docs/MagicCompRules-20250919.txt", encoding="utf-8-sig").read().splitlines()
done = {int(m.group(1)) for f in os.listdir("crates/vocabulary/src/keywords")
        for m in [re.match(r"r702_(\d+)", f)] if m}
kws, cur = [], None
for line in cr:
    h = re.match(r"^702\.(\d+)\. (.+)$", line)
    if h and int(h.group(1)) >= 2:
        cur = [int(h.group(1)), h.group(2).strip(), []]; kws.append(cur); continue
    if re.match(r"^70[3-9]\.", line) or line.startswith("Glossary"): cur = None
    if cur and re.match(rf"^702\.{cur[0]}[a-z]+ ", line): cur[2].append(line.strip())
seen, out = set(), []
for n, name, subs in kws:
    if n in seen: continue
    seen.add(n)
    if not subs: continue
    mean = [s for s in subs if "means" in s]
    pick = mean[:2] if mean else subs[:2]
    if subs[0] not in pick and len(subs[0]) > 60: pick = [subs[0]] + pick
    box = "[x]" if n in done else "[ ]"
    out.append(f"- {box} **702.{n} {name}**\n" + "".join(f"  > {s}\n" for s in pick))
print("# Keyword abilities (CR 702) — implementation checklist\n")
print(f"Generated from `docs/MagicCompRules-20250919.txt` and `crates/vocabulary/src/keywords/`"
      f" (verdigris-datalog). Done: {len([1 for n,_,_ in kws if n in done])} / {len(seen)}.\n")
print("Regenerate: `python3 -I .opencode/skills/propose-next-keywords/gen_keywords.py`"
      " from the repo root, redirect into this file.\n")
print("\n".join(out))
