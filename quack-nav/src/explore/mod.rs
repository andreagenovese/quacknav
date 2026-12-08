//! "Map everything": the duck walks to wherever the known floor meets the
//! unknown, stands there so the stop reaches the map, and repeats until
//! no frontier is left that it can reach (ADR 0005 §2, the guided tour
//! made autonomous).
//!
//! The shape is the one mapping robot vacuums use, in three layers:
//!
//! 1. **The map decides the route.** A costed planner on the occupancy
//!    grid ([`crate::frontier`]) picks the cheapest reachable
//!    frontier and the path there — known floor cheap, unknown dear, so
//!    in mapped space the duck takes the shortest known way and crosses
//!    unknown only to reach a frontier.
//! 2. **The duck follows the path** on the journey's loop (`navigate.rs`):
//!    the stick's legs (`stick.rs`), a point of the route a little ahead,
//!    a turn in place to it when it is well off the nose. The frontier it
//!    is heading for is kept until it is reached or gone. (The explorer's
//!    own guarded legs, `QK_EXPLORE_NAV=0`, were removed on 2026-09-30.)
//! 3. **The sensor only answers for what the map does not know.** What
//!    the depth sensor sees that the map has not inked — a thing in the
//!    way, a drop — goes into a **local obstacle list** the planner
//!    treats as impassable, and the route is replanned around it.
//!
//! A background behaviour, not a tool call: `robot.map_explore` starts it
//! and returns; `robot.map_status` narrates; while it runs the
//! conversation's own `robot.move` and `robot.map_step` are refused. When
//! the duck reaches a frontier far from every place it knows, it leaves a
//! **question** — "where are we?" — for the voice backend to ask out loud.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::frontier::{
    path_to,
    ExtraWall, Frontier, MIN_FRONTIER_CELLS, SQUEEZE_INFLATE_M, frontier_cells, inflate_m, path_to_both, route_passable,
    frontiers_with, largest_frontier,
};
use crate::cliff::CliffStatus;
use crate::map::{Blocked, Cell, Grid, MapFrame, MapSupport};
use crate::places::Registry;
use crate::{MapConfig, Places};
use serde_json::{Value, json};

use quack_duck::Control;
use crate::tools::{Robot, execute};

/// The stand at each step of the look-around after a fall: the mapper's
/// floor for a still window is six seconds (see `homecoming/search.rs`, `STAND_S`).
const RELOCATE_STAND_S: f64 = 6.0;
/// A session that ends with only unreachable frontiers left and less than
/// this much unknown floor within reach of them finds the house done.
const DONE_LEFT_M2: f64 = 2.0;
/// The session's end finds the house mapped when no frontier is within
/// reach and no piece of unknown floor left is this big (see where the
/// end is decided: the finished maps of three houses 1.0–3.9 m², first
/// sessions still exploring 5.5–7.3).
const DONE_PIECE_M2: f64 = 4.5;
/// A session that ends with this share of the house mapped finds it done.
const DONE_SHARE: f64 = 0.95;
/// How often a session looks at the battery.
const BATTERY_EVERY_S: f64 = 30.0;
/// Unseals on one spot (within this) before it is a no-go for the job,
/// and how wide a no-go is for the planner.
const NO_GO_AFTER: u32 = 3;
const NO_GO_SAME_M: f64 = 0.30;
const NO_GO_RADIUS_M: f64 = 0.20;

/// What the explorer needs of a body: a guarded mapping step, a blind
/// move, the newest map frame, the cliff guard's view, and a clock. The
/// real robot answers over robotd; the paper twin (a kinematic model of
/// the duck in the apartment's boxes) answers in memory, thousands of
/// runs an hour, with the same guards (`tools::plan_step`) and the same
/// explorer code.
pub trait Body {
    /// `robot.map_step`: a guarded, timed walk, then a stand.
    fn step(&mut self, args: &Value) -> Result<Value, String>;
    /// A blind timed move (no guards — the caller's risk): the robot's is
    /// `tools::internal_move`, not the callers' `robot.move` with its
    /// always-on cliff guard; the explorer judges the sensor itself.
    fn blind_move(&mut self, args: &Value) -> Result<Value, String>;
    /// A stop, now: the move command zeroed. A timed move ends without
    /// one, and robotd holds its last command to its deadman (500 ms) —
    /// after a turn in place, at set v8's 65°/s, a third of a right angle
    /// more (the twin, 2026-10-27).
    fn stop(&mut self) -> Result<(), String>;
    /// A look at the floor just ahead: the head pitched down for `secs`,
    /// so the sensor's rows land from about 0.15 m — at its walking pitch
    /// the nearest lands 0.4–0.6 m out, in a stand or walking alike — then
    /// handed back. `Err` where there is no head to pose.
    fn look_down(&mut self, secs: f64) -> Result<(), String> {
        let _ = secs;
        Err("no head to pose".into())
    }
    /// A body left sitting by a skill (robotd's policy label `sit`, not a
    /// fall): stood up with `sit_toggle`, watched until it walks or stands
    /// again. True when it rose. A job resumed after a suspension needs its
    /// legs, and a sit does not end by itself as a fall's get-up does.
    fn rise_if_sitting(&mut self) -> bool {
        false
    }
    /// The newest map frame, if any.
    fn frame(&self) -> Option<MapFrame>;
    /// Whether the map's pose can be planned on (tracking, not seated).
    fn pose_trusted(&self) -> bool;
    /// Whether the live map is frozen (robotd's maploc in `localize`
    /// mode: nothing inks, the pose is corrected against the map as
    /// saved). A journey on such a map trusts the planner, see
    /// [`Job::blind`].
    fn frozen_map(&self) -> bool {
        false
    }
    /// The cliff guard's view, if the guard is on.
    fn cliff(&self) -> Option<CliffStatus>;
    /// The battery level robotd reports (`robot.health`), when it knows.
    fn battery_percent(&mut self) -> Option<f64> {
        None
    }
    /// The clock: wall time for the robot, a virtual one for the twin.
    fn now(&self) -> Instant;
    /// Wait — really, or by advancing the virtual clock.
    fn sleep(&mut self, d: Duration);
}

impl Body for Robot {
    fn step(&mut self, args: &Value) -> Result<Value, String> {
        execute("robot.map_step", args, self)
    }
    fn blind_move(&mut self, args: &Value) -> Result<Value, String> {
        // The duck's own move: not the caller's guarded `robot.move`.
        crate::tools::internal_move(self, args)
    }
    fn stop(&mut self) -> Result<(), String> {
        use duck_ipc_proto::{Call, MoveParams};
        quack_duck::body::notify(&mut self.control, &Call::RobotMove(MoveParams { vx: 0.0, vy: 0.0, vyaw: 0.0 }))
    }
    fn rise_if_sitting(&mut self) -> bool {
        // A skill of ours: its labels are not another client's (see `others`).
        crate::others::acting(|| {
            use duck_ipc_proto::{Call, DoParams};
            let Some(cliff) = self.places.cliff.clone() else { return false };
            if cliff.snapshot().policy.as_deref() != Some("sit") {
                return false;
            }
            tracing::info!("the job resumes on a body left sitting: sit_toggle to stand it up");
            match quack_duck::body::request(&mut self.control, &Call::RobotDo(DoParams { skill: "sit_toggle".into() })) {
                Ok(r) if r.error.is_none() => {}
                Ok(r) => {
                    tracing::warn!(error = ?r.error.map(|e| e.message), "robotd refused sit_toggle to stand the duck up");
                    return false;
                }
                Err(e) => {
                    tracing::warn!(e, "sit_toggle to stand the duck up was not sent");
                    return false;
                }
            }
            let until = Instant::now() + RISE_WAIT;
            while Instant::now() < until {
                std::thread::sleep(Duration::from_millis(200));
                if cliff.snapshot().policy.as_deref().is_some_and(|l| l == "walk" || l == "stand") {
                    return true;
                }
            }
            tracing::warn!("the duck did not stand up within {:?}", RISE_WAIT);
            false
        })
    }
    fn look_down(&mut self, secs: f64) -> Result<(), String> {
        use duck_ipc_proto::{Call, HeadParams, LookParams};
        // The head of a suspended job is someone else's.
        if self.places.explore.is_suspended() {
            return Err(SUSPENDED.into());
        }
        let mut waiting = false;
        loop {
            let before = self.places.explore.head_seen();
            // The floor `LOOK_AHEAD_M` ahead, in the trunk frame (its origin is
            // about 0.12 m above the floor); robotd solves the head's IK. A
            // request, not a notification: robotd's notification path applies
            // only the continuous intents (move, head, pose, mouth) and drops
            // a `robot.look` without a word (measured on the twin, 2026-10-27:
            // the head never pitched). The answer is the joints the head was
            // sent to, and whether the point was beyond its reach.
            // The head is the navigation's own meanwhile: the mapper's sweep
            // (`mapd::sweep`), which writes it at 20 Hz, stands aside for the
            // lease and hands nothing back; a tick's margin for the hand-back.
            self.places.explore.lend_head(secs + LOOK_LEASE_MARGIN_S);
            let look = LookParams { x: LOOK_AHEAD_M, y: 0.0, z: -0.12, neck_pitch: 0.0 };
            let answer = quack_duck::body::request(&mut self.control, &Call::RobotLook(look))?;
            if let Some(e) = answer.error {
                return Err(format!("robot.look refused: {}", e.message));
            }
            let sent = answer.result.and_then(|v| serde_json::from_value::<duck_ipc_proto::LookResult>(v).ok());
            match &sent {
                Some(r) if r.clamped => tracing::info!(head = ?r.head, "map explore: the look at the floor ahead is beyond the head's reach; the nearest gaze"),
                Some(r) => tracing::debug!(head = ?r.head, "map explore: the head sent to the floor ahead"),
                None => tracing::warn!("map explore: robot.look answered without the joints"),
            }
            std::thread::sleep(Duration::from_secs_f64(secs));
            let target = sent.map(|r| r.head.head_pitch);
            if look_took(before, target, self.places.explore.head_seen()) {
                if waiting {
                    self.places.explore.resume(crate::others::HEAD);
                    tracing::info!("map explore: the head is free again; the look at the floor ahead is made");
                }
                // ... and handed back: a head left posed keeps the mapper's
                // sweep standing aside (`mapd::sweep`).
                return quack_duck::body::notify(&mut self.control, &Call::RobotHead(HeadParams::default()));
            }
            // Somebody else steers the head (a face followed, a thinking
            // pose): their next command undid the look within a tick. The
            // head is not fought for, and the step that wanted the look
            // waits for it — the job suspended meanwhile, under `head` —
            // asking again every `HEAD_RETRY`: one command, undone at once
            // while they steer, the look made once they stop. Nothing is
            // handed back: the head is theirs. The user's, 2026-12-08.
            if !waiting {
                let why = "another client steers the head: the look at the floor ahead before a step waits for it";
                self.places.explore.suspend(crate::others::HEAD, why)?;
                tracing::warn!(holder = crate::others::HEAD, why, "the head is someone else's: the job yields before the step");
                waiting = true;
            }
            let until = Instant::now() + HEAD_RETRY;
            while Instant::now() < until {
                std::thread::sleep(Duration::from_millis(100));
                if self.places.explore.stopped_while_suspended() {
                    return Err("stopped while the head was someone else's".into());
                }
            }
        }
    }
    fn frame(&self) -> Option<MapFrame> {
        let frame = self.places.map.as_ref().and_then(|m| m.snapshot().latest.clone())?;
        // The oracle (see `oracle.rs`): the true map and pose, when set.
        Some(match crate::oracle::oracle() {
            Some(o) => o.apply(frame),
            None => frame,
        })
    }
    fn pose_trusted(&self) -> bool {
        // The oracle's true pose (the twin only) is trusted while fresh,
        // unless the duck is down.
        if crate::oracle::oracle().is_some_and(|o| o.pose_fresh()) {
            return self.places.map.as_ref().is_some_and(|m| !m.snapshot().latest.as_ref().is_some_and(|f| f.seated));
        }
        self.places.map.as_ref().is_some_and(|m| m.snapshot().trusted_pose().is_some())
    }
    fn frozen_map(&self) -> bool {
        self.places.map.as_ref().is_some_and(|m| {
            let snap = m.snapshot();
            matches!(&snap.support, MapSupport::Supported { mode: Some(mode), .. } if mode == "localize")
                || snap.latest.as_ref().is_some_and(|f| f.frozen)
        })
    }
    fn cliff(&self) -> Option<CliffStatus> {
        self.places.cliff.as_ref().map(|c| c.snapshot())
    }
    fn battery_percent(&mut self) -> Option<f64> {
        let control = self.control.as_mut()?;
        let response = control.request(&duck_ipc_proto::Call::RobotHealth).ok()?;
        response.result.as_ref()?.get("battery")?.get("percent")?.as_f64()
    }
    fn now(&self) -> Instant {
        Instant::now()
    }
    fn sleep(&mut self, d: Duration) {
        std::thread::sleep(d);
    }
}
use quack_duck::gait::GaitConfig;

/// A frontier is reached within this distance of its nearest cell.
/// Close enough to the standing point: the stand there maps the frontier.
const ARRIVE_M: f64 = 0.30;

/// Stand this long between legs (a window flushes after 3 s) and this
/// long at a frontier (a full head sweep). Also the stick's stand while
/// exploring: without it (`QK_MAP_STAND_S=0`, removed 2026-09-30) the
/// position was lost after two minutes.
const LEG_STOP_S: f64 = 3.0;
/// What the gait covers per second at vx 0.3 (measured on the twin).
/// The walk's forward speed at vx 0.3 (m/s): 0.12 for alpha (see
/// `quack_duck::gait::Profile`).
fn gait_m_per_s() -> f64 {
    quack_duck::gait::numbers().m_per_s
}
/// A passage narrower than this (and wider than the body) is a doorway.
const GAP_MAX_M: f64 = 0.6;
/// The sensor lane in a doorway: the body's half-width plus two centimetres
/// (map_step uses the same when asked with `gap`).
const GAP_LANE_HALF_M: f64 = 0.115;
/// Frontiers farther than this cost more the farther they are (see
/// [`Job::local_score`]): by this share per LOCAL_M beyond; a frontier
/// under this many cells is a sliver and pays this factor, near or far.
const LOCAL_M: f64 = 2.5;
const LOCAL_SLOPE: f64 = 0.35;
const LOCAL_MIN_CELLS: usize = 12;
/// Frontiers with at least this many cells are served first, wherever
/// they are; the slivers (the reborn fragments behind furniture) only
/// when no big one remains — a duck that finished a room does not come
/// back for a fragment while another room is open (measured on the paper
/// twin with bare walls: 12 of 30 runs wandered slivers to the budget).
const BIG_FRONTIER_CELLS: usize = 20;
/// In the sliver phase — no frontier group of that size anywhere on the
/// map, reachable or not — this many rounds (legs, stands, recoveries)
/// without the map growing by [`SLIVER_GROWTH_CELLS`] free cells end the
/// job: what is left is noise the stands keep re-minting, not floor.
const SLIVER_PATIENCE: u32 = 12;
const SLIVER_GROWTH_CELLS: usize = 30;

/// The leg planner's knobs. Each is the measured default; the environment
/// can override one for a measurement run (`QK_<NAME>`), which is how the
/// automatic search on the paper twin explores them. Read at every call
/// (the daemon's environment does not change while it runs).
fn knob(name: &str, default: f64) -> f64 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}
fn lane_half_m() -> f64 {
    static V: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *V.get_or_init(|| knob("QK_LANE_HALF_M", LANE_HALF_M))
}
fn gap_lane_half_m() -> f64 {
    static V: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *V.get_or_init(|| knob("QK_GAP_LANE_HALF_M", GAP_LANE_HALF_M))
}
fn gap_max_m() -> f64 {
    static V: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *V.get_or_init(|| knob("QK_GAP_MAX_M", GAP_MAX_M))
}

const SLIVER_PENALTY: f64 = 1.5;
/// Obstacles the sensor reports within this much of the line the duck
/// would walk are in the way: half the body plus a little (the mapping
/// step uses the same lane). A ±23° cone blocked doorways from half a
/// metre away, their posts being inside it.
const LANE_HALF_M: f64 = 0.16;

