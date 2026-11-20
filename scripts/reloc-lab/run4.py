"""run4.py: the frozen variants on a case set (LABK=k3 for the held-out one)."""
import sys, numpy as np, pickle, os, re
from multiprocessing import Pool
from core import *
import methods as M
def run(name):
    c = Case(name); R = {}
    own = M.observe(c); walk = M.walking(c); mw = M.merged(own, walk)
    R["2  two stops"] = M.two_stops(c, own)
    R["5  delayed need 4 lead 3"] = M.delayed(c, own, need=4, lead=3)
    R["4  filter, stops only, mass .95"] = M.bayes2(c, own)
    R["4b filter + walking, mass .95 (no fit check)"] = M.bayes2(c, mw)
    R["F  filter + walking x3, mass .9, fit .04  (frozen)"] = M.bayes2(c, mw, mass=0.9, abs_bar=0.04)
    R["F  ... mass .95"] = M.bayes2(c, mw, mass=0.95, abs_bar=0.04)
    R["F  ... fit .03"] = M.bayes2(c, mw, mass=0.9, abs_bar=0.03)
    R["F  ... fit .05"] = M.bayes2(c, mw, mass=0.9, abs_bar=0.05)
    R["F  ... walking x6"] = M.bayes2(c, mw, mass=0.9, abs_bar=0.04, walk_scale=6.0)
    R["F  ... fit at 2 stops"] = M.bayes2(c, mw, mass=0.9, abs_bar=0.04, abs_stops=2)
    return name, R
if __name__ == "__main__":
    with Pool(4) as p: out = dict(p.map(run, cases()))
    pickle.dump(out, open(f"run4-{os.environ.get('LABK','k2')}.pkl", "wb"))
    P = {}
    for l in open(K / "abl-base.txt"):
        m = re.search(r'after\s+([\d.]+) s \| global\s+([\d.]+) cm', l); P[l.split()[0]] = (float(m.group(1)), float(m.group(2)) / 100) if m else None
    tally("Pollen 0.21.1", P)
    for k in next(iter(out.values())):
        tally(k, {n: r[k] for n, r in out.items()})
    F = "F  filter + walking x3, mass .9, fit .04  (frozen)"
    ok = lambda v: bool(v) and v[1] is not None and v[1] < RIGHT_M
    bad = lambda v: bool(v) and v[1] is not None and v[1] >= RIGHT_M
    a = [(ok(P[n]), ok(out[n][F])) for n in out]
    print("both right", sum(x and y for x, y in a), "| Pollen only", sum(x and not y for x, y in a), "| filter only", sum(y and not x for x, y in a), "| neither", sum(not x and not y for x, y in a))
    # intersections with Pollen as a second witness
    agree = lambda n: ok(P[n]) and ok(out[n][F])
    union_r = sum(ok(P[n]) or ok(out[n][F]) for n in out); union_w = sum((bad(P[n]) and not ok(out[n][F])) or (bad(out[n][F]) and not ok(P[n])) for n in out)
    print("either one (first to answer would need a referee): right at most", union_r, "| wrong at most", sum(bad(P[n]) or bad(out[n][F]) for n in out))
    for n in sorted(out):
        v, p = out[n][F], P[n]
        f = lambda v: "    —    " if not v or v[1] is None else f"{'ok ' if v[1] < RIGHT_M else 'NO '}{100*v[1]:3.0f}@{v[0]:3.0f}s"
        print(f"   {n:18s} Pollen {f(p)}  filter {f(v)}")
