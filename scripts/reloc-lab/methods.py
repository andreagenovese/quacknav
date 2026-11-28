"""methods.py: ToF-only relocalization methods on the offline bench.

Each method reads a case's observations (stop views after the carry, with the
cost of each at every pose of the map) and returns its first verdict:
(seconds after the carry, error in metres) or None.
"""
import math
import numpy as np
from scipy import ndimage
from core import *

DELTAS = np.radians(np.arange(-8, 9, 2))   # heading offsets around the gyro's hint


def observe(c, S=None, field=None, comp_n=3, costfn=None):
    """Per stop: time, odometry, hint, the cost volumes of the stop alone and of the
    composite (C[delta, i, j]), span and size."""
    S = c.stops() if S is None else S
    field = field or c.field
    obs = []
    for k, s in enumerate(S):
        hint = c.carried(s["odom"])
        yaws = hint[2] + DELTAS
        P1, Pn = s["pts"], composite(S, k, comp_n)
        # composites never join across a real pick-up
        lo = k
        while lo > 0 and k - lo < comp_n - 1 and not any(S[lo - 1]["t1"] <= a <= s["t0"] for a, _ in c.resets):
            lo -= 1
        Pn = composite(S[lo:k + 1], k - lo, comp_n)
        f = (lambda P: costfn(P, yaws)) if costfn else (lambda P: field.cost(P[:, :2], yaws, hits=True))
        o = dict(k=k, t0=s["t0"], t1=s["t1"], odom=s["odom"], hint=hint, yaws=yaws, n1=len(P1), nn=len(Pn), span1=span_deg(P1), spann=span_deg(Pn), P1=P1, Pn=Pn)
        o["C1"], o["H1"] = f(P1) if len(P1) >= 8 else (None, None)
        o["Cn"], o["Hn"] = f(Pn) if len(Pn) >= 15 else (None, None)
        o["reset"] = any(a >= (S[k - 1]["t1"] if k else c.t2) and a <= s["t0"] for a, _ in c.resets)
        obs.append(o)
    return obs


def verdict(c, o, pose):
    return (o["t1"] - c.t2, c.err(o["t0"], pose))


# ---- 2: one view, two stops agreeing (what the mapper's stop-views branch does) ----
def two_stops(c, obs, bar=0.03, margin=0.01, agree=0.25, apart=0.15, min_span=60, hit=0.0, keep=3):
    cands = []
    for o in obs:
        if o["reset"]:
            cands = []
        if o["Cn"] is None or o["spann"] < min_span:
            continue
        B = basins(o["Cn"], o["yaws"], c, top=2)
        if not B:
            continue
        b = B[0]
        if b[3] > bar or (len(B) > 1 and B[1][3] - b[3] < margin):
            continue
        if hit and o["Hn"][b[4]] < hit:
            continue
        ok = False
        for place, then in cands:
            pred = comp(place, between(then, o["odom"]))
            if math.hypot(pred[0] - b[0], pred[1] - b[1]) <= agree and abs(wrap(pred[2] - b[2])) <= 0.07 and math.hypot(then[0] - o["odom"][0], then[1] - o["odom"][1]) >= apart:
                ok = True
        cands = (cands + [(b[:3], o["odom"])])[-keep:]
        if ok:
            return verdict(c, o, b[:3])
    return None


# ---- 5: hypotheses kept alive and decided late ----
def local_min(C, c, pose, hint_yaw, r_cells=4, dk=1):
    """The best cost near a predicted pose: (cost, pose) within r_cells and dk heading bins."""
    i, j = c.cell_of(pose[0], pose[1])
    k = int(round((wrap(pose[2] - hint_yaw) - DELTAS[0]) / (DELTAS[1] - DELTAS[0])))
    k = min(max(k, 0), len(DELTAS) - 1)
    i0, i1, j0, j1 = max(i - r_cells, 0), min(i + r_cells + 1, c.h), max(j - r_cells, 0), min(j + r_cells + 1, c.w)
    k0, k1 = max(k - dk, 0), min(k + dk + 1, len(DELTAS))
    if i0 >= i1 or j0 >= j1:
        return None
    sub = C[k0:k1, i0:i1, j0:j1]
    a = np.unravel_index(np.argmin(sub), sub.shape)
    x, y = c.xy_of(i0 + a[1], j0 + a[2])
    return float(sub[a]), (x, y, hint_yaw + DELTAS[k0 + a[0]])


