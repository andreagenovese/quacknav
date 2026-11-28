"""mapd_poseerr.py <map.sock> <sim_port> <out.tsv>: Pollen's mapd pose against the
simulator's truth every POSEERR_DT seconds (5 by default), in poseerr.py's columns
(time, map x, map y, true x, true y, distance, state, -, map yaw, true yaw), so
traj_metrics.py scores both mappers alike. mapd's frame is its first stop, not
the world's: `distance` is in different frames and means nothing; the aligned
ATE (traj_metrics.py) and RPE do. While mapd is lost, a line goes to
<out.tsv>.lost with the reason (time, reason, true x, true y)."""
import json, math, os, socket, sys, time

sock, port, out = sys.argv[1], int(sys.argv[2]), open(sys.argv[3], "a", buffering=1)
DT = float(os.environ.get("POSEERR_DT", "5"))


def true_yaw(q):
    w, x, y, z = q
    return math.atan2(2 * (w * z + x * y), 1 - 2 * (y * y + z * z))


def status():
    s = socket.socket(socket.AF_UNIX); s.settimeout(5); s.connect(sock); f = s.makefile("rw")
    f.write(json.dumps({"jsonrpc": "2.0", "id": 1, "method": "map.status"}) + "\n"); f.flush()
    return json.loads(f.readline())["result"]


while True:
    try:
        b = socket.socket(); b.settimeout(3); b.connect(("127.0.0.1", port)); bf = b.makefile("rw")
        bf.write(json.dumps({"op": "hello", "protocol": 1, "joints": 15}) + "\n"); bf.flush(); bf.readline()
        while True:
            st = status().get("state", {})
            bf.write('{"op":"read"}\n'); bf.flush(); body = json.loads(bf.readline()); t = body["trunk"]
            ty = true_yaw(body["imu"]["quat"])
            p = st.get("pose")
            if p:
                out.write(f"{time.time():.1f}\t{p['x']:.3f}\t{p['y']:.3f}\t{t[0]:.3f}\t{t[1]:.3f}\t{math.hypot(p['x']-t[0], p['y']-t[1]):.3f}"
                          f"\tkf{st.get('keyframes', 0)}\t-\t{p.get('yaw', 0.0):.3f}\t{ty:.3f}\t\t\t\t\n")
            else:
                with open(sys.argv[3] + ".lost", "a") as u:
                    u.write(f"{time.time():.0f}\t{st.get('lost')}\t{t[0]:.3f}\t{t[1]:.3f}\n")
            time.sleep(DT)
    except Exception:
        time.sleep(5)
