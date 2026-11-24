//! The simulated duck as quack-navd's journey sees a body
//! (`quack_nav::explore::Body`): timed moves, stands, a map frame once a
//! second, the depth stream at 15 Hz, odometry — over a [`World`] whose
//! movers move while the duck walks and while it stands.
//!
//! The gait is the paper twin's, its numbers from [`Calib`]: forward speed
//! per vx, yaw per unit with a veer on "straight" legs, short pulses that
//! turn by what the gait happens to do, no turn in place below the dead
//! zone, backing only with a positive yaw from a standstill. A step into
//! something ends the move there (a bump); a step over a hole's edge is a
//! fall, and the run ends.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use quack_nav::cliff::{CliffStatus, StreamState};
use quack_nav::explore::{Body, ExploreHandle};
use quack_nav::map::MapFrame;
use serde_json::{Value, json};

use crate::calib::Calib;
use crate::scenarios::Scenario;
use crate::world::World;
use crate::{Rng, dist};

const DT: f64 = 0.1;
/// Frames older than this are dropped: the journey reads three seconds
/// (`cliff::MEMORY`), the pilot 1.4.
const KEEP_S: f64 = 3.5;
/// A stand this long is a stand for the mapper: the pose is corrected.
const STAND_CORRECTS_S: f64 = 1.5;
/// The head pitched down for a look at the floor ahead (`look_down`).
pub const LOOK_PITCH_RAD: f64 = -0.69;
/// The head's sweep at a stand.
const SWEEP: f64 = 0.8;
/// A turn's coast is given out with this time constant (the twin's
/// coasts are over within ~0.4 s of the twist's end).
const COAST_TAU_S: f64 = 0.15;
/// How long robotd holds a move command nobody refreshes or ends (its
/// deadman, 500 ms): a turn in place's last chunk goes on that long past
/// the explorer's close unless it sends a stop (`Body::stop`). The coast
/// fitted from the traces (`rl_calib`'s `turn_coast_rad`, the yaw past the
/// turn's stop by odometry to the next event) holds this and the gait's
/// own coast in one; the hold is given out as the command, the rest as
/// the body's. A walking leg's hold is not modelled: the speed fitted
/// from the traces covers it.
const DEADMAN_S: f64 = 0.5;

/// What the body did since the brain last asked (the reward's terms).
#[derive(Debug, Clone, Default)]
pub struct Since {
    pub walked_forward_s: f64,
    pub walked_back_s: f64,
    pub bumps: u32,
    pub mover_bumps: u32,
    pub stood_s: f64,
    /// Tip-overs the duck got up from (see `Calib::getup_s`).
    pub tips: u32,
}

