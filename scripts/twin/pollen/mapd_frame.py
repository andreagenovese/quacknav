"""mapd_frame.py <map.sock | frame.json> <pose.tsv> <out frame.json> [res_m]

Pollen's mapd grid (map.grid: '?' unknown, '.' free, '#' occupied, in mapd's
frame, its first stop) as the frame map_vs_truth.py reads (0 unknown, 1 free,
2 wall, in the world's frame). The map-to-world transform is the rigid SE(2)
fit (Umeyama) of mapd's poses against the truth in <pose.tsv>
(mapd_poseerr.py): the same alignment traj_metrics.py gives the aligned ATE,
so the map is scored for its shape, not for where its frame happens to sit.
Each world cell takes the grid cell under its centre.

Given a frame.json instead (ours: maploc's dump_frame --as-navd, with the
pose file from poseerr.py), the same alignment is applied to it, so both
mappers' maps are scored the same way."""
import base64, json, math, socket, sys

import numpy as np

sock, tsv, out = sys.argv[1:4]
res = float(sys.argv[4]) if len(sys.argv) > 4 else 0.05

if sock.endswith(".json"):
    fr = json.load(open(sock)); fr = fr.get("frame", fr)
    c = np.frombuffer(base64.b64decode(fr["cells"]), dtype=np.uint8)
    g = {"width": fr["cols"], "height": fr["rows"], "res_m": fr["cell_m"], "origin": [fr["x_min"], fr["y_min"]],
         "cells": "".join("?.#"[v] for v in c), "keyframes": []}
else:
    s = socket.socket(socket.AF_UNIX); s.settimeout(30); s.connect(sock); f = s.makefile("rw")
    f.write(json.dumps({"jsonrpc": "2.0", "id": 1, "method": "map.grid", "params": {"res_m": res}}) + "\n"); f.flush()
    g = json.loads(f.readline())["result"]

rows = [l.split("\t") for l in open(tsv) if l.strip()]
A = np.array([[float(r[1]), float(r[2])] for r in rows])   # mapd
B = np.array([[float(r[3]), float(r[4])] for r in rows])   # truth
ma, mb = A.mean(0), B.mean(0)
H = (A - ma).T @ (B - mb)
U, _, Vt = np.linalg.svd(H)
R = Vt.T @ U.T
if np.linalg.det(R) < 0:
    Vt[1] *= -1; R = Vt.T @ U.T
t = mb - R @ ma
resid = np.linalg.norm((A @ R.T + t) - B, axis=1)
print(f"fit: {len(A)} poses, yaw {math.degrees(math.atan2(R[1,0], R[0,0])):.1f} deg, shift ({t[0]:.2f}, {t[1]:.2f}), residual rms {np.sqrt((resid**2).mean()):.3f} m", file=sys.stderr)

w, h, r = g["width"], g["height"], g["res_m"]
cells = np.frombuffer(g["cells"].encode(), dtype=np.uint8).reshape(h, w)
code = np.zeros_like(cells); code[cells == ord(".")] = 1; code[cells == ord("#")] = 2
# The world box the grid covers, then each world cell back into mapd's grid.
ox, oy = g["origin"]
corners = np.array([[ox, oy], [ox + w * r, oy], [ox, oy + h * r], [ox + w * r, oy + h * r]]) @ R.T + t
x0, y0 = corners.min(0); x1, y1 = corners.max(0)
cols, nrows = int(math.ceil((x1 - x0) / res)), int(math.ceil((y1 - y0) / res))
kk, rr = np.meshgrid(np.arange(cols), np.arange(nrows))
wx, wy = x0 + (kk + 0.5) * res, y0 + (rr + 0.5) * res
mx, my = np.stack([wx - t[0], wy - t[1]], -1) @ R          # R^T (p - t)
gi, gj = ((mx - ox) / r).astype(int), ((my - oy) / r).astype(int)
ok = (gi >= 0) & (gi < w) & (gj >= 0) & (gj < h)
frame = np.zeros((nrows, cols), dtype=np.uint8)
frame[ok] = code[gj[ok], gi[ok]]
json.dump({"frame": {"rows": nrows, "cols": cols, "cell_m": res, "x_min": float(x0), "y_min": float(y0),
                     "cells": base64.b64encode(frame.tobytes()).decode()},
           "fit": {"yaw": math.atan2(R[1, 0], R[0, 0]), "shift": t.tolist(), "rms_m": float(np.sqrt((resid ** 2).mean()))},
           "keyframes": len(g.get("keyframes", []))}, open(out, "w"))
print(out, f"{nrows}x{cols}", "free", int((frame == 1).sum()), "wall", int((frame == 2).sum()), file=sys.stderr)
