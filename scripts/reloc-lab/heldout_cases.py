"""gen3.py: a held-out set of kidnap cases (KID/k3) — the same sessions cut at other times."""
import json, sys, subprocess
from pathlib import Path
import numpy as np
import kidnap as kd
kd.T1S = {"s2": (80.0, 110.0, 145.0), "s3": (80.0, 120.0, 160.0, 200.0, 240.0)}
O = Path.home() / "Development/quack-nav/rl-runs/twin-work/KID/k3"; O.mkdir(exist_ok=True)
for s in ("s2", "s3"):
    sess = next((kd.D / f"sessions/{s}/session").iterdir())
    state, tof = kd.load(sess / "state.jsonl"), kd.load(sess / "tof.jsonl")
    gt = np.loadtxt(kd.D / f"sessions/{s}/ground_truth/ground_truth.csv", delimiter=",", skiprows=1)
    t0, cs = kd.cases(s, state, gt)
    print(s, len(cs), cs, flush=True)
    for t1, t2, kind in cs:
        d = O / f"{s}-{kind}-{t1:.0f}-{t2:.0f}"
        if not (d / "state.jsonl").exists():
            kd.splice(sess, state, tof, t0 + t1, t0 + t2, kind, d)
        if not (d / "pollen.json").exists():
            kd.run([str(kd.POLLEN), str(d), "--export", str(d / "pollen.json"), "--quiet"], out=str(d / "pollen.notes"))
        if not (d / "x.mdlg").exists():
            kd.run([str(kd.OURS / "pollen_session"), str(d), str(d / "x.mdlg"), "--events", str(d / "x.events")])
        out_ev, held_at = [], None
        for l in (d / "x.events").read_text().split("\n"):
            if not l.strip(): continue
            ts, what = l.split(); out_ev.append(l)
            if what == "held": held_at = float(ts)
            elif what == "released" and held_at is not None and float(ts) - held_at >= 2.0: out_ev.append(f"{float(ts) + 0.01:.3f} engaged")
        (d / "x.eng.events").write_text("\n".join(out_ev) + "\n")
