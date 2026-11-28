"""sim.py: does choosing where to walk while lost make the filter decide sooner?

The recorded runs cannot be walked again, so the duck is walked on each case's
own map: it starts where the camera saw it after the carry, a stand's view is
ray-cast from the map's walls as the real ones look (a forward sector of about
110°, returns within 1.1 m, 2.5 cm cells, noise and drop-outs), odometry is
noisy, and the grid filter is the lab's. Every policy picks one of eight map
directions per leg, among those the duck can see are open:

  actual      the stands of the real run, views ray-cast (how optimistic the model is)
  random      any open direction but straight back
  straight    keep the heading; at a wall, a random open one
  compass θ   the open direction nearest to a fixed map direction ("always north")
  separating  the direction where the live hypotheses predict the most different views

Reported: verdicts right / wrong / none within LEGS legs, and legs to the verdict.
"""
import json, math, os, sys
import numpy as np
from multiprocessing import Pool
from scipy import ndimage
from core import *
import methods as M

LEGS, LEG_M, STEP_M = 12, 0.45, 0.05
HALF_FOV, RANGE_M, RAY_DEG = math.radians(float(os.environ.get("FOV", "55"))), float(os.environ.get("RANGE", "1.1")), 1.5
NOISE_M, DROP = float(os.environ.get("NOISE", "0.01")), float(os.environ.get("DROP", "0.2"))
CLEAR_M = 0.06
DIRS = np.radians(np.arange(0, 360, 45))
MASS, FIT_M, MIN_STANDS, MIN_TRAVEL = 0.9, 0.04, 2, 0.15


class World:
    def __init__(self, c):
        self.c = c
        self.dist = ndimage.distance_transform_edt(~c.walls) * c.cell
        self.open = c.free & (self.dist >= CLEAR_M)

    def is_open(self, x, y):
        i, j = self.c.cell_of(x, y)
        return 0 <= i < self.c.h and 0 <= j < self.c.w and bool(self.open[i, j])

    def walk(self, x, y, th, far=LEG_M):
        """Where a leg along th ends: as far as the cells stay open."""
        d = 0.0
        while d + STEP_M <= far + 1e-9 and self.is_open(x + (d + STEP_M) * math.cos(th), y + (d + STEP_M) * math.sin(th)):
            d += STEP_M
        return x + d * math.cos(th), y + d * math.sin(th), d

    def view(self, x, y, th, rng=None):
        """The stand's view from (x, y) facing th, in the body's frame."""
        c, out = self.c, []
        for a in np.arange(-HALF_FOV, HALF_FOV + 1e-9, math.radians(RAY_DEG)):
            ca, sa = math.cos(th + a), math.sin(th + a)
            for r in np.arange(c.cell, RANGE_M, c.cell / 2):
                i, j = c.cell_of(x + r * ca, y + r * sa)
                if not (0 <= i < c.h and 0 <= j < c.w):
                    break
                if c.walls[i, j]:
                    if rng is None or rng.random() >= DROP:
                        rr = r + (rng.normal(0, NOISE_M) if rng is not None else 0.0)
                        out.append((rr * math.cos(a), rr * math.sin(a)))
                    break
        if not out:
            return np.zeros((0, 2))
        P = np.array(out)
        return np.unique((np.floor(P / STOP_CELL) + 0.5) * STOP_CELL, axis=0)

    def cost_at(self, P, x, y, th):
        """Mean clamped distance to the walls of a view placed at a pose."""
        c = self.c
        q = rot_pts(P, th) + (x, y)
        j = np.clip(((q[:, 0] - c.x0) / c.cell).astype(int), 0, c.w - 1)
        i = np.clip(((q[:, 1] - c.y0) / c.cell).astype(int), 0, c.h - 1)
        return float(np.minimum(self.dist[i, j], DMAX).mean())


