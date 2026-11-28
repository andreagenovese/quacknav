"""kidnap.py <out_dir> [--only N] [--arms pollen,ours] [--ours-env K=V,...] [--tag NAME]

Pollen's maploc_truth/scripts/kidnap.py on the local SLAM_JJ copy, for s2 and s3:
cut the session at t1, resume at t2 (odometry position held, heading carried, gap
flagged held/sit), map only from before t1. Replays Pollen's maploc 0.21.1 and our
main's mapper on each case and scores both with mtruth.
"""
import argparse, json, os, shutil, subprocess, sys
from pathlib import Path
import numpy as np

D = Path.home() / "Development/pollen-slam-gt"
MT = D / "code/maploc_truth"
POLLEN = Path.home() / "Development/quack-nav/rl-runs/stacks/microduck-0.21.1/target/release/examples/replay"
OURS = Path.home() / "Development/quack-nav/rl-runs/twin-work/wt-main16/target/release/examples"
T1S = {"s2": (60.0, 100.0, 125.0, 165.0), "s3": (60.0, 100.0, 140.0, 180.0, 220.0)}


def load(p):
    return [json.loads(l) for l in open(p) if l.strip()]


def splice(sess, state, tof, t1, t2, kind, out):
    out.mkdir(parents=True, exist_ok=True)
    shutil.copy(sess / "meta.json", out / "meta.json")
    ns1, ns2 = int(t1 * 1e9), int(t2 * 1e9)
    before = [s for s in state if s["params"]["t_ns"] <= ns1]
    after = [s for s in state if s["params"]["t_ns"] >= ns2]
    p1, p2 = before[-1]["params"]["odom"]["position"], after[0]["params"]["odom"]["position"]
    dx, dy = p2[0] - p1[0], p2[1] - p1[1]
    with open(out / "state.jsonl", "w") as f:
        for s in before:
            f.write(json.dumps(s) + "\n")
        # The gap: the real records (the gyro and the clock go on, so the scorer
        # can still sync the film), the position held where the feet left.
        gap = [s for s in state if ns1 < s["params"]["t_ns"] < ns2]
        for s0 in gap:
            g = json.loads(json.dumps(s0))
            g["params"]["odom"]["position"] = list(p1)
            if kind == "carry":
                g["params"]["safety"]["picked_up"] = True
                g["params"]["policy"] = "held"
            else:
                g["params"]["policy"] = "sit"
            f.write(json.dumps(g) + "\n")
        for s in after:
            s = json.loads(json.dumps(s))
            pos = s["params"]["odom"]["position"]
            s["params"]["odom"]["position"] = [pos[0] - dx, pos[1] - dy, pos[2]]
            f.write(json.dumps(s) + "\n")
    with open(out / "tof.jsonl", "w") as f:
        for r in tof:
            t = r["params"].get("t_ns", 0)
            if t <= ns1 or t >= ns2:
                f.write(json.dumps(r) + "\n")


def cases(s, state, gt):
    t = np.array([x["params"]["t_ns"] * 1e-9 for x in state])
    busy = np.array([x["params"].get("policy") != "walk" or bool((x["params"].get("safety") or {}).get("picked_up")) for x in state])
    nxt = np.full(len(t), np.inf); last = np.inf
    for i in range(len(t) - 1, -1, -1):
        if busy[i]:
            last = t[i]
        nxt[i] = last
    tg, xy = gt[:, 0] * 1e-9, gt[:, 1:3]
    t0 = t[0]
    out = []
    for t1 in T1S[s]:
        for t2 in np.arange(t1 + 10, t[-1] - t0 - 30, 6.0):
            i2 = np.searchsorted(t, t0 + t2)
            if busy[i2] or nxt[i2] - (t0 + t2) < 30 or busy[np.searchsorted(t, t0 + t1)]:
                continue
            g2 = np.searchsorted(tg, t0 + t2)
            if g2 >= len(tg) or abs(tg[g2] - (t0 + t2)) > 0.2:
                continue
            seen = xy[(tg > t0 + 16) & (tg < t0 + t1)]
            if not len(seen) or np.min(np.hypot(*(seen - xy[g2]).T)) > 0.5:
                continue
            for kind in ("carry", "sit"):
                out.append((t1, round(float(t2), 1), kind))
    return t0, out


