//! Other clients on the body: a job of ours yields to them on its own.
//!
//! robotd arbitrates nothing (one twist slot, last writer wins, a 500 ms
//! deadman), so a pad, an app or a behaviour daemon that drives the legs or
//! runs a skill while a job of ours walks would fight it step by step. The
//! navigation is the lowest layer: whoever else takes the body has it. This
//! module watches robotd's state stream and suspends the running job (see
//! [`crate::explore::ExploreHandle::suspend`]) under one of two holders:
//!
//! - [`LEGS`]: a fresh, non-zero twist in the slot that is not ours —
//!   `move.source` names another client (API v60 on), or, on any robotd, the
//!   twist is none this process sent lately
//!   ([`quack_duck::lane::sent_lately`]): an anonymous pad has no source.
//! - [`SKILL`]: a policy label that is neither the walk, the stand nor a
//!   state of the body's own (held, homing, rest, a fall), and not a skill
//!   this daemon asked for ([`acting`]): somebody else's kick, or a sit.
//!
//! Each holder lets go once nothing foreign was seen for `QK_YIELD_QUIET_S`
//! (3 s), and the job goes on from where the duck stands — the pose was
//! kept by the mapper all along, whoever drove. `QK_YIELD=off` turns it
//! off.
//!
//! The head is told apart differently: robotd publishes it with no source,
//! and its own look-around moves it while nobody steers, so the stream
//! alone cannot say whose it is. The one moment it matters is a look at
//! the floor ahead before a step: the look asks for the head and reads
//! here whether robotd then shows it ([`ExploreHandle::head_seen`]); if
//! somebody else's next command undid it, the job holds under [`HEAD`]
//! before that step and asks again until the look takes (see
//! `explore::Robot::look_down`). The walk on floor the map knows goes on
//! meanwhile; the mapper's sweep stands aside for a posed head on its own.

use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

use duck_ipc_proto as proto;

use crate::explore::ExploreHandle;

/// The holder for another client's twist.
pub const LEGS: &str = "legs";
/// The holder for another client's skill.
pub const SKILL: &str = "skill";
/// The holder for another client steering the head while a look at the
/// floor ahead waits for it.
pub const HEAD: &str = "head";
/// This daemon's `hello` name ([`quack_duck::lane::set_client`]).
pub const OUR_NAME: &str = "quack-navd";
/// Labels that are the body's own, never someone else's skill.
const BENIGN: &[&str] = &["walk", "stand", "held", "homing", "rest", "limp_fall", "limp_pose", ""];
/// A foreign twist has to last this long (two frames at 10 Hz) before
/// the legs are given up: one stray frame is no driver.
const TAKE_S: f64 = 0.15;
/// Frames further apart than this start a new run of foreign twists.
const GAP_S: f64 = 0.5;
/// The stream's rate.
const HZ: u32 = 10;
/// Labels seen this long after a skill of ours are still ours: the
/// label may change a tick after the skill's watch ends.
const ACT_TAIL: Duration = Duration::from_secs(1);

/// One state frame, as the judge needs it.
#[derive(Debug, Clone, Copy)]
pub struct Frame<'a> {
    pub requested: [f64; 3],
    /// No `deadman` among the limits: somebody refreshes the twist.
    pub fresh: bool,
    pub source: Option<&'a str>,
    /// The twist is one this process sent lately.
    pub ours: bool,
    pub label: &'a str,
    /// A skill of ours runs (or just ran).
    pub acting: bool,
    /// We sent a non-zero twist a moment ago: a zero of someone else's
    /// now fights our walk.
    pub driving: bool,
    /// A job or the duck's own search runs: a skill that begins now is
    /// somebody else's taking the body; one that began while nothing of
    /// ours ran is the state the body was left in (woken seated, sat by a
    /// pad before a job was asked for), which the job stands up itself.
    pub busy: bool,
}

/// What the stream says, frame after frame: who else holds the body.
#[derive(Debug, Default)]
pub struct Judge {
    run_from: Option<f64>,
    last_foreign: Option<f64>,
    legs: Option<String>,
    skill_last: Option<f64>,
    skill: Option<String>,
    our_label: Option<String>,
    last_label: Option<String>,
    zeros: std::collections::VecDeque<f64>,
    fought: Option<f64>,
}

