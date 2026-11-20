"""heights.py: method 8 — the search told apart by height.

The map in layers, built from the frames before the cut at the pose tracked
then: a cell is a wall in a layer when three frames put a return of that
height there. A stop view keeps its cells per layer the same way, and a pose
costs the sum over layers of each layer's points against that layer's walls.
`flat` is the control: the same self-built map with the layers merged.
"""
import math
import numpy as np
from core import *

EDGES = (0.15, 0.27)


def layer_of(z, edges=EDGES):
    return sum(z >= e for e in edges)


def layered_map(c, edges=EDGES, min_frames=3, still_only=False):
    nl = len(edges) + 1
    cnt = np.zeros((nl, c.h, c.w), np.int32)
    for f in c.frames:
        if f["t"] >= c.t1 or not f["tracking"] or (still_only and not f["still"]):
            continue
        p = f["pose"]; cs, sn = math.cos(p[2]), math.sin(p[2])
        seen = set()
        for x, y, z in f["hits"]:
            mx, my = p[0] + cs * x - sn * y, p[1] + sn * x + cs * y
            i, j = c.cell_of(mx, my)
            if 0 <= i < c.h and 0 <= j < c.w:
                seen.add((layer_of(z, edges), i, j))
        for k in seen:
            cnt[k] += 1
    walls = cnt >= min_frames
    return [Field(w, c.cell) for w in walls], Field((cnt.sum(0) >= min_frames), c.cell), walls


def layered_stops(c, edges=EDGES, min_frames=10, max_frames=150, min_hits=3):
    """Stop views whose cells are kept per layer: pts are (x, y, layer)."""
    out, cur = [], None

    def close():
        nonlocal cur
        if cur and cur["n"] >= min_frames:
            keep = [k for k, v in cur["cells"].items() if v >= min_hits]
            if keep:
                pts = np.array([[(k[0] + 0.5) * STOP_CELL, (k[1] + 0.5) * STOP_CELL, k[2]] for k in keep])
                out.append(dict(t0=cur["t0"], t1=cur["t1"], odom=cur["odom"], pose=cur["pose"], pts=pts, frames=cur["n"]))
        cur = None

    for f in c.after:
        if not f["still"] or any(a <= f["t"] <= b for a, b in c.resets):
            close(); continue
        if cur is None:
            cur = dict(t0=f["t"], odom=tuple(f["odom"]), pose=tuple(f["pose"]), n=0, cells={})
        cur["n"] += 1; cur["t1"] = f["t"]
        rel = between(cur["odom"], tuple(f["odom"]))
        cs, sn = math.cos(rel[2]), math.sin(rel[2])
        seen = set()
        for x, y, z in f["hits"]:
            px, py = rel[0] + cs * x - sn * y, rel[1] + sn * x + cs * y
            seen.add((math.floor(px / STOP_CELL), math.floor(py / STOP_CELL), layer_of(z, edges)))
        for k in seen:
            cur["cells"][k] = cur["cells"].get(k, 0) + 1
        if cur["n"] >= max_frames:
            close()
    close()
    return out


def layered_cost(fields):
    def f(P, yaws):
        C = H = 0
        for l, fl in enumerate(fields):
            Q = P[P[:, 2] == l]
            if len(Q) == 0:
                continue
            c_, h_ = fl.cost(Q[:, :2], yaws, hits=True)
            C = C + c_ * (len(Q) / len(P)); H = H + h_ * (len(Q) / len(P))
        return C, H
    return f


def flat_cost(field):
    def f(P, yaws):
        # the same cells with the layers merged
        Q = np.unique(P[:, :2], axis=0)
        return field.cost(Q, yaws, hits=True)
    return f