def delayed(c, obs, bar_new=0.04, bar_ok=0.04, bar_bad=0.06, need=3, lead=2, top=5, apart=0.15, rival_m=0.25, min_span=60, use="Cn", follow=True, score="count"):
    """Every stop's good basins become hypotheses; each later stop judges every hypothesis
    at the place odometry carries it to. The verdict waits until one has `need` agreeing
    stops apart and leads every rival elsewhere by `lead`."""
    H = []
    for o in obs:
        if o["reset"]:
            H = []
        C = o[use]
        if C is None or (o["spann"] if use == "Cn" else o["span1"]) < min_span:
            continue
        best = float(np.where(c.free, C.min(0), np.inf).min())
        for h in H:
            pred = comp(h["pose"], between(h["odom"], o["odom"]))
            lm = local_min(C, c, pred, o["hint"][2])
            if lm is None:
                h["bad"] += 1; continue
            cost, at = lm
            h["sum"] += cost - best; h["n"] += 1
            if cost <= bar_ok:
                if math.hypot(o["odom"][0] - h["spot"][0], o["odom"][1] - h["spot"][1]) >= apart:
                    h["ok"] += 1; h["spot"] = o["odom"]
                h["bad"] = 0
                if follow:
                    h["pose"], h["odom"] = at, o["odom"]
            elif cost > bar_bad:
                h["bad"] += 1
        H = [h for h in H if h["bad"] < 2]
        for b in basins(C, o["yaws"], c, top=top):
            if b[3] > bar_new:
                break
            near = False
            for h in H:
                pred = comp(h["pose"], between(h["odom"], o["odom"]))
                if math.hypot(pred[0] - b[0], pred[1] - b[1]) < 0.15:
                    near = True
            if not near:
                H.append(dict(pose=b[:3], odom=o["odom"], spot=o["odom"], ok=1, bad=0, sum=0.0, n=0))
        if not H:
            continue
        H.sort(key=lambda h: (-h["ok"], h["sum"] / max(h["n"], 1)))
        top_h = H[0]
        now = comp(top_h["pose"], between(top_h["odom"], o["odom"]))
        rivals = [h for h in H[1:] if math.hypot(*(np.array(comp(h["pose"], between(h["odom"], o["odom"]))[:2]) - np.array(now[:2]))) > rival_m]
        if top_h["ok"] >= need and all(top_h["ok"] >= h["ok"] + lead for h in rivals):
            return verdict(c, o, now)
    return None


# ---- 4: Bayes filter on the grid (what a particle filter converges to) ----
def shift_blur(B, d_cells, sigma_cells):
    out = ndimage.shift(B, (d_cells[1], d_cells[0]), order=1, mode="constant", cval=0.0)
    return ndimage.gaussian_filter(out, sigma_cells, mode="constant") if sigma_cells > 0 else out


