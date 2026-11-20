"""core.py: the offline relocalization bench on the 36 real kidnap cases.

A case is the map as the kidnap found it (lab.map.json), every frame of the
run with the tracked pose and the raw odometry (lab.frames.jsonl), and the
camera's truth. Everything a method may use after the cut is here: stop views
(cells several frames agree on while standing), the heading the gyro carried,
the cost of a view at every pose of the map (FFT correlation with the map's
distance field).
"""
import csv, json, math
from pathlib import Path
import numpy as np
from scipy import ndimage

import os
K = Path.home() / "Development/quack-nav/rl-runs/twin-work/KID" / os.environ.get("LABK", "k2")
GT = Path.home() / "Development/pollen-slam-gt/sessions"
WALL, FREE = 150, -50
DMAX = 0.10
STOP_CELL = 0.025
RIGHT_M = 0.15
WINDOW_S = 240.0


def wrap(a):
    return (a + math.pi) % (2 * math.pi) - math.pi


def comp(a, b):
    c, s = math.cos(a[2]), math.sin(a[2])
    return (a[0] + c * b[0] - s * b[1], a[1] + s * b[0] + c * b[1], a[2] + b[2])


def inv(a):
    c, s = math.cos(a[2]), math.sin(a[2])
    return (-(c * a[0] + s * a[1]), -(-s * a[0] + c * a[1]), -a[2])


def between(a, b):
    return comp(inv(a), b)


def fit(A, B):
    ma, mb = A.mean(0), B.mean(0)
    H = (A - ma).T @ (B - mb)
    th = math.atan2(H[0, 1] - H[1, 0], H[0, 0] + H[1, 1])
    R = np.array([[math.cos(th), -math.sin(th)], [math.sin(th), math.cos(th)]])
    return R, mb - R @ ma, th


def rot_pts(P, th):
    c, s = math.cos(th), math.sin(th)
    return np.c_[c * P[:, 0] - s * P[:, 1], s * P[:, 0] + c * P[:, 1]]


class Field:
    """A wall mask's clamped distance field, ready for FFT correlation."""

    def __init__(self, walls, cell, pad=90):
        self.cell, self.pad = cell, pad
        self.h, self.w = walls.shape
        d = ndimage.distance_transform_edt(~walls) * cell if walls.any() else np.full(walls.shape, DMAX)
        self.D = np.minimum(d, DMAX).astype(np.float32)
        Dp = np.pad(self.D, pad, constant_values=DMAX)
        self.shape = Dp.shape
        self.F = np.fft.rfft2(Dp)
        # hit: a point within one cell and a half of a wall
        Hp = np.pad((d <= 1.5 * cell).astype(np.float32), pad, constant_values=0.0)
        self.FH = np.fft.rfft2(Hp)

    def kernel(self, P, th):
        q = rot_pts(P, th)
        ij = np.round(q / self.cell).astype(int)
        ok = (np.abs(ij) < self.pad).all(1)
        Kimg = np.zeros(self.shape, np.float32)
        np.add.at(Kimg, (ij[ok, 1] + self.pad, ij[ok, 0] + self.pad), 1.0)
        return np.conj(np.fft.rfft2(Kimg)), int(ok.sum())

    def cost(self, P, yaws, hits=False):
        """C[k, i, j]: the mean clamped distance of the points to the walls with
        the body at cell (i, j) heading yaws[k]. With hits: also the fraction
        of points on a wall."""
        C = np.empty((len(yaws), self.h, self.w), np.float32)
        Hh = np.empty_like(C) if hits else None
        for k, th in enumerate(yaws):
            Kf, n = self.kernel(P, th)
            n = max(n, 1)
            C[k] = np.fft.irfft2(self.F * Kf, self.shape)[: self.h, : self.w] / n + DMAX * (len(P) - n) / len(P)
            if hits:
                Hh[k] = np.fft.irfft2(self.FH * Kf, self.shape)[: self.h, : self.w] / len(P)
        return (C, Hh) if hits else C


