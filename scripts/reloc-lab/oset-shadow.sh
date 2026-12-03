#!/bin/zsh
# oset.sh <k2|k3> <arm> [ENV=v ...]: our mapper on a case set, four at a time, scored by kscore.py
S=${0:h}; set=$1; arm=$2; shift 2
cd ~/Development/quack-nav/rl-runs/twin-work/KID/$set
ls -d s2-* s3-* | xargs -P 4 -I{} $S/oarm1-shadow.sh {} $arm "$@"
for c in s2-* s3-*; do python3 $S/kscore.py $c o-$arm; done > o-$arm.txt
python3 - o-$arm.txt "$set $arm" <<'PY'
import re,sys
r=w=n=0; ts=[]; wr=[]
for l in open(sys.argv[1]):
    m=re.search(r'after\s+([\d.]+) s \| global\s+([\d.]+) cm', l)
    if not m: n+=1; continue
    if float(m.group(2))<15: r+=1; ts.append(float(m.group(1)))
    else: w+=1; wr.append(l.split()[0]+':'+m.group(2))
ts.sort()
print(f"{sys.argv[2]:22s} right {r:2d}  wrong {w}  none {n:2d}  median time {ts[len(ts)//2] if ts else 0:.0f} s  {' '.join(wr)}")
PY
