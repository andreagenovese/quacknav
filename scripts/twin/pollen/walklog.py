"""walklog.py <sim_port> <out.tsv>: the duck's true trunk (time, x, y, z, yaw) once
a second from the simulator, until it goes. Mapper-blind: what the duck did,
whoever drove it. `walklog.py --score <out.tsv> <truth.json>` sums it up: metres
walked, the floor within 0.5 m of the path (a 0.1 m grid, the share of each
room's and of the house's floor), time down (trunk under 7 cm)."""
import json, math, socket, sys, time

if sys.argv[1] == "--score":
    rows = [list(map(float, l.split("\t"))) for l in open(sys.argv[2]) if l.strip()]
    truth = json.load(open(sys.argv[3]))
    walked = sum(math.hypot(b[1] - a[1], b[2] - a[2]) for a, b in zip(rows, rows[1:]) if math.hypot(b[1] - a[1], b[2] - a[2]) < 1.0)
    down = sum(1 for r in rows if r[3] < 0.07)
    solid = [b for b in truth.get("boxes", [])]
    holes = truth.get("holes", [])
    near = set()
    for r in rows:
        cx, cy = round(r[1] / 0.1), round(r[2] / 0.1)
        for i in range(-5, 6):
            for j in range(-5, 6):
                if i * i + j * j <= 25:
                    near.add((cx + i, cy + j))
    out = {"walked_m": round(walked, 1), "samples": len(rows), "down_s": down, "rooms": {}}
    tot = seen = 0
    for name, (x0, x1, y0, y1) in truth["rooms"].items():
        n = s = 0
        for i in range(math.ceil(x0 / 0.1), math.floor(x1 / 0.1) + 1):
            for j in range(math.ceil(y0 / 0.1), math.floor(y1 / 0.1) + 1):
                x, y = i * 0.1, j * 0.1
                if any(b[1] <= x <= b[2] and b[3] <= y <= b[4] for b in solid) or any(h[0] <= x <= h[1] and h[2] <= y <= h[3] for h in holes):
                    continue
                n += 1; s += (i, j) in near
        out["rooms"][name] = round(100 * s / max(n, 1))
        tot += n; seen += s
    out["near_path_pct"] = round(100 * seen / max(tot, 1))
    print(json.dumps(out))
    sys.exit()

port, out = int(sys.argv[1]), open(sys.argv[2], "a", buffering=1)
while True:
    try:
        b = socket.socket(); b.settimeout(3); b.connect(("127.0.0.1", port)); bf = b.makefile("rw")
        bf.write(json.dumps({"op": "hello", "protocol": 1, "joints": 15}) + "\n"); bf.flush(); bf.readline()
        while True:
            bf.write('{"op":"read"}\n'); bf.flush(); r = json.loads(bf.readline()); w, x, y, z = r["imu"]["quat"]
            yaw = math.atan2(2 * (w * z + x * y), 1 - 2 * (y * y + z * z))
            out.write(f"{time.time():.1f}\t{r['trunk'][0]:.3f}\t{r['trunk'][1]:.3f}\t{r['trunk_z']:.3f}\t{yaw:.3f}\n")
            time.sleep(1)
    except Exception:
        time.sleep(3)
