"""sim2.py: why the real path does worse than any simulated walk, with the same ray-cast views.
Swaps in, one at a time: the true heading for the gyro's hint, the true motion for the odometry."""
import json, math, os, sys
import numpy as np
from multiprocessing import Pool
from core import *
import methods as M
import sim as S

def actual(c, W, seed, true_hint=False, true_odom=False):
    rng = np.random.default_rng(seed); F = M.Bayes(c); prev_t = c.t2; legs = []
    for s in c.stops():
        g = c.truth(s["t0"])
        if g is None:
            continue
        hint = c.carried(s["odom"])
        if true_hint: hint = (hint[0], hint[1], g[2])
        odom = (g[0], g[1], g[2]) if true_odom else s["odom"]
        if true_odom and not true_hint:
            # true motion, in a frame turned by the hint's error
            e = wrap(hint[2] - g[2]); odom = (math.cos(e) * g[0] - math.sin(e) * g[1], math.sin(e) * g[0] + math.cos(e) * g[1], hint[2])
        P = W.view(g[0], g[1], g[2], rng)
        o = dict(odom=odom, hint=hint, walk=False, reset=any(prev_t <= a <= s["t0"] for a, _ in c.resets),
                 C1=c.field.cost(P, hint[2] + M.DELTAS) if len(P) >= 8 else None)
        prev_t = s["t1"]
        if F.step(o):
            pose, near = F.peak(o)
            if near >= S.MASS and F.n >= S.MIN_STANDS and F.travelled(o) >= S.MIN_TRAVEL:
                lm = M.local_min(o["C1"], c, pose, hint[2], r_cells=2, dk=1)
                if lm is not None and lm[0] <= S.FIT_M:
                    return F.n - 1, math.hypot(lm[1][0] - g[0], lm[1][1] - g[1])
    return None

def stats(c):
    """The real path after the carry: stands, metres between them, the hint's error."""
    St = [(s, c.truth(s["t0"])) for s in c.stops()]; St = [(s, g) for s, g in St if g]
    d = [math.hypot(b[1][0] - a[1][0], b[1][1] - a[1][1]) for a, b in zip(St, St[1:])]
    e = [abs(math.degrees(wrap(c.carried(s["odom"])[2] - g[2]))) for s, g in St]
    od = [abs(math.hypot(*between(a[0]["odom"], b[0]["odom"])[:2]) - dd) for (a, b), dd in zip(zip(St, St[1:]), d)]
    return len(St), d, e, od

def case(name):
    c = Case(name); W = S.World(c); n, d, e, od = stats(c)
    R = {k: [actual(c, W, s, **kw) for s in range(3)] for k, kw in [("real odometry, gyro hint", {}), ("true heading", dict(true_hint=True)), ("true motion", dict(true_odom=True)), ("both true", dict(true_hint=True, true_odom=True))]}
    return name, R, n, d, e, od, len(c.resets)

if __name__ == "__main__":
    with Pool(4) as p: out = p.map(case, cases())
    print(os.environ.get("LABK", "k2"), "stands per case", np.percentile([o[2] for o in out], [10, 50, 90]), "| m between stands", np.percentile(sum((o[3] for o in out), []), [10, 50, 90]).round(2),
          "| hint error deg", np.percentile(sum((o[4] for o in out), []), [50, 90, 99]).round(1), "| odometry leg error m", np.percentile(sum((o[5] for o in out), []), [50, 90, 99]).round(2), "| cases with a real pick-up", sum(o[6] > 0 for o in out))
    for k in out[0][1]:
        v = [x for o in out for x in o[1][k]]
        r = [x for x in v if x and x[1] < RIGHT_M]; w = [x for x in v if x and x[1] >= RIGHT_M]
        print(f"  {k:26s} right {len(r):3d}/{len(v)}  wrong {len(w):2d}  none {len(v)-len(r)-len(w):3d}")
    bad = [(o[0], o[2], round(float(np.sum(o[3])), 2), round(float(np.max(o[4])) if o[4] else 0, 1)) for o in out if not any(x and x[1] < RIGHT_M for x in o[1]["real odometry, gyro hint"])]
    print("  never right:", bad)