def hypotheses(F, o, top=5, sep_m=0.25, floor=0.03):
    """The belief's heaviest places, each with the mass around it."""
    c = F.c
    m = ndimage.convolve(F.B.sum(0), F.disk, mode="constant")
    out, r = [], int(round(sep_m / c.cell))
    ii, jj = np.ogrid[: m.shape[0], : m.shape[1]]
    for _ in range(top):
        i, j = np.unravel_index(np.argmax(m), m.shape)
        if m[i, j] < floor:
            break
        x, y = c.xy_of(i, j)
        out.append((x, y, o["hint"][2] + M.DELTAS[int(np.argmax(F.B[:, i, j]))], float(m[i, j])))
        m[(ii - i) ** 2 + (jj - j) ** 2 <= r * r] = 0
    return out


def separation(W, H, th):
    """How differently the hypotheses would see after a leg along th."""
    after = []
    for x, y, yaw, w in H:
        nx, ny, d = W.walk(x, y, th)
        after.append((nx, ny, W.view(nx, ny, th), d, w))
    s = 0.0
    for a, (ax, ay, Va, da, wa) in enumerate(after):
        for b, (bx, by, Vb, db, wb) in enumerate(after):
            if a == b:
                continue
            if len(Va) >= 8:
                diff = W.cost_at(Va, bx, by, th)
            else:
                diff = 0.05 if len(Vb) >= 8 else 0.0
            # a leg one hypothesis cannot walk tells them apart too
            diff += 0.05 * min(abs(da - db) / LEG_M, 1.0)
            s += wa * wb * diff
    return s


def run(c, W, policy, seed, start, hint_err):
    """One lost walk. Returns (legs, error m) at the verdict, or None."""
    rng = np.random.default_rng(seed)
    x, y, th = start
    ox, oy = 0.0, 0.0                       # odometry's own frame, heading = truth + hint_err
    F, heading, last = M.Bayes(c), th, None
    for leg in range(LEGS + 1):
        P = W.view(x, y, heading, rng)
        hint = heading + hint_err
        o = dict(odom=(ox, oy, hint), hint=(0.0, 0.0, hint), walk=False, reset=False,
                 C1=c.field.cost(P, hint + M.DELTAS) if len(P) >= 8 else None)
        if F.step(o):
            pose, near = F.peak(o)
            if near >= MASS and F.n >= MIN_STANDS and F.travelled(o) >= MIN_TRAVEL:
                lm = M.local_min(o["C1"], c, pose, hint, r_cells=2, dk=1)
                if lm is not None and lm[0] <= FIT_M:
                    return leg, math.hypot(lm[1][0] - x, lm[1][1] - y)
        if leg == LEGS:
            break
        # the directions the duck can see are open, in the map's frame as it believes it
        can = [d for d in DIRS if W.walk(x, y, d - hint_err, 0.2)[2] >= 0.2 - 1e-9]
        if not can:
            can = [d for d in DIRS if W.walk(x, y, d - hint_err, STEP_M)[2] > 0]
        if not can:
            return None
        fwd = [d for d in can if last is None or abs(wrap(d - last - math.pi)) > 1e-6] or can
        ahead = [d for d in fwd if last is not None and abs(wrap(d - last)) < 1e-6]
        kind = policy[0]
        if kind == "random":
            d = fwd[rng.integers(len(fwd))]
        elif kind == "straight":
            d = ahead[0] if ahead else fwd[rng.integers(len(fwd))]
        elif kind == "compass":
            d = min(fwd, key=lambda q: abs(wrap(q - policy[1])))
        else:
            H = hypotheses(F, o)
            sc = [separation(W, H, q) if len(H) > 1 else 0.0 for q in fwd]
            if max(sc) <= 0:
                d = ahead[0] if ahead else fwd[rng.integers(len(fwd))]
            else:
                d = fwd[int(np.argmax(sc))]
        last = d
        heading = d - hint_err
        x, y, far = W.walk(x, y, heading)
        # odometry: 5 % of the leg and a little sideways slip
        fo = far * (1 + rng.normal(0, 0.05)); so = rng.normal(0, 0.02 * max(far, 0.1))
        ox += fo * math.cos(d) - so * math.sin(d); oy += fo * math.sin(d) + so * math.cos(d)
    return None


