#!/bin/zsh
# The MuJoCo twin on Pollen's released robotd, with quack-navd hosting the
# mapper — no robotd fork anywhere.
#
#   scripts/twin/twin.sh up      simulator + tofd + robotd + quack-navd
#   scripts/twin/twin.sh enable  stand the duck up (it boots seated)
#   scripts/twin/twin.sh down    stop what `up` started, and only that
#   scripts/twin/twin.sh restart-navd
#                                quack-navd alone, stopped (it saves the map)
#                                and started again — what `nav.restart` asks
#                                of systemd on the duck, to apply the knobs
#
# $STATE/knobs.env (`nav.knobs` writes it), when it exists, is in
# quack-navd's environment, as the unit's EnvironmentFile= is on the duck.
#
# Needs (see README.md):
#   MICRODUCK     pollen-robotics/microduck at daemon-v0.17.6 (or v0.16.1), with
#                 `cargo build -p robotd -p tof` done (target/debug)
#   MICRODUCK_RL  pollen-robotics/microduck_rl, with its .venv
#   POLICY_DIR    alpha_walking.onnx (or velstand.onnx), alpha_stand.onnx, alpha_sitstand.onnx,
#                 alpha_ground_pick.onnx, ball_kick_left/right.onnx, roulade.onnx
# Optional:
#   VIEWER        on (default): the viewer draws the map, the route, the ToF
#                 rays and the guard's lane (scripts/twin/viewer); off: the
#                 plain body server, the duck alone
#   VIEWER_DIR    another body_with_map.py + maploc_overlay.py to use instead
#   TWIN_MOVERS   a house's truth.json with `movers` (casa_viva's, casa_porta's): people and
#                 pets moved in the scene (viewer/movers.py), viewer or not;
#                 TWIN_MOVERS_SEED fixes their dice
#   STATE         runtime directory (default /tmp/quack-twin)
#   PORT          the simulator's port (default 7872)
#   GAIT          alpha (default) or velstand: the walk robotd runs
#   DAEMON        quack-navd's `daemon` (default auto: it asks robotd, so the
#                 MICRODUCK checkout decides); 0.16 or 0.17 to name it
#   MAPLOC_MODE   stop_and_scan (default) or localize
#   HOMECOMING    on or off (default off)
#   RESUME        on: progressive exploration — home on a map still being
#                 explored (MAPLOC_MODE stop_and_scan), the duck explores on
#                 and saves it under its name at the end of the session
#   EXPLORE_S     the budget of the exploring the homecoming starts (720)
#   BOOT_SEARCH_S how long the homecoming stands to confirm before it searches (240)
#   NAVD_BIN      the quack-navd to run (default: this tree's target/release),
#                 a frozen copy so a rebuild cannot reach a running A/B
#   WIPE          on (default: a fresh map each boot) or off
#   PICKUP        on (default, as on the duck: robotd's pick-up detector, the
#                 source tree's model) or off
#   SCENE         the MuJoCo scene (default: the apartment). Other scenes may
#                 include another robot model (scene_walk.xml does, and the duck
#                 tips over on it); keep robot_allcollisions.xml
#   ASK_PHRASE    what the explorer asks at a nameless area (default
#                 "Qui dove siamo?"; the daemon's own default is English)
set -eu
HERE=${0:A:h}
REPO=${HERE:h:h}
STATE=${STATE:-/tmp/quack-twin}
PORT=${PORT:-7872}
SOCK=$STATE/robotd.sock
TOFSOCK=$STATE/tof.sock
detach() { /usr/bin/python3 $HERE/detach.py "$@"; }
# quack-navd, with the knobs' env file when there is one.
navd() {
  (
    # The twin stamps its depth frames at their own instant: its head lead
    # stays 5 ms (a real duck's default is -60 ms, see quack-navd's mapd).
    export MAPLOC_HEAD_LEAD_MS=${MAPLOC_HEAD_LEAD_MS:-5}
    if [ -f $STATE/knobs.env ]; then set -a; . $STATE/knobs.env; set +a; fi
    detach $STATE/navd.log ${NAVD_BIN:-$REPO/target/release/quack-navd} $STATE/quack-nav.toml
  ) > $STATE/navd.pid
  for i in $(seq 1 40); do [ -S $STATE/nav.sock ] && break; sleep 0.25; done
}
need() { [ -n "${(P)1:-}" ] || { echo "set $1 (see scripts/twin/README.md)" >&2; exit 2; }; }

