#!/bin/zsh
# One run of the comparison with Pollen: a house from nothing on the twin,
# daemon 0.21.1 + set v10, both mappers on the same motion — quack-navd's
# maploc and Pollen's mapd beside it — and one driver for SECS seconds:
#   ours   robot.map_explore (autod not started)
#   autod  Pollen's duck on its own (robot.autonomous on; quack-navd stands
#          aside, its head sweep too, and only maps)
# Then: both maps against the truth (map_vs_truth.py, each aligned to the
# world by its own trajectory, mapd_frame.py), both trajectories (ATE/RPE,
# traj_metrics.py), the truth's walk (walklog.py), falls (quack-navd's log),
# touches (TWIN_CONTACTS).
#
#   QN_REPO=<built quack-nav> MICRODUCK=<0.21.1 stack> MICRODUCK_RL=... POLICY_DIR=<set v10> \
#     zsh run1.sh <house> <ours|autod> <state> <port> <out> [secs]
H=$1 DRIVER=$2 STATE=$3 PORT=$4 OUT=$5 SECS=${6:-1800}
Q=${QN_REPO:?a built quack-nav}; HERE=$(cd "$(dirname "$0")" && pwd); HOUSES=$HERE/../houses
ROBOT=$MICRODUCK_RL/src/mjlab_microduck/robot/microduck
mkdir -p $OUT; rm -rf $STATE
export TWIN_CONTACTS=$OUT/contacts.jsonl
GAIT=velstand VIEWER=on SCENE=$ROBOT/scene_$H.xml STATE=$STATE PORT=$PORT NAVD_BIN=$Q/target/release/quack-navd \
  zsh $Q/scripts/twin/twin.sh up > $OUT/up.log 2>&1 || { echo "up failed"; exit 1; }
STATE=$STATE PORT=$PORT zsh $Q/scripts/twin/twin.sh enable >> $OUT/up.log 2>&1
call() { python3 $Q/scripts/twin/call.py --robotd $STATE/robotd.sock "$@"; }
nav() { python3 -c '
import json,socket,sys
s=socket.socket(socket.AF_UNIX); s.settimeout(30); s.connect(sys.argv[1]); f=s.makefile("rw")
f.write(json.dumps({"jsonrpc":"2.0","id":1,"method":"nav.call","params":{"name":sys.argv[2],"args":json.loads(sys.argv[3])}})+"\n"); f.flush(); print(f.readline().strip())' $STATE/nav.sock "$@"; }
M=$MICRODUCK/target/debug
# mapd maps only with [map] enabled; robotd's own config leaves it off.
{ cat $STATE/robotd.toml; printf '\n[map]\nenabled = true\n'; } > $STATE/mapd.toml
RUST_LOG=info $M/mapd --config $STATE/mapd.toml --socket $STATE/pmap.sock --robot-socket $STATE/robotd.sock \
  --tof-socket $STATE/tof.sock --map $STATE/pollen-map > $OUT/mapd.log 2>&1 & MAPD=$!
python3 $HERE/walklog.py $PORT $OUT/walk.tsv & W1=$!
POSEERR_DT=2 python3 $Q/scripts/twin/houses/poseerr.py $STATE/nav.sock $PORT $OUT/ours.tsv & W2=$!
POSEERR_DT=2 python3 $HERE/mapd_poseerr.py $STATE/pmap.sock $PORT $OUT/mapd.tsv & W3=$!
sleep 20
T0=$(date +%s)
if [ $DRIVER = autod ]; then
  RUST_LOG=info $M/autod --socket $STATE/robotd.sock --tof-socket $STATE/tof.sock --map-socket $STATE/pmap.sock \
    --config $STATE/robotd.toml --state-dir $STATE/autod > $OUT/autod.log 2>&1 & AUTOD=$!
  sleep 3; call robot.autonomous '{"active": true}' > $OUT/drive.log 2>&1
  while [ $(( $(date +%s) - T0 )) -lt $SECS ]; do sleep 10; done
  call robot.autonomous '{"active": false}' >> $OUT/drive.log 2>&1; sleep 5; kill $AUTOD
else
  # A duck not yet sure of its pose refuses to explore: ask again until it takes it.
  explore_state() { nav robot.map_status '{}' | python3 -c 'import json,sys; r=json.loads(sys.stdin.read()).get("result") or {}; print((r.get("explore") or {}).get("state", "?"))'; }
  until nav robot.map_explore "{\"max_s\": $SECS}" | tee -a $OUT/drive.log | grep -q '"result"'; do
    [ $(( $(date +%s) - T0 )) -gt 120 ] && { echo "explore never accepted" >> $OUT/drive.log; break; }
    sleep 5
  done
  T0=$(date +%s)
  while [ $(( $(date +%s) - T0 )) -lt $(( SECS + 120 )) ]; do
    [ "$(explore_state)" = running ] || { [ $(( $(date +%s) - T0 )) -gt 30 ] && break; }
    sleep 10
  done
  echo "explore ended after $(( $(date +%s) - T0 )) s: $(explore_state)" >> $OUT/drive.log
fi
sleep 5
nav robot.map_save '{"name": "ab"}' >> $OUT/drive.log
python3 $HERE/mapd_frame.py $STATE/pmap.sock $OUT/mapd.tsv $OUT/mapd.frame.json 2> $OUT/mapd.frame.log
kill $W1 $W2 $W3 $MAPD 2>/dev/null
grep -c 'maploc: robot fell' $STATE/navd.log > $OUT/falls.txt
cp $STATE/navd.log $OUT/navd.log
STATE=$STATE PORT=$PORT zsh $Q/scripts/twin/twin.sh down > /dev/null 2>&1
# Ours: the saved map as the navigation plans on it, aligned the same way.
S=$(ls -t $STATE/**/*.session(N) | head -1); echo "our session: $S" >> $OUT/drive.log
$Q/target/release/examples/dump_frame $S --as-navd > $OUT/ours.raw.json 2> $OUT/dump.log
python3 $HERE/mapd_frame.py $OUT/ours.raw.json $OUT/ours.tsv $OUT/ours.frame.json 2> $OUT/ours.frame.log
for m in ours mapd; do
  python3 $HOUSES/map_vs_truth.py $OUT/$m.frame.json $HOUSES/$H.toml $HOUSES/$H.truth.json > $OUT/$m.map.txt 2>&1
  python3 $HOUSES/traj_metrics.py $OUT/$m.tsv --json > $OUT/$m.traj.json 2>&1
done
python3 $HERE/walklog.py --score $OUT/walk.tsv $HOUSES/$H.truth.json > $OUT/walk.json
echo "$H $DRIVER done $(date)" >> $OUT/done