def bayes(c, obs, s=0.01, eps=0.02, mass=0.9, radius=0.15, sigma0=0.02, alpha=0.10, use="C1", min_obs=2, min_travel=0.15, min_span=0, hold=1, trace=None):
    """Belief over (heading offset, y, x) on the map's own cells. Odometry shifts it
    (each heading offset by its own vector) and blurs it; a stop view multiplies it
    by exp(-cost / s). The verdict: `mass` of the belief within `radius` of the peak,
    after `min_obs` views and `min_travel` between them, `hold` updates in a row."""
    free = c.free.astype(np.float32)
    def uniform():
        B = np.repeat(free[None], len(DELTAS), 0)
        return B / B.sum()
    B, prev, n_obs, first, held = uniform(), None, 0, None, 0
    r = int(round(radius / c.cell))
    ii, jj = np.ogrid[-r:r + 1, -r:r + 1]
    disk = (ii * ii + jj * jj <= r * r).astype(np.float32)
    for o in obs:
        if o["reset"]:
            B, prev, n_obs, first, held = uniform(), None, 0, None, 0
        if prev is not None:
            d = between(prev["odom"], o["odom"])
            dist = math.hypot(d[0], d[1])
            sig = math.hypot(sigma0, alpha * dist) / c.cell
            for k, dl in enumerate(DELTAS):
                h = prev["hint"][2] + dl
                dx = math.cos(h) * d[0] - math.sin(h) * d[1]
                dy = math.sin(h) * d[0] + math.cos(h) * d[1]
                B[k] = shift_blur(B[k], (dx / c.cell, dy / c.cell), sig)
            B = ndimage.gaussian_filter1d(B, 0.5, axis=0, mode="nearest") * free
            B /= max(B.sum(), 1e-30)
        prev = o
        C = o[use]
        if C is None or (o["spann"] if use == "Cn" else o["span1"]) < min_span:
            continue
        L = np.exp(-(C - C.min()) / s)
        B = B * L
        B /= max(B.sum(), 1e-30)
        if eps:
            B = (1 - eps) * B + eps * uniform()
        n_obs += 1
        first = first or o["odom"]
        m = B.sum(0)
        i, j = np.unravel_index(np.argmax(ndimage.convolve(m, disk, mode="constant")), m.shape)
        near = float(m[max(i - r, 0):i + r + 1, max(j - r, 0):j + r + 1].sum())
        k = int(np.argmax(B[:, i, j]))
        x, y = c.xy_of(i, j)
        pose = (x, y, o["hint"][2] + DELTAS[k])
        if trace is not None:
            trace.append((o["t0"], near, c.err(o["t0"], pose)))
        travelled = math.hypot(o["odom"][0] - first[0], o["odom"][1] - first[1])
        held = held + 1 if near >= mass else 0
        if held >= hold and n_obs >= min_obs and travelled >= min_travel:
            return verdict(c, o, pose)
    return None


# ---- views from elsewhere, walking frames, and the filter as an object (for intersections) ----
def pollen_stops(c):
    """Pollen's own stop views (pstops.jsonl, dumped from its mapper) on our clock and
    our odometry: `one` is the stop alone, `occ` its composite."""
    import json
    ft = np.array([f["t"] for f in c.frames])
    out = []
    for l in open(c.dir / "pstops.jsonl"):
        j = json.loads(l)
        t0, t1 = (j["t0"] - c.T0) / 1e9, (j["t1"] - c.T0) / 1e9
        if t0 < c.t2 or t0 > c.t_end or len(j["one"]) < 3:
            continue
        f = c.frames[min(int(np.searchsorted(ft, t0)), len(ft) - 1)]
        z = lambda a: np.c_[np.array(a, float), np.zeros(len(a))]
        out.append(dict(t0=t0, t1=t1, odom=tuple(f["odom"]), pose=tuple(f["pose"]), pts=z(j["one"]), comp=z(j["occ"]), frames=j["frames"]))
    return out


def observe_given(c, S):
    """As observe, for stops that bring their own composite."""
    obs = []
    for k, s in enumerate(S):
        hint = c.carried(s["odom"]); yaws = hint[2] + DELTAS
        P1, Pn = s["pts"], s["comp"]
        o = dict(k=k, t0=s["t0"], t1=s["t1"], odom=s["odom"], hint=hint, yaws=yaws, n1=len(P1), nn=len(Pn), span1=span_deg(P1), spann=span_deg(Pn), P1=P1, Pn=Pn)
        o["C1"], o["H1"] = c.field.cost(P1[:, :2], yaws, hits=True) if len(P1) >= 8 else (None, None)
        o["Cn"], o["Hn"] = c.field.cost(Pn[:, :2], yaws, hits=True) if len(Pn) >= 15 else (None, None)
        o["reset"] = any(a >= (S[k - 1]["t1"] if k else c.t2) and a <= s["t0"] for a, _ in c.resets)
        obs.append(o)
    return obs


