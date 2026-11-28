"""sig.py: method 7 — place signatures from experience.

Before the cut every stand left a view at a tracked pose. A signature is that
view turned to the map's axes (the gyro gives the heading after a carry too)
and read as a range per 10 degrees of bearing. After the carry a stop's
signature is looked up among the old ones: the nearest names a place the duck
has stood at, and the map search is then only asked around it.
"""
import math
import numpy as np
from core import *
import methods as M

NB = 36


def signature(P, yaw):
    q = rot_pts(P[:, :2], yaw)
    b = ((np.degrees(np.arctan2(q[:, 1], q[:, 0])) % 360) // 10).astype(int)
    r = np.hypot(q[:, 0], q[:, 1])
    s = np.full(NB, np.nan)
    for k in range(NB):
        v = r[b == k]
        if len(v) >= 2:
            s[k] = np.median(v)
    return s


def sig_dist(a, b, min_common=5, frac=0.6):
    best = np.inf
    na = int(np.isfinite(a).sum())
    for sh in (-1, 0, 1):
        bb = np.roll(b, sh)
        m = np.isfinite(a) & np.isfinite(bb)
        if m.sum() >= max(min_common, frac * na):
            best = min(best, float(np.mean(np.abs(a[m] - bb[m]))))
    return best


def database(c, n=3):
    pre = [f for f in c.frames if f["t"] < c.t1 and f["tracking"]]
    S = c.stops(frames=pre)
    db = []
    for k, s in enumerate(S):
        P = [s["pts"][:, :2]]
        for old in S[max(0, k - n + 1):k]:
            rel = between(s["pose"], old["pose"])
            if math.hypot(rel[0], rel[1]) < 1.0:
                P.append(rot_pts(old["pts"][:, :2], rel[2]) + np.array(rel[:2]))
        P = np.vstack(P)
        if len(P) >= 15:
            db.append((s["pose"], signature(P, s["pose"][2]), signature(s["pts"], s["pose"][2])))
    return db


def lookup(db, o, which=1, use="Pn"):
    """Database entries by distance to the stop's signature: [(dist, pose)]."""
    sg = signature(o[use], o["hint"][2])
    out = [(sig_dist(sg, e[which]), e[0]) for e in db]
    return sorted((x for x in out if np.isfinite(x[0])), key=lambda x: x[0])


def claim(c, db, o, bar=0.06, margin=0.01, far=0.40, r_cells=10, refine_bar=0.05, which=1, use="Pn"):
    """The place the signature names, refined on the map: pose or None."""
    L = lookup(db, o, which, use)
    if not L or L[0][0] > bar:
        return None
    d0, p0 = L[0]
    rival = next((d for d, p in L[1:] if math.hypot(p[0] - p0[0], p[1] - p0[1]) > far), None)
    if rival is not None and rival - d0 < margin:
        return None
    C = o["Cn"] if use == "Pn" else o["C1"]
    if C is None:
        return None
    lm = M.local_min(C, c, (p0[0], p0[1], o["hint"][2]), o["hint"][2], r_cells=r_cells, dk=len(M.DELTAS))
    if lm is None or lm[0] > refine_bar:
        return None
    return lm[1]


def signatures(c, obs, db, agree=0.25, apart=0.15, two=True, **kw):
    cands = []
    for o in obs:
        if o["reset"]:
            cands = []
        if o["Cn"] is None:
            continue
        p = claim(c, db, o, **kw)
        if p is None:
            continue
        if not two:
            return M.verdict(c, o, p)
        ok = any(math.hypot(*(np.array(comp(pl, between(th, o["odom"]))[:2]) - np.array(p[:2]))) <= agree and math.hypot(th[0] - o["odom"][0], th[1] - o["odom"][1]) >= apart for pl, th in cands)
        cands = (cands + [(p, o["odom"])])[-3:]
        if ok:
            return M.verdict(c, o, p)
    return None
