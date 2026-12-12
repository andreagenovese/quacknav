# Le manopole

Ogni variabile d'ambiente che il codice legge, generata dal codice da
`scripts/knobs.py` (il CI controlla che sia aggiornata — non modificarla a
mano). Le `QK_*` sono di quack-nav, le `MAPLOC_*` di maploc; le altre dei
banchi (`maploc/examples`, `quack-nav/examples`) e degli script del
gemello. Le manopole che si chiamavano `QUACKSAT_*` sono `QK_*` dal
2026-09-30. La descrizione è il commento del codice (in inglese).

Sull'anatra stanno in `/var/lib/quack-nav/knobs.env`, letto dall'unit
(`EnvironmentFile=-`) a ogni avvio. Un client le modifica senza una shell:
`nav.knobs` sul socket nav elenca quelle di quack-navd (leggibili da una
macchina, `quack-nav/src/knobs.json`, generato con questa pagina) e scrive il
file, `nav.restart` le applica — la pagina di quack-control ha un editor per
entrambe. Ogni manopola richiede quel riavvio: l'ambiente si legge all'avvio
del processo.

| Variabile | Letta come | Dove | Cosa dice il codice |
|---|---|---|---|
| `QK_ALIGN_KICK` | 1 accesa, 0 spenta, altrimenti quella del modo | `quack-nav/src/explore/mode.rs` |  |
| `QK_ANCHOR_DROP_M` | numero (default 1.0) | `quack-nav/src/explore/mod.rs` | Not beside a drop: a revisit there turns the duck round in the mouth of the passage it is entering. |
| `QK_AUTONOMY` | one of refuse, ignore, else the default | `quack-nav/src/autonomy.rs` | So this daemon names itself (`hello {client: "quack-navd"}`, see `quack_duck::lane::set_client`), watches the switch and the driver on the state stream, and before a tool that moves the duck does what `QK_AUTONOMY` says: |
| `QK_AUTONOMY_RESUME_S` | numero (default 30.0) | `quack-nav/src/autonomy.rs` | `pause` (default): switch the duck on its own off (`robot.autonomous {active: false}`, which stops it where it stands), run the job, and switch it back on once nothing of ours has moved the duck for `QK_AUTONOMY_RESUME_S… |
| `QK_BACK_NO_STEP_M` | numero (default 0.30) | `quack-nav/src/explore/gait.rs` | No blind step back at all with a booked drop this close to the body, whatever its bearing, on the trail or not (`QK_BACK_NO_STEP_M`). |
| `QK_BACK_REORIENT` | accesa salvo 0 | `quack-nav/src/explore/gait.rs` | `QK_BACK_REORIENT=0`: after the step back, head for the most open floor and walk a leg there, as before. |
| `QK_BACK_S` | numero (default 1.5) | `quack-nav/src/explore/gait.rs` | The step back: this gait needs about a second to start moving at all, so a shorter one moves nothing (measured); and no more often than this. |
| `QK_BACK_STEP_S` | numero (default 0.6) | `quack-nav/src/explore/stick.rs` | `QK_BACK_STEP_S`: [`BACK_STEP_S`] for an experiment. |
| `QK_BAND` | accesa salvo 0 | `quack-nav/src/map.rs` | `QK_BAND=0`: the band (`MapFrame::band`) is not read as walls. |
| `QK_BLIND_CONE_LANE` | accesa salvo 0 | `quack-nav/src/explore/guarded.rs` | The cone widens at short range to the lane's own angle — at 0.25 m a 12 cm lane is 26°, and a cube 0.25 m ahead at 18° inside the lane was outside the 15° cone, walked over and dragged 1.9 m (sideA016r, 2026-09-22). |
| `QK_CLIFF_MARGIN_M` | numero (default 0.25) | `quack-nav/src/tools.rs` | Stop this far short of a drop's edge — farther than a wall's margin, because an edge is not a bump. |
| `QK_CLOSE_LOOK` | 1 accesa, 0 spenta, altrimenti il default del chiamante | `quack-nav/src/explore/close_look.rs` | `QK_CLOSE_LOOK=0`: no close looks. |
| `QK_COST_HUG` | numero (default 30) | `quack-nav/src/frontier.rs` | `QK_COST_HUG=0` restores the flat price. |
| `QK_CURVE_RAD` | numero (default 1.0) | `quack-nav/src/explore/gait.rs` |  |
| `QK_DROP_INFLATE` | numero (default 0.05) | `quack-nav/src/frontier.rs` | `QK_DROP_INFLATE` to measure. |
| `QK_DROP_PLAN_RADIUS_M` | numero (default 0.12 (guarded: 0.20)) | `quack-nav/src/explore/mode.rs` |  |
| `QK_DROP_REACH_M` | numero (default 0.30) | `quack-nav/src/explore/books.rs` | `QK_DROP_REACH_M=0` goes back to points. |
| `QK_EDGE_DISCRIMINATE` | accesa salvo 0 | `quack-nav/src/explore/books.rs` | `QK_EDGE_DISCRIMINATE=0`: every sensed drop goes on the books as a hole, as before. |
| `QK_FORGET_FREE` | accesa salvo 0 | `quack-nav/src/explore/stick.rs` | What the body booked on a journey leaves the books when the sensor sees the floor where it stood (see `forget_seen_free`); `QK_FORGET_FREE=0` keeps it, for measuring. |
| `QK_GAIT_LEDGER` | accesa salvo 0 | `quack-nav/src/ledger.rs` | `QK_GAIT_LEDGER=0`: the walk's numbers stay the coded priors — nothing learned from the duck's own legs, nothing written beside the map. |
| `QK_GAP_LANE_HALF_M` | numero (default 0.115) | `quack-nav/src/explore/mod.rs` |  |
| `QK_GAP_MAX_M` | numero (default 0.6) | `quack-nav/src/explore/mod.rs` |  |
| `QK_GO_TO_LOST` | accesa salvo 0 | `quack-nav/src/tools.rs` | `QK_GO_TO_LOST=0`: a `go_to` on a lost (not untrusted) duck is refused, as before 2026-11-09; by default it finds the pose first. |
| `QK_GUARD_ARC_FULL` | accesa solo con 1 | `quack-duck/src/body.rs` | Turning costs little forward speed: 0.110 m/s at vyaw 0.7 against 0.121 straight, measured on the human drive (2026-09-07). |
| `QK_INFLATE_M` | numero (default 0.12) | `quack-nav/src/frontier.rs` | The inflation the planner runs with: 0.12, a little over the body's half-width, 0.10 (`QK_INFLATE_M`). |
| `QK_LANE_HALF_M` | numero (default 0.16) | `quack-nav/src/explore/mod.rs` |  |
| `QK_LANE_YIELD_M` | numero (default 0.20) | `quack-nav/src/frontier.rs` | `QK_LANE_YIELD_M`: [`LANE_YIELDS_TO_DROP_M`] for an experiment. |
| `QK_LOOK_DOWN` | 1 accesa, 0 spenta, altrimenti il default del chiamante | `quack-nav/src/explore/guarded.rs` | The look at the floor ahead before a step onto cells the map does not hold as floor (`look_first`): off with `QK_LOOK_DOWN=0`. |
| `QK_MOVER_AHEAD_M` | numero (default 0.6) | `quack-nav/src/explore/stick.rs` | `QK_MOVER_AHEAD_M`: [`MOVER_AHEAD_M`] for an experiment; 0, off. |
| `QK_NO_GUARDS` | 1 accesa, 0 spenta, altrimenti il default del chiamante | `quack-nav/src/explore/journey.rs` | `QK_NO_GUARDS`: every leg, kick and pulse goes through `robot.move`, blind, and the route check is off — the planner alone (the frozen map, the books, the margins) brings the duck home. |
| `QK_ORACLE_AS_MAPPED` | accesa solo con 1 | `quack-nav/src/oracle.rs` | `QK_ORACLE_AS_MAPPED=1`: the truth drawn as a mapper draws a house — the holes unknown (no floor ever seen there) instead of wall, and the inside of each box of the truth's `boxes` unknown past a 5 cm band (nothing sees … |
| `QK_ORACLE_BOOK` | un valore | `quack-nav/src/oracle.rs` | `QK_ORACLE_BOOK=<truth.json>`: the true holes' rims on the books at start, every 10 cm (what a ground book holds for a mapped house), for the journeys on the oracle's map (`scripts/rl/twin_ab.py`). |
| `QK_ORACLE_HOLES` | un valore | `quack-nav/src/oracle.rs` | `QK_ORACLE_HOLES=<truth.json>`: its `holes` (`[x0, x1, y0, y1]`, metres) drawn into that map as wall — the planner keeps off them. |
| `QK_ORACLE_POSE` | un valore | `quack-nav/src/oracle.rs` | `QK_ORACLE_POSE=<host:port>`: the pose the navigation reads is the simulator's trunk, read as `poseerr.py` reads it, at 20 Hz. |
| `QK_ORACLE_WALLS` | un valore | `quack-nav/src/oracle.rs` | `QK_ORACLE_WALLS=<walls.toml>`: the map the navigation plans on is drawn from the truth's wall segments (centimetres, the MuJoCo world frame, as `scripts/twin/houses/*.toml` hold them): every cell inside the house free, … |
| `QK_POCKET_ESCAPE` | accesa salvo 0 | `quack-nav/src/homecoming/search.rs` | `QK_POCKET_ESCAPE=0`: as before 2026-11-09 — a boxed turn picks the freer side at every look, and a fresh boxed look after a turn toward room is believed over the look that saw the room. |
| `QK_POCKET_SQUEEZE` | 1 accesa, 0 spenta, altrimenti il default del chiamante | `quack-nav/src/explore/navigate.rs` | `QK_POCKET_SQUEEZE=0`: as before 2026-11-11 — the exploration plans its way at the usual margin even in a pocket, where it picks frontiers at the body's half-width. |
| `QK_PULL_DEVIATION_M` | numero (default 0.20) | `quack-nav/src/frontier.rs` | A straight run may stray this far from the Dijkstra route it replaces: the staircase is smoothed, the route is not redrawn — a diagonal across the room cut corners and brushed walls Dijkstra had kept away from (the user'… |
| `QK_PULL_ROUTE` | accesa salvo 0 | `quack-nav/src/frontier.rs` | `QK_PULL_ROUTE=0` leaves Dijkstra's staircase as it is. |
| `QK_REACH_TO_FLOOR` | accesa salvo 0 | `quack-nav/src/explore/books.rs` | `QK_REACH_TO_FLOOR=0`: the reach behind a rim ignores where the floor comes back (see `record_drops`). |
| `QK_REANCHOR` | accesa salvo 0 | `quack-nav/src/explore/journey.rs` | `QK_REANCHOR=0`: no trip back to mapped floor now and then to close a loop while the exploration walks new floor (see the explorer's run). |
| `QK_RIM_BOOK` | accesa salvo 0 | `quack-nav/src/explore/books.rs` | `QK_RIM_BOOK=0`: a drop goes on the books at `range_m`, the beam whose floor is already missing, as before 2026-11-01 — inside the hole by the sensor's row spacing. |
| `QK_RIM_TOUR` | 1 accesa, 0 spenta, altrimenti il default del chiamante | `quack-nav/src/explore/rim_tour.rs` | `QK_RIM_TOUR=0`: no rounds of the holes. |
| `QK_RL_POLICY` | un valore | `quack-nav/src/rlnav/mod.rs` | `QK_RL_POLICY`: the pilot (docs/rl-pilot.md) that flies the stick's legs; |
| `QK_RL_TRACE` | un valore | `quack-nav/src/rlnav/trace.rs` | `QK_RL_TRACE`: what the duck did and saw, leg by leg, for the calibration (`quack-rl`'s `rl_calib`, docs/rl-pilot.md). |
| `QK_SEARCH_FULL_SCAN` | accesa solo con 1 | `quack-nav/src/homecoming/search.rs` | The scan of the whole horizon; `None` when maploc confirms the pose on the way — asked at every quarter turn: confirmed at the first of four, the rest of the scan, the turn back and a leg ran 43 s on a pose already home … |
| `QK_SEARCH_SCAN_ENOUGH_M` | numero (default 0.8) | `quack-nav/src/homecoming/search.rs` | `QK_SEARCH_SCAN_ENOUGH_M=<m>`: the free floor a quarter of the scan must show to end the scan there (default 0.8; 1.5 as before). |
| `QK_SEARCH_WALK_FIRST` | accesa solo con 1 | `quack-nav/src/homecoming/search.rs` | `QK_SEARCH_WALK_FIRST=1`: the search's first look turns the horizon only when its cone shows no leg's worth of floor (0.45 m); by default it does whenever there is no metre straight ahead. |
| `QK_SEEN_AHEAD_M` | numero (default 0.35) | `quack-nav/src/explore/stick.rs` | `QK_SEEN_AHEAD_M`: [`SEEN_AHEAD_M`] for an experiment. |
| `QK_SPIN_WATCH` | accesa salvo 0 | `quack-nav/src/explore/gait.rs` | `QK_SPIN_WATCH=0`: turn in place without watching the sensor, as before. |
| `QK_STICK_CAREFUL` | 1 accesa, 0 spenta, altrimenti il default del chiamante | `quack-nav/src/explore/navigate.rs` |  |
| `QK_STRAIGHT_RAD` | numero (default 0.35) | `quack-nav/src/explore/gait.rs` |  |
| `QK_TRAIL` | accesa salvo 0 | `quack-nav/src/explore/books.rs` | Off with `QK_TRAIL=0`, for measuring. |
| `QK_TRUSTED_FLOOR` | 1 accesa, 0 spenta, altrimenti quella del modo | `quack-nav/src/explore/mode.rs` |  |
| `QK_TURN_IN_PLACE` | accesa salvo 0 | `quack-nav/src/explore/gait.rs` | `QK_TURN_IN_PLACE=0` turns the old way (kick, then yaw) everywhere. |
| `QK_TURN_STOP` | 1 accesa, 0 spenta, altrimenti il default del chiamante | `quack-nav/src/explore/gait.rs` | `QK_TURN_STOP=0`: no stop sent at a turn in place's end, as before — the last command left in robotd, which holds it to its deadman (500 ms): at set v8's 65°/s, 33° of turn more. |
| `QK_WALL_MARGIN_M` | numero (default 0.18) | `quack-nav/src/tools.rs` |  |
| `QK_YIELD` | un valore | `quack-nav/src/others.rs` | A running job yields to another client on the body (a pad, an app, a skill asked of robotd directly); `off`: it does not, both drive. |
| `QK_YIELD_QUIET_S` | numero (default 3.0) | `quack-nav/src/others.rs` | Seconds with nothing foreign seen before a job that yielded resumes. |
| `MAPLOC_CARRIED_ACCEPT` | accesa solo con 1 | `maploc/src/mapper.rs` | At boot, how far the body must have moved between the window that nominated a candidate and the one that confirms it. |
| `MAPLOC_CARRIED_ACCEPT_LEAD` | numero (default 99) | `maploc/src/mapper.rs` | `MAPLOC_CARRIED_ACCEPT_LEAD` (99 by default: no rival at all): hits the carried hypothesis must lead its runner-up by to be believed. |
| `MAPLOC_CARRIED_AFTER` | numero (default 6) | `maploc/src/mapper.rs` | `MAPLOC_CARRIED_AFTER=n`: the windows that refute the carried pose before the search widens (see `MapperConfig::carried_after_windows`); 0 keeps the search near and the give-up, as before 2026-11-09. |
| `MAPLOC_CARRY_YAW_DEG` | numero (default 8.0) | `maploc/src/mapper.rs` | `MAPLOC_CARRY_YAW_DEG` (default 8 since 2026-11-27, 0 = the whole circle): see `Mapper::search_cfg`. |
| `MAPLOC_CELL` | number (unset: none) | `maploc/src/pipeline.rs` | `MAPLOC_CELL` (experiment, 2026-11-19): the submaps' and the render's cell size, metres (default 0.05; Pollen's maploc draws at 0.025). |
| `MAPLOC_CONFIRM_TRAVEL` | numero (default 0.5) | `maploc/src/mapper.rs` | `MAPLOC_CONFIRM_TRAVEL` overrides it. |
| `MAPLOC_CONTINUOUS` | presente = accesa (qualsiasi valore) | `maploc/examples/replay.rs` |  |
| `MAPLOC_DEBUG_ERASE` | un valore; un valore (script) | `maploc/src/mapper.rs`, `scripts/twin/houses/findme_bench.py` | `MAPLOC_DEBUG_ERASE=<file>`: replays only. |
| `MAPLOC_DEBUG_NO_HEADING` | accesa solo con 1 | `maploc/src/mapper.rs` | `MAPLOC_DEBUG_NO_HEADING=1`, replays and the lab only: the carry as a cold boot, the gyro's heading thrown away. |
| `MAPLOC_DEBUG_TRUTH` | number (unset: none) | `maploc/src/mapper.rs` | `MAPLOC_DEBUG_TRUTH=<file>`: lines "<session s> <x> <y> <yaw rad>", the true pose in the map's frame; |
| `MAPLOC_DOUBT_AS_SIT` | accesa solo con 1 | `maploc/src/mapper.rs` | A doubted pick-up is at least a sit: the pose is suspect until a window confirms it (cheap when it was not moved), searched near. |
| `MAPLOC_DOWN_PULSES` | numero (default 3) | `maploc/src/mapper.rs` | `MAPLOC_DOWN_PULSES=n` (3 by default, 0 = off as before 2026-11-18): n pick-ups while down, each within `MAPLOC_DOWN_PULSE_GAP_S` (3 s) of the one before, are a hand. |
| `MAPLOC_DOWN_PULSE_GAP_S` | numero (default 3.0) | `maploc/src/mapper.rs` | `MAPLOC_DOWN_PULSES=n` (3 by default, 0 = off as before 2026-11-18): n pick-ups while down, each within `MAPLOC_DOWN_PULSE_GAP_S` (3 s) of the one before, are a hand. |
| `MAPLOC_DUMP_SCANS` | un percorso, o un valore | `maploc/src/bench.rs` | `MAPLOC_DUMP_SCANS=<file>`: every hit's endpoint in the body frame with the instant it was paired at — to place them at the true pose and see what the projection alone gets right. |
| `MAPLOC_DUMP_WINDOWS` | un valore | `maploc/src/mapper.rs` | `MAPLOC_DUMP_WINDOWS=<file>`: every window as one JSON line (time, pose, lost flags, beams as origin+endpoint in the body frame), for offline prototypes. |
| `MAPLOC_FROZEN_RESIDUAL_BAR` | numero (default 0.06) | `maploc/src/mapper.rs` | `MAPLOC_FROZEN_RESIDUAL_BAR=<metres>`: a frozen map's bar on the tracking's correction (0.06; 0.02 is the bar of a map still inked, as before 2026-11-06). |
| `MAPLOC_GRAPH_DEBUG` | presente = accesa (qualsiasi valore) | `maploc/src/pipeline.rs` |  |
| `MAPLOC_GRID_FILTER` | accesa salvo 0 | `maploc/src/mapper.rs` | While lost on a map, a Bayes filter on the map's cells gathers every stand's view and every walking second (see `gridfilter`). |
| `MAPLOC_GRID_FILTER_BACK` | numero (default 1.0) | `maploc/src/mapper.rs` | The grid filter: how many stands before the verdict's the place must explain too (their joined views, carried back by odometry, fit there); 0 asks only the last stand. |
| `MAPLOC_GRID_FILTER_BACK_FIT` | numero (default 0.05) | `maploc/src/mapper.rs` | The grid filter: the mean distance to the walls, in metres, the earlier stands' views may have at the place of the verdict. |
| `MAPLOC_GRID_FILTER_COLD` | accesa solo con 1 | `maploc/src/mapper.rs` | `MAPLOC_GRID_FILTER_COLD=1`: at a boot on a saved map, where the gyro's heading means nothing in the map's frame, the grid filter runs over the whole circle (see `GridFilter::new_circle`). |
| `MAPLOC_GRID_FILTER_COLD_MASS` | numero (default 0.95) | `maploc/src/mapper.rs` | The grid filter with no heading: the share of the belief asked within 15 cm of its peak before a verdict. |
| `MAPLOC_GRID_FILTER_COLD_NARROW` | numero (default 0.95) | `maploc/src/mapper.rs` | The grid filter with no heading: the share of the belief within the usual window round one heading past which it searches that window only. |
| `MAPLOC_GRID_FILTER_COLD_STEP` | numero (default 4.0) | `maploc/src/mapper.rs` | The grid filter with no heading (a cold boot): the step, in degrees, of the headings round the whole circle. |
| `MAPLOC_GRID_FILTER_DEBUG` | presente = accesa (qualsiasi valore) | `maploc/src/mapper.rs` | `MAPLOC_GRID_FILTER_DEBUG`: the grid filter prints every stand, every walking second and every verdict to stderr, with the time each took. |
| `MAPLOC_GRID_FILTER_FIT` | numero (default 0.04) | `maploc/src/mapper.rs` | The grid filter: the mean distance to the walls, in metres, the last stands' joined view may have at the place of the verdict. |
| `MAPLOC_GRID_FILTER_MASS` | numero (default 0.9) | `maploc/src/mapper.rs` | The grid filter: the share of the belief asked within 15 cm of its peak before a verdict. |
| `MAPLOC_GRID_FILTER_MIN_SPAN` | numero (default 0.0) | `maploc/src/mapper.rs` | The grid filter: the share of the circle, in degrees, the last stands' joined view must see before a verdict; 0 asks nothing. |
| `MAPLOC_GRID_FILTER_NONE` | numero (default 0.0) | `maploc/src/mapper.rs` | The grid filter: 1 adds "none of these", the duck where the map has nothing, beside the map's places; 0 leaves it out. |
| `MAPLOC_GRID_FILTER_NONE_FLOOR` | numero (default 0.0) | `maploc/src/mapper.rs` | The grid filter: "none of these" scores no cell's view better than this mean distance to the walls, in metres (0: as it is). |
| `MAPLOC_GRID_FILTER_NONE_MASS` | numero (default 0.9) | `maploc/src/mapper.rs` | The grid filter: the share of "none of these" past which the duck is off its map. |
| `MAPLOC_GRID_FILTER_NONE_PRIOR` | numero (default 0.2) | `maploc/src/mapper.rs` | The grid filter: the share of the belief "none of these" starts with and gets back at every view. |
| `MAPLOC_GRID_FILTER_OFF` | numero (default 6.0) | `maploc/src/mapper.rs` | The grid filter: how many stands in a row must see nothing the map holds anywhere before the mapper says the duck is off its map; 0 never says it. |
| `MAPLOC_GRID_FILTER_OFF_FIT` | numero (default 0.05) | `maploc/src/mapper.rs` | The grid filter: the mean distance to the walls, in metres, past which a stand's joined view fits nowhere on the map. |
| `MAPLOC_GRID_FILTER_ONLY` | un valore | `maploc/src/mapper.rs` | `MAPLOC_GRID_FILTER_ONLY`: when the grid filter searches alone — `auto` (default) after a carry or a fall, `heading` after a sit too, `carry` after a carry only, `1` always, `0` never. |
| `MAPLOC_GRID_FILTER_S` | numero (default 0.01) | `maploc/src/mapper.rs` | The grid filter: how much worse than the best place a view must fit somewhere, in metres, to divide the belief there by e. |
| `MAPLOC_GRID_FILTER_WALK` | numero (default 3.0) | `maploc/src/mapper.rs` | The grid filter: a walking second counts this many times weaker than a stand's view; 0 leaves the walking seconds out. |
| `MAPLOC_GRID_FILTER_YAW_DEG` | numero (default 14.0) | `maploc/src/mapper.rs` | The grid filter: the heading window each side of the gyro's hint, in degrees, searched in steps of 2. |
| `MAPLOC_HEAD_LEAD_MS` | numero (default 5) | `quack-nav/src/mapd/mod.rs`, `maploc/src/bench.rs` | `MAPLOC_HEAD_LEAD_MS`: the frame is paired with the head and the trunk's tilt this much after its stamp; negative is before. |
| `MAPLOC_HYP_LEAD` | numero (default 3) | `maploc/src/mapper.rs` | How many hits the leading hypothesis must have over the runner-up before it is nominated. |
| `MAPLOC_HYP_TRAVEL` | numero (default 1.0) | `maploc/src/mapper.rs` | How far the body must have got from where it first saw a hypothesis before the hypothesis can be believed — the chord, not the path. |
| `MAPLOC_ISLAND_SPOT_M` | numero (default 0.0) | `maploc/src/mapper.rs` | `MAPLOC_ISLAND_SPOT_M`: see `Mapper::island_scan`. |
| `MAPLOC_ISLAND_WINDOWS` | numero (default 0) | `maploc/src/mapper.rs` | `MAPLOC_ISLAND_WINDOWS`: see `Mapper::island_scan`. |
| `MAPLOC_LAB` | un valore | `maploc/src/bench.rs` | `MAPLOC_LAB=<prefix>` with `MAPLOC_LAB_FROM=<t_s>`: the bench for offline relocalization prototypes — the map as it stood at that time (`<prefix>.map.json`, once) and every frame of the run (`<prefix>.frames.jsonl`: time… |
| `MAPLOC_LAB_FROM` | number (unset: none) | `maploc/src/mapper.rs` | `MAPLOC_LAB_FROM=<t_s>`: from then on no relocalization is accepted and `bench::replay` dumps the map and the frames (`MAPLOC_LAB`), for offline prototypes that need the map as the kidnap found it. |
| `MAPLOC_LOAD_SEED` | un valore | `quack-nav/src/mapd/mod.rs` | `MAPLOC_LOAD_SEED=0` turns it off. |
| `MAPLOC_LOCAL_AFTER_BOOT` | accesa salvo 0 | `maploc/src/mapper.rs` | `MAPLOC_LOCAL_AFTER_BOOT=0`: every loss on a resumed map searches the whole map with every hypothesis, as before 2026-09-28. |
| `MAPLOC_LOOP_CAP_YAW` | numero (default 0.07) | `maploc/src/loop_closer.rs` | `MAPLOC_LOOP_CAP_YAW` overrides it, for measuring on the twin. |
| `MAPLOC_LOOP_DEBUG` | accesa solo con 1 | `maploc/src/loop_closer.rs` | `MAPLOC_LOOP_DEBUG=1`: one line per accepted closure on stderr — the submaps, the correction it asks for, the match's residual and beams, the witnesses' spread — to tell the closures that turn a map wrong. |
| `MAPLOC_MIRROR_COLS` | accesa solo con 1 | `maploc/examples/evaluate.rs` | MAPLOC_MIRROR_COLS=1 replays every frame with its columns reversed. |
| `MAPLOC_MULTI_HYP` | accesa salvo 0 | `maploc/src/mapper.rs` | `MAPLOC_MULTI_HYP=0` turns the multi-hypothesis boot search off, for measuring against the single-best agreement it replaces. |
| `MAPLOC_PICKED_UP` | accesa salvo 0 | `quack-nav/src/mapd/feed.rs` | `MAPLOC_PICKED_UP=0`: a pick-up does not reach the mapper (see the module doc). |
| `MAPLOC_PICKED_UP_DOWN` | accesa salvo 0 | `maploc/src/mapper.rs` | `MAPLOC_PICKED_UP_DOWN=0`: a pick-up while down from a fall is believed outright, as one standing (see `Mapper::set_held`). |
| `MAPLOC_PICKED_UP_HELD_S` | numero (default 1.0) | `maploc/src/mapper.rs` | `MAPLOC_PICKED_UP_HELD_S=<s>`: how long "held" must last before a pick-up is believed ([`HELD_BELIEVED_S`]); 0 believes one on its feet at once, as before 2026-11-10; 2 as before 2026-12-04. |
| `MAPLOC_PROBE_FILE` | presente = accesa (qualsiasi valore); un valore | `maploc/src/mapper.rs` | `MAPLOC_PROBE_FILE=<file>` (lines: `t id x y x y ...`, points in the body frame): while lost, each scan is searched for in the map as its time comes, at the carried heading, and the answer printed — a bench for the searc… |
| `MAPLOC_PROBE_MAX_RESID` | number (unset: none) | `maploc/src/mapper.rs` |  |
| `MAPLOC_RAW` | presente = accesa (qualsiasi valore) | `maploc/examples/replay.rs` |  |
| `MAPLOC_RAY_OFF_MAP` | numero (default 3.0) | `maploc/src/mapper.rs` | `MAPLOC_RAY_OFF_MAP=<n>` (3; 0 never): with the ray test on, this many places refused by it in one lost spell, none taken, say the duck is off its map. |
| `MAPLOC_RAY_OFF_MAP_S` | numero (default 150.0) | `maploc/src/mapper.rs` | `MAPLOC_RAY_OFF_MAP_S=<s>` (150): and the first of those refusals at least this long ago. |
| `MAPLOC_RAY_REFUSE` | numero (default 0.6) | `maploc/src/mapper.rs` | `MAPLOC_RAY_REFUSE=<fraction>` (0.6; 0 turns it off): a relocalization is refused when at least this fraction of its window's judged beams pass through a confident wall of the map before their endpoint (and at least [`RA… |
| `MAPLOC_REPLAY_EVENTS` | un valore | `maploc/src/bench.rs` | `MAPLOC_REPLAY_EVENTS=<file>`: what the host told the mapper live and the recording does not hold, replayed at its Unix time — lines "<unix_s> held\|released\|engaged\|idle" (a hand's pick-up as robotd's detector reported i… |
| `MAPLOC_RESID_ACCEPT` | accesa solo con 1 | `maploc/src/mapper.rs` | `MAPLOC_RESID_ACCEPT=1`: after a carry, judge hypotheses by their mean fit over the windows, not by their hit count (see the boot search). |
| `MAPLOC_RESID_MARGIN` | numero (default 0.03) | `maploc/src/mapper.rs` | `MAPLOC_RESID_MARGIN` (metres, 0.03): how much worse every judged rival must fit than the best for the best to be believed. |
| `MAPLOC_RESID_MAX` | numero (default f32::INFINITY) | `maploc/src/mapper.rs` | `MAPLOC_RESID_MAX` (metres, off by default): the best fit's own mean must be under it — a place the map hardly knows fits nothing well. |
| `MAPLOC_RESID_MIN_WINDOWS` | numero (default 2) | `maploc/src/mapper.rs` | `MAPLOC_RESID_MIN_WINDOWS` (2): judged windows the best needs. |
| `MAPLOC_RESID_SCORE` | numero (default 0) | `maploc/src/mapper.rs` | `MAPLOC_RESID_SCORE` (0): bit 1 judges along the ray (no seeing through a confident wall), bit 2 charges beams the map cannot judge. |
| `MAPLOC_RESID_SEE_THROUGH` | numero (default 300) | `maploc/src/mapper.rs` |  |
| `MAPLOC_REST` | accesa salvo 0 | `maploc/src/mapper.rs` | `MAPLOC_REST=0`: no stand ever rests, as before the rest (2026-10-01). |
| `MAPLOC_SEED_NEAR_M` | numero (default 1.0) | `maploc/src/mapper.rs` | The one basin of this window near a refuted shadow seed (`MAPLOC_SEED_NEAR_M`, 1.0 m by default, 0 off; |
| `MAPLOC_SEED_NEAR_UNIQUE` | accesa solo con 1 | `maploc/src/mapper.rs` | At boot the seed is the pose the session ended at, and a duck switched on in another room that looks the same agrees with it in one window: the agreement has to be unique before it is believed. |
| `MAPLOC_SEED_UNJUDGED_NEUTRAL` | accesa salvo 0 | `maploc/src/mapper.rs` | `MAPLOC_SEED_UNJUDGED_NEUTRAL` (on; `0` turns it off): a window the map cannot judge leaves the soft seed's run of agreeing windows as it was. |
| `MAPLOC_SHADOW` | accesa salvo 0 | `maploc/src/mapper.rs` | `MAPLOC_SHADOW=0`: no shadow map at boot. |
| `MAPLOC_SHADOW_ANY` | accesa solo con 1 | `maploc/src/mapper.rs` | `MAPLOC_SHADOW_ANY=1`: see `Mapper::shadow_on_any_loss`. |
| `MAPLOC_SHADOW_ASKS` | numero (default 2) | `maploc/src/mapper.rs` | `MAPLOC_SHADOW_EVERY_S` and `MAPLOC_SHADOW_ASKS` override them. |
| `MAPLOC_SHADOW_EVERY_S` | numero (default 30.0) | `maploc/src/mapper.rs` | How often the shadow asks, how many answers in a row must agree, and what an answer must be (the homecoming's adoption rule, see quack-nav's `HomecomingConfig`, measured on 27 replayed wakes: 626 of 655 right answers pas… |
| `MAPLOC_SHADOW_FENCE_M` | numero (default 1.0) | `maploc/src/mapper.rs` | `MAPLOC_SHADOW_FENCE_M=<m>` (1.0; 0 turns it off): a search's relocalization this far or more from where the walk's fit put the duck, carried by the odometry since, plus `MAPLOC_SHADOW_FENCE_PER_M` of the chord walked si… |
| `MAPLOC_SHADOW_FENCE_PER_M` | numero (default 0.1) | `maploc/src/mapper.rs` | 0 turns it off): a search's relocalization this far or more from where the walk's fit put the duck, carried by the odometry since, plus `MAPLOC_SHADOW_FENCE_PER_M` of the chord walked since, is refused. |
| `MAPLOC_SHADOW_GYRO_DEG` | number (unset: none) | `maploc/src/mapper.rs` | `MAPLOC_SHADOW_GYRO_DEG=<half width>`: after a carry the gyro has kept the heading, so the fit's turn is known — the lost mapper's heading against the shadow's at its start. |
| `MAPLOC_SHADOW_MAX_CONTRA` | numero (default 0.35) | `maploc/src/mapper.rs` | `MAPLOC_SHADOW_MAX_CONTRA` (0.35; 0 turns the gate off): the most an answer of the walk's map may contradict the saved one and still count for the tight rule; the wide rule takes `SHADOW_WIDE_MAX_CONTRA` — see `Shadow::a… |
| `MAPLOC_SHADOW_MIN_JUDGED` | numero (default 60.0) | `maploc/src/mapper.rs` | `MAPLOC_SHADOW_MIN_JUDGED=<cells>` (60; 0 turns it off): see `Shadow::ask`. |
| `MAPLOC_SHADOW_RIVALS` | accesa salvo 0 | `maploc/src/mapper.rs` | `MAPLOC_SHADOW_RIVALS` (on; `0` turns it off): see `Shadow::rivals`. |
| `MAPLOC_SHADOW_TRUST` | accesa salvo 0 | `maploc/src/mapper.rs` | `MAPLOC_SHADOW_TRUST` (on; `0` turns it off): the shadow's fit is itself several stops agreeing, apart along a walk — believed as it stands (unless the window's rays cross the map's walls there), not re-judged by windows… |
| `MAPLOC_SIT_NEAR` | accesa salvo 0 | `maploc/src/mapper.rs` | A fall holds to it too, see `after_fall_near`, and so does a sit on its feet (`MAPLOC_SIT_NEAR`); |
| `MAPLOC_SIT_NEAR_SEARCHES` | numero (default 0) | `maploc/src/mapper.rs` | `MAPLOC_PICKED_UP_DOWN=0`: a pick-up while down from a fall is believed outright, as one standing (see `Mapper::set_held`). |
| `MAPLOC_STOP_AGREE_M` | numero (default 0.25) | `maploc/src/mapper.rs` |  |
| `MAPLOC_STOP_APART_M` | numero (default 0.15) | `maploc/src/mapper.rs` |  |
| `MAPLOC_STOP_COMPOSITE` | numero (default 3.0) | `maploc/src/mapper.rs` | Stops joined into one view (`MAPLOC_STOP_COMPOSITE`). |
| `MAPLOC_STOP_DEBUG` | presente = accesa (qualsiasi valore) | `maploc/src/mapper.rs` |  |
| `MAPLOC_STOP_DUMP` | un valore | `maploc/src/mapper.rs` |  |
| `MAPLOC_STOP_HIT_FRAC` | numero (default 0.0) | `maploc/src/mapper.rs` |  |
| `MAPLOC_STOP_MARGIN` | numero (default 0.01) | `maploc/src/mapper.rs` |  |
| `MAPLOC_STOP_MAX_RESID` | numero (default 0.03) | `maploc/src/mapper.rs` |  |
| `MAPLOC_STOP_MIN_SPAN_DEG` | numero (default 60.0) | `maploc/src/mapper.rs` |  |
| `MAPLOC_STOP_VIEWS` | accesa solo con 1 | `maploc/src/mapper.rs` | `MAPLOC_STOP_VIEWS=1`: see `Mapper::stop_search`. |
| `MAPLOC_TOF_AXIAL` | presente = accesa (qualsiasi valore) | `maploc/src/bench.rs` | Replay experiments (2026-11-16), as Pollen's maploc measured on a scanned room: `MAPLOC_TOF_AXIAL` takes the range along the optical axis, `MAPLOC_TOF_PITCH_DEG` tips the head by that much. |
| `MAPLOC_TOF_CEILING` | numero (default 0.40) | `maploc/src/flat.rs` | `MAPLOC_TOF_CEILING` (default 0.40 m, since 2026-11-27): returns higher than this are dropped, as Pollen's maploc does. |
| `MAPLOC_TOF_FLOOR_MARGIN` | un valore | `maploc/src/flat.rs` | with `MAPLOC_TOF_FLOOR_MARGIN`, 0.03): a return lower than margin + slope × range is the floor, as in Pollen's projection — pitch error grows into height with range, and the floor's returns draw streaks along the beams. |
| `MAPLOC_TOF_FLOOR_SLOPE` | numero (default 0.03) | `maploc/src/flat.rs` | `MAPLOC_TOF_FLOOR_SLOPE` (default 0.03, since 2026-11-27; with `MAPLOC_TOF_FLOOR_MARGIN`, 0.03): a return lower than margin + slope × range is the floor, as in Pollen's projection — pitch error grows into height with ran… |
| `MAPLOC_TOF_MAX_RANGE` | un valore | `maploc/src/flat.rs` | `MAPLOC_TOF_MAX_RANGE` (experiment, unset = no limit). |
| `MAPLOC_TOF_PITCH_DEG` | number (unset: none) | `maploc/src/bench.rs` | Replay experiments (2026-11-16), as Pollen's maploc measured on a scanned room: `MAPLOC_TOF_AXIAL` takes the range along the optical axis, `MAPLOC_TOF_PITCH_DEG` tips the head by that much. |
| `MAPLOC_TRACK_ADAPT_CAP` | numero | `maploc/src/mapper.rs` |  |
| `MAPLOC_TRACK_ADAPT_Q` | numero | `maploc/src/mapper.rs` | The bar from this house's own noise floor: a quantile of the residuals the tracking's match has reached lately, never under the configured bar (the twin's 2 cm sits at its own 25th centile; a real ToF room's at 3.8 cm, w… |
| `MAPLOC_TRACK_DEBUG` | presente = accesa (qualsiasi valore) | `maploc/src/mapper.rs` |  |
| `MAPLOC_TRACK_MAX_AFTER` | numero | `maploc/src/mapper.rs` |  |
| `MAPLOC_TRACK_MIN_BEAMS` | numero | `maploc/src/mapper.rs` |  |
| `MAPLOC_TRACK_MIN_FRAC` | numero | `maploc/src/mapper.rs` |  |
| `MAPLOC_TRACK_MIN_GAIN` | numero | `maploc/src/mapper.rs` |  |
| `MAPLOC_TRIANGULATE` | accesa salvo 0 | `maploc/src/mapper.rs` | Triangulation (see `Mapper::triangulate`), on by default since 2026-11-18: the twin's A/B over two houses, 12 carries and 24 carries from a fall per arm, together with `MAPLOC_DOWN_PULSES`: wrong poses 2 → 0, relocalizat… |
| `MAPLOC_TRI_MAX_RESID_M` | numero (default 0.05) | `maploc/src/mapper.rs` | `MAPLOC_TRI_MAX_RESID_M`: the residual each of the three looks must stay under at the place. |
| `MAPLOC_TRI_MIN_JUDGED` | numero (default 2) | `maploc/src/mapper.rs` | `MAPLOC_TRI_MIN_JUDGED`: of the three looks, how many must judge a place and agree (the rest cannot judge it). |
| `MAPLOC_TRI_SPACING_M` | numero (default 0.25) | `maploc/src/mapper.rs` | `MAPLOC_TRI_SPACING_M`: how far apart, by odometry, the three looks. |
| `MAPLOC_TRI_SPOTS` | numero (default 3) | `maploc/src/mapper.rs` | `MAPLOC_TRI_SPOTS`: the most looks, apart, asked of a place (three at least before any is believed). |
| `MAPLOC_UNJUDGED_KEEPS` | accesa solo con 1 | `maploc/src/mapper.rs` | `MAPLOC_UNJUDGED_KEEPS=1`: see `Mapper::frame`'s candidate check. |
| `MAPLOC_UNTRUSTED_WALK_SEARCH` | 2 se non impostata (1: meno, 0: spenta) | `maploc/src/mapper.rs` | `MAPLOC_UNTRUSTED_WALK_SEARCH`: an untrusted pose (see `Mapper::distrust`) is searched for with no job asking — `2` (the default since 2026-12-04) at once, the duck still standing where it was set down; `1` only once the… |
| `MAPLOC_VALLEY_CROSS` | accesa salvo 0 | `maploc/src/mapper.rs` | Two valleys that cross resolve each other (see `Mapper::valley_blocks`); `MAPLOC_VALLEY_CROSS=0` for the valley test alone. |
| `MAPLOC_VERBOSE` | presente = accesa (qualsiasi valore) | `maploc/examples/replay.rs` |  |
| `MAPLOC_WATCHDOG_RESCUE` | accesa salvo 0 | `maploc/src/mapper.rs` | `MAPLOC_WATCHDOG_RESCUE=0`: the watchdog judges a window at the carried pose alone, as before 2026-09-28. |
| `AB_REPO` | un valore (script) | `scripts/twin/houses/final_house.py` |  |
| `ACC_RANGE` | numero (default mapper_cfg.accumulator.max_range_m) | `maploc/examples/evaluate.rs` | `ACC_RANGE`: how far a beam may be and still reach the map. |
| `ALIGN_BEAMS` | number (unset: none) | `maploc/examples/align_maps.rs` | `ALIGN_BEAMS` and `ALIGN_RESID` override the two knobs. |
| `ALIGN_RESID` | number (unset: none) | `maploc/examples/align_maps.rs` | `ALIGN_BEAMS` and `ALIGN_RESID` override the two knobs. |
| `ASK_EVERY_S` | numero (default 60.0) | `maploc/examples/wake_match.rs`, `maploc/examples/wake_probe.rs` | The homecoming's map-to-map question, asked offline, with the answer known: a recording replayed from `start_s` into a FRESH map — a duck woken there, its map starting where it stands — and every `ASK_EVERY_S` the fresh … |
| `ASK_FOR_S` | numero (default 900.0) | `maploc/examples/wake_match.rs`, `maploc/examples/wake_probe.rs` | `ASK_EVERY_S` (60) and `ASK_FOR_S` (900) set the cadence and the span. |
| `BAND_HIT` | numero (default f32::from(d.hit)) | `maploc/examples/band.rs` |  |
| `BAND_MARGIN` | numero (default d.end_margin_m) | `maploc/examples/band.rs` |  |
| `BAND_OCC` | numero (default f32::from(d.occupied)) | `maploc/examples/band.rs` |  |
| `BAND_PASS` | numero (default f32::from(d.pass)) | `maploc/examples/band.rs` |  |
| `BAND_RANGE` | numero (default d.max_range_m) | `maploc/examples/band.rs` |  |
| `BAND_SNAP` | numero (default d.wall_snap_m) | `maploc/examples/band.rs` |  |
| `BAND_ZLO` | numero (default d.z_lo_m) | `maploc/examples/band.rs` |  |
| `BOOK` | un valore | `quack-nav/examples/drop_replay.rs` | `BOOK=<ground.json>:<map>`: the book's holes too, each checked against the floor strike (explore::books' rule, replayed): which phantoms it would take off, and whether it ever takes a true rim. |
| `CELL` | number (unset: none) | `maploc/examples/truth_export.rs` | `CELL`: the submaps' and the render's cell size (experiment). |
| `CORR_LOG` | un percorso, o un valore | `maploc/examples/trajectory.rs` | `CORR_LOG=<file>`: every tracking correction a window made, against the truth — which of them moved the pose toward it and which away (casa_arredata, 2026-09-29: the windows pulled the pose 3.5-7 cm north one after the o… |
| `CUT_ON_CORR` | numero (default mapper_cfg.tracking.cut_on_correction_m) | `maploc/examples/evaluate.rs` |  |
| `DEGEN_LOG` | un percorso, o un valore | `maploc/examples/trajectory.rs` | `DEGEN_LOG=<file>`: every relocalization the search confirmed or the valley test refused, with the pose's error against the truth and the scan's conditioning there — the valley test and the Hessian's eigenvalues, side by… |
| `DROP` | un valore (script) | `scripts/reloc-lab/sim.py` |  |
| `FINDME` | un valore (script) | `scripts/twin/houses/findme_bench.py` |  |
| `FINDME_CARRY` | un valore (script) | `scripts/twin/houses/findme_bench.py` |  |
| `FINDME_ERASE_M` | un valore (script) | `scripts/twin/houses/findme_bench.py` |  |
| `FINDME_GIVE_UP` | un valore (script) | `scripts/twin/houses/findme_bench.py` |  |
| `FINDME_K` | un valore (script) | `scripts/twin/houses/findme_bench.py` |  |
| `FINDME_N` | un valore (script) | `scripts/twin/houses/findme_bench.py` |  |
| `FINDME_SHOVE` | un valore (script) | `scripts/twin/houses/findme_bench.py` |  |
| `FOV` | un valore (script) | `scripts/reloc-lab/sim.py` |  |
| `FROZEN` | accesa solo con 1 | `maploc/examples/trajectory.rs` | `FROZEN=1`: the map frozen, as quack-navd's rounds run on a house already mapped — nothing inks while the pose tracks. |
| `HUBER` | numero (default slam_cfg.optimizer.huber_delta) | `maploc/examples/evaluate.rs` |  |
| `LABK` | un valore (script) | `scripts/reloc-lab/core.py`, `scripts/reloc-lab/offmap.py`, `scripts/reloc-lab/offmap2.py` … |  |
| `LOOP_CAP` | numero (default slam_cfg.loops.max_correction_cap_m) | `maploc/examples/evaluate.rs`, `maploc/examples/trajectory.rs` |  |
| `LOOP_CAP_YAW` | numero (default slam_cfg.loops.max_correction_cap_rad) | `maploc/examples/evaluate.rs`, `maploc/examples/trajectory.rs` |  |
| `LOOP_GAP` | numero (default slam_cfg.loops.min_index_gap as f32) | `maploc/examples/evaluate.rs` |  |
| `LOOP_LOG` | un percorso, o un valore | `maploc/examples/trajectory.rs` | `LOOP_LOG=<file>`: every closure, what it moved the pose by and the heading's error against the truth before and after — from the nearest truth sample, so judged only while the duck stands still. |
| `LOOP_MIN_CORR` | numero (default slam_cfg.loops.min_correction_m) | `maploc/examples/evaluate.rs` |  |
| `LOOP_PER_SUBMAP` | numero (default slam_cfg.loops.max_correction_per_submap_m) | `maploc/examples/evaluate.rs` |  |
| `LOOP_PER_SUBMAP_YAW` | numero (default slam_cfg.loops.max_correction_per_submap_rad) | `maploc/examples/evaluate.rs`, `maploc/examples/trajectory.rs` |  |
| `LOOP_RADIUS` | numero (default slam_cfg.loops.radius_m) | `maploc/examples/evaluate.rs` |  |
| `LOOP_SIGMA_XY` | numero (default slam_cfg.loops.edge_sigma_xy) | `maploc/examples/evaluate.rs`, `maploc/examples/trajectory.rs` |  |
| `LOOP_SIGMA_YAW` | numero (default slam_cfg.loops.edge_sigma_yaw) | `maploc/examples/evaluate.rs`, `maploc/examples/trajectory.rs` |  |
| `LOOP_SPREAD` | numero (default slam_cfg.loops.verify_max_spread_m) | `maploc/examples/evaluate.rs` |  |
| `LOOP_VERBOSE` | presente = accesa (qualsiasi valore) | `maploc/examples/evaluate.rs` |  |
| `MAP_FALLBACK` | un valore (script) | `scripts/twin/viewer/body_with_map.py` |  |
| `MAP_LOAD_AT_S` | number (unset: none) | `quack-nav/examples/drop_replay.rs`, `maploc/examples/trajectory.rs` | `MAP_SESSION` / `MAP_LOAD_AT_S` as `maploc`'s `trajectory` example: the saved map the session resumed on, loaded when the daemon loaded it. |
| `MAP_LOAD_CARRY` | accesa salvo 0 | `maploc/examples/trajectory.rs` |  |
| `MAP_SESSION` | un percorso, o un valore | `quack-nav/examples/drop_replay.rs`, `maploc/examples/evaluate.rs`, `maploc/examples/trajectory.rs` | `MAP_SESSION` / `MAP_LOAD_AT_S` as `maploc`'s `trajectory` example: the saved map the session resumed on, loaded when the daemon loaded it. |
| `MAX_T` | numero (default f32::INFINITY) | `maploc/examples/evaluate.rs` |  |
| `MICRODUCK` | un valore (script) | `scripts/twin/houses/run_house.py` |  |
| `MICRODUCK_RL` | un valore (script) | `scripts/twin/houses/run_house.py`, `scripts/rl/twin_ab.py` |  |
| `MICRODUCK_START` | un valore (script) | `scripts/twin/viewer/maploc_overlay.py` |  |
| `MIN_RES_DEG` | numero (default 1.5) | `maploc/examples/submap_fit.rs` |  |
| `MIN_RES_M` | numero (default 0.03) | `maploc/examples/submap_fit.rs` |  |
| `MIN_WINDOW_BEAMS` | numero (default cfg.min_window_beams) | `maploc/examples/truth_export.rs` | `MIN_WINDOW_BEAMS` lowers the window's beam floor for a duck whose head someone else drives (25 on Pollen's sessions); |
| `NOISE` | un valore (script) | `scripts/reloc-lab/sim.py` |  |
| `NOTES` | accesa solo con 1 | `maploc/examples/truth_export.rs` | `NOTES=1` prints every note with its time. |
| `ODOM_LOG` | un percorso, o un valore | `maploc/examples/trajectory.rs` | `ODOM_LOG=<file>`: the raw odometry the mapper was fed, on the Unix clock, for its increments against the truth's. |
| `ODOM_SIGMA_XY` | numero (default slam_cfg.odom_sigma_xy) | `maploc/examples/evaluate.rs`, `maploc/examples/trajectory.rs` | How much the graph believes odometry against a closure: a closure 5° wrong turned casa_arredata's first session 5° and walked the pose 0.47 m off across the living room (x13, 2026-09-29), odometry being near perfect on t… |
| `ODOM_SIGMA_YAW` | numero (default slam_cfg.odom_sigma_yaw) | `maploc/examples/evaluate.rs`, `maploc/examples/trajectory.rs` |  |
| `ONLY` | un valore (script) | `scripts/twin/odoprobe.py` |  |
| `OTHER_HOUSE` | un valore | `maploc/examples/wake_match.rs`, `maploc/examples/wake_probe.rs` |  |
| `OUT_SESSION` | un percorso, o un valore | `maploc/examples/evaluate.rs` | `OUT_SESSION=<file>`: the map this replay built, saved the way the robot saves one — so a bench run and a live run are scored by the same tools (quacksat's mapquality.py, dump_frame). |
| `POLICY_DIR` | un valore (script) | `scripts/twin/houses/run_house.py` |  |
| `PORT` | un valore (script) | `scripts/rl/twin_ab.py` |  |
| `POSEERR_DT` | un valore (script) | `scripts/twin/pollen/mapd_poseerr.py`, `scripts/twin/houses/findme_bench.py`, `scripts/twin/houses/poseerr.py` |  |
| `PROBE_FAR_M` | numero (default 0.15) | `maploc/examples/wake_probe.rs` |  |
| `PROPTEST_CASES` | numero (default 256) | `quack-nav/tests/route_properties.rs` | `PROPTEST_CASES=5000` for a long hunt. |
| `QN_REPO` | un valore (script) | `scripts/twin/houses/findme_bench.py`, `scripts/twin/houses/run_house.py` |  |
| `QUACK_NAV_SOCKET` | un valore (script) | `scripts/twin/viewer/body_with_map.py` |  |
| `RANGE` | un valore (script) | `scripts/reloc-lab/sim.py` |  |
| `REJECT` | numero (default slam_cfg.optimizer.reject_sigmas) | `maploc/examples/evaluate.rs` |  |
| `REJECT_MAX` | numero (default slam_cfg.optimizer.reject_max as f32) | `maploc/examples/evaluate.rs` |  |
| `RELOC_AGREE` | numero (default mapper_cfg.relocalize_agree_windows as f32) | `maploc/examples/evaluate.rs` |  |
| `RELOC_DEBUG` | presente = accesa (qualsiasi valore) | `maploc/src/mapper.rs`, `maploc/src/relocalize.rs` |  |
| `REPLAY_HEAD_DT_MS` | number (unset: none) | `maploc/src/bench.rs` | `REPLAY_HEAD_DT_MS=<ms>`: each depth frame takes the head's pose from the robot-state sample nearest its own time plus this, instead of the last sample before it — to measure what the pairing of the head with the frames … |
| `ROUNDS_ONLY` | un valore (script) | `scripts/twin/houses/final_house.py` |  |
| `ROUTE_POINTS` | presente = accesa (qualsiasi valore) | `quack-nav/examples/route_on_map.rs` | with `TRUTH_HOLES=<truth.json>` (the twin's truth) also to a true hole, and with `ROUTE_POINTS=1` the route. |
| `SAVE_SESSION` | un percorso, o un valore | `maploc/examples/trajectory.rs` | `SAVE_SESSION=<file>`: the map the replay built, saved as the live daemon saves it — for `dump_frame` and `map_vs_truth.py`. |
| `SEEDS` | un valore (script) | `scripts/reloc-lab/sim.py` |  |
| `SLANT` | number (unset: none) | `maploc/examples/submap_fit.rs` | `SLANT=x0,x1,y0,y1`: how many of this submap's wall cells fall in that box. |
| `SPOT` | un valore (script) | `scripts/twin/odoprobe.py` |  |
| `STATE` | un valore (script) | `scripts/rl/twin_ab.py` |  |
| `TAG` | un valore (script) | `scripts/reloc-lab/sim.py` |  |
| `TRACK` | 1 accesa, altrimenti spenta; assente: mapper_cfg.tracking.enabled | `maploc/examples/evaluate.rs` |  |
| `TRACK_COND` | numero (default mapper_cfg.tracking.min_conditioning) | `maploc/examples/evaluate.rs` |  |
| `TRACK_IMPROVE` | numero (default mapper_cfg.tracking.min_improvement) | `maploc/examples/evaluate.rs` |  |
| `TRACK_LOG` | un percorso, o un valore | `maploc/examples/trajectory.rs` | `TRACK_LOG=<file>`: the tracked pose every 0.2 s, and every note by name the moment it comes (a rest's watch and end in full) — to see what moves a pose no correction or closure accounts for. |
| `TRACK_MAX` | numero (default mapper_cfg.tracking.max_correction_m) | `maploc/examples/evaluate.rs` |  |
| `TRACK_MAX_AFTER` | numero (default mapper_cfg.tracking.max_residual_after_m) | `maploc/examples/evaluate.rs` |  |
| `TRACK_MIN_BEFORE` | numero (default mapper_cfg.tracking.min_residual_before_m) | `maploc/examples/evaluate.rs` |  |
| `TRACK_PRIOR_XY` | numero (default mapper_cfg.tracking.prior_sigma_xy) | `maploc/examples/evaluate.rs` |  |
| `TRI_DEBUG` | presente = accesa (qualsiasi valore) | `maploc/src/mapper.rs` |  |
| `TRUTH_HOLES` | un valore | `quack-nav/examples/route_on_map.rs` | with `TRUTH_HOLES=<truth.json>` (the twin's truth) also to a true hole, and with `ROUTE_POINTS=1` the route. |
| `TWIN_CAMERA_BACKWARD` | un valore (script) | `scripts/twin/viewer/body_with_map.py` |  |
| `TWIN_CONTACTS` | un valore (script) | `scripts/twin/viewer/body_with_map.py` |  |
| `TWIN_MOVERS` | un valore (script) | `scripts/twin/viewer/body_with_map.py` |  |
| `TWIN_MOVERS_SEED` | un valore (script) | `scripts/twin/viewer/movers.py` |  |
| `TWIN_REPO` | un valore (script) | `scripts/rl/twin_ab.py` |  |
| `TWIN_WORK` | un valore (script) | `scripts/twin/houses/aggregate.py`, `scripts/twin/houses/final_house.py`, `scripts/twin/houses/modes_test.py` … |  |
| `UNC_BEAMS` | numero (default u.independent_beams) | `maploc/examples/trajectory.rs` |  |
| `UNC_FLOOR` | numero (default u.match_floor_m) | `maploc/examples/trajectory.rs` |  |
| `UNC_SKIP` | numero (default u.skip_recent_submaps as f64) | `maploc/examples/trajectory.rs` |  |
| `UNC_XY` | numero (default u.xy_var_per_m.sqrt()) | `maploc/examples/trajectory.rs` |  |
| `UNC_YAW_M` | numero (default u.yaw_var_per_m.sqrt()) | `maploc/examples/trajectory.rs` |  |
| `UNC_YAW_RAD` | numero (default u.yaw_var_per_rad.sqrt()) | `maploc/examples/trajectory.rs` |  |
| `VIEWER` | un valore (script) | `scripts/rl/twin_ab.py` |  |
| `WAKE_MODE` | un valore (script) | `scripts/twin/houses/wake_bench.py` |  |
| `WAKE_SPAWNS` | un valore (script) | `scripts/twin/houses/wake_bench.py` |  |
| `WAKE_TURN` | un valore (script) | `scripts/twin/houses/wake_bench.py` |  |