pub struct Sim {
    pub world: World,
    pub calib: Calib,
    pub rng: Rng,
    t0: Instant,
    pub t: f64,
    // truth
    pub x: f64,
    pub y: f64,
    pub yaw: f64,
    pub fell: bool,
    /// maploc no longer vouches for the pose, the duck on its feet.
    pub pose_lost: bool,
    /// The fall was a tip-over against something, not a hole.
    pub tipped: bool,
    contact_free: bool,
    pub bumps: u32,
    pub mover_bumps: u32,
    /// Tip-overs the duck got up from.
    pub tips: u32,
    /// A tip-over this tick, to get up from once the move stops.
    down: bool,
    /// Until then the mapper does not correct the pose (it lost it in the
    /// fall: see [`POSE_BACK_S`]).
    lost_until: f64,
    pub path_m: f64,
    pub min_hole_m: f64,
    pub min_static_m: f64,
    last_walk: Option<f64>,
    /// The turn still due after a turn in place stopped (rad, signed):
    /// given out over the next ticks, whatever the body is told then.
    coast_due: f64,
    /// A turn in place's last command, left in robotd: (vx, vyaw, held
    /// until), given out at the next stand unless a stop ends it first
    /// (see [`DEADMAN_S`]).
    stale: Option<(f64, f64, f64)>,
    // the map's pose: truth + err + bias, published every map_period_s
    err: (f64, f64, f64),
    pub bias: (f64, f64),
    shown: (f64, f64, f64),
    next_map_t: f64,
    map_seq: u64,
    // odometry: its own frame, drifting
    odom: (f64, f64, f64),
    // the map
    cells_b64: String,
    grid_x0: f64,
    grid_y0: f64,
    rows: u32,
    cols: u32,
    // the sensor
    cliff: CliffStatus,
    next_frame_t: f64,
    seq: u64,
    head: f64,
    /// The head's pitch from rest (a look at the floor ahead), radians.
    look: f64,
    pub since: Since,
    /// What a bench draws: the true track (t, x, y, yaw) every 0.2 s, and
    /// the contacts (t, kind, x, y).
    pub track: Vec<(f64, f64, f64, f64)>,
    pub contacts: Vec<(f64, &'static str, f64, f64)>,
    /// Where the movers stood at each point of the track.
    pub mover_track: Vec<Vec<(f64, f64)>>,
    /// Ends the journey at a fall or past the deadline.
    pub handle: Option<ExploreHandle>,
    pub deadline_s: f64,
}

/// How long after getting up the pose was the map's again: the MuJoCo
/// twin's nine falls, the one never found again as the 300 s budget.
const POSE_BACK_S: [f64; 9] = [7.6, 8.0, 8.9, 9.6, 10.4, 27.4, 101.5, 300.0, 321.4];

pub fn b64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = chunk.iter().enumerate().fold(0u32, |acc, (i, b)| acc | (u32::from(*b) << (16 - 8 * i)));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

impl Sim {
    pub fn new(s: &Scenario, calib: Calib, seed: u64) -> Self {
        let (codes, grid) = s.world.raster(s.bias);
        let mut b = Self {
            world: s.world.clone(),
            calib,
            rng: Rng::new(seed ^ 0xB0D7),
            t0: Instant::now(),
            t: 0.0,
            x: s.start.0,
            y: s.start.1,
            yaw: crate::wrap(s.start.2),
            fell: false,
            pose_lost: false,
            tipped: false,
            contact_free: true,
            bumps: 0,
            mover_bumps: 0,
            tips: 0,
            down: false,
            lost_until: 0.0,
            path_m: 0.0,
            min_hole_m: f64::INFINITY,
            min_static_m: f64::INFINITY,
            last_walk: None,
            coast_due: 0.0,
            stale: None,
            err: (0.0, 0.0, 0.0),
            bias: s.bias,
            shown: (0.0, 0.0, 0.0),
            next_map_t: 0.0,
            map_seq: 0,
            odom: (0.0, 0.0, 0.0),
            cells_b64: b64(&codes),
            grid_x0: grid.x_min,
            grid_y0: grid.y_min,
            rows: grid.rows as u32,
            cols: grid.cols as u32,
            cliff: CliffStatus { stream: StreamState::Serving, body_seen: true, ..CliffStatus::default() },
            next_frame_t: 0.0,
            seq: 0,
            head: 0.0,
            look: 0.0,
            since: Since::default(),
            track: Vec::new(),
            contacts: Vec::new(),
            mover_track: Vec::new(),
            handle: None,
            deadline_s: f64::INFINITY,
        };
        b.publish_map();
        b
    }

    pub fn instant(&self) -> Instant {
        self.t0 + Duration::from_secs_f64(self.t)
    }

    pub fn truth(&self) -> (f64, f64, f64) {
        (self.x, self.y, self.yaw)
    }

    /// The pose the map would publish now.
    fn map_pose_now(&mut self) -> (f64, f64, f64) {
        let j = self.calib.pose_jitter_m;
        (
            self.x + self.err.0 + self.bias.0 + j * self.rng.gauss(),
            self.y + self.err.1 + self.bias.1 + j * self.rng.gauss(),
            crate::wrap(self.yaw + self.err.2 + 0.3 * j * self.rng.gauss()),
        )
    }

    fn publish_map(&mut self) {
        self.shown = self.map_pose_now();
        self.map_seq += 1;
        self.next_map_t = self.t + self.calib.map_period_s;
    }