class Case:
    def __init__(self, name, window=WINDOW_S):
        self.name = name
        d = K / name
        self.dir = d
        self.sess, self.kind, t1, t2 = name.split("-")
        self.t1, self.t2 = float(t1), float(t2)
        m = json.load(open(d / "lab.map.json"))
        self.cell, self.x0, self.y0, self.w, self.h = m["cell"], m["x0"], m["y0"], m["w"], m["h"]
        self.log = np.array(m["log"], np.int16).reshape(self.h, self.w)
        self.walls = self.log >= WALL
        self.free = ndimage.binary_dilation(self.log <= FREE, iterations=2) & ~self.walls
        self.field = Field(self.walls, self.cell)
        F = [json.loads(l) for l in open(d / "lab.frames.jsonl")]
        self.frames = F
        self.T0 = json.loads(open(d / "state.jsonl").readline())["params"]["t_ns"]
        gt = list(csv.DictReader(open(GT / self.sess / "ground_truth/ground_truth.csv")))
        yaw = lambda r: math.atan2(2 * (float(r["trunk_qw"]) * float(r["trunk_qz"]) + float(r["trunk_qx"]) * float(r["trunk_qy"])), 1 - 2 * (float(r["trunk_qy"]) ** 2 + float(r["trunk_qz"]) ** 2))
        self.G = np.array([[(int(r["t_ns"]) - self.T0) / 1e9, float(r["trunk_x"]), float(r["trunk_y"]), yaw(r)] for r in gt])
        A, B = [], []
        for f in F:
            if f["t"] > self.t1 - 1 or not f["tracking"]:
                continue
            g = self._g(f["t"])
            if g is not None:
                A.append(f["pose"][:2]); B.append(g[:2])
        self.R, self.tt, self.th = fit(np.array(A), np.array(B))
        self.fit_cm = 100 * float(np.median(np.linalg.norm(np.array(A) @ self.R.T + self.tt - np.array(B), axis=1)))
        pre = [f for f in F if f["t"] < self.t1 and f["tracking"]]
        self.anchor = (tuple(pre[-1]["pose"]), tuple(pre[-1]["odom"]))
        # real pick-ups after the cut (longer than a second): the position
        # carried by odometry means nothing across them
        ev = [l.split() for l in open(d / "x.eng.events")]
        self.resets, held = [], None
        for t, k in ((float(a), b) for a, b in ev):
            if k == "held":
                held = t
            elif k == "released" and held is not None:
                if t - held > 1.0 and held > self.t2:
                    self.resets.append((held, t))
                held = None
        self.t_end = self.t2 + window
        self.after = [f for f in F if self.t2 <= f["t"] <= self.t_end]

    def _g(self, t):
        i = np.searchsorted(self.G[:, 0], t)
        if i <= 0 or i >= len(self.G) or self.G[i, 0] - self.G[i - 1, 0] > 0.3:
            return None
        return self.G[i, 1:]

    def truth(self, t):
        """The true pose at t in the map's frame, or None if the camera lost the tag."""
        g = self._g(t)
        if g is None:
            return None
        p = self.R.T @ (g[:2] - self.tt)
        return (float(p[0]), float(p[1]), wrap(g[2] - self.th))

    def carried(self, odom):
        """The pose the odometry carries from the last tracked pose before the cut: its
        heading is the gyro's hint, its position is meaningless after the kidnap."""
        return comp(self.anchor[0], between(self.anchor[1], tuple(odom)))

    def cell_of(self, x, y):
        return int((y - self.y0) / self.cell), int((x - self.x0) / self.cell)

    def xy_of(self, i, j):
        return self.x0 + (j + 0.5) * self.cell, self.y0 + (i + 0.5) * self.cell

    def err(self, t, pose):
        g = self.truth(t)
        return None if g is None else math.hypot(pose[0] - g[0], pose[1] - g[1])

    def stops(self, frames=None, min_frames=10, max_frames=150, min_hits=3):
        """Stop views as the mapper's StopBuilder makes them: one per stand, the 2.5 cm
        cells at least three frames put a return in, in the frame of the stand's first
        odometry pose. Each: t0, t1, odom, pts (N×3, mean z), frames."""
        out, cur = [], None

        def close():
            nonlocal cur
            if cur and cur["n"] >= min_frames:
                keep = [(k, v) for k, v in cur["cells"].items() if v[0] >= min_hits]
                if keep:
                    pts = np.array([[(k[0] + 0.5) * STOP_CELL, (k[1] + 0.5) * STOP_CELL, v[1] / v[2]] for k, v in keep])
                    out.append(dict(t0=cur["t0"], t1=cur["t1"], odom=cur["odom"], pose=cur["pose"], pts=pts, frames=cur["n"], count=np.array([v[0] for _, v in keep])))
            cur = None

        for f in (self.after if frames is None else frames):
            if not f["still"] or any(a <= f["t"] <= b for a, b in self.resets):
                close(); continue
            if cur is None:
                cur = dict(t0=f["t"], odom=tuple(f["odom"]), pose=tuple(f["pose"]), n=0, cells={})
            cur["n"] += 1; cur["t1"] = f["t"]
            rel = between(cur["odom"], tuple(f["odom"]))
            c, s = math.cos(rel[2]), math.sin(rel[2])
            seen = set()
            for x, y, z in f["hits"]:
                px, py = rel[0] + c * x - s * y, rel[1] + s * x + c * y
                k = (math.floor(px / STOP_CELL), math.floor(py / STOP_CELL))
                e = cur["cells"].setdefault(k, [0, 0.0, 0])
                e[1] += z; e[2] += 1
                if k not in seen:
                    seen.add(k); e[0] += 1
            if cur["n"] >= max_frames:
                close()
        close()
        return out