case ${1:-up} in
up)
  need MICRODUCK; need MICRODUCK_RL; need POLICY_DIR
  # A unix socket's path is at most 104 bytes on macOS (108 on Linux); past
  # that robotd, tofd and quack-navd all fail to bind, one by one.
  [ ${#STATE} -le 80 ] || { echo "STATE is too long for a socket path (${#STATE} > 80): use a short one" >&2; exit 2; }
  mkdir -p $STATE/maps $STATE/rec
  if /usr/bin/python3 -c "import socket,sys;s=socket.socket();s.settimeout(.3);sys.exit(s.connect_ex(('127.0.0.1',$PORT)))" 2>/dev/null; then
    echo "port $PORT is already serving — '$0 down' first" >&2; exit 1
  fi
  ort=( $MICRODUCK_RL/.venv/lib/python*/site-packages/onnxruntime/capi/libonnxruntime*.(dylib|so*)(N) )
  ORT=${ort[1]:-}
  [ -n "$ORT" ] || { echo "no onnxruntime library in $MICRODUCK_RL/.venv" >&2; exit 2; }
  # The walk: alpha (the pair every number before 2026-10-08 came from) or
  # velstand, the duck's default since policy set v5 (one network that
  # walks on a twist and stands at zero; no standing network).
  case ${GAIT:-alpha} in
    alpha) WALK_POLICY=alpha_walking.onnx; STAND_POLICY="$POLICY_DIR/alpha_stand.onnx"
      # alpha's corrections on the twin, measured 2026-09-14
      GAIT_TOML=$'profile = "alpha"\nyaw_trim = 0.08\nyaw_gain_left = 1.34\nyaw_gain_right = 1.58' ;;
    velstand) WALK_POLICY=velstand.onnx; STAND_POLICY=none
      GAIT_TOML='profile = "velstand"' ;;
    *) echo "GAIT is alpha or velstand, not ${GAIT}" >&2; exit 2 ;;
  esac
  [ -f $POLICY_DIR/$WALK_POLICY ] || { echo "no $WALK_POLICY in $POLICY_DIR" >&2; exit 2; }
  cat > $STATE/robotd.toml <<TOML
[policy]
enabled = true
walk = "$POLICY_DIR/$WALK_POLICY"
stand = "$STAND_POLICY"
sitstand = "$POLICY_DIR/alpha_sitstand.onnx"
ground_pick = "$POLICY_DIR/alpha_ground_pick.onnx"
kick_left = "$POLICY_DIR/ball_kick_left.onnx"
kick_right = "$POLICY_DIR/ball_kick_right.onnx"
roulade = "$POLICY_DIR/roulade.onnx"

[chorale]
accept = false

[audio]
enabled = false
TOML
  # Pollen's pick-up detector, as on the duck (on by default there): the
  # release's model from the source tree, for the twin has no release dir.
  # PICKUP=off leaves it out (robotd then warns it is unavailable).
  PICKUP_MODEL=$MICRODUCK/duck-control/models/pickup_detector.onnx
  if [ "${PICKUP:-on}" != off ] && [ -f $PICKUP_MODEL ]; then
    printf '\n[pickup]\nmodel = "%s"\n' $PICKUP_MODEL >> $STATE/robotd.toml
  fi
  cat > $STATE/quack-nav.toml <<TOML
socket = "$STATE/nav.sock"
robotd_socket = "$SOCK"
daemon = "${DAEMON:-auto}"
knobs_env = "$STATE/knobs.env"
ledger_path = "$STATE/gait-ledger.json"

[map]
enabled = true
tof_socket = "$TOFSOCK"
places_path = "$STATE/places.json"
ask_phrase = "${ASK_PHRASE:-Qui dove siamo?}"

[gait]
$GAIT_TOML

[homecoming]
enabled = $([ "${HOMECOMING:-off}" = on ] && echo true || echo false)
start_delay_s = 10.0
boot_search_s = ${BOOT_SEARCH_S:-240}.0
recognize_every_s = 60.0
explore_max_s = ${EXPLORE_S:-720}.0
resume_explore = $([ "${RESUME:-off}" = on ] && echo true || echo false)