/// Zeros of someone else's within [`FIGHT_WINDOW_S`] that make a fight.
const FIGHT_ZEROS: usize = 5;
const FIGHT_WINDOW_S: f64 = 3.0;
/// How long a fight is reported after the last zero of it.
const FIGHT_SHOWN_S: f64 = 10.0;

impl Judge {
    /// Read frame `f` at time `t` (seconds); holders let go after `quiet`.
    pub fn frame(&mut self, t: f64, f: &Frame, quiet: f64) {
        let moving = f.requested.iter().any(|v| v.abs() > 1e-3);
        let foreign = moving && f.fresh && f.source != Some(OUR_NAME) && (f.source.is_some() || !f.ours);
        if foreign {
            if self.last_foreign.is_none_or(|l| t - l > GAP_S) {
                self.run_from = Some(t);
            }
            self.last_foreign = Some(t);
            if self.run_from.is_some_and(|r| t - r >= TAKE_S) && self.legs.is_none() {
                let who = f.source.map_or_else(|| "a client with no name (a pad, robotctl, an app)".to_string(), |s| format!("`{s}`"));
                self.legs = Some(format!("{who} drives the legs"));
            }
        } else if self.legs.is_some() && self.last_foreign.is_some_and(|l| t - l >= quiet) {
            self.legs = None;
        }

        // Somebody else's zeros while we walk: nobody drives, but our twist
        // is cut. A connected, idle pad does this every 100 ms when the
        // duck's own autonomous mode is off (padd's heartbeat).
        let zero_of_another = !moving && f.fresh && f.driving && f.source != Some(OUR_NAME) && (f.source.is_some() || !f.ours);
        if zero_of_another {
            self.zeros.push_back(t);
        }
        while self.zeros.front().is_some_and(|z| t - z > FIGHT_WINDOW_S) {
            self.zeros.pop_front();
        }
        if self.zeros.len() >= FIGHT_ZEROS {
            self.fought = Some(t);
        }
        if self.fought.is_some_and(|w| t - w > FIGHT_SHOWN_S) {
            self.fought = None;
        }

        let began = self.last_label.as_deref() != Some(f.label);
        self.last_label = Some(f.label.to_string());
        if f.acting {
            self.our_label = Some(f.label.to_string());
        } else if matches!(f.label, "walk" | "stand") {
            self.our_label = None;
        } else if began && !f.busy {
            // Twin, 2026-12-08: woken seated, the boot's `sit` was taken
            // for somebody else's the moment the homecoming's search began.
            self.our_label = Some(f.label.to_string());
        }
        let foreign_skill = !f.acting && !BENIGN.contains(&f.label) && self.our_label.as_deref() != Some(f.label);
        if foreign_skill {
            self.skill_last = Some(t);
            if self.skill.is_none() {
                self.skill = Some(format!("somebody else runs `{}`", f.label));
            }
        } else if self.skill.is_some() && self.skill_last.is_some_and(|l| t - l >= quiet) {
            self.skill = None;
        }
    }

    /// Why the legs are someone else's now, if they are.
    pub fn legs(&self) -> Option<&str> {
        self.legs.as_deref()
    }

    /// Somebody else keeps zeroing our twist (lately).
    pub fn fought(&self) -> bool {
        self.fought.is_some()
    }

    /// Why a skill of someone else's holds the body now, if one does.
    pub fn skill(&self) -> Option<&str> {
        self.skill.as_deref()
    }
}

static FOUGHT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// A line for `robot.map_status`'s hint while another client keeps
/// zeroing our walk.
pub fn hint() -> Option<String> {
    FOUGHT.load(std::sync::atomic::Ordering::Relaxed).then(|| {
        "another client keeps sending a zero twist while the duck walks (a pad connected and idle, with the duck's own autonomous mode off, does this): the walk is cut short; disconnect the pad or switch autonomous mode on".to_string()
    })
}

static ACTING_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);

/// Run `f`, a skill this daemon asks of robotd: the labels it shows are
/// ours, not another client's.
pub fn acting<R>(f: impl FnOnce() -> R) -> R {
    *ACTING_UNTIL.lock().expect("acting poisoned") = Some(Instant::now() + Duration::from_secs(3600));
    let r = f();
    *ACTING_UNTIL.lock().expect("acting poisoned") = Some(Instant::now() + ACT_TAIL);
    r
}