def composite(stops, k, n=3):
    """Stop k joined with the n-1 before it by odometry, in stop k's frame (N×3)."""
    at = stops[k]["odom"]
    P = [stops[k]["pts"]]
    for old in stops[max(0, k - n + 1):k]:
        rel = between(at, old["odom"])
        q = rot_pts(old["pts"][:, :2], rel[2]) + np.array(rel[:2])
        P.append(np.c_[q, old["pts"][:, 2]])
    return np.vstack(P)


def span_deg(P):
    a = np.degrees(np.arctan2(P[:, 1], P[:, 0])) % 360
    return 10.0 * len(set((a // 10).astype(int)))


def basins(C, yaws, case, top=5, sep_m=0.20, mask=None):
    """The best poses of a cost volume, each at least sep_m from the better ones:
    (x, y, yaw, cost, (k, i, j))."""
    m = C.min(0)
    ky = C.argmin(0)
    m = np.where(case.free if mask is None else mask, m, np.inf)
    out, r = [], int(round(sep_m / case.cell))
    m = m.copy()
    for _ in range(top):
        i, j = np.unravel_index(np.argmin(m), m.shape)
        if not np.isfinite(m[i, j]):
            break
        x, y = case.xy_of(i, j)
        out.append((x, y, float(yaws[ky[i, j]]), float(m[i, j]), (int(ky[i, j]), int(i), int(j))))
        ii, jj = np.ogrid[: m.shape[0], : m.shape[1]]
        m[(ii - i) ** 2 + (jj - j) ** 2 <= r * r] = np.inf
    return out


def cases():
    return sorted(p.name for p in K.glob("s[23]-*") if (p / "lab.map.json").exists())


def tally(name, verdicts):
    """verdicts: {case: None | (seconds after the carry, error m)}"""
    r = [v for v in verdicts.values() if v and v[1] is not None and v[1] < RIGHT_M]
    w = {c: v for c, v in verdicts.items() if v and v[1] is not None and v[1] >= RIGHT_M}
    n = sum(1 for v in verdicts.values() if not v or v[1] is None)
    ts = sorted(v[0] for v in r)
    med = ts[len(ts) // 2] if ts else 0
    print(f"{name:34s} right {len(r):2d}  wrong {len(w):2d}  none {n:2d}  median {med:4.0f} s  " + " ".join(f"{c[:2]}{c.split('-')[1][0]}{c.split('-',2)[2]}:{100*v[1]:.0f}" for c, v in w.items()))
    return len(r), len(w), n