    /// Time passes by `dt` with the body doing (v, w); returns false when
    /// the body met something (and did not move).
    fn tick(&mut self, dt: f64, v: f64, w: f64, walking: bool) -> bool {
        // Against something, the body still turns, and slides along it by
        // what of the step is along its face — at half the speed, the feet
        // scuffing (a counted bump all the same).
        let mut moved = true;
        let r = self.calib.body_r;
        let (dx, dy) = (v * dt * self.yaw.cos(), v * dt * self.yaw.sin());
        let mut to = (self.x + dx, self.y + dy);
        let mut tip = false;
        if v.abs() > 1e-9 {
            let blocked = |p: (f64, f64)| self.world.static_collides(p.0, p.1, r) || self.world.mover_collides(p.0, p.1, r).is_some();
            if blocked(to) {
                // Once per move (`walk` counts one bump a move): the duck
                // may tip over against what it met.
                let first = self.contact_free;
                self.contact_free = false;
                if self.world.mover_collides(to.0, to.1, r).is_some() {
                    self.mover_bumps += 1;
                    self.since.mover_bumps += 1;
                    tip = first && self.rng.chance(self.calib.mover_fall_p);
                } else {
                    let post = self.world.posts.iter().any(|p| dist(to, (p.x, p.y)) < r + p.r);
                    tip = first && self.rng.chance(if post { self.calib.post_fall_p } else { self.calib.bump_fall_p });
                    tracing::debug!(at = ?(self.x, self.y, self.yaw), v, w, clear = self.world.static_clearance(self.x, self.y) - r, "sim: bump");
                    self.bumps += 1;
                    self.since.bumps += 1;
                }
                moved = false;
                let slides = [(self.x + 0.5 * dx, self.y), (self.x, self.y + 0.5 * dy)];
                let best = slides.iter().filter(|p| !blocked(**p)).max_by(|a, b| dist(**a, (self.x, self.y)).total_cmp(&dist(**b, (self.x, self.y))));
                to = best.copied().unwrap_or((self.x, self.y));
            }
        }
        if !moved {
            let kind = if self.world.mover_collides(self.x + dx, self.y + dy, r).is_some() { "mover" } else { "bump" };
            if self.contacts.last().is_none_or(|c| self.t - c.0 > 0.5) {
                self.contacts.push((self.t, kind, self.x, self.y));
            }
        }
        if tip {
            if self.calib.getup_s > 0.0 {
                self.down = true;
            } else {
                self.tip_over();
            }
            self.contacts.push((self.t, "tip", self.x, self.y));
        }
        let ds = dist(to, (self.x, self.y));
        let dyaw = w * dt;
        self.x = to.0;
        self.y = to.1;
        self.yaw = crate::wrap(self.yaw + dyaw);
        if ds > 0.0 {
            self.path_m += ds;
            self.min_hole_m = self.min_hole_m.min(self.world.hole_clearance(self.x, self.y));
            self.min_static_m = self.min_static_m.min(self.world.static_clearance(self.x, self.y) - r);
        }
        // Odometry and the map's error drift with the motion.
        let c = &self.calib;
        let (exy, eyaw) = (c.odom_xy_per_m * ds, c.odom_yaw_per_rad * dyaw.abs());
        let (g1, g2, g3, g4, g5, g6) = (self.rng.gauss(), self.rng.gauss(), self.rng.gauss(), self.rng.gauss(), self.rng.gauss(), self.rng.gauss());
        let sign = if v >= 0.0 { 1.0 } else { -1.0 };
        self.odom.2 = crate::wrap(self.odom.2 + dyaw + eyaw * g1);
        self.odom.0 += sign * ds * self.odom.2.cos() + exy * g2;
        self.odom.1 += sign * ds * self.odom.2.sin() + exy * g3;
        self.err.0 += exy * g4;
        self.err.1 += exy * g5;
        self.err.2 += eyaw * g6;
        if self.track.last().is_none_or(|p| self.t - p.0 >= 0.2) {
            self.track.push((self.t, self.x, self.y, self.yaw));
            self.mover_track.push(self.world.movers.iter().map(|m| (m.x, m.y)).collect());
        }
        if !self.fell && self.world.in_hole(self.x, self.y) {
            self.contacts.push((self.t, "hole", self.x, self.y));
            self.fell = true;
            if let Some(h) = &self.handle {
                h.request_stop();
            }
        }
        // The rest of the house.
        let duck = (self.x, self.y);
        let mut rng = self.rng.clone();
        self.world.step_movers(dt, &mut rng, duck, r);
        self.rng = rng;
        self.t += dt;
        // The sensor's frames, the map's frame.
        while self.next_frame_t <= self.t {
            self.seq += 1;
            let at = self.t0 + Duration::from_secs_f64(self.next_frame_t);
            let mut rng = self.rng.clone();
            let mut f = self.world.sense((self.x, self.y, self.yaw), self.head, self.look, walking, &self.calib, &mut rng, self.seq, at);
            f.odom = Some(self.odom);
            self.rng = rng;
            self.cliff.frames += 1;
            self.cliff.recent.push(f);
            self.next_frame_t += 1.0 / self.calib.tof_hz;
        }
        let keep = self.instant() - Duration::from_secs_f64(KEEP_S.min(self.t));
        self.cliff.recent.retain(|f| f.at >= keep);
        if self.t >= self.next_map_t {
            self.publish_map();
        }
        if self.t > self.deadline_s
            && let Some(h) = &self.handle
        {
            h.request_stop();
        }
        moved
    }