fn is_acting() -> bool {
    ACTING_UNTIL.lock().expect("acting poisoned").is_some_and(|u| Instant::now() < u)
}

/// Suspend or resume the job as the judge says.
fn reconcile(judge: &Judge, explore: &ExploreHandle) {
    for (holder, want) in [(LEGS, judge.legs()), (SKILL, judge.skill())] {
        match want {
            Some(why) if !explore.holds(holder) => {
                if let Ok(true) = explore.suspend(holder, why) {
                    tracing::warn!(holder, why, "the body is someone else's: the job yields");
                }
            }
            None if explore.holds(holder) => {
                explore.resume(holder);
                tracing::info!(holder, "nothing foreign for a while: the hold is let go");
            }
            _ => {}
        }
    }
}

/// Start watching robotd for other clients (off with `QK_YIELD=off`).
pub fn spawn(robotd_socket: &str, explore: ExploreHandle) {
    // A running job yields to another client on the body (a pad, an app,
    // a skill asked of robotd directly); `off`: it does not, both drive.
    if std::env::var("QK_YIELD").as_deref() == Ok("off") {
        tracing::info!("others: QK_YIELD=off, a job does not yield to other clients on its own");
        return;
    }
    // Seconds with nothing foreign seen before a job that yielded resumes.
    let quiet = std::env::var("QK_YIELD_QUIET_S")
        .ok()
        .and_then(|v| v.parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
        .unwrap_or(3.0);
    let (tx, rx) = mpsc::channel();
    let socket = robotd_socket.to_string();
    std::thread::Builder::new()
        .name("others-stream".into())
        .spawn(move || loop {
            if let Err(e) = quack_duck::lane::run_state_stream(&socket, Some(HZ), &tx) {
                tracing::debug!(error = %e, "others: robot.state lost; reconnecting");
            } else {
                return;
            }
            std::thread::sleep(quack_duck::lane::RECONNECT_DELAY);
        })
        .expect("spawning the others stream cannot fail");
    std::thread::Builder::new()
        .name("others".into())
        .spawn(move || {
            let t0 = Instant::now();
            let mut judge = Judge::default();
            for ev in rx {
                let quack_duck::lane::StreamEvent::State(s) = ev else { continue };
                let s: &proto::RobotState = &s;
                explore.set_head_seen(s.head);
                let f = Frame {
                    requested: s.movement.requested,
                    fresh: !s.movement.limited_by.iter().any(|l| l == "deadman"),
                    source: s.movement.source.as_deref(),
                    ours: quack_duck::lane::sent_lately(s.movement.requested),
                    label: &s.policy,
                    acting: is_acting(),
                    driving: quack_duck::lane::driving_lately(Duration::from_millis(300)),
                    busy: explore.busy(),
                };
                judge.frame(t0.elapsed().as_secs_f64(), &f, quiet);
                let fought = judge.fought();
                if fought != FOUGHT.swap(fought, std::sync::atomic::Ordering::Relaxed) && fought {
                    tracing::warn!("others: another client keeps zeroing our twist while we walk (an idle pad with autonomous mode off?)");
                }
                reconcile(&judge, &explore);
            }
        })
        .expect("spawning the others watcher cannot fail");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn f<'a>(requested: [f64; 3], source: Option<&'a str>, ours: bool, label: &'a str) -> Frame<'a> {
        Frame { requested, fresh: true, source, ours, label, acting: false, driving: false, busy: true }
    }

    /// A body already seated when nothing of ours runs (woken seated) is
    /// the body's state, not somebody's skill, when a search or a job then
    /// begins; a sit that begins while one runs is somebody's.
    #[test]
    fn a_sit_found_before_we_move_is_the_bodys_own() {
        let mut j = Judge::default();
        let mut seated = f([0.0; 3], None, false, "sit");
        seated.busy = false;
        j.frame(0.0, &seated, 3.0);
        seated.busy = true;
        for i in 1..20 {
            j.frame(i as f64 * 0.1, &seated, 3.0);
        }
        assert!(j.skill().is_none(), "woken seated");
        j.frame(2.0, &f([0.0; 3], None, false, "stand"), 3.0);
        j.frame(2.1, &f([0.0; 3], None, false, "sit"), 3.0);
        assert!(j.skill().is_some_and(|w| w.contains("sit")), "a sit while we run is somebody's");
    }

    #[test]
    fn a_pad_with_no_name_takes_the_legs_and_lets_go_after_quiet() {
        let mut j = Judge::default();
        let pad = f([0.3, 0.0, 0.0], None, false, "walk");
        j.frame(0.0, &pad, 3.0);
        assert!(j.legs().is_none(), "one frame is no driver");
        j.frame(0.2, &pad, 3.0);
        assert!(j.legs().is_some_and(|w| w.contains("no name")));
        let still = f([0.0; 3], None, false, "stand");
        j.frame(2.0, &still, 3.0);
        assert!(j.legs().is_some(), "not quiet long enough");
        j.frame(3.3, &still, 3.0);
        assert!(j.legs().is_none());
    }

    #[test]
    fn our_own_twist_is_never_a_driver() {
        let mut j = Judge::default();
        for i in 0..20 {
            j.frame(i as f64 * 0.1, &f([0.3, 0.0, 0.2], None, true, "walk"), 3.0);
            j.frame(i as f64 * 0.1 + 0.05, &f([0.3, 0.0, 0.2], Some(OUR_NAME), false, "walk"), 3.0);
        }
        assert!(j.legs().is_none());
    }

    #[test]
    fn a_named_client_drives_even_with_a_twist_like_ours() {
        let mut j = Judge::default();
        j.frame(0.0, &f([0.3, 0.0, 0.0], Some("autod"), true, "walk"), 3.0);
        j.frame(0.2, &f([0.3, 0.0, 0.0], Some("autod"), true, "walk"), 3.0);
        assert!(j.legs().is_some_and(|w| w.contains("autod")));
    }

    #[test]
    fn a_stale_twist_and_a_zero_are_nobody_driving() {
        let mut j = Judge::default();
        let mut stale = f([0.3, 0.0, 0.0], None, false, "stand");
        stale.fresh = false;
        for i in 0..10 {
            j.frame(i as f64 * 0.1, &stale, 3.0);
            j.frame(i as f64 * 0.1 + 0.05, &f([0.0; 3], None, false, "stand"), 3.0);
        }
        assert!(j.legs().is_none());
    }

    #[test]
    fn a_skill_of_someone_else_holds_ours_does_not() {
        let mut j = Judge::default();
        j.frame(0.0, &f([0.0; 3], None, false, "kick_left"), 3.0);
        assert!(j.skill().is_some_and(|w| w.contains("kick_left")));
        j.frame(1.0, &f([0.0; 3], None, false, "stand"), 3.0);
        assert!(j.skill().is_some());
        j.frame(4.1, &f([0.0; 3], None, false, "stand"), 3.0);
        assert!(j.skill().is_none());

        // Our sit: seen while acting, then left seated — still ours.
        let mut ours = f([0.0; 3], None, false, "sit");
        ours.acting = true;
        j.frame(5.0, &ours, 3.0);
        j.frame(6.0, &f([0.0; 3], None, false, "sit"), 3.0);
        assert!(j.skill().is_none(), "the sit we asked for is ours");
        // Stood up again, then somebody else sits it.
        j.frame(7.0, &f([0.0; 3], None, false, "stand"), 3.0);
        j.frame(8.0, &f([0.0; 3], None, false, "sit"), 3.0);
        assert!(j.skill().is_some(), "a sit nobody of ours asked for");
    }

    #[test]
    fn an_idle_pad_s_zeros_while_we_walk_are_a_fight_not_a_driver() {
        let mut j = Judge::default();
        let mut zero = f([0.0; 3], None, false, "walk");
        zero.driving = true;
        for i in 0..6 {
            j.frame(i as f64 * 0.1, &zero, 3.0);
        }
        assert!(j.fought());
        assert!(j.legs().is_none(), "nobody drives: the job is not suspended");
        let mut ours = f([0.0; 3], None, true, "stand");
        ours.driving = true;
        let mut k = Judge::default();
        for i in 0..6 {
            k.frame(i as f64 * 0.1, &ours, 3.0);
        }
        assert!(!k.fought(), "our own stop is no fight");
    }

    #[test]
    fn the_body_s_own_states_are_no_skill() {
        let mut j = Judge::default();
        for (i, l) in BENIGN.iter().enumerate() {
            j.frame(i as f64, &f([0.0; 3], None, false, l), 3.0);
        }
        assert!(j.skill().is_none());
    }
}