def run(argv, out=None, env=None, cwd=None):
    with open(out, "w") if out else open(os.devnull, "w") as f:
        r = subprocess.run(argv, stdout=f, stderr=subprocess.STDOUT if out else subprocess.PIPE, env=env, cwd=cwd, text=True)
    if r.returncode:
        print("FAILED:", argv[0], (r.stderr or "")[-600:], file=sys.stderr)
    return r.returncode == 0


def score(s, d, js, out, t1):
    if not run(["uv", "run", "mtruth", "--rig", str(D / "rig.toml"), "evaluate", str(d), "--track", str(D / f"sessions/{s}/film/track.csv"),
                "--room", str(D / "room"), "--replay", str(js), "--out", str(out)], out=str(out) + ".log", cwd=MT):
        return None
    m = json.loads((out / "metrics.json").read_text())
    mine = [c for c in m.get("mapper", {}).get("carries", []) if abs(c["at_s"] - t1) < 3.0]
    return mine[0] if mine else {"verdict": "unseen", "all": [c["at_s"] for c in m.get("mapper", {}).get("carries", [])]}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out")
    ap.add_argument("--only", type=int)
    ap.add_argument("--arms", default="pollen,ours")
    ap.add_argument("--ours-env", default="")
    ap.add_argument("--tag", default="")
    ap.add_argument("--sessions", default="s2,s3")
    ap.add_argument("--engaged", action="store_true")
    a = ap.parse_args()
    O = Path(a.out); O.mkdir(parents=True, exist_ok=True)
    extra = dict(kv.split("=", 1) for kv in a.ours_env.split(",") if kv)
    res = O / f"results{a.tag}.jsonl"
    for s in a.sessions.split(","):
        sess = next((D / f"sessions/{s}/session").iterdir())
        state, tof = load(sess / "state.jsonl"), load(sess / "tof.jsonl")
        gt = np.loadtxt(D / f"sessions/{s}/ground_truth/ground_truth.csv", delimiter=",", skiprows=1)
        t0, cs = cases(s, state, gt)
        if a.only:
            cs = cs[: a.only]
        print(f"{s}: {len(cs)} kidnaps", flush=True)
        for t1, t2, kind in cs:
            name = f"{s}-{kind}-{t1:.0f}-{t2:.0f}"
            d = O / name
            if not (d / "state.jsonl").exists():
                splice(sess, state, tof, t0 + t1, t0 + t2, kind, d)
            row = {"case": name, "s": s, "kind": kind, "t1": t1, "t2": t2}
            for arm in a.arms.split(","):
                tag = arm + a.tag if arm == "ours" else arm
                js = d / f"{tag}.json"
                if arm == "pollen":
                    if not js.exists():
                        run([str(POLLEN), str(d), "--export", str(js), "--quiet"], out=str(d / "pollen.notes"))
                else:
                    if not (d / "x.mdlg").exists():
                        run([str(OURS / "pollen_session"), str(d), str(d / "x.mdlg"), "--events", str(d / "x.events")])
                    ev = d / "x.events"
                    if a.engaged:
                        # A job starts as the duck is put down after a hold of 2 s or more
                        # (live: quack-navd's find-yourself; here nobody asks).
                        lines, held_at, out_ev = ev.read_text().split("\n"), None, []
                        for l in lines:
                            if not l.strip():
                                continue
                            ts, what = l.split()
                            out_ev.append(l)
                            if what == "held":
                                held_at = float(ts)
                            elif what == "released" and held_at is not None and float(ts) - held_at >= 2.0:
                                out_ev.append(f"{float(ts) + 0.01:.3f} engaged")
                        ev = d / "x.eng.events"
                        ev.write_text("\n".join(out_ev) + "\n")
                    env = dict(os.environ, MAPLOC_REPLAY_EVENTS=str(ev), MIN_WINDOW_BEAMS="25", **extra)
                    run([str(OURS / "truth_export"), str(d / "x.mdlg"), str(js)], out=str(d / f"{tag}.notes"), env=env)
                c = score(s, d, js, d / f"rep-{tag}", t1) if js.exists() else None
                row[tag] = c
                v = (c or {}).get("verdict", "ERROR")
                e = (c or {}).get("first_pose_after_err_m")
                ra = (c or {}).get("relocalized_after_s")
                print(f"  {name:22s} {tag:10s} {v}" + (f" after {ra:.0f} s" if ra is not None else "") + (f", {e*100:.0f} cm" if e is not None else ""), flush=True)
            with open(res, "a") as f:
                f.write(json.dumps(row) + "\n")


if __name__ == "__main__":
    main()
