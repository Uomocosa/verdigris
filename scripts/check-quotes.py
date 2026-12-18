# usage: check-quotes.py <CR file> <rust files...>  - every "/// NNN.Nx text" doc paragraph must appear verbatim in the CR
import re,sys
cr=open(sys.argv[1]).read(); cr=re.sub(r"\s+"," ",cr); bad=0
for f in sys.argv[2:]:
    paras=[];cur=None;notes=False
    for line in open(f):
        m=re.match(r"\s*///\s?(.*)",line)
        if not m: cur=None; notes=False; continue
        t=m.group(1)
        if t.startswith("#"): notes=t.strip()=="# Notes"; cur=None; continue
        if notes: continue
        if re.match(r"\d{3}\.\d+[a-z]?\.? ",t): cur=[t]; paras.append(cur)
        elif t.strip()=="" or t.startswith("#"): cur=None
        elif cur is not None: cur.append(t)
    for p in paras:
        s=re.sub(r"\s+"," "," ".join(p)).strip(); s=re.sub(r"^(\d{3}\.\d+[a-z]?\.?) ",r"\1 ",s)
        if s not in cr: bad+=1; print(f"NOT VERBATIM {f.split('/crates/')[-1]}: {s[:110]}")
print("quotes checked, mismatches:",bad)
