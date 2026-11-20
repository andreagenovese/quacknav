"""kscore.py <case dir> <arm>... : kidnap error in the frame the map was built in.

The scorer's T_best fits every final keyframe of the session, those after a
(possibly wrong) relocalization included, so a wrong place pulls the frame
towards itself. Here the frame is fitted on tracked poses before the cut only
(globally, then locally around the truth at the relocalization), and the
error is the first tracked pose after the Relocalized event against the truth.
"""
import csv, json, math, sys
from pathlib import Path
import numpy as np

def fit(A, B):
    ma, mb = A.mean(0), B.mean(0)
    H = (A - ma).T @ (B - mb)
    th = math.atan2(H[0, 1] - H[1, 0], H[0, 0] + H[1, 1])
    R = np.array([[math.cos(th), -math.sin(th)], [math.sin(th), math.cos(th)]])
    return R, mb - R @ ma, th

d = Path(sys.argv[1]); s, kind, t1, t2 = d.name.split("-"); t1, t2 = float(t1), float(t2)
gt = list(csv.DictReader(open(Path.home() / f"Development/pollen-slam-gt/sessions/{s}/ground_truth/ground_truth.csv")))
yaw = lambda r: math.atan2(2*(float(r['trunk_qw'])*float(r['trunk_qz'])+float(r['trunk_qx'])*float(r['trunk_qy'])), 1-2*(float(r['trunk_qy'])**2+float(r['trunk_qz'])**2))
G = np.array([[int(r['t_ns']), float(r['trunk_x']), float(r['trunk_y']), yaw(r)] for r in gt])
T0 = json.loads(open(d / "state.jsonl").readline())["params"]["t_ns"]
def truth(t):
    i = np.searchsorted(G[:, 0], t)
    if i <= 0 or i >= len(G) or G[i, 0] - G[i-1, 0] > 3e8: return None
    return G[i, 1:]
for arm in sys.argv[2:]:
    p = d / f"{arm}.json"
    if not p.exists(): continue
    ex = json.load(open(p))
    A, B = [], []
    for q in ex["poses"]:
        if q["pose"] is None or q.get("lost") or q["t_ns"] > T0 + (t1 - 1) * 1e9: continue
        g = truth(q["t_ns"])
        if g is not None: A.append(q["pose"][:2]); B.append(g[:2])
    A, B = np.array(A), np.array(B)
    if len(A) < 20: print(f"{d.name:20s} {arm:12s} too few poses before the cut"); continue
    R, t, th = fit(A, B); res = np.linalg.norm(A @ R.T + t - B, axis=1)
    rl = next((e for e in ex["events"] if e["kind"] == "relocalized" and e["t_ns"] >= T0 + t1 * 1e9), None)
    if rl is None: print(f"{d.name:20s} {arm:12s} fit {100*np.median(res):4.1f} cm | not relocalized"); continue
    q = next((q for q in ex["poses"] if q["t_ns"] >= rl["t_ns"] and q["pose"] is not None and not q.get("lost") and truth(q["t_ns"]) is not None), None)
    # Our exports name the pose in the event itself: judged there, at its own
    # instant, also when the mapper doubts it again at once (a sit ends the stand).
    import re
    m = re.search(r"Relocalized \{ pose: \(([-\d.e]+), ([-\d.e]+), ([-\d.e]+)\)", rl.get("text", ""))
    if m and truth(rl["t_ns"]) is not None:
        q = {"t_ns": rl["t_ns"], "pose": [float(m.group(1)), float(m.group(2)), float(m.group(3))]}
    if q is None: print(f"{d.name:20s} {arm:12s} relocalized, unseen after"); continue
    g = truth(q["t_ns"]); pq = np.array(q["pose"][:2])
    eg = np.linalg.norm(R @ pq + t - g[:2])
    near = np.linalg.norm(B - g[:2], axis=1) < 0.75
    if near.sum() >= 30:
        Rl, tl, thl = fit(A[near], B[near]); el = np.linalg.norm(Rl @ pq + tl - g[:2]); rsl = np.median(np.linalg.norm(A[near] @ Rl.T + tl - B[near], axis=1))
        loc = f"local {100*el:5.1f} cm (fit {100*rsl:.1f}, n {near.sum()})"
    else:
        loc = "local —"
    yerr = math.degrees((q["pose"][2] + th - g[2] + math.pi) % (2*math.pi) - math.pi)
    print(f"{d.name:20s} {arm:12s} fit {100*np.median(res):4.1f} cm | after {(rl['t_ns']-T0)/1e9 - t2:5.1f} s | global {100*eg:5.1f} cm yaw {yerr:+.0f}° | {loc}")