def walking(c, chunk=16, min_hits=2, min_pts=8):
    """What the duck sees while it walks, a second at a time: cells two frames agree on."""
    out, cur = [], []
    def close():
        nonlocal cur
        if len(cur) >= chunk // 2:
            o0 = tuple(cur[0]["odom"]); cells = {}
            for f in cur:
                rel = between(o0, tuple(f["odom"])); cs, sn = math.cos(rel[2]), math.sin(rel[2]); seen = set()
                for x, y, z in f["hits"]:
                    seen.add((math.floor((rel[0] + cs * x - sn * y) / STOP_CELL), math.floor((rel[1] + sn * x + cs * y) / STOP_CELL)))
                for k in seen:
                    cells[k] = cells.get(k, 0) + 1
            P = np.array([[(k[0] + 0.5) * STOP_CELL, (k[1] + 0.5) * STOP_CELL] for k, v in cells.items() if v >= min_hits])
            if len(P) >= min_pts:
                hint = c.carried(o0); yaws = hint[2] + DELTAS
                out.append(dict(t0=cur[0]["t"], t1=cur[-1]["t"], odom=o0, hint=hint, yaws=yaws, C1=c.field.cost(P, yaws), Cn=None, span1=span_deg(P), spann=0, walk=True, reset=False, P1=P))
        cur = []
    for f in c.after:
        if f["still"] or any(a <= f["t"] <= b for a, b in c.resets):
            close(); continue
        cur.append(f)
        if len(cur) >= chunk:
            close()
    close()
    return out


def merged(obs, walk):
    """Stops and walking seconds in time order; a stop's reset flag stays on the stop."""
    return sorted(obs + walk, key=lambda o: o["t0"])


class Bayes:
    """The grid filter as an object: step(o) after every observation, then ask it."""

    def __init__(self, c, s=0.01, eps=0.02, sigma0=0.02, alpha=0.10, use="C1", walk_scale=3.0, radius=0.15):
        self.c, self.s, self.eps, self.sigma0, self.alpha, self.use, self.walk_scale = c, s, eps, sigma0, alpha, use, walk_scale
        self.free = c.free.astype(np.float32)
        r = self.r = int(round(radius / c.cell))
        ii, jj = np.ogrid[-r:r + 1, -r:r + 1]
        self.disk = (ii * ii + jj * jj <= r * r).astype(np.float32)
        self.restart()

    def uniform(self):
        B = np.repeat(self.free[None], len(DELTAS), 0)
        return B / B.sum()

    def restart(self):
        self.B, self.prev, self.n, self.first = self.uniform(), None, 0, None

    def step(self, o, prior=None):
        c = self.c
        if o.get("reset"):
            self.restart()
        if self.prev is not None:
            d = between(self.prev["odom"], o["odom"])
            sig = math.hypot(self.sigma0, self.alpha * math.hypot(d[0], d[1])) / c.cell
            for k, dl in enumerate(DELTAS):
                h = self.prev["hint"][2] + dl
                self.B[k] = shift_blur(self.B[k], ((math.cos(h) * d[0] - math.sin(h) * d[1]) / c.cell, (math.sin(h) * d[0] + math.cos(h) * d[1]) / c.cell), sig)
            self.B = ndimage.gaussian_filter1d(self.B, 0.5, axis=0, mode="nearest") * self.free
            self.B /= max(self.B.sum(), 1e-30)
        self.prev = o
        C = o["C1"] if o.get("walk") else o[self.use]
        if C is None:
            return False
        s = self.s * (self.walk_scale if o.get("walk") else 1.0)
        self.B = self.B * np.exp(-(C - C.min()) / s)
        if prior is not None:
            self.B = self.B * prior[None]
        self.B /= max(self.B.sum(), 1e-30)
        if self.eps:
            self.B = (1 - self.eps) * self.B + self.eps * self.uniform()
        if not o.get("walk"):
            self.n += 1
            self.first = self.first or o["odom"]
        return True

    def peak(self, o):
        c, r = self.c, self.r
        m = self.B.sum(0)
        i, j = np.unravel_index(np.argmax(ndimage.convolve(m, self.disk, mode="constant")), m.shape)
        near = float(m[max(i - r, 0):i + r + 1, max(j - r, 0):j + r + 1].sum())
        x, y = c.xy_of(i, j)
        return (x, y, o["hint"][2] + DELTAS[int(np.argmax(self.B[:, i, j]))]), near

    def mass_at(self, pose, radius=0.25):
        c = self.c
        i, j = c.cell_of(pose[0], pose[1]); r = int(round(radius / c.cell))
        return float(self.B[:, max(i - r, 0):i + r + 1, max(j - r, 0):j + r + 1].sum())

    def travelled(self, o):
        return math.hypot(o["odom"][0] - self.first[0], o["odom"][1] - self.first[1]) if self.first else 0.0