    /// A timed move, as the gait answers (vx, vyaw) (the paper twin's
    /// model, its numbers from the calibration).
    pub fn walk(&mut self, vx: f64, vyaw: f64, secs: f64) {
        self.walk_for(vx, vyaw, secs);
        // A spin's last command stays in robotd to its deadman.
        let spin = vx.abs() < 0.05 && vyaw != 0.0;
        self.stale = spin.then(|| (vx, vyaw, self.t + DEADMAN_S));
    }

    /// What of a stand the last spin's command still eats, unstopped: the
    /// body turns on for it; the rest of the stand is returned.
    fn hold_stale(&mut self, secs: f64) -> f64 {
        let Some((vx, vyaw, until)) = self.stale else { return secs };
        if secs <= 0.0 {
            return secs;
        }
        let held = (until - self.t).min(secs);
        if held <= 0.0 {
            self.stale = None;
            return secs;
        }
        self.walk_for(vx, vyaw, held);
        self.stale = (until > self.t + 1e-9).then_some((vx, vyaw, until));
        secs - held
    }

    /// A stop sent: the command ends now; what the gait itself still
    /// coasts is still due.
    pub fn stop(&mut self) {
        self.stale = None;
    }

    /// The ticks of a move, the command as given.
    fn walk_for(&mut self, vx: f64, vyaw: f64, secs: f64) {
        let c = self.calib.clone();
        let spinning = vx.abs() < 0.05;
        let can_spin = self.last_walk.is_some_and(|w| self.t - w < 1.5);
        let pulse_gain = if vx > 0.05 && secs <= 0.8 && vyaw.abs() > 0.3 { (c.pulse_gain(vyaw) + c.pulse_gain_sd * self.rng.gauss()).clamp(-0.6, 2.2) } else { 1.0 };
        let speed_k = (1.0 + c.speed_sd * self.rng.gauss()).clamp(0.5, 1.5);
        let turn_k = (1.0 + c.turn_sd * self.rng.gauss()).clamp(0.5, 1.5);
        self.head = 0.0;
        let n = (secs / DT).ceil().max(1.0);
        let dt = secs / n;
        let (b0, m0, sb0, sm0) = (self.bumps, self.mover_bumps, self.since.bumps, self.since.mover_bumps);
        self.contact_free = true;
        for _ in 0..n as usize {
            let (v, w) = if vx > 0.05 {
                // The veer is the gait's, under every forward command: a
                // trim that cancels it (the ledger's) must find it there.
                // Until 2026-10-27 it was added under |vyaw| < 0.1 only,
                // and a trim past that turned the body the other way.
                (c.speed_at_03 * vx / 0.3 * speed_k, c.yaw_per_unit * vyaw * pulse_gain + c.straight_veer)
            } else if vx < -0.05 {
                if vyaw > 0.3 || can_spin { (-c.back_speed * speed_k, c.back_yaw_per_unit * vyaw) } else { (0.0, 0.0) }
            } else if let Some(w) = spinning.then(|| c.in_place_rate(vyaw)).flatten() {
                (0.0, w * turn_k)
            } else if spinning && can_spin && vyaw.abs() > 0.3 {
                (0.0, c.spin_rate * vyaw.signum() * turn_k)
            } else {
                (0.0, 0.0)
            };
            let in_place = v == 0.0 && w != 0.0;
            let w = if in_place { w } else { w + self.coast(dt) };
            let walking = v.abs() > 0.0 || w.abs() > 0.0;
            self.tick(dt, v, w, walking);
            if in_place {
                // The fitted coast less the deadman's hold at this rate:
                // the body's own (see [`DEADMAN_S`]).
                self.coast_due = (c.turn_coast_rad * turn_k - w.abs() * DEADMAN_S).max(0.0) * w.signum();
            }
            if v > 0.0 {
                self.since.walked_forward_s += dt;
            } else if v < 0.0 {
                self.since.walked_back_s += dt;
            }
            if self.fell {
                break;
            }
            if self.down {
                self.get_up();
                break;
            }
        }
        if vx.abs() > 0.05 {
            self.last_walk = Some(self.t);
        }
        // One bump per move, however many ticks it pushed.
        self.bumps = self.bumps.min(b0 + 1);
        self.mover_bumps = self.mover_bumps.min(m0 + 1);
        self.since.bumps = self.since.bumps.min(sb0 + 1);
        self.since.mover_bumps = self.since.mover_bumps.min(sm0 + 1);
    }