/// A heading counts as open floor only with at least this much known free
/// floor along it.
const SPACE_MIN_M: f64 = 0.6;
const STUCK_MAX: u32 = 3;
/// A "sealed in" attempt counts toward [`STUCK_MAX`] only this long after
/// the previous one, or once the body has moved this far since.
const STUCK_GAP_S: f64 = 30.0;
const STUCK_MOVE_M: f64 = 0.20;
/// How many times a run may forget every local obstacle at once because
/// they, and not the map, seal the rest of the flat away (a doorpost and
/// a cabinet corner sealed a 0.42 m door from 2.4 m away in run 59;
/// the unseal recovery only forgets what is near the duck).
const GLOBAL_FORGETS_MAX: u32 = 3;
/// Obstacles recorded farther than this from the duck may be forgotten
/// to unseal the map; nearer ones are what the sensor just saw.
const FORGET_FAR_M: f64 = 1.0;
/// Played past the commanded time by this much: the gait keeps going.
const DROP_PATH_EXTRA_S: f64 = 0.7;
/// A kick or a leg is not taken toward floor the guard has not looked at
/// within its memory: the map cannot show a hole, the books can be wrong
/// or just struck, and the sensor is what is left. Wait for a frame this
/// long (the head is sweeping), then give the manoeuvre up.
const LOOK_WAIT_S: f64 = 2.0;
/// A frontier that survives a full stand at it (a window, a hole) is not
/// worth a second visit — that one, not everything near it.
const BLOCK_VISITED_M: f64 = 0.25;
/// Ask for a name only this far from every known place and earlier ask.
const ASK_MIN_M: f64 = 2.0;
/// A pose that moved more than this plus what the gait could have walked
/// since the last frame is the map moving, not the duck.
const JUMP_SLACK_M: f64 = 0.35;
/// An untrusted pose walks on (guarded) only farther than this from every
/// drop on the books — see the stable-untrusted rule in `Job::run`.
const UNTRUSTED_DROP_NEAR_M: f64 = 1.0;
/// No revisit to close a loop starts nearer a booked drop than this
/// (`QK_ANCHOR_DROP_M`, 0 for the old timing).
const ANCHOR_NOT_NEAR_DROP_DEFAULT_M: f64 = 1.0;
/// Stands in a row whose poses agree within [`SETTLED_M`] before a moved
/// map is trusted again.
const SETTLE_STANDS: u32 = 2;
const SETTLED_M: f64 = 0.15;
/// A watch job: how long the body stands still before its stand is
/// booked, and the watch's tick.
const WATCH_STILL_S: f64 = 2.0;
const WATCH_TICK: Duration = Duration::from_millis(500);
/// An untrusted pose is "stable" after this long without moving, and
/// its fit (`fit.rs`) must be under this to map on.
const STABLE_UNTRUSTED_S: f64 = 20.0;
const STABLE_UNTRUSTED_FIT_M: f64 = 0.10;
/// Map-versus-sensor agreement at stands: obstacles the sensor reports
/// within this range, in directions where the map has a wall, either sit
/// on it (within this tolerance) or beyond it. At least this many beyond,
/// and three times the ones on it, make a stand "disagreeing" (a true
/// pose still sees past a mapped wall corner here and there: with 3 and
/// half, nine false alarms in a run); this
/// many in a row earn a panorama, this many end the job as lost.
const AGREE_RANGE_M: f64 = 1.5;
const AGREE_TOL_M: f64 = 0.35;
const DISAGREE_MIN: usize = 10;
const DISTRUST_PANORAMA: u32 = 2;
const DISTRUST_FAIL: u32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Idle,
    /// A job asked for while the pose was untrusted: the duck is finding
    /// where it is first (see [`crate::relocate`]); the job starts once it
    /// has.
    Relocalizing,
    /// The homecoming's own walk-and-look search at boot (see
    /// `crate::homecoming`): the duck moves on its own, nobody asked;
    /// [`ExploreStatus::self_started`] says why.
    Searching,
    Running,
    Done,
    Stopped,
    Failed,
}

impl State {
    pub fn as_str(self) -> &'static str {
        match self {
            State::Idle => "idle",
            State::Relocalizing => "relocalizing",
            State::Searching => "searching",
            State::Running => "running",
            State::Done => "done",
            State::Stopped => "stopped",
            State::Failed => "failed",
        }
    }
}

/// A "where are we?" the voice side should ask.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Question {
    pub pose: (f64, f64, f64),
    pub since: Instant,
}

#[derive(Debug, Clone)]
pub struct ExploreStatus {
    /// The map's exploration so far, session after session (see
    /// `ExploreHandle::end_session`), as the ground book keeps it.
    pub progress: Option<Value>,
    pub state: State,
    pub reason: Option<String>,
    pub started: Option<Instant>,
    pub finished: Option<Instant>,
    pub legs: u32,
    pub refusals: u32,
    pub frontiers_left: usize,
    pub target: Option<(f64, f64)>,
    pub target_distance_m: Option<f64>,
    pub visited: u32,
    /// Obstacles the sensor met that the map has not inked.
    pub local_obstacles: usize,
    /// Their world coordinates and radii, for the record.
    pub local: Vec<((f64, f64), f64)>,
    /// Where the body has been (see `Job::trail`): the next job inherits it.
    pub trail: Vec<(f64, f64)>,
    /// The map's lanes from the ground book (`ExploreHandle::map_named`):
    /// passable to the planner, but not a place this body has stood —
    /// merged into the trail they struck every rim point the guard
    /// re-booked (rim2, 2026-09-17: twelve of thirteen, by lane points
    /// 10–15 cm from them), so the book could never regain its rim.
    pub lanes: Vec<(f64, f64)>,
    /// Part of the trail was walked blind (a journey on a frozen map, no
    /// guard on the legs): it strikes no drop and lays no lane. Standing
    /// "there" proves nothing when nothing looked, and the pose while
    /// walking is 10–17 cm out (tour2, 2026-09-16: the west rim of the
    /// stairwell — eight drops — struck in seven seconds by a body truly
    /// 9–17 cm from the rim, believed on it).
    pub blind: bool,
    /// The route planned on the last pass, the point the current leg aims
    /// at and the journey's goal — for an overlay to draw where the duck
    /// thinks it will pass, beside where it really does.
    pub route: Vec<(f64, f64)>,
    /// Dijkstra's own route before it was pulled taut, for the overlay.
    pub route_raw: Vec<(f64, f64)>,
    pub aim: Option<(f64, f64)>,
    pub goal: Option<(f64, f64)>,
    /// The trusted floor's cells (5 cm), for an overlay to draw.
    pub trusted: Vec<(f64, f64)>,
    /// The pose's fit at the last stand (see `fit.rs`): median metres
    /// from the seen obstacles to the mapped walls, matched, judged.
    pub fit: Option<(f64, usize, usize)>,
    pub pending_question: Option<Question>,
    pub questions_asked: u32,
    /// The duck moves on its own and why — the homecoming's search or
    /// exploration, the relocalization before a job — not a job somebody
    /// asked for as such (the user's, 2026-10-02: allowed, but said, and
    /// stoppable). `None` for a job asked for, and when nothing moves.
    pub self_started: Option<String>,
    /// The user stopped the duck (see [`ExploreHandle::user_stop`]): nothing
    /// starts moving it on its own again in this power-on until a job is
    /// asked for. Filled in by [`ExploreHandle::status`].
    pub stopped_by_user: bool,
    /// A running job something else holds still (see
    /// [`ExploreHandle::suspend`]): who and why, and since how long.
    /// Filled in by [`ExploreHandle::status`].
    pub suspended: Option<(Vec<(String, String)>, f64)>,
}

/// What `explore.reason` says once the user stopped the duck's own motion.
pub const STOPPED_BY_USER: &str = "stopped by the user; not searching again until asked";

impl Default for ExploreStatus {
    fn default() -> Self {
        Self {
            progress: None,
            state: State::Idle,
            reason: None,
            started: None,
            finished: None,
            legs: 0,
            refusals: 0,
            frontiers_left: 0,
            target: None,
            target_distance_m: None,
            visited: 0,
            local_obstacles: 0,
            local: Vec::new(),
            trail: Vec::new(),
            lanes: Vec::new(),
            blind: false,
            route: Vec::new(),
            route_raw: Vec::new(),
            trusted: Vec::new(),
            fit: None,
            aim: None,
            goal: None,
            pending_question: None,
            questions_asked: 0,
            self_started: None,
            stopped_by_user: false,
            suspended: None,
        }
    }
}

impl ExploreStatus {
    /// Reset for a new job, handing back what outlives the old one: the
    /// drops on the books — the map cannot show a stairwell, and a job
    /// that starts with none walked into one on its first passage (run
    /// 67, second segment) — and the walked trail, so the doors it walked
    /// through stay doors. Both are read BEFORE the reset: read after it
    /// they were always empty, every job started blind, and the hole
    /// booked twelve times on the way to the living room was gone on the
    /// way to the bathroom (fresh1, 2026-09-15 — the duck fell in).
    fn begin_job(s: &mut ExploreStatus) -> (Vec<ExtraWall>, Vec<(f64, f64)>) {
        let drops: Vec<ExtraWall> = s.local.iter().copied().filter(|(_, r)| *r >= DROP_RADIUS_M).collect();
        let trail = s.trail.clone();
        *s = ExploreStatus {
            state: State::Running,
            started: Some(Instant::now()),
            local: drops.clone(),
            trail: trail.clone(),
            lanes: s.lanes.clone(),
            blind: s.blind,
            // The map's progress is the map's, not the job's: reset here, a
            // map declared complete was complete no more after one go_to,
            // and "explore" set out again.
            progress: s.progress.clone(),
            ..ExploreStatus::default()
        };
        (drops, trail)
    }

    pub fn to_json(&self) -> Value {
        let elapsed = self.started.map(|s| {
            self.finished
                .unwrap_or_else(Instant::now)
                .duration_since(s)
                .as_secs()
        });
        // A suspended job is still the job (its thread waits, the
        // frontiers and the books it holds stay): said as "suspended" to
        // the callers, "running" inside.
        let state = match (&self.suspended, self.state) {
            (Some(_), State::Running | State::Relocalizing | State::Searching) => "suspended",
            _ => self.state.as_str(),
        };
        json!({
            "state": state,
            "reason": self.reason.as_ref().or(self.self_started.as_ref()),
            "elapsed_s": elapsed,
            "legs": self.legs,
            "refusals": self.refusals,
            "frontiers_left": self.frontiers_left,
            "target": self.target.map(|(x, y)| json!({"x": round2(x), "y": round2(y)})),
            "target_distance_m": self.target_distance_m.map(round2),
            "frontiers_visited": self.visited,
            "local_obstacles": self.local_obstacles,
            "local": self.local.iter().map(|((x, y), r)| json!([round2(*x), round2(*y), round2(*r)])).collect::<Vec<_>>(),
            "route": self.route.iter().map(|(x, y)| json!([round2(*x), round2(*y)])).collect::<Vec<_>>(),
            "route_raw": self.route_raw.iter().map(|(x, y)| json!([round2(*x), round2(*y)])).collect::<Vec<_>>(),
            "trusted": self.trusted.iter().map(|(x, y)| json!([round2(*x), round2(*y)])).collect::<Vec<_>>(),
            "fit": self.fit.map(|(m, a, b)| json!({"m": (m * 1000.0).round() / 1000.0, "matched": a, "judged": b})),
            "aim": self.aim.map(|(x, y)| json!([round2(x), round2(y)])),
            "goal": self.goal.map(|(x, y)| json!([round2(x), round2(y)])),
            "question_pending": self.pending_question.is_some(),
            "progress": self.progress,
            // The duck moves on its own (the homecoming, a relocalization):
            // why, in `reason` while the job has no reason of its own.
            "self_started": self.self_started.is_some(),
            "stopped_by_user": self.stopped_by_user,
            "suspended": self.suspended.as_ref().map(|(by, for_s)| json!({
                "by": by.iter().map(|(who, why)| json!({"holder": who, "why": why})).collect::<Vec<_>>(),
                "for_s": (for_s * 10.0).round() / 10.0,
            })),
        })
    }
}

/// The job's handle: shared status, a stop flag, and the one place the
/// voice side takes a pending question from.
#[derive(Clone, Default)]
pub struct ExploreHandle {
    status: Arc<Mutex<ExploreStatus>>,
    /// The session the running job is, when it is one (see [`Session`]).
    session: Arc<Mutex<Option<Session>>>,
    stop: Arc<AtomicBool>,
    /// The ground book: the drops on the books, kept on disk per saved
    /// map (see [`ExploreHandle::map_named`]).
    ground: Arc<Mutex<Ground>>,
    /// The names a session saved the live map under, for the places
    /// registry to hear: the job saves from its own thread, which cannot
    /// reach the registry ([`ExploreHandle::take_saved`]).
    saved: Arc<Mutex<Vec<String>>>,
    /// Where a job asked for on an untrusted pose goes first (see
    /// [`crate::relocate`]); none on a job's own idle handle.
    relocator: Arc<Mutex<Option<std::sync::mpsc::Sender<crate::relocate::Request>>>>,
    /// The user stopped the duck: nothing self-started moves it until a job
    /// is asked for (see [`ExploreHandle::user_stop`]). Shared with the
    /// jobs' own handles, so a leg in flight sees it.
    held: Arc<AtomicBool>,
    /// Until when the head is the navigation's own — a look at the floor
    /// ahead ([`Body::look_down`]): the mapper's sweep, which writes the
    /// head at 20 Hz and would win the slot back within a tick, stands
    /// aside meanwhile ([`ExploreHandle::lend_head`]). Shared with the
    /// jobs' own handles, which make the looks.
    head_lent: Arc<Mutex<Option<Instant>>>,
    /// The head as robotd last published it (`robot.state.head`, set by
    /// [`crate::others`]), and when: a look at the floor ahead reads
    /// whether it took the head ([`ExploreHandle::head_seen`]). Shared
    /// with the jobs' own handles, which make the looks.
    head_seen: Arc<Mutex<Option<HeadSeen>>>,
    /// The duck's own motion a caller's move halted before it could take
    /// the robot (see [`ExploreHandle::halt_own`]): what it was.
    halted: Arc<Mutex<Option<String>>>,
    /// Something moved when [`ExploreHandle::halt`] held it: the stop's
    /// answer says so even when the motion has wound down by then.
    halted_busy: Arc<AtomicBool>,
    /// Who holds the running job still (see [`ExploreHandle::suspend`]).
    /// Shared with the job's own handle, so a leg in flight sees it.
    suspension: Arc<Mutex<Suspension>>,
    /// A running job's own handle ([`ExploreHandle::child`]): its moves are
    /// the job's, not a caller's.
    child: bool,
}

/// A running job held still: navigation is the lowest layer of the duck
/// (the user's, 2026-12-04) — a skill, a person's game, a gamepad, another
/// daemon's interaction take the body, and the job waits, then goes on
/// from wherever the duck then stands.
#[derive(Default)]
struct Suspension {
    /// Who holds it, and why; the job resumes once none does.
    holders: Vec<(String, String)>,
    /// Since when, while held.
    since: Option<Instant>,
    /// The time held, every suspension of this job summed: the job's
    /// budgets are its walking time, not the time it waited.
    total: Duration,
    /// How many suspensions ended: the job replans after each.
    ended: u32,
    /// The last one ended by a stop, not a resume: the job ends too.
    stopped: bool,
    /// A suspension ended and the body may have been left sitting: the
    /// job's next leg stands it up first, wherever in a step it resumes.
    rise_owed: bool,
}

/// How long a body stood up after a sit has to walk or stand again
/// ([`Body::rise_if_sitting`]); robotd's rise takes about 2–3 s.
const RISE_WAIT: Duration = Duration::from_secs(10);

/// What a leg of a suspended job answers: it did not walk, or stopped at
/// once; the job replans from where the duck stands once resumed.
/// How often a look kept from the head by somebody else's steering asks
/// for it again: one command each time, undone within a tick while they
/// steer; the same quiet a holder of the legs or a skill gets.
const HEAD_RETRY: Duration = Duration::from_secs(3);

/// Whether a look took the head: robotd's published head pitch went at
/// least half way from `before` to the look's `target`. Robotd slews the
/// slot (about 0.3 s to the target on the twin, 2026-12-08) and its own
/// look-around fades out over 1.5 s on the other axes, never on the pitch
/// a look sets; somebody steering the head at 20 Hz leaves it at theirs.
/// Unknown — no stream, a look that barely moves the pitch — took.
fn look_took(before: Option<[f64; 4]>, target: Option<f64>, after: Option<[f64; 4]>) -> bool {
    let (Some(target), Some(after)) = (target, after) else { return true };
    let from = before.map_or(0.0, |h| h[1]);
    let way = target - from;
    if way.abs() < 0.1 {
        return true;
    }
    (after[1] - from) / way >= 0.5
}

/// A published head (neck pitch, head pitch, yaw, roll) and when.
type HeadSeen = ([f64; 4], Instant);

/// A published head older than this says nothing about now.
const HEAD_SEEN_FRESH: Duration = Duration::from_millis(500);

pub const SUSPENDED: &str = "suspended: the leg was left; the job goes on from where the duck stands once resumed";

