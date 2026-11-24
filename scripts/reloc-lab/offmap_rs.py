"""offmap_rs.py <k2|k3> <arm> <D> [ENV=v ...]: the real mapper where the map has nothing.

offmap.py's question, asked of the Rust filter: the carries of a case set
replayed with the map erased within D metres of where the camera saw the duck
walk after the carry (`MAPLOC_DEBUG_ERASE`), the filter searching alone
(`MAPLOC_GRID_FILTER_ONLY=1`: the older searches would read the map whole).
Every pose found is false by construction. Prints, per case, the first
"off the map" and the first pose found (seconds after the carry, and how far
from the truth), then the counts.

The duck's path goes from the camera's frame to the map's by the fit of the
tracked poses before the carry, taken from the case's o-off.json (a replay
on the whole map, made first with oset.sh <set> off).
"""
import csv, json, math, os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import numpy as np

S = Path(__file__).resolve().parent
KID = Path.home() / "Development/quack-nav/rl-runs/twin-work/KID"
GT = Path.home() / "Development/pollen-slam-gt/sessions"


def fit(A, B):
    ma, mb = A.mean(0), B.mean(0)
    H = (A - ma).T @ (B - mb)
    th = math.atan2(H[0, 1] - H[1, 0], H[0, 0] + H[1, 1])
    R = np.array([[math.cos(th), -math.sin(th)], [math.sin(th), math.cos(th)]])
    return R, mb - R @ ma


def one(d, arm, D, env):
    s, _, t1, t2 = d.name.split("-"); t1, t2 = float(t1), float(t2)
    G = np.array([[int(r["t_ns"]), float(r["trunk_x"]), float(r["trunk_y"])] for r in csv.DictReader(open(GT / s / "ground_truth/ground_truth.csv"))])
    T0 = json.loads(open(d / "state.jsonl").readline())["params"]["t_ns"]

    def truth(t):
        i = np.searchsorted(G[:, 0], t)
        return None if i <= 0 or i >= len(G) or G[i, 0] - G[i - 1, 0] > 3e8 else G[i, 1:]

    ex = json.load(open(d / "o-off.json"))
    A, B = [], []
    for q in ex["poses"]:
        if q["pose"] is None or q.get("lost") or q["t_ns"] > T0 + (t1 - 1) * 1e9:
            continue
        g = truth(q["t_ns"])
        if g is not None:
            A.append(q["pose"][:2]); B.append(g)
    if len(A) < 20:
        return d.name, None
    R, t = fit(np.array(A), np.array(B))
    path = G[(G[:, 0] >= T0 + t2 * 1e9)][::10, 1:]
    path = (path - t) @ R  # the map's frame
    f = d / f"erase-{arm}.txt"
    f.write_text(f"{D}\n" + "\n".join(f"{x:.3f} {y:.3f}" for x, y in path))
    subprocess.run([str(S / "oarm1.sh"), str(d), arm, f"MAPLOC_DEBUG_ERASE={f}", "MAPLOC_GRID_FILTER_ONLY=1", *env], check=False, capture_output=True)
    ev = [e for e in json.load(open(d / f"o-{arm}.json"))["events"] if e["t_ns"] >= T0 + t2 * 1e9]
    off = next(((e["t_ns"] - T0) / 1e9 - t2 for e in ev if e["kind"] == "offmap"), None)
    found = None
    for e in ev:
        m = re.search(r"Relocalized \{ pose: \(([-\d.e]+), ([-\d.e]+)", e.get("text", "")) if e["kind"] == "relocalized" else None
        if m:
            g = truth(e["t_ns"])
            err = None if g is None else float(np.linalg.norm(R @ np.array([float(m[1]), float(m[2])]) + t - g))
            found = ((e["t_ns"] - T0) / 1e9 - t2, err)
            break
    return d.name, (off, found)


if __name__ == "__main__":
    lab, arm, D, env = sys.argv[1], sys.argv[2], float(sys.argv[3]), sys.argv[4:]
    cases = sorted(p for p in (KID / lab).glob("s[23]-carry-*") if p.is_dir())
    with ThreadPoolExecutor(4) as pool:
        out = list(pool.map(lambda d: one(d, arm, D, env), cases))
    n = called = false = first = 0
    for name, r in out:
        if r is None:
            print(f"{name:22s} too few poses before the carry"); continue
        off, found = r
        n += 1; called += off is not None; false += found is not None
        first += off is not None and (found is None or off < found[0])
        print(f"{name:22s} off the map {'—' if off is None else f'{off:4.0f} s'} | found {'—' if found is None else f'{found[0]:4.0f} s, ' + ('?' if found[1] is None else f'{100 * found[1]:.0f} cm off')}")
    offs = sorted(r[0] for _, r in out if r and r[0] is not None)
    print(f"{lab} {arm} D {D}: {n} carries, a pose found (false) in {false}, off the map called in {called} (before any pose in {first}), median {offs[len(offs) // 2] if offs else float('nan'):.0f} s")
