#!/bin/sh
# oarm1.sh <case dir> <arm> [ENV=v ...]: our mapper on one case, K3 knobs + the given ones
d=$1; arm=$2; shift 2
cd "$d" || exit 1
/usr/bin/time -p env MAPLOC_REPLAY_EVENTS=$PWD/x.eng.events MIN_WINDOW_BEAMS=25 MAPLOC_TOF_CEILING=0.40 MAPLOC_CELL=0.025 MAPLOC_TRACK_MAX_AFTER=0.08 MAPLOC_TRACK_MIN_GAIN=0.9 MAPLOC_TOF_FLOOR_SLOPE=0.03 MAPLOC_CARRY_YAW_DEG=8 "$@" NOTES=1 \
  $HOME/Development/quack-nav/rl-runs/twin-work/wt-main16/target/release/examples/truth_export x.mdlg o-$arm.json > o-$arm.notes 2>&1
