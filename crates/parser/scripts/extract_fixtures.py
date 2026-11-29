import json, sys
names = [l.strip() for l in open(sys.argv[2]) if l.strip()]
keep = ("name","mana_cost","type_line","oracle_text","power","toughness")
found = {}
for line in open(sys.argv[1]):
    c = json.loads(line)
    if c["name"] in names and c["name"] not in found:
        found[c["name"]] = {k: c[k] for k in keep if k in c}
missing = [n for n in names if n not in found]
print("missing:", missing, file=sys.stderr)
json.dump([found[n] for n in names if n in found], open(sys.argv[3], "w"), indent=2, ensure_ascii=False)
