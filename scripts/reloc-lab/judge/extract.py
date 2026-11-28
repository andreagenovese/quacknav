"""extract.py <AB dir> <arm>...: every stand of the grid filter in an A/B's trial logs, with the truth.

One row a stand: what the filter knew (stand count, points, mass at the peak,
the joined view's fit there, how far the peak moved since the stand before...)
and whether the peak was the duck's true place (within 15 cm), from the
simulator's pose sampled once a second while the duck was lost.
"""
import bisect, calendar, glob, json, math, os, re, sys, time

def wall(s):
    return calendar.timegm(time.strptime(s[:19], "%Y-%m-%dT%H:%M:%S")) + float("0." + s[20:26])

def rows(ab, arm):
    out = []
    for d in sorted(glob.glob(f"{ab}/fm/r[1-9]/{arm}/*")):
        house, rnd = os.path.basename(d), d.split("/")[-3]
        T = []
        for f in ("pose.tsv", "pose.tsv.untracked"):
            for l in open(f"{d}/{f}"):
                p = l.split("\t")
                if len(p) > 5:
                    T.append((float(p[0]), float(p[3]), float(p[4])))
        T.sort(); ts = [t[0] for t in T]
        for f in sorted(glob.glob(f"{d}/trials/navd-*.log")):
            kind, k = os.path.basename(f)[5:-4].split("-")
            now, prev, st, first = None, None, None, None
            for l in open(f, errors="ignore"):
                l = re.sub(r"\x1b\[[0-9;]*m", "", l)
                m = re.match(r"(\d{4}-\d\d-\d\dT[\d:.]+)Z", l)
                if m:
                    now = wall(m[1]); continue
                m = re.search(r"filter t ([\d.]+): stand (\d+) \((\d+) points, joined (\d+)\), peak \(([-\d.]+),([-\d.]+),([-\d.]+)°\) mass ([\d.]+)", l)
                if m and now:
                    n = int(m[2])
                    if n <= 1: prev = first = None
                    st = dict(house=house, round=rnd, arm=arm, kind=kind, k=int(k), t=float(m[1]), wall=now, n=n, points=int(m[3]), joined=int(m[4]),
                              px=float(m[5]), py=float(m[6]), mass=float(m[8]), fit=None, g=None, verdict=False)
                    st["jump"] = math.hypot(st["px"] - prev["px"], st["py"] - prev["py"]) if prev else -1.0
                    st["mass_prev"] = prev["mass"] if prev else 0.0
                    st["fit_prev"] = prev["fit"] if prev and prev["fit"] is not None else 0.1
                    i = bisect.bisect_left(ts, now)
                    c = [T[j] for j in (i - 1, i) if 0 <= j < len(T) and abs(T[j][0] - now) < 8]
                    if c:
                        tr = min(c, key=lambda r: abs(r[0] - now))
                        st["err"] = math.hypot(st["px"] - tr[1], st["py"] - tr[2])
                        if n <= 1 or first is None: first = tr
                        # how far the duck has really walked since the first stand: what odometry reads, near enough
                        st["travel"] = math.hypot(tr[1] - first[1], tr[2] - first[2])
                        out.append(st)
                    prev = st; continue
                if st is None: continue
                m = re.search(r"fits ([\d.]+) at best anywhere", l)
                if m: st["g"] = float(m[1])
                m = re.search(r"no verdict, the joined view fits Some\(([\d.e-]+)\)", l)
                if m: st["fit"] = float(m[1])
                m = re.search(r"filter t [\d.]+: verdict .* fit ([\d.]+)", l)
                if m: st["fit"] = float(m[1]); st["verdict"] = True
    return out

if __name__ == "__main__":
    R = [r for arm in sys.argv[2:] for r in rows(sys.argv[1], arm)]
    json.dump(R, open(f"stands-{os.path.basename(sys.argv[1].rstrip('/'))}.json", "w"))
    J = [r for r in R if r["fit"] is not None]
    print(len(R), "stands,", len(J), "judged; peak right (<15 cm):", sum(r["err"] < 0.15 for r in J), "wrong:", sum(r["err"] >= 0.15 for r in J),
          "| verdicts", sum(r["verdict"] for r in R), "of them wrong", sum(r["verdict"] and r["err"] >= 0.15 for r in R))
    for h in sorted({r["house"] for r in R}):
        print(" ", h, sum(r["house"] == h for r in J))
