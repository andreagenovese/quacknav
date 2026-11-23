"""offmap_read.py: read offmap-k2.json and offmap-k3.json.

Prints, per map (whole, erased within 0.5 / 0.8 / 1.3 m of the duck's path):
the filter's verdicts, the joined view's best fit anywhere (g) per stand, and
how a rule "N stands in a row whose view fits nowhere within BAR" would call
"not on my map": how often where it is true (erased), how often where it is
false (whole map), and after how long.
"""
import json, sys
import numpy as np

RIGHT_M = 0.15
D = {}
for lab in ("k2", "k3"):
    D.update({f"{lab}/{k}": v for k, v in json.load(open(f"offmap-{lab}.json")).items()})
MAPS = ["whole", "D0.5", "D0.8", "D1.3"]


def call(rows, n, bar, use="g"):
    """The first stand at which the last n judged stands all fit nowhere: (stand, seconds) or None."""
    run = 0
    for r in rows:
        if r[use] is None:
            continue
        run = run + 1 if r[use] > bar else 0
        if run >= n:
            return r["n"], r["t"]
    return None


for m in MAPS:
    R = {k: v[m] for k, v in D.items() if v[m] is not None}
    v = [r["verdict"] for r in R.values()]
    right = sum(1 for x in v if x and x[1] is not None and x[1] < RIGHT_M)
    wrong = [x for x in v if x and x[1] is not None and x[1] >= RIGHT_M]
    g = np.array([r["g"] for c in R.values() for r in c["rows"] if r["g"] is not None])
    stands = [len(c["rows"]) for c in R.values()]
    kept = np.median([c.get("kept", 1.0) for c in R.values()])
    print(f"\n{m}: {len(R)} cases, floor kept {100*kept:.0f} %, stands per case median {int(np.median(stands))}")
    print(f"  filter: right {right}, wrong {len(wrong)} ({', '.join(f'{100*x[1]:.0f} cm' for x in wrong)}), none {len(v) - right - len(wrong)}")
    if len(g):
        print(f"  g per stand (cm): p10 {100*np.percentile(g,10):.1f}  median {100*np.median(g):.1f}  p90 {100*np.percentile(g,90):.1f};  ≤ 4 cm in {100*np.mean(g<=0.04):.0f} % of stands")

print("\nrule: N stands in a row with the joined view fitting nowhere within BAR")
print("  N  bar   whole map: called (before the filter's right verdict / in cases it never finds) | erased 0.5: called, median s | erased 0.8: called, median s")
for n in (2, 3, 4, 5, 6):
    for bar in (0.04, 0.05, 0.06):
        out = []
        W = {k: v["whole"] for k, v in D.items()}
        before = never = found = nofound = 0
        for c in W.values():
            x = call(c["rows"], n, bar); v = c["verdict"]
            ok = v and v[1] is not None and v[1] < RIGHT_M
            found += bool(ok); nofound += not ok
            if x and ok and x[1] < v[0]:
                before += 1
            if x and not ok:
                never += 1
        s = f"  {n}  {bar:.2f}  before a right verdict {before:2d}/{found}, where never right {never:2d}/{nofound}"
        for m in ("D0.5", "D0.8"):
            R = [v[m] for v in D.values() if v[m] is not None]
            xs = [call(c["rows"], n, bar) for c in R]
            ts = sorted(x[1] for x in xs if x)
            enough = sum(1 for c in R if sum(1 for r in c["rows"] if r["g"] is not None) >= n)
            s += f" | {len(ts):2d}/{len(R)} (of {enough} with ≥ {n} stands), {ts[len(ts)//2] if ts else float('nan'):.0f} s"
        print(s)