def bayes2(c, obs, mass=0.95, hold=1, min_obs=2, min_travel=0.15, prior_of=None, abs_bar=None, abs_use="Cn", abs_stops=1, abs_apart=0.15, hit_min=0.0, trace=None, **kw):
    """bayes() again on the object, taking walking seconds and a per-stop prior too.
    With abs_bar the verdict also needs the place to fit in absolute terms: at
    `abs_stops` stops (apart) the stop's view costs no more than abs_bar there —
    the filter alone only ranks places, and ranks them even when the true one is
    not on the map."""
    F, held, fits = Bayes(c, **kw), 0, []
    for o in obs:
        if o.get("reset"):
            held, fits = 0, []
        if not F.step(o, prior_of(o) if prior_of and not o.get("walk") else None):
            continue
        pose, near = F.peak(o)
        held = held + 1 if near >= mass else 0
        if trace is not None:
            trace.append((o["t0"], near, c.err(o["t0"], pose), bool(o.get("walk"))))
        if abs_bar is not None:
            if o.get("walk") or o[abs_use] is None:
                continue
            lm = local_min(o[abs_use], c, pose, o["hint"][2], r_cells=2, dk=1)
            good = lm is not None and lm[0] <= abs_bar
            if good and hit_min:
                H = o["Hn" if abs_use == "Cn" else "H1"]
                i, j = c.cell_of(lm[1][0], lm[1][1]); k = int(round((wrap(lm[1][2] - o["hint"][2]) - DELTAS[0]) / (DELTAS[1] - DELTAS[0])))
                good = H[min(max(k, 0), len(DELTAS) - 1), i, j] >= hit_min
            # stops that fit, carried to now, must still be this place
            fits = [(p, od) for p, od in fits if math.hypot(*(np.array(comp(p, between(od, o["odom"]))[:2]) - np.array(pose[:2]))) <= 0.25]
            if not good:
                continue
            n_apart = 1 + sum(1 for _, od in fits if math.hypot(od[0] - o["odom"][0], od[1] - o["odom"][1]) >= abs_apart)
            fits.append((lm[1], o["odom"]))
            if n_apart < abs_stops:
                continue
            pose = lm[1]
        if held >= hold and F.n >= min_obs and F.travelled(o) >= min_travel:
            return verdict(c, o, pose)
    return None


def two_and_bayes(c, obs, need_mass=0.5, radius=0.25, bayes_kw={}, **kw):
    """Intersection: the two-stop rule proposes, the filter must hold the same place."""
    F, cands = Bayes(c, **bayes_kw), []
    bar, margin, agree, apart, min_span = kw.get("bar", 0.03), kw.get("margin", 0.01), kw.get("agree", 0.25), kw.get("apart", 0.15), kw.get("min_span", 60)
    for o in obs:
        if o.get("reset"):
            cands = []
        F.step(o)
        if o.get("walk") or o["Cn"] is None or o["spann"] < min_span:
            continue
        B = basins(o["Cn"], o["yaws"], c, top=2)
        if not B or B[0][3] > bar or (len(B) > 1 and B[1][3] - B[0][3] < margin):
            continue
        b = B[0]
        ok = any(math.hypot(*(np.array(comp(pl, between(th, o["odom"]))[:2]) - np.array(b[:2]))) <= agree and math.hypot(th[0] - o["odom"][0], th[1] - o["odom"][1]) >= apart for pl, th in cands)
        cands = (cands + [(b[:3], o["odom"])])[-3:]
        if ok and F.mass_at(b, radius) >= need_mass:
            return verdict(c, o, b[:3])
    return None


def first_of(*vs):
    vs = [v for v in vs if v]
    return min(vs, key=lambda v: v[0]) if vs else None
