"""offmap.py: can the filter tell that the duck stands where the map has nothing?

No recorded carry ends in a room the map never saw, so one is made: the same
runs, with the map erased around where the camera saw the duck walk after the
carry (walls and floor back to unknown within D metres of its path). At
D = 0.5 the duck stands on unmapped floor and still sees mapped walls further
off, a room half seen through a door; at D = 1.3 nothing it can see is mapped.

Per case and map (whole, D 0.5, D 1.3), per stand after the carry:
  the verdict the frozen filter gives, if any (on an erased map every verdict is false),
  g: the joined view's best fit anywhere on the map's floor (m), the number a
     "this is not on my map" rule can read.
Output: offmap-<LABK>.json, read by offmap_read.py.
"""
import copy, json, math, os, sys
import numpy as np
from scipy import ndimage
from core import *
import methods as M


def erased(c, D):
    P = [c.truth(f["t"]) for f in c.after[::8]]
    P = [p for p in P if p is not None]
    if not P:
        return None
    seed = np.zeros((c.h, c.w), bool)
    for x, y, _ in P:
        i, j = c.cell_of(x, y)
        if 0 <= i < c.h and 0 <= j < c.w:
            seed[i, j] = True
    if not seed.any():
        return None
    near = ndimage.distance_transform_edt(~seed) * c.cell <= D
    e = copy.copy(c)
    e.log = np.where(near, 0, c.log).astype(np.int16)
    e.walls = e.log >= WALL
    e.free = ndimage.binary_dilation(e.log <= FREE, iterations=2) & ~e.walls & ~near
    if e.free.sum() < 200 or not e.walls.any():
        return None
    e.field = Field(e.walls, e.cell)
    e.kept = float(e.free.sum() / max(c.free.sum(), 1))
    return e


def run(c):
    own = M.observe(c); mw = M.merged(own, M.walking(c))
    v = M.bayes2(c, mw, mass=0.9, abs_bar=0.04)
    # the filter again, to the end of the run, for the trace
    F, rows = M.Bayes(c), []
    for o in mw:
        if not F.step(o) or o.get("walk"):
            continue
        pose, near = F.peak(o)
        g = gn = None
        if o["Cn"] is not None:
            g = float(o["Cn"][:, c.free].min())
            lm = M.local_min(o["Cn"], c, pose, o["hint"][2], r_cells=2, dk=1)
            gn = lm[0] if lm else None
        g1 = float(o["C1"][:, c.free].min()) if o["C1"] is not None else None
        rows.append(dict(t=o["t1"] - c.t2, n=F.n, near=near, g=g, g1=g1, at_peak=gn, travel=F.travelled(o), err=c.err(o["t0"], pose)))
    return dict(verdict=v, rows=rows)


if __name__ == "__main__":
    lab = os.environ.get("LABK", "k2")
    out = {}
    for name in (cases() if len(sys.argv) < 2 else sys.argv[1:]):
        c = Case(name)
        R = {"whole": run(c)}
        for D in (0.5, 0.8, 1.3):
            e = erased(c, D)
            R[f"D{D}"] = None if e is None else dict(run(e), kept=e.kept)
        out[name] = R
        print(name, {k: (None if r is None else (r["verdict"], len(r["rows"]))) for k, r in R.items()}, flush=True)
    if len(sys.argv) < 2:
        json.dump(out, open(f"offmap-{lab}.json", "w"))