[maploc]
enabled = true
mode = "${MAPLOC_MODE:-stop_and_scan}"
map_path = "$STATE/maploc.session"
wipe_on_boot = $([ "${WIPE:-on}" = on ] && echo true || echo false)
search_sweep = true
record_dir = "$STATE/rec"
socket = "$STATE/map.sock"
TOML
  scene=${SCENE:-$MICRODUCK_RL/src/mjlab_microduck/robot/microduck/scene_apartment.xml}
  VIEWER_DIR=${VIEWER_DIR:-$HERE/viewer}
  if [ "${VIEWER:-on}" = on ]; then
    # The overlay reads the map on quack-navd's map socket (robotd's own
    # dialect) and the plan, the rays and the guard's lane from
    # quack-navd's robot.map_status; both come up later, and both retry.
    ( cd $MICRODUCK_RL && PYTHONPATH=src MAP_FALLBACK= QUACK_NAV_SOCKET=$STATE/nav.sock \
        detach $STATE/body.log $MICRODUCK_RL/.venv/bin/mjpython $VIEWER_DIR/body_with_map.py \
        --port $PORT --ducks 1 --keyframe SIT --scene $scene --robot-socket $STATE/map.sock --media-socket $STATE/media.sock ) > $STATE/body.pid
  elif [ -n "${TWIN_MOVERS:-}" ]; then
    # Things that move (TWIN_MOVERS, viewer/movers.py) need the wrapper's
    # loop, without its window.
    ( cd $MICRODUCK_RL && PYTHONPATH=src MAP_FALLBACK= QUACK_NAV_SOCKET=$STATE/nav.sock \
        detach $STATE/body.log $MICRODUCK_RL/.venv/bin/python $VIEWER_DIR/body_with_map.py \
        --port $PORT --ducks 1 --keyframe SIT --scene $scene --headless --robot-socket $STATE/map.sock --media-socket $STATE/media.sock ) > $STATE/body.pid
  else
    ( cd $MICRODUCK_RL && PYTHONPATH=src \
        detach $STATE/body.log $MICRODUCK_RL/.venv/bin/mjpython -m mjlab_microduck.sim.body_server \
        --port $PORT --ducks 1 --keyframe SIT --scene $scene ) > $STATE/body.pid
  fi
  for i in $(seq 1 120); do
    /usr/bin/python3 -c "import socket,sys;s=socket.socket();s.settimeout(.3);sys.exit(s.connect_ex(('127.0.0.1',$PORT)))" 2>/dev/null && break
    sleep 0.5
  done
  detach $STATE/tofd.log $MICRODUCK/target/debug/tofd --sim 127.0.0.1:$PORT --socket $TOFSOCK --hz 15 > $STATE/tofd.pid
  sleep 1
  DUCK_IDENTITY=duck-m DUCK_RUNTIME_DIR=$STATE ORT_DYLIB_PATH="$ORT" RUST_LOG=info \
    detach $STATE/robotd.log $MICRODUCK/target/debug/robotd --sim 127.0.0.1:$PORT \
    --params $STATE/robotd.toml --socket $SOCK > $STATE/robotd.pid
  for i in $(seq 1 150); do [ -S $SOCK ] && break; sleep 0.2; done
  navd
  echo "up: body $(cat $STATE/body.pid) tofd $(cat $STATE/tofd.pid) robotd $(cat $STATE/robotd.pid) quack-navd $(cat $STATE/navd.pid)"
  echo "sockets: robotd $SOCK · navigation $STATE/nav.sock · map $STATE/map.sock$([ "${VIEWER:-on}" = on ] && echo " · camera $STATE/media.sock")"
  echo "next: $0 enable"
  ;;
enable)
  /usr/bin/python3 $HERE/call.py --robotd $SOCK robot.enable '{"on": true}'
  ;;
restart-navd)
  [ -f $STATE/navd.pid ] || { echo "no quack-navd started by '$0 up' in $STATE" >&2; exit 1; }
  p=$(cat $STATE/navd.pid)
  if ps -p $p >/dev/null 2>&1; then
    echo "stop quack-navd ($p)"; kill $p
    # SIGTERM saves the session first; give it the time it takes.
    for i in $(seq 1 120); do ps -p $p >/dev/null 2>&1 || break; sleep 0.25; done
  fi
  navd
  echo "quack-navd $(cat $STATE/navd.pid)$([ -f $STATE/knobs.env ] && echo " with $STATE/knobs.env")"
  ;;
down)
  for n in navd robotd tofd body; do
    [ -f $STATE/$n.pid ] || continue
    p=$(cat $STATE/$n.pid)
    if ps -p $p >/dev/null 2>&1; then echo "stop $n ($p)"; kill $p; fi
    rm -f $STATE/$n.pid
  done
  # What a lost pid file left behind (an `up` cut short and retried, a run
  # killed): anything still on this state's sockets or the simulator's port.
  # A robotd left over owns the socket, and the next one exits ("another
  # robotd owns this socket") while the duck stands still.
  for pat in "$STATE/robotd.sock" "$STATE/tof.sock" "$STATE/quack-nav.toml" "$STATE/map.sock" "body_server --port $PORT "; do
    pkill -f -- "$pat" 2>/dev/null && echo "stop what was left on $pat"
  done
  ;;
*) echo "usage: $0 {up|enable|restart-navd|down}"; exit 2 ;;
esac
