#!/bin/sh
# lab1.sh <case dir>: dump the cut's map and the frames after it (MAPLOC_LAB)
cd "$1" || exit 1
rm -f lab.map.json lab.frames.jsonl
t1=$(basename "$1" | cut -d- -f3)
env MAPLOC_REPLAY_EVENTS=$PWD/x.eng.events MIN_WINDOW_BEAMS=25 MAPLOC_TOF_CEILING=0.40 MAPLOC_CELL=0.025 MAPLOC_TRACK_MAX_AFTER=0.08 MAPLOC_TRACK_MIN_GAIN=0.9 MAPLOC_TOF_FLOOR_SLOPE=0.03 MAPLOC_CARRY_YAW_DEG=8 MAPLOC_LAB=$PWD/lab MAPLOC_LAB_FROM=$t1 NOTES=1 \
  $HOME/Development/quack-nav/rl-runs/twin-work/wt-main16/target/release/examples/truth_export x.mdlg lab.json > lab.notes 2>&1