def actual(c, W, seed):
    """The real run's stands, their views ray-cast from where the camera saw the duck."""
    rng = np.random.default_rng(seed)
    F = M.Bayes(c)
    for s in c.stops():
        g = c.truth(s["t0"])
        if g is None:
            continue
        hint = c.carried(s["odom"])
        P = W.view(g[0], g[1], g[2], rng)
        o = dict(odom=s["odom"], hint=hint, walk=False, reset=False,
                 C1=c.field.cost(P, hint[2] + M.DELTAS) if len(P) >= 8 else None)
        if F.step(o):
            pose, near = F.peak(o)
            if near >= MASS and F.n >= MIN_STANDS and F.travelled(o) >= MIN_TRAVEL:
                lm = M.local_min(o["C1"], c, pose, hint[2], r_cells=2, dk=1)
                if lm is not None and lm[0] <= FIT_M:
                    return F.n - 1, math.hypot(lm[1][0] - g[0], lm[1][1] - g[1])
    return None


POLICIES = [("random",), ("straight",), ("compass", 0.0), ("compass", math.pi / 2), ("compass", math.pi), ("compass", -math.pi / 2), ("separating",)]
SEEDS = int(os.environ.get("SEEDS", "5"))


def case(name):
    c = Case(name); W = World(c)
    start = None
    for s in c.stops():
        g = c.truth(s["t0"])
        if g is not None:
            start = g
            if W.is_open(g[0], g[1]):
                break
    if start is None:
        return name, None
    if not W.is_open(start[0], start[1]):
        # the camera's fit leaves it inside a wall's margin: the nearest open cell
        ii, jj = np.nonzero(W.open); i0, j0 = c.cell_of(start[0], start[1])
        k = int(np.argmin((ii - i0) ** 2 + (jj - j0) ** 2))
        if math.hypot(ii[k] - i0, jj[k] - j0) * c.cell > 0.3:
            return name, None
        start = (*c.xy_of(ii[k], jj[k]), start[2])
    R = {"actual": [actual(c, W, s) for s in range(SEEDS)]}
    for p in POLICIES:
        key = p[0] if len(p) == 1 else f"compass {round(math.degrees(p[1])):+d}"
        R[key] = [run(c, W, p, 100 * s + 7, start, float(np.random.default_rng(s).normal(0, math.radians(3)))) for s in range(SEEDS)]
    return name, R


if __name__ == "__main__":
    names = cases() if len(sys.argv) < 2 else sys.argv[1:]
    with Pool(4) as p:
        out = dict(p.map(case, names))
    lab = os.environ.get("LABK", "k2")
    if len(sys.argv) < 2:
        json.dump(out, open(f"sim-{lab}{os.environ.get("TAG", "")}.json", "w"))
    ok = {n: r for n, r in out.items() if r}
    print(f"{lab}: {len(ok)} of {len(out)} cases walked, {SEEDS} seeds each, at most {LEGS} legs of {LEG_M} m")
    for k in next(iter(ok.values())):
        v = [x for r in ok.values() for x in r[k]]
        right = sorted(x[0] for x in v if x and x[1] < RIGHT_M); wrong = [x for x in v if x and x[1] >= RIGHT_M]
        med = right[len(right) // 2] if right else float("nan")
        mean_all = np.mean([x[0] if x and x[1] < RIGHT_M else LEGS + 1 for x in v])
        print(f"  {k:14s} right {len(right):3d}/{len(v)}  wrong {len(wrong):2d}  none {len(v) - len(right) - len(wrong):3d}  legs to right: median {med}  mean (none = {LEGS + 1}) {mean_all:.1f}")