    /// A look at the floor ahead: the head pitched down `LOOK_PITCH_RAD`
    /// (what robotd's `robot.look` at (0.30, 0, −0.12) aims it) over a
    /// stand of `secs`, then back.
    pub fn look_down(&mut self, secs: f64) {
        self.look = LOOK_PITCH_RAD;
        self.stand(secs);
        self.look = 0.0;
    }

    /// Standing still for `secs`: the head sweeps, the movers move, and a
    /// stand long enough is the mapper's — the pose's error shrinks.
    pub fn stand(&mut self, secs: f64) {
        // The last spin's command first, to the deadman (see [`DEADMAN_S`]).
        let secs = self.hold_stale(secs);
        let n = (secs / DT).ceil();
        let dt = if n > 0.0 { secs / n } else { 0.0 };
        for k in 0..n as usize {
            // The head: centre, left, right, centre over the stand.
            let phase = if secs >= STAND_CORRECTS_S { (k as f64 * dt / secs * std::f64::consts::TAU).sin() } else { 0.0 };
            self.head = SWEEP * phase;
            let w = self.coast(dt);
            self.tick(dt, 0.0, w, w != 0.0);
            self.since.stood_s += dt;
        }
        self.head = 0.0;
        if secs >= STAND_CORRECTS_S && self.t >= self.lost_until {
            let k = self.calib.stand_keep;
            self.err = (self.err.0 * k, self.err.1 * k, self.err.2 * k);
            self.publish_map();
        }
    }

    /// The coast's share of this tick, as a yaw rate: most of it within
    /// [`COAST_TAU_S`] × 3 of the turn's stop.
    fn coast(&mut self, dt: f64) -> f64 {
        if self.coast_due == 0.0 {
            return 0.0;
        }
        let part = if self.coast_due.abs() < 1e-3 { self.coast_due } else { self.coast_due * (dt / COAST_TAU_S).min(1.0) };
        self.coast_due -= part;
        part / dt
    }

    /// Down against something, and up again after `getup_s`: the body
    /// lies still meanwhile and stands up turned, and the map's pose is off
    /// by what the fall did until the mapper finds it again. On the MuJoCo
    /// twin the pose was 0.2-0.4 m off after a fall (casa_ingombra's stick,
    /// relocalized 0.37 m from where it thought it was, 2026-10-21).
    fn get_up(&mut self) {
        self.down = false;
        self.tips += 1;
        self.since.tips += 1;
        self.tipped = true;
        self.coast_due = 0.0;
        let n = (self.calib.getup_s / DT).ceil() as usize;
        for _ in 0..n {
            self.tick(DT, 0.0, 0.0, false);
            if self.fell {
                return;
            }
        }
        let turn = 0.5 * self.rng.gauss();
        self.yaw = crate::wrap(self.yaw + turn);
        self.odom.2 = crate::wrap(self.odom.2 + turn);
        self.err.0 += 0.2 * self.rng.gauss();
        self.err.1 += 0.2 * self.rng.gauss();
        self.err.2 -= turn;
        self.lost_until = self.t + POSE_BACK_S[self.rng.pick(POSE_BACK_S.len())];
    }

    /// Down against something: the run ends as a fall's does.
    fn tip_over(&mut self) {
        if !self.fell {
            self.fell = true;
            self.tipped = true;
            if let Some(h) = &self.handle {
                h.request_stop();
            }
        }
    }