/// Where the drops of each saved map are kept, and which map is live.
/// A map from the library shows floor where the stairwell is — the
/// mapper cannot see a hole — and a fresh boot on it planned its first
/// route straight through the hole, the books being empty until the
/// sensor refused there again (house1, 2026-09-15). So the books outlive
/// the process: written under the map's name when a job ends or the map
/// is saved, read back when that map is loaded or adopted.
#[derive(Default)]
struct Ground {
    path: Option<std::path::PathBuf>,
    map: Option<String>,
    /// The live map is the boot's search on a fresh map, not the house:
    /// nothing is saved or declared under the house's name until a saved
    /// map is adopted (see [`ExploreHandle::map_searching`]).
    searching: bool,
}

impl ExploreHandle {
    pub fn new() -> Self {
        Self::default()
    }

    /// The oracle's book (`QK_ORACLE_BOOK`, the twin only): the true rims
    /// on the books from the start.
    pub fn with_oracle_book(self) -> Self {
        if let Some(drops) = crate::oracle::book(DROP_RADIUS_M) {
            self.update(|s| s.local = drops);
        }
        self
    }

    /// Keep the ground book beside the places registry: `ground.json`.
    pub fn with_ground(self, places_path: &str) -> Self {
        let path = std::path::Path::new(places_path).with_file_name("ground.json");
        self.ground.lock().expect("ground poisoned").path = Some(path);
        self
    }

    fn ground_file(&self) -> serde_json::Map<String, Value> {
        let path = self.ground.lock().expect("ground poisoned").path.clone();
        path.and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|t| serde_json::from_str::<Value>(&t).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default()
    }

    fn write_ground_file(&self, file: serde_json::Map<String, Value>) {
        let Some(path) = self.ground.lock().expect("ground poisoned").path.clone() else { return };
        if let Err(e) = std::fs::write(&path, serde_json::to_string_pretty(&Value::Object(file)).unwrap_or_default()) {
            tracing::warn!(error = %e, path = %path.display(), "map explore: the ground book could not be written");
        }
    }

    /// The user says the exploration is complete (`robot.map_explore`
    /// `complete`): the map `name` is declared done whatever its share —
    /// the share is kept beside the verdict — and nothing explores it
    /// again unless a new map is asked for.
    pub fn declare_done(&self, name: &str, percent: f64) -> Value {
        let mut file = self.ground_file();
        let mut progress = file.get(&format!("{name}.progress")).cloned().unwrap_or(json!({}));
        progress["done"] = json!(true);
        progress["declared_by_user"] = json!(true);
        progress["percent"] = json!(percent.round());
        file.insert(format!("{name}.progress"), progress.clone());
        self.write_ground_file(file);
        self.name_live_map(name);
        self.update(|s| s.progress = Some(progress.clone()));
        tracing::info!(map = name, percent = format!("{percent:.0}"), "map explore: the user declares the exploration complete");
        progress
    }

    /// The name of the map whose books are on the books now, if any.
    pub fn map_name(&self) -> Option<String> {
        self.ground.lock().expect("ground poisoned").map.clone()
    }

    /// The boot could not find itself on the saved map and wiped the live
    /// one to search from nothing: the live map is no house's until a saved
    /// map is adopted (`map_named`). Its books and trail are the search's;
    /// the saved map's stay on disk.
    pub fn map_searching(&self) {
        {
            let mut g = self.ground.lock().expect("ground poisoned");
            g.map = None;
            g.searching = true;
        }
        let mut s = self.status.lock().expect("explore status poisoned");
        s.local.clear();
        s.trail.clear();
        s.lanes.clear();
        s.progress = None;
        s.blind = false;
    }

    /// Whether the live map is the boot's search (see `map_searching`).
    pub fn searching(&self) -> bool {
        self.ground.lock().expect("ground poisoned").searching
    }

    /// A new exploration of `name` from nothing (`robot.map_explore`
    /// `fresh`): the books, the trail and the progress go; the saved map
    /// and its book stay on disk until the new session saves over them.
    pub fn fresh_map(&self, name: &str) {
        let mut file = self.ground_file();
        file.remove(&format!("{name}.progress"));
        self.write_ground_file(file);
        {
            let mut g = self.ground.lock().expect("ground poisoned");
            g.map = None;
            g.searching = false;
        }
        let mut s = self.status.lock().expect("explore status poisoned");
        s.local.clear();
        s.trail.clear();
        s.lanes.clear();
        s.progress = None;
        s.blind = false;
    }

