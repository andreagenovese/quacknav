"""offmap2.py: which check stops the filter's false verdicts where the map has nothing?

offmap.py found two kinds on the map erased 0.5 m around the duck's path: a
lookalike place that two stands fit, and a belief that gathered on a place
while no stand fitted anywhere, then passed on the one stand that did. The
frozen verdict asks only the latest stand to fit. Here the place must also
explain the stands before it: carried back by odometry, their joined views
must fit there too.

Variants (heading window ±14°, as shipped):
  A  frozen: the latest stand fits within 4 cm
  B  and the stand before it, carried back, within 4 cm
  C  ... within 5 cm
  D  and the two stands before it (those there are), within 5 cm
  E  and the two stands before it (three stands at least), within 5 cm
Output: offmap2-<LABK>.json; with `read`, the tables.
"""
import json, math, os, sys
import numpy as np
from core import *
import methods as M
from offmap import erased

M.DELTAS = np.radians(np.arange(-14, 15, 2))
VARIANTS = {"A": (0, 0.04, 0), "B": (1, 0.04, 1), "C": (1, 0.05, 1), "D": (2, 0.05, 1), "E": (2, 0.05, 2)}
MASS, FIT_M = 0.9, 0.04


def judge(c, mw, back, back_bar, need):
    F, hist = M.Bayes(c), []
    for o in mw:
        if o.get("reset"):
            hist = []
        if not F.step(o) or o.get("walk") or o["Cn"] is None:
            continue
        pose, near = F.peak(o)
        lm = M.local_min(o["Cn"], c, pose, o["hint"][2], r_cells=2, dk=1)
        ok = near >= MASS and F.n >= 2 and F.travelled(o) >= 0.15 and lm is not None and lm[0] <= FIT_M
        if ok and back:
            prev = hist[-back:]
            ok = len(prev) >= need
            for p in prev:
                there = comp(lm[1], between(tuple(o["odom"]), tuple(p["odom"])))
                f = M.local_min(p["Cn"], c, there, p["hint"][2], r_cells=4, dk=1)
                ok = ok and f is not None and f[0] <= back_bar
        if ok:
            return M.verdict(c, o, lm[1])
        hist.append(o)
    return None


def run(c):
    mw = M.merged(M.observe(c), M.walking(c))
    return {k: judge(c, mw, *v) for k, v in VARIANTS.items()}


def read():
    D = {}
    for lab in ("k2", "k3"):
        D.update({f"{lab}/{k}": v for k, v in json.load(open(f"offmap2-{lab}.json")).items()})
    for m in ("whole", "D0.5", "D0.8"):
        R = [v[m] for v in D.values() if v[m] is not None]
        print(f"\n{m}: {len(R)} cases")
        for k in VARIANTS:
            v = [r[k] for r in R]
            right = sorted(x[0] for x in v if x and x[1] is not None and x[1] < RIGHT_M)
            wrong = [x for x in v if x and x[1] is not None and x[1] >= RIGHT_M]
            print(f"  {k}: right {len(right):2d}  wrong {len(wrong):2d} ({', '.join(f'{100*x[1]:.0f}' for x in wrong)} cm)  none {len(v) - len(right) - len(wrong):2d}  median to right {right[len(right)//2] if right else float('nan'):.0f} s")


if __name__ == "__main__":
    if sys.argv[1:] == ["read"]:
        read(); sys.exit()
    lab = os.environ.get("LABK", "k2")
    out = {}
    for name in cases():
        c = Case(name)
        R = {"whole": run(c)}
        for Dm in (0.5, 0.8):
            e = erased(c, Dm)
            R[f"D{Dm}"] = None if e is None else run(e)
        out[name] = R
        print(name, R, flush=True)
    json.dump(out, open(f"offmap2-{lab}.json", "w"))
