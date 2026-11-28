"""extract_real.py <arm>: the filter's stands on Pollen's real recordings (the 72 kidnaps), with the truth.

Reads each case's o-<arm>.notes (a replay with MAPLOC_GRID_FILTER_DEBUG=1: one
"features" line a stand) and o-<arm>.json; the peak goes to the camera's frame
by the fit of the tracked poses before the kidnap. Rows as extract.py's.
"""
import csv, glob, json, math, os, re, sys
import numpy as np
KID = os.path.expanduser("~/Development/quack-nav/rl-runs/twin-work/KID")
GT = os.path.expanduser("~/Development/pollen-slam-gt/sessions")
arm = sys.argv[1]; G = {}

def fit(A, B):
    ma, mb = A.mean(0), B.mean(0); H = (A - ma).T @ (B - mb)
    th = math.atan2(H[0, 1] - H[1, 0], H[0, 0] + H[1, 1])
    R = np.array([[math.cos(th), -math.sin(th)], [math.sin(th), math.cos(th)]])
    return R, mb - R @ ma

out = []
for d in sorted(glob.glob(f"{KID}/k[23]/s[23]-*")):
    if not os.path.exists(f"{d}/o-{arm}.notes"): continue
    lab, name = d.split("/")[-2:]; s, kind, t1, t2 = name.split("-"); t1, t2 = float(t1), float(t2)
    if s not in G:
        G[s] = np.array([[int(r["t_ns"]), float(r["trunk_x"]), float(r["trunk_y"])] for r in csv.DictReader(open(f"{GT}/{s}/ground_truth/ground_truth.csv"))])
    g = G[s]; T0 = json.loads(open(f"{d}/state.jsonl").readline())["params"]["t_ns"]
    def truth(t):
        i = np.searchsorted(g[:, 0], t)
        return None if i <= 0 or i >= len(g) or g[i, 0] - g[i - 1, 0] > 3e8 else g[i, 1:]
    A, B = [], []
    for q in json.load(open(f"{d}/o-{arm}.json"))["poses"]:
        if q["pose"] is None or q.get("lost") or q["t_ns"] > T0 + (t1 - 1) * 1e9: continue
        tr = truth(q["t_ns"])
        if tr is not None: A.append(q["pose"][:2]); B.append(tr)
    if len(A) < 20: continue
    R, t = fit(np.array(A), np.array(B))
    prev, verdict_t = None, set()
    L = open(f"{d}/o-{arm}.notes", errors="ignore").read().split("\n")
    for l in L:
        m = re.search(r"filter t ([\d.]+): verdict", l)
        if m: verdict_t.add(float(m[1]))
    for l in L:
        m = re.search(r"filter t ([\d.]+): features (\{.*\})", l)
        if not m or float(m[1]) < t2: continue
        f = json.loads(m[2]); ts = float(m[1])
        if f["n"] <= 1: prev = None
        tr = truth(T0 + ts * 1e9)
        st = dict(house="salone_reale", round=lab, arm=arm, kind=kind, k=name, t=ts, n=f["n"], points=f["points"], joined=f["points"], px=f["peak"][0], py=f["peak"][1],
                  mass=f["mass"], fit=f["fit"], g=f["anywhere"], back=f["back"], rival=f["rival"], turned=f["turned"], travel=f["travel"], verdict=ts in verdict_t)
        st["jump"] = math.hypot(st["px"] - prev["px"], st["py"] - prev["py"]) if prev else -1.0
        st["mass_prev"] = prev["mass"] if prev else 0.0
        st["fit_prev"] = prev["fit"] if prev and prev["fit"] is not None else 0.1
        prev = st
        if tr is not None and f["fit"] is not None:
            st["err"] = float(np.linalg.norm(R @ np.array(f["peak"][:2]) + t - tr)); out.append(st)
json.dump(out, open("stands-real.json", "w"))
print(len(out), "stands; right (<15 cm)", sum(r["err"] < 0.15 for r in out), "wrong", sum(r["err"] >= 0.15 for r in out), "| verdicts", sum(r["verdict"] for r in out), "wrong", sum(r["verdict"] and r["err"] >= 0.15 for r in out))