    /// The saved map `name` is the live one now: its drops come onto the
    /// books, whatever was there goes (it named places on another map),
    /// and the trail with it.
    pub fn map_named(&self, name: &str) {
        let drops: Vec<((f64, f64), f64)> = self
            .ground_file()
            .get(name)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|p| {
                        let v = p.as_array()?;
                        Some(((v.first()?.as_f64()?, v.get(1)?.as_f64()?), v.get(2)?.as_f64()?))
                    })
                    .collect()
            })
            .unwrap_or_default();
        // A drop's radius is DROP_RADIUS_M; wider ones are obstacles an old
        // rule booked a centimetre too wide and so saved as drops (the low
        // thing pushed ahead by the explorer's old legs, 2026-09-23). They
        // are not drops: left out.
        let before = drops.len();
        let drops: Vec<((f64, f64), f64)> = drops.into_iter().filter(|(_, r)| *r <= DROP_RADIUS_M + 0.005).collect();
        if drops.len() < before {
            tracing::info!(map = name, left_out = before - drops.len(), "map explore: obstacles saved as drops by the old rule; left out of the books");
        }
        // The passages walked on this map: trail points beside its drops,
        // kept as lanes — cells the body stood on, passable to the planner
        // whatever the margins say. A 0.54 m passage with a 0.25 m drop
        // margin has four centimetres of slack and a rim booked five
        // centimetres inside seals it for the planner though the passage
        // law walks it fine (loc5, 2026-09-16); once walked, it stays open.
        let lanes: Vec<(f64, f64)> = self
            .ground_file()
            .get(&format!("{name}.lanes"))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|p| {
                        let v = p.as_array()?;
                        Some((v.first()?.as_f64()?, v.get(1)?.as_f64()?))
                    })
                    .collect()
            })
            .unwrap_or_default();
        {
            let mut g = self.ground.lock().expect("ground poisoned");
            g.map = Some(name.to_string());
            g.searching = false;
        }
        let mut s = self.status.lock().expect("explore status poisoned");
        tracing::info!(map = name, drops = drops.len(), lanes = lanes.len(), "map explore: the ground book for this map is on the books");
        s.local = drops;
        s.trail.clear();
        s.lanes = lanes;
        s.progress = self.ground_file().get(&format!("{name}.progress")).cloned();
        s.blind = false;
    }

    /// The live map has this name now (`robot.map_save`): the books stay
    /// as they are, they are its.
    pub fn name_live_map(&self, name: &str) {
        self.ground.lock().expect("ground poisoned").map = Some(name.to_string());
    }

    /// Write the drops on the books under the live map's name.
    pub fn keep_ground(&self) {
        let (path, map) = {
            let g = self.ground.lock().expect("ground poisoned");
            (g.path.clone(), g.map.clone())
        };
        let (Some(path), Some(map)) = (path, map) else { return };
        // Struck against the whole trail, not the one stand: a rim point
        // the body has since walked past within STRIKE_M was booked
        // wrong, and kept it would seal the passage for every boot to
        // come (full2, 2026-09-15: 48 drops back on the books, the first
        // route 10.8 m round the house for a 1.75 m goal).
        let status = self.status();
        // A blind trail (see `ExploreStatus::blind`) strikes nothing.
        let trail: &[(f64, f64)] = if status.blind { &[] } else { &status.trail };
        let drops: Vec<Value> = status
            .local
            .iter()
            .filter(|(_, r)| *r >= DROP_RADIUS_M)
            .filter(|(p, _)| !trail.iter().any(|t| dist2(*t, *p) < STRIKE_M))
            .map(|((x, y), r)| json!([round2(*x), round2(*y), round2(*r)]))
            .collect();
        // The lanes: every trail point within LANE_KEEP_M of a kept drop,
        // merged with the ones already in the book (walked on an earlier
        // day), deduplicated to the trail's own step.
        let kept: Vec<(f64, f64)> = drops
            .iter()
            .filter_map(|d| Some((d.get(0)?.as_f64()?, d.get(1)?.as_f64()?)))
            .collect();
        let mut lanes: Vec<(f64, f64)> = self
            .ground_file()
            .get(&format!("{map}.lanes"))
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|p| {
                        let v = p.as_array()?;
                        Some((v.first()?.as_f64()?, v.get(1)?.as_f64()?))
                    })
                    .collect()
            })
            .unwrap_or_default();
        for t in trail.iter().filter(|t| kept.iter().any(|d| dist2(*d, **t) < LANE_KEEP_M)) {
            if !lanes.iter().any(|l| dist2(*l, *t) < TRAIL_STEP_M * 0.5) {
                lanes.push(*t);
            }
        }
        let n_lanes = lanes.len();
        let mut file = self.ground_file();
        let n = drops.len();
        file.insert(map.clone(), Value::Array(drops));
        file.insert(
            format!("{map}.lanes"),
            Value::Array(lanes.iter().map(|(x, y)| json!([round2(*x), round2(*y)])).collect()),
        );
        match std::fs::write(&path, serde_json::to_string_pretty(&Value::Object(file)).unwrap_or_default()) {
            Ok(()) => tracing::info!(map, drops = n, lanes = n_lanes, path = %path.display(), "map explore: ground book kept"),
            Err(e) => tracing::warn!(error = %e, path = %path.display(), "map explore: the ground book could not be written"),
        }
    }

    /// The names sessions saved the live map under since the last call.
    pub fn take_saved(&self) -> Vec<String> {
        std::mem::take(&mut *self.saved.lock().expect("saved poisoned"))
    }

    pub fn status(&self) -> ExploreStatus {
        let mut s = self.status.lock().expect("explore status poisoned").clone();
        s.stopped_by_user = self.held();
        let sus = self.suspension.lock().expect("suspension poisoned");
        s.suspended = sus.since.map(|t| (sus.holders.clone(), t.elapsed().as_secs_f64()));
        s
    }

    pub fn running(&self) -> bool {
        self.status().state == State::Running
    }

    /// A job runs, or is finding the pose before it does.
    pub fn busy(&self) -> bool {
        matches!(self.status().state, State::Running | State::Relocalizing | State::Searching)
    }

    /// The head is the navigation's own for `secs` — a look at the floor
    /// ahead ([`Body::look_down`]). The mapper's sweep stands aside and
    /// hands nothing back meanwhile; the look hands the head back itself.
    pub fn lend_head(&self, secs: f64) {
        *self.head_lent.lock().expect("head lease poisoned") = Some(Instant::now() + Duration::from_secs_f64(secs));
    }

    /// Whether a look holds the head right now (see [`ExploreHandle::lend_head`]).
    pub fn head_lent(&self) -> bool {
        self.head_lent.lock().expect("head lease poisoned").is_some_and(|until| until > Instant::now())
    }

    /// The head robotd publishes now (neck pitch, head pitch, yaw, roll).
    pub fn set_head_seen(&self, head: [f64; 4]) {
        *self.head_seen.lock().expect("head seen poisoned") = Some((head, Instant::now()));
    }

    /// The head robotd published last, if within [`HEAD_SEEN_FRESH`].
    pub fn head_seen(&self) -> Option<[f64; 4]> {
        self.head_seen.lock().expect("head seen poisoned").filter(|(_, at)| at.elapsed() <= HEAD_SEEN_FRESH).map(|(h, _)| h)
    }

    /// A running job's own handle: idle (its steps are not refused as
    /// "somebody else drives"), the user's stop shared.
    pub fn child(&self) -> Self {
        Self {
            held: self.held.clone(),
            head_lent: self.head_lent.clone(),
            head_seen: self.head_seen.clone(),
            suspension: self.suspension.clone(),
            child: true,
            ..Self::default()
        }
    }

    /// Whether this is a job's own handle (see [`ExploreHandle::child`]).
    pub fn is_child(&self) -> bool {
        self.child
    }

    /// The user stopped the duck, and has asked for nothing since.
    pub fn held(&self) -> bool {
        self.held.load(Ordering::Relaxed)
    }

    /// The duck is moving on its own, and why (see
    /// [`ExploreStatus::self_started`]): `Some` only while it moves.
    pub fn self_started(&self) -> Option<String> {
        let s = self.status.lock().expect("explore status poisoned");
        matches!(s.state, State::Running | State::Relocalizing | State::Searching).then(|| s.self_started.clone()).flatten()
    }

    /// The job just started is the duck's own, not one asked for: said in
    /// the status and, once, in the log at warn.
    pub fn self_start(&self, why: &str) {
        self.update(|s| s.self_started = Some(why.to_string()));
        tracing::warn!(why, "the duck is moving on its own — {why}; robot.go_to {{\"stop\": true}} stops it");
    }

    /// The homecoming's walk-and-look search begins: `explore.state`
    /// "searching", the reason beside it. Nothing of the job before is
    /// reset (the books and the trail are the house's).
    pub fn search_began(&self, why: &str) {
        {
            let mut s = self.status.lock().expect("explore status poisoned");
            if matches!(s.state, State::Running | State::Relocalizing) {
                return;
            }
            s.state = State::Searching;
            s.reason = Some(why.to_string());
            s.started = Some(Instant::now());
            s.finished = None;
        }
        self.self_start(why);
    }

    /// The search is over: found or not, back to idle — or stopped, when
    /// the user stopped it.
    pub fn search_ended(&self, found: bool) {
        let mut s = self.status.lock().expect("explore status poisoned");
        if s.state != State::Searching {
            return;
        }
        s.self_started = None;
        s.finished = Some(Instant::now());
        if self.held() {
            s.state = State::Stopped;
            s.reason = Some(STOPPED_BY_USER.into());
        } else {
            s.state = State::Idle;
            s.reason = Some(if found { "found where it is" } else { "the search ended without finding where it is" }.into());
        }
    }

    /// The user's stop (`robot.go_to` or `robot.map_explore` with
    /// `stop`, quack-control's STOP; or a move of their own while the duck
    /// moves on its own): whatever job runs stops, a leg in flight at once,
    /// and nothing self-started — the homecoming's search or exploration —
    /// starts again until a job is asked for. True when something was
    /// moving.
    pub fn user_stop(&self) -> bool {
        self.stop.store(true, Ordering::Relaxed);
        self.held.store(true, Ordering::Relaxed);
        self.end_suspension_by_stop();
        let mut s = self.status.lock().expect("explore status poisoned");
        let moving = matches!(s.state, State::Running | State::Relocalizing | State::Searching);
        let busy = self.halted_busy.swap(false, Ordering::Relaxed) || moving;
        let was = s.self_started.clone().filter(|_| moving).or_else(|| self.halted.lock().expect("halted poisoned").clone());
        if busy && let Some(why) = was {
            tracing::warn!(was = why.as_str(), "the duck's own motion is {STOPPED_BY_USER}");
        }
        if s.state == State::Searching {
            s.state = State::Stopped;
            s.reason = Some(STOPPED_BY_USER.into());
            s.self_started = None;
            s.finished = Some(Instant::now());
        }
        busy
    }

    /// The user asked for a job: the hold of their last stop is over.
    pub fn user_asks(&self) {
        self.held.store(false, Ordering::Relaxed);
        self.halted_busy.store(false, Ordering::Relaxed);
        *self.halted.lock().expect("halted poisoned") = None;
    }

    /// A caller's move arrives while the duck moves on its own: the hold is
    /// set at once — the leg in flight ends, the stand is cut short — so the
    /// caller does not wait for the step the duck's own motion is in to
    /// end. What was halted is kept for the move's answer
    /// ([`ExploreHandle::take_halted`]). None when nothing moved on its own.
    pub fn halt_own(&self) -> Option<String> {
        // Suspended, the body is already the caller's: a move by hand is
        // obeyed and the duck's own motion waits, it is not stopped.
        if self.is_suspended() {
            return None;
        }
        self.self_started()?;
        self.halt()
    }

    /// The user's stop, at once: the hold set, a leg in flight ends within
    /// a tick, and what moved is remembered for the answer the stop gives
    /// once it has the robot ([`ExploreHandle::user_stop`]). Returns what
    /// moved on its own, if anything did.
    pub fn halt(&self) -> Option<String> {
        let (busy, why) = (self.busy(), self.self_started());
        self.stop.store(true, Ordering::Relaxed);
        self.held.store(true, Ordering::Relaxed);
        self.end_suspension_by_stop();
        if busy {
            self.halted_busy.store(true, Ordering::Relaxed);
        }
        *self.halted.lock().expect("halted poisoned") = why.clone();
        why
    }

    /// What [`ExploreHandle::halt_own`] halted, once.
    pub fn take_halted(&self) -> Option<String> {
        self.halted.lock().expect("halted poisoned").take()
    }

    /// Was a stop asked for since the last job began?
    pub fn stop_requested(&self) -> bool {
        self.stop.load(Ordering::Relaxed)
    }

    /// Where jobs asked for on an untrusted pose go (quack-navd's
    /// relocator thread).
    pub fn set_relocator(&self, tx: std::sync::mpsc::Sender<crate::relocate::Request>) {
        *self.relocator.lock().expect("relocator poisoned") = Some(tx);
    }

    /// Hand a job to the relocator: the status says the duck is finding
    /// where it is, the job's goal (if any) beside it. Refused while a job
    /// runs, and where there is no relocator.
    pub fn relocalize_then(&self, request: crate::relocate::Request) -> Result<(), String> {
        let tx = self.relocator.lock().expect("relocator poisoned").clone().ok_or_else(|| {
            "the duck may have been moved and is not sure where it is; nothing here can find it (no relocator)".to_string()
        })?;
        {
            let mut s = self.status.lock().expect("explore status poisoned");
            if matches!(s.state, State::Running | State::Relocalizing | State::Searching) {
                return Err("the duck is already on its way (or exploring, or finding where it is): stop that first".into());
            }
            let _ = ExploreStatus::begin_job(&mut s);
            s.state = State::Relocalizing;
            s.reason = Some(crate::relocate::REASON.into());
            s.goal = request.goal;
        }
        // The walk-and-look is the duck's own motion: said, and stoppable.
        self.self_start(crate::relocate::REASON);
        self.stop.store(false, Ordering::Relaxed);
        tx.send(request).map_err(|_| {
            self.finish(State::Failed, "the relocator is not running".into());
            "the relocator is not running".to_string()
        })
    }

    /// The relocalization is over: confirmed, the status goes back to idle
    /// for the job to start; otherwise it ends the job as `state`.
    pub fn relocalized(&self, outcome: Result<(), (State, String)>) {
        match outcome {
            Ok(()) => {
                let mut s = self.status.lock().expect("explore status poisoned");
                if s.state == State::Relocalizing {
                    s.state = State::Idle;
                    s.reason = Some("the pose is confirmed; the job starts".into());
                }
            }
            Err((state, reason)) => self.finish(state, reason),
        }
    }

    pub fn request_stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
        self.end_suspension_by_stop();
    }

    /// Hold the running job still for `holder`, because `why`: a leg in
    /// flight ends within a tick (one zero twist), none starts, the
    /// mapper's sweep leaves the head; the job's thread waits with all it
    /// knows. Several may hold it at once; it resumes when the last lets
    /// go ([`ExploreHandle::resume`]). A running job — a journey or an
    /// exploration — and the duck finding itself on its own: the
    /// homecoming's search at boot and the relocalization before a job.
    /// Those wait between their steps and go on searching afterwards, their
    /// time stretched by the time held (a pad that drove the duck meanwhile
    /// is a carry like any other: the search does not assume it is where
    /// it was). The user's, 2026-12-07. `Ok(true)` when this holder is new.
    pub fn suspend(&self, holder: &str, why: &str) -> Result<bool, String> {
        // A job's own handle exists only while its job runs.
        let state = self.status.lock().expect("explore status poisoned").state;
        if !self.child && !matches!(state, State::Running | State::Relocalizing | State::Searching) {
            return Err("no job runs and the duck is not searching: nothing to suspend".into());
        }
        let mut s = self.suspension.lock().expect("suspension poisoned");
        if let Some(h) = s.holders.iter_mut().find(|(who, _)| who == holder) {
            h.1 = why.to_string();
            return Ok(false);
        }
        s.holders.push((holder.to_string(), why.to_string()));
        if s.since.is_none() {
            s.since = Some(Instant::now());
            s.stopped = false;
            tracing::info!(holder, why, "the job is suspended: the body is someone else's for now");
        } else {
            tracing::info!(holder, why, held_by = s.holders.len(), "the job stays suspended, one more holder");
        }
        Ok(true)
    }

    /// `holder` lets the job go: it resumes once nobody holds it. True
    /// when `holder` held it.
    pub fn resume(&self, holder: &str) -> bool {
        let mut s = self.suspension.lock().expect("suspension poisoned");
        let before = s.holders.len();
        s.holders.retain(|(who, _)| who != holder);
        if s.holders.len() == before {
            return false;
        }
        if s.holders.is_empty()
            && let Some(t) = s.since.take()
        {
            s.total += t.elapsed();
            s.ended += 1;
            s.rise_owed = true;
            tracing::info!(holder, held_s = format!("{:.1}", t.elapsed().as_secs_f64()), "the job resumes from where the duck stands");
        }
        true
    }

    /// A suspension ended since the last ask: stand a sitting body up
    /// before the job's next leg (once).
    pub fn take_rise_owed(&self) -> bool {
        std::mem::take(&mut self.suspension.lock().expect("suspension poisoned").rise_owed)
    }

    /// A stop while suspended: the holders forgotten, the job ends.
    fn end_suspension_by_stop(&self) {
        let mut s = self.suspension.lock().expect("suspension poisoned");
        s.holders.clear();
        if let Some(t) = s.since.take() {
            s.total += t.elapsed();
            s.ended += 1;
            s.stopped = true;
        }
    }

    /// A job marked running with no thread, for the tests of what a
    /// suspension does to the legs.
    #[cfg(test)]
    pub fn running_for_test(&self) {
        self.update(|s| s.state = State::Running);
    }

    /// Whether the job is held still right now.
    /// `holder` holds the job suspended now.
    pub fn holds(&self, holder: &str) -> bool {
        self.suspension.lock().expect("suspension poisoned").holders.iter().any(|(who, _)| who == holder)
    }

    pub fn is_suspended(&self) -> bool {
        self.suspension.lock().expect("suspension poisoned").since.is_some()
    }

    /// How many suspensions ended, and the time they held the job: a job
    /// compares them with what it saw last to replan and to stretch its
    /// budgets ([`Job::after_suspension`]).
    pub fn suspensions(&self) -> (u32, Duration) {
        let s = self.suspension.lock().expect("suspension poisoned");
        (s.ended, s.total)
    }

    /// The time held so far, the suspension under way included: a search
    /// stretches its deadline by what this grew while it ran.
    pub fn held_so_far(&self) -> Duration {
        let s = self.suspension.lock().expect("suspension poisoned");
        s.total + s.since.map_or(Duration::ZERO, |t| t.elapsed())
    }

    /// The user stopped the duck, or a stop ended the suspension: whoever
    /// waits inside one gives up.
    pub fn stopped_while_suspended(&self) -> bool {
        if self.held() {
            return true;
        }
        let s = self.suspension.lock().expect("suspension poisoned");
        s.since.is_none() && s.stopped
    }

    /// A leg of the job's, about to walk or cut short: while the job is
    /// suspended, wait (`sleep`), then `Err` — [`SUSPENDED`] once resumed,
    /// the user's hold or a stop's word when that ended it. `Ok(())` when
    /// nothing holds it.
    pub fn wait_out_suspension(&self, mut sleep: impl FnMut(Duration)) -> Result<(), String> {
        if !self.is_suspended() {
            return Ok(());
        }
        loop {
            if self.held() {
                return Err("stopped by the user while suspended".into());
            }
            {
                let s = self.suspension.lock().expect("suspension poisoned");
                if s.since.is_none() {
                    return Err(if s.stopped { "stopped while suspended".into() } else { SUSPENDED.into() });
                }
            }
            sleep(Duration::from_millis(100));
        }
    }

    /// The pending question, cleared — whoever takes it asks it.
    pub fn take_question(&self) -> Option<Question> {
        let mut s = self.status.lock().expect("explore status poisoned");
        let q = s.pending_question.take();
        if q.is_some() {
            s.questions_asked += 1;
        }
        q
    }

    /// Start the job. `known` are the places already named (so the duck
    /// does not ask again for them); `max_s` bounds the run; `ask` says
    /// whether to leave questions at all. Refused while one is running.
    /// Walk to one point on the map already built, in the background, with
    /// the mapping job's own legs and guards: `go_to`. The books' drops and
    /// the walked trail carry over, as they do between mapping jobs.
    #[allow(clippy::too_many_arguments)]
    pub fn start_goto(
        &self,
        robotd_socket: &str,
        places: &Places,
        goal: (f64, f64),
        max_s: f64,
        gait: GaitConfig,
    ) -> Result<(), String> {
        self.start_job(robotd_socket, places, max_s, gait, move |drops, trail| {
            let mut job = Job::to_goal(goal, max_s, Instant::now());
            job.ground_drops = drops.iter().filter(|(_, r)| *r >= DROP_RADIUS_M).count();
            job.local = drops;
            job.trail = trail;
            job
        })
    }

    /// A watch (see `Job::watch`): books what the stands see while
    /// somebody else drives.
    pub fn watch(&self, robotd_socket: &str, places: &Places, max_s: f64, gait: GaitConfig) -> Result<(), String> {
        self.start_job(robotd_socket, places, max_s, gait, move |drops, trail| {
            let mut job = Job::watch(max_s, Instant::now());
            job.ground_drops = drops.iter().filter(|(_, r)| *r >= DROP_RADIUS_M).count();
            job.local = drops;
            job.trail = trail;
            job
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn start(
        &self,
        robotd_socket: &str,
        places: &Places,
        known: Vec<(f64, f64)>,
        max_s: f64,
        ask: bool,
        gait: GaitConfig,
        session: Option<Session>,
    ) -> Result<(), String> {
        *self.session.lock().expect("session poisoned") = session.clone();
        self.start_job(robotd_socket, places, max_s, gait, move |drops, trail| {
            let mut job = Job::new(known, max_s, ask, Instant::now());
            job.battery_min_pct = session.as_ref().map(|s| s.battery_min_pct);
            job.ground_drops = drops.iter().filter(|(_, r)| *r >= DROP_RADIUS_M).count();
            job.local = drops;
            job.trail = trail;
            job
        })
    }

    /// The part every background job shares: the preconditions, its own
    /// request lane, the books and the trail carried over, the thread.
    fn start_job(
        &self,
        robotd_socket: &str,
        places: &Places,
        _max_s: f64,
        gait: GaitConfig,
        build: impl FnOnce(Vec<ExtraWall>, Vec<(f64, f64)>) -> Job + Send + 'static,
    ) -> Result<(), String> {
        let drops: Vec<ExtraWall>;
        let lanes: Vec<(f64, f64)>;
        let trail: Vec<(f64, f64)>;
        {
            let mut s = self.status.lock().expect("explore status poisoned");
            if matches!(s.state, State::Running | State::Searching) {
                return Err("the duck is already exploring (or searching on its own)".into());
            }
            let Some(map) = &places.map else {
                return Err("this satellite has no map lane ([map] enabled = false)".into());
            };
            if map.snapshot().latest.is_none() {
                return Err("no map yet: robotd is unreachable or has not sent a map frame".into());
            }
            (drops, trail) = ExploreStatus::begin_job(&mut s);
            lanes = s.lanes.clone();
        }
        self.stop.store(false, Ordering::Relaxed);
        // A job begins with nothing counted; a suspension under way stays —
        // the body is still someone else's (a search confirmed as the pad
        // took it, the homecoming's exploration starting next): the job
        // waits for it like any other.
        {
            let mut s = self.suspension.lock().expect("suspension poisoned");
            *s = Suspension { holders: std::mem::take(&mut s.holders), since: s.since, ..Suspension::default() };
        }
        let control = Control::connect(robotd_socket).map_err(|e| {
            self.finish(State::Failed, format!("robotd unreachable: {e}"));
            format!("robotd unreachable: {e}")
        })?;
        // The job's own robot: its own request lane, the shared map and
        // cliff lanes, and an idle explore handle so its own steps are not
        // refused as "someone else is driving".
        let mut robot = Robot {
            control: Some(control),
            places: Places {
                map: places.map.clone(),
                registry: Registry::in_memory(),
                cliff: places.cliff.clone(),
                explore: self.child(),
                robotd_socket: robotd_socket.to_owned(),
                map_socket: places.map_socket.clone(),
                map_config: MapConfig::default(),
                gait,
            },
        };
        let handle = self.clone();
        std::thread::Builder::new()
            .name("map-explore".into())
            .spawn(move || {
                let mut job = build(drops, trail);
                job.lanes = lanes;
                let began = Instant::now();
                let (state, reason) = job.run(&handle, &mut robot);
                let session = handle.session.lock().expect("session poisoned").take();
                if let Some(session) = session
                    && job.goal.is_none()
                {
                    handle.end_session(&mut robot, &session, &reason, began.elapsed().as_secs_f64());
                }
                handle.finish(state, reason);
            })
            .map_err(|e| format!("cannot start the exploration thread: {e}"))?;
        Ok(())
    }

    fn finish(&self, state: State, reason: String) {
        *self.suspension.lock().expect("suspension poisoned") = Suspension::default();
        let mut s = self.status.lock().expect("explore status poisoned");
        s.state = state;
        s.self_started = None;
        s.reason = Some(reason.clone());
        s.finished = Some(Instant::now());
        s.target = None;
        s.target_distance_m = None;
        tracing::info!(state = state.as_str(), reason, "map explore: finished");
        drop(s);
        self.keep_ground();
    }

    fn update(&self, f: impl FnOnce(&mut ExploreStatus)) {
        f(&mut self.status.lock().expect("explore status poisoned"));
    }
}

/// A session of a progressive exploration (the user's idea, 2026-09-24:
/// the duck explores as far as a charge takes it, and after the next one
/// finds the map, finds itself on it, and goes on where it stopped, until
/// no large area is left): the map it saves itself under at the end, and
/// the battery level that ends it.
#[derive(Clone, Debug)]
pub struct Session {
    pub save_as: String,
    pub battery_min_pct: f64,
}

/// The house as the walls draw it: the cells inside the box, turned to
/// the walls, that holds every wall cell — the region where unknown counts
/// as house. A map started where the duck stood is turned as the duck
/// was, and a box on the map's own axes took in the corners beyond the
/// walls (casa_grande from the kitchen, 2026-10-02: a map ~200° from the
/// house read 55 %, 37.9 m² left and a 15.4 m² piece, where the house on
/// its own axes read 80 %, 11.6 m² and 2.7 m²).
///
/// The turn is the one that lines the wall cells up best — the most cells
/// sharing a row or a column of the turned grid ([`wall_turn`]). The map's
/// own axes are kept while they line the walls up within [`AXES_LINED`] of
/// that turn: an aligned house keeps its box to the cell (every map of
/// x24 and x26, 0.93–1.00; casa_grande from the kitchen 0.49, and the same
/// map turned 2.3° from its walls 0.76, a wedge of 6.1 m² on the axes). A turned box is
/// trimmed by [`BOX_TURN_TRIM`] cells on every side: a slanting wall is a
/// staircase of cells, and between its steps and the box's edge runs a
/// strip of unknown beyond the wall, a cell wide down the whole side,
/// which joined the house's own pieces through any gap (the old map turned
/// 30° on the paper: a 4.3 m² piece untrimmed, 2.4 trimmed, 2.7 aligned).
/// `None` without a wall.
pub fn walls_box(grid: &Grid) -> Option<Vec<bool>> {
    let walls: Vec<(f64, f64)> = (0..grid.rows)
        .flat_map(|r| (0..grid.cols).map(move |c| (r, c)))
        .filter(|&(r, c)| grid.cell(r, c) == Some(Cell::Wall))
        .map(|(r, c)| (r as f64, c as f64))
        .collect();
    if walls.is_empty() {
        return None;
    }
    // The walls' extent along a turn of `t`: (u0, u1, v0, v1), in cells.
    let extent = |t: f64| {
        let (sn, cs) = t.sin_cos();
        walls.iter().fold((f64::MAX, f64::MIN, f64::MAX, f64::MIN), |(u0, u1, v0, v1), &(r, c)| {
            let (u, v) = (c * cs + r * sn, r * cs - c * sn);
            (u0.min(u), u1.max(u), v0.min(v), v1.max(v))
        })
    };
    let (turn, lined) = wall_turn(&walls);
    let (t, trim) = if lined_up(&walls, 0.0) < lined * AXES_LINED { (turn, BOX_TURN_TRIM) } else { (0.0, 0.0) };
    let (u0, u1, v0, v1) = extent(t);
    let (sn, cs) = t.sin_cos();
    const EPS: f64 = 1e-6;
    let mut inside = vec![false; grid.rows * grid.cols];
    for r in 0..grid.rows {
        for c in 0..grid.cols {
            let (rf, cf) = (r as f64, c as f64);
            let (u, v) = (cf * cs + rf * sn, rf * cs - cf * sn);
            inside[r * grid.cols + c] =
                u >= u0 + trim - EPS && u <= u1 - trim + EPS && v >= v0 + trim - EPS && v <= v1 - trim + EPS;
        }
    }
    Some(inside)
}

/// How well the wall cells line up on a grid turned by `t`: the sum of the
/// squared counts of cells per row and per column, largest when the walls
/// run along its rows and columns.
fn lined_up(walls: &[(f64, f64)], t: f64) -> f64 {
    let (sn, cs) = t.sin_cos();
    let (us, vs): (Vec<f64>, Vec<f64>) = walls.iter().map(|&(r, c)| (c * cs + r * sn, r * cs - c * sn)).unzip();
    let mut lined = 0.0;
    for xs in [us, vs] {
        let lo = xs.iter().copied().fold(f64::MAX, f64::min);
        let mut bins = std::collections::HashMap::<i64, f64>::new();
        for x in xs {
            *bins.entry((x - lo).floor() as i64).or_default() += 1.0;
        }
        lined += bins.values().map(|n| n * n).sum::<f64>();
    }
    lined
}

/// The turn, in [0, π/2), that lines the wall cells up best, and how well
/// ([`lined_up`]): half a degree over the quarter circle, then a twentieth
/// around the best.
fn wall_turn(walls: &[(f64, f64)]) -> (f64, f64) {
    let best = |ts: &mut dyn Iterator<Item = f64>| {
        ts.map(|t| (lined_up(walls, t), t)).fold((f64::MIN, 0.0), |b, x| if x.0 > b.0 { x } else { b })
    };
    let quarter = std::f64::consts::FRAC_PI_2;
    let coarse = best(&mut (0..180).map(|k| quarter * k as f64 / 180.0)).1;
    let step = 0.05_f64.to_radians();
    let (lined, turn) = best(&mut (-10..=10).map(|k| (coarse + step * k as f64).rem_euclid(quarter)));
    (turn, lined)
}

/// The share of the best turn's lining-up the map's own axes must reach to
/// be kept (see [`walls_box`]).
const AXES_LINED: f64 = 0.9;
/// Cells trimmed off every side of a turned box (see [`walls_box`]).
const BOX_TURN_TRIM: f64 = 1.0;

/// The four neighbours of a cell inside the box, as indices.
fn box_neighbours(grid: &Grid, inside: &[bool], r: usize, c: usize) -> impl Iterator<Item = (usize, usize)> {
    let (rows, cols) = (grid.rows as i64, grid.cols as i64);
    [(-1i64, 0i64), (1, 0), (0, -1), (0, 1)].into_iter().filter_map(move |(dr, dc)| {
        let (a, b) = (r as i64 + dr, c as i64 + dc);
        (a >= 0 && b >= 0 && a < rows && b < cols && inside[a as usize * cols as usize + b as usize]).then_some((a as usize, b as usize))
    })
}

/// A session's progress: its share of floor the map knows against the
/// floor it knows plus the unknown still reachable from a frontier inside
/// the map's walls ([`walls_box`]). Unknown pockets walled in on every
/// side (the inside of a sofa, a box) are not left to explore, and are not
/// counted.
/// The largest piece of unknown, in m², that touches known floor within
/// the walls' box: under a bed, inside a hole — or a room not seen yet.
pub fn largest_unknown_piece_m2(grid: &Grid) -> f64 {
    let cols = grid.cols;
    let Some(inside) = walls_box(grid) else {
        return 0.0;
    };
    let mut seen = vec![false; grid.rows * cols];
    let mut best = 0usize;
    for r in 0..grid.rows {
        for c in 0..cols {
            if !inside[r * cols + c] || seen[r * cols + c] || grid.cell(r, c) != Some(Cell::Unknown) {
                continue;
            }
            seen[r * cols + c] = true;
            let (mut stack, mut n, mut touches) = (vec![(r, c)], 0usize, false);
            while let Some((rr, cc)) = stack.pop() {
                n += 1;
                for (a, b) in box_neighbours(grid, &inside, rr, cc) {
                    match grid.cell(a, b) {
                        Some(Cell::Free) => touches = true,
                        Some(Cell::Unknown) if !seen[a * cols + b] => {
                            seen[a * cols + b] = true;
                            stack.push((a, b));
                        }
                        _ => {}
                    }
                }
            }
            if touches {
                best = best.max(n);
            }
        }
    }
    best as f64 * grid.cell_m * grid.cell_m
}

pub fn explored_share(grid: &Grid) -> (f64, usize, usize) {
    let cols = grid.cols;
    let free = grid.counts().1;
    let Some(inside) = walls_box(grid) else {
        return (0.0, free, 0);
    };
    // Unknown cells within the walls' box, reached from a frontier cell.
    let mut seen = vec![false; grid.rows * cols];
    let mut stack = Vec::new();
    for r in 0..grid.rows {
        for c in 0..cols {
            if !inside[r * cols + c] || grid.cell(r, c) != Some(Cell::Free) {
                continue;
            }
            for (a, b) in box_neighbours(grid, &inside, r, c) {
                if grid.cell(a, b) == Some(Cell::Unknown) && !seen[a * cols + b] {
                    seen[a * cols + b] = true;
                    stack.push((a, b));
                }
            }
        }
    }
    let mut open = 0usize;
    while let Some((r, c)) = stack.pop() {
        open += 1;
        for (a, b) in box_neighbours(grid, &inside, r, c) {
            if grid.cell(a, b) == Some(Cell::Unknown) && !seen[a * cols + b] {
                seen[a * cols + b] = true;
                stack.push((a, b));
            }
        }
    }
    let share = free as f64 / (free + open).max(1) as f64;
    (share, free, open)
}

impl ExploreHandle {
    /// A session ended: its progress goes on the books under the map's
    /// name, and the map is saved under it. A duck lost at the session's
    /// end saves the map with the last pose it knew; refused only when it
    /// knew none since the map was loaded, and then the session is not
    /// counted either (the map as it was saved last stays the map).
    fn end_session(&self, robot: &mut Robot, session: &Session, reason: &str, secs: f64) {
        let name = session.save_as.clone();
        let saved = crate::tools::map_library(&robot.places.map_socket, "robot.map_save", Some(json!({"name": name})));
        if let Err(e) = &saved {
            tracing::warn!(map = name, error = %e, "map explore: the session's map not saved; the session is not counted");
            return;
        }
        self.name_live_map(&name);
        self.saved.lock().expect("saved poisoned").push(name.clone());
        let (share, free, open) = robot.frame().and_then(|f| f.grid().ok()).map_or((0.0, 0, 0), |g| explored_share(&g));
        // Done: nothing left, or only what cannot be reached and is small —
        // a strip behind a sofa, a hole's inside — else a house with one
        // unreachable sliver is never done.
        let left_m2 = open as f64 * 0.0025;
        // ... or the share mapped this high: the estimate errs low (on the
        // twin 7–20 points under the truth once a session is done), so 95 %
        // reported is the house — casa_libera, 2026-09-24: 96 % reported,
        // 99–100 % in every room, and another session spent on slivers.
        let done = reason.contains("no frontier")
            || (reason.contains("none is reachable") && left_m2 < DONE_LEFT_M2)
            || share >= DONE_SHARE;
        let mut file = self.ground_file();
        let before = file.get(&format!("{name}.progress")).cloned().unwrap_or(json!({}));
        let sessions = before.get("sessions").and_then(Value::as_u64).unwrap_or(0) + 1;
        let explore_s = before.get("explore_s").and_then(Value::as_f64).unwrap_or(0.0) + secs;
        let cell = robot.frame().and_then(|f| f.grid().ok()).map_or(0.05, |g| g.cell_m);
        // The user's "exploration complete" is final: a session that ends
        // after it (the stop it asked for) does not undo it.
        let declared = before.get("declared_by_user").and_then(Value::as_bool).unwrap_or(false);
        let done = done || declared;
        let progress = json!({
            "declared_by_user": declared,
            "sessions": sessions,
            "explore_s": explore_s.round(),
            "percent": (share * 100.0).round(),
            "known_floor_m2": (free as f64 * cell * cell * 10.0).round() / 10.0,
            "left_m2": (open as f64 * cell * cell * 10.0).round() / 10.0,
            "done": done,
            "last_reason": reason,
        });
        tracing::info!(map = name, sessions, percent = format!("{:.0}", share * 100.0), done, "map explore: the session saved; the exploration so far");
        file.insert(format!("{name}.progress"), progress.clone());
        self.write_ground_file(file);
        self.update(|s| s.progress = Some(progress));
    }
}

/// The job's state between iterations.
pub struct Job {
    known: Vec<(f64, f64)>,
    max_s: f64,
    ask: bool,
    started: Instant,
    /// Visited frontier spots: never chosen again.
    visited: Vec<((f64, f64), f64)>,
    /// Frontier spots refused too often: left alone until nothing else
    /// is left, then forgotten once.
    refused: Vec<((f64, f64), f64)>,
    refused_cleared: bool,
    /// What the sensor met that the map has not inked: walls for the planner.
    local: Vec<ExtraWall>,
    /// The holes booked lately, held in the odometry's frame too, so a
    /// correction of the pose they were booked on moves them with it
    /// (`books::DropAnchor`).
    anchors: Vec<DropAnchor>,
    /// Where the body has been, a point every [`TRAIL_STEP_M`]: lanes the
    /// planner may always use. The body's own passage is the one fact
    /// about passability the map, the margins and the books cannot deny
    /// — the door the duck walked in through stays a door.
    trail: Vec<(f64, f64)>,
    /// The frontier being pursued, and how many refusals on the way to it.
    target: Option<((f64, f64), u32)>,
    /// Where the duck was told to go, when this job is a `go_to` and not a
    /// mapping job: the planner aims here instead of at a frontier and the
    /// job ends on arrival. Everything else — the legs, the guards, the
    /// books, the recoveries — is the mapping job's own.
    goal: Option<(f64, f64)>,
    /// When the last nose-stuck step back happened: one per [`BACK_EVERY`].
    last_back: Option<Instant>,
    /// Fast mode: when and where the body last stood for its pose.
    last_pose_stand: Option<(Instant, (f64, f64))>,
    /// The live map is frozen (`Body::frozen_map`), read each turn.
    frozen: bool,
    /// The mode's policy (see `mode.rs`), kept in step with the mode.
    policy: Policy,
    /// The floor the duck knows (see `trusted.rs`).
    trusted: TrustedFloor,
    /// The pose's fit at the last stand, metres (see `fit.rs`).
    last_fit: Option<f64>,
    /// The ground book's lanes (see `ExploreStatus::lanes`).
    lanes: Vec<(f64, f64)>,
    /// A watch: the job commands nothing — somebody else drives (a human
    /// at `teleop.py`) — and books what the stands see, as the legs'
    /// stands do; the ground book is written when it ends. The guided
    /// drive that writes the books (the user's, 2026-09-21: "a small
    /// guided drive round the stairwell, and we refresh the drops").
    watch: bool,
    watch_booked: bool,
    /// How many drops the ground book brought (see `remember_local`).
    ground_drops: usize,
    /// Steps of the stick (see `stick.rs`), for its stands.
    stick_steps: u32,
    /// The stick's last pose, and its steps in a row that did not move it.
    stick_last: Option<(f64, f64)>,
    stick_stalls: u32,
    /// The last leg was a forward step, and the steps in a row that ended
    /// with the nose against something (see `stick_leg`).
    stick_last_step: bool,
    stick_touches: u32,
    /// The coast of a turn in place, learned on the journey's turns, and
    /// the last turn's map yaw before it, its sign and odometry's word.
    stick_coast: f64,
    stick_turn_probe: Option<(f64, f64, f64)>,
    /// Odometry walked since the stick's last stand, and where it was.
    stick_since_stand: f64,
    stick_odom_at: Option<(f64, f64)>,
    /// How long the stick stands, and whether it is careful beside the
    /// drops (the exploration's travel; see `Job::travel`).
    stick_stand_s: f64,
    stick_careful: bool,
    /// Whether the stick writes the books at its stands (the exploration's
    /// travel).
    stick_books: bool,
    /// Where the stick's hole guard last saw a hole (see `Job::travel`).
    stick_hole_at: Option<(f64, f64)>,
    /// The last look at the floor ahead (`look_first`): from where, when.
    last_look: std::cell::Cell<Option<((f64, f64, f64), Instant)>>,
    /// The heading of the last forward step (or look): a heading far from
    /// it is a turn in place, and the stride ahead gets a look first
    /// (`guarded::turned_since_stride`).
    last_stride: std::cell::Cell<Option<f64>>,
    /// The learned pilot that flies the stick's legs, when one is loaded
    /// (`QK_RL_POLICY`, see `crate::rlnav`), its last move and how far
    /// that move took the body.
    pilot: Option<Arc<dyn crate::rlnav::Brain>>,
    pilot_last: Option<crate::rlnav::Action>,
    pilot_moved_m: f64,
    /// The pilot's moves in a row the shields refused; at
    /// `PILOT_REFUSED_TO_STICK` the stick takes the leg.
    pilot_refused: u32,
    /// The pilot's forward steps in a row that barely moved the body.
    pilot_scuffs: u32,
    /// The pilot's turns in place in a row.
    pilot_turns: u32,
    /// The shortest route to the stand the pilot has reached, and when
    /// (see `PILOT_NO_PROGRESS`) ...
    pilot_best: Option<(f64, Instant)>,
    /// ... and, once it went that long without shortening it, the route,
    /// the time and the place where the stick took over.
    stick_holds: Option<(f64, Instant, (f64, f64))>,
    /// When the last turn in place ended (see `SEEN_AFTER_TURN`).
    turned_at: Option<Instant>,
    /// The stick walks the legs beside a hole (`stick::PILOT_HOLE_NEAR_M`).
    stick_by_hole: bool,
    /// A goal walked as the exploration's travel (see `as_exploration_travel`).
    exploration_travel: bool,
    /// Walls looked at from near, and how many (see `close_look.rs`).
    looked: Vec<(f64, f64)>,
    close_looks: u32,
    last_close_look: Option<Instant>,
    /// The holes gone round, by centre, and which of their four sides have
    /// been looked from (see `rim_tour.rs`).
    rim_sides: Vec<((f64, f64), u8)>,
    rim_looks: u32,
    last_rim_look: Option<Instant>,
    /// A fall was seen and the pose has not been trusted for
    /// [`BOOKS_AFTER_FALL_S`] since (the instant it was trusted again, if
    /// it is): no drop goes on the books meanwhile (see `drops_bookable`).
    fell: Option<Option<Instant>>,
    /// Steps of the look-around after a fall (see `relocate_step`).
    relocate_steps: u32,
    /// Moves off a rim in a row (see `off_the_rim`).
    rim_offs: u32,
    /// A session of a progressive exploration ends at this battery level,
    /// checked every [`BATTERY_EVERY_S`].
    battery_min_pct: Option<f64>,
    battery_checked: Option<Instant>,
    /// Spots the job got stuck on again and again: the planner keeps off
    /// them for the rest of the job (see `unseal`).
    no_go: Vec<(f64, f64)>,
    /// Where the last unseals happened, and how many in a row there.
    unseals_here: Option<((f64, f64), u32)>,
    /// Whether a drop may go on the books now: the pose trusted, the duck
    /// on its feet, no fall pending confirmation. Set each turn.
    drops_bookable: bool,
    /// Turns in place refused beside a drop (the kick refused, no way
    /// back), counted over the session: never reset, it only numbers the
    /// log line (`in_a_row`, the key kept for the logs already written).
    turns_refused_at_drop: u32,
    /// The arrival stand was taken once (see `GOAL_FIT_M`).
    goal_confirmed: bool,
    /// The journey's route as kept between plans (raw, pulled), when it
    /// was planned, and the books' size then (see `KEEP_ROUTE_S`).
    kept_route: Option<(Vec<(f64, f64)>, Vec<(f64, f64)>, Instant, usize)>,
    lost_since: Option<Instant>,
    /// The suspensions this job has seen end, and the time they held it
    /// (see [`Job::after_suspension`]).
    suspensions_seen: (u32, Duration),
    /// "Sealed in" recoveries in this job (see `unseal`).
    stuck: u32,
    /// When and where the last one was counted: another counts only
    /// after [`STUCK_GAP_S`] or [`STUCK_MOVE_M`] of the body's own motion.
    last_unseal: Option<(Instant, (f64, f64))>,
    /// Times every local obstacle was forgotten to reach a sealed-off frontier.
    global_forgets: u32,
    /// Sliver phase bookkeeping: free cells when the phase began (or the
    /// last growth), and slivers served since without growth.
    sliver_free_cells: Option<usize>,
    sliver_served: u32,
    /// The pose seen last, to notice the map moving under the duck.
    last_pose: Option<((f64, f64), Instant)>,
    /// Stands still owed before the pose is trusted again.
    unsettled: u32,
    /// Where a panorama was taken: not again within [`PANO_MIN_GAP_M`].
    panoramas: Vec<(f64, f64)>,
    /// When the duck last stood somewhere it had already mapped, on
    /// purpose. `None` until the first one is due.
    anchored_at: Option<Instant>,
    /// Where it is going back to, while it is going.
    anchor: Option<(f64, f64)>,
    /// Stands in a row at which the sensor and the map disagreed.
    distrust: u32,
}

fn stand(robot: &mut dyn Body, stop_s: f64) -> Result<Value, String> {
    robot.step(&json!({"walk_s": 0, "stop_s": stop_s}))
}

fn dist2((x, y): (f64, f64), (tx, ty): (f64, f64)) -> f64 {
    ((tx - x).powi(2) + (ty - y).powi(2)).sqrt()
}

fn wrap(a: f64) -> f64 {
    a.sin().atan2(a.cos())
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

mod books;
mod fit;
mod gait;
pub(crate) use gait::turn_in_place_on;
mod guarded;
mod journey;
mod mapping;
mod close_look;
mod navigate;
mod rim_tour;
mod mode;
mod recover;
mod stick;
mod trusted;
use books::*;
use gait::*;
use guarded::*;
use journey::*;
use mapping::*;
use mode::*;
use close_look::*;
use navigate::*;
use rim_tour::*;
use stick::*;
use trusted::*;

impl Job {
    pub fn new(known: Vec<(f64, f64)>, max_s: f64, ask: bool, now: Instant) -> Self {
        Self {
            known,
            max_s,
            ask,
            started: now,
            visited: Vec::new(),
            refused: Vec::new(),
            goal: None,
            refused_cleared: false,
            local: Vec::new(),
            anchors: Vec::new(),
            target: None,
            last_back: None,
            last_pose_stand: None,
            frozen: false,
            policy: Policy::for_mode(Mode::Mapping),
            trusted: TrustedFloor::default(),
            last_fit: None,
            lanes: Vec::new(),
            watch: false,
            watch_booked: false,
            ground_drops: 0,
            turns_refused_at_drop: 0,
            stick_steps: 0,
            stick_last: None,
            stick_stalls: 0,
            stick_last_step: false,
            stick_touches: 0,
            stick_coast: quack_duck::gait::numbers().coast_prior_rad,
            stick_turn_probe: None,
            stick_since_stand: 0.0,
            stick_odom_at: None,
            stick_stand_s: STICK_STAND_S,
            stick_careful: false,
            stick_books: false,
            stick_hole_at: None,
            last_look: std::cell::Cell::new(None),
            last_stride: std::cell::Cell::new(None),
            pilot: crate::rlnav::from_env(),
            pilot_last: None,
            pilot_moved_m: 0.0,
            pilot_refused: 0,
            pilot_scuffs: 0,
            pilot_turns: 0,
            pilot_best: None,
            stick_holds: None,
            turned_at: None,
            stick_by_hole: false,
            exploration_travel: false,
            looked: Vec::new(),
            close_looks: 0,
            last_close_look: None,
            rim_sides: Vec::new(),
            rim_looks: 0,
            last_rim_look: None,
            fell: None,
            relocate_steps: 0,
            rim_offs: 0,
            battery_min_pct: None,
            battery_checked: None,
            no_go: Vec::new(),
            unseals_here: None,
            drops_bookable: true,
            goal_confirmed: false,
            kept_route: None,
            lost_since: None,
            suspensions_seen: (0, Duration::ZERO),
            stuck: 0,
            last_unseal: None,
            global_forgets: 0,
            trail: Vec::new(),
            sliver_free_cells: None,
            sliver_served: 0,
            last_pose: None,
            unsettled: 0,
            panoramas: Vec::new(),
            distrust: 0,
            anchored_at: None,
            anchor: None,
        }
    }
    /// A watch job (see the `watch` field).
    pub fn watch(max_s: f64, now: Instant) -> Self {
        let mut job = Job::new(Vec::new(), max_s, false, now);
        job.watch = true;
        job
    }

    /// One turn of a watch: the trail follows the body; standing still
    /// [`WATCH_STILL_S`], the drops the frames vote for go on the books
    /// once per stand, and what the stand saw becomes trusted floor.
    fn watch_turn(&mut self, handle: &ExploreHandle, robot: &mut dyn Body, frame: &MapFrame) {
        let (x, y, _) = frame.pose();
        if !robot.pose_trusted() {
            return;
        }
        let here = (x, y);
        match self.last_pose {
            Some((p, _)) if dist2(p, here) >= TRAIL_STEP_M => {
                self.walked(p, here);
                self.last_pose = Some((here, robot.now()));
                self.watch_booked = false;
            }
            None => {
                self.last_pose = Some((here, robot.now()));
            }
            Some((_, since)) => {
                if !self.watch_booked && (robot.now() - since).as_secs_f64() >= WATCH_STILL_S {
                    let before = self.local.len();
                    self.record_drops(robot);
                    self.trust_seen(robot);
                    self.watch_booked = true;
                    let (local, trail) = (self.local.clone(), self.trail.clone());
                    let cells = self.trusted.cells();
                    tracing::info!(at = ?(format!("{x:.2}"), format!("{y:.2}")), booked = self.local.len() - before, drops = self.local.iter().filter(|(_, r)| *r >= DROP_RADIUS_M).count(), "map explore: watch — a stand, the books");
                    handle.update(|s| {
                        s.local_obstacles = local.len();
                        s.local = local;
                        s.trail = trail;
                        s.trusted = cells;
                        s.legs += 1;
                    });
                }
            }
        }
    }

    /// At the top of the job's loops: while the job is suspended
    /// ([`ExploreHandle::suspend`]), stand aside — one zero twist, then
    /// wait — and once a suspension has ended, go on from where the duck
    /// stands: the route forgotten (it is planned again from the pose
    /// now), the lost clock restarted, and the budget stretched by the time
    /// held, which was nobody's walking. `Some(held)` after a suspension;
    /// the caller starts its pass again.
    fn after_suspension(&mut self, handle: &ExploreHandle, robot: &mut dyn Body) -> Option<Duration> {
        if handle.is_suspended() {
            let _ = robot.stop();
            while handle.is_suspended() && !handle.stop.load(Ordering::Relaxed) {
                robot.sleep(WAIT);
            }
        }
        let now = handle.suspensions();
        if now == self.suspensions_seen {
            return None;
        }
        let held = now.1.saturating_sub(self.suspensions_seen.1);
        self.suspensions_seen = now;
        if !handle.stop.load(Ordering::Relaxed) && handle.take_rise_owed() && robot.rise_if_sitting() {
            tracing::info!("the duck stood up from the sit the suspension left it in");
        }
        self.started += held;
        self.kept_route = None;
        self.lost_since = None;
        let pose = robot.frame().map(|f| f.pose());
        tracing::info!(held_s = format!("{:.1}", held.as_secs_f64()), pose = ?pose, "the job goes on after a suspension, planned again from where the duck stands");
        Some(held)
    }

    pub fn run(&mut self, handle: &ExploreHandle, robot: &mut dyn Body) -> (State, String) {
        // A journey runs its own loop (see `navigate.rs`), none of the
        // explorer's rules below.
        self.suspensions_seen = handle.suspensions();
        if self.goal.is_some() {
            return self.run_journey(handle, robot);
        }
        let mut turn_began = robot.now();
        loop {
            let turn_s = (robot.now() - turn_began).as_secs_f64();
            if turn_s > 0.2 {
                tracing::info!(turn_s = format!("{turn_s:.1}"), "map explore: turn");
            }
            turn_began = robot.now();
            if handle.stop.load(Ordering::Relaxed) {
                return (State::Stopped, "stopped on request".into());
            }
            if self.after_suspension(handle, robot).is_some() {
                continue;
            }
            if (robot.now() - self.started).as_secs_f64() > self.max_s {
                return (
                    State::Done,
                    format!("time budget of {:.0} s spent", self.max_s),
                );
            }
            if let Some(min) = self.battery_min_pct
                && self.battery_checked.is_none_or(|t| (robot.now() - t).as_secs_f64() >= BATTERY_EVERY_S)
            {
                self.battery_checked = Some(robot.now());
                if let Some(pct) = robot.battery_percent()
                    && pct < min
                {
                    return (State::Done, format!("battery at {pct:.0} %: the session ends here — charged, the duck goes on from where it stopped"));
                }
            }
            let Some(frame) = robot.frame() else {
                robot.sleep(WAIT);
                continue;
            };
            let frozen = robot.frozen_map();
            if frozen != self.frozen {
                tracing::info!(frozen, "map explore: the live map is {}", if frozen { "frozen: a journey trusts the planner" } else { "live: guards and stands" });
                self.frozen = frozen;
            }
            self.note_fall(robot, &frame);
            if self.watch {
                self.watch_turn(handle, robot, &frame);
                robot.sleep(WATCH_TICK);
                continue;
            }
            if self.blind() {
                handle.update(|s| s.blind = true);
            }
            self.resolve_policy();
            // An untrusted pose that does not move, with a good fit (the
            // seen walls on the mapped ones), is maploc's watchdog on
            // furniture, not a lost duck (explmap4, 2026-09-19: four
            // minutes standing in the bedroom, the pose 12 cm right).
            // After a first stand it walks on — guarded, every leg judged
            // by the sensor — and maploc catches up when it can.
            let stable_untrusted = !robot.pose_trusted()
                && !frame.seated
                && self.lost_since.is_some_and(|s| (robot.now() - s).as_secs_f64() > STABLE_UNTRUSTED_S)
                && self.last_pose.is_some_and(|(p, _)| dist2(p, (frame.x, frame.y)) < SETTLED_M)
                && self.last_fit.is_some_and(|f| f < STABLE_UNTRUSTED_FIT_M)
                // Never after a fall: the fit there is the fit of a pose
                // nobody can vouch for.
                && self.fell.is_none()
                // Never beside a drop on the books: a pose the mapper does
                // not vouch for, 0.3 m off where the map itself is 0.3 m
                // off (casa_arredata's second-session map, 2026-09-25), is
                // the one thing a leg beside a stairwell must not rest on.
                // Stand there until the pose is confirmed.
                && !self.drop_within(UNTRUSTED_DROP_NEAR_M);
            if stable_untrusted {
                tracing::info!(fit = ?self.last_fit, "map explore: the pose is untrusted but stable and fits the map; mapping on, guarded");
            }
            if !robot.pose_trusted() && !stable_untrusted {
                let now = robot.now();
                let since = *self.lost_since.get_or_insert(now);
                if now - since > LOST_PATIENCE {
                    return (
                        State::Failed,
                        if frame.seated {
                            "the duck is seated or fallen and did not get up".into()
                        } else {
                            "the duck could not find its position again".into()
                        },
                    );
                }
                if !frame.seated {
                    // On its feet without a pose, after a fall or not:
                    // finding it is the first thing, before any leg of the
                    // job — look around. A tumble the frames never show as
                    // seated is a fall all the same (BAM twin, casa_ingombra,
                    // 2026-11-07: three minutes standing on one view).
                    self.relocate_step(robot);
                } else {
                    // Seated: wait for it to get up.
                    let _ = stand(robot, self.turn_stand_s());
                }
                continue;
            }
            let lost_just_now = if stable_untrusted { false } else { self.lost_since.take().is_some() };
            if stable_untrusted {
                // The stand for the fit, each turn, so the judgement is fresh.
                let _ = stand(robot, self.turn_stand_s());
                if let Ok(g) = frame.grid() {
                    self.measure_fit(robot, handle, &g, frame.pose());
                }
            }
            let pose = frame.pose();
            let (x, y, _yaw) = pose;
            // The map can move under the duck: a loop closure or a
            // relocalization that lands on the wrong spot shifts the pose
            // by metres between two frames while the body walked a leg at
            // most. Plans made on such a pose are wrong, so are the local
            // obstacles recorded in the old one: forget them, and stand
            // until two stands in a row agree on where the duck is.
            let now = robot.now();
            if let Some((prev, at)) = self.last_pose {
                let allowed = JUMP_SLACK_M + gait_m_per_s() * (now - at).as_secs_f64();
                let moved = dist2(prev, (x, y));
                if moved > allowed {
                    // On a frozen map the books are the map's own (the
                    // ground book, in the map's frame): a pose that
                    // jumped is wrong, the rim is where it was. Clearing
                    // them there would send the next blind leg over the
                    // stairwell with nothing on the books (the lost-in-
                    // localize rule, 2026-09-19). On a live map the
                    // books were written in the frame that moved: gone.
                    if self.frozen {
                        tracing::info!(moved, allowed, "map explore: the pose jumped on the frozen map; the books stay, settling");
                    } else {
                        tracing::info!(moved, allowed, "map explore: the map moved under the duck, settling");
                        self.local.clear();
                    }
                    self.target = None;
                    self.kept_route = None;
                    self.unsettled = SETTLE_STANDS;
                }
            }
            if lost_just_now {
                self.unsettled = SETTLE_STANDS;
            }
            self.last_pose = Some(((x, y), now));
            if self.unsettled > 0 {
                let before = (x, y);
                let _ = stand(robot, self.turn_stand_s());
                let after = robot.frame().map(|f| (f.x, f.y));
                if after.is_some_and(|a| dist2(before, a) < SETTLED_M) {
                    self.unsettled -= 1;
                }
                continue;
            }
            let Ok(grid) = frame.grid() else {
                robot.sleep(WAIT);
                continue;
            };

            // A false pose shows itself at a stand: the sensor sees walls
            // where the map, from where it thinks the duck is, shows open
            // floor — or sees through walls the map has. The map moving
            // under the duck is caught by the jump guard above; a pose
            // that is wrong and *stable* is caught only here.
            if let Some(cliff) = robot.cliff() {
                let (agree, disagree) = map_sensor_agreement(&grid, &cliff, pose);
                if disagree >= DISAGREE_MIN && disagree >= 3 * agree {
                    self.distrust += 1;
                    tracing::info!(agree, disagree, streak = self.distrust, "map explore: map and sensor disagree");
                } else if agree > 0 {
                    self.distrust = 0;
                }
                if self.distrust >= DISTRUST_FAIL {
                    return (
                        State::Failed,
                        format!(
                            "position lost: the map and the depth sensor disagreed at {} stands in a row",
                            self.distrust
                        ),
                    );
                }
                if self.distrust == DISTRUST_PANORAMA {
                    // A full look around gives the mapper its best chance
                    // to close a loop and put the duck back where it is.
                    self.distrust += 1;
                    self.panorama(handle, robot, (x, y));
                    self.unsettled = SETTLE_STANDS;
                    continue;
                }
            }

            // 0. Somewhere mostly unknown around: look all around first.
            if self.wants_panorama(&grid, pose) {
                self.panorama(handle, robot, (x, y));
                // Seen all around: set off toward the most open floor.
                self.head_for_space(robot, &grid);
                continue;
            }

            // 0b. Every so often, go back to somewhere already mapped and
            // stand there. A loop closes where the duck revisits, and
            // exploring alone never revisits on purpose — see
            // `ANCHOR_EVERY_S`.
            if reanchor() {
                let due = self
                    .anchored_at
                    .is_none_or(|t| (robot.now() - t).as_secs_f64() >= ANCHOR_EVERY_S);
                // Not beside a drop: a revisit there turns the duck round in
                // the mouth of the passage it is entering. casa_arredata
                // (2026-09-26): aimed down the 0.49 m passage by the
                // stairwell, the timer sent it 116° back to an old place,
                // and it came back facing the end of the wall at 10 cm —
                // stuck there, the bathroom never reached in four sessions.
                // The revisit waits until the duck is clear of the rims.
                let beside_a_drop = self.drop_within(knob("QK_ANCHOR_DROP_M", ANCHOR_NOT_NEAR_DROP_DEFAULT_M));
                if self.anchor.is_none() && due && !beside_a_drop {
                    if let Some(p) = self.anchor_target((x, y)) {
                        tracing::info!(at = ?(x, y), back_to = ?p, "map explore: going back to close a loop");
                        self.anchor = Some(p);
                    } else {
                        // Nothing old enough within reach; ask again
                        // shortly, not after the whole interval.
                        tracing::debug!(at = ?(x, y), "map explore: nowhere old to go back to yet");
                        self.anchored_at = Some(
                            robot.now()
                                - Duration::from_secs_f64(ANCHOR_EVERY_S - ANCHOR_RETRY_S),
                        );
                    }
                }
            }
            if let Some(anchor) = self.anchor {
                if dist2((x, y), anchor) < ANCHOR_ARRIVE_M {
                    tracing::info!(at = ?(x, y), "map explore: standing at the old place");
                    let _ = stand(robot, ANCHOR_STAND_S);
                    self.anchor = None;
                    self.anchored_at = Some(robot.now());
                    continue;
                }
                let walls = self.planner_walls();
                let lanes = self.lanes();
                match path_to(&grid, x, y, anchor, &walls, inflate_m(), &lanes) {
                    Some(path) => {
                        let deadline = robot.now() + travel_budget(path.len() as f64 * grid.cell_m);
                        match self.travel(handle, robot, anchor, deadline, false) {
                            (State::Stopped, why) => return (State::Stopped, why),
                            (State::Done, _) => {}
                            (_, why) => {
                                tracing::info!(why, "map explore: the way back to the old place failed; carrying on");
                                self.anchor = None;
                                self.anchored_at = Some(robot.now());
                            }
                        }
                        continue;
                    }
                    None => {
                        // The way back is blocked or the map moved: not
                        // worth fighting for, the frontier work matters
                        // more.
                        tracing::info!("map explore: no way back to the old place; carrying on");
                        self.anchor = None;
                        self.anchored_at = Some(robot.now());
                    }
                }
            }

            // 1. The map decides where to go.
            let blocked: Vec<((f64, f64), f64)> = self
                .visited
                .iter()
                .chain(self.refused.iter())
                .copied()
                .collect();
            // In a pocket the usual margin says has no way out, plan with
            // the body's own half-width instead.
            let inflate = if self.stuck >= navigate::POCKET_STUCK { SQUEEZE_INFLATE_M } else { inflate_m() };
            self.strike_drops_under((x, y));
            let walls = self.planner_walls();
            self.walked((x, y), (x, y));
            let lanes = self.lanes();
            let mut fs = frontiers_with(&grid, x, y, &blocked, &walls, inflate, &lanes);
            // Big frontiers first, wherever they are; slivers last, and
            // not for ever: once no big group is left anywhere on the map,
            // the job ends as soon as the map stops growing — the slivers
            // are edges the stands keep re-minting, and chasing them is
            // what kept the twin walking to the budget on a finished map.
            if largest_frontier(&grid, &walls) >= BIG_FRONTIER_CELLS {
                self.sliver_free_cells = None;
                self.sliver_served = 0;
            } else {
                let free = grid.counts().1;
                self.sliver_served += 1;
                match self.sliver_free_cells {
                    Some(base) if free >= base + SLIVER_GROWTH_CELLS => {
                        self.sliver_free_cells = Some(free);
                        self.sliver_served = 0;
                    }
                    Some(_) if self.sliver_served > SLIVER_PATIENCE => {
                        // The frontiers are done: the walls seen from afar
                        // only get a look from near first (see
                        // `close_look.rs`).
                        match self.rim_look(handle, robot, &grid, (x, y), f64::INFINITY).or_else(|| self.close_look(handle, robot, &grid, (x, y), f64::INFINITY)) {
                            Some(Some(verdict)) => return verdict,
                            Some(None) => continue,
                            None => {}
                        }
                        return (
                            State::Done,
                            format!(
                                "only slivers remain and the map stopped growing: {} submaps, {} windows, {} loops",
                                frame.n_submaps, frame.windows, frame.n_loops
                            ),
                        );
                    }
                    Some(_) => {}
                    None => self.sliver_free_cells = Some(free),
                }
            }
            let big: Vec<Frontier> = fs.iter().filter(|f| f.cells >= BIG_FRONTIER_CELLS).cloned().collect();
            if !big.is_empty() {
                fs = big;
            }
            let Some(f) = self.pick(&fs) else {
                if !self.refused.is_empty() && !self.refused_cleared {
                    // Frontiers refused earlier may be reachable from here.
                    self.refused.clear();
                    self.refused_cleared = true;
                    continue;
                }
                // Nothing reachable *from here* is not the same as nothing
                // left. Frontier cells still on the map mean the duck is
                // sealed in — by the local obstacles it collected, by the
                // margin, or by a map that moved under it — so forget the
                // obstacles around, step back and turn, stand so the map
                // gets a scan, and try again; a few times, then say so.
                let cells_left = frontier_cells(&grid);
                // Sealed off by obstacles on the books far from the duck,
                // not by the map: what was recorded far away is stale
                // knowledge by now (the map has had stands there since), so
                // forget those and plan again — the near ones stay, and the
                // sensor records again whatever is really there.
                if cells_left >= MIN_FRONTIER_CELLS && self.global_forgets < GLOBAL_FORGETS_MAX {
                    let kept: Vec<ExtraWall> = self
                        .local
                        .iter()
                        .copied()
                        .filter(|(p, r)| *r >= DROP_RADIUS_M || dist2(*p, (x, y)) <= FORGET_FAR_M)
                        .collect();
                    let kept_walls: Vec<ExtraWall> = kept
                        .iter()
                        .map(|(p, r)| if *r >= DROP_RADIUS_M { (*p, self.policy.drop_plan_radius_m) } else { (*p, *r) })
                        .collect();
                    if kept.len() < self.local.len()
                        && !frontiers_with(&grid, x, y, &blocked, &kept_walls, inflate, &self.lanes()).is_empty()
                    {
                        self.global_forgets += 1;
                        tracing::info!(
                            forgotten = self.local.len() - kept.len(),
                            "map explore: obstacles recorded far away seal the rest of the map; forgetting them"
                        );
                        self.local = kept;
                        continue;
                    }
                }
                // The spots the job kept off (see `unseal`) may be what
                // seals it in — in a small room, the only way out (the
                // paper twin's bathroom, 2026-09-24): they go first.
                if cells_left >= MIN_FRONTIER_CELLS && !self.no_go.is_empty() {
                    tracing::info!(spots = self.no_go.len(), "map explore: sealed in, and the spots kept off may be the way out; forgetting them");
                    self.no_go.clear();
                    self.kept_route = None;
                    continue;
                }
                if cells_left >= MIN_FRONTIER_CELLS && self.stuck < STUCK_MAX {
                    let why = if frontiers_with(&grid, x, y, &blocked, &[], SQUEEZE_INFLATE_M, &self.lanes()).is_empty() {
                        "no way out of here on the map"
                    } else {
                        "sealed in by local obstacles"
                    };
                    self.unseal(robot, &grid, (x, y), why);
                    continue;
                }
                // The frontiers are done (or out of reach): the walls seen
                // from afar only get a look from near first.
                match self.rim_look(handle, robot, &grid, (x, y), f64::INFINITY).or_else(|| self.close_look(handle, robot, &grid, (x, y), f64::INFINITY)) {
                    Some(Some(verdict)) => return verdict,
                    Some(None) => continue,
                    None => {}
                }
                // Frontier cells are always left on a furnished map — the
                // band of uncertain cells along every wall and round every
                // piece of furniture touches unknown — so what says whether
                // the house is mapped is the unknown itself: nothing but
                // small pieces, under the furniture and in the holes.
                // casa_grande's last two sessions ended "stuck" with 95 % of
                // the true floor known, their largest unknown piece 3.3 m²
                // (casa_arredata's 3.9, the apartment's 1.0; a first session
                // still exploring had 5.5–7.3) (x18, x19, 2026-09-30).
                let piece = largest_unknown_piece_m2(&grid);
                let mapped = format!("no frontier within reach, and what is left unknown is in pieces of {piece:.1} m² at most — under furniture and in holes: the house is mapped");
                let stuck = format!("stuck: frontiers remain but none is reachable from here, the largest unknown piece {piece:.1} m²");
                let why = if cells_left < MIN_FRONTIER_CELLS {
                    "no frontier left".to_string()
                } else if piece < DONE_PIECE_M2 {
                    mapped
                } else {
                    stuck
                };
                return (
                    State::Done,
                    format!(
                        "{why}: {} submaps, {} windows, {} loops",
                        frame.n_submaps, frame.windows, frame.n_loops
                    ),
                );
            };
            let to_target = dist2((x, y), f.stand);
            let local = self.local.clone();
            let trail = self.trail.clone();
            let route = f.path.clone();
            handle.update(|s| {
                s.trail = trail;
                s.frontiers_left = fs.len();
                s.target = Some(f.target);
                s.target_distance_m = Some(to_target);
                s.local_obstacles = local.len();
                s.local = local;
                s.route = route;
                s.goal = Some(f.target);
            });

            if to_target < ARRIVE_M {
                self.arrive(handle, robot, &f, pose);
                continue;
            }

            // A hole on the books is gone round, a side at a time, before
            // the next frontier (see `rim_tour.rs`).
            if self.last_rim_look.is_none_or(|t| (robot.now() - t).as_secs_f64() >= RIM_LOOK_EVERY_S) {
                self.last_rim_look = Some(robot.now());
                match self.rim_look(handle, robot, &grid, (x, y), DETOUR_ROUTE_M) {
                    Some(Some(verdict)) => return verdict,
                    Some(None) => continue,
                    None => {}
                }
            }
            // Now and then, a wall seen from afar only gets a look from
            // near before the next frontier (see `close_look.rs`).
            if self.last_close_look.is_none_or(|t| (robot.now() - t).as_secs_f64() >= CLOSE_LOOK_EVERY_S) {
                self.last_close_look = Some(robot.now());
                match self.close_look(handle, robot, &grid, (x, y), DETOUR_ROUTE_M) {
                    Some(Some(verdict)) => return verdict,
                    Some(None) => continue,
                    None => {}
                }
            }
            // The way to the frontier: the navigation's (see `navigate.rs`).
            if let Some(verdict) = self.travel_to_frontier(handle, robot, f.stand, f.distance_m) {
                return verdict;
            }
        }
    }
    /// Arrived: face it if it is off to the side (the sweep covers what is
    /// roughly ahead), a full stand maps it, then it is never chosen again.
    fn arrive(
        &mut self,
        handle: &ExploreHandle,
        robot: &mut dyn Body,
        f: &Frontier,
        pose: (f64, f64, f64),
    ) {
        let (x, y, yaw) = pose;
        let bearing = wrap((f.target.1 - y).atan2(f.target.0 - x) - yaw);
        if bearing.abs() > curve_rad() {
            let _ = robot.step(&json!({"vx": 0.3, "vyaw": 0.7_f64.copysign(bearing), "walk_s": 1.5, "stop_s": 1.0}));
        }
        let _ = stand(robot, FRONTIER_STOP_S);
        self.visited.push((f.target, BLOCK_VISITED_M));
        self.target = None;
        let far_from_names = self.ask && self.known.iter().all(|&k| dist2((x, y), k) > ASK_MIN_M);
        handle.update(|s| {
            s.visited += 1;
            if far_from_names && s.pending_question.is_none() {
                s.pending_question = Some(Question {
                    pose,
                    since: robot.now(),
                });
            }
        });
        if far_from_names {
            // Whether or not somebody answers, do not ask again here.
            self.known.push((x, y));
        }
    }
    /// One step of the search for a lost pose: a stand, so the
    /// head sweeps and the mapper has its still window; then a turn in
    /// place of an eighth, so the next stand sees elsewhere; after a
    /// whole circle, short guarded legs ahead in one line, for maploc believes
    /// nothing it has not walked for; a leg refused turns instead. Up to
    /// [`LOST_PATIENCE`], then the job gives up — no leg of the job itself
    /// is walked on a pose the fall made a guess of (the user's,
    /// 2026-09-24: "after getting up, relocalizing is the first thing").
    fn relocate_step(&mut self, robot: &mut dyn Body) {
        self.relocate_steps += 1;
        if self.relocate_steps == 1 {
            tracing::info!("map explore: on its feet without a pose; looking around for it before anything else");
        }
        let _ = stand(robot, RELOCATE_STAND_S);
        if robot.pose_trusted() {
            return;
        }
        let walked = self.relocate_steps > PANO_STEPS
            && match robot.frame() {
                Some(f) => {
                    let leg = json!({"vx": 0.3, "vyaw": 0.0, "walk_s": 1.0, "stop_s": 0.0});
                    self.guarded_step(robot, f.pose(), &leg).is_ok()
                }
                None => false,
            };
        if walked {
            tracing::info!(steps = self.relocate_steps, "map explore: a circle seen and no pose; a short leg to see from elsewhere");
        } else {
            let turned = self.turn_in_place(robot, 1.0, PANO_STEP_RAD);
            tracing::info!(turned_deg = ?turned.map(|t| format!("{:.0}", t.to_degrees())), steps = self.relocate_steps, "map explore: no pose yet, turning to look elsewhere");
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::Cell;

    /// The progress share: floor known over floor known plus the unknown a
    /// frontier reaches inside the walls; a walled-in pocket is not left
    /// to explore.
    #[test]
    fn the_share_explored_leaves_out_walled_pockets() {
        let (rows, cols) = (20, 20);
        let mut cells = vec![Cell::Unknown; rows * cols];
        for r in 0..rows {
            for c in 0..cols {
                let border = r == 0 || c == 0 || r == rows - 1 || c == cols - 1;
                cells[r * cols + c] = if border { Cell::Wall } else if c < 10 { Cell::Free } else { Cell::Unknown };
            }
        }
        // A sofa's inside: unknown, walled in, in the known half.
        for r in 4..8 {
            for c in 3..7 {
                let edge = r == 4 || r == 7 || c == 3 || c == 6;
                cells[r * cols + c] = if edge { Cell::Wall } else { Cell::Unknown };
            }
        }
        let g = Grid { rows, cols, x_min: 0.0, y_min: 0.0, cell_m: 0.05, cells };
        let (share, free, open) = explored_share(&g);
        assert_eq!(open, 18 * 9, "the unknown half, not the pocket");
        assert!((share - free as f64 / (free + open) as f64).abs() < 1e-9 && share > 0.45 && share < 0.55, "{share}");
    }

    /// The largest unknown piece touching known floor: a bed's footprint in
    /// a mapped room is small, an unseen room is not.
    #[test]
    fn the_largest_unknown_piece_tells_a_bed_from_a_room() {
        let (rows, cols) = (100, 100);
        let mut cells = vec![Cell::Free; rows * cols];
        for r in 0..rows {
            for c in 0..cols {
                if r == 0 || c == 0 || r == rows - 1 || c == cols - 1 {
                    cells[r * cols + c] = Cell::Wall;
                }
            }
        }
        // A bed, 1.0 x 1.5 m, unknown under it and open on its sides.
        for r in 10..40 {
            for c in 10..30 {
                cells[r * cols + c] = Cell::Unknown;
            }
        }
        let g = Grid { rows, cols, x_min: 0.0, y_min: 0.0, cell_m: 0.05, cells: cells.clone() };
        let bed = largest_unknown_piece_m2(&g);
        assert!((bed - 1.5).abs() < 1e-9 && bed < DONE_PIECE_M2, "{bed}");
        // A room of 2.5 x 2.5 m not seen yet.
        for r in 40..90 {
            for c in 45..95 {
                cells[r * cols + c] = Cell::Unknown;
            }
        }
        let g = Grid { rows, cols, x_min: 0.0, y_min: 0.0, cell_m: 0.05, cells };
        assert!(largest_unknown_piece_m2(&g) > DONE_PIECE_M2);
    }

    /// A 6 × 4 m house of two rooms joined by a door, drawn on a 12 × 12 m
    /// grid turned `deg` from the house: room A seen (free, a bed's unknown
    /// footprint in it), room B seen or not (its walls seen either way),
    /// the outer wall with a 0.6 m gap or not, and unknown outside.
    fn house(deg: f64, b_seen: bool, gap: bool) -> Grid {
        let (cell, n) = (0.05, 240);
        let (sn, cs) = deg.to_radians().sin_cos();
        let mut cells = vec![Cell::Unknown; n * n];
        for r in 0..n {
            for c in 0..n {
                // The cell's centre about the grid's, turned back to the house.
                let (x, y) = ((c as f64 + 0.5) * cell - 6.0, (r as f64 + 0.5) * cell - 6.0);
                let (hx, hy) = (x * cs + y * sn + 3.0, -x * sn + y * cs + 2.0);
                let w = 0.075;
                if !(-w..=6.0 + w).contains(&hx) || !(-w..=4.0 + w).contains(&hy) {
                    continue;
                }
                let outer = hx < w || hx > 6.0 - w || hy < w || hy > 4.0 - w;
                let gap_here = gap && hy < w && (1.0..1.6).contains(&hx);
                let door = (1.5..2.3).contains(&hy);
                cells[r * n + c] = if outer && !gap_here || (hx - 3.5).abs() < w && !door {
                    Cell::Wall
                } else if outer {
                    Cell::Unknown
                } else if hx < 3.5 && (0.5..1.5).contains(&hx) && (2.0..3.5).contains(&hy) {
                    Cell::Unknown
                } else if hx < 3.5 || b_seen {
                    Cell::Free
                } else {
                    Cell::Unknown
                };
            }
        }
        Grid { rows: n, cols: n, x_min: -6.0, y_min: -6.0, cell_m: cell, cells }
    }

    /// The house's progress does not depend on how the map is turned: a
    /// map started where the duck stood is turned as the duck was, and its
    /// grid's corners beyond the walls are not house (casa_grande from the
    /// kitchen, 2026-10-02: 55 % and a 15.4 m² piece where the same house
    /// on its own axes read 80 % and 2.7). An unseen room behind a door
    /// still counts, whatever the turn; a gap in the outer wall lets in
    /// nothing from beyond it — what lies past the walls' box is not house.
    #[test]
    fn the_house_reads_the_same_however_the_map_is_turned() {
        for (b_seen, gap) in [(true, false), (true, true), (false, false), (false, true)] {
            let (share0, _, open0) = explored_share(&house(0.0, b_seen, gap));
            let piece0 = largest_unknown_piece_m2(&house(0.0, b_seen, gap));
            if b_seen {
                // Only the bed is left: 1.5 m², and the house is mapped.
                assert!((piece0 - 1.5).abs() < 0.15 && share0 > 0.9, "aligned {share0} {piece0}");
            } else {
                // Room B, 2.5 × 4 m less its walls, is left: not mapped.
                assert!(piece0 > DONE_PIECE_M2 && share0 < 0.6, "aligned {share0} {piece0}");
            }
            for deg in [30.0, 200.0, 287.0] {
                let g = house(deg, b_seen, gap);
                let (share, _, open) = explored_share(&g);
                let piece = largest_unknown_piece_m2(&g);
                let cell2 = g.cell_m * g.cell_m;
                assert!((share - share0).abs() < 0.03, "{deg}° b_seen {b_seen} gap {gap}: {share} vs {share0}");
                assert!(
                    (open as f64 - open0 as f64).abs() * cell2 < 0.6,
                    "{deg}° b_seen {b_seen} gap {gap}: left {} vs {} m²",
                    open as f64 * cell2,
                    open0 as f64 * cell2
                );
                assert!((piece - piece0).abs() < 0.6, "{deg}° b_seen {b_seen} gap {gap}: piece {piece} vs {piece0}");
                assert_eq!(piece < DONE_PIECE_M2, piece0 < DONE_PIECE_M2);
            }
        }
    }

    /// One frame's "Missing" is not a hole; two frames' is. Edges of
    /// obstacles go on the books from one frame as before.
    #[test]
    fn a_hole_needs_two_frames_to_be_believed() {
        let once = vec![(0usize, ((1.0, 1.0), DROP_RADIUS_M)), (0, ((1.1, 1.0), DROP_RADIUS_M))];
        assert!(Job::vote_drops(&once).is_empty(), "a single frame's hole stays off the books");
        let twice = vec![(0usize, ((1.0, 1.0), DROP_RADIUS_M)), (1, ((1.03, 1.02), DROP_RADIUS_M))];
        assert_eq!(Job::vote_drops(&twice).len(), 2);
        let edge = vec![(0usize, ((2.0, 2.0), OBSTACLE_RADIUS_M))];
        assert_eq!(Job::vote_drops(&edge).len(), 1, "an obstacle edge is cheap to keep");
    }

/// The step back at house2's stairwell that fell (2026-09-26): the body at
/// the hole's north-east corner, nose to the rim, the rim ahead. The
/// model's path backs away from it and passed; the body turned the other
/// way than the model has it and the nose swung over the hole. With the
/// rim at hand, no blind step back — at the true pose and at the map's.
#[test]
fn no_blind_step_back_with_a_drop_at_hand() {
    // The stairwell's rim, x -0.4..0, y -1.4..-0.7, a point every 10 cm.
    let mut rim = Vec::new();
    for i in 0..=4 {
        let x = -0.4 + 0.1 * f64::from(i);
        rim.push((x, -0.7));
        rim.push((x, -1.4));
    }
    for i in 1..7 {
        let y = -1.4 + 0.1 * f64::from(i);
        rim.push((-0.4, y));
        rim.push((0.0, y));
    }
    let job = Job::to_goal((-3.44, -2.6), 300.0, std::time::Instant::now()).with_books(rim);
    assert!(job.drop_on_back((-0.01, -0.46, -1.30), 1.0, 1.5, DROP_PATH_MARGIN_M).is_none(), "the model's path is clear");
    assert!(job.drop_at_hand((-0.06, -0.56, -1.11)), "the truth");
    assert!(job.drop_at_hand((-0.01, -0.46, -1.30)), "the map");
    assert!(!job.drop_at_hand((0.3, -0.2, -1.30)));
}

/// The boot's search is no house's map: it has no name, its books are its
/// own, and it stays so until a saved map is adopted — the one thing that
/// ends it (casa_arredata, 2026-09-26: the search saved over the house).
#[test]
fn the_boots_search_is_no_houses_map_until_one_is_adopted() {
    let dir = std::env::temp_dir().join(format!("quack-nav-search-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let h = ExploreHandle::new().with_ground(dir.join("places.json").to_str().unwrap());
    h.map_named("house");
    h.update(|s| s.local = vec![((1.0, 1.0), DROP_RADIUS_M)]);
    assert!(!h.searching());
    h.map_searching();
    assert!(h.searching());
    assert_eq!(h.map_name(), None, "the search has no name to save under");
    assert!(h.status().local.is_empty(), "the house's books are not the search's");
    h.map_named("house");
    assert!(!h.searching());
    assert_eq!(h.map_name().as_deref(), Some("house"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn the_ground_book_keeps_the_drops_the_body_never_walked_over() {
    let dir = std::env::temp_dir().join(format!("quack-nav-ground-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let places = dir.join("places.json");
    let h = ExploreHandle::new().with_ground(places.to_str().unwrap());
    h.name_live_map("twin");
    h.update(|s| {
        s.local = vec![((1.0, 1.0), DROP_RADIUS_M), ((3.0, 3.0), DROP_RADIUS_M), ((5.0, 5.0), OBSTACLE_RADIUS_M)];
        // The body's centre 4 cm from the first drop: it stood on it.
        s.trail = vec![(0.0, 0.0), (1.03, 1.02), (3.2, 3.1)];
    });
    h.keep_ground();
    // A fresh handle, the same file: the map's drops come back, minus the
    // one the body walked over and the obstacle edge; the trail point
    // beside the kept drop comes back as a lane — a lane, not a trail:
    // nothing this body has walked yet (rim2, 2026-09-17).
    let h2 = ExploreHandle::new().with_ground(places.to_str().unwrap());
    h2.map_named("twin");
    assert_eq!(h2.status().local, vec![((3.0, 3.0), DROP_RADIUS_M)]);
    assert_eq!(h2.status().lanes, vec![(3.2, 3.1)]);
    assert!(h2.status().trail.is_empty());
    // A drop the guard books beside that lane survives the next keep:
    // the lane is not a place the body stood.
    h2.update(|s| s.local.push(((3.25, 3.0), DROP_RADIUS_M)));
    h2.keep_ground();
    let h3 = ExploreHandle::new().with_ground(places.to_str().unwrap());
    h3.map_named("twin");
    assert_eq!(h3.status().local.len(), 2, "the re-booked rim point stays");
    h2.map_named("other");
    assert!(h2.status().local.is_empty());
    assert!(h2.status().lanes.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_new_job_inherits_the_drops_and_the_trail() {
    let mut s = ExploreStatus { state: State::Done, ..ExploreStatus::default() };
    s.local = vec![((-0.16, -0.60), DROP_RADIUS_M), ((1.0, 1.0), OBSTACLE_RADIUS_M)];
    s.trail = vec![(0.0, 0.0), (0.5, 0.0)];
    let (drops, trail) = ExploreStatus::begin_job(&mut s);
    assert_eq!(drops, vec![((-0.16, -0.60), DROP_RADIUS_M)], "holes carry over, obstacle edges do not");
    assert_eq!(trail, vec![(0.0, 0.0), (0.5, 0.0)]);
    assert_eq!(s.state, State::Running);
    assert_eq!(s.local, drops, "the fresh status shows them too");
    assert_eq!(s.trail, trail);
}

/// A hole booked lately follows the map's correction of the pose it was
/// booked on: the odometry did not jump, the map's pose did, and the
/// point moves by the same correction. An old anchor is let go, a point
/// moved under 2 cm is left, and the odometry's drift in between is
/// taken as part of the move.
#[test]
    fn a_hole_booked_lately_follows_the_maps_correction_of_the_pose() {
        let now = Instant::now();
        let mut job = Job::new(vec![], 60.0, false, now);
        // Booked at a map pose (2.0, 0.5, −π/2) that odometry had at
        // (10.0, 10.0, 0.0): the rim 0.35 m ahead-south, at (2.0, 0.15).
        let map_pose = (2.0, 0.5, -std::f64::consts::FRAC_PI_2);
        let odom_pose = (10.0, 10.0, 0.0);
        job.local.push(((2.0, 0.15), DROP_RADIUS_M));
        job.anchor_drop((2.0, 0.15), map_pose, odom_pose, now);
        job.local.push(((5.0, 5.0), DROP_RADIUS_M));
        job.anchor_drop((5.0, 5.0), map_pose, odom_pose, now);
        // The map corrects the pose 0.25 m north (the duck was farther
        // north than it believed); the odometry stays.
        let corrected = (2.0, 0.25, -std::f64::consts::FRAC_PI_2);
        let moved = job.reanchor_drops(corrected, odom_pose, now + Duration::from_secs(5));
        assert_eq!(moved, 2);
        let rim = job.local.iter().find(|(p, _)| (p.0 - 2.0).abs() < 1e-6).unwrap().0;
        assert!((rim.1 - (-0.10)).abs() < 1e-6, "{rim:?}: the rim moved south with the pose");
        // The same pose again: nothing to move.
        assert_eq!(job.reanchor_drops(corrected, odom_pose, now + Duration::from_secs(6)), 0);
        // Past ANCHOR_RECENT_S the anchors are let go: a later correction
        // leaves the points where they are.
        assert_eq!(job.reanchor_drops(map_pose, odom_pose, now + Duration::from_secs_f64(ANCHOR_RECENT_S + 1.0)), 0);
        assert!(job.anchors.is_empty());
        assert!((job.local[0].0.1 - (-0.10)).abs() < 1e-6);
    }

/// Standing on a booked drop strikes it, and the reach booked behind
/// it; an obstacle edge and a far drop stay.
#[test]
    fn standing_on_a_booked_drop_strikes_it() {
        let mut job = Job::new(vec![], 60.0, false, Instant::now());
        job.local = vec![
            ((0.0, 0.0), DROP_RADIUS_M),
            ((0.1, 0.0), DROP_RADIUS_M),   // the reach behind the rim
            ((0.2, 0.0), DROP_RADIUS_M),
            ((0.05, 0.05), OBSTACLE_RADIUS_M),
            ((3.0, 3.0), DROP_RADIUS_M),
        ];
        job.strike_drops_under((0.02, 0.01));
        // What is under the body goes — the rim point 2 cm off; the reach
        // point 8 cm off is not under the body (STRIKE_M is 6 cm, the
        // user's rule, 2026-09-21: only where it walked with its body).
        assert_eq!(job.local.len(), 4, "{:?}", job.local);
        assert!(!job.local.iter().any(|(p, _)| *p == (0.0, 0.0)));
        assert!(job.local.iter().any(|(p, _)| *p == (0.1, 0.0)));
        assert!(job.local.iter().any(|(p, _)| *p == (0.2, 0.0)));
        assert!(job.local.iter().any(|(p, _)| *p == (3.0, 3.0)));
        assert!(job.local.iter().any(|(_, r)| *r == OBSTACLE_RADIUS_M));
    }


    /// A look took the head when robotd's published pitch went half way
    /// to the look's; somebody steering it leaves it at theirs. The pitches
    /// are the twin's (2026-12-08): a look at 0.87 rad, a client's -0.3.
    #[test]
    fn a_look_took_the_head_unless_somebody_else_steers_it() {
        let h = |pitch: f64| Some([0.0, pitch, 0.0, 0.0]);
        assert!(look_took(h(0.15), Some(0.87), h(0.86)), "the look's pitch is shown");
        assert!(look_took(h(0.0), Some(0.87), h(0.6)), "still slewing, past half way");
        assert!(!look_took(h(-0.3), Some(0.87), h(-0.3)), "a client steering at 20 Hz");
        assert!(!look_took(h(-0.3), Some(0.87), h(-0.1)), "one tick of ours, then theirs");
        assert!(look_took(None, Some(0.87), None), "no stream: nothing to go by");
        assert!(look_took(h(0.85), Some(0.87), h(0.2)), "the head was already there");
        assert!(look_took(h(0.0), None, h(0.0)), "no joints in the answer");
    }

    /// A job's own handle suspends its job (a look waiting for the head)
    /// and sees a stop end the wait.
    #[test]
    fn a_job_s_own_handle_suspends_it_and_sees_a_stop() {
        let parent = ExploreHandle::new();
        parent.update(|s| s.state = State::Running);
        let child = parent.child();
        assert!(child.suspend(crate::others::HEAD, "another client steers the head").unwrap());
        assert_eq!(parent.status().to_json()["state"], "suspended");
        assert!(!child.stopped_while_suspended());
        parent.set_head_seen([0.0, -0.3, 0.0, 0.0]);
        assert_eq!(child.head_seen(), Some([0.0, -0.3, 0.0, 0.0]), "the head seen is shared");
        parent.request_stop();
        assert!(child.stopped_while_suspended());
    }

    /// A running job is held still by holders and resumes when the last
    /// lets go; each suspension that ends is counted with its time, for the
    /// job to replan and stretch its budget; a stop ends a suspension and
    /// says so to a leg waiting it out; nothing but a running job or the
    /// duck's own search can be suspended.
    #[test]
    fn a_job_is_suspended_by_holders_and_resumes_when_the_last_lets_go() {
        let h = ExploreHandle::new();
        assert!(h.suspend("game", "a ball").unwrap_err().contains("no job runs"));
        // The duck finding itself on its own is suspended the same way.
        for state in [State::Searching, State::Relocalizing] {
            h.update(|s| s.state = state);
            assert!(h.suspend("game", "a ball").unwrap());
            assert_eq!(h.status().to_json()["state"], "suspended");
            std::thread::sleep(Duration::from_millis(20));
            assert!(h.held_so_far() >= Duration::from_millis(20), "the search's time stretches");
            assert!(h.resume("game"));
            assert!(h.take_rise_owed());
            assert_eq!(h.status().to_json()["state"], state.as_str());
        }
        *h.suspension.lock().unwrap() = Suspension::default();
        h.update(|s| s.state = State::Running);
        assert_eq!(h.suspensions(), (0, Duration::ZERO));
        assert!(h.suspend("game", "a ball").unwrap());
        assert!(!h.suspend("game", "the ball again").unwrap(), "the same holder only changes the why");
        assert!(h.suspend("face", "a person").unwrap());
        let st = h.status().to_json();
        assert_eq!(st["state"], "suspended");
        assert_eq!(st["suspended"]["by"][0]["why"], "the ball again");
        assert_eq!(st["suspended"]["by"][1]["holder"], "face");
        assert!(h.busy(), "a suspended job is still the job");
        std::thread::sleep(Duration::from_millis(30));
        assert!(h.resume("game"));
        assert!(h.is_suspended(), "another holder holds it");
        assert!(!h.resume("game"), "already let go");
        assert!(!h.take_rise_owed(), "nothing ended yet");
        assert!(h.resume("face"));
        assert!(!h.is_suspended());
        assert!(h.take_rise_owed(), "the next leg stands a sitting body up");
        assert!(!h.take_rise_owed(), "once");
        let (ended, held) = h.suspensions();
        assert_eq!(ended, 1);
        assert!(held >= Duration::from_millis(30), "{held:?}");
        assert_eq!(h.status().to_json()["state"], "running");
        assert!(h.status().to_json()["suspended"].is_null());

        // A leg of the job's own (its child handle) waits a suspension out,
        // and is left: the job plans again from where the duck stands.
        let child = h.child();
        assert_eq!(child.wait_out_suspension(|_| panic!("nothing to wait for")), Ok(()));
        h.suspend("game", "a ball").unwrap();
        let waiter = std::thread::spawn({
            let child = child.clone();
            move || child.wait_out_suspension(std::thread::sleep)
        });
        std::thread::sleep(Duration::from_millis(150));
        assert!(!waiter.is_finished(), "the leg waits while suspended");
        h.resume("game");
        assert_eq!(waiter.join().unwrap(), Err(SUSPENDED.to_string()));

        // A stop while suspended: the holders forgotten, the leg told.
        h.suspend("game", "a ball").unwrap();
        let waiter = std::thread::spawn({
            let child = child.clone();
            move || child.wait_out_suspension(std::thread::sleep)
        });
        std::thread::sleep(Duration::from_millis(150));
        h.request_stop();
        assert!(!h.is_suspended());
        assert_eq!(waiter.join().unwrap(), Err("stopped while suspended".to_string()));
        assert_eq!(h.suspensions().0, 3);
    }
}
