# Results — what quack-nav does today, measured

The numbers of the preview release (branch `turn-in-place`, 2026-09-25), all
on the **MuJoCo twin** of the Microduck (Pollen's released robotd
daemon-v0.14.4, `microduck_rl`'s body server) unless said otherwise. The
physical duck has not run this code yet. Every figure below comes from a
script in `scripts/twin/` or the paper twin, and can be run again.

## The criteria

A release is "working" when all of these hold on the three test houses.
Where a criterion is met the table says so; where it is not, how far off it
is — the share of criteria met is the progress we report from release to
release.

| # | Criterion | Today | |
|---|---|---|---|
| 1 | No fall, exploring or going places, on the three houses | 0 falls in 11 exploration sessions (5 h 30) and 51 journeys | ✅ |
| 2 | Homecoming: never a wrong pose; ≥ 90 % confirmed | 0 wrong (every confirmation 0–20 cm from the truth); 15 of 17 boots confirmed (88 %): two stood down in casa_arredata | ⚠️ |
| 3 | ≥ 90 % of go_to arrive | 46 / 51 (90 %): casa_libera 15/15, casa_arredata 16/18, house2 15/18 | ✅ |
| 4 | ≥ 90 % of every room's floor mapped, exploring a charge at a time | house2 93–99 % (four sessions), casa_libera 99–100 % (done by itself after three); casa_arredata's bathroom 45 % | ⚠️ |
| 5 | No phantom drop on the books | 1 of 64 (house2: the stairwell's west rim booked 34 cm into the passage beside it) | ⚠️ |
| 6 | Map walls within 5 cm of the truth on average | house2 4.5 cm, casa_libera 3.1 cm; casa_arredata 17 cm after a resume (3.8 cm before it) | ⚠️ |
| 7 | Documented: what it does, how it was measured, what it does not yet do | this page, ADR 0008, the README | ✅ |

**3 of 7 met, 4 in part: 5 of 7 counting a partial as half — 71 %.**

## The houses

- **house2** — the `microduck_rl` apartment: six rooms and a corridor with a
  stairwell (a 0.40 × 0.70 m hole) in it; the passages beside the hole are
  0.54 m (west) and 0.44 m (east) wide.
- **casa_libera** — five bare rooms, six doors, no furniture, no holes.
- **casa_arredata** — five furnished rooms and a corridor: two narrow gaps
  (0.5 and 0.6 m), a 7 cm object on the floor, a stairwell in the corridor
  (a 0.49 m passage beside it on the way to the bathroom) and a sunken
  corner in the living room.

Truth for scoring — walls, holes, rooms — is the scene itself.

## How it is measured

1. **Exploring, a charge at a time**: from nothing, sessions of 30 minutes
   (the battery, on the twin), up to four; between sessions the twin is
   restarted and the duck must find the saved map and itself on it
   (homecoming) before it explores on. After each session: the share of
   each room's floor the map knows (from the recording, against the scene),
   the share the duck itself reports, and falls.
2. **Declared complete**: if the duck has not found the house done by
   then, the user's "exploration complete" closes the map as it is.
3. **The drop book** — every drop on the books against the true rims:
   within 10 cm, within 20 cm, further (a phantom).
4. **Coming home and going places**: three restarts on the finished map
   (the homecoming must freeze it and explore nothing), each followed by a
   go_to to every room and back; the pose against the truth at every
   confirmation.
5. **The A/B**: the same restarts and tours on `main`'s build (6bed9b8),
   the same map, the same book.

## The numbers

### Exploring, a session of 30 minutes at a time

| House | Session | Homecoming | Reported | Truth | Falls |
|---|---|---|---|---|---|
| house2 | 1 | — | 48 % | 61 % | 0 |
| house2 | 2 | home, explored on (175 s) | 56 % | 65 % | 0 |
| house2 | 3 | home, explored on (95 s) | 85 % | 94 % | 0 |
| house2 | 4 | home, explored on (85 s) | 89 % | 96 % | 0 |
| casa_arredata | 1 | — | 59 % | 69 % | 0 |
| casa_arredata | 2 | home, explored on (155 s) | 65 % | 87 % | 0 |
| casa_arredata | 3 | no pose, stood down (972 s) | — | — | 0 |
| casa_arredata | 4 | no pose, stood down (977 s) | — | — | 0 |
| casa_libera | 1 | — | 81 % | 87 % | 0 |
| casa_libera | 2 | home, explored on (170 s) | 96 % | 100 % | 0 |
| casa_libera | 3 | home, explored on (190 s) | 96 % | 100 % | 0 |

"Reported" is the duck's own `house.percent_mapped`; "truth" the rooms'
known floor weighted by their area. casa_libera found itself done in the
third session; house2 was declared complete by the user after the fourth
(89 % reported, 96 % true); casa_arredata's map was declared complete by the
protocol itself after the second — its two next boots could not find
themselves on it to take the user's word.

### The drop book after exploring

| House | Drops | On the rim (≤ 10 cm) | Near (≤ 20 cm) | Phantom (> 20 cm) |
|---|---|---|---|---|
| house2 | 33 | 29 | 3 | 1 |
| casa_arredata | 31 | 30 | 1 | 0 |
| casa_libera | 0 | 0 | 0 | 0 |

### Coming home and going places on the mapped house (A/B)

| House | Build | Homecomings confirmed | Pose vs truth | go_to arrived | Median | Falls |
|---|---|---|---|---|---|---|
| house2 | new | 3/3 | 0.08–0.13 m | 15/18 | 106 s | 0 |
| house2 | main | 3/3 | — | 10/18 | 89 s | 0 |
| casa_arredata | new | 3/3 | 0.12–0.17 m | 16/18 | 111 s | 0 |
| casa_arredata | main | 3/3 | — | 7/18 | 101 s | 0 |
| casa_libera | new | 3/3 | 0.07–0.11 m | 15/15 | 111 s | 0 |
| casa_libera | main | 3/3 | — | 15/15 | 66 s | 0 |

### Trajectory error, the standard way (ATE, RPE)

Added 2026-09-25 (ADR 0009, step 0), from the same exploration sessions:
the pose against the twin's truth every 5 s, as ATE (absolute trajectory
error, RMSE, as recorded and after the best rigid alignment) and RPE (the
error of the motion over each metre walked). "Live" is what the duck
reported during the run; "replay" is the same recording replayed through
the mapper on the bench (`maploc/examples/trajectory.rs`), which gives the
same numbers every time and is what phase two's changes are measured on.
The live figure is a little worse because, in these sessions (before
2026-09-29), the live pose was read from the map frame, published about
once a second, while the truth is read at the instant: up to a second of
walking at 0.12 m/s is in it. Since 2026-09-29 the pose also goes out
between frames every 50 ms (`map.pose`, see below). These files carry
no heading, so the RPE is of the displacement in the world frame; the
sampler records the heading from now on.

| House | | Walked | ATE RMSE | aligned | max | RPE per metre |
|---|---|---|---|---|---|---|
| house2 | live | 116 m | 0.143 m | 0.117 m | 0.57 m | 0.090 m (9.0 %) |
| house2 | replay | 118 m | 0.127 m | 0.111 m | 0.51 m | 0.082 m (8.2 %) |
| casa_arredata | live | 53 m | 0.164 m | 0.118 m | 0.37 m | 0.088 m (8.8 %) |
| casa_arredata | replay | 52 m | 0.126 m | 0.098 m | 0.35 m | 0.076 m (7.6 %) |
| casa_libera | live | 69 m | 0.119 m | 0.094 m | 0.30 m | 0.083 m (8.3 %) |
| casa_libera | replay | 63 m | 0.101 m | 0.080 m | 0.28 m | 0.079 m (7.9 %) |

`scripts/twin/houses/traj_metrics.py` computes them from a sampler file and
writes TUM trajectories for `evo`, which gives the same ATE to the
millimetre (checked on house2's sessions).

### Phase two, step 1: the pose's uncertainty, measured

Developed on `phase-2` (ADR 0009), now on `main`; on the replay bench, the
same sessions as above.

**A covariance on the pose.** maploc keeps a 3×3 covariance (x, y, yaw) as
an EKF does: odometry grows it (5 cm per √metre, 1.7° per √radian turned),
each window the map judges shrinks it by the scan matcher's normal matrix
over the residual. It changes no decision — the replayed trajectories are
the same to the byte — and `robot.map_status` reports it as
`pose_uncertainty` (one standard deviation, and the direction the pose is
least sure of). Checked against the truth with the NEES (2 is honest, and
95 % of the errors inside the 95 % ellipse):

| House | Session | | σ (median) | NEES | inside 95 % | r(σ, error) |
|---|---|---|---|---|---|---|
| house2 | 1 | fresh | 0.070 m | 2.35 | 88 % | +0.08 |
| casa_arredata | 1 | fresh | 0.075 m | 1.54 | 98 % | −0.25 |
| casa_libera | 1 | fresh | 0.081 m | 1.42 | 98 % | +0.02 |
| house2 | 2 | resumed | 0.067 m | 3.21 | 88 % | +0.59 |
| house2 | 3 | resumed | 0.071 m | 4.75 | 74 % | +0.16 |
| house2 | 4 | resumed | 0.068 m | 2.35 | 89 % | +0.08 |
| casa_arredata | 2 | resumed | 0.072 m | 6.08 | 64 % | +0.46 |
| casa_libera | 2 | resumed | 0.071 m | 4.16 | 79 % | −0.38 |
| casa_libera | 3 | resumed | 0.081 m | 0.60 | 100 % | +0.62 |

Honest in the mean on a fresh map; too sure of itself on a resumed one,
where the error is mostly the saved map's own offset from the house, which
no window can see. And not yet an alarm: its correlation with the error
moment by moment ranges from −0.38 to +0.62. Two things were learnt on the
way. Weighted as the scan matcher's `H` has it, a window counted every one
of its beams and the σ sat at 2.5 cm against errors of 8 (NEES 30–60): it
is weighted as one beam at 8 cm now. And a window judged against the map it
has just drawn agrees with the drifting pose that drew it — the σ ignored
the drift entirely (r ≈ 0) until windows were judged only against the
submaps older than the last twelve.

**The valley test against the Hessian's eigenvalues.** 118 relocalization
decisions replayed (6 resumed sessions, 19 boots of the final tours), each
against the truth:

| Decision | | right pose | wrong pose |
|---|---|---|---|
| confirmed | 25 | 25 | 0 |
| refused by the valley test | 91 | 84 | 7 |

The valley test is very cautious — 92 % of what it refused was right,
most within 10 cm — and that is why coming home was slow, and failed twice
in casa_arredata (since 2026-09-29 the shadow map, below, gives the windows
a seed and halves the wait). But the Hessian cannot replace it: the 7 wrong poses (all
in casa_arredata, 6 in one boot, an alias about 4 m off) are well
conditioned, eigenvalue ratios up to 0.71; they are another basin that
fits, not a direction that slides. That is a global question, for step 4's
multi-hypothesis localization. The valley test stays.

**Settling after a resume** — a resumed session corrects its pose but inks
nothing until two windows in a row agree and move it less than 2 cm and
1° — was measured on the six resumed sessions and is **off** by default
(`MAPLOC_SETTLE=1` on the bench, removed 2026-09-30):

| Session | walls mean / p90, off | on | ATE, off | on |
|---|---|---|---|---|
| house2 2 | 6.5 / 15.9 cm | 4.6 / 7.9 cm | 0.158 m | 0.112 m |
| house2 3 | 6.3 / 18.7 | 6.3 / 16.1 | 0.144 | 0.157 |
| house2 4 | 4.6 / 9.6 | 4.8 / 10.9 | 0.099 | 0.109 |
| casa_arredata 2 | 6.0 / 13.9 | 6.9 / 16.1 | 0.159 | 0.178 |
| casa_libera 2 | 3.0 / 5.5 | 3.1 / 5.2 | 0.124 | 0.115 |
| casa_libera 3 | 3.1 / 5.2 | 3.1 / 5.2 | 0.057 | 0.064 |

One session much better, the rest even or a little worse — and worse on
the one it was written for, because casa_arredata's second session was not
harmed by its resume at all (see the known limits below).

### Since the release (2026-09-28..30)

On the twin and on the replay bench; the release's tables above are
unchanged.

- **The pose at 20 Hz** (e92aa14). mapd sends a light `map.pose` every
  50 ms between the 1 Hz `map.frame`s; the map lane folds it into the
  frame of the same seq, and after a wipe, load or adopt no pose goes out
  until the new map's first frame. The live yaw error as sampled went from
  17° RMS (a pose up to a second old, in turns) to about 2°.
- **Replay as live** (f38b341). The `.mdlg` recording stamps robotd's and
  tofd's clocks (odometry records of 53 bytes; the 45-byte ones are still
  read) and the bench pairs the head as live does (interpolation at the
  frame's stamp, the 5 ms lead, the pending queue). A stamped session
  replays within 2–4 cm (median) of the live pose.
- **The homecoming's adoption rule** (3b5d4df): overlap at least 0.50
  (was 0.70), margin at most 0.50 (was 0.80), an ask every 60 s (was
  180; the twin's 120), three agreeing asks as before. On 27 replayed
  wakes (`maploc/examples/wake_match.rs`, 920 asks, 655 of them right):
  the old rule passed 565 right answers and 9 of the other house, the new
  one 626 and none wrong.
- **The shadow map** (10f5a22, 2247634, 9c37473). A mapper resumed lost on
  a saved map keeps a fresh map of its walk and every 30 s asks the saved
  map where it fits (`align::match_maps`). Two agreeing answers at margin
  ≤ 0.5, or four at ≤ 0.8, once the duck has walked 0.5 m, give a soft
  seed — the fit composed with the odometry since the shadow began — that
  two windows confirm. `MAPLOC_SHADOW=0` turns it off. 37 wakes replayed:
  confirmed 13 → 35, median 123 → 92 s, none wrong. On the twin's wake
  bench, off (before) and on:

  | Bench | | right | median casa_arredata | median apartment | wrong | falls |
  |---|---|---|---|---|---|---|
  | w3, spawns across the house | before | — | 174 s | 192 s | — | — |
  | w3 | shadow | 11/12 | 87 s | 105 s | 0 | 0 |
  | w4, the same spawns turned 180° | before | — | 135 s | 126 s | — | — |
  | w4 | shadow | 12/12 | 105 s | 123 s | 0 | 0 |

- **A relocalization's jump no longer drags its own pose** (7e2825b).
  After a relocalization the jump froze the session's last submap; its
  closures moved the old chain, and the newly opened submap (a leaf)
  pulled the just-confirmed pose 0.43 m and 7° off — at the north end of
  the apartment's corridor (x17, session 4) the duck tracked 0.55 m off
  what looked like an alias and was not. The new node is now joined as a
  relocalization and that tick's optimization does not move it. 20
  replayed sessions: mean ATE 0.1045 → 0.0975 m; the x17 case 0.242 →
  0.107 m.
- **A covered sensor is not a hole** (953285b). A valid ToF zone under
  30 mm is the sensor against something; a frame with a quarter or more
  of such zones proposes no drop. The apartment's duck with its head over
  the bed's blanket read 0–1 cm in all 64 zones and had booked 18 phantom
  holes on the bed (x16).
- **A new house, casa_grande, for the whole stack** (d60e067, 9016e8c):
  9 x 7 m, seven rooms, a corridor 1.2 m wide that turns 90°, furniture
  with 0.6 m or more around it, two low things (7 and 25 cm), a
  stairwell and a sunken corner, and nothing that blocks (every goal
  joins every other with 0.35 m of clearance; `gen.py ... casa_grande`).
  Never used to tune anything; on the twin, with all of the above: four
  exploration sessions and two rounds of journeys, 16/16 arrived (median
  84 s), 0 falls; the wake bench from its eight goals 8/8 right, median
  84 s (72–111), 2–16 cm; the map's walls 99 % on the truth, 95 % of the
  true floor known, the rooms 93–98 %, 0 phantom drops.
- **A session that has been everywhere it can finds the house mapped**
  (fec3863). Frontier cells are always left on a furnished map (the band
  of uncertain cells along every wall and piece of furniture), and the
  unknown left sums to the furniture's footprint and the holes (10.3 m²
  in casa_grande): its last sessions ended "stuck" and the house was
  never done. Now what decides is the largest unknown piece touching
  known floor — 1.0–3.9 m² on the finished maps of three houses, 5.5–7.3
  on first sessions still exploring: no frontier within reach and no
  piece of 4.5 m² or more, and the house is mapped.

- **Tried and left off.** Loop closures' heading sigma at 0.5 rad: better
  on 8 replayed sessions, worse on 4 more; back to 0.24
  (`MAPLOC_LOOP_SIGMA_YAW`, removed 2026-09-30). maploc's parameters are judged on 12
  sessions or more from now on. A strike of booked holes where the floor
  was later seen (`QK_FLOOR_STRIKE=1`, removed 2026-09-30): under an unseen 11–15 cm pose
  error it also struck true rim points.
- **daemon-v0.15.0** (API 37) is validated on the twin only on the branch
  `microduck-015`: four sessions per house, no regression. There a
  turning head was measured to cost the map next to nothing (3.2–3.3 cm
  of residual from 0.05 to 1 rad/s; 3.46 cm on the 1 % of frames above).
  `main` is pinned to it since 2026-10-01.

### Overhangs and stairwell corners (2026-10-07)

On the MuJoCo twin, rounds of journeys on the books of an earlier
exploration (`final_house.py`, `ROUNDS_ONLY=1`), the frozen `main` as the
control on the same maps.

- **The nose against something the map does not have** (44f9902). Under
  apartment's coffee table (its top 0.14–0.22 m above the floor, the head
  at 0.25 m) the map has free floor; the body pushed on the table's edge
  for minutes, sliding a few centimetres a step, so the "under a
  centimetre" stall never counted, and the pose slid with it — 0.32 m off
  after three minutes in one round, then the duck walked into the hole
  with it. The step log now carries what the depth sensor sees in the lane
  (`ahead`): the edge at 0.10 m in 7–9 of 8 frames for some 40 steps. On a
  journey, two forward steps in a row with something in the lane within
  0.15 m in most of the last 0.6 s' frames are a stall: a turn of 20° at
  least, and what was seen goes on the books unless a map wall is within
  0.15 m of it or a booked drop within 0.5 m (the exploration keeps its
  rules). Four rounds a house: it fired once a round in apartment, at the
  table (24 of 24 journeys arrived), never in casa_arredata, and 15 times
  in casa_ingombra (11 of 11, `main` 4 of 5).
- **A walked lane yields to a booked drop within 0.20 m** (9bf7356, was
  0.12). casa_arredata's stairwell had its north rim booked to x 2.45 and
  nothing at its north-east corner; the lanes walked there kept the bath
  route 9–12 cm from the true hole (`route_on_map` with `TRUTH_HOLES`), and
  the duck fell at that corner in two rounds, with 9–11 cm of pose error.
  At 0.20 the route keeps 16 cm (21 cm on the other run's book); no leg of
  the saved tours of apartment, casa_arredata or casa_libera grew or
  closed. Filling the gaps between booked rim points did nothing there:
  the chord runs inside the hole, not round its corner.
- **The A/B, identical tests** (`scripts/twin/houses/final_ab.sh`, 2026-10-07): the frozen
  `main` (aa400b0) and this branch side by side, two twins at a time on
  the same house, the same books, four rounds a house, and casa_ingombra
  two rounds each.

  | | apartment | casa_arredata | casa_ingombra | falls | median s (apartment / arredata) |
  |---|---|---|---|---|---|
  | `main` | 23 / 24 | 24 / 24 | 7 / 12 (3 refused) | 1 | 122 / 109 |
  | this branch | 24 / 24 | 24 / 24 | 10 / 12 (1 refused) | 0 | 120 / 99 |

  The touch fired 2–4 times a round in apartment and 12 times in
  casa_ingombra, never in casa_arredata; `main`'s one miss in apartment was
  g2 through the coffee table, its fall in casa_ingombra on the way to the
  office.

- **Booked before the bump, the prudent way** (branch `seen-ahead`,
  2026-10-07). On a journey, something the depth sensor keeps seeing in
  the lane within 0.30 m (in at least half of the last 0.6 s' frames,
  three at least) goes on the books where the map has free floor, no map
  wall within 0.15 m and no booked drop within 0.5 m — the scuff stall
  that came with it the first time stays out. On the quack-rl bench (420
  journeys) the stick went from 89.8 % to 94.3 % arrived, tip-overs 35 ->
  16; the pilot v3-r6 from 90.2 % to 94.0 %, 10 -> 4. The same A/B as
  above against `main` (2e3979e):

  | | apartment | casa_arredata | casa_ingombra | falls | mean s (apartment / arredata / ingombra) |
  |---|---|---|---|---|---|
  | `main` | 24 / 24 | 24 / 24 | 9 / 12 | 1 | 113 / 104 / 90 |
  | `seen-ahead` | 24 / 24 | 24 / 24 | 9 / 12 | 0 | 111 / 101 / 122 |

  It booked 5–13 things a round in apartment, 33 in casa_ingombra's two
  rounds, none in casa_arredata; `main`'s fall was a turn in place in
  apartment's corridor, no hole near. casa_ingombra's journeys took longer
  round what was booked.

- **A turn in place that learns its coast** (63385be, branch
  `stick-dither`). A turn closed on odometry ended 35–44° past it on the
  MuJoCo twin, whatever its size: 249 of `main`'s 432 journey turns were
  followed by a turn the other way, the duck dithering ±40° at rims and
  tables, and the earlier A/B's one fall of `main` came in such a dither.
  On a journey the map's yaw at the next leg now says how far the body
  went; the excess is folded into a coast (prior 17°, at most 40°) the
  next turns stop short by — learned, so the duck's own gait will set it.
  The same A/B against `main` (2d4574d):

  | | apartment | casa_arredata | casa_ingombra | falls | mean s (apartment / arredata / ingombra) | turns / undone (apartment + arredata) |
  |---|---|---|---|---|---|---|
  | `main` | 24 / 24 | 24 / 24 | 10 / 12 | 0 | 112 / 98 / 109 | 398 / 232 |
  | `stick-dither` | 24 / 24 | 24 / 24 | 11 / 12 | 0 | 90 / 89 / 87 | 200 / 5 |

  The coast settled at 25–35°.

- **Tried and not kept: the journey's rules on the exploration's travel**
  (branch `explore-rules`, 2026-10-07/08). The touch stall, the booking
  ahead and the turn's coast on the exploration's legs too, against
  `main` exploring each house from nothing (`scripts/twin/houses/explore_ab.sh`:
  sessions of 30 min, four at most, then two rounds of journeys on its own
  books). No fall and no phantom drop on either side, the rooms' coverage
  within a point or two; casa_arredata done by itself in three sessions
  (`main` not done in four), casa_libera in two (`main` in one); every
  journey after arrived on both. Even, so the exploration keeps `main`'s
  rules; one exploration a side is too few to call a point either way.

- **Tried and not kept: go_to books what it meets** (branch
  `journey-books`). Booking what the sensor sees ahead before the bump, a
  "scuff" stall (a step that moved under 40 % of a step), facing a hole
  before booking it and a last plan at the tightest margins: against
  `main`'s 47 of 48 journeys and no fall in four rounds a house, 18 of 24
  with 3 falls, then 23 of 24 with 1, then 20 of 24 with 1. A booking of
  a map wall's offset image pushed the route toward a stairwell; the
  scuff counted a step on open floor as a bump.
- **Twin noise.** Two falls of one verification came within 0.1 s of each
  other in two separate twins, both simulators slowed from 49 to 27–29
  odometry ticks a second the five seconds before: the host, not the duck.
  Verifications run two twins at a time from now on.

### daemon 0.16.1 and velstand (2026-10-08)

On the MuJoCo twin at Pollen's daemon-v0.16.1 with `microduck_rl` at
upstream `develop` and policy set v7; the same protocol as above (four
rounds a house on the same books, casa_ingombra two).

- **alpha, daemon 0.15.0 against 0.16.1**: 24/24 + 24/24 both;
  casa_ingombra 10/12 against 11/12; no fall either side.
- **velstand measured** in an empty arena (`scripts/twin/gaitprobe.py`):
  0.115 m/s at vx 0.3 (alpha 0.119), 6° of veer in 10 s straight (alpha
  25°; set v7 trained its bias out), 0.62 rad/s per unit of yaw walking,
  a turn in place at ±1.5 of 44–51°/s, the same dead zone as alpha.
  Robotd's odometry is within 1–2 % of the truth for both, straight, on
  apartment's rug and in step-and-stand legs (`odoprobe.py`).
- **Why velstand first failed**: a standing velstand duck is labelled
  "walk" (no standing network), so the mapper never saw it still and,
  since 0.16.1, robotd's idle glancing took the head — 0/24, the homecoming
  standing down after 16 min. Then, read as still the moment the twist
  ended, its windows began while the body still moved (0.1–0.55 s,
  `settleprobe.py`; alpha 0–0.3) and the 2 s stands kept 1.4 s of
  stillness: 9 pose corrections a round (alpha 30), the pose 0.3–0.5 m
  off in long journeys, once 1.3 m. With the settle (0.6 s) and stands
  that much longer: three rounds, 18/18, the pose 6 cm median, 34–41
  corrections a round.
- **alpha against velstand, the same code and stack**:

  | | apartment | casa_arredata | casa_ingombra | falls | pose (median / p90) | mean s (apartment / arredata) |
  |---|---|---|---|---|---|---|
  | alpha | 24 / 24 | 23 / 24 | 11 / 12 | 1 | 8 / 16, 7 / 11 cm | 92 / 90 |
  | velstand | 24 / 24 | 24 / 24 | 10 / 12 | 0 | 7 / 16, 6 / 10 cm | 103 / 98 |

  velstand's one miss, casa_ingombra's bedroom, ran out of time; alpha's
  fall was in casa_arredata.

### v0.3.0-rc1: the verifications against main (2026-10-09)

On the MuJoCo twin at daemon-v0.16.1, `main` (707db6f) against the release
candidate, two twins at a time, the same books.

| test | main | v0.3.0-rc1 |
|---|---|---|
| journeys, velstand (apartment + casa_arredata, four rounds; casa_ingombra two) | 48/48 + 11/12, no fall | 48/48 + 12/12, no fall |
| journeys, alpha | 48/48 + 11/12, no fall | 48/48 + 12/12, no fall |
| exploration from nothing, velstand (three houses, then two rounds of journeys) | coverage 61–100 % a room, 107 drops booked, none phantom, 34/34, no fall | the same coverage, 93 drops, none phantom, 34/34, no fall |
| the pilot against the stick, velstand, casa_ingombra two rounds | the stick: 4 of 5, then tipped over against a thing near the start (no hole) | the pilot v3-r7-velstand: 12/12, no fall |

- **alpha against velstand, exploring** (the same code, 2026-10-08): no
  fall and no phantom drop either way, the same final coverage; velstand
  slower in the first session (casa_libera done in two sessions against
  one; casa_arredata's bedroom at 11 % after one against 63 %), as its
  stands are 0.6 s longer. Its homecomings came closer: 21/21 confirmed,
  median error 3 cm (alpha 20/20, 8 cm), median 110 s (alpha 85).
- **The guard against a hole by a wall** (cliff.rs): a drop with an
  obstacle at its bearing within 0.25 m either side read as a box's edge;
  on the velstand-tuned bench a brain choosing at random stepped into a
  stairwell set against a wall (stairwell 300038). An obstacle explains a
  drop now only when it stands no farther than the drop + 5 cm, in the
  guard's test only (the books' booking by that rule had put phantom drops
  beside casa_ingombra's toy on 2026-10-06). Reckless brains: 0 holes in
  3,780 journeys under each of the velstand and the MuJoCo calibrations;
  the bench unchanged (the stick 93.3 %), the pilot v3-r7 96.7 → 97.1 %;
  paper twin 53.0 % / 30/30.

### Moving obstacles: four rules (2026-10-12/13)

People and pets are things the map never has: a duck meeting one books
it, and a booked person used to stay booked after leaving. Four rules,
each a knob (docs/knobs.md), now on by default:

1. **Seen ahead from 0.35 m** (`QK_SEEN_AHEAD_M`, 0.30 before): something
   in the lane is booked a little sooner, before the bump.
2. **A step back after a bump or a touch** (`QK_BACK_STEP_S`, 0.6 s; 0
   off): before turning away, only onto floor the map knows.
3. **Booked things forgotten on seen floor** (`QK_FORGET_FREE`, 0 off):
   what a journey booked leaves the books when the sensor sees the floor
   where it stood, three frames within a second. Drops are never
   forgotten.
4. **Approaching movers booked from 0.6 m** (`QK_MOVER_AHEAD_M`; 0 off):
   something in the lane coming nearer faster than the body walks.

**Bench** (`quack-rl`, 420 journeys a walk; the stick, main → the four
rules): velstand 94.8 → 94.0 % arrived, tip-overs 18 → 13, bumps a
journey 2.59 → 1.88; alpha (MuJoCo calibration) 93.1 → 94.3 %, tip-overs
17 → 13, bumps 4.66 → 3.45; no hole either way. The pilot is unchanged
within noise (95.2 → 96.0 %, 96.0 → 96.0 %). `passers`, a bench-only
family (someone in the doorway when the duck gets there, leaving 2-12 s
later): with rule 3 alone the pilot's mean time 71.7 → 67.0 s
(velstand) and 72.3 → 69.3 s (alpha).

**Twin** (velstand, `main` 4c5a2fa against the candidate, two twins at a
time, the main arm with the four knobs off):

| test | main | the four rules |
|---|---|---|
| journeys, apartment, four rounds | 24/24, median 114 s | 24/24, median 124 s |
| journeys, casa_arredata, four rounds | 24/24, median 99 s | 24/24, median 99 s |
| journeys, casa_ingombra, two rounds | 12/12, mean 105 s | 12/12, mean 104 s |
| exploring from nothing, three houses | coverage 92 / 79 / 97 %, one fall (apartment, session 3), 3 phantom drops | 92 / 81 / 95 %, no fall, 4 phantom drops |
| casa_viva (three movers), four rounds | 24/24, mean 97 s, 22 bump episodes | 24/24, mean 97 s, 18 |
| casa_porta (someone in the office's only door), four rounds | 24/24, mean 82 s, 6 bump episodes | 24/24, mean 83 s, 7 |

- casa_viva is casa_arredata with someone in the kitchen's door, someone
  walking the corridor and a cat; casa_porta has one person standing in
  the office's door, 0.7 m wide, who steps aside 10-20 s after the duck
  comes within 0.5 m (`scripts/twin/houses/gen.py`, the twin's
  `TWIN_MOVERS`). A bump episode is the body touching a mover, touches
  less than 2 s apart counted once.
- After exploring, the journeys on the house it made: 12/12 a house on
  both sides, but in casa_libera `main`'s homecoming stood down twice
  (after about 975 s), so its journeys there were not run; the
  candidate's 10/10.
- The apartment's phantom drops lie on the same strip by the stairwell
  as main's (0-2 there in earlier runs).
- **Rule 3 never fired on the twin.** A person booked as a few 5 cm
  points never seals a 0.7 m door: the planner finds no way at its usual
  margins, then goes through at the tightest the body allows once the
  person moves, and what was booked falls behind the duck, where the
  sensor never sees it again. Kept on for the bench's gain; its benefit
  on the twin is unshown so far.
- Verdict: no regression anywhere, fewer tip-overs and bumps on the
  bench, the arrivals within noise. Merged with the four rules on.
- A truncated last record (a recording stopped mid-write) made
  `maploc`'s `evaluate` panic and the coverage come out empty; it now
  evaluates up to it.

### The band: 2.5D at the duck's height (2026-10-14/16)

The band (README "Using it", `maploc::band`) is read by the navigation as
wall. Three twin runs, velstand, two twins at a time, four sessions of
30 minutes exploring from nothing then four rounds of journeys on the
house it made, apartment and casa_arredata:

| run | arm | apartment journeys | "at the tightest" a round | casa_arredata journeys | exploring declared done |
|---|---|---|---|---|---|
| 1 | main e24c6ef | 24/24, median 109 s | 0-1 | 24/24, median 104 s | neither house in 4 sessions |
| 1 | the band as first built | 24/24, median 99 s | 16-23 (rounds 2-4) | 24/24, median 94 s | apartment session 2, casa_arredata 4 |
| 2 | wary: beside a 2D wall, the band needs saturated evidence | 24/24 | 0-17 | 24/24 | casa_arredata 3; the apartment "stuck" twice |
| 2 | snap: returns near the submap's own 2D wall left to it | 24/24, median 109 s | 0 | 17/24 (bath 0/4) | apartment 3 |
| 3 | main e24c6ef | 24/24, median 114 s | 0 | 24/24, median 89 s | casa_arredata 4 |
| 3 | **snap (merged)** | **24/24, median 114 s** | **0** | **24/24, median 94 s** | **apartment 3, casa_arredata 3** |

No fall in any arm. "At the tightest" counts the planner going through
"at the tightest the body allows" for want of a way at its usual margins.

- **Why the first band slowed the apartment.** It thickened the walls by
  a cell or two on their free side: replayed, 67 % of the cells only the
  band blocked touched a wall of the 2D map, and their evidence was
  saturated, not noise. Two passages narrowed (the corridor along the
  bath's wall, a kitchen stool by the wall), and g4 took 220-231 s
  instead of about 110 in two rounds.
- **Wary did not help:** most of those cells were saturated, so a
  stricter threshold beside the walls left them, the slow journeys stayed
  and the duck declared itself sealed in on open floor twice.
- **Snap** removed them where it matters: no tight passage in any round.
  Its casa_arredata journeys in run 2 failed the bath 4/4 with "no way on
  the map"; the frozen map drawn back (`examples/band` on the saved
  session) had the bath reachable with the band at 15 cm of clearance, and
  the difference was the drop book: the corridor's hole before the bath
  door charted at 3 rim points against 9. Run 3, the confirmation, had
  the bath at 94 % from the first session and 24/24 journeys.
- Truth coverage per room at the end, run 3: apartment main 92-100 %,
  snap 94-100 %; casa_arredata main 62-100 %, snap 60-99 % (the bedroom,
  62 / 60 %, is as low in every arm of all three runs).
- The twin's depth sensor casts one ray per zone centre (microduck_rl
  `sim/tof.py`); the real sensor's zone is about 5.6° wide. How a wide
  zone grazing a wall lands in the band is unmeasured until hardware.
- Verdict: no regression in reach, falls or journey time, and the
  exploration ends sooner. The band ships with snap on.

### daemon 0.17.6 and policy set v8 (2026-10-19)

Pollen's daemon-v0.16.2 (#393) moved the policy floor to set v8, whose
velstand "tracks yaw commands"; ducks update themselves, so a duck in
December runs 0.17.x. Branch `daemon-0.17`: built against daemon-v0.17.6
(API 44), velstand's numbers per daemon line (`quack-duck/src/daemon/`),
`daemon = "auto"` choosing the line from robotd's `hello`. Frozen `main`
(7844b26) on daemon-v0.16.1 + set v7 against the branch on daemon-v0.17.6
+ set v8, velstand both, two twins at a time.

- **Set v8 measured** (`gaitprobe.py`, the arena, three trials, beside v7
  under the same load): 0.095 m/s at vx 0.3 (v7 0.115); 11–24° of veer to
  the left in 10 s straight; 1.1 rad/s per unit of yaw walking (v7 0.62);
  a turn in place at ±1.0 of 63–68°/s, where v7 barely moved, at ±1.5 of
  89–108°/s; 12–23° of coast after a spin. Still within 0.4 s of the
  twist's end, as v7. The 0.17 line asks 1.0 for a turn, trims -0.03.
- **The exploration first dithered on v8.** Its turns in place were closed
  on odometry with no coast, and v8's go on further (journeys: closed at
  30°, 77° round by the map; v7 64°): the duck overshot past its own
  threshold and turned back, 256 turns to v7's 112 in a first session,
  the apartment 58 % mapped against 83 %. On the 0.17 line the exploration
  now learns the coast as journeys do (`coast_while_exploring`; off on
  0.16 and for alpha). The numbers below are with it.

| test | main, 0.16.1 + v7 | branch, 0.17.6 + v8 |
|---|---|---|
| journeys, apartment, four rounds | 24/24, median 114 s | 24/24, median 124 s |
| journeys, casa_arredata, four rounds | 24/24, median 94 s | 24/24, median 104 s |
| journeys, casa_ingombra, two rounds | 12/12, mean 116 s | 12/12, mean 119 s |
| casa_viva (three movers), four rounds | 24/24, mean 95 s, 19 bump episodes | 24/24, mean 108 s, 29 |
| casa_porta (a person in a door), four rounds | 24/24, mean 83 s, 7 bump episodes | 24/24, mean 89 s, 10 |
| exploring from nothing: apartment | 92 %, done at session 3 | 80 %, stuck at session 3 (a 4.7 m² piece unreached) |
| exploring from nothing: casa_arredata | 65 %, stuck | 75 %, stuck |
| exploring from nothing: casa_libera | 99 %, done at session 1 | 98 %, done at session 1 |
| journeys on the house it made (apartment / arredata / libera) | 12/12, 10/12, 10/10 | 12/12, 12/12, 10/10 |
| wake-ups, apartment / casa_arredata (localize) | 6/6, 6/6; median 117 / 111 s | 6/6, 6/6; median 144 / 108 s |

No fall in any test on either side.

- **Slower by the walk**: v8 is 17 % slower forward, and the journeys took
  6–15 s more.
- **More bumps with movers** (29 against 19 in casa_viva, 10 against 7 in
  casa_porta), all with the person walking the corridor; per minute 0.67
  against 0.50. Earlier runs of the same test gave 18–22 on one side, so
  this is at the edge of the noise; it is the one figure to watch.
- **Exploring**: the floor known per room by the truth is level (the
  apartment 93–100 % against 92–100 % after session 2); the apartment's
  80 % is the duck's own share, held down by one unknown piece it found no
  way to; in casa_arredata the branch mapped more and reached the bath
  main's map had no way to.
- **The same build on daemon-v0.16.1** (`daemon = "auto"` took 0.16 from
  robotd): two rounds of apartment journeys, 12/12, median 119 s, no fall.
- Harness fixes found on the way: `twin.sh down` now stops what a lost pid
  file left (a robotd left over owned the socket, and the next one
  exited); `explore_ab.sh` starts each house from an empty state.
- Verdict: no regression in reach, falls or wake-ups on daemon 0.17.6;
  slower by the walk; the bumps with movers to be watched. The pilot was
  trained on v7 and does not fly on the 0.17 line until retrained there
  (`DAEMON=0.17 GAIT=velstand calibrate.sh`); the stick drives.

#### Retraining the pilot on the 0.17 line (2026-10-20)

The stick's traces on daemon-v0.17.6 + set v8 (casa_ingombra and
casa_arredata, three tours each, 34/36) went through `DAEMON=0.17
GAIT=velstand calibrate.sh`. Two faults of the simulator's showed first:

- **It turned in place only from |vyaw| 1.45** (set v7's ask): on the 0.17
  line a turn asks 1.0, so the simulated duck could not turn from a
  standstill, and `rl_calib` found no turns in the traces. The thresholds
  now follow the walk's `turn_in_place_rad_s` (alpha and set v7 unchanged),
  `rl_calib` takes `--gait`/`--daemon` and its prior on velstand 0.17 is
  the gait probe's (0.095 m/s, 1.1 rad/s per unit, 65°/s).
- **The stick's traces understate the pilot's curving steps**: a fit on
  them gave 0.66 rad/s per unit of yaw on a short step, where the pilot's
  own steps (±0.35, ±0.7) turn 0.88 on the twin. The second round was
  calibrated on the first pilot's traces.

| arm (twin, daemon-v0.17.6 + set v8) | casa_ingombra | casa_arredata |
|---|---|---|
| stick | 24/24, median 110 s (an earlier pass 22/24) | 24/24, 97 s |
| first pilot (stick's traces) | 19/24, mean 134 s | — |
| second pilot (its own traces) | 22/24, 114 s | 24/24, 105 s |

No fall anywhere. On the bench (the calibrated simulator) both passed
the gate (94.3 % and 94.5 % against the stick's 92.9 % and 91.2 %), on the
twin neither beat the stick: the first dithered at the two narrow
passages (turns left and right, waits, back-offs), the second missed two
journeys on time. Not shipped: on the 0.17 line the stick drives, as it
did through the A/B above. The pilots stay in `rl-runs/calib-v8{,b}`.

#### Round two on the 0.17 line: why the pilot lost, and the simulator made to see as the twin (2026-10-21..26)

Branch `pilot-why`. The question left on 2026-10-20 — why pilots that
pass the bench lose to the stick on the twin — was taken apart one
difference at a time, each measured on the twin: the stick against the
pilot of the same build, four tours of casa_ingombra and casa_arredata,
daemon-v0.17.6 + set v8, two twins at a time (`rl-runs/twin-work/P8/`).

- **Bookings 7.8 cm too near** (`9d59dfb`): kinematics measures a hit's
  range from the sensor, not from the trunk axis its doc names
  (pollen-robotics/microduck#430), so what the books held sat nearer the
  body than it was. Against frozen main, stick to stick (AB7): 24/24 on
  both sides in both houses; casa_ingombra mean 112 → 119 s, casa_arredata
  101 → 102 — within noise.
- **Bookings from the frame's pose, the stick beside a rim** (`fd38eb0`):
  a frame carries the odometry pose it was judged at, and a thing seen is
  booked from there, not from the body up to a curving step later (a bag
  had been booked 0.55 rad round, into the passage beside it); within
  0.5 m of a booked rim the stick walks the legs, where the pilot had
  dithered by casa_arredata's stairwell (+28 s to the bath, +33 s home).
  AB8: 24/24 both arms; pilot 115 s against the stick's 114 in
  casa_ingombra, 100 against 100 in casa_arredata.
- **The handover** (`52ac48a`, `95c66c9`, `e34bedd`): the stick takes the
  legs from a pilot that gets no nearer the goal by 0.15 m in 12 s, and
  keeps them until the body is 0.3 m from where it took over (30 s at
  most) — before that the pilot got them back on the spot every 30 s
  against casa_ingombra's basket and spent the bath's budget; and
  nothing seen ahead is booked within 1.5 s of a turn in place.
- **The simulator** (`1f0d284`, `5f8120b`, `3324b0c`, `9546216`,
  `19a8a6e`): a turn in place coasts on after its stop as set v8 does
  (23° asked, about 56° walked; `rl_calib` fits the coast); a tip-over
  gets up after 4 s with its pose lost a while, instead of ending the
  journey; the sensor's rows sit where the walk carries the head; steps
  turn by side and back-offs as measured; the sensor's frame noise is at
  most 0.02 m. The twin's houses are on the bench (`--families
  twin:<house>`: the twin's tour, each journey starting where the twin's
  last one stopped, its things put down since unmapped) and its other
  houses in training (`twinlike:<house>`); the gate also refuses more
  timeouts, tip-overs or seconds a journey than the stick.
- **Pilot v8l-s3** (`rl-runs/calib-v8l`: v8j's recipe from v8d, seeds 2–4,
  the bench's best): AB13 23/24 and 24/24; with the hold (AB14) 48/48
  arrived, no fall, casa_ingombra mean 110 s against the stick's 112,
  casa_arredata 96 against 101 — paired by journey 2.2 and 4.4 s faster.
  Bench (420 journeys, seeds 200000): pilot 98.6 % arrived, 6 tip-overs,
  1.47 bumps a journey; the stick 98.3 %, 18 and 3.08. The first pilot on
  the 0.17 line not slower than the stick.
- **A rule that won on the twin and lost on the bench** (`6433012`,
  reverted in `fca0e14`): the stick taking the legs within 0.5 m of a
  thing booked on the journey, where the pilot had turned, stepped back
  and waited about ten times a journey before casa_ingombra's bag and
  basket. AB15: 48/48, the pilot 5.2 and 6.2 s a journey faster than the
  stick, the time at the bag 23 → 12 s. On the bench (1,400 journeys,
  seeds 500000) 19 journeys worse against 9 better, arrivals 98.2 →
  97.5 %, tip-overs 40 → 60, bumps 2.80 → 3.69: the stick held beside a
  box too low for the walking sensor and pushed it to the timeout (seed
  500140, 147 bumps). A release when the stick got no nearer brought the
  arrivals back (98.0 %) but not the tip-overs (55). Reverted: nothing
  ships with a regression on the bench, and the twin's three seconds are
  for training to win.
- **The sensor against the twin's truth** (`TOF_TRUTH_LOG` in the twin's
  body server, `examples/tof_vs_twin`, `3b32539`): the twin's sensor walks
  pitched −8.5° and stands at −11°, 0.233–0.238 m up. The simulator's
  beams coming down over a low thing went on to the floor: walking within
  0.2 m of casa_ingombra's bag it returned 4 hits a frame against the
  twin's 10 at the twin's own poses; they meet the top now, 10 against 10.
  The calibration's pitch is −6° (`calib-v8m`): the floor zones match the
  twin walking at −3/−6° and standing at −9°.
- **Retraining on the corrected simulator**: v8m (200 updates from s3,
  seeds 2–4) beat s3 nowhere on the bench's twin houses (casa_ingombra s3
  104 s against the stick's 107; casa_arredata 83 against 88). v8n (600
  updates, seed 2): 98.3 % on the gate's bench against s3's 99.0 % on the
  same calibration, 5 tip-overs against 12 — not better; seeds 3 and 4
  were not run, because finalize's shield test fails on that calibration
  (next).
- **A gap the corrected sensor shows up** (`rl-runs/calib-v8n`): at the
  calibration's −6° the reckless-back brain falls into the stairwell of
  seed 300002 (at −3° it does not; at 600 seeds both give 6–7 falls in
  12,600 walks). The trace: the duck turns from the rim, the stick takes
  the legs 0.34 m from it and walks the route along the hole's side; the
  drops on the books sit 12–42 cm inside the hole, because a drop is
  booked at `range_m`, where the floor was expected, and not at the rim,
  which lies between the last floor the column saw (`edge_min_m`) and
  that — one row of the sensor nearer. The route keeps 0.20 m off a
  booked drop, so the body's edge can overhang the rim. `main` books the
  same way (the branch did not touch it); on the twin's A/B the rims come
  from the oracle, so the A/B does not see it, exploring from nothing
  would. To fix in a round of its own: book the rim between
  `edge_min_m` and `range_m`, then the bench's stairwell family, 600
  reckless seeds on both calibrations, and exploring from nothing on the
  twin.
- **The shields' test at 600 seeds** (`rl_eval --reckless`, 12,600 walks):
  7 hole falls after the revert, 6 before, three seeds common — the stick
  clipping the corner of a rim nothing had booked, a known limit (the
  route keeps 0.20 m off a booked drop, not off an unbooked one). finalize's
  60 seeds pass.
- **People walking between the rooms**: `casa_gente` and the movers that
  step aside or back (see the changelog, 2026-10-26). On the bench the
  pilot v8l-s3 arrives 89 % of the time with 2.2 contacts with people a
  journey, the stick 84 % and 8.0; the losses are the duck bumping someone
  who waits in a door — the behaviour the next round trains. The twin
  (AB16, the stick against pilot v8l-s3 on the same build, four tours):
  the stick 23/24, mean 110 s, 41 contact episodes with people (touches
  less than 2 s apart counted once); the pilot 23/24, mean 119 s, 33
  episodes; no fall. Each missed one journey to the time budget — the
  stick the bath, 741 touches in the passage by the stairwell, where the
  person waiting for it had no room to step aside; the pilot the kitchen,
  pushed about by two people in the corridor's west end. Where the people
  cross the way (kitchen, bedroom) the pilot is 30–50 s slower than the
  stick, past the stairwell 54 s faster: it meets people with more waits
  and back-offs, the stick with more pushing. The bench had said 89 %
  against 84 % and 2.2 against 8.0 contacts a journey: the twin agrees on
  the order and on the stick's pushing, and is kinder on arrivals.
- **Against frozen main** (`dcafd35`, AB17: main's stick on one twin, the
  branch's pilot v8l-s3 on the other, four tours of each A/B house, the
  same books): no fall on either side, 24/24 arrived everywhere. The
  pilot mean 113 s against main's stick 117 on casa_ingombra, 96 against
  100 on casa_arredata; paired by journey 4.2 and 3.9 s faster, faster in
  14 and 18 journeys of 24; the pose at arrival 0.17 m off the truth on
  both sides. Per goal the pilot gives up a little where the way is clear
  (home: 102 against 90 s on casa_ingombra) and gains where it is not
  (office 91 against 108, bedroom 129 against 140). That is the number
  the user asked for — a pilot trained on a stick that does not do worse
  than the stick — and what shipped v8l-s3 as the 0.17 velstand pilot
  (`quack-rl/pilots/v8l-s3-velstand/`).
- **The sensor's blind zone, and a look at the floor before stepping onto
  what the map does not know** (2026-10-27, branch `look-down`). The rim
  booked one row inside the hole (below) was tried as the cause of the
  reckless falls and was not: booked at the middle of the sensor's edge
  span instead, the falls stayed (7 → 9 at −3°, 6 → 5 at −6°, 600 seeds a
  family) and the body came nearer the rims (the stick's nearest 5.7 cm
  against 8.4), so it was not kept. The traces of the falls say what is:
  the sensor cannot see the floor nearer than where its nearest row lands
  — 0.60 m at −3°, 0.52 at −6°, 0.42 at the twin's standing −11°
  (`examples/hole_walk`) — in a stand or walking alike, and a stairwell
  against a wall is hidden a second way: within 0.4 m of its rim the wall
  beyond answers at the range the floor was expected and the guard's
  "a wall's foot, not a hole" rule dismisses the drop
  (`examples/guard_probe`, seed 300291). Every fall was a turn in place
  the gait took 30–66° past what was asked, then straight steps into an
  unbooked stairwell 0.3–0.6 m ahead that no frame had ever seen. The
  answer is a look: before a forward step whose stride (0.12–0.40 m
  ahead, a body wide) runs onto cells the map holds as neither floor nor
  wall, or that is the first after a turn in place of 0.5 rad or more,
  the head is pitched at the floor 0.30 m ahead (robotd's `robot.look`)
  for 0.45 s and handed back; the rows then land from about 0.15 m, and
  what they see goes through the guards and on the books as any stand's
  frames do (`look_first`; `QK_LOOK_DOWN=0` off). The turn is a word of
  its own because the map's is not enough off the bench: the simulator
  holds a hole's cells unknown, but the mapper marks every cell under a
  beam free up to the wall the beam hit, so a stairwell against a wall is
  free floor on the twin and the duck alike — 400 s of exploring the
  apartment from nothing on the map's word alone made 0 looks. (The
  sensor's own floor beams were tried as the word instead, the stride
  seen as floor from any pose in the judge's memory: the walking frames'
  floor is sparse, and the stride read unseen every two to four straight
  steps, 29 looks in 118 steps on a corners journey.) Two more things the
  twin taught, 2026-10-27: robotd drops a `robot.look` sent as a
  notification without a word (only move, head, pose and mouth go that
  way), so it is a request now; and the mapper's head sweep, which writes
  the head at 20 Hz and tells a foreign pose only after 2.5 s of its own
  commands, would have taken the head back within a tick — the explorer
  lends it the head for the look (`ExploreHandle::lend_head`) and it
  stands aside outright. Bench, 420 journeys: arrivals 98.8 / 98.3 %
  (pilot / stick, from 98.8 / 98.6), 2.5–3.4 s a journey more (3–13
  looks a journey, from the turns; the map-only word cost 0.1–2.5 s and
  kept the arrivals, and a 0.3 rad turn cost 97.9 / 97.1 %). Reckless
  brains, 600 seeds a family at both calibrations: **0 falls into a hole
  in 25 200 journeys**, from 7 and 6; their timeouts up (1266 → 1505 at
  −3°: they turn at every step). On the twin against frozen `main`
  (AB18b, four tours of each A/B house, 48 journeys an arm): 48 / 48
  arrived with either, 0 falls, arrival errors 0.17 / 0.18 m as before;
  the branch looked 105 times in casa_ingombra and 82 in casa_arredata
  (4.4 and 3.4 a journey, all but seven from a turn — the maps there are
  complete), none clamped by robotd, none taken back by the sweep; the
  looks cost 6.2 s a journey in casa_ingombra (median 9.0) and 2.7 s in
  casa_arredata (median 3.1), 0.8–1.4 s a look. The journeys 20–30 s
  apart are strings of hole turns at the rim by home, on either arm.
  Exploring the two houses from nothing against `main` (e18: up to three
  sessions of 30 min, then two rounds of journeys on its own books): the
  branch looked 32–60 times a session and 20–31 a round, none clamped,
  none taken back by the sweep, 0 falls and 0 phantom drops on either
  arm; its maps came out fuller — casa_ingombra 76 % against 63 % (the
  bath 93 % against 10 %: `main` never went in, and two of its twelve
  journeys there failed for want of a way on the map), casa_arredata
  done after two sessions at 78 % against `main` stuck at 69 % after
  three — the rims covered 0.97 against 0.72 and 0.95 against 0.97,
  journeys 12 / 12 and 12 / 12 against 10 / 12 and 12 / 12, medians 124
  and 106 s against 112 and 102. The fuller maps are one run each, and
  exploring from nothing varies from one run to the next; what the run
  says for sure is that the look costs the map, the rims and the
  arrivals nothing.
- **The turn in place's overshoot was a command left in robotd** (branch
  `turn-stop`, 2026-10-27). The todo's next item was the turn the gait
  takes 30–66° past what was asked, to be closed in shorter chunks. A
  probe on the twin first (`scripts/twin/turnburst.py`: turns of 10–90° closed on
  robotd's odometry as `stick_turn` closes them, the truth read from the
  simulator's bridge) said otherwise: the odometry lags the truth 0–5°
  at the close, and the body goes 36 / 45 / 47° further after a 20 / 45
  / 90° turn only when nothing is sent after the close — 3–6 / 5–15 /
  8–21° when a stop is sent at once. A timed move (`run_timed`) repeats
  its command every 50 ms to its end and sends no stop, and the stand
  after it sends nothing either; robotd holds the last command to its
  deadman, 500 ms — a third of a right angle at set v8's 65°/s. The
  coast the turns stop short by (`learn_coast`) had learned that hold as
  the gait's coast: 33–40° at the end of AB18b's tours, 162 turns there
  landing +15° past what was asked at 30–60° and +35° at 60–120°, with
  a spread of ±40°. Two more things the probe showed: a walk of a second
  before the turn changes nothing, and under 15° from a standstill the
  body turns and comes back (the turn's final angle 0°). The fix is a
  stop at the end of every turn in place (`Body::stop`, a zero
  `robot.move`; `QK_TURN_STOP=0` for the old way); the coast then learns
  what the gait itself coasts. The simulator holds a spin's last command
  to the deadman unless stopped and splits `rl_calib`'s fitted coast (the
  yaw past the turn's stop by odometry to the next event: hold and gait's
  coast in one) into the two; a walking leg's hold is left in the fitted
  speed, to measure. Bench, 420 journeys: arrivals 99.0 / 98.1 % (pilot /
  stick, from 98.8 / 98.3), journeys 74.3 / 76.8 s (from 75.6 / 79.5);
  reckless brains, 25 200 journeys (600 seeds × 7 families × 3 brains ×
  2 calibrations): 2 hole falls, both seed 300570 of the mixed family
  with the straight brain, one per calibration — the known lost-pose
  chaos spot (0.9 m walked in 203 s, 8 bumps, 60 looks, the hole turned
  from again and again until a step into it); the base build had 0 there
  by the dynamics' luck, and the new simulator without the stop falls
  there too, with the back brain. Not the stop's doing, left as it is.
  The reckless brains' timeouts fell with the exact turns (back 637 →
  528, random 654 → 442, arrivals 84 → 87–89 %). Twin A/B against frozen
  `main` (AB19, four tours of each A/B house, 24 journeys per arm and
  house): 48/48 both arms, 0 falls; cluttered house `main` 114.9 s mean /
  113.2 median, the branch 117.0 / 111.7 (paired +2.0, median +1.5);
  furnished house `main` 105.6 / 99.7, the branch 99.7 / 92.0 (paired
  −5.9, median −3.1). The turns' close: `main` landed a median 43–44°
  past what was asked (quartiles 34–50°) with a coast learned to 29–31°;
  the branch 12–16° (quartiles 3–19°) with a coast of 13–17° — the
  gait's own, the hold gone. Looks 107 / 73 on the branch against 110 /
  102, the branch's legs 80 / 72 against 77 / 70, arrival error 0.17–0.18
  m both.

- **The duck learns its own walk: the gait ledger** (branch
  `gait-ledger`, 2026-10-27). The walk's numbers the navigation plans
  with were coded priors per daemon line and profile, measured on the
  twin; the one learned at run time, the turn's coast, was lost at every
  restart. The ledger takes every leg and turn as a measurement — the
  speed by the map's pose over a free step, the trim that would cancel
  a straight step's veer by odometry, the yaw per unit over a curving
  leg of 0.8 s or more, a turn in place's rate, and the coast as before
  — keeps the last 32 samples of each beside the map per daemon line
  and profile, and lays their median over the prior once 5 are in (the
  trim 10), bounded about the prior. Measured three ways. On the
  bench, a walk the priors get wrong on purpose (the twin's fitted
  calibration with its speed +25 %, a veer of 0.12 rad/s, its yaw per
  unit ×0.8; 280 journeys, the stick, one thread so the ledger learns
  in order): 98.6 % arrived without the ledger, 98.2 % with, 69.4 against
  68.1 s a journey, 2.37 against 2.44 bumps — a journey closes every step
  on the map's pose and every turn on odometry, so the numbers matter
  little there; the ledger found the speed (0.138 against 0.133 true)
  and the trim (−0.07 to −0.13 against −0.136), never the yaw per unit
  (no curving leg of 0.8 s on a journey: the stick's steps are 0.6 s)
  and the coast at 0.57 rad, what the per-journey mean found before it
  (the simulator's odometry scale read as coast). The simulator's veer
  was found to act only under |vyaw| < 0.1, so a trim past that turned
  the simulated body the other way and the ledger oscillated; the veer
  now acts under every forward command (the bench moves within its
  noise: pilot 98.6 / 74.1 s from 99.0 / 74.3, stick 98.8 / 78.2 from
  98.1 / 76.8; reckless brains 25 200 journeys: 1 hole fall, seed 300570
  again). On the twin with the wrong line's priors on purpose
  (daemon-v0.17.6, set v8, quack-navd told `daemon = "0.16"`: 0.115 m/s,
  0.62 rad/s per unit, a turn asked at 1.5), exploring casa_arredata
  from nothing for 15 minutes: the speed learned at 0.103–0.110 m/s
  from the 27th sample on (the twin's fitted 0.107; the 0.17 line's
  prior 0.095), the turn's rate 1.32–1.38 rad/s, 241 samples, 57 % of
  the house, 0 falls. The first run put the trim at its bound (−0.25)
  after six straight steps: a step on the heels of a turn in place had
  the turn's coast in it, read as a veer — such steps give no yaw now,
  and the second run's trim moved from 0.12 to 0.04 on 14 samples, hence
  its 10. The yaw per unit got no sample on the twin either (the
  exploration's legs are straight or turns in place) and the coast none
  on the 0.16 line's rules (its exploration does not learn it): both
  stay at their priors there, which is the design. Twin A/B against
  frozen `main` (AB20, four tours of each A/B house, the branch's ledger
  empty at the start and learning through the tours): 48/48 arrived on
  both arms, 0 falls; casa_ingombra 111.5 s a journey against main's
  112.3 (medians 105.7 against 107.1, paired difference +0.1 s median,
  −0.9 mean), casa_arredata 101.0 against 100.5 (medians 93.7 against
  95.1, paired +0.0 median, +0.5 mean) — the same walk within noise,
  which is what a journey closed on the map should give. What the
  ledger learned on the 0.17 line's own priors: the speed 0.103 m/s
  after casa_ingombra's four tours and 0.109 after casa_arredata's
  (1 517 and 3 186 steps seen; the prior 0.095, the twin's fitted 0.107),
  the trim +0.020 then +0.009 (the prior −0.03: the twin's body veers the
  other way from what the line's file says, by a hair), the turn's rate
  0.88 then 0.98 rad/s (prior 1.0), the coast 0.25 then 0.27 rad (prior
  0.3, the logged coasts 13–19°), the yaw per unit still without a sample
  (a journey's curving legs are shorter than 0.8 s). The second house
  opened on the first's numbers — the ledger file lived on through the
  boots and the houses — and the times did not move: a learned walk
  carried into another house is at worst harmless.
  Exploration A/B against the same frozen `main` (e21, 2026-10-28: each
  arm explores both houses from nothing, three sessions of 30 minutes
  each resumed where the last one stopped, then the map is frozen and two
  rounds of six journeys are run on it; the exploration A/B wipes the
  state per house, so the branch's ledger started empty in each): the
  maps came out as full as main's — casa_ingombra 70 % mapped against
  74 (bath 0.93 against 0.97, bedroom 0.64 against 0.62, the rest within
  two points), casa_arredata 74 % against 71 (both arms' third session
  ended with no reachable frontier, the unknown left 4.7 m² against 5.9),
  2 483 and 1 774 exploring legs against 2 388 and 1 874, refusals 11
  and 30 against 20 and 24, 0 falls on either arm. The branch's first
  casa_ingombra session mapped 63 % with the bath at 0.1 against main's
  80 % with the bath at 0.9 — a different order of rooms, not a slower
  walk: the second session put the bath at 0.94 and the houses met.
  Journeys: 24/24 arrived on both arms, 0 falls; casa_ingombra 106.5 s
  median against main's 121.5 (paired −5.0 s median; main's one 225 s
  journey to the office pulls its mean to 137.6 against 111.5),
  casa_arredata 101.5 against 101.5 (paired −2.5 s median, −5.9 mean);
  the frozen map's wake relocalized in 110–125 s against 110–145. What
  the ledger learned from empty, twice over: the speed 0.107 m/s in
  casa_ingombra and 0.105 in casa_arredata (3 120 and 2 570 steps; the
  prior 0.095, the twin's fitted 0.107), the trim −0.028 and −0.021
  (the prior −0.03 — on the exploration's long straight legs the twin's
  veer agrees with the line's file, where AB20's short journey legs had
  put it a hair the other way), the turn's rate 0.927 rad/s in both
  (prior 1.0), the coast 0.269 and 0.263 rad (prior 0.3), the yaw per
  unit one sample in each, still under its five. Two houses learned
  apart agree to a thousandth on the speed and the turn: the numbers
  are the body's, not the house's.
  The roadmap's N2 test, first run (S9, 2026-10-28): the branch on
  Pollen's daemon-v0.17.9 stack (promoted 2026-10-26; the 0.17 line's
  numbers were measured on 0.17.6, and the quack-duck file says so),
  `daemon = auto`, no file edited, the ledger empty; two twins on the
  same stack, one with the ledger and one with it off
  (`QK_GAIT_LEDGER=0`), casa_arredata from nothing (sessions of 30
  minutes, at most three) then two rounds of six journeys on the frozen
  map. Both arms declared the house done after two sessions — the first
  time the exploration A/B's arredata ended on the duck's own word
  rather than the budget or a stuck frontier — at 81 % mapped with the
  ledger (the unknown left in pieces of 2.3 m² at most, 245 submaps,
  94 loops) and 78 % without (4.3 m², 236 submaps, 71 loops); rooms
  within two points of each other and of e21's; 12/12 journeys on both,
  0 falls, 109.0 s median with the ledger against 106.5 without (paired
  median 0.0 s, mean +3.0); the frozen map's wake relocalized in 110 s
  against 110–125. The ledger learned on 0.17.9 what it had on 0.17.6:
  the speed 0.103 m/s (1 930 steps), the trim −0.019, the turn's rate
  0.955 rad/s, the coast 0.277 rad, the yaw per unit no sample.
  Honest reading: 0.17.9's robotd differs from 0.17.6's only in the idle
  head, so the walk the ledger measured is the same walk, and on and off
  are the same by right; what the test shows is the duck running on a
  daemon it had never seen with nothing changed, which is what N2 asks.
  The test of a walk that *did* change waits for Pollen's next policy
  set.
  The next two numbers (branch `ledger-turn`, 2026-10-28). The turn in
  place's rate, measured since the ledger began and used by nothing,
  now sets the time a turn gets before it is given up as not turning:
  twice its time at the measured rate (0.87–0.95 rad/s on the twin) and
  a second, where it had been twice its time at 0.5 rad/s, the slowest
  side ever measured, which stays the floor until a rate is learned.
  The yaw per unit was to come from the stick's 0.6 s pulses, nearly all
  the curving legs the explorer and the journeys make (the ledger had
  waited for legs over 0.8 s and seen one sample in three A/Bs). The
  bench said nothing against it (the perturbed walk 98.2 % with the
  ledger on either way, 68.0 against 68.1 s), the twin did: AB21, frozen
  `main` f18a89c against the branch, four tours of each house, both
  ledgers empty at the start — 48/48 arrived and 0 falls on both arms,
  casa_arredata 100.8 s a journey against 100.3 (paired median +0.0),
  but casa_ingombra 127.8 against 110.8 (paired median +8.5 s, mean
  +17.0). The branch's ledger had learned the yaw per unit at 0.82 after
  casa_ingombra and 0.63 after casa_arredata, falling toward its bound
  (0.55), where main's turns and trims came out as in e21. The traces
  say why: a pulse's yaw per unit is not one number on this walk. Over
  main's 447 curving pulses in casa_ingombra, with the stick's gain on
  the prior, the yaw per unit of command by odometry was 0.99 rad/s at
  |vyaw| 0.3, 0.82 at 0.4, 0.76 at 0.5, 0.84 at 0.6, 0.76 at 0.7 (casa_arredata:
  0.93, 0.90, 0.92, 0.96, 0.80) — the walk's yaw response flattens as
  the command grows. The stick asks 1 / (yaw per unit × 0.6 s) of yaw per
  radian of heading error, so a lower number is a higher gain, bigger
  commands, and samples taken further up the flat end: a loop. The
  branch's stick sent 912 curving pulses in casa_ingombra against
  main's 447, 322 of them at the 0.7 clamp against 68, and its
  measured yaw per unit at 0.7 was 0.54 — the zigzag that cost the
  17 s. Taken out: the pulses give no sample again, and the number
  stays at the prior the calibration fitted on legs of a second or
  more; the finding stands in the module's own words. What would learn
  it honestly is a gain curve by command size, or a stick that closes
  its heading on odometry inside the pulse rather than on a gain.
  Twin A/B of the budget alone (AB22, the same frozen `main`, four tours
  of each house, both ledgers empty at the start): 48/48 arrived on both
  arms, 0 falls; casa_ingombra 119.2 s a journey against main's 115.8
  (medians 118.0 against 112.0, paired +1.5 s median, +3.4 mean),
  casa_arredata 99.2 against 99.5 (medians 95.0 against 96.0, paired
  +0.0 median, −0.3 mean) — the same walk within noise, as AB20 was. The
  branch's rate came out at 0.82 rad/s after casa_ingombra (110 turns)
  and 0.96 after casa_arredata (151): a 1.5 rad turn's budget at 4.7 and
  4.1 s where it had been 7.0, two and a half times the turn's own time.
  The settle and the sides (branch `ledger-settle`, 2026-10-29). The
  settle is watched where the body's state arrives, in the cliff guard's
  body lane at 20 Hz: the state whose applied twist is gone starts the
  clock, the first whose odometry moved under 0.02 m/s and 0.05 rad/s
  from the state before stops it; a twist back first, or two seconds
  gone by, and there is no sample. On the twin it reads 0.12 s (the
  median of 32; the samples 0.05–0.42, most at 0.06, 0.12 and 0.18 —
  the 20 Hz stream's own grain), where the coded number was 0.6: the
  settleprobe of 2026-10-08 measured from the *command* going to zero,
  and robotd's own smoothing of the applied twist takes most of that
  time; measured from the applied twist vanishing, as the mapper's
  stillness is, the body is still almost at once. Every stand with a
  stop in it is 0.48 s shorter for it, and the mapper's still window
  opens that much earlier. The sides are read off the stick's pulses,
  which cannot give the yaw per unit as one number (above) but can give
  the ratio of the two sides at the same commands: each pulse at |vyaw|
  0.3–0.6 (the 0.7 clamp left out, where the curve is flattest) gives
  its side's yaw per unit of *steering* sent, `vyaw × gain`; the trim is
  not in the denominator — it cancels the veer, and the veer is in the
  yaw, so with it in the veer reads as a side difference (the bench's
  perturbed walk, veer 0.12 rad/s: 0.99 to the left against 0.55 to the
  right where the walk's sides are 0.75 and 0.84, inverted; with the
  trim out, 0.97 against 0.74, still the veer's leftover inside a pulse
  — the gait's turning on scales the trim, the veer is whole — so a
  walk whose trim in force is past 0.06 rad/s gives no side sample, and
  the file's gains stand). A side's number waits for 16 samples (a
  pulse's yaw has a spread of half its gain, the calibration says; the
  sides differ by a tenth); each side's gain is the two sides' mean over
  its own, within 0.75–1.25. On the twin the sides read 0.67 left
  against 0.95 right in AB23's casa_ingombra, 0.69 against 0.98 in
  casa_arredata, 0.82 against 1.05 and 0.75 against 0.85 in e22's — the
  right turns more per unit, as the calibration's pulse gains (0.75,
  0.84) had it — for gains about 1.2 left and 0.86 right; and in the
  traces the yaw per unit of what was *asked* met between the sides,
  0.73 against 0.83 (main 0.71 against 0.86) in casa_ingombra, 0.79
  against 0.85 (main 0.79 against 1.02) in casa_arredata. AB23, frozen
  `main` 678ca25 against the branch, four tours of each house, both
  ledgers empty: 48/48 arrived on both arms, 0 falls, the branch faster
  in both houses — casa_ingombra 107.9 s a journey against 117.1
  (medians 99.5 against 113.5, paired −12.5 s median, −9.2 mean),
  casa_arredata 91.8 against 101.5 (medians 87.5 against 92.5, paired
  −8.5 median, −9.7 mean): the stands' half second, sixty to a hundred
  times a journey. Because the settle moves the mapper's still window,
  the exploration A/B too (e22, each arm both houses from nothing,
  three sessions of 30 minutes, then the map frozen and two rounds of
  journeys): casa_ingombra 79 % mapped against main's 80 (main declared
  it done in the third session, the unknown in pieces of 2.3 m²; the
  branch ended its second and third stuck with 5.1 and 4.9 m² out of
  reach; rooms within two points — bath 0.95 against 0.92), casa_arredata
  done on the duck's own word after two sessions (2.4 m² left) against
  main's three ending stuck at 77 % (5.1 m²); journeys 22/24 against
  21/24 — the bedroom's goal (−2.10, −1.10) fell in an unmapped pocket of
  both arms' maps and was refused in both rounds by both, and main
  refused the office once as well — 0 falls, the arrived journeys
  casa_ingombra 99.0 s against 110.1 (paired −10.0 median), casa_arredata
  97.8 against 105.2 (paired −10.0). The ledger on e22 learned the
  settle 0.123 in both houses, the sides 0.82/1.05 and 0.75/0.85, the
  trim −0.011 and −0.028. One open observation: AB23's branch learned a
  trim of −0.082 then −0.052 where main's was −0.014 and e22's branch
  −0.011 and −0.028, and under it the straight steps' yaw by odometry
  was zero on both arms (−0.003 against +0.004 rad/s) — the body walked
  straight under either; what asked for the larger one in AB23 is not
  known.
  One walk per state of the body (branch `ledger-state`, 2026-10-30).
  What robotd says of the body: a policy label (`walk`, `stand`, a
  skill's name, `held` while somebody holds the duck), `picked_up`,
  measured joints and commanded targets, velocities and currents — and
  no "carrying" of its own. The mouth is a servo (closed −5°, open 30°,
  `robot.mouth` 0–1, no skill drives it), so a load in the beak is the
  one state the daemon shows without being asked: the mouth commanded
  shut and held open by what is in it, `joints[mouth] − targets[mouth]`.
  The watch holds either side of its thresholds for a second before the
  state moves: 12° past the target and the body is carrying, 6° and it
  is free. The first cut had 5° and 2°, and the twin was "carrying" at
  once: MuJoCo never moves the mouth, so it reads 0 against a closed
  target of −5° — a 5° gap for ever, now under the threshold on
  purpose, and the twin's `robot.gait` says `free` with `mouth_gap_rad`
  0.0873. What the state does to the walk — the carrying walk keyed
  `<line>/<profile>/carrying`, its priors the free walk's numbers as
  they stand, half the samples before its own count, the free walk's
  answering where it has none — is tested in the ledger's own tests
  (the free walk's speed kept while the loaded walk learns a slower one
  on three samples, the free one back at once when the load is gone,
  the loaded one remembered when it is picked up again); on the twin
  the body never carries, and the A/B can only say the free walk did
  not change. AB24, frozen `main` 5efc2dd against the branch, four tours
  of each house, both ledgers empty: 48/48 arrived on both arms, 0
  falls; casa_ingombra 108.4 s a journey against main's 102.0 (medians
  103.0 against 96.5, paired +0.0 s median, +6.5 mean), casa_arredata
  91.3 against 91.8 (medians 87.5 against 84.5, paired −0.5 median,
  −0.5 mean) — the same walk within noise; the body free throughout,
  one walk in the branch's file, `mouth_gap_rad` 0.0873 all along. The
  trim once more: the branch's casa_ingombra learned −0.105 and its
  casa_arredata −0.013 (AB23: −0.082 and −0.052; e22: −0.011 and
  −0.028; main: −0.014). Three runs out of four put casa_ingombra's trim
  past −0.08 since the settle was learned, casa_arredata's never: the
  shorter stand reads the stop's own yaw in that house's many short
  legs, or something else does — to be measured on its own before the
  trim is trusted on a house like it.
  Measured (2026-10-30; branch `ledger-trim`, 2026-11-01). Two rounds
  of journeys per house on main, with robotd's state stream recorded
  at 20 Hz beside the trace — the clock, the applied twist, the
  odometry — and three readings of it. The walk's answer to small yaw
  commands: in 0.6 s pieces of walking, the applied yaw (the trim in
  it) against the odometry's yaw rate is a line of slope 1.0 rad/s per
  unit from ±0.05 to ±0.5 in both houses (casa_ingombra: −0.051 at
  −0.05, +0.072 at +0.05, −0.521 at −0.55), no dead zone: a trim of
  −0.05 turns the body by −0.05. The stop's own yaw: from the last
  state with a twist, +0.007 rad at 0.12 s and −0.007 at 1 s in
  casa_ingombra, −0.015 and −0.043 in casa_arredata, on the five and
  eight stops long enough to read — small, and beside the point, since
  the stick's pulses run back-to-back (the walking windows are 4.3 s
  long, seven pulses) with no stand in them: the shorter stand never
  touched the trim's samples. The cause is the sample itself: a
  straight step's yaw by odometry has a spread of 0.17 rad/s
  (casa_ingombra) and 0.14 (casa_arredata) about a veer of +0.005 and
  +0.001, ten to thirty times the signal; the median of 32 carries a
  standard error of 0.032–0.038 rad/s, so the trim wanders ±0.03–0.05
  on noise alone, and its feedback through the body (the slope of 1.0
  over 32 samples) is too slow to pull it back — a replay of the rule
  over any trace, with the rates fixed, walks off to the bound, and the
  −0.08…−0.11 of casa_ingombra were that wander (this measurement's own
  run: −0.052 and −0.010). The fix on `ledger-trim`: a trim sample is a
  run of 3–8 consecutive straight steps, their yaw over their time —
  the gait's sway averages out across the run, the veer does not —
  ended by a curving step, a turn in place, a step that does not count
  or a gap of 1.5 s; and the trim's ring holds 128 samples where the
  rest hold 32 (standard error about 0.017 on single steps, less on
  runs). The bench's perturbed walk (veer 0.12 rad/s at 0.88 rad/s per
  unit, the exact trim −0.136): run samples of −0.05…−0.15 and the trim
  learned at −0.119 over six seeds; over 40 seeds in order, arrivals
  98.2 % against main's 97.9 on the same walk, 69.0 s a journey against
  68.2, bumps 3.26 against 2.24 (clutter 9.3 against 5.2, mixed 9.4
  against 4.9 — the bench's families are 40 journeys each, and the
  stick's bumps in them run from 4 to 9 between runs of the same code).
  AB25, frozen `main` 2aaa912 against the branch, four tours of each
  house, both ledgers empty: 48/48 arrived on both arms, 0 falls;
  casa_ingombra 105.1 s a journey against main's 101.8 (medians 99.5
  against 97.0, paired +1.0 s median, +3.4 mean), casa_arredata 91.5
  against 92.1 (medians 86.0 against 89.0, paired +0.0 median, −0.7
  mean) — the same walk within noise. The trim: the branch learned
  −0.037 in casa_ingombra from 29 run samples and −0.034 in
  casa_arredata from 77, the run samples spreading 0.044 and 0.052
  rad/s where single steps spread 0.15–0.17 — the two houses agree to
  three thousandths, where single-step sampling had put them 0.09
  apart; main's own trim ended at −0.052. A run sample comes every
  four to five straight steps (29 in four tours of the cluttered house,
  77 in the furnished one), so the ring of 128 fills over a few
  sessions, and the median of 29–77 carries a standard error of
  0.007–0.012.
  The N2 test on daemon-v0.18.3 (S12, 2026-11-01): Pollen's 0.18 line
  (API 44 → 47: the vet book's gallery, the OS update, the telemetry;
  the walk untouched, the fall predictor armed only after 200 ms
  standing; the policy set still v8), `daemon = auto` taking it as the
  0.17 line validated on 0.17.6, nothing edited, the ledger empty, two
  twins on the stack with the ledger on and off, casa_arredata from
  nothing then two rounds of journeys: both arms declared the house done
  after two sessions (78 % mapped with the ledger, 2.9 m² left; 77 %
  without, 2.4 m²), rooms within three points, 12/12 journeys on both, 0
  falls, the ledger's arm 102.3 s a journey against 108.2 (medians
  101.5 against 104.0, paired −5.0 s median); the ledger learned from
  empty 0.099 m/s (2 089 steps), a settle of 0.126 s, a trim of −0.044
  from 43 run samples, the sides 0.81 against 0.93, a coast of 0.288
  and a turn in place at 0.752 rad/s — the one number off its 0.17.6
  values (0.85–1.02 there), worth a look on the next tours of that
  stack before anything is read into it.
- **The rim on the books where the rim is** (branch `rim-booking`,
  2026-11-01). A drop went on the books at `range_m`, the floor
  distance of the first beam that found no floor: that beam's floor is
  already missing, so the point is inside the hole by the sensor's row
  spacing. `examples/drop_edge` measures it on the simulator's hole
  0.5 m ahead and one beside the lane, at −3°, −6°, −9° and −11°,
  walking and standing: `range_m` lands inside the hole every time,
  0.03–0.17 m deep; `edge_min_m`, the last beam below it that still met
  the floor, lands 0.07–0.14 m outside ahead (and inside, obliquely, for
  the hole beside); the middle of the two lands within ±0.07 m of the
  rim ahead and within 0.08 of it beside. On the bench's stairwells the
  beam's point was 12–42 cm inside (the pilot's finalize, 2026-10-26).
  A disc booked inside the hole leaves the route's margin — the drop
  radius and the planner's — measured from inside it. `Drop::rim_m` is
  the middle, or 0.10 m short of `range_m` when no beam below saw the
  floor. The first cut booked it *instead* of the beam's point: the
  shields (600 seeds, three reckless brains) at calib v8l gave one hole
  fall in 12 600 where frozen `main` gave none — the mixed family's
  seed 300570 with the reckless-straight brain, a hole's north-east
  corner with a box 8 cm past its rim; replayed, main times out there
  (its closest approach 0.22 m), the branch walks in; with the booking
  switched back in the same binary (`QK_RIM_BOOK=0`) it times out
  again. Why: the rim's disc had replaced the beam's, and on the rays
  that give no reach — oblique ones, obstacle edges — the hole's inside
  lost its disc (273 hole points booked against 370 in that replay).
  The second cut books the rim's disc *beside* the beam's when the two
  are 5 cm or more apart: the books a superset of main's, the inside as
  it was, the rim's side with its disc; seed 300570 then arrives (222 s,
  closest approach 0.20 m). Shields on the second cut against frozen
  `main` a658937 (600 seeds, three brains, calibs v8l and v8m, 12 600
  journeys each): hole falls 0 and 0 against main's 0 and 1 — main's
  one is seed 300570 at v8m, the same corner, which the branch arrives
  at both calibs; tip-overs 637 and 613 against 627 and 611; timeouts
  1162 and 1123 against 1174 and 1133; routes refused as "no way on the
  map" 14 and 12 against 16 and 14 — the narrow-passage risk did not
  show; the stairwell family's closest approach to a rim 0.052, 0.057
  and 0.039 m (back, random, straight at v8l) against main's 0.046,
  0.021 and 0.037, and 0.069, 0.024, 0.055 against 0.045, 0.034, 0.042
  at v8m — farther, as a disc nearer the rim should keep it. One fall
  of the branch's where main arrives: mixed seed 300224 at v8l with
  the reckless-back brain, a tip-over (24 bumps by a mover beside a
  hole, the duck at the hole's edge when it went) after the rim's disc
  routed it the other way round — with `QK_RIM_BOOK=0` in the same
  binary it arrives as main does; counted here, as main's corner fall
  is above. The unchanged bench (60 seeds, the stick and the pilot):
  arrivals 98.6 and 98.6 % against 98.6 and 98.8, times 77.6 and 73.6 s
  against 78.2 and 74.1, the stick's closest approach to a rim 0.097 m
  against 0.074, the pilot's 0.093 against 0.088. Exploration A/B
  on the twin (e23, each arm both houses from nothing, three sessions of
  30 minutes, then four rounds of journeys on the frozen map — the only
  A/B where the books fill from the sensor; the journey A/Bs run on the
  oracle's true rims): 0 falls on either arm; casa_ingombra main 80 %
  mapped, done in its third session, the branch 63 % then stuck with
  21.8 m² out of reach (the bath wing, its floor 0.08 known);
  casa_arredata main 68 % then stuck twice with 7.8 m² (its bath 0.09),
  the branch 77 %, done in its second session (bath 0.93); journeys
  20/24 and 20/24 for main against 19/24 and 23/24 — the misses all
  refusals of goals in the unmapped part, no fall — the arrived ones
  casa_ingombra 115.4 s against 123.0 (paired −5.0 s median),
  casa_arredata 105.1 against 85.3 (+5.0). Each arm lost one bath, and
  the harness's reading of the books says why: *phantom* drops — more
  than 0.20 m from any hole — in the 0.49 m corridor passage beside the
  stairwell, 0.2–0.3 m north of its rim (main's arm three of them at
  (2.1–2.4, 0.18–0.26) in casa_arredata, the branch's one at (2.1,
  0.21) in casa_ingombra): a pose error at booking that the old booking
  makes as well, and which a disc 7 cm nearer the floor can only make
  more decisive. The two A/Bs before (e21, e22) had reached all eight
  baths on both bookings. A paired check on casa_ingombra alone (S10:
  the same binary with and without the rim's disc, two sessions and a
  round): the disc's arm fell at the office door in its first session —
  an obstacle 0.10 m ahead for several steps, nothing to do with a rim,
  and the harness gave up the rest — while the arm without reached the
  bath (0.93) and its books put the hole discs a median 4.5 cm inside
  the rim already (36 % outside, 30 % deeper than 0.10 m: the twin's
  sensor sees its rims close; the 12–42 cm were the bench's stairwells
  at −6°). Two more explorations with the disc (S11, two twins, two
  sessions and a round each): the bath reached in both (0.88 then 0.92,
  0.94 then 0.94), 6/6 journeys each, 0 falls, rim coverage 0.90/0.55
  and 0.85/0.53 — main's usual — with three and four phantoms, all at
  the living room's sunken corner. So on the twin the rim's disc
  neither seals the passage nor adds much; its gain is where `range_m`
  falls deep, and the open item is the phantom in the passage, which
  belongs to the pose at booking, not to where the disc is laid.

- **A move ends where it says** (branch `move-ends`, 2026-11-01; the
  roadmap's N3). A timed move leaves its last command in robotd, which
  holds it to its deadman half a second on; the explorer's turns in
  place have sent one explicit zero at their end since 2026-10-27 (the
  turn stop), the walks and `robot.move` had not. Now `robot.move` sends
  one after its time unless the caller asks to `hold` (a move another
  follows at once), and a mapping step sends one at its walk's end when
  a stand follows; a step with no stand — the explorer's pulses, one
  after the other — leaves the gait running. Measured on the twin
  (casa_arredata, the stick's walk, set v8), four of each by robotd's
  odometry at 20 Hz until the body stood still: a 2 s walk at vx 0.3
  reached 0.16–0.17 m when its time ran out either way (the gait's own
  start-up is in that), then went on 1.2 cm with the zero (0.9–1.5)
  and was still 0.83–0.96 s after its time, against 5.1 cm held
  (4.7–5.6) and still after 1.23–1.40 s; a 1.5 s turn at 0.8 rad/s had
  turned 33–64° when its time ran out (the gait turns 0.75–1.0 rad/s
  at that command, and takes a while to), then went on 5.6–10° with the
  zero, still 0.64–0.76 s after, against 30.5–38.3° held, still
  1.05–1.26 s after. One of the four held walks moved 3 cm in all — the
  gait did not take the command that once; the three others agree to a
  centimetre. So a move's end is now within 2 cm and 10° of where its
  time ends, where it had been 5 cm and 35°; the stand after a mapping
  step begins 0.4 s sooner on a body already still. Twin A/B against
  frozen `main` 5ded400 (AB26, four tours of each house, both ledgers
  empty): 48/48 arrived on both arms, 0 falls; casa_ingombra 104.8 s a
  journey against 103.8 (medians 96.5 against 103.0, paired +0.0 s
  median, +1.0 mean), casa_arredata 90.6 against 91.2 (medians 87.5
  against 88.0, paired −0.5 median, −0.5 mean) — the same walk within
  noise, as the journeys' legs are the stick's pulses, which this does
  not touch.

- **quack-navd as a service** (branches `service` and `service-lease`,
  2026-11-02; the roadmap's N4 and N5). The protocol has a version and a
  crate (`quack-nav-proto`, v1–v5), a client crate (`quack-nav-client`),
  events pushed, a lease, a queue of jobs and `nav.act` over `robotd`'s
  skills ([docs/design/service.md](design/service.md),
  [docs/protocol.md](protocol.md)). Checked live on the twin: the hello;
  a short journey heard from the pose found to its arrival, with its
  progress each second; a lease refusing another connection's journey
  by the holder's name while its reads passed, ended by that
  connection's stop; the simulator's skills read from `robot.skills`
  (roulade, kick_left, kick_right, ground_pick, sit_toggle); a five-step
  queue — a journey, a place remembered, a walk then `kick_left` (0.5 s),
  a journey to an unknown place, a return — stopped at the fourth with
  its reason; a queue stopped midway ending "stopped on request". Two
  faults the live run found and that were fixed: sitting down was read
  as a fall (now a seated body with its label held 2.5 s is the end of
  `sit_toggle`: sit 2.6 s, rise 0.9 s), and a queue's journey right after
  a rise was refused on a pose not yet trusted (now the queue waits up
  to a minute for the map and tries again: 9 s, then arrived). Twin A/Bs
  against frozen `main` 06d9892, four tours of each house: AB27 (hello,
  events, client) 48/48 both arms, 0 falls, paired medians 0.0 and 0.0
  s; AB28 (all of it, every call through the new path) 48/48 both arms,
  0 falls, paired medians 0.0 and +1.0 s.

  The roadmap's N4 test (2026-11-03): quacksat's navigation lane and
  quack-control's bridge moved onto `quack-nav-client`, each saying
  `nav.hello` first; quack-control subscribes to the events and asks for
  the status when one comes. On one twin, four short journeys under each
  page in turn, the time from quack-navd's own `job` done event to the
  page's event stream carrying the journey done: 0.01 s every time with
  the events (the twin's quack-control said hello to a v5 daemon) against
  1.00, 0.14, 0.26 and −0.04 s with main's poll (the negative one the poll
  reading the done state before the events' watcher, which looks five
  times a second).

- **After a fall or a carry the duck finds itself** (branch `findme`,
  2026-11-08/10). `scripts/twin/houses/findme_bench.py` on a frozen map,
  BAM + backlash, robotd's pick-up detector on: at each of six goals a
  house the duck is carried by a hand (`carry`), shoved over (`fall`), or
  shoved and carried while down (`fallcarry`), then sent to the next goal;
  the verdict is on the first pose it trusts after it stopped trusting
  the old one (right: within 0.30 m and 20°). What `main` did: after a
  watchdog loss the near search refused the right pose and gave up on
  the carried one, 4.8 m off; in casa_ingombra a wrong pose agrees with
  the windows about as well as the right one (residual 0.10–0.20), so most
  carries went unnoticed; robotd's `picked_up` was ignored; and a lost
  duck had its `go_to` refused, so after a fall nobody walked it. The
  branch widens a refuted carried pose to the whole map after six
  windows (24 after a fall), reads a pick-up as a carry, lets a `go_to`
  find a lost duck first, keeps the walk-and-look search's side in a
  furniture pocket (it flipped at each look in casa_ingombra), and doubts
  a pick-up while the duck lies after a fall until it is held 2 s
  (robotd hands the fallen duck back to the policy, whose stand-up reads
  as held for about a second, p 0.80–0.81 against 0.91–0.99 for a hand).
  Paired A/Bs, both arms the same tree, the base with the knobs off
  (`rl-runs/twin-work/FM/ab*`, 450 s a trial):

  | A/B (dev at) | kind | base right / wrong / unnoticed | dev right / wrong / unnoticed |
  |---|---|---|---|
  | 1 (`08e6d9e`) | carry | 1/12 / 7 / 4 | 4/12 / 0 / 0 |
  | 4 (`4d3bcb2`) | fall | 8/12 / 0 / 0 | 9/12 / 0 / 0 |
  | 4 | fallcarry | 0/12 / 3 / 0 | 5/12 / 1 / 0 |
  | 5 (`db29f3a`) | fall | 9/12 / 0 / 0 | 11/12 / 0 / 0 |
  | 5 | fallcarry | 1/12 / 3 / 0 | 3/12 / 2 / 0 |
  | 6 (`1056071`) | fall | 4/12 / 3 / 0 | 10/12 / 0 / 0 |
  | 6 | fallcarry | 0/12 / 1 / 3 | 4/12 / 1 / 0 |
  | 7 (`20ef1e1`) | carry | 6/12 / 1 / 5 | 10/12 / 0 / 0 |
  | 7 | fall | 7/12 / 1 / 0 | 9/12 / 1 / 0 |
  | 7 | fallcarry | 2/12 / 2 / 0 | 8/12 / 0 / 0 |

  A/B 5 doubted a pick-up while down to the end, and the carries from a
  fall lost to it (3/12 against 5/12): the 2 s rule of A/B 6 believes the
  hand again. The base varies a lot between A/Bs (falls 4–9 of 12): read
  the sums, not one row. The bench (60 seeds from 200000, stick and
  pilot) and the shields (600 seeds from 300000) give the same 840 and
  12,600 episodes as `main`, field for field: they do not run the Mapper.
  Left: the whole-map search after a carry is
  slow (8 of 12 carries not found in 450 s); a stand-up held over 2 s is
  taken for a hand (2 of 12 falls in A/B 6); and the bench asks its
  `go_to` 10 s after the event, refused while the duck is still down
  (2–5 trials an A/B, both arms), without asking again.

  Exploring with the detector on (`FM/ex`, two houses, three 30-minute
  sessions, against `main` 9a56a6c) the branch at `1056071` lost itself in
  4 of 4 later sessions with no fall: robotd's detector fires for about a
  second while the duck walks (0.84 s at p 0.94 in `main`'s own arm), the
  branch believed it, and the feed passed held as a sit, which armed the
  suspicion. `20ef1e1` doubts a pick-up on its feet too until held 2 s
  (`MAPLOC_PICKED_UP_HELD_S`; a hand holds 3 s at p 0.99), takes no still
  window while held, and no longer reads held as a sit: in `FM/ex2` one
  pick-up was doubted, none believed, and A/B 7 (above) is the branch's
  best. In both exploration A/Bs the branch's first session ended early
  ('stuck', or 'mapped' at 39 %) in 3 of 4 houses against 0 of 4 for
  `main`, with no loss, pick-up or fall before: with the slots swapped
  (`FM/ex3a`, `ex3b`) the branch ended 0 of 4 early and `main` 2 of 4 —
  it follows the twin's second slot, not the branch.

- **Exploring, out of a pocket at the body's half-width** (branch
  `unseal`, 2026-11-11). First sessions on the twin ended early
  ("stuck: frontiers remain but none is reachable", or "mapped" at 39 %) in
  7 explorations since 2026-11-08, all the same way: sealed in, the
  explorer (its `stuck` ≥ 2) picked frontiers at 0.10 m, `Job::travel`
  planned them at 0.12, "no way to … on the map", refused, 19 in a row,
  done. In casa_ingombra the study's 0.7 m door has the basket beside it,
  0.4 m left. Now the way is planned at 0.10 too, with `planner_walls()`
  (drops at their margin). They had come mostly from the second twin
  (/tmp/qb, 5 of 12 against 0 of 12 in `rl-runs/twin-work/FM/ex*`), but the
  same `main` on both twins (`SLOT`, two runs, 2026-11-11) ended none
  early, the second twin's coverage lower in all four pairs (52/54/41/50 %
  against 59/56/56/58 %), with nothing found to tell the twins apart
  (robotd at 50 Hz on both, sockets and files per state) — so the A/B
  scripts now alternate the twins. A/B (`rl-runs/twin-work/US`, BAM,
  pick-up detector on, three runs, alternating):

  | | casa_ingombra | casa_arredata |
  |---|---|---|
  | `main` | 50 %, mapped early, 48 % | 51 %, 69 %, 59 % |
  | `unseal` | 51 %, 51 %, 53 % | 54 %, 58 % (12 squeezed legs), 61 % |

  Bench (60 seeds from 200000) and shields (600 seeds from 300000): the
  same 840 and 12,600 episodes as `main`.

- **A refuted shadow seed looked for near where it fell** (branch
  `seednear`, 2026-11-12). The long tails of the search after a carry
  (`findme_bench.py`, 450 s a trial) were not a blind search: replaying
  the twin's runs through maploc's bench with the host's events
  (`MAPLOC_REPLAY_EVENTS`), the shadow's fit was right, but the seed it
  gives — the fit composed with the odometry since the shadow began —
  had drifted on the twin, a window refuted it, and the next agreement
  waited for two or four more answers, 30 s apart. Now a refuted seed is
  looked for once in the refuting window's basins within 1 m and 0.6 rad
  (`MAPLOC_SEED_NEAR_M`); one basin alone is the new seed, still
  confirmed by two windows and the valley test. Without waiving the
  one-window uniqueness test the change did almost nothing: in
  casa_arredata, whose rooms look alike, it refused poses 0.1 m from the
  truth four windows in a row; the shadow's fit vouches instead.
  Replayed, 56 carries from 10 runs (`SL`, `SC`, two houses): never found
  9 → 4, wrong 0 → 0; 12 apartment wakes the same. A/B on the twin
  (`rl-runs/twin-work/SN/ab1`, BAM + backlash, pick-up detector on, base
  `MAPLOC_SEED_NEAR_M=0`, 4 trials a kind):

  | house, kind | base right / wrong / never / down | dev right / wrong / never / down |
  |---|---|---|
  | casa_arredata, carry | 4/4 / 0 / 0 / 0, median 262 s | 4/4 / 0 / 0 / 0, median 186 s |
  | casa_arredata, fall | 3/4 / 1 / 0 / 0 | 2/4 / 1 / 1 / 0 |
  | casa_arredata, fallcarry | 0/4 / 0 / 3 / 1 | 3/4 / 0 / 0 / 1 |
  | casa_ingombra, carry | 4/4 / 0 / 0 / 0, median 188 s | 4/4 / 0 / 0 / 0, median 158 s |
  | casa_ingombra, fall | 2/4 / 1 / 0 / 1 | 3/4 / 0 / 0 / 1 |
  | casa_ingombra, fallcarry | 1/4 / 0 / 2 / 1 | 2/4 / 0 / 1 / 1 |

  Four relocalizations went through the new seed, all right (0.03–0.16
  m against the truth); every wrong one in both arms (0.5–1.1 m) came
  from the ordinary window path along a corridor or from a pose resumed
  unverified. Bench (60 seeds from 200000) and shields (600 seeds from
  300000): the same 840 and 12,600 episodes as `main`, field for field.
  Tried on the way and not kept (branch `fastfind`): legs of up to 5 s
  where a look saw room (no gain), a walk straight toward free space
  (worse in replay), the first panorama in thirds (about 10 s, within
  the noise).

  Exploring from nothing (`SN/ex`, BAM + backlash, pick-up detector on,
  three 30-minute sessions, against `main` 9960a29): coverage casa_arredata
  59/61/63 % (`main`) against 59/61/62 %, casa_ingombra 52/66/67 %
  against 60/61/63 %; no session ended early; the new seed never fired
  (nothing carried) and the branch trusted no pose more than 0.3 m from
  the truth (`main` one, resumed unverified, 2.2 m); one fall in the
  branch's last casa_ingombra session, none in `main`'s.

- **Beside Pollen's duck on its own** (branch `autod-coexist`,
  2026-11-13). Pollen's daemon 0.21 brings `autod`, which walks the
  house by itself when `robot.autonomous` is on and yields only to the
  pad. quack-navd now names itself to robotd (`hello {client:
  "quack-navd"}`), reads the switch and the driver from the state stream,
  and before a moving tool switches `autod` off (`QK_AUTONOMY=pause`, the
  default; `refuse` and `ignore` too), switching it back on 30 s after
  the job (`QK_AUTONOMY_RESUME_S`) if it was ours to switch. Live on the
  twin with daemon 0.21.1 and policy set v10, `autod` on and wandering:
  `robot.map_explore` stopped it, robotd showed `move.source` =
  `quack-navd`, and 30 s after the exploration `autod` was back on and
  wandering; no fall. Not tried live: the refuse mode, the homecoming
  waiting while `autod` runs, the head sweep standing aside.

  On the usual stack (daemon 0.17.6, set v8, BAM + backlash, pick-up
  detector on), where robotd never reports the switch, against `main`
  3a3e5f2 (`rl-runs/twin-work/AC`): bench (60 seeds from 200000) and
  shields (600 seeds from 300000) the same 840 and 12,600 episodes,
  field for field; twin journeys, 4 tours a house:

  | house | `main` arrived, falls (down), mean s | branch arrived, falls (down), mean s |
  |---|---|---|
  | casa_ingombra | 23/24, 2 (1), 114 | 24/24, 3 (0), 113 |
  | casa_arredata | 24/24, 0, 94 | 24/24, 1 (0), 94 |

  The code paths are the same there (no autonomy line in the branch's
  logs), so the falls are the twin's noise; every fall in the branch's
  arm was recovered and the journey arrived.

### daemon 0.21 and policy set v10: the walk is set v7's (2026-11-13/14)

Pollen's daemon-v0.19.0 pins policy set v9 and v0.21.0 set v10; both ship
set v7's `velstand.onnx` byte for byte (sha256 `ce894d30b334…`; set v8's is
`2fc7f8ee6acd…`). quack-navd mapped every daemon from 0.16.2 on to the 0.17
line, set v8's walk.

- **Gaitprobe, the same twin (BAM), two twins side by side, 3 repeats:**

  | | 0.21.1 + set v10 | 0.16.1 + set v7 |
  |---|---|---|
  | speed at vx 0.3 | 0.087–0.088 m/s | 0.085–0.086 m/s |
  | yaw rate per unit, walking | 0.46–0.73 | 0.50–0.69 |
  | turn in place at ±1.0 | 2–6 °/s | 2–6 °/s |
  | turn in place at ±1.5 | 29–36 / 42–43 °/s | 25–31 / 44–46 °/s |
  | veer in 10 s straight | −29…+1.5° | −12…−14° |

- **The fix:** 0.19.0 on is the 0.16 line again; with `"auto"` the walk
  slot's file (`robot.policies`) names the line by its bytes (FNV-1a),
  before the version. Live: 0.21.1 + set v10 → 0.16, 0.17.6 + set v8 → 0.17.
- **A/B on daemon 0.21.1 + set v10**, BAM, stick, 4 rounds a house, `main`
  7104b7f against the branch: bench (840 journeys) and 600-seed shields
  (12,600) identical to the episode. Journeys on the twin:

  | house | `main` arrived, falls (down), mean s | branch arrived, falls (down), mean s |
  |---|---|---|
  | casa_ingombra | 0/24, 0, — | 24/24, 5 (0), 116 |
  | casa_arredata | 8/24, 0 (0), 172 | 24/24, 0, 93 |

  `main` on 0.21 turned 4–9° where it asked for far more (the 0.17 line's
  turn rate on set v7's walk) and ran out of its 300 s with no leg walked.
  The branch's numbers match the 0.16 line's on 0.16.1 (24/24, 113 s and
  24/24, 94 s); its five falls were all recovered and the journeys arrived.

### A sit keeps the search near; woken seated (2026-11-14/15)

- **Sit-near**, A/B on the twin, one binary, base `MAPLOC_SIT_NEAR=0`:
  bench (840) and 600-seed shields (12,600) identical to the episode.

  | | base | sit-near |
  |---|---|---|
  | find-yourself right (carry, fall, fall+carry; 2 houses × 6) | 26/36, 0 wrong | 27/36, 0 wrong |
  | journeys, casa_ingombra / casa_arredata | 23/24, 24/24 | 23/24, 24/24 |
  | pollen_vslam under `autod`, our ATE aligned (2 runs) | 93, 118 cm | 12, 28 cm |
  | the same, worst moment | 2.7, 5.3 m | 0.36, 1.19 m |

  `autod` sat about ten times a run; each sit made the search global while
  it walked on, and in the room of four symmetric pillars a wrong basin was
  confirmed. Pollen's own mapd, beside it on the same runs: 46, 3, 146 and
  12 cm.
- **Woken seated**: bench and shields identical to the episode. Measured on
  Pollen's real sessions (salone_jj s2, s3, scored by their `mtruth`): before,
  no window inked; after, the stops land 2.8 and 9.9 cm median (Pollen's
  maploc 2.8 and 5.5 cm).

### Finding itself after a carry: triangulation and the down-pulse burst (2026-11-17/18)

- **The recurring wrong**, casa_arredata, a fall then a hand carry of 4 m
  to (1.4, 1.2), the same trial 5 times on one twin:

  | | right | wrong | lying fallen | never |
  |---|---|---|---|---|
  | before | 0/5 | 4/5 (3.6, 3.7, 4.3, 0.97 m) | 0 | 1 |
  | `MAPLOC_DOWN_PULSES=3` | 3/5 | 0/5 | 2 | 0 |

  Every wrong pose lay by the spot of the fall: the carry read as 4–6
  pick-up pulses 1–3 s apart, each doubted as a stand-up, and the near
  search kept on.
- **A/B on the twin**, one binary, base = both off, 2 houses, a side 12
  carries and 24 carries from a fall:

  | | base | both on |
  |---|---|---|
  | right / wrong / never / lying fallen | 21 / 2 / 5 / 8 | 24 / 0 / 3 / 9 |
  | carries from a fall, the duck up: right, wrong | 10/16, 2 | 13/15, 0 |
  | relocalizations over 0.5 m from the simulator's truth | 3 of 38 (1.0–1.25 m) | 0 of 40 |

  Standing carries 11/12 both. "Lying fallen": the duck did not get up on
  its own within the trial (robotd does not stand a fallen duck up), the
  same in both arms.
- **Pollen's real recordings** (salone_jj s2, s3): stops, carries and map
  scores unchanged — after their carries our map, not the search, is the
  limit (Known limits).
- Bench (840) and 600-seed shields (12,600): identical to the episode (`rl_eval` does not run the mapper).
- **Journeys** (twin A/B against main 2b5c84c, 4 rounds per house, two twins):
  every journey arrived in both arms. casa_arredata: 0 falls in both, 94 vs 93 s.
  casa_ingombra: 3 vs 9 falls, then 5 vs 3 with the twins swapped (8 vs 12 in
  48, every fall recovered and the goal reached); 118 vs 118 s, then 125 vs 112 s.

### Finding itself with a filter over the map (2026-11-20/23)

What changed: lost on a map it has, the duck keeps a belief over every free
cell and 15 headings (±14° around the gyro's, which a carry does not break),
moved by the odometry and weighed by every stand's view and every second of
walking; the verdict needs 90 % of the belief within 15 cm of the peak, two
stands 15 cm apart, and the last stands' joined view fitting there to 4 cm
(`maploc/src/gridfilter.rs`).

- **Pollen's real recordings** (salone_jj s2 and s3 with their ground
  truth). 72 kidnaps cut out of the two sessions: the map as it stands at
  one time, the duck dropped into the recording at a later one, half of
  them told to the mapper as a carry and half as a sit. Right = within
  15 cm of the camera's truth. Our rows are replays with the map knobs
  the real room needs and the twin does not, none of them a default
  (`MAPLOC_CELL=0.025`, `MAPLOC_TOF_CEILING=0.40`,
  `MAPLOC_TOF_FLOOR_SLOPE=0.03`, `MAPLOC_TRACK_MAX_AFTER=0.08`,
  `MAPLOC_TRACK_MIN_GAIN=0.9`, `MIN_WINDOW_BEAMS=25`,
  `MAPLOC_CARRY_YAW_DEG=8`): on the plain defaults the real room's map is
  the limit (Known limits), and that is not remeasured here.

  | | right | 15–17 cm | wrong | never |
  |---|---|---|---|---|
  | the searches before (`MAPLOC_GRID_FILTER=0`) | 2 | 0 | 3 (22, 91, 91 cm) | 67 |
  | the default | 53 | 4 | 3 (22, 91, 91 cm) | 12 |
  | the filter alone after a sit too (`MAPLOC_GRID_FILTER_ONLY=heading`) | 55 | 4 | 0 | 13 |
  | Pollen's maploc 0.21.1 | 50 | 0 | 3 (35, 35, 61 cm) | 19 |

  The three wrong ones are kidnaps told as a sit, answered by the search
  that holds a sit near; the default keeps that search because a real sit
  in place is confirmed by it in one window, where the filter would ask for
  a walk. The heading window: ±8° 46 right, ±10° 52, ±14° 55, ±18° 55 (the
  gyro's heading is 9–13° off late in s3). Both sets were looked at to
  choose it, and they are cuts of two recordings: a claim on these 72, not
  beyond.
- **Three of those knobs are defaults now** (2026-11-27): the ToF ceiling
  (`MAPLOC_TOF_CEILING`, 0.40 m: returns higher than that are dropped, as
  Pollen's maploc does), the floor slope (`MAPLOC_TOF_FLOOR_SLOPE`, 0.03)
  and the carried heading window of the older searches
  (`MAPLOC_CARRY_YAW_DEG`, 8°); 0 turns each off. The same 72 cases on the
  plain defaults, the replay's `MIN_WINDOW_BEAMS=25` alone (a pad-driven
  duck stops with fewer beams than quack-navd's sweep gives):

  | | right | 15–17 cm | wrong | never | median time |
  |---|---|---|---|---|---|
  | the defaults before | 34 | 0 | 6 (22–37 cm) | 32 | 19–64 s |
  | the three on (the defaults now) | **57** | 4 | 3 (24, 37, 89 cm) | 8 | 19–21 s |
  | without the ceiling | 36 | 2 | 6 | 28 | 18–21 s |
  | without the floor slope | 52 | 1 | 3 | 16 | 21 s |
  | without the heading window | 57 | 4 | 4 (+97 cm) | 7 | 19–21 s |
  | the earlier lab set (+ 2.5 cm cells and the looser tracking bars) | 53 | 4 | 3 | 12 | 62–64 s |
  | Pollen's maploc 0.21.1 | 50 | 0 | 3 (35, 35, 61 cm) | 19 | |

  The ceiling is most of it. Why was not measured; the guess is that
  returns from above the duck's head (a table's top, a shelf) fall where
  a 2-D map cannot hold them alike from every side. The 2.5 cm cells (4× the grid on the duck) and
  the tracking bars are not needed and stay off. The quack-rl bench (60
  seeds) and the 600-seed shields are identical per episode before and
  after (they do not run the mapper's projection).

  These 72 cases mark the duck engaged and start from a map already drawn:
  they measure the search, not a whole session. The same two sessions
  replayed whole find 1 real carry of 10 against Pollen's 5 (2026-12-04,
  below and Known limits).

  On the twin (2026-11-27, viewer on, daemon 0.17.6 + set v8, BAM, the
  pick-up detector on), the defaults now against the defaults before:

  | | before | now |
  |---|---|---|
  | journeys, 2 houses × 4 rounds (against local main) | 48/48, 3 falls | 48/48, 5 falls |
  | finds itself, P9 maps, 36 a side (carry, fall, carry from a fall) | 27 right, 0 wrong, 6 down | 27 right, 2 wrong or unnoticed, 6 down |
  | explores from nothing, 30 min, casa_ingombra | 51–55% mapped, 0 falls | 72% mapped, 1 fall |
  | explores from nothing, 30 min, casa_storta | 68% mapped | 66% mapped |

  The journeys arrive all, as before; the two extra falls are in
  casa_ingombra, all recovered, and why was not looked at (4 rounds; it
  may be noise). Carries are 12/12 on both sides; the 2 wrong ones are
  after a fall in casa_arredata. In casa_ingombra the bedroom goes from
  21% to 61% of its floor known and the bath from 9% to 82%; one session
  a house, a hint, not a measure. The real recordings are where the gain
  is; the twin's ToF has no table tops above the duck's head, so the
  ceiling has little to drop there.

- **A/B on the twin**, one binary, 2 houses, 4 rounds, a side 48 carries,
  48 falls and 48 carries from a fall; the filter arm ran
  `MAPLOC_GRID_FILTER_ONLY=heading`, which after a carry or a fall is what
  the default does:

  | | the searches before | the filter |
  |---|---|---|
  | right / wrong / unnoticed | 104 / 4 (0.36–0.99 m) / 3 | 115 / 0 / 0 |
  | after a carry: right, median and worst time | 44/48, 164 s, 468 s | 48/48, 86 s, 130 s |
  | after a fall: right, never, lying fallen | 33/48, 5, 5 | 37/48, 8, 3 |
  | carried from a fall: right, never, lying fallen | 27/48, 6, 14 | 30/48, 2, 16 |

  Every verdict of the filter came within 15 stands (114 verdicts, median
  7); past 20 the older searches rejoin it. An earlier A/B with the older
  searches always beside it (window ±8°): 120 right of 144 and one wrong,
  1.09 m after a fall, given by the near search.
- **The same A/B again on the plain defaults** (2026-11-23/24, the filter
  arm with no knob set, the other with `MAPLOC_GRID_FILTER=0`; a crash of
  the Mac cut round 2, whose unfinished pair was run again):

  | | the searches before | the default |
  |---|---|---|
  | right / wrong / unnoticed | 108 / 5 (0.55–4.91 m) / 1 | 112 / 0 / 0 |
  | after a carry: right, median and worst time | 45/48, 162 s, 429 s | 47/48, 81 s, 114 s |
  | after a fall: right, never, lying fallen | 34/48, 6, 6 | 38/48, 6, 4 |
  | carried from a fall: right, never, lying fallen | 29/48, 2, 15 | 27/48, 2, 19 |

  After a fall alone the filter is slower where it is right (median 92 s
  against 57 s): it asks for a walk, the near search does not. 109
  verdicts, median 7 stands, 14 at most.
- **Where the map has nothing** (2026-11-23, `scripts/reloc-lab/offmap.py`
  and `offmap2.py`, a Python copy of the filter that agrees with the Rust
  one on most cases, not all). No recording ends in an unmapped room, so
  the 72 cases were replayed with the map erased within 0.5 m of where the
  duck walks: the filter gave a verdict, false by construction, in 10 of
  72 (1.2–1.7 m off). They are a lookalike place that two stands fit, or a
  belief gathered while nothing fitted that passes on the one stand that
  does. Asking the place to explain the stand before too (its joined view,
  carried back by odometry, fits there to 5 cm) leaves 2; asking it of the
  two stands before leaves none. With the map erased within 0.8 m, none
  either way. The check on one stand is now the default
  (`MAPLOC_GRID_FILTER_BACK=1`). On the whole map, replayed through the
  real mapper: the same 53 right, 4 at 15–17 cm, 3 wrong and 12 never as
  without it, and 3 of the 72 found 74 s later; on two stands the same
  counts and 21 found later (9–74 s). The twin A/B above ran without the
  check.
- **"This is not on my map"** (2026-11-24). Lost, the mapper now counts
  the stands in a row whose joined view fits nowhere on the map within
  5 cm; at six it says so (`off_map` in `robot.map_status`), the search
  for a pose ends and the job it served fails with that reason, where
  before it walked and looked for its whole budget (240 s at least). The
  search inside the mapper goes on, and a pose found later takes it back.
  Measured through the real mapper (`scripts/reloc-lab/offmap_rs.py`, the
  36 carries of the 72 cases, the filter alone, the map erased around the
  duck's path with `MAPLOC_DEBUG_ERASE`):

  | map | false pose, check off | false pose, check on (default) | "not on my map" said |
  |---|---|---|---|
  | whole (72 cases) | — | — | 0 of 72 |
  | erased within 0.5 m | 4 of 36 | 1 of 36 | 12 of 36 |
  | erased within 0.8 m | 0 of 36 | 0 of 36 | 17 of 36 |

  It is said 75–85 s after the carry (median), always before any false
  pose. Most carries where it is not said are followed in the recording
  by another carry within three stands, which starts the count again; in
  the others the far walls still on the map fit to 4 cm now and then. Not
  yet run on the twin, and nothing yet starts a map of the new room.
- **Both checks on the twin** (GF4, 2026-11-24, one binary, 2 houses,
  4 rounds; the old arm `MAPLOC_GRID_FILTER_BACK=0 MAPLOC_GRID_FILTER_OFF=0`,
  the other the defaults):

  | | both off | the defaults |
  |---|---|---|
  | after a carry: right, median time | 48/48, 83 s | 48/48, 84 s |
  | after a fall: right, never, lying fallen | 34/48, 8, 4 | 38/48, 4, 4 |
  | carried from a fall: right, never, lying fallen | 27/48, 2, 18 | 35/48, 2, 10 |
  | wrong or unnoticed | 3 (0.34, 0.62, 4.73 m) | 3 (0.30, 0.30, 0.77 m) |

  None of the six came from the filter: each is a pose kept after a fall
  (two of them at 30 cm). "Not on my
  map" was never said on the whole map.
- **"Not on my map" on the twin, first try** (GF5, 2026-11-24, 5 carries a
  house, the filter's map erased within 1 m of all five carry spots):
  with the check on, a pose in 8 of 10 (7 of them 0.9–4.7 m off, one at the
  true spot) and "not on my map" said in 2 (95 and 105 s); with it off, a
  pose in 9 (8 of them 1.0–5.9 m off). The trace, stand by stand, shows why:
  the duck stands inside the erased disc and sees the mapped walls beyond
  it, which fit somewhere to 3–5 cm and restart the count, while the floor
  under it is no longer free, so the belief gathers on a lookalike that
  passes the bars by a hair (4 cm, 5 cm). A map like that does not happen:
  walls seen from afar come with the floor before them. The coherent test
  (GF6, 2026-11-25: each trial's own spot erased within 2 m, walls and
  floor, 5 carries a house) fails as well: with the check on, a false pose
  in 5 of 10 (4.1–6.2 m off), 3 found once the duck walked out of the
  erased disc (216–220 s), 2 never, and "not on my map" said in none;
  with it off, a false pose in 9 of 10 (2.5–6.1 m). On the twin a view
  fits somewhere to 3–5 cm wherever the duck stands: across these stands
  the best fit anywhere has a median of 4.4 cm off the map and 3.5 cm on
  the whole map, so six stands in a row past 5 cm hardly happen. Nor does
  any bar on the verdict's own measures (its fit, the stand before, the
  stands it took, the rival's mass) part the 34 false verdicts of GF5 and
  GF6 from the 246 right ones; some false ones fit to under 1 cm. The
  check works on the real recordings and not on the twin's boxy rooms,
  and what fails in both is the same: the filter has no place for "none
  of these".
- **"None of these", tried** (2026-11-25, `MAPLOC_GRID_FILTER_NONE=1`,
  off by default). A hypothesis beside the map's places that the duck
  stands nowhere the odometry can follow on the map, scored each view as a
  belief spread anew over the floor would; a verdict's 90 % is asked of it
  too, and past `MAPLOC_GRID_FILTER_NONE_MASS` (0.5 here) the duck is off
  its map. On the 72 real cases: the whole map the same (53 right; it
  never rose past 0.28), with the map erased false poses 1 → 0 of 36 and
  "not on my map" said in 18–20 of 36, after a median 28–46 s at 0.5 m.
  On the twin (GF7, the arms paired, the defaults beside it): off the map
  as in GF6, false poses 3 → 7 of 10; on the whole map carries 24/24 both
  (70 → 71 s), falls 17 → 19 of 24, one unnoticed at 0.33 m. It fails on
  the twin because there the lookalike follows the walk: "none of these"
  falls under 0.01 within three stands, the place the belief holds fitting
  each view to 1–4 cm as the duck walks. A view from the sensor's narrow
  wedge, a metre long, in the twin's square rooms, is not enough to tell
  them apart. Left off.
- **Wider views before a verdict, tried** (2026-11-26,
  `MAPLOC_GRID_FILTER_MIN_SPAN=<deg>`, off by default). The verdict asks
  the last three stands' joined view to see that much of the circle round
  the duck. On the real recordings, where the duck never turns all round,
  it only costs: 180° gives 52 right, 5 wrong (from 53 and 7), 240° 21
  right. On the twin (GF8, paired arms, the defaults beside it) with the
  search's first look turning all four quarters (`QK_SEARCH_FULL_SCAN=1`)
  and 240°: off the map as in GF6, false poses 8 → 6 of 10 (the defaults
  gave 3 in GF7, so within the runs' spread), the wrong verdicts' views
  250–260° and still fitting to 3–4 cm; on the whole map carries 24/24
  both, 78 → 96 s median, falls 20 → 21 of 24, nothing wrong in either.
  A lookalike in the twin's square rooms fits a view three quarters round
  as well as a narrow one. Left off.
- **A cold boot with no heading** (2026-11-26, `MAPLOC_GRID_FILTER_COLD=1`,
  off by default). Switched on with no heading the gyro carried, the
  filter holds every direction (4° steps), skips the walking seconds and
  narrows to the usual ±14° (2° steps) once 0.95 of the belief lies in one
  window; a filter born cold asks 0.95 of the belief for a verdict, not
  0.9. Cost on the Mac: 60–250 ms a stand (23–25 ms with a heading), peak
  memory 114 → 318 MB at 2° steps before the coarser steps, both with
  the lab set's 2.5 cm cells. On the defaults' 5 cm cells (2026-11-28, 6
  real carries, the heading thrown away, the whole replay process): a
  stand 3.7–6.2 ms on average and 33–76 ms at worst (the first stands,
  every direction still held), against 2.8–3.8 and 4–7 ms without it;
  peak memory 76–128 MB against 18–42 MB. Not measured on the duck yet
  (the duck arrives in December or January). On the real recordings with the heading thrown away
  (`MAPLOC_DEBUG_NO_HEADING=1`, 72 carries): the older searches alone 5
  right, 3 wrong; the cold filter 20 right, 3 wrong, the same three every
  search gets wrong (at 0.9 of the belief: 22 right, 8 wrong). With the map
  erased 0.5 m round the duck (36 carries): 2 false poses about 0.6 m off,
  and "not on my map" only 6 times, after about 230 s — over the whole
  circle some direction nearly always fits within 5 cm. On the twin (GF9,
  paired arms, the duck switched on with the frozen map at the six goals
  of casa_arredata and casa_ingombra, two rounds with the headings 45°
  apart, 300 s each):

  | | the default | cold filter |
  |---|---|---|
  | right | 20/24 | 24/24 |
  | wrong | 1 (0.59 m) | 0 |
  | never | 3 | 0 |
  | median time to right (worst) | 137 s (261) | 69 s (123) |

  In casa_storta (GF11, the same test on the map the duck explored there
  in GF10, three sessions, 0 falls, 77–84% of each room's floor known):
  the default 11/12 right, 1 wrong; the cold filter 11/12 right, 1 wrong;
  median 108 → 57 s (worst 202 → 84 s). Both wrong ones are 0.32 m off
  against the bench's 0.30 m bar, not a lookalike elsewhere: there every
  pose sits 0.1–0.3 m off the truth (0.04–0.15 m in the square houses),
  as the duck's own pose did while it explored (0.11–0.13 m).

  The off-map verdict there is weak (GF12, the defaults before 2026-11-27, 2 m of
  the map erased round the place the duck is carried to, 5 carries on
  each of the two casa_storta maps): it said "not on my map" 2 times of
  10, found itself anyway 2 times, and believed a place elsewhere 6
  times, 2.1–6.3 m off. A skewed house has lookalike corners, not only a
  square one. On the whole map (no erasing) the same maps gave 17/18 and
  14/18 right; the misses are a duck left down or 0.36–0.37 m off.


  Off by default until the cost is measured on the duck's CPU and the
  off-map count without a heading is better.
- **How the search starts, lost** (GF5, 2026-11-24/25, one binary, three
  arms paired in turn, 2 houses, 4 runs an arm a house, 48 carries and 48
  falls an arm). Before walking, the search turns in place to look all
  round; `QK_SEARCH_WALK_FIRST=1` skips the turn when there is room to walk
  ahead, `QK_SEARCH_SCAN_ENOUGH_M=0.8` ends it at the first quarter with
  0.8 m of free floor (1.5 m by default):

  | | the default | walk first | shorter turn (0.8 m) |
  |---|---|---|---|
  | after a carry: right, median time | 48/48, 83 s | 45/48, 60 s | 48/48, 68 s |
  | after a fall: right, never, lying fallen | 32/48, 9, 6 | 36/48, 8, 2 | 41/48, 4, 3 |
  | wrong or unnoticed | 1 (0.31 m) | 5 (2.7–4.0 m) | 0 |

  Walking first is faster but walks into lookalikes before the filter has
  seen enough: 5 wrong, all the filter's. The shorter turn is 15 s faster
  after a carry, finds 9 more after a fall and gives nothing wrong, in
  both houses (carries 84 → 68 s and 82 → 70 s; falls 15 → 21 and 17 → 20
  of 24). It is the default since (`SCAN_ENOUGH_M` 0.8); the A/Bs above
  ran at 1.5.
- **Cost** of one update in navd on the Mac that runs the twin: 16–18 ms
  median, 87 ms at worst (126 ms in the second A/B), about one a second while lost and none while
  tracking. Not measured on the duck.
- **Walking in a chosen direction while lost** was tried on the 72 cases'
  own maps with simulated views (`scripts/reloc-lab/sim.py`): straight on,
  at random, towards a fixed compass direction, or where the live
  hypotheses predict the most different views. No difference: all decide
  in about two legs of 45 cm, and a fixed direction is the worst once it
  runs along a wall. What the real misses share is a duck standing where
  the map does not reach yet (maps a minute old).
- Bench (560) and 600-seed shields (12,600): identical (`rl_eval` does not
  run the mapper). Tests: 287 pass.

### Woken where the map has nothing: rays through walls (2026-12-02)

casa_comune's den (4.2 × 3.2 m, empty) is behind a door the duck does not
walk through, so the map never saw it. Five wakes on the frozen map (3 in
the den, 2 mapped controls), the cold filter off and on: in the den
2 wrong poses and one 16-minute search with it off, 3 wrong with it on
(7–14 m away), never "off the map"; the controls right.

- **Not lookalike rooms.** The den's ranges, traced in the scene's own
  geometry over the full circle within 3 m, agree with the place the duck
  believed in 10–22 % of the directions. The wrong places are all cluttered
  (bedroom 3's closet, the kitchen island, the sofas).
- **The judge reads endpoints only.** At the believed pose 45–73 % of the
  den's beam endpoints lie within 5 cm of some map wall; 76–84 % of its
  rays (12–20 % in the two cold-off cases) cross a map wall before
  arriving, against 10–17 % at the right poses. The windows after a wrong
  confirmation then scored 0.000 against the map.
- **The ray test** (`maploc::relocalize::rays_through_walls`) refuses any
  relocalization whose window has `MAPLOC_RAY_REFUSE` or more of its judged
  beams crossing a confident wall (two-cell grace at the endpoint). It was
  measured off in September (a right real fix refused on doubled walls):
  here, offline, at 0.35 two right real fixes were delayed about 74 s
  (their rays crossed 42–55 %); at 0.6 the 72 real carries and the twin's
  25 replayed mapped wakes are identical to off, and 2 of 3 cold-filter
  den errors are stopped.
- **Off the map.** Three places refused in one lost spell, none taken,
  set `off_map`. On the twin the first version said it in bedroom 1 after
  89 s (three lookalikes refused in 20 s before the right place came);
  hence the first refusal must be 150 s old.

| twin, casa_comune, cold filter off, ray test on | wakes | right | wrong | off the map |
|---|---|---|---|---|
| den (unmapped) | 3 | — | 0 | 3 (244–448 s) |
| mapped rooms (9 spots) | 9 | 9 (78–168 s) | 0 | 0 |

With the cold filter on one den wake still took a wrong pose (its rays
crossed 44 %). Tests: maploc 112, quack-nav 134 pass.

### A woken duck keeps the place its walk found (2026-11-30 to 2026-12-03)

Woken on a saved map, the duck walks and fits its walk to the map (the
shadow); on casa_comune that fit was right in 73 of 73 wakes (within
0.35 m), yet the windows refuted it or the search confirmed places metres
away.

- **The neutral window.** A window the map cannot judge (too few beams on
  mapped walls) reset the run of agreeing windows; on casa_comune they
  alternated confirmed / unjudgeable on a right place for 900 s.
  `MAPLOC_SEED_UNJUDGED_NEUTRAL` leaves the run as it was. Twin A/B, 36
  wakes per arm: found 25 → 31.
- **The fence.** 50 of 59 wrong relocalizations in the twin's logs sat more
  than 1 m from the spell's shadow pose, 1 of 2652 right ones. A search's
  place farther than `MAPLOC_SHADOW_FENCE_M` (1.0) plus 0.1 m per metre
  walked is refused. A/B on top of the neutral window: 31 → 34 of 36,
  0 wrong in both; the 78 refused places were all wrong (1.1–12.4 m off).
- **With the ray test.** The fence first took a den place before its rays
  were counted and one unmapped wake lost its "off the map"; the ray test
  now runs first. Offline the den cases are identical to the ray test
  alone, three mapped wakes gain, and the 72 real carries are unchanged.
- **Not kept:** making the fence's place the seed again when it refuses
  (34 of 36 in both arms, plus one 0.9 m error) and a lower overlap for the
  shadow's fit (no gain on replays). Nor, for the cold filter in the
  unmapped den, a stricter ray bar for a place proposed again: the filter
  then took another lookalike, one with 0 of 423 rays crossing a wall.

| twin, both on vs both off (one binary) | off | on |
|---|---|---|
| find-yourself, 24 trials (carry, fall, fall + carry) | 18 right, 1 wrong | 19 right, 0 wrong, 1 carry unnoticed |
| wakes on saved maps, 9 | 7 found, 0 wrong | 7 found, 0 wrong |
| journeys, 48 | 48 arrived, 1 fall | 48 arrived, 2 falls |

The fence fired in one wake only, 67 times, every place 6–7 m from the
truth while the shadow stood 0.05 m from it; that wake still gave up, in
both arms. The fence and the ray test never fired in the find-yourself
trials and the journeys, so their differences are the twin's noise. Tests:
maploc 112, quack-nav 134 pass.

### Pollen's real recordings, whole sessions again (2026-12-04)

`main` (af20009), salone_jj s2 and s3 replayed whole through `truth_export`
with Pollen's pick-up events and `MIN_WINDOW_BEAMS=25`, scored by Pollen's
`mtruth` against their camera's ground truth; right = within 15 cm.

| whole sessions, s2 + s3 | quack-nav `main` | Pollen's maploc 0.21.1 |
|---|---|---|
| real carries found | 1/10 (s2 1/5, s3 0/5), 0 wrong | 5/10 (s2 2/5, s3 3/5), 0 wrong |
| stops, median error, s2 / s3 | 3.6 / 8.3 cm | 2.8 / 5.5 cm |
| map walls within 5 cm (precision), s2 / s3 | 0.61 / 0.48 | 0.80 / 0.71 |

On the plain defaults (no `MIN_WINDOW_BEAMS`) the carries are the same,
1/10, and the stops 3.5 / 8.4 cm. The replays of 17 and 19 November gave
0–1 of 10 too: not a regression, the gap never closed. The 72 kidnaps
above (57 against 50) and these whole sessions disagree for two reasons:

- **No search without a job.** After a carry it believes, our mapper
  searches only while a quack-navd job drives the body
  (`Mapper::set_engaged`). That is by design: the duck does not wander on
  its own, and the host's homecoming walks it while it searches. Pollen's
  sessions are driven by a person with the pad, with no job: after the
  first carry no search ever runs, and every later carry counts as already
  lost. The kidnap cases mark the duck engaged, so there it searches.
- **A short carry is only doubted.** A pick-up is believed after 2 s held
  (`MAPLOC_PICKED_UP_HELD_S`; Pollen believes one after 1 s). In s3 at
  309 s the duck is held 1.5 s and carried 1.25 m: doubted, not believed.
  The windows after it disagree with the map by 0.37 and 0.23 m on average
  and are still inked into it: the map is drawn 1.1 m off there.

Offline, the two changed alone and together (a search after a believed
carry with no job; a pick-up believed after 1 s held):

| | real carries found, s2 + s3 | stops s3, median |
|---|---|---|
| `main` | 1/10 (1 + 0), 0 wrong | 8.3 cm |
| the search with no job, alone | 1/10 (1 + 0), 2 wrong places in s3 | 28.5 cm |
| a pick-up after 1 s, alone | 1/10 (1 + 0), 0 wrong | 8.3 cm |
| both | 4/10 (1 + 3), 0 wrong | 8.0 cm |
| Pollen's maploc 0.21.1 | 5/10 (2 + 3), 0 wrong | 5.5 cm |

Two sessions only: a diagnosis, not a tuning. Both are on by default
since 2026-12-04 (`MAPLOC_UNTRUSTED_WALK_SEARCH=2`,
`MAPLOC_PICKED_UP_HELD_S=1.0`), after a twin A/B that lost nothing
(daemon 0.17.6 + set v8, BAM + backlash, the pick-up detector on, viewer
on, two twins at a time, `main` af20009 against the same binary with both
on):

| | off (`main`) | on |
|---|---|---|
| finding itself after a carry, a fall or both, 24 trials | 19 right, 0 wrong, 1 carry unnoticed (1.9 m off) | 20 right, 0 wrong |
| journeys, 48 (casa_ingombra, casa_arredata) | 48/48, 1 fall | 48/48, 0 falls |
| wakes from home on a saved map, 19 (casa_comune, casa_ingombra) | 17 found, 0 wrong, 2 stood down | 17 found, 0 wrong, 2 stood down (one saying off its map, mapped there) |

On the twin the search already ran with the findme bench's job, so the
gain is not there to see; the two stand-downs per arm are `main`'s own
(about one casa_comune wake in six from home, both arms). One visible
change: an untrusted duck with no job now sweeps its head where it
stands while it searches; its legs stay still.

### Navigation gives way: the trials and the A/B against main (2026-12-05/07)

Branch `suspend` (2c2f4e3) on the MuJoCo twin, robotd 0.17.6, BAM +
backlash, velstand. First the interruptions themselves, in casa_arredata:
journeys on the frozen saved map interrupted 12 s in, then explorations from
nothing (240 s each) interrupted at 45 s and 130 s. The interruptions were a
pad with no name driving robotd directly (about a metre and a turn), a sit or
a kick asked of robotd directly, and a sit asked through `nav.act`.

- **Journeys, 6:** 6 arrived; 4 yields, each when expected, none false
  (`legs` for the pad, `skill` for robotd's sit and kick; `nav.act` suspends
  by itself). Pose error 5 s after the let-go 2 to 16 cm, at the end 7 to
  12 cm; the uninterrupted journey ended 35 cm off.
- **Explorations, two runs:** every one ran its 240 s to the end, no falls,
  the holders exactly those expected; pose error after the let-go 1 to 20 cm;
  floor mapped 7.1 to 12.9 m² against 8.0 m² for the uninterrupted one. The
  first run found a flaw: resumed mid-step, the explorer stayed seated for
  33 s, its turns turning 0° and its panoramas refused. Now every hold's end
  owes the body a rise, paid at the next leg; in the second run all 4 sits
  stood up within about 1 s.

Then the A/B with no interruption at all, against `main` (f47671d): two
twins at a time, the slots swapping arms per house, the same benches as
before.

| | `main` | `suspend` |
|---|---|---|
| finding itself after a carry, a fall or both, 24 trials | 19 right, 0 wrong, 1 never, 4 ended down | 20 right, 0 wrong, 1 never, 3 ended down |
| journeys, 48 (casa_ingombra, casa_arredata) | 47/48, 2 falls | 48/48, 0 falls |
| wakes from home on a saved map, 20 (casa_comune, casa_ingombra) | 10 found, 0 wrong | 9 found, 1 wrong (10.2 m) |

No log of either arm has a yield or a warning about another client: nothing
foreign on the twin, nothing taken for it. The wrong wake is not the
branch's. It is casa_comune, confirmed after 591 s 10.2 m from the truth;
the branch's only change to maploc acts after a sit quack-navd asked for
itself, and there was none. The same wake, same saved map and same start,
went wrong the same way once before on a binary without the branch (10.25 m
after 561 s). It is a false relocalization `main` already has, rare: 2 of
the 1146 twin wakes recorded so far ended over 1 m off in casa_comune, both
this one. It stays open.

### The duck's own search gives way: the trials and the A/B against main (2026-12-08)

Branch `suspend-search` (24a2708) on the MuJoCo twin, robotd 0.17.6, BAM +
backlash, velstand. First the interruptions: wakes from home in casa_comune
on a saved map, the homecoming's search interrupted 20 s in. The
interruptions were none, a pad with no name driving robotd directly, a sit
or a kick asked of robotd directly, a hold through `nav.suspend`, a sit
through `nav.act`, and a move by hand (`robot.move`) inside a hold. Two
rounds of each, the slots swapping arms, against the same code without the
branch (`main` 9a93caf).

| | `main` | `suspend-search` |
|---|---|---|
| wakes found, 14 | 9 | 11 |
| wrong, falls | 0, 0 | 0, 0 |
| a move by hand inside a hold, 2 | 2 never found (the move stopped the search; 1200 s) | 2 found, 80 and 300 s |
| a sit through `nav.act`, 2 | 2 stood down (steps refused while seated) | 2 rose within about 1 s and searched on |
| a hold through `nav.suspend`, 2 | refused (no job); 1 found, 1 stood down | 2 held, found in 140 and 115 s |

On the branch every interruption was held by the holder expected (`legs`
for the pad, `skill` for robotd's sit and kick, `trial` for the hold and the
hand, `nav.act` for the sit) and the state went searching → suspended →
searching; no false yield. The three wakes on the branch that stood down
(none r2, the two `nav.act` sits after they rose) ran their full time with
nothing held; all three carry casa_comune's known signature, a relocalization
candidate dropped as unjudgeable, which `main` shows on wakes of its own.

Two flaws were found and fixed on the way: woken seated, the body's own
`sit` label was first taken for another client's skill when the search
began (now a label already there before anything of ours runs is the
body's); and the search first waited out a hold with the shared robot
locked, so the state never said `suspended` and a move by hand would have
waited (now the search's legs come back at once and it waits unlocked).

Then the A/B with no interruption at all, against `main` (9a93caf): two
twins at a time, the slots swapping arms per house, the same benches as
before.

| | `main` | `suspend-search` |
|---|---|---|
| finding itself after a carry, a fall or both, 24 trials | 18 right, 0 wrong, 2 never, 4 ended down | 20 right, 0 wrong, 0 never, 4 ended down |
| journeys, 48 (casa_ingombra, casa_arredata) | 48/48, 1 fall | 48/48, 4 falls, none ended down |
| wakes from home on a saved map, 20 (casa_comune, casa_ingombra) | 8 found, 0 wrong, 2 stood down | 7 found, 0 wrong, 3 stood down |

No log of either arm has a yield, a suspension or a warning about another
client. Every stand-down, in both arms, is casa_comune's and ran its full
search (977 to 982 s) with nothing held; casa_ingombra found itself 4 of 4
in both. The falls are casa_ingombra's journeys (bedroom twice, kitchen
twice), each got up and arrived; the journey path is unchanged when nothing
holds the duck, and the previous A/B on the same house had them the other
way round (`main` 2, `suspend` 0). Neither the stand-downs nor the falls
are read as the branch's; casa_comune's stand-downs stay open.

### The head is yielded too: the trials and the A/B against main (2026-12-09)

Branch `head-watch` (ffcdc49) on the MuJoCo twin, robotd 0.17.6, BAM +
backlash, velstand. First the trials: a journey in casa_arredata, three
rounds with nobody else at the head and three with another client steering
the head (pitch and yaw) for 25 s from 3 s in, against `main` (085cc21) in
the other slot.

| | `main` | `head-watch` |
|---|---|---|
| nobody steering, 3 | 3 arrived | 3 arrived, 0 holds |
| the head steered for 25 s, 3 | 3 arrived; each look at the floor taken back at once by the other client | 3 arrived; held under `head` before a step in 2 (24.7 and 21.1 s), the look made right after the steering ended; in the third no step wanted a look while steered |
| journey time with the steering, s | 111, 100, 69 | 141, 120, 72 |

The longer journeys are the holds: the job waits for the head instead of
stepping blind. robotd's own idle look-around, which moves all four head
axes after 2 s with no command, was never taken for another client.

Then the A/B with nobody at the head, against `main` (085cc21): two twins at
a time, the slots swapping arms per house, the same benches as before.

| | `main` | `head-watch` |
|---|---|---|
| finding itself after a carry, a fall or both, 24 trials | 18 right, 0 wrong, 1 never, 5 ended down | 21 right, 0 wrong, 1 never, 2 ended down |
| journeys, 48 (casa_ingombra, casa_arredata) | 48/48, 2 falls | 48/48, 1 fall |
| wakes from home on a saved map, 20 (casa_comune, casa_ingombra) | 9 found, 0 wrong, 1 stood down | 7 found, 0 wrong, 3 stood down |

No log of either arm has a hold, a yield or a warning about the head. Every
stand-down is casa_comune's; casa_ingombra found itself 4 of 4 in both. Two
on the branch ran the full search (976 and 972 s), as `main`'s one did (982
s); the third ended at 631 s on the off-map signal ("the duck stands where
the map has nothing") with the pose 3 cm from the truth, a false off-map
seen before in the `suspend-search` A/B. The homecoming's search does not
look at the floor through the job and the branch does not touch it, so the
stand-downs are not read as the branch's; casa_comune's stand-downs stay
open (the previous A/B had 8 against 7).

Known limit: robotd publishes the head pose without its sender and keeps a
client's last pose after it stops sending. A pose another client set once
and then left is taken back by the next look at the floor, as robotd's own
look-around would take it.

### A map drawn in part: casa_comune's stand-downs (2026-12-09)

About one wake in four from home in casa_comune stood down (22 of 84 over
seven A/Bs), always after the duck had left the hallway. The saved map
those wakes use is casa_comune after one session: 35 % of the house, the
hallway 47 %, five rooms not at all.

First a new map. Two fresh explorations of casa_comune, 4 × 30 min each,
no falls: 50 % and 49 % of the house, the hallway 98 % and 99 %; den,
bedroom3 and bath2 stayed under a third in both. On the 50 % map, `main`
(8b00415) as it was found itself 16 of 16 from home, 3 to 15 cm off, in
115–210 s. The stand-downs were the thin map's.

Users' maps will be thin too, so then the cause, read in the log of 16
wakes on the 35 % map with a line for every window's verdict on the seed.
The walk's own map is fitted to the saved one every 30 s; its fit was
right within a minute (score 0.013–0.034) and was then lost three ways:

- fewer than half of its walls landed where the saved map has an opinion
  (0.45 falling to 0.32 as the duck saw walls the map lacks), and the
  answer was refused;
- the search's basins dropped the right place: re-scored later it still
  scored 0.02, but the answers named the hallway's mirror (turned 180°,
  0.05), which once seeded a pose 6.5 m off;
- a seed that was right was never judged: the duck had walked into a room
  the map lacks, and every window there was unjudgeable.

The change (`comune-standdown` 36a401e, defaults): the walk remembers up to
eight places it fitted and re-scores them on every ask beside the search's
basins, a basin near one giving way to it when it scores worse; 60 judged
wall cells pass as well as half of them; the wide rule (four answers at
margin 0.8) does not seed while a remembered place elsewhere stands; and
the walk's seed is believed unless the window's rays cross the map's walls
there.

Offline, the recorded wakes replayed on the 35 % map:

| | `main` | `comune-standdown` |
|---|---|---|
| casa_comune, 116 wakes: right / wrong / never | 73 / 0 / 43 | 97 / 0 / 19 |
| median time of the ones both found, 73 | 103 s | 90 s (51 faster, 3 slower) |
| casa_ingombra, 50 wakes: right / wrong | 32 / 0 | 34 / 0 |
| Pollen's real carries, KID k2 and k3 | 23 right 6 wrong; 31 right 1 wrong | the same |

Then the A/B on the MuJoCo twin against `main` (8b00415), BAM + backlash,
velstand, two twins at a time, the slots swapping arms per house:

| | `main` | `comune-standdown` |
|---|---|---|
| casa_comune wakes on the 35 % map, 8 | 5 found, 3 stood down (366–982 s) | 8 found, 1–7 cm off, 75–180 s |
| casa_ingombra wakes, 4 | 4 found | 4 found |
| finding itself after a carry, a fall or both, 24 | 17 right, 1 wrong, 4 ended down, 2 falls unnoticed | 19 right, 0 wrong, 4 ended down, 1 never |
| journeys, 48 (casa_ingombra, casa_arredata) | 48/48, 2 falls | 48/48, 4 falls |

Every fall in the journeys was casa_ingombra's, at its usual spots, and got
up; the walk's search runs only on a lost duck and never ran in them.

### The walk's answer against the saved map: false relocalizations (2026-12-11)

Wakes on six saved maps of casa_comune drawn in part (two explorations a
run, three runs; 22–25 % of the house each, kitchen, living, pantry and den
almost blank) sometimes confirmed a wrong place: a home wake turned 90° slid
3 m along the hallway, another took a look-alike corner for the kitchen,
8 m off. Both fits scored well, because the score is judged only where both
maps have an opinion, and on a map this thin that is little.

What tells them apart is what each map says where the other is sure: the
walk's walls on the saved map's floor, and the saved walls on the walk's
floor, each counted only at least 0.15 m from any wall of the other map.
Over every ask of the recorded wakes the larger of the two shares was
0.01 at the median for right fits and 0.38 for wrong ones.

The change (`shadow-contra` c31966a, default): an answer of the walk counts
for the tight rule (two answers at margin 0.5) only with that share at most
0.35, and for the wide rule (four at margin 0.8, the one slides pass) at
most 0.2. `MAPLOC_SHADOW_MAX_CONTRA=0` turns it off.

Offline, every recorded wake replayed on the six maps:

| | `main` | `shadow-contra` |
|---|---|---|
| five sound maps: right / wrong | 637 / 11 | 637 / 4 |
| the map drawn with 0.55 m of drift: right / wrong | 73 / 5 | 60 / 5 |
| wrong within the first 240 s | 7 | 1 |

The four left on the sound maps: a true look-alike (9 m, nothing
contradicts it), answers late in the wake, after the live run would have
wiped its map, and borderline ones at 0.52–0.58 m from the map's own skew.

Then the MuJoCo twin against `main` (4734bea), BAM + backlash, velstand,
two twins at a time, the slots swapping arms every pair. First 12 wakes in
casa_comune on those maps, the homecoming's map adoption on, 900 s each:

| | `main` | `shadow-contra` |
|---|---|---|
| right | 2 | 4 |
| wrong from the walk | 3 (8.8, 2.8, 0.44 m) | 1 (0.40 m, the same wake) |
| wrong from the homecoming's adoption | 0 | 1 (3.2 m, the drifted map) |
| never | 7 | 6 |

The adoption is untouched by the change; it ran there because the walk had
not confirmed by 240 s, and `main` on that wake found nothing. Then the
usual bench:

| | `main` | `shadow-contra` |
|---|---|---|
| finding itself after a carry, a fall or both, 24 | 20 right, 0 wrong, 3 ended down, 1 never | 21 right, 0 wrong, 3 ended down |
| wakes, 12 (casa_comune 8, casa_ingombra 4) | 12 found, 0–17 cm off | 12 found, 1–17 cm off |
| journeys, 48 (casa_ingombra, casa_arredata) | 48/48, 2 falls | 48/48, 1 fall |

Two casa_ingombra wakes took longer with the check (346 and 250 s against
130 and 100 s); the rest were even.

## Known limits

- **On Pollen's real recordings we find ourselves after 1 carry of 10,
  Pollen after 5** (remeasured 2026-12-04, salone_jj s2 and s3 replayed
  whole, `main` af20009, scored by Pollen's `mtruth`): none wrong on either
  side; stops 3.6 / 8.3 cm median against Pollen's 2.8 / 5.5; map walls
  within 5 cm 0.61 / 0.48 against 0.80 / 0.71. The 72 kidnaps cut out of
  the same sessions (57 found against 50, above) mark the duck engaged and
  start from a map already drawn: they measure the search, not a whole
  session. Two causes found on 2026-12-04 (above): with no quack-navd job
  driving the body, as in Pollen's pad-driven sessions, no search runs
  after a believed carry; and a carry held under 2 s is only doubted, so
  the windows after it are inked into the map 1.1 m off. Both changed
  together found 4 of 10 offline, on two sessions, and are the default
  since 2026-12-04 (above); still one carry behind Pollen. First seen 2026-11-15 (0 of 10, put down then to
  our map: walls doubled about 25 cm apart); the replays of 17 and 19
  November gave 0–1 of 10. The twin does not show it.

- **The sensor cannot see the floor nearer than 0.4–0.6 m** (2026-10-27):
  its nearest row lands 0.60 m out at −3°, 0.52 at −6°, 0.42 at the
  twin's standing −11°, in a stand or walking alike, so a hole narrower
  than that gap right ahead is seen by nothing until the head looks down
  (`look_first`, above). The look is made only before a step onto cells
  the map does not hold as floor, or the first after a turn in place of
  0.5 rad: a hole walked into on a gentle curve, or where the map wrongly
  says floor with no turn before it (a pose 0.3 m off beside a
  stairwell), is still not looked at — the books' drops and the passage
  law hold that case, as before.
- **A drop is booked where the floor was expected, not at the rim**
  (2026-10-26, measured 2026-10-27). The sensor bounds a hole's edge
  between the last floor a column saw (`edge_min_m`) and where it
  expected the next (`range_m`), and the books take the latter: one row
  of the sensor inside the hole, 10–17 cm by pitch (`examples/drop_edge`).
  Harmless as it stands — the route's 0.20 m off the booked drops absorbs
  it — and booking the middle of the span instead took no fall away and
  let the body nearer the rims; left as it is.
- **A rim booked where the pose had it.** About 1 in 50 drops lands 20–35 cm
  off the true rim (the pose's error when it was seen). In the open that
  costs nothing; in a passage beside a hole it narrows the passage for the
  planner, and house2's goal beyond the stairwell (g4) was missed in all
  three rounds — by `main`'s build too, on the same book. A passage the duck
  has walked stays open (the lanes), but not one it has only looked at.
  Counted again on 2026-10-18, the four explorations of the band's
  confirmation run: one book (main, the apartment) has 6 rim points 13–28
  cm into the passage east of the stairwell, the other three none beyond
  16 cm, and every journey arrived. Not fixed: moving a booked rim on later
  sightings would let the same pose error take a true hole off the books.
- **Fixed after the release (2026-09-25): a resumed session could break
  the map.** casa_arredata's second session took its walls from 3.8 to 17
  cm off the truth. The cause was not the pose it came home with but a
  bug in maploc: when a boot finds the duck elsewhere, the saved map's last
  (empty) submap is re-anchored there, and the odometry edge into it was
  left saying where it had been — 3.7 m away in a replayed case — until
  the first loop closure let the optimizer satisfy it and the pose jumped
  1.7 m. Replayed, eleven recorded sessions of the three houses: wall
  error 6.9 -> 4.6 cm on average, the worst trajectory error 1.95 -> 0.16 m;
  mapped again on the twin with the fix, casa_arredata's four sessions
  improved the map one after the other (3.5 cm of wall error, rigidly
  fitted) and every journey that started arrived, the bathroom included.
  The tables above are the release's, measured before the fix.
- **Coming home in a regular house can take long, or fail.** The valley test
  refuses a pose a long plain wall cannot pin down: no wrong pose was
  believed, but in casa_arredata (a generated, very regular house, its
  bathroom half mapped) two boots of seventeen stood down after 16 minutes.
  Since 2026-09-29 the shadow map gives the windows a seed: 23 of 24
  wakes on the twin's bench confirmed right, none wrong, medians 87–123 s
  against 126–192 s before. The apartment's duck woken east of the
  stairwell, once slow (the windows refuted a right seed for minutes),
  measured again on 2026-10-18 (velstand, the map of the band's
  confirmation run, four spots by three headings): 12 of 12 right, none
  wrong, median 108 s, 78–144 s but one: 289 s in the office facing
  north, boxed in five times before a window refuted a first fit.
- **Some loop closures measure the heading wrong** — a few degrees, and
  the live pose drifts with it: phantom holes north of casa_arredata's
  stairwell (x13) came from a pose 35 cm off after a closure 5° wrong, and
  maploc's covariance did not flag it (σ 0.08 m at 0.35 m off). Why is
  still unknown — nothing a closure carries tells a wrong one — but since
  2026-10-01 a closure turns the heading by 4° at most (was 26°): on the
  twin the heading's median error went from 0.97–1.26° to 0.63–0.92°,
  map and journeys unchanged. In the journeys of the band's confirmation
  run (2026-10-18, both arms, both houses) the heading's error is 0.9–1.8°
  (median), 3.3–4.5° (95th percentile).
- **Slower than `main`.** A journey's median is 106–111 s against `main`'s
  66–101 s; on open floor (casa_libera) 1.7 times as long. It is the price of
  walking the planned route (the string pulled 0.6 m at most, none beside a
  drop) — and `main` arrived in 63 % of the journeys against 90 %, and fell
  twice in casa_arredata the day before.
- **"How far along" errs low**: 7–22 points under the truth after a
  session, and high in a new map's first minutes, when the walls it knows are
  one room's. At the end of the band's confirmation run (2026-10-18) the
  houses declared themselves 78–92 % done; what is left unknown is mostly
  under furniture, and the band covers only 0.7–0.8 m² of it, so counting
  the band would add about two points: left as it is.
- **Exploring lingers in corridors** (half of each session in house2), going
  back over known floor to close loops.
- **The journeys' A/Bs counted only the falls that ended a journey down.**
  Until 2026-11-04 `twin_ab.py` saw a fall only with the trunk still under
  7 cm, or the journey's own word, at the journey's end; a duck that fell and
  got up counted as none. Recounted from quack-navd's logs, AB18 to AB28 (12
  A/Bs, 1152 journeys, all arrived) hold 10 falls where this page reports none: AB18
  1, AB21 1, AB23 1, AB24 5, AB27 1, AB28 1; branch 6, frozen `main` 4; all in
  casa_ingombra, none in casa_arredata. Arrivals and times stand. `twin_ab.py`
  now reports `falls` beside `ended down`. The log misses a little: robotd's
  own fall message is 32 against quack-navd's 30 on the same logs.
- **On a frozen map the tracking's correction had a bar made for ink.** A match
  was refused above 2 cm of residual after it, so right-way corrections were
  thrown away and the pose walked off, up to 0.54 m with tracking still true.
  Since 2026-11-06 a frozen map takes 6 cm once the body has walked 10 cm from
  the last correction (`MAPLOC_FROZEN_RESIDUAL_BAR`); at rest, and on a map
  still being inked, 2 cm stands. Twin A/B against the parent, no backlash, same
  map per house, 12 rounds: error over 0.2 m 4.2 % to 0.0 % of the time and
  worst 0.42 to 0.16 m in casa_ingombra, 1.0 % to 0.0 % and 0.22 to 0.18 m in
  casa_arredata. Arrivals and falls did not move: 46/48 with 1 fall each, 24/24
  with none. Replay of those 24 recordings, 2 cm against 6 cm: 9.6 % to 7.0 %,
  better in 16 sessions, worse in 5, level in 3. Replay reads higher than the
  live runs. The same A/B on BAM + backlash, on maps drawn without backlash:
  arrivals 28/48 to 42/48 and 21/24 to 24/24, falls 5 to 2 and 1 to 0, error
  over 0.2 m 48 % to 22 % and 39 % to 30 %. Its cost, seen once: after a fall
  the new arm relocalized 2.8 m off, turned by about 180°, and tracked that
  for 7 minutes to the round's end, 2 journeys lost. Relocalizing does not go
  through this bar, but replaying from that moment the 2 cm bar declares lost
  after 370 s and the 6 cm bar not in the 431 s left. Hence two changes. A
  journey that lost its pose to a fall now looks round for it, turning and,
  after a full circle, taking a short leg, instead of waiting. And after a fall
  maploc believes a search only within 1 m and 0.6 rad of the pose it carried,
  falling back on the nearest basin the search found there. A sit lifts that
  rule: a duck sat down and put back may be anywhere. Replayed on 21 recorded
  falls: 13 relocalized, all true, 0 false, median 50 s. Without the rule, on 18 of them:
  5 relocalized, 2 of them false. On the twin, BAM + backlash, against
  6e15068: arrivals 44/48 to 47/48 and 19/24 to 24/24, falls 1 to 2 and 2 to
  0, worst pose error 5.91 m to 0.39 m and 0.43 m to 0.38 m. Both of the new
  arm's falls relocalized true, in 16 s and 75 s. Without backlash both arms
  were 48/48 and 24/24 with no falls. The limit: a duck carried off after a fall
  without being sat down stays lost until a sit or a restart. Odometry cannot
  tell that carry from the stand's own sway, which fired 3 false lifts in 21
  falls. Exploration from nothing against main (5f3870b), two runs per
  arm, BAM + backlash and without: rooms' known floor level within a few
  points. It found the same flaw in exploring: a tumble the frames never show
  as seated left the explorer standing on one view for 3 minutes, then the
  session failed, in both arms. Now an explorer on its feet without a pose
  looks round and walks, as a journey does; on BAM it lost its pose to drift
  4 times and found it again in 30 to 70 s each. Left from those runs, in
  both arms: a fall or a loss near a session's end throws the whole session's
  map away (3 of 16 house runs), since a lost duck did not save. Nothing
  inks while lost, so the map is whole and only the pose is a guess: a lost
  duck now saves the map with the last pose it knew on its feet, and refuses
  only when it knew none since the map was loaded. A third run of both arms
  against main: it fired once, after a fall 21 s from the last known pose; that
  session counted, and the next one woke 0.00 m off and finished the house.
  Falls over the three runs: main 3, branch 4 in 12 house runs each, none
  during the new search or save (steps, turns, a step back). Left: in casa_ingombra's frozen-map A/B without backlash both failed journeys
  are a fall the duck could not relocalize from in time; the new arm's fall was
  into a hole, with the pose 4 cm off; its cause was not found.
- **Twin only.** None of this has run on a physical duck yet; the gait, the
  depth sensor and the floor are MuJoCo's. With an assistant that also runs
  a house's automation (Arkimede), "explore the house" went to the house's
  lights until the duck was named in the sentence.