    pub fn take_since(&mut self) -> Since {
        std::mem::take(&mut self.since)
    }
}

/// The [`Sim`] behind a lock, as a `Body`: the journey drives it, and the
/// trainer's brain, called from inside the journey, reads the truth.
#[derive(Clone)]
pub struct SimBody(pub Arc<Mutex<Sim>>);

impl SimBody {
    pub fn new(sim: Sim) -> Self {
        Self(Arc::new(Mutex::new(sim)))
    }
    pub fn lock(&self) -> std::sync::MutexGuard<'_, Sim> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// The yaw sent for a yaw asked while walking forward: the gait ledger's
/// learned trim added, as the duck's body adds `[gait]`'s
/// (`quack_duck::body::trimmed`); nothing until one is learned, so the
/// bench is the bench.
fn trimmed(vx: f64, vyaw: f64) -> f64 {
    if vx > 0.0 { vyaw + quack_duck::gait::learned().yaw_trim.unwrap_or(0.0) } else { vyaw }
}

impl Body for SimBody {
    fn step(&mut self, args: &Value) -> Result<Value, String> {
        let mut s = self.lock();
        if s.fell {
            s.t += 1.0;
            return Err("the duck is seated or fallen: stand it up first (sit_toggle)".into());
        }
        let walk_s = args.get("walk_s").and_then(Value::as_f64).unwrap_or(0.0);
        let stop_s = args.get("stop_s").and_then(Value::as_f64).unwrap_or(0.0);
        if walk_s > 0.0 {
            let vx = args.get("vx").and_then(Value::as_f64).unwrap_or(0.3);
            let vyaw = args.get("vyaw").and_then(Value::as_f64).unwrap_or(0.0);
            s.walk(vx, trimmed(vx, vyaw), walk_s);
        }
        s.stand(stop_s);
        let f = s.frame_now();
        Ok(json!({"walked_s": walk_s, "stood_s": stop_s, "tracking": f.tracking, "pose": {"x": f.x, "y": f.y, "yaw": f.yaw}}))
    }

    fn blind_move(&mut self, args: &Value) -> Result<Value, String> {
        let vx = args.get("vx").and_then(Value::as_f64).unwrap_or(0.0);
        let vyaw = args.get("vyaw").and_then(Value::as_f64).unwrap_or(0.0);
        let secs = args.get("duration_s").and_then(Value::as_f64).unwrap_or(0.0);
        let mut s = self.lock();
        if s.fell {
            s.t += secs.max(0.1);
            return Err("fallen".into());
        }
        s.walk(vx, trimmed(vx, vyaw), secs);
        Ok(json!({"done": true, "walked_s": secs}))
    }

    fn stop(&mut self) -> Result<(), String> {
        self.lock().stop();
        Ok(())
    }

    fn look_down(&mut self, secs: f64) -> Result<(), String> {
        let mut s = self.lock();
        if s.fell {
            return Err("fallen".into());
        }
        s.look_down(secs);
        Ok(())
    }

    fn frame(&self) -> Option<MapFrame> {
        Some(self.lock().frame_now())
    }

    fn pose_trusted(&self) -> bool {
        let sim = self.lock();
        !sim.fell && !sim.pose_lost
    }

    fn frozen_map(&self) -> bool {
        true
    }

    fn cliff(&self) -> Option<CliffStatus> {
        let s = self.lock();
        let mut c = s.cliff.clone();
        c.odom_xy = Some((s.odom.0, s.odom.1));
        c.odom_yaw = Some(s.odom.2);
        Some(c)
    }

    fn now(&self) -> Instant {
        self.lock().instant()
    }

    fn sleep(&mut self, d: Duration) {
        self.lock().stand(d.as_secs_f64().max(DT));
    }
}

impl Sim {
    pub fn frame_now(&self) -> MapFrame {
        MapFrame {
            seq: self.map_seq,
            x: self.shown.0,
            y: self.shown.1,
            yaw: self.shown.2,
            tracking: !self.fell,
            x_min: self.grid_x0 as f32,
            y_min: self.grid_y0 as f32,
            cell_m: crate::world::CELL as f32,
            rows: self.rows,
            cols: self.cols,
            cells: self.cells_b64.clone(),
            n_submaps: 1,
            n_loops: 0,
            windows: 0,
            still: true,
            seated: self.fell,
            frozen: true,
            pose_sigma: None,
            resting: false,
            untrusted: false,
            off_map: false,
            rest_watch: None,
            band: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scenarios::generate;

    #[test]
    fn a_step_walks_at_the_gait_speed() {
        let s = generate(3, 0, Some("clutter"));
        let mut c = Calib { speed_sd: 0.0, odom_xy_per_m: 0.0, odom_yaw_per_rad: 0.0, pose_jitter_m: 0.0, ..Calib::default() };
        c.straight_veer = 0.0;
        let mut b = Sim::new(&s, c, 1);
        b.world.rects.clear();
        b.world.posts.clear();
        b.world.movers.clear();
        b.world.holes.clear();
        let (x0, y0) = (b.x, b.y);
        b.walk(0.3, 0.0, 6.0);
        let d = dist((x0, y0), (b.x, b.y));
        assert!((d - 0.684).abs() < 0.02, "{d}");
        // The map's pose comes once a second: within a second of the truth.
        let f = b.frame_now();
        assert!(dist((f.x, f.y), (b.x + b.bias.0, b.y + b.bias.1)) < 0.12);
        // Frames at 15 Hz, three and a half seconds kept.
        assert!((50..=54).contains(&b.cliff.recent.len()), "{}", b.cliff.recent.len());
    }

    #[test]
    fn no_turn_in_place_below_the_dead_zone() {
        let s = generate(3, 0, Some("clutter"));
        let mut b = Sim::new(&s, Calib::default(), 1);
        let y0 = b.yaw;
        b.walk(0.0, 0.8, 1.0);
        assert!(crate::wrap(b.yaw - y0).abs() < 1e-9);
        b.walk(0.0, 1.5, 1.0);
        assert!(crate::wrap(b.yaw - y0) > 0.5);
    }

    #[test]
    fn a_turn_coasts_on_once_stopped() {
        let s = generate(3, 0, Some("clutter"));
        let c = Calib { turn_sd: 0.0, turn_coast_rad: 0.5, ..Calib::default() };
        // Unstopped: the command held to the deadman, then the gait's own
        // coast — the fitted coast in all.
        let mut b = Sim::new(&s, c.clone(), 1);
        let y0 = b.yaw;
        b.walk(0.0, 1.5, 0.5);
        let closed = crate::wrap(b.yaw - y0);
        b.stand(1.5);
        let coasted = crate::wrap(b.yaw - y0) - closed;
        assert!((coasted - 0.5).abs() < 0.02, "{coasted}");
        // A stop sent at the close: the hold is gone, the gait's own coast remains.
        let mut b = Sim::new(&s, c.clone(), 1);
        let y0 = b.yaw;
        b.walk(0.0, 1.5, 0.5);
        let closed = crate::wrap(b.yaw - y0);
        b.stop();
        b.stand(1.5);
        let coasted = crate::wrap(b.yaw - y0) - closed;
        let own = (0.5 - c.turn_left_rad_s * DEADMAN_S).max(0.0);
        assert!((coasted - own).abs() < 0.02, "{coasted} vs {own}");
        assert!(coasted < 0.4, "{coasted}");
        // None without a coast: stopped, the turn stops dead, as alpha's
        // and set v7's did; unstopped, the hold alone.
        let mut b = Sim::new(&s, Calib { turn_sd: 0.0, ..Calib::default() }, 1);
        b.walk(0.0, 1.5, 0.5);
        let y1 = b.yaw;
        b.stop();
        b.stand(0.6);
        assert_eq!(b.yaw, y1);
        let mut b = Sim::new(&s, Calib { turn_sd: 0.0, ..Calib::default() }, 1);
        let y0 = b.yaw;
        b.walk(0.0, 1.5, 0.5);
        let closed = crate::wrap(b.yaw - y0);
        b.stand(0.6);
        let held = crate::wrap(b.yaw - y0) - closed;
        assert!((held - c.turn_left_rad_s * DEADMAN_S).abs() < 0.02, "{held}");
    }

    #[test]
    fn a_tip_over_gets_up_on_the_0_17_line() {
        let s = generate(3, 0, Some("clutter"));
        let walk_into_something = |getup_s: f64| {
            let c = Calib { bump_fall_p: 1.0, post_fall_p: 1.0, mover_fall_p: 1.0, getup_s, ..Calib::default() };
            let mut b = Sim::new(&s, c, 1);
            for _ in 0..2000 {
                if b.bumps + b.mover_bumps > 0 || b.fell {
                    break;
                }
                b.walk(0.3, 0.0, 0.6);
            }
            b
        };
        // Up again, a few seconds down and the pose lost a while: walks on.
        let b = walk_into_something(4.0);
        assert!(!b.fell && b.tipped && b.tips == 1, "fell {} tips {}", b.fell, b.tips);
        assert!(b.lost_until > b.t);
        // Without it the journey ends there, as on the 0.16 line.
        let b = walk_into_something(0.0);
        assert!(b.fell && b.tipped && b.tips == 0);
    }
}
