//! The mapping host loop — stillness, windows, the tracking watchdog and
//! kidnap recovery — shared by robotd's worker and the offline bench.
//!
//! [`crate::pipeline::Slam`] exists so the graph wiring is written once;
//! this module exists for the same reason one level up. The still
//! detector, the window flush rules, the quality gates and the
//! lost/relocalize state machine used to live in robotd's worker, with the
//! replay bench keeping a hand-mirrored copy — the exact arrangement whose
//! drift the pipeline module was created to prevent. A ground-truth
//! recording is only worth its disk space if the bench replays it through
//! the *same* decisions the robot made, so the decisions moved here and
//! both hosts drive this.
//!
//! The state machine, in one paragraph: scans integrate only through
//! vetted still windows (see [`crate::accumulator`]); before a window
//! inks, it is scored against the map at the tracked pose
//! ([`crate::relocalize::score_pose`]) and a window the map can judge but
//! flatly contradicts flips the mapper to *lost* — a kidnapped robot's
//! scans land in territory the map knows and disagree everywhere, while a
//! robot exploring a new room lands in territory the map cannot judge and
//! keeps mapping. While lost, nothing inks and every window becomes a
//! brute-force relocalize attempt ([`crate::relocalize`]); an accepted
//! pose snaps tracking there and mapping resumes. The same watchdog heals
//! a resumed session whose robot moved while the daemon was down. A
//! mapper resumed lost on a saved map also keeps a *shadow*: a fresh map
//! of its walk, asked every 30 s where it fits in the saved one
//! ([`crate::align::match_maps`]); agreeing answers give a soft seed
//! (the fit composed with the odometry since the shadow began) that two
//! windows confirm like any candidate (`MAPLOC_SHADOW=0` turns it off).

use crate::accumulator::{AccumulatorConfig, WindowAccumulator};
use crate::grid::OccupancyGrid;
use crate::gridfilter::span_deg;
use crate::pipeline::Slam;
use crate::pose_graph::{between, compose, wrap_pi};
use crate::relocalize::{RelocalizeConfig, relocalize_against_grid, score_pose};
use crate::scan_matcher::{ScanMatchConfig, match_scan};
use crate::submap::{Pose2, Scan};

/// Scan-to-map tracking correction at every vetted window.
///
/// Between loop closures the tracked pose is dead reckoning: odometry
/// deltas only. Every window the map can judge is also a measurement of
/// where the robot stands, and leaving it unused lets small drift grow
/// until the watchdog calls it a kidnap. This step matches the composite
/// against the map as it stood when the stand began (never the stand's
/// own ink), seeded and regularized at the tracked pose, and moves the
/// tracked pose by the result — bounded, and only along the directions the
/// scene constrains: a composite facing one straight wall pins the
/// distance to that wall and nothing else, and a "correction" along the
/// wall would be sliding.
#[derive(Debug, Clone, Copy)]
pub struct TrackingConfig {
    pub enabled: bool,
    /// The largest correction one window may apply; a larger one is not a
    /// drift correction but a disagreement, left to the watchdog.
    pub max_correction_m: f32,
    pub max_correction_rad: f32,
    /// Gaussian prior during the match: on the tracked pose, its position
    /// at a stand on where the stand began (see `Mapper::absorb_window`).
    pub prior_sigma_xy: f32,
    pub prior_sigma_yaw: f32,
    /// The map must judge at least this many beams, and this fraction of
    /// the composite, for the match to mean anything.
    pub min_observed_beams: u32,
    pub min_observed_fraction: f32,
    /// A translation eigen-direction whose normal-matrix eigenvalue is
    /// below this fraction of the larger one is unconstrained: the
    /// correction's component along it is dropped.
    pub min_conditioning: f32,
    /// Yaw is corrected only when its normal-matrix entry, scaled to the
    /// translation ones, clears this floor.
    pub min_yaw_stiffness: f32,
    /// A correction must improve the residual by this factor over the
    /// pose it started from, or the match found nothing better than noise.
    pub min_improvement: f32,
    /// A correction larger than this cuts the current submap.
    ///
    /// What is already drawn in it was drawn at the pose before the
    /// correction, and a submap is rigid: no later optimisation can
    /// separate the old ink from the new. Measured on the twin, the live
    /// pose oscillates between 1 and 35 cm and comes back — so the map's
    /// error is not the pose wandering but ink laid while it wandered and
    /// never revised (2026-09-11). Cutting at the correction bounds each
    /// submap to one pose's worth of error.
    ///
    /// Zero disables it.
    pub cut_on_correction_m: f32,
    /// The map's own noise floor: a window whose residual at the tracked
    /// pose is already below this has nothing to correct, and moving the
    /// pose by map noise would be worse than leaving odometry alone.
    pub min_residual_before_m: f32,
    /// And a correction must *end* below this, in metres, not merely
    /// improve on where it started.
    ///
    /// The correction pulls the pose onto the map, which repairs drift
    /// while the map is right and reinforces it once the map is wrong:
    /// measured against the twin's truth, the corrections that drove one
    /// run's pose to over a metre each improved their window's residual
    /// and each ended around 0.055 m, while the corrections that helped
    /// ended at 0.009–0.026 (2026-09-11). Where the map and the sensor
    /// still disagree after the move, the move was toward a lie.
    ///
    /// Zero means no absolute bar, which is how it behaved before.
    ///
    /// **Two centimetres, and it is the strongest thing measured on this
    /// twin.** Seven recorded sessions of one house, scored against the
    /// house's own walls: as it was, 4.7 % of mapped wall more than 10 cm
    /// out at the median, 7.8 % at the mean, 21.6 % at the worst; with the
    /// correction disabled entirely, 3.4 / 4.9 / 14.6; with this bar at
    /// 0.02, **1.2 / 2.5 / 10.9**, better on six of the seven recordings
    /// and better on all three statistics at once, which nothing else
    /// tried managed. At 0.03 it is 2.1 / 4.8 / 16.0, so the value
    /// matters.
    pub max_residual_after_m: f32,
}

impl Default for TrackingConfig {
    fn default() -> Self {
        Self {
            // On: measured against MuJoCo ground truth on an hour-long
            // exploration (run 67, 2026-09-06) the pose error fell from
            // 0.38 m median / 0.73 m late-run to 0.16 / 0.15 with it; only
            // a gentle drive with near-perfect odometry loses a little.
            enabled: true,
            max_correction_m: 0.30,
            max_correction_rad: 0.20,
            prior_sigma_xy: 0.15,
            prior_sigma_yaw: 0.10,
            min_observed_beams: 100,
            min_observed_fraction: 0.30,
            min_conditioning: 0.10,
            min_yaw_stiffness: 0.05,
            min_improvement: 0.8,
            max_residual_after_m: 0.02,
            // Off until measured.
            cut_on_correction_m: 0.0,
            min_residual_before_m: 0.0,
        }
    }
}

/// Stillness from odometry itself, not just the host's moving flag: a
/// robot pushed by hand is moving whatever the control loop asked for.
#[derive(Debug, Clone, Copy)]
pub struct StillConfig {
    /// Displacement window length.
    pub window_s: f32,
    /// Max translation across the window to count as still.
    pub max_dxy_m: f32,
    /// Max |yaw| across the window to count as still.
    pub max_dyaw_rad: f32,
}

impl Default for StillConfig {
    fn default() -> Self {
        Self {
            window_s: 0.5,
            max_dxy_m: 0.01,
            max_dyaw_rad: 0.05,
        }
    }
}

/// The tracking watchdog's thresholds. All three must hold to declare
/// tracking lost — the bar is deliberately high, because a false "lost"
/// stops the map cold until a relocalize succeeds.
#[derive(Debug, Clone, Copy)]
pub struct WatchdogConfig {
    /// The map must be able to judge at least this many beams.
    pub min_observed_beams: u32,
    /// ... and at least this fraction of the window's beams. A floor, not
    /// a majority: a kidnapped robot mostly paints new territory (12 % of
    /// beams judged, measured), and the verdict lives in the judged beams
    /// — an explorer's judged beams agree with the map, a kidnapped
    /// robot's contradict it.
    pub min_observed_fraction: f32,
    /// Mean residual over the judged beams above which the window is a
    /// contradiction, not noise. Map noise floor is ~0.05–0.09 m; honest
    /// inter-stop drift stays well under 0.2 m.
    pub max_mean_residual_m: f32,
    /// Per-beam residual clamp for the score.
    pub clamp_m: f32,
    /// A cell is a wall for the distance field past this. 150 matches the
    /// wire frame's wall definition: one double-inked window (2 × 85)
    /// qualifies, so a thinly-mapped revisit is not scored against a
    /// field that pretends its own walls are not there.
    pub wall_threshold_fp: i16,
    /// A cell is *observed* (judgeable) past this |log-odds|.
    pub observed_fp: i16,
    /// Consecutive contradicting windows before tracking is declared
    /// lost. The first contradiction is quarantined (not inked) — one
    /// window can be a lean, a passer-by, or fresh phantom ink; a kidnap
    /// contradicts on every window.
    pub lost_after_windows: u32,
}

/// Long beams the watchdog needs before it lets them overrule a
/// contradiction (see `LONG_BEAM_M`).
const LOW_THING_MIN_LONG: u32 = 30;

impl Default for WatchdogConfig {
    fn default() -> Self {
        Self {
            min_observed_beams: 100,
            min_observed_fraction: 0.05,
            max_mean_residual_m: 0.25,
            clamp_m: 0.5,
            wall_threshold_fp: 150,
            observed_fp: 50,
            lost_after_windows: 2,
        }
    }
}

/// Rest: a long idle stand. A duck in a house stands still for ten minutes,
/// half an hour, between errands; every window of such a stand is the same
/// scene seen again, and each one matched, corrected and judged costs the
/// board CPU and gives the pose nothing but a chance to creep (the 1.56 m
/// walk of 2026-10-01, see `absorb_window`). Still this long, with no job
/// driving the body (the host says so, [`Mapper::set_engaged`]), the mapper
/// rests: no window is integrated or corrects the pose, odometry alone
/// carries it (a body that really turns or slides is followed), and one
/// window is judged against the map at the carried pose as the rest begins
/// and every `watch_every_s` after — judged, never applied. The host pans
/// the head for a watch, the window one sweep long (`watch_window_s`): a
/// still head saw the twin's duck, turning in place, face a corner the map
/// could not judge (78 of 895 beams, then 1 of 960) while it slid 13 cm.
/// A job or walking wakes it; so does a watch the map says has drifted
/// (the stand's windows then correct the pose as ever). The duck may also
/// have been carried anywhere: `doubt_after` watches in a row that
/// contradict the map, a push past a nudge (`PUSH_M`, `PUSH_RAD`), a sit or
/// a fall make the pose *untrusted* — searched for over the whole map as at
/// a boot, never resumed unverified, and only once a job asks for it
/// ([`Mapper::untrusted`]).
///
/// A watch is off when its residual is past `agree_max_m`, or has grown
/// `drift_residual_m` past the rest's best: drifted when the tracking's
/// own match explains it (as it does a match that would move the pose
/// `drift_m` or turn it `drift_rad`), or the first time in a stand nothing
/// does — the windows are asked first — and a contradiction after. The residual is what sees it: the twin's standing duck slid
/// 0.78 m sideways in thirty minutes with odometry reading 9 mm
/// (casa_grande, 2026-10-01), and the watches' residual grew 0.013 ->
/// 0.055 -> 0.103 ... 0.31 m while the tracking's match, bounded by its
/// 2 cm bar, said nothing; under the watchdog's 0.25 every one of them had
/// "agreed".
/// `MAPLOC_REST=0` keeps every stand awake, as before (2026-10-01).
#[derive(Debug, Clone, Copy)]
pub struct RestConfig {
    pub enabled: bool,
    pub after_s: f32,
    pub watch_every_s: f32,
    /// How long a watch's window collects: the host sweeps the head while a
    /// watch is due ([`Mapper::watch_due`]), and one sweep is 6 s.
    pub watch_window_s: f32,
    /// A watch whose own tracking match would move the pose this far, or
    /// turn it this much, has drifted: the mapper wakes to correct it.
    pub drift_m: f32,
    pub drift_rad: f32,
    pub drift_residual_m: f32,
    /// No watch agrees past this residual, whatever the rest's best.
    pub agree_max_m: f32,
    pub doubt_after: u32,
}

impl Default for RestConfig {
    fn default() -> Self {
        Self { enabled: true, after_s: 60.0, watch_every_s: 120.0, watch_window_s: 6.0, drift_m: 0.05, drift_rad: 0.05, drift_residual_m: 0.01, agree_max_m: 0.06, doubt_after: 2 }
    }
}

/// `MAPLOC_REST=0`: no stand ever rests, as before the rest (2026-10-01).
fn rest_switch() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("MAPLOC_REST").map_or(true, |v| v != "0"))
}

/// What a rest's watch made of its window (see [`RestConfig`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Watch {
    /// The map judged the window at the carried pose and agrees.
    Agrees,
    /// Too little of the window landed where the map can judge it.
    Unjudged,
    /// The map agrees a little way off: the pose drifted.
    Drifted,
    /// The map judged it off (see [`RestConfig`]) and no small correction
    /// explains it.
    Contradicts,
}

impl Watch {
    pub fn as_str(self) -> &'static str {
        match self {
            Watch::Agrees => "agrees",
            Watch::Unjudged => "unjudged",
            Watch::Drifted => "drifted",
            Watch::Contradicts => "contradicts",
        }
    }
}

/// One watch: when (the mapper's clock), the verdict, the window's mean
/// residual over the beams the map judged and how many it judged of how
/// many, and how far the map would have moved the pose (0 when it would
/// not, or could not say).
#[derive(Debug, Clone, Copy)]
pub struct RestWatch {
    pub at_s: f32,
    pub verdict: Watch,
    pub residual_m: f32,
    pub n_observed: u32,
    pub n_beams: u32,
    pub offset_m: f32,
    pub offset_rad: f32,
}

/// A rest under way.
#[derive(Debug, Clone, Copy)]
struct Rest {
    since: f32,
    next_watch: f32,
    /// The watch's window is filling.
    watching: bool,
    /// Contradicting watches in a row.
    contradictions: u32,
    /// The best agreeing watch's residual: what agreement looks like here.
    baseline: Option<f32>,
    /// Odometry when the rest began: a push is measured from here.
    odom: Pose2,
}

/// A push out of a rest that moves odometry farther than this, or turns it
/// more, is no nudge: the pose is untrusted (see [`Mapper::distrust`]).
/// Odometry at a stand moves millimetres, the twin's standing turn 0.1°/s;
/// a hand that bumps the duck, a few centimetres.
const PUSH_M: f32 = 0.05;
const PUSH_RAD: f32 = 0.15;

#[derive(Debug, Clone)]
pub struct MapperConfig {
    /// The grid filter while lost on a map (see `gridfilter`); the
    /// environment's `MAPLOC_GRID_FILTER=0` turns it off too.
    pub grid_filter: bool,
    /// `false` = stop-and-scan (windows, votes, gates); `true` = ink every
    /// frame directly (more coverage, blurrier walls, no watchdog).
    pub continuous: bool,
    /// In `continuous`, how often to match what the sensor sees against the
    /// map and move the tracked pose onto it — the same correction a
    /// stop-and-scan window earns, on a rolling window instead of a still
    /// one. Zero is the old behaviour.
    ///
    /// Continuous had no such correction at all: `frame` inks and returns,
    /// and the correction lives inside the still-window path, so the pose
    /// was odometry plus loop closures for as long as the robot kept
    /// walking. Measured on the twin (2026-09-13): continuous drifts 17.7 cm
    /// at the median against 9 for stop-and-scan and 32 cm at the peak, and
    /// its worst map is 16.6 % of wall misplaced against 4; with the stands
    /// taken away as well — which in this mode ink nothing — the robot's own
    /// watchdog declared the position lost after two minutes.
    ///
    /// **Measured, and it makes the map worse: off by default.** With the
    /// correction every second (rolling composites of 150–550 beams, no
    /// vote, the same bars as a still window), 97 of 771 attempts moved the
    /// pose in one run — and the maps came out at 12.0 % and 23.2 % of wall
    /// misplaced, the worst of the day, against 1.1–6.9 % for continuous
    /// with no correction at all. Continuous inks every frame at once, so a
    /// correction toward a wrong patch of map is inked before anything can
    /// refute it: the positive feedback the absolute bar was added to stop
    /// (2026-09-12), with no still window left to stop it. A correction
    /// that could work here would have to hold the ink until the pose is
    /// confirmed, which is a different mapper.
    pub continuous_correct_s: f32,
    pub accumulator: AccumulatorConfig,
    pub still: StillConfig,
    /// A still window flushes after this long even if the stand continues,
    /// so the map builds while you watch it.
    pub window_flush_after_s: f32,
    /// A vetted window with fewer beams is discarded, not inked — a seated
    /// robot's floor-clutter windows measured 2–27 beams; a real stop
    /// measures in the hundreds.
    pub min_window_beams: usize,
    /// How many times a vetted window inks. One pass writes log-odds 85
    /// per wall cell and a wall starts at 150, so a lap that stops once
    /// per spot would paint itself invisibly; a window has survived
    /// per-cell frame voting and is worth more than one raw frame.
    pub window_ink_passes: usize,
    pub watchdog: WatchdogConfig,
    pub tracking: TrackingConfig,
    /// Localize only: the map is never inked and no submap is opened;
    /// the still windows serve the tracking correction and the watchdog
    /// alone. A house mapped once, driven many times, does not drift
    /// with the driving (quacksat, 2026-09-16).
    pub frozen: bool,
    pub relocalize: RelocalizeConfig,
    /// A relocalize probe is the composite decimated to at most this many
    /// beams: a window composite carries thousands, and the brute-force
    /// search is O(cells × yaws × beams) — full composites would cost
    /// seconds per attempt on the robot for no accuracy the search needs.
    pub relocalize_max_beams: usize,
    /// A relocalize candidate never snaps tracking by itself: the NEXT
    /// window, moved to the candidate-implied pose via odometry, must
    /// also agree with the map this well. A wrong basin in a young map
    /// scored 0.022 on the search's own probe (measured, field test
    /// four) and poisoned everything after; a second, independent window
    /// from a slightly different moment is what a coincidence fails.
    pub relocalize_confirm_max_residual_m: f32,
    /// ... and the map must be able to judge at least this fraction of
    /// the confirming window. Through the ToF's keyhole, a wall wedge
    /// aliases onto any other wall at the same range — the measured
    /// kidnap landed 204 of 1680 beams on old walls at residual 0.005
    /// while 0.3 m off the truth. A window that sees the scene it claims
    /// to stand in gets judged on half its beams, not an eighth.
    pub relocalize_confirm_min_fraction: f32,
    /// A search candidate is nominated for confirmation only after this
    /// many consecutive searches agreed on it (within
    /// `relocalize_agree_m` / `_rad`). Measured on the twin: in a
    /// symmetric flat the search's winner jumped between two basins from
    /// one window to the next and the confirmation, judged from the same
    /// stand, accepted whichever came last — 3 m off, twice in a day.
    /// Candidates that disagree are ambiguity, and ambiguity is not a
    /// pose.
    pub relocalize_agree_windows: u32,
    /// Hard-lost give-up: after this many windows without a unique,
    /// agreed and confirmed candidate, tracking resumes at the
    /// odometry-carried pose, unverified. A watchdog "lost" is often the
    /// MAP being locally wrong (the window agreed with the true walls at
    /// 0.04 m while contradicting the map at 0.28, measured) — and a
    /// search through an ambiguous map moved a correct pose 3 m away.
    /// Odometry over a minute is the better bet; 0 disables.
    pub lost_give_up_windows: u32,
    /// Hard-lost search radius: a watchdog "lost" with tracking corrected
    /// against the map every window means the map is locally wrong far
    /// more often than the robot moved, so a search winner farther than
    /// this from the odometry-carried pose is an alias, not a pose
    /// (measured: winners at residual 0.000 3.6 m off, twice). A fall holds
    /// to it too, see `after_fall_near`, and so does a sit on its feet
    /// (`MAPLOC_SIT_NEAR`); a session resume keeps the global search. 0 = global.
    pub hard_lost_search_radius_m: f32,
    /// ... and a search winner turned more than this from it is an alias
    /// too. 0 = any heading.
    pub hard_lost_search_yaw_rad: f32,
    pub relocalize_agree_m: f32,
    pub relocalize_agree_rad: f32,
    /// When suspicion came from a sit, a fall or a session resume (soft —
    /// nothing has CONTRADICTED the pose) and this many windows could not
    /// be judged either way (unmapped view), give up and resume at the
    /// odometry-carried pose. Without an escape, a robot that sits facing
    /// an unmapped corner stays "searching" forever; with evidence of
    /// displacement the escape never applies.
    pub suspect_give_up_windows: u32,
    /// Lost, hard or after a fall, and this many windows judged the pose
    /// odometry carried — and nothing a tracking match from it — wrong:
    /// the duck was carried. The search near that pose cannot find it and
    /// the give-up must not resume it, so the search widens to the whole
    /// map under the boot's rules (several hypotheses, confirmed only
    /// once the body has walked between them). The twin's kidnaps
    /// (findme_bench, 2026-11-08): the near search refused the right pose
    /// at residual 0.02 window after window, the give-up resumed the
    /// carried one 4.8 m off. 0 disables.
    pub carried_after_windows: u32,
    /// A sit on its feet, with no pick-up seen, holds the search near the
    /// carried pose as a fall does (`after_fall_near`), widened by
    /// `carried_after_windows` refuting windows; false: a sit searches the
    /// whole map (`MAPLOC_SIT_NEAR=0`, as before 2026-11-15).
    pub sit_near: bool,
    /// The pose covariance's motion noise and window weighting (see
    /// [`crate::uncertainty`]).
    pub uncertainty: crate::uncertainty::UncertaintyConfig,
    pub settle: SettleConfig,
    pub rest: RestConfig,
}

/// After a pose is found on a map from an earlier run — a boot's search, or
/// the search after a fall — the windows correct the pose but ink nothing
/// until the corrections have stopped: `windows` in a row the map judges,
/// agrees with, and moves the pose by no more than a jitter. A resumed
/// session that came home 12 cm off and mapped on at once is how
/// casa_arredata's walls went from 3.8 to 17 cm off (2026-09-24). A window
/// the map cannot judge — new floor — neither settles nor unsettles; after
/// `max_held_windows` held windows inking resumes anyway, noted, so a duck
/// sent to new floor is not stopped from mapping it. Off by default
/// (`enabled`): on six resumed sessions one came out much better and the
/// rest even or a little worse, casa_arredata's among them (docs/results.md;
/// `MAPLOC_SETTLE=1`, the bench's switch, removed 2026-09-30).
#[derive(Debug, Clone, Copy)]
pub struct SettleConfig {
    pub enabled: bool,
    pub windows: u32,
    pub max_correction_m: f32,
    pub max_correction_rad: f32,
    pub max_residual_m: f32,
    pub min_beams: u32,
    pub max_held_windows: u32,
}

impl Default for SettleConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            windows: 2,
            max_correction_m: 0.02,
            max_correction_rad: 0.02,
            max_residual_m: 0.05,
            min_beams: 100,
            max_held_windows: 12,
        }
    }
}

impl Default for MapperConfig {
    fn default() -> Self {
        Self {
            grid_filter: true,
            continuous: false,
            continuous_correct_s: 0.0,
            accumulator: AccumulatorConfig::default(),
            still: StillConfig::default(),
            window_flush_after_s: 3.0,
            min_window_beams: 60,
            window_ink_passes: 2,
            watchdog: WatchdogConfig::default(),
            tracking: TrackingConfig::default(),
            frozen: false,
            relocalize: RelocalizeConfig {
                // Align the search's idea of a wall with the watchdog's
                // (and the 2×-ink reality) — the stock 200 was tuned on
                // prototype captures inked far more than twice.
                wall_threshold_fp: 150,
                // A composite worth relocalizing on carries ≥ 60 beams
                // (min_window_beams); demanding that many *in the map*
                // kills the measured failure mode where a 44-beam wedge
                // "accepted" a pose across the room.
                min_beams_used: 60,
                ..RelocalizeConfig::default()
            },
            relocalize_max_beams: 256,
            relocalize_confirm_max_residual_m: 0.10,
            relocalize_confirm_min_fraction: 0.3,
            relocalize_agree_windows: 2,
            lost_give_up_windows: 8,
            hard_lost_search_radius_m: 1.0,
            hard_lost_search_yaw_rad: 0.6,
            relocalize_agree_m: 0.3,
            relocalize_agree_rad: 0.35,
            suspect_give_up_windows: 10,
            carried_after_windows: carried_after_windows(),
            sit_near: sit_near(),
            uncertainty: crate::uncertainty::UncertaintyConfig::default(),
            settle: SettleConfig::default(),
            rest: RestConfig::default(),
        }
    }
}

/// One control-loop tick's worth of the robot, as the mapper needs it.
/// (Gravity, trunk height and head joints feed the *reprojection*, which
/// stays in the host — this crate never links the kinematics.)
#[derive(Debug, Clone, Copy)]
pub struct MapperSample {
    pub odom: Pose2,
    /// The host's "the robot is doing something" verdict.
    pub moving: bool,
    /// Seated: never map from sitting height — the ToF sees knees and
    /// floor clutter, and the ground-truth protocol uses the sit as its
    /// kidnap marker.
    pub sitting: bool,
    /// Fallen over: a fall can displace and rotate the robot, and the
    /// scans from the floor are garbage anyway.
    pub fallen: bool,
}

/// What one call did — the host turns these into log lines; the bench
/// turns them into metrics. Data, not strings, so both can.
#[derive(Debug, Clone, Copy)]
pub enum Note {
    WindowIntegrated {
        beams: usize,
        windows: u32,
        /// The watchdog's agreement score for this window (residual over
        /// the beams the map could judge, that count, and the window's
        /// total) — diagnostics the bench plots to tune the thresholds.
        mean_residual_m: f32,
        n_observed: u32,
        n_beams: u32,
    },
    WindowDiscarded {
        beams: usize,
    },
    /// A first contradicting window: not inked, not yet lost.
    /// A window the watchdog would have called a contradiction, which the
    /// tracking's match put back on the map (see `watchdog_rescue`).
    WindowRescued { mean_residual_m: f32 },
    WindowQuarantined {
        mean_residual_m: f32,
        n_observed: u32,
    },
    /// The search proposed a pose; the next window must confirm it.
    RelocalizeCandidate {
        pose: Pose2,
        mean_residual_m: f32,
    },
    /// The shadow map asked where it sits in the saved one (see [`Shadow`]):
    /// the fit of its frame, the answer's numbers, and how many answers in
    /// a row now agree.
    ShadowAsked {
        fit: Pose2,
        score: f32,
        margin: f32,
        overlap: f32,
        cells: usize,
        agreed: u32,
        /// The overlay's contradiction (`align::contradictions`, the worse
        /// way round); 0 when the gate is off.
        contra: f32,
    },
    /// Enough answers agreed: the pose they put the duck at is the soft
    /// seed, for the windows to confirm.
    ShadowSeed { pose: Pose2 },
    /// A window refuted that seed.
    ShadowSeedRefuted,
    /// A window judged the soft seed (diagnostic): `verdict` confirmed,
    /// refuted, ambiguous or unjudgeable; `agreed` the run of agreeing
    /// windows after it; `kept` whether the seed survives the window.
    SeedJudged { pose: Pose2, verdict: &'static str, agreed: u32, kept: bool },
    /// A relocalization refused because too many of the window's rays
    /// pass through confident walls of the map on their way to the place
    /// (`MAPLOC_RAY_REFUSE`, on by default): `crossed` of the `judged` beams.
    RelocalizeRayRefused { pose: Pose2, crossed: u32, judged: u32 },
    /// Lost on a map, `refusals` places were refused this spell because
    /// their rays crossed the map's walls, and none was taken: the duck
    /// stands where the map has nothing like what it sees
    /// (`MAPLOC_RAY_OFF_MAP`; see [`Mapper::off_map`]). The search goes on;
    /// a pose found later takes it back.
    OffMapByRays { refusals: u32 },
    /// A search's relocalization refused: it puts the duck `distance_m`
    /// from where the walk's fit put it this lost spell, carried by the
    /// odometry since, farther than the fence allows
    /// (`MAPLOC_SHADOW_FENCE_M`).
    RelocalizeFenced { pose: Pose2, shadow: Pose2, distance_m: f32 },
    /// A pending candidate a window did not confirm, and dropped: `verdict`
    /// "unjudgeable", "ambiguous" or "refuted"; the window's residual and
    /// beams at the pose, and the travel since nomination.
    RelocalizeCandidateJudged {
        pose: Pose2,
        verdict: &'static str,
        mean_residual_m: f32,
        n_observed: u32,
        n_beams: u32,
        chord_m: f32,
    },
    /// The robot sat: it may have been carried, and neither odometry nor
    /// a keyhole ToF view can prove it was not (a kidnapped wall wedge
    /// aliases onto any wall, measured). The pose is suspect until a
    /// window confirms it — the current pose is pre-seeded as the
    /// relocalize candidate, so an unmoved robot confirms in one window.
    SuspectAfterSit,
    /// The robot sat because its host asked it to (see
    /// `Mapper::expect_sit`), no hand on it: the pose is kept.
    CommandedSit,
    /// The robot fell: same treatment as a sit — a fall can drag and spin.
    SuspectAfterFall,
    /// Seated since the fall: the search is global again.
    SatAfterFall,
    /// Picked up (see `Mapper::set_held`): the duck searches as at a boot.
    PickedUp,
    /// Picked up while still down from a fall (see `Mapper::set_held`):
    /// the fall's near search goes on, and widens after the carry's count
    /// of refuting windows rather than the fall's.
    PickedUpWhileDown,
    /// Picked up on its feet: believed only once held `HELD_BELIEVED_S`
    /// (see `Mapper::set_held`).
    PickedUpDoubted,
    /// The pose odometry carried was refuted window after window (see
    /// `carried_after_windows`): carried off, the duck searches the whole
    /// map as at a boot.
    SearchWidened,
    /// Soft suspicion (sit/fall/resume) expired: nothing could judge the
    /// pose either way for `suspect_give_up_windows` windows, so tracking
    /// resumed at the odometry-carried pose, unverified.
    ResumedUnverified {
        pose: Pose2,
    },
    /// The map could judge this window and flatly contradicts it.
    LostTracking {
        mean_residual_m: f32,
        n_observed: u32,
    },
    Relocalized {
        pose: Pose2,
        mean_residual_m: f32,
    },
    /// Lost on a map, `stands` stands in a row saw nothing the map holds
    /// anywhere (the last one's best fit `best_fit_m`): the duck stands
    /// where the map has nothing (see [`Mapper::off_map`]). The search
    /// goes on; a pose found later takes it back.
    OffMap {
        stands: u32,
        best_fit_m: f32,
    },
    RelocalizeRejected {
        best_pose: Pose2,
        mean_residual_m: f32,
    },
    /// A candidate that agreed, not believed: the scan leaves a valley
    /// through it along `along` (see [`crate::relocalize::valley_at`]).
    RelocalizeAmbiguous {
        pose: Pose2,
        along: (f32, f32),
    },
    /// Settling after a resume: the window corrected the pose and was not
    /// inked (see [`SettleConfig`]).
    WindowHeld {
        residual_m: f32,
        correction_m: f32,
    },
    /// Settling is over: `held` windows were held back, and `gave_up` when
    /// the map could not judge enough of them to settle and inking resumed
    /// on the cap.
    Settled {
        held: u32,
        gave_up: bool,
    },
    LoopClosed {
        n_loops: usize,
        dx: f32,
        dy: f32,
        dyaw: f32,
    },
    /// A long idle stand: the mapper rests (see [`RestConfig`]), still for
    /// `still_s`.
    RestBegan { still_s: f32 },
    /// A rest's watch judged a window against the map.
    RestWatched(RestWatch),
    /// The duck may have been moved while it rested: the pose is untrusted
    /// until a search confirms one (see [`Mapper::untrusted`]).
    Untrusted,
    /// The rest is over after `rested_s`: `why` is "job", "motion" (walked),
    /// "pushed" (moved with nobody walking it: past 5 cm or 0.15 rad of
    /// odometry, untrusted), "lost" (a sit or a fall: untrusted), "drift" (a
    /// watch: the windows correct the pose again) or "doubt" (watches
    /// contradicted the map: untrusted).
    RestEnded { rested_s: f32, why: &'static str },
    /// A vetted window matched the pre-stand map and moved the tracked
    /// pose by (dx, dy, dyaw) in the map frame.
    TrackingCorrected {
        dx: f32,
        dy: f32,
        dyaw: f32,
        residual_before_m: f32,
        residual_after_m: f32,
        n_beams_used: u32,
    },
}

/// One confirmation attempt's outcome: a candidate pose checked against a
/// fresh window. Confirmed = the window agrees at the implied pose;
/// refuted = the map judged it and said no (real evidence of
/// displacement); ambiguous = the map judged some beams and the verdict
/// fell between agreement and contradiction — keep searching, but this is
/// NOT a window the map had no opinion about; unjudgeable = the view
/// lands where the map truly has no opinion, the only kind of window the
/// give-up escape may consume.
enum Verdict {
    Confirmed(Pose2, f32),
    Refuted,
    Ambiguous,
    Unjudgeable,
}

pub struct Mapper {
    cfg: MapperConfig,
    slam: Slam,
    acc: WindowAccumulator,
    /// (t_s, x, y, yaw) over the last `still.window_s`.
    odom_window: Vec<(f32, f32, f32, f32)>,
    was_still: bool,
    /// The lost settings to restore once the boot's search has confirmed
    /// a pose (see `resumed_lost`).
    after_boot: Option<(f32, u32)>,
    window_opened: Option<f32>,
    windows: u32,
    lost: bool,
    /// Consecutive contradicting windows so far (reset by any agreeing one).
    suspect: u32,
    /// A relocalize candidate awaiting confirmation: (candidate pose, the
    /// tracked pose when it was proposed — odometry deltas since then move
    /// the candidate along with the robot).
    pending_reloc: Option<(Pose2, Pose2)>,
    /// The last search winner, carried to the pose of now, and how many
    /// consecutive searches agreed with it.
    last_search: Option<(Pose2, Pose2, u32)>,
    /// While lost on a map it already has, every basin the search still
    /// thinks plausible: the pose, when it was last seen, and how many
    /// windows have agreed with it, and how far the body has walked while
    /// it survived. One still window of an 8×8 ToF cannot tell a kitchen
    /// from another rectangle across the flat, and two windows a second
    /// apart are the same window twice — but an alias is contradicted by a
    /// viewpoint a few metres on, and the true place is not. Carried
    /// forward by odometry between windows.
    hypotheses: Vec<Hypothesis>,
    /// This mapper was resumed on a map from an earlier run and has never
    /// known where it is. Only then are several hypotheses carried: a
    /// kidnap has a prior worth using, and its recovery is measured.
    resumed_from_session: bool,
    /// A fall since the pose was last confirmed: the pose before it is no
    /// prior worth trusting (a fall drags and spins the body, and on the
    /// twin the duck got up elsewhere and relocalized 0.64 m off), so the
    /// valley test applies as at a boot, and nothing resumes unverified.
    after_fall: bool,
    /// The search after a fall holds to the carried pose (`after_fall_near`)
    /// until a sit says the body may be anywhere. A sit on its own feet holds
    /// it too (`sit_near`).
    fall_near: bool,
    /// The near search came from a sit, not a fall: the windows that refute
    /// the carried pose are counted, to widen it as after a fall.
    sit_near: bool,
    /// Searches run near the carried pose since a sit armed it.
    near_searches: u32,
    /// The windows seen while lost, each at the pose odometry carried it
    /// to: the island the search looks for (see `island_scan`).
    island: std::collections::VecDeque<(Pose2, Scan)>,
    /// The stop being looked at while lost, the last stops' views, and the
    /// places their searches proposed (`MAPLOC_STOP_VIEWS`, see `StopView`).
    stop: Option<StopBuilder>,
    /// The grid filter (see `gridfilter`, `MAPLOC_GRID_FILTER=0` turns it off): the belief
    /// while lost, the walking second being gathered for it, and when a hand
    /// took the duck (a hold of a second or more restarts the belief).
    gf: Option<crate::gridfilter::GridFilter>,
    /// Stands in a row, while lost, whose joined view fits nowhere on the
    /// map, and whether they are enough to say so (see [`Mapper::off_map`]).
    off_run: u32,
    off_map: bool,
    /// Places refused this lost spell because the window's rays crossed
    /// the map's walls (`MAPLOC_RAY_REFUSE`), and whether they are enough
    /// to say the duck is off its map (`MAPLOC_RAY_OFF_MAP`).
    ray_refusals: u32,
    ray_off: bool,
    /// When the first of them was refused (`MAPLOC_RAY_OFF_MAP_S`).
    ray_first_at: Option<f32>,
    /// This mapper is another's shadow map (see [`Shadow`]).
    is_shadow: bool,
    walk: Option<StopBuilder>,
    gf_held_since: Option<f32>,
    stops: std::collections::VecDeque<StopView>,
    stop_cands: std::collections::VecDeque<(Pose2, Pose2)>,
    /// The lost windows' searches kept for triangulation (see
    /// `triangulate`): where odometry had the duck, the window, and the
    /// basins its search proposed.
    looks: std::collections::VecDeque<Look>,
    /// Booted on a saved map and not yet confirmed anywhere on it: the
    /// confirmation of a candidate needs travel, not just a second look.
    booting: bool,
    /// The search after a believed carry: the map was held before it, so
    /// the gyro's heading still holds in the map's frame, though `booting`
    /// is set as at a boot (see `search_cfg`).
    carried_heading: bool,
    /// The gyro's heading means something in the map's frame: this mapper
    /// has tracked on the map since it started. Not so on a resumed session
    /// until a pose is confirmed — the duck may have been turned while off.
    heading_live: bool,
    /// Windows spent hard-lost (the watchdog's verdict, not a sit/fall).
    lost_windows: u32,
    /// Lost windows in a row that refuted the carried pose (see
    /// `carried_after_windows`); one that could not judge it keeps the count.
    refuted_windows: u32,
    /// In a hand, as the host last said (see `set_held`).
    held: bool,
    /// Picked up while still down from a fall: maybe a hand, maybe the
    /// stand-up the detector takes for one (see `set_held`).
    held_while_down: bool,
    /// When the pick-ups while down went up, the burst so far (see
    /// `down_pulses`).
    down_pulses: Vec<f32>,
    /// When the host's "held" last went up (seconds, `set_held`'s clock).
    held_since: f32,
    /// Picked up on its feet, not yet held `held_believed_s`: a hand or
    /// the detector's mistake (see `set_held`).
    held_pending: bool,
    /// Lost by the watchdog's verdict — a contradiction with the map —
    /// as opposed to a sit, a fall or a resume. Only this kind may give
    /// up and resume on odometry: a carried robot's seed, once refuted,
    /// must never (see the kidnap tests).
    hard_lost: bool,
    /// The "I was not moved" hypothesis, when suspicion is soft (sit,
    /// fall, session resume — no scan has contradicted the pose). Same
    /// (pose, tracked-then) carrying as `pending_reloc`. Cleared when a
    /// judgeable window REFUTES it: that is evidence of displacement, and
    /// the give-up escape must never fire after evidence.
    soft_seed: Option<(Pose2, Pose2)>,
    /// Windows since suspicion that could not be judged either way.
    unjudged: u32,
    /// Consecutive windows that AGREED with the soft seed. Two are needed
    /// before tracking resumes on it — see the seed-confirmation comment.
    seed_agreed: u32,
    /// The map of what the lost duck has walked since boot, asked now and
    /// then where it sits in the saved one (see [`Shadow`]).
    shadow: Option<Box<Shadow>>,
    /// The soft seed came from the shadow's fit: its uniqueness is the
    /// fit's, over the whole walk, and the one-window gates are not asked.
    seed_from_map: bool,
    /// The soft seed came from this window's basins near a refuted shadow
    /// seed (`seed_near`).
    seed_near_shadow: bool,
    /// Where the walk's fit last put the duck this lost spell and the
    /// odometry then (`MAPLOC_SHADOW_FENCE_M`): outlives a window's
    /// refusal of the seed, cleared by a relocalization, a new spell, a
    /// fall or a sit.
    shadow_fence: Option<(Pose2, Pose2)>,
    /// The map as it stood when the current stand began — what the
    /// watchdog judges the stand's windows against. Judging against the
    /// LIVE map lets a kidnapped stand vouch for itself: its first window
    /// paints the kidnapper's room, and every following window then
    /// "agrees with the map" it just painted (measured: vs-map 0.005
    /// while vs-truth 0.3–0.5). Ink earned during a stand never testifies
    /// for that stand.
    stand_grid: Option<OccupancyGrid>,
    /// `continuous` only: frames since the last correction, and when that
    /// was. See [`MapperConfig::continuous_correct_s`].
    roll: WindowAccumulator,
    roll_at: f32,
    /// The last window handed to `absorb_window`, whatever became of it —
    /// a bench inspects it to score composites against ground truth. One
    /// composite clone per window; noise next to the integration itself.
    last_window: Option<(Pose2, Scan)>,
    /// How sure the pose is, map frame (see [`crate::uncertainty`]): grown by
    /// odometry, shrunk by every window the map judges, set afresh when a
    /// search confirms a pose. Meaningless while lost.
    cov: crate::uncertainty::Cov3,
    /// The odometry pose the covariance was last carried to.
    cov_odom: Option<Pose2>,
    /// Settling after a resume (see [`SettleConfig`]): settled windows in a
    /// row, and windows held so far.
    settling: Option<(u32, u32)>,
    /// The valleys refused while lost: (candidate, tracked pose then, the
    /// valley's direction), see [`Mapper::valley_blocks`].
    valleys: Vec<(Pose2, Pose2, (f32, f32))>,
    /// How far the tracking corrections of the current stand have moved
    /// the pose, map frame: the stand's windows are matched with their
    /// prior where the stand began, not on the last window's answer (see
    /// `absorb_window`).
    stand_moved: (f32, f32),
    /// Where the tracking's last correction left the pose: a frozen map's
    /// wider bar waits for the body to have left it (`tracking_cfg`).
    last_fix: Option<(f32, f32)>,
    /// Residuals after the tracking's match, latest first-in (`MAPLOC_TRACK_ADAPT_Q`).
    track_after: std::collections::VecDeque<f32>,
    /// When the current stand began, while the body is still.
    still_since: Option<f32>,
    /// A job drives the body (the host's word, [`Mapper::set_engaged`]):
    /// no rest begins, and one under way ends.
    engaged: bool,
    /// Untrusted, and the body walked since with no job asking: someone
    /// else drives it (the pad, an app), so the search listens as a job's
    /// would (`MAPLOC_UNTRUSTED_WALK_SEARCH`).
    walk_asks: bool,
    /// Until when (host seconds) a sit is the host's own (see
    /// [`Mapper::expect_sit`]) ...
    sit_expected_until: f32,
    /// ... and whether the sit under way is one: kept until the body is up.
    sit_commanded: bool,
    /// The rest under way, if any (see [`RestConfig`]).
    rest: Option<Rest>,
    /// The last watch, rest or not since.
    last_watch: Option<RestWatch>,
    /// This stand's watches already made the pose doubtful once: a rest
    /// after it agrees with whatever residual its search left, past
    /// `agree_max_m` or not, and only a change from there is news. Without
    /// it a search that could do no better than resume unverified was
    /// asked again every 72 s (the twin, 2026-10-01). Over with the stand.
    doubt_spent: bool,
    /// The pose is untrusted (see [`Mapper::untrusted`]).
    untrusted: bool,
    /// An uncommanded motion out of a rest under way: the odometry pose the
    /// rest left, to measure the push against.
    pushed_from: Option<Pose2>,
    /// This stand's watches already woke the windows once on a residual
    /// their own match could not explain; the next such watch counts toward
    /// the doubt. Over with the stand.
    windows_tried: bool,
}

/// `MAPLOC_WATCHDOG_RESCUE=0`: the watchdog judges a window at the carried
/// pose alone, as before 2026-09-28.
fn watchdog_rescue() -> bool {
    std::env::var("MAPLOC_WATCHDOG_RESCUE").map_or(true, |v| v != "0")
}

/// A frozen map's bar on where the tracking's correction ends, in metres
/// (`TrackingConfig::max_residual_after_m` holds for a map still inked).
/// That bar guards the ink, and a frozen map takes none, while under it the
/// pose goes uncorrected just when it needs it: a pose 10 cm off matched
/// back the right way ending at 3-6 cm, was refused window after window, and
/// odometry carried it to 0.54 m (casa_ingombra on the twin, 2026-11-05).
const FROZEN_MAX_RESIDUAL_AFTER_M: f32 = 0.06;
/// How far from the last correction the body must be for that wider bar.
const FROZEN_FIX_AFTER_M: f32 = 0.10;

/// `MAPLOC_FROZEN_RESIDUAL_BAR=<metres>`: a frozen map's bar on the
/// tracking's correction (0.06; 0.02 is the bar of a map still inked, as
/// before 2026-11-06).
fn frozen_residual_bar() -> f32 {
    std::env::var("MAPLOC_FROZEN_RESIDUAL_BAR").ok().and_then(|v| v.parse().ok()).unwrap_or(FROZEN_MAX_RESIDUAL_AFTER_M)
}

/// `MAPLOC_LOCAL_AFTER_BOOT=0`: every loss on a resumed map searches the
/// whole map with every hypothesis, as before 2026-09-28.
fn local_after_boot() -> bool {
    std::env::var("MAPLOC_LOCAL_AFTER_BOOT").map_or(true, |v| v != "0")
}

/// `MAPLOC_MULTI_HYP=0` turns the multi-hypothesis boot search off, for
/// measuring against the single-best agreement it replaces.
fn multi_hypothesis() -> bool {
    std::env::var("MAPLOC_MULTI_HYP")
        .map(|v| v != "0")
        .unwrap_or(true)
}

/// How far the body must have got from where it first saw a hypothesis
/// before the hypothesis can be believed — the chord, not the path. The
/// path lied: a duck turning on the spot drifts a decimetre a kick, and
/// twelve kicks "walked" 1.5 m without leaving the square metre it woke
/// on, which is how four wake-ups in five confirmed the mirror image
/// (2026-09-14). `MAPLOC_HYP_TRAVEL` overrides it.
fn hypothesis_travel_m() -> f32 {
    std::env::var("MAPLOC_HYP_TRAVEL")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1.0)
}

/// How many times `carried_after_windows` a fall's near search gets
/// before it widens. The twin A/B of 2026-11-09: widened after six, the
/// falls the near search used to find (8 of 12) went unfound (3 of 12).
const FALL_PATIENCE: u32 = 4;

/// Held this long, it is a hand, not the stand-up or a walking pulse (see
/// `Mapper::set_held`): the twin, 2026-11-09, the stand-up read as held
/// for about a second, the shortest hand carry for three. 2.0 until
/// 2026-12-04; 1.0 as Pollen's own mapper: on Pollen's real recordings
/// (salone_jj s2 + s3, with the search below) carries found 1 → 4 of 10,
/// none wrong, and the twin's A/B (CR, 2026-12-04) lost nothing: after
/// a fall or a carry 20 of 24 found against 19, journeys 48/48 both,
/// wakes 17/19 both.
const HELD_BELIEVED_S: f32 = 1.0;

/// `MAPLOC_UNTRUSTED_WALK_SEARCH`: an untrusted pose (see
/// `Mapper::distrust`) is searched for with no job asking — `2` (the
/// default since 2026-12-04) at once, the duck still standing where it
/// was set down; `1` only once the body walks (someone else drives it: the
/// pad, an app); `0` only while a job walks, as before. Pollen's real
/// recordings were carried and walked by the pad with no job, and the
/// search never ran on them.
fn untrusted_walk_search() -> bool {
    std::env::var("MAPLOC_UNTRUSTED_WALK_SEARCH").map_or(true, |v| v == "1" || v == "2")
}
fn untrusted_search_at_once() -> bool {
    std::env::var("MAPLOC_UNTRUSTED_WALK_SEARCH").map_or(true, |v| v == "2")
}

/// `MAPLOC_PICKED_UP_HELD_S=<s>`: how long "held" must last before a
/// pick-up is believed ([`HELD_BELIEVED_S`]); 0 believes one on its feet
/// at once, as before 2026-11-10; 2 as before 2026-12-04.
fn held_believed_s() -> f32 {
    std::env::var("MAPLOC_PICKED_UP_HELD_S").ok().and_then(|v| v.parse().ok()).unwrap_or(HELD_BELIEVED_S)
}

/// `MAPLOC_PICKED_UP_DOWN=0`: a pick-up while down from a fall is
/// believed outright, as one standing (see `Mapper::set_held`).
/// `MAPLOC_SIT_NEAR=0`: a sit makes the search global, as before
/// 2026-11-15; otherwise a sit holds it near the carried pose, as a fall
/// does (see `after_fall_near`), until a pick-up or the windows that refute
/// that pose (`carried_after_windows`) say it was carried.
/// `MAPLOC_SIT_NEAR_SEARCHES`: 0 off; see the search in `absorb_window`.
fn sit_near_searches() -> u32 {
    std::env::var("MAPLOC_SIT_NEAR_SEARCHES").ok().and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// `MAPLOC_DEBUG_TRUTH=<file>`: lines "<session s> <x> <y> <yaw rad>", the
/// true pose in the map's frame; every search then prints how the map
/// scores the truth beside its best (a replay diagnostic).
fn debug_truth_at(t_s: f32) -> Option<Pose2> {
    static T: std::sync::OnceLock<Vec<(f32, Pose2)>> = std::sync::OnceLock::new();
    let v = T.get_or_init(|| {
        std::env::var("MAPLOC_DEBUG_TRUTH")
            .ok()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|text| {
                text.lines()
                    .filter_map(|l| {
                        let f: Vec<f32> = l.split_whitespace().filter_map(|x| x.parse().ok()).collect();
                        (f.len() == 4).then(|| (f[0], (f[1], f[2], f[3])))
                    })
                    .collect()
            })
            .unwrap_or_default()
    });
    let i = v.partition_point(|(t, _)| *t < t_s);
    v.get(i).filter(|(t, _)| (*t - t_s).abs() < 0.3).map(|(_, p)| *p)
}

/// `MAPLOC_ISLAND_WINDOWS`: see `Mapper::island_scan`.
fn island_windows() -> usize {
    std::env::var("MAPLOC_ISLAND_WINDOWS").ok().and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// `MAPLOC_ISLAND_SPOT_M`: see `Mapper::island_scan`.
fn island_spot_m() -> f32 {
    std::env::var("MAPLOC_ISLAND_SPOT_M").ok().and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(0.0)
}

/// `MAPLOC_CARRY_YAW_DEG` (default 8 since 2026-11-27, 0 = the whole
/// circle): see `Mapper::search_cfg`.
fn carry_yaw_deg() -> f32 {
    std::env::var("MAPLOC_CARRY_YAW_DEG").ok().and_then(|v| v.parse::<f32>().ok()).filter(|v| v.is_finite()).unwrap_or(8.0)
}

fn sit_near() -> bool {
    std::env::var("MAPLOC_SIT_NEAR").map_or(true, |v| v != "0")
}

/// `MAPLOC_DOWN_PULSES=n` (3 by default, 0 = off as before 2026-11-18):
/// n pick-ups while down, each within
/// `MAPLOC_DOWN_PULSE_GAP_S` (3 s) of the one before, are a hand. A hand
/// lifting a fallen duck reads as pulses 1–3 s apart for as long as the
/// carry lasts; the duck's own stand-up as one every 15–20 s. Doubted one
/// by one, a carry of 4 m from a fall kept the near search on, which
/// confirmed an alias by the old pose 4 times in 5 (the twin, casa_arredata
/// fallcarry from (1.4, 1.2), 2026-11-17).
fn down_pulses() -> usize {
    std::env::var("MAPLOC_DOWN_PULSES").ok().and_then(|v| v.parse().ok()).unwrap_or(3)
}

fn down_pulse_gap_s() -> f32 {
    std::env::var("MAPLOC_DOWN_PULSE_GAP_S").ok().and_then(|v| v.parse().ok()).unwrap_or(3.0)
}

fn picked_up_while_down_doubted() -> bool {
    std::env::var("MAPLOC_PICKED_UP_DOWN").map_or(true, |v| v != "0")
}

/// `MAPLOC_CARRIED_AFTER=n`: the windows that refute the carried pose
/// before the search widens (see `MapperConfig::carried_after_windows`);
/// 0 keeps the search near and the give-up, as before 2026-11-09.
fn carried_after_windows() -> u32 {
    std::env::var("MAPLOC_CARRIED_AFTER").ok().and_then(|v| v.parse().ok()).unwrap_or(6)
}

/// How many hits the leading hypothesis must have over the runner-up before
/// it is nominated. One was not a lead: in a corridor the 180° twin agrees
/// with every window the truth agrees with until a doorway comes into
/// view, and a lead of one is noise (a wake-up came home 123° wrong that
/// way, 2026-09-14). `MAPLOC_HYP_LEAD` overrides it.
fn hypothesis_lead() -> u32 {
    std::env::var("MAPLOC_HYP_LEAD").ok().and_then(|v| v.parse().ok()).unwrap_or(3)
}

/// Two valleys that cross resolve each other (see `Mapper::valley_blocks`);
/// `MAPLOC_VALLEY_CROSS=0` for the valley test alone. On since the replay
/// of 35 recorded boots (2026-09-25): 33 confirmed against 32, none wrong
/// that was not wrong before, casa_arredata's alias still refused, the
/// median boot 179 -> 155 s (one house2 boot 328 -> 117 s).
fn valley_cross() -> bool {
    std::env::var("MAPLOC_VALLEY_CROSS").map(|v| v != "0").unwrap_or(true)
}
/// Refused valleys remembered while lost.
const VALLEYS_KEPT: usize = 12;

/// After a fall the search's answer must lie where the fall can have put the
/// body: within the hard-lost radius and heading of the odometry-carried pose,
/// the best such basin if the winner does not. A fall moves the duck by
/// decimetres and odometry follows its turning, while a flat of repeated
/// rectangles offers aliases metres away at residual 0.00: on the replays of
/// 18 falls the true candidates lay within 0.26 m and 0.06 rad bar one
/// odometry jump, the 60 false ones all outside (BAM twin, 2026-11-07). A sit
/// after a fall lifts it: the duck may be anywhere, the search is global. A
/// sit on its feet holds to it as well (`sit_near`), unless held. A hand is not
/// looked for: one odometry follows moves the carried pose along, one it does
/// not follow leaves no trace, and the stand's own sway (0.2 rad) reads as a
/// push. Carried off without a sit, the duck stays lost until a sit or a restart.
fn after_fall_near(r: &mut crate::relocalize::RelocalizeResult, now: Pose2, cfg: &MapperConfig) {
    let near = |p: Pose2| {
        (p.0 - now.0).hypot(p.1 - now.1) <= cfg.hard_lost_search_radius_m
            && wrap_pi(p.2 - now.2).abs() <= cfg.hard_lost_search_yaw_rad
    };
    if near(r.pose) {
        return;
    }
    let found = r.basins.iter().find(|&&(p, e)| near(p) && e <= cfg.relocalize.max_mean_residual_m);
    match found {
        Some(&(p, e)) => {
            r.pose = p;
            r.mean_residual_m = e;
            r.accepted = r.n_beams_used >= cfg.relocalize.min_beams_used;
        }
        None => r.accepted = false,
    }
}

/// At boot, how far the body must have moved between the window that
/// nominated a candidate and the one that confirms it. Two windows from
/// the same spot are the same window twice, and an alias agrees with
/// itself; the wall that tells the alias from the truth is the one that
/// comes into view after a leg. `MAPLOC_CONFIRM_TRAVEL` overrides it.
/// `MAPLOC_CARRIED_ACCEPT=1`: see the boot search's candidate.
fn carried_accept() -> bool {
    std::env::var("MAPLOC_CARRIED_ACCEPT").is_ok_and(|v| v == "1")
}

/// `MAPLOC_CARRIED_ACCEPT_LEAD` (99 by default: no rival at all): hits the
/// carried hypothesis must lead its runner-up by to be believed.
fn carried_accept_lead() -> u32 {
    std::env::var("MAPLOC_CARRIED_ACCEPT_LEAD").ok().and_then(|v| v.parse().ok()).unwrap_or(99)
}

/// `MAPLOC_RESID_ACCEPT=1`: after a carry, judge hypotheses by their mean
/// fit over the windows, not by their hit count (see the boot search).
fn resid_accept() -> bool {
    std::env::var("MAPLOC_RESID_ACCEPT").is_ok_and(|v| v == "1")
}

/// `MAPLOC_RESID_MARGIN` (metres, 0.03): how much worse every judged rival
/// must fit than the best for the best to be believed.
fn resid_margin_m() -> f32 {
    std::env::var("MAPLOC_RESID_MARGIN").ok().and_then(|v| v.parse().ok()).unwrap_or(0.03)
}

/// `MAPLOC_RESID_SCORE` (0): bit 1 judges along the ray (no seeing
/// through a confident wall), bit 2 charges beams the map cannot judge.
fn resid_score_mode() -> u32 {
    std::env::var("MAPLOC_RESID_SCORE").ok().and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// `MAPLOC_RAY_REFUSE=<fraction>` (0.6; 0 turns it off): a relocalization is refused
/// when at least this fraction of its window's judged beams pass through a
/// confident wall of the map before their endpoint (and at least
/// [`RAY_REFUSE_MIN_JUDGED`] beams were judged). The endpoint judge alone
/// confirmed a duck woken in a room the map never saw (casa_comune's den,
/// twin, 2026-12-02) in cluttered places elsewhere, where every endpoint is
/// near some wall: 76-84 % of the den's rays crossed the map's walls there,
/// 10-17 % at the right poses of the same run. Real carries' right fixes
/// reach 42-55 % (the real map's doubled walls), hence 0.6.
fn ray_refuse_frac() -> f32 {
    envf32("MAPLOC_RAY_REFUSE", 0.6)
}
const RAY_REFUSE_MIN_JUDGED: u32 = 20;
/// `MAPLOC_RAY_OFF_MAP=<n>` (3; 0 never): with the ray test on, this many
/// places refused by it in one lost spell, none taken, say the duck is off
/// its map. Offline at `MAPLOC_RAY_REFUSE=0.6` (2026-12-02): no place
/// refused on the twin's 25 wakes in mapped rooms nor on 72 real carries;
/// 1-67 per wake in casa_comune's den.
fn ray_off_map_after() -> u32 {
    envf32("MAPLOC_RAY_OFF_MAP", 3.0) as u32
}
/// `MAPLOC_RAY_OFF_MAP_S=<s>` (150): and the first of those refusals at
/// least this long ago. In a mapped room the search's first proposals are
/// often lookalikes elsewhere, refused by their rays before the right
/// place comes: the twin's bedroom1 wake (2026-12-02) had three refused in
/// 20 s, 89 s after waking, and said "off the map" at once.
fn ray_off_map_s() -> f32 {
    envf32("MAPLOC_RAY_OFF_MAP_S", 150.0)
}

fn resid_see_through_fp() -> i16 {
    std::env::var("MAPLOC_RESID_SEE_THROUGH").ok().and_then(|v| v.parse().ok()).unwrap_or(300)
}

/// `MAPLOC_RESID_MAX` (metres, off by default): the best fit's own mean
/// must be under it — a place the map hardly knows fits nothing well.
fn resid_max_m() -> f32 {
    std::env::var("MAPLOC_RESID_MAX").ok().and_then(|v| v.parse().ok()).unwrap_or(f32::INFINITY)
}

/// `MAPLOC_RESID_MIN_WINDOWS` (2): judged windows the best needs.
fn resid_min_windows() -> u32 {
    std::env::var("MAPLOC_RESID_MIN_WINDOWS").ok().and_then(|v| v.parse().ok()).unwrap_or(2)
}

/// `MAPLOC_UNJUDGED_KEEPS=1`: see `Mapper::frame`'s candidate check.
fn unjudged_keeps() -> bool {
    std::env::var("MAPLOC_UNJUDGED_KEEPS").is_ok_and(|v| v == "1")
}

fn confirm_travel_m() -> f32 {
    std::env::var("MAPLOC_CONFIRM_TRAVEL")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0.5)
}

/// The particle filter (`mcl.rs`) once ran here as a boot search on a
/// resumed map (`MAPLOC_MCL=1`, with `_N`, `_YAW`, `_TRAVEL`, `_RESID`):
/// measured and left off (docs/todo-map.md), the multi-hypothesis search
/// and the shadow map took its place, and it was removed 2026-09-30. `mcl.rs` stays, Pollen's code.

/// A place the search thinks the duck might be, while it is lost on a map
/// it already has.
#[derive(Clone, Copy)]
struct Hypothesis {
    pose: Pose2,
    /// The raw odometry pose when it was last carried forward. While the
    /// mapper is lost the tracked pose is frozen on purpose — the tick
    /// that advances it is skipped, so a guess is never laundered into the
    /// graph — and odometry is the only thing that still moves.
    seen: Pose2,
    /// Windows that have agreed with it — with triangulation on (`MAPLOC_TRIANGULATE`),
    /// spots: a window counts only `tri_spacing_m()` from the last that did.
    hits: u32,
    /// The raw odometry pose of the last window that counted a hit.
    spot: Pose2,
    /// The raw odometry pose where it was first seen.
    origin: Pose2,
    /// The farthest the body has been from `origin` while it survived —
    /// a chord, so turning on the spot counts for nothing.
    travel: f32,
    /// Sum of the mean residuals of the windows that could judge it, and
    /// how many those were (`MAPLOC_RESID_ACCEPT`).
    rsum: f32,
    rn: u32,
}

impl Mapper {
    /// A mapper resumed on a saved map, which does not know where it is:
    /// the pose is lost from the first window and the search decides,
    /// under the uniqueness and agreement gates, instead of the saved
    /// `tracked` pose being taken on trust. This is what a robot switched
    /// on in a house it has mapped before needs — the saved pose is only
    /// right if it was switched on where it was switched off.
    pub fn resumed_lost(cfg: MapperConfig, slam: Slam) -> Self {
        let mut mapper = Self::new(cfg, slam);
        mapper.search_afresh();
        mapper
    }

    /// As [`Mapper::resumed_lost`], the slam's pose the seed, its
    /// uniqueness vouched for by a whole-map fit that put it there (where
    /// the live map sat on the loaded one): two windows and the valley test
    /// are still asked, not the one-window uniqueness test, which refused a
    /// right seed for 237 s in casa_comune's look-alike rooms (tools_test,
    /// 2026-12-01).
    pub fn resumed_lost_vouched(cfg: MapperConfig, slam: Slam) -> Self {
        let mut mapper = Self::resumed_lost(cfg, slam);
        mapper.seed_near_shadow = true;
        mapper
    }

    /// The pose is nobody's to vouch for: search the whole map as at a
    /// boot on it. The two settings that make a kidnap recoverable are
    /// wrong here. `hard_lost_search_radius_m` keeps the search near where
    /// the duck thinks it is — but that is exactly what must not be
    /// trusted; search the whole map instead. And giving up means falling
    /// back to that same pose, so do not: keep searching and let the
    /// client decide what to do while the pose is unconfirmed. The shadow
    /// map walks along (see [`Shadow`]); its own mapper inks whatever the
    /// configuration says of the live map — frozen in localize, where it
    /// inked nothing and never asked (not once in the twin's localize boots
    /// of 2026-10-01) — and never rests.
    fn grid_filter(&self) -> bool {
        self.cfg.grid_filter && grid_filter_env()
    }

    fn search_afresh(&mut self) {
        self.held_while_down = false;
        let mut shadow_cfg = self.cfg.clone();
        if let Some((radius, give_up)) = self.after_boot {
            shadow_cfg.hard_lost_search_radius_m = radius;
            shadow_cfg.lost_give_up_windows = give_up;
        } else {
            self.after_boot = Some((self.cfg.hard_lost_search_radius_m, self.cfg.lost_give_up_windows));
        }
        shadow_cfg.frozen = false;
        shadow_cfg.rest.enabled = false;
        self.cfg.hard_lost_search_radius_m = 0.0;
        self.cfg.lost_give_up_windows = 0;
        self.lost = true;
        self.hard_lost = true;
        self.resumed_from_session = true;
        self.booting = true;
        self.hypotheses.clear();
        self.valleys.clear();
        self.lost_windows = 0;
        self.refuted_windows = 0;
        self.shadow = None;
        if shadow_enabled() {
            self.begin_shadow(shadow_cfg);
        }
    }

    /// A fresh shadow map of the walk from here (see [`Shadow`]), asked
    /// against the map as it stands now.
    fn begin_shadow(&mut self, shadow_cfg: MapperConfig) {
        self.shadow_fence = None;
        if let Some(saved) = self.slam.render() {
            let mut fresh = Mapper::new(shadow_cfg, Slam::new(crate::pipeline::SlamConfig::default()));
            fresh.is_shadow = true;
            self.shadow = Some(Box::new(Shadow {
                fresh,
                saved,
                origin: None,
                chord: 0.0,
                starts: None,
                next_ask: None,
                prev: None,
                agreed: 0,
                agreed_wide: 0,
                rivals: Vec::new(),
            }));
        }
    }

    /// `MAPLOC_SHADOW_ANY=1`: every loss — a sit, a fall, a contradiction —
    /// starts a shadow map too, not only a boot or a believed carry. The
    /// lost duck keeps mapping what it walks, apart from the map, and the
    /// walk's map is fitted to the map once it holds several stops.
    fn shadow_on_any_loss(&mut self) {
        if self.shadow.is_some() || !shadow_any() {
            return;
        }
        let mut shadow_cfg = self.cfg.clone();
        shadow_cfg.frozen = false;
        shadow_cfg.rest.enabled = false;
        shadow_cfg.hard_lost_search_radius_m = 0.0;
        shadow_cfg.lost_give_up_windows = 0;
        self.begin_shadow(shadow_cfg);
    }

    /// The duck may have been moved anywhere while it rested (see
    /// [`RestConfig`]): the pose is untrusted until the search, global as
    /// at a boot, confirms one — "not moved" its first hypothesis, the
    /// carried pose as the soft seed. Nothing is searched while no job asks
    /// (see [`Mapper::set_engaged`]): the duck does not wander on its own,
    /// and the windows of a stand cannot settle it alone; the host walks it
    /// (quack-nav's homecoming search) when one does.
    fn distrust(&mut self, notes: &mut Vec<Note>) {
        self.carried_heading = !self.booting && self.mapped();
        if !self.lost {
            self.arm_suspicion();
        }
        self.search_afresh();
        // `MAPLOC_DEBUG_NO_HEADING=1`, replays and the lab only: the carry
        // as a cold boot, the gyro's heading thrown away.
        if std::env::var("MAPLOC_DEBUG_NO_HEADING").is_ok_and(|v| v == "1") {
            self.heading_live = false;
            self.carried_heading = false;
        }
        self.untrusted = true;
        // `MAPLOC_UNTRUSTED_WALK_SEARCH=2` (the default): searched for at
        // once, the duck still standing where it was set down.
        self.walk_asks = untrusted_search_at_once();
        notes.push(Note::Untrusted);
    }

    pub fn new(cfg: MapperConfig, slam: Slam) -> Self {
        let accumulator = cfg.accumulator;
        // The rolling window of `continuous` must not vote. The vote asks
        // several frames to agree on the same world cell, which is what
        // makes a *still* window sharp — and what empties a moving one: the
        // endpoints walk with the body, nothing agrees, and the composite
        // comes out with no beams at all (measured 2026-09-13, the first
        // attempt corrected the pose exactly zero times in seven minutes).
        let rolling = AccumulatorConfig {
            min_window_frames: usize::MAX,
            ..accumulator
        };
        let mut mapper = Self {
            acc: WindowAccumulator::new(accumulator),
            cfg,
            slam,
            odom_window: Vec::new(),
            was_still: false,
            stand_moved: (0.0, 0.0),
            last_fix: None,
            track_after: std::collections::VecDeque::new(),
            still_since: None,
            engaged: false,
            walk_asks: false,
            sit_expected_until: f32::NEG_INFINITY,
            sit_commanded: false,
            rest: None,
            last_watch: None,
            doubt_spent: false,
            untrusted: false,
            pushed_from: None,
            windows_tried: false,
            after_boot: None,
            window_opened: None,
            windows: 0,
            lost: false,
            suspect: 0,
            pending_reloc: None,
            last_search: None,
            hypotheses: Vec::new(),
            after_fall: false,
            fall_near: false,
            sit_near: false,
            near_searches: 0,
            island: std::collections::VecDeque::new(),
            stop: None,
            gf: None,
            off_run: 0,
            off_map: false,
            ray_refusals: 0,
            ray_off: false,
            ray_first_at: None,
            is_shadow: false,
            walk: None,
            gf_held_since: None,
            stops: std::collections::VecDeque::new(),
            stop_cands: std::collections::VecDeque::new(),
            looks: std::collections::VecDeque::new(),
            resumed_from_session: false,
            booting: false,
            carried_heading: false,
            heading_live: true,
            lost_windows: 0,
            refuted_windows: 0,
            held: false,
            held_while_down: false,
            down_pulses: Vec::new(),
            held_since: 0.0,
            held_pending: false,
            hard_lost: false,
            soft_seed: None,
            unjudged: 0,
            seed_agreed: 0,
            shadow: None,
            seed_from_map: false,
            seed_near_shadow: false,
            shadow_fence: None,
            stand_grid: None,
            roll: WindowAccumulator::new(rolling),
            roll_at: 0.0,
            last_window: None,
            // A fresh map's origin is the pose: known exactly.
            cov: crate::uncertainty::diagonal(0.0, 0.0),
            cov_odom: None,
            settling: None,
            valleys: Vec::new(),
        };
        // A resumed session cannot vouch for its pose: the robot may have
        // been moved, or even booted in another room, while the daemon was
        // down. Suspect until a window confirms — an unmoved robot
        // confirms in one. (A fresh mapper has nothing to confirm against
        // and starts trusting, as it must.)
        if mapper.slam.n_submaps() > 0 {
            mapper.heading_live = false;
            mapper.arm_suspicion();
        }
        mapper
    }

    /// Soft suspicion: keep tracking odometry, ink nothing, and let the
    /// windows either confirm the carried pose, refute it (→ search), or
    /// exhaust the give-up budget.
    /// Whether the map holds anything a window could be judged against:
    /// inked by this mapper, or loaded with the session.
    fn mapped(&self) -> bool {
        self.windows > 0 || self.slam.render().is_some_and(|g| g.log_raw().iter().any(|&l| l != 0))
    }

    fn arm_suspicion(&mut self) {
        self.lost = true;
        self.near_searches = 0;
        self.island.clear();
        self.clear_stops();
        self.looks.clear();
        self.suspect = 0;
        self.unjudged = 0;
        self.seed_agreed = 0;
        let here = self.slam.tracked();
        self.soft_seed = Some((here, here));
        self.pending_reloc = None;
        self.last_search = None;
        self.hard_lost = false;
        self.refuted_windows = 0;
        self.shadow_on_any_loss();
    }

    /// The host's word that a hand holds the robot (robotd's pick-up
    /// detector). A pick-up is a carry for certain where a sit only may be
    /// one: the soft seed "not moved" still goes first, but the search is
    /// the boot's — global, several hypotheses, confirmed only once the
    /// body has walked between them — not a sit's single best answer, which
    /// in the twin's furnished flat bounced between aliases at residual
    /// 0.000 and never agreed twice (findme_bench, 2026-11-09). A fall's
    /// near search is lifted with it. As for a duck moved while it rested
    /// (see `distrust`) the pose is untrusted: the host's next job finds it
    /// first, walking — a boot's search does not confirm standing.
    ///
    /// Down from a fall, a pick-up is not believed outright: robotd hands
    /// the fallen duck back to its policy, whose stand-up attempts read as
    /// a hand to the detector (the twin, 2026-11-09: "picked up" for a
    /// second every 15–20 s while it lay, p 0.80–0.81 against 0.91–0.99
    /// for a hand; two of six falls lost their pose to it). The fall's
    /// near search goes on, the sit it also reads as does not lift it, and
    /// six windows refuting the pose — the carry's count, not the fall's
    /// four times that — widen the search (see `carried_after_windows`):
    /// a false pick-up costs nothing. Held `HELD_BELIEVED_S` on, it is a
    /// hand after all and is believed as one standing (the twin A/B of
    /// 2026-11-09: doubted to the end, hand carries from a fall were found
    /// 3 of 12 times against 5 of 12 believed).
    ///
    /// On its feet too a pick-up is believed only once held
    /// `HELD_BELIEVED_S`: the twin's exploration A/B of 2026-11-10 saw
    /// the detector fire for 0.84 s at p 0.94 while the duck walked, and
    /// 4 of 4 later sessions lost to it, untrusted with nobody to find
    /// it. A hand carry holds it for seconds.
    ///
    /// `t`: the host's clock in seconds, as given to `observe`.
    ///
    /// `down`: the body is tilted off upright, as the host's gravity says
    /// — still lying where it fell, though the pose was found again.
    pub fn set_held(&mut self, held: bool, down: bool, t: f32, notes: &mut Vec<Note>) {
        // A carry breaks odometry's chain: the island starts after it.
        if held != self.held {
            self.island.clear();
            if !self.grid_filter() {
                self.clear_stops();
            } else if held {
                // The filter's belief survives the detector's blips: only a
                // hold of a second or more is a carry.
                self.gf_held_since = Some(t);
                self.stop = None;
                self.walk = None;
            } else if self.gf_held_since.take().is_some_and(|t0| t - t0 > 1.0) {
                self.clear_stops();
                if let Some(f) = self.gf.as_mut() {
                    f.restart();
                }
                (self.off_run, self.off_map) = (0, false);
                (self.ray_refusals, self.ray_off, self.ray_first_at) = (0, false, None);
            }
            self.looks.clear();
        }
        let doubted = self.held_while_down || self.held_pending;
        if held && !self.held {
            self.held_since = t;
        }
        if held && self.held && doubted && t - self.held_since >= held_believed_s() {
            self.held_while_down = false;
            self.held_pending = false;
            self.fall_near = false;
            self.sit_near = false;
            notes.push(Note::PickedUp);
            self.distrust(notes);
        } else if held && !self.held && !self.booting && (self.after_fall || down) && !self.hard_lost && picked_up_while_down_doubted() {
            if self.down_pulses.last().is_some_and(|&last| t - last > down_pulse_gap_s()) {
                self.down_pulses.clear();
            }
            self.down_pulses.push(t);
            if down_pulses() > 0 && self.down_pulses.len() >= down_pulses() {
                // A burst: a hand carries it, believed as one.
                self.down_pulses.clear();
                self.held_while_down = false;
                self.fall_near = false;
                self.sit_near = false;
                notes.push(Note::PickedUp);
                self.distrust(notes);
            } else {
                self.held_while_down = true;
                notes.push(Note::PickedUpWhileDown);
            }
        } else if held && !self.held && !self.booting && held_believed_s() > 0.0 {
            self.held_pending = true;
            notes.push(Note::PickedUpDoubted);
            // A doubted pick-up is at least a sit: the pose is suspect until a
            // window confirms it (cheap when it was not moved), searched near.
            if std::env::var("MAPLOC_DOUBT_AS_SIT").is_ok_and(|v| v == "1") && !self.lost && self.mapped() {
                self.arm_suspicion();
                if self.cfg.sit_near {
                    self.fall_near = true;
                    self.sit_near = true;
                }
                notes.push(Note::SuspectAfterSit);
            }
        } else if held && !self.held && !self.booting {
            self.fall_near = false;
            self.sit_near = false;
            notes.push(Note::PickedUp);
            self.distrust(notes);
        }
        if !held {
            self.held_pending = false;
        }
        self.held = held;
    }

    pub fn slam(&self) -> &Slam {
        &self.slam
    }
    pub fn slam_mut(&mut self) -> &mut Slam {
        &mut self.slam
    }
    /// The raw odometry of the last sample observed, for the benches.
    pub fn last_odom(&self) -> Option<Pose2> {
        self.odom_window.last().map(|&(_, x, y, yaw)| (x, y, yaw))
    }
    pub fn windows(&self) -> u32 {
        self.windows
    }
    pub fn still(&self) -> bool {
        self.was_still
    }
    /// False while lost (kidnapped, or a resumed session the scans refute).
    pub fn tracking(&self) -> bool {
        !self.lost
    }
    /// Whether a job drives the body: no rest while one does (see
    /// [`RestConfig`]). The host sets it every tick it knows.
    /// The host is about to sit the robot itself (a skill it asked
    /// robotd for — `sit_toggle` — while a job it suspended waits): a sit
    /// that begins by host time `until` is the host's, not a carry's, and
    /// the pose is kept through it — no suspicion armed, the windows still
    /// never inked from sitting height. A hand on the robot meanwhile is
    /// still a carry (see [`Mapper::set_held`]), and a fall still a fall.
    /// The user's, 2026-12-04: a job suspended to sit and stand again goes
    /// on from where it was, never losing its position.
    pub fn expect_sit(&mut self, until: f32) {
        self.sit_expected_until = self.sit_expected_until.max(until);
    }

    pub fn set_engaged(&mut self, on: bool) {
        self.engaged = on;
    }
    /// Does anything ask an untrusted pose to be searched for: a job, or
    /// (`MAPLOC_UNTRUSTED_WALK_SEARCH`) the body walked by someone else.
    fn asking(&self) -> bool {
        self.engaged || self.walk_asks
    }
    /// Resting since (the mapper's clock), while a rest is under way.
    pub fn rest_since(&self) -> Option<f32> {
        self.rest.map(|r| r.since)
    }
    pub fn resting(&self) -> bool {
        self.rest.is_some()
    }
    /// The duck may have been moved anywhere while it rested — a watch the
    /// map contradicted, a push past what odometry explains, a sit or a
    /// fall: the pose is not to be used until a search confirms one, and it
    /// searches only while a job asks for it (see [`Mapper::distrust`]).
    pub fn untrusted(&self) -> bool {
        self.untrusted
    }
    /// Lost, and what the duck has seen stand after stand is nowhere on the
    /// map: it was set down, or woke, where the map has nothing — another
    /// room, or a part of this one never mapped. Said by the grid filter's
    /// count (`GridFilterConfig::off_stands`); false again once a pose is
    /// found or a hand carries the duck on. The search itself goes on:
    /// what to do about it is the host's to decide.
    pub fn off_map(&self) -> bool {
        self.off_map || self.ray_off
    }
    /// Is the pose being searched for right now? Lost, and not merely
    /// untrusted with nothing asking (the host sweeps the head for it).
    pub fn searching(&self) -> bool {
        self.lost && (!self.untrusted || self.asking())
    }
    /// The last watch a rest made (see [`RestConfig`]).
    pub fn last_watch(&self) -> Option<RestWatch> {
        self.last_watch
    }
    /// Would a depth frame at `t_s` be used? Not while resting, but for a
    /// watch's window: the host may spare itself the reprojection.
    pub fn wants_frames(&self, t_s: f32) -> bool {
        !(self.untrusted && !self.asking()) && self.rest.is_none_or(|r| r.watching || t_s >= r.next_watch)
    }
    /// A rest's watch is due or filling: the host sweeps the head for it.
    pub fn watch_due(&self, t_s: f32) -> bool {
        self.rest.is_some_and(|r| r.watching || t_s >= r.next_watch)
    }
    /// How sure the tracked pose is — map-frame covariance over (x, y, yaw) —
    /// or `None` while lost, when there is no pose to be sure of.
    pub fn pose_covariance(&self) -> Option<crate::uncertainty::Cov3> {
        (!self.lost).then_some(self.cov)
    }
    /// Frames sitting in the open still window.
    pub fn window_frames(&self) -> usize {
        self.acc.len()
    }
    /// Is `pose` the only place this composite fits? The brute-force
    /// search is run on the composite; `own` is the residual of the basin
    /// at `pose`, the rival that of the best basin elsewhere (further than
    /// 0.40 m or 35°), and the answer is own ≤ `uniqueness_ratio` · rival —
    /// the test the search applies to itself, with the same metric on both
    /// sides. `None` when the composite cannot be judged (too few observed
    /// beams, no search result, no basin at `pose`).
    ///
    /// Gates every confirmation at boot as well as the particle filter's
    /// lock. Twelve wake-ups on the twin (2026-09-14) confirmed six poses
    /// in nine that were wrong — the flat's mirror image after a minute of
    /// turning, or the saved pose itself six seconds after being switched
    /// on across the flat — because a candidate needs only a second window
    /// to *agree* with it, and in a house of repeated rectangles an alias
    /// agrees with itself as readily as the truth does.
    /// The one basin of this window near a refuted shadow seed
    /// (`MAPLOC_SEED_NEAR_M`, 1.0 m by default, 0 off; within 0.6 rad),
    /// at an accepted residual; none when two or more distinct basins
    /// are near — the window cannot tell which the shadow meant.
    /// This window and the island's last few, each moved into this
    /// window's body frame by the odometry between them: one wider scan.
    /// A single 45° wedge from a stop is too little to tell a room's
    /// look-alike corners apart; Pollen's maploc searches the last few
    /// stops of its island as one scan. `MAPLOC_ISLAND_WINDOWS`: how many
    /// earlier windows (0, the default: this window alone). The window is
    /// then kept for the next search. `None` when there is nothing to add.
    fn island_scan(&mut self, now: Pose2, composite: &Scan) -> Option<Scan> {
        let keep = island_windows();
        if keep == 0 {
            return None;
        }
        // `MAPLOC_ISLAND_SPOT_M`: only windows taken within this much of
        // here by odometry (0: every one) — the stands of one panorama, so
        // the wide scan is not smeared by the drift of a walk between them.
        let spot = island_spot_m();
        if spot > 0.0 {
            self.island.retain(|(then, _)| (then.0 - now.0).hypot(then.1 - now.1) <= spot);
        }
        let mut wide = composite.clone();
        for (then, scan) in &self.island {
            let rel = between(now, *then);
            let (c, sn) = (rel.2.cos(), rel.2.sin());
            let tf = |(x, y): (f32, f32)| (rel.0 + c * x - sn * y, rel.1 + sn * x + c * y);
            wide.beams.extend(scan.beams.iter().map(|&(o, e)| (tf(o), tf(e))));
        }
        let had = !self.island.is_empty();
        self.island.push_back((now, composite.clone()));
        while self.island.len() > keep {
            self.island.pop_front();
        }
        had.then_some(wide)
    }

    /// The search's config for a pose carried by odometry to `now`: past the
    /// boot the gyro's heading holds through a carry, a sit or a fall, so
    /// only headings within `MAPLOC_CARRY_YAW_DEG` of `now`'s are searched
    /// (0: the whole circle).
    fn search_cfg(&self, now: Pose2) -> RelocalizeConfig {
        let mut c = self.cfg.relocalize.clone();
        let tol = carry_yaw_deg();
        if tol > 0.0 && (!self.booting || self.carried_heading) {
            c.yaw_window = Some((now.2, tol.to_radians()));
        }
        c
    }

    fn seed_near(&self, grid: &mut OccupancyGrid, composite: &Scan, seed: Pose2) -> Option<Pose2> {
        let radius = std::env::var("MAPLOC_SEED_NEAR_M").ok().and_then(|v| v.parse::<f32>().ok()).unwrap_or(1.0);
        if radius <= 0.0 {
            return None;
        }
        let probe = composite.decimated(self.cfg.relocalize_max_beams);
        let r = relocalize_against_grid(grid, &probe, &self.cfg.relocalize)?;
        if r.n_beams_used < self.cfg.relocalize.min_beams_used {
            return None;
        }
        let near: Vec<Pose2> = r
            .basins
            .iter()
            .filter(|(p, e)| {
                *e <= self.cfg.relocalize.max_mean_residual_m
                    && (p.0 - seed.0).hypot(p.1 - seed.1) <= radius
                    && wrap_pi(p.2 - seed.2).abs() <= 0.6
            })
            .map(|(p, _)| *p)
            .collect();
        let first = *near.first()?;
        let distinct = near.iter().any(|p| (p.0 - first.0).hypot(p.1 - first.1) > 0.25 || wrap_pi(p.2 - first.2).abs() > 0.3);
        if std::env::var_os("RELOC_DEBUG").is_some() {
            eprintln!("    seed near ({:.2},{:.2}): {} basins near, distinct {distinct}", seed.0, seed.1, near.len());
        }
        (!distinct).then_some(first)
    }

    fn unique_at(&self, grid: &mut OccupancyGrid, composite: &Scan, pose: Pose2) -> Option<bool> {
        let wd = self.cfg.watchdog;
        let judged = self
            .judge_untrusted(grid, composite, pose, wd.clamp_m, wd.wall_threshold_fp, wd.observed_fp)
            .n_observed
            >= wd.min_observed_beams;
        if !judged {
            return None;
        }
        let probe = composite.decimated(self.cfg.relocalize_max_beams);
        let r = relocalize_against_grid(grid, &probe, &self.cfg.relocalize)?;
        let near = |bp: &Pose2| {
            (bp.0 - pose.0).hypot(bp.1 - pose.1) <= 0.40 && wrap_pi(bp.2 - pose.2).abs() <= 0.60
        };
        let own = r
            .basins
            .iter()
            .filter(|(bp, _)| near(bp))
            .map(|(_, res)| *res)
            .fold(f32::INFINITY, f32::min);
        if !own.is_finite() {
            return None;
        }
        let rival = r
            .basins
            .iter()
            .filter(|(bp, _)| !near(bp))
            .map(|(_, res)| *res)
            .fold(f32::INFINITY, f32::min);
        Some(own <= self.cfg.relocalize.uniqueness_ratio * rival)
    }

    /// The pose and composite of the last closed window (see field doc).
    pub fn last_window(&self) -> Option<&(Pose2, Scan)> {
        self.last_window.as_ref()
    }

    /// One control-loop tick. `t_s` is seconds on any monotonic timebase —
    /// the host's uptime, a recording's timestamps — as long as one mapper
    /// sees only one. Notes are appended, not replaced.
    pub fn observe(&mut self, t_s: f32, sample: MapperSample, notes: &mut Vec<Note>) {
        // Untrusted, and walked with no job: someone else drives the duck,
        // and what it sees on the way is the search's (a pad-driven duck
        // carried in Pollen's real sessions was never searched for).
        if self.untrusted && !self.engaged && sample.moving && untrusted_walk_search() {
            self.walk_asks = true;
        }
        // Seated or down, the duck may be carried with no hand reported:
        // the looks before cannot be carried past it by odometry.
        if sample.sitting || sample.fallen {
            self.looks.clear();
        }
        // `MAPLOC_PROBE_FILE=<file>` (lines: `t id x y x y ...`, points in the
        // body frame): while lost, each scan is searched for in the map as
        // its time comes, at the carried heading, and the answer printed —
        // a bench for the search itself on scans made elsewhere.
        if self.lost && std::env::var("MAPLOC_PROBE_FILE").is_ok() {
            self.run_probes(t_s);
        }
        if self.lost
            && let Some(mut shadow) = self.shadow.take()
        {
            let mut ignored = Vec::new();
            shadow.fresh.observe(t_s, sample, &mut ignored);
            let starts = *shadow.starts.get_or_insert((shadow.fresh.slam().tracked(), self.slam.tracked()));
            // `MAPLOC_SHADOW_GYRO_DEG=<half width>`: after a carry the gyro
            // has kept the heading, so the fit's turn is known — the lost
            // mapper's heading against the shadow's at its start.
            let gyro = std::env::var("MAPLOC_SHADOW_GYRO_DEG").ok().and_then(|v| v.parse::<f32>().ok()).filter(|d| *d > 0.0 && self.carried_heading);
            let yaw_window = gyro.map(|d| (wrap_pi(starts.1.2 - starts.0.2), d.to_radians()));
            if let Some(found) = shadow.ask(t_s, yaw_window, notes) {
                // Where the duck stands on the saved map now: the fit
                // carries the shadow's frame onto it, and odometry since the
                // shadow began carries its start to here. Not the shadow's
                // own pose at the end of its walk: a map drawn down a
                // corridor stretches along it, and the apartment's duck,
                // seeded where its stretched map put it, 0.35 m off along
                // the corridor, was confirmed 0.50 m off by windows that
                // cannot see along it (x17, 2026-09-30).
                let (fresh0, main0) = starts;
                let pose = compose(found, compose(fresh0, between(main0, self.slam.tracked())));
                self.soft_seed = Some((pose, self.slam.tracked()));
                self.seed_agreed = 0;
                self.seed_from_map = true;
                self.shadow_fence = Some((pose, self.slam.tracked()));
                notes.push(Note::ShadowSeed { pose });
                // `MAPLOC_SHADOW_TRUST` (on; `0` turns it off): the shadow's
                // fit is itself several stops agreeing, apart along a walk —
                // believed as it stands (unless the window's rays cross the
                // map's walls there), not re-judged by windows that, with the
                // duck walked into a room the saved map lacks, cannot judge
                // it at all (casa_comune wakes on a 35 % map, 2026-12-09:
                // seeds right and unjudgeable until the search gave up).
                if std::env::var("MAPLOC_SHADOW_TRUST").map_or(true, |v| v != "0")
                    && let Some((_, composite)) = self.last_window.clone()
                    && let Some(mut grid) = self.slam.render()
                    && !self.ray_refused(&mut grid, &composite, pose, t_s, notes)
                {
                    self.soft_seed = None;
                    self.seed_from_map = false;
                    self.resume_at(&mut grid, pose, &composite, t_s);
                    notes.push(Note::Relocalized { pose, mean_residual_m: 0.0 });
                }
            }
            if self.lost {
                self.shadow = Some(shadow);
            }
        }
        if let Some(prev) = self.cov_odom
            && !self.lost
        {
            self.cov = crate::uncertainty::predict(&self.cov, self.slam.tracked(), between(prev, sample.odom), &self.cfg.uncertainty);
        }
        self.cov_odom = Some(sample.odom);
        self.slam.observe_odom(sample.odom);
        self.correct_while_walking(t_s, notes);
        self.odom_window
            .push((t_s, sample.odom.0, sample.odom.1, sample.odom.2));
        let horizon = self.cfg.still.window_s;
        self.odom_window.retain(|&(at, ..)| t_s - at <= horizon);

        // Held, the head looks from a hand: no still window, believed or not.
        let still = !sample.moving
            && !sample.sitting
            && !self.held
            && !sample.fallen
            && self.odom_window.first().is_some_and(|&(_, fx, fy, fyaw)| {
                let dx = sample.odom.0 - fx;
                let dy = sample.odom.1 - fy;
                let dyaw = wrap_pi(sample.odom.2 - fyaw);
                (dx * dx + dy * dy).sqrt() < self.cfg.still.max_dxy_m
                    && dyaw.abs() < self.cfg.still.max_dyaw_rad
            });

        // A window flushes when the stand ends — or after
        // `window_flush_after_s` while it continues, so the map builds
        // while you watch instead of waiting for the next step. The window
        // closes here whatever comes of it: leaving it armed after a
        // fruitless finish would flush every subsequent frame alone.
        let stand_ended = self.was_still && !still;
        // A watch's window lasts a whole head sweep (see `RestConfig`).
        let flush_s = if self.rest.is_some() { self.cfg.rest.watch_window_s } else { self.cfg.window_flush_after_s };
        let ripe = self.window_opened.is_some_and(|t0| t_s - t0 >= flush_s);
        if (stand_ended || ripe) && !self.acc.is_empty() {
            self.window_opened = None;
            if let Some((pose, composite)) = self.acc.finish() {
                self.absorb_window(pose, &composite, t_s, notes);
            }
        }
        if stand_ended {
            self.window_opened = None;
        }
        if (stand_ended || self.stop.as_ref().is_some_and(|b| b.frames >= STOP_MAX_FRAMES))
            && let Some(b) = self.stop.take()
            && self.lost
        {
            self.stop_search(b, t_s, notes);
        }
        if still && !self.was_still {
            // A stand begins: freeze the map the watchdog will judge this
            // stand's windows against.
            self.stand_grid = self.slam.render();
            self.stand_moved = (0.0, 0.0);
        }
        self.was_still = still;
        self.still_since = if still { Some(self.still_since.unwrap_or(t_s)) } else { None };
        self.doubt_spent &= still;
        self.windows_tried &= still;

        // A sit or a fall invalidates the pose: the robot cannot feel a
        // carry, and a fall can drag and spin it. Arm the lost machinery
        // with "I was not moved" as the seed — cheap to confirm when
        // true, refused when false. AFTER the window flush above, on
        // purpose: the window that closes at the sit describes the world
        // BEFORE the carry, and letting it count as the seed's first
        // agreement handed a real kidnap half its confirmation for free
        // (measured — field test five's second carry).
        if sample.fallen || sample.sitting {
            // A fall or a sit may carry the duck: what was refused where it
            // stood says nothing of where it will stand, nor does the walk's
            // fit say where it is.
            (self.ray_refusals, self.ray_off, self.ray_first_at) = (0, false, None);
            self.shadow_fence = None;
        }
        if sample.fallen {
            self.after_fall = true;
            self.fall_near = true;
        } else if self.fall_near && self.after_fall && sample.sitting && !(self.held && self.held_while_down) {
            self.fall_near = false;
            self.sit_near = false;
            notes.push(Note::SatAfterFall);
        }
        // Not before the map has anything on it: a duck switched on seated on
        // a fresh map has nowhere to be carried from, and a suspicion no
        // window can judge (there is no map) never lifts. Pollen's real
        // sessions start seated, and on them not one window inked.
        if sample.sitting && !sample.fallen && !self.held {
            if !self.sit_commanded && t_s <= self.sit_expected_until && !self.lost {
                self.sit_commanded = true;
                notes.push(Note::CommandedSit);
            }
        } else if !sample.sitting {
            self.sit_commanded = false;
        }
        let commanded = self.sit_commanded && sample.sitting && !sample.fallen && !self.held;
        if (sample.sitting || sample.fallen) && !commanded && !self.lost && self.mapped() {
            self.arm_suspicion();
            // A sit with no hand on the duck: Pollen's duck on its own sits
            // to nap and walks on, and a whole-map search through a
            // symmetric room put it 7 m off (the twin, pollen_vslam,
            // 2026-11-14). A carry with no pick-up seen still widens, once
            // the windows refute the carried pose.
            if sample.sitting && !sample.fallen && !self.held && self.cfg.sit_near {
                self.fall_near = true;
                self.sit_near = true;
            }
            notes.push(if sample.fallen {
                Note::SuspectAfterFall
            } else {
                Note::SuspectAfterSit
            });
        }
        self.rest_step(t_s, still, sample, notes);

        // While lost the tracked pose is a guess; freezing submaps or
        // running closures on it would launder the guess into the graph.
        if !self.lost {
            let loops_before = self.slam.n_loops();
            let before = self.slam.tracked();
            if !self.frozen() {
                self.slam.tick(t_s);
            }
            if self.slam.n_loops() > loops_before {
                let after = self.slam.tracked();
                notes.push(Note::LoopClosed {
                    n_loops: self.slam.n_loops(),
                    dx: after.0 - before.0,
                    dy: after.1 - before.1,
                    dyaw: wrap_pi(after.2 - before.2),
                });
                // The closure moved every anchor; a snapshot in the old
                // frame would mis-judge the stand's remaining windows by
                // exactly the correction — and the frames already pushed
                // carry PRE-correction poses: a composite mixing both
                // frames would ink smeared and displaced. Drop them; the
                // stand refills the window in a couple of seconds.
                if self.was_still {
                    self.stand_grid = self.slam.render();
                }
                if !self.acc.is_empty() {
                    self.acc = WindowAccumulator::new(self.cfg.accumulator);
                    self.window_opened = None;
                }
            }
        }
    }

    /// One reprojected depth frame, already in the body frame. Returns
    /// true when the frame was kept (accumulated or inked).
    pub fn frame(&mut self, t_s: f32, scan: Scan) -> bool {
        // Untrusted and nothing asking: no search runs (see `distrust`).
        if self.untrusted && !self.asking() {
            return false;
        }
        if self.lost
            && let Some(shadow) = self.shadow.as_mut()
        {
            shadow.fresh.frame(t_s, scan.clone());
        }
        if self.lost && (stop_views() || self.grid_filter()) {
            let here = self.slam.tracked();
            if self.was_still {
                if let Some(b) = self.walk.take() {
                    self.filter_walk(b);
                }
                self.stop.get_or_insert_with(|| StopBuilder::new(here)).add(here, &scan);
            } else if self.grid_filter() {
                // What the duck sees while it walks, a second at a time.
                let b = self.walk.get_or_insert_with(|| StopBuilder::new(here));
                b.add(here, &scan);
                if b.frames >= WALK_FRAMES
                    && let Some(b) = self.walk.take()
                {
                    self.filter_walk(b);
                }
            }
        }
        // Resting: nothing but a watch's window (see `RestConfig`).
        if let Some(rest) = self.rest.as_mut()
            && !rest.watching
        {
            if t_s < rest.next_watch || !self.was_still {
                return false;
            }
            rest.watching = true;
            self.acc = WindowAccumulator::new(self.cfg.accumulator);
            self.window_opened = None;
        }
        if self.cfg.continuous && !self.lost && self.rest.is_none() {
            if self.cfg.continuous_correct_s > 0.0 {
                self.roll.push(self.slam.tracked(), scan.clone());
            }
            if !self.frozen() {
                self.slam.integrate(self.slam.tracked(), &scan);
            }
            return true;
        }
        // Continuous mode falls through here while LOST: recovery is the
        // still-window machinery in both modes, or a continuous mapper
        // that sat once would sweep its head forever with no path back.
        if !self.was_still {
            return false;
        }
        if self.acc.is_empty() {
            self.window_opened = Some(t_s);
        }
        self.acc.push(self.slam.tracked(), scan);
        true
    }

    fn clear_stops(&mut self) {
        self.stop = None;
        self.walk = None;
        self.stops.clear();
        self.stop_cands.clear();
    }

    /// A finished stop while lost, `MAPLOC_STOP_VIEWS=1`: its view (see
    /// `StopView`) joined to the last stops' by odometry is searched for in
    /// the map at the gyro's heading. An answer that fits, sees enough of
    /// the circle and has no close rival is a candidate; two candidates
    /// from stops apart that odometry carries onto each other are believed.
    /// Measured on the salon's 36 real kidnaps with Pollen's own stop
    /// scans through this search (2026-11-19): 16 right, 3 wrong, against
    /// 3 right from one-second windows.
    fn stop_search(&mut self, b: StopBuilder, t_s: f32, notes: &mut Vec<Note>) {
        let Some(view) = b.finish() else { return };
        let at = view.pose;
        let single = view.pts.clone();
        let mut pts: Vec<(f32, f32)> = view.pts.clone();
        for old in self.stops.iter().rev().take(stop_composite().saturating_sub(1)) {
            let rel = between(at, old.pose);
            let (c, sn) = (rel.2.cos(), rel.2.sin());
            pts.extend(old.pts.iter().map(|&(x, y)| (rel.0 + c * x - sn * y, rel.1 + sn * x + c * y)));
        }
        self.stops.push_back(view);
        while self.stops.len() > stop_composite().max(1) {
            self.stops.pop_front();
        }
        if self.grid_filter() {
            self.filter_stop(at, &single, &pts, t_s, notes);
            return;
        }
        if !(self.carried_heading && carry_yaw_deg() > 0.0) || self.pending_reloc.is_some() {
            return;
        }
        let span = span_deg(&pts);
        let scan = Scan { beams: pts.iter().map(|&e| ((0.0, 0.0), e)).collect() };
        let dbg = std::env::var("MAPLOC_STOP_DEBUG").is_ok();
        if pts.len() < STOP_MIN_POINTS || span < stop_min_span_deg() {
            if dbg {
                eprintln!("    stop t {t_s:.1}: {} points, span {span:.0}° — too little", pts.len());
            }
            return;
        }
        if let Ok(path) = std::env::var("MAPLOC_STOP_DUMP") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let _ = writeln!(f, "{t_s:.2} {}", pts.iter().map(|p| format!("{:.3} {:.3}", p.0, p.1)).collect::<Vec<_>>().join(" "));
            }
        }
        let Some(mut grid) = self.slam.render() else { return };
        let mut cfg = self.search_cfg(at);
        cfg.min_beams_used = cfg.min_beams_used.min(scan.n_valid() as u32 / 2).max(8);
        let Some(r) = relocalize_against_grid(&mut grid, &scan, &cfg) else { return };
        let Some(&(best, resid)) = r.basins.first() else { return };
        let rival = r.basins.get(1).map(|b| b.1);
        let ok = resid <= stop_max_resid_m() && rival.is_none_or(|e| e - resid >= stop_margin_m());
        if dbg {
            eprintln!(
                "    stop t {t_s:.1}: {} points, span {span:.0}°, best ({:.2},{:.2},{:.0}°) resid {resid:.3} rival {:?} — {}",
                pts.len(), best.0, best.1, best.2.to_degrees(), rival, if ok { "candidate" } else { "refused" }
            );
        }
        if !ok {
            return;
        }
        let agrees = self.stop_cands.iter().any(|&(place, then)| {
            let carried = compose(place, between(then, at));
            (carried.0 - best.0).hypot(carried.1 - best.1) <= envf32("MAPLOC_STOP_AGREE_M", STOP_AGREE_M)
                && wrap_pi(carried.2 - best.2).abs() <= STOP_AGREE_RAD
                && (then.0 - at.0).hypot(then.1 - at.1) >= stop_apart_m()
        });
        self.stop_cands.push_back((best, at));
        while self.stop_cands.len() > STOP_KEEP_CANDIDATES {
            self.stop_cands.pop_front();
        }
        if agrees {
            // Where the duck is now: the stop's place, carried by the
            // odometry since the stop began.
            let pose = compose(best, between(at, self.slam.tracked()));
            if self.ray_refused(&mut grid, &scan, pose, t_s, notes) || self.fenced(pose, notes) {
                return;
            }
            self.resume_at(&mut grid, pose, &scan, t_s);
            notes.push(Note::Relocalized { pose, mean_residual_m: resid });
        }
    }

    /// The filter on the map as it stands, built at the first view while lost.
    fn filter_ready(&mut self, grid: &mut OccupancyGrid) -> bool {
        // The heading: the pose's own, carried by the gyro since the mapper
        // last tracked — across a carry, a sit or a fall alike. Not on a
        // saved map nothing was tracked on yet, where nothing carried it.
        // With no heading (`MAPLOC_GRID_FILTER_COLD=1`): the filter over
        // the whole circle, at a boot on a saved map.
        let circle = !self.heading_live && filter_cold() && self.booting;
        if !(self.heading_live || circle) || !self.mapped() || self.pending_reloc.is_some() {
            return false;
        }
        if self.gf.as_ref().is_none_or(|f| !f.fits(grid)) {
            if !self.is_shadow {
                erase_for_the_lab(grid);
            }
            self.gf = if circle { crate::gridfilter::GridFilter::new_circle(grid, filter_cfg()) } else { crate::gridfilter::GridFilter::new(grid, filter_cfg()) };
        }
        self.gf.is_some()
    }

    /// A walking second for the filter: the cells two of its frames agree on.
    fn filter_walk(&mut self, b: StopBuilder) {
        if b.frames < WALK_FRAMES / 2 || filter_cfg().walk_scale <= 0.0 {
            return;
        }
        let at = b.pose;
        let pts = b.points(WALK_MIN_HITS, 0.0);
        if pts.len() < WALK_MIN_POINTS {
            return;
        }
        let Some(mut grid) = self.slam.render() else { return };
        if self.filter_ready(&mut grid)
            && let Some(f) = self.gf.as_mut()
        {
            let began = std::time::Instant::now();
            f.observe(at, &pts, true);
            if filter_debug() {
                eprintln!("    filter walk: {} points, {} ms", pts.len(), began.elapsed().as_millis());
            }
        }
    }

    /// A finished stand for the filter: the stand's
    /// own view updates the belief; if the belief has gathered and the view
    /// joined to the last stands' fits at its peak, the duck is there.
    fn filter_stop(&mut self, at: Pose2, single: &[(f32, f32)], composite: &[(f32, f32)], t_s: f32, notes: &mut Vec<Note>) {
        let Some(mut grid) = self.slam.render() else { return };
        if !self.filter_ready(&mut grid) {
            return;
        }
        let Some(f) = self.gf.as_mut() else { return };
        let dbg = filter_debug();
        let seen = single.len() >= FILTER_MIN_POINTS;
        let began = std::time::Instant::now();
        f.observe(at, if seen { single } else { &[] }, false);
        if dbg {
            let p = f.peak(at.2);
            eprintln!(
                "    filter{} t {t_s:.1}: stand {} ({} points, joined {}), peak ({:.2},{:.2},{:.0}°) mass {:.2}, {} ms",
                if self.is_shadow { " (the shadow's)" } else { "" }, f.stands(), single.len(), composite.len(), p.pose.0, p.pose.1, p.pose.2.to_degrees(), p.mass, began.elapsed().as_millis()
            );
        }
        if !seen || composite.len() < STOP_MIN_POINTS {
            return;
        }
        if dbg && !self.is_shadow {
            eprintln!("    filter t {t_s:.1}: features {}", f.features(at, composite));
        }
        // Does the map hold this view anywhere at all?
        let off = *f.cfg();
        if off.off_stands > 0
            && let Some(g) = f.fit_anywhere(composite, at.2)
        {
            self.off_run = if g > off.off_fit_m { self.off_run + 1 } else { 0 };
            if dbg {
                eprintln!("    filter t {t_s:.1}: the joined view fits {g:.3} at best anywhere, {} stands in a row past {:.2}", self.off_run, off.off_fit_m);
            }
        }
        // Or "none of these" holds the belief.
        let by_run = off.off_stands > 0 && self.off_run >= off.off_stands;
        let by_none = off.none && f.stands() > off.min_stands && f.none() >= off.none_mass;
        if dbg && off.none {
            eprintln!("    filter t {t_s:.1}: none of these {:.3}", f.none());
        }
        if (by_run || by_none) && !self.off_map {
            self.off_map = true;
            notes.push(Note::OffMap { stands: f.stands(), best_fit_m: f.fit_anywhere(composite, at.2).unwrap_or(f32::NAN) });
        } else if !by_run && !by_none && (self.off_run == 0 || off.off_stands == 0) {
            self.off_map = false;
        }
        let Some((place, peak, resid)) = f.verdict(at, composite) else {
            if dbg {
                let p = f.peak(at.2);
                eprintln!("    filter t {t_s:.1}: no verdict, the joined view ({:.0}°) fits {:?} at the peak", span_deg(composite), f.fit(composite, p.pose, at.2).map(|r| r.0));
            }
            f.remember(at, composite);
            return;
        };
        if dbg {
            eprintln!("    filter t {t_s:.1}: verdict ({:.2},{:.2},{:.0}°) mass {:.2} fit {resid:.3}, view {:.0}°", place.0, place.1, place.2.to_degrees(), peak.mass, span_deg(composite));
        }
        // Where the duck is now: the stand's place, carried by the odometry
        // since the stand began.
        let pose = compose(place, between(at, self.slam.tracked()));
        let scan = Scan { beams: composite.iter().map(|&e| ((0.0, 0.0), e)).collect() };
        if self.ray_refused(&mut grid, &scan, pose, t_s, notes) || self.fenced(pose, notes) {
            return;
        }
        self.resume_at(&mut grid, pose, &scan, t_s);
        notes.push(Note::Relocalized { pose, mean_residual_m: resid });
    }

    fn run_probes(&mut self, t_s: f32) {
        /// When to ask, its name, the scan, and whether it was asked.
        type Probe = (f32, String, Scan, bool);
        thread_local! {
            static PROBES: std::cell::RefCell<Option<Vec<Probe>>> = const { std::cell::RefCell::new(None) };
        }
        PROBES.with(|p| {
            let mut p = p.borrow_mut();
            let probes = p.get_or_insert_with(|| {
                let text = std::env::var("MAPLOC_PROBE_FILE").ok().and_then(|f| std::fs::read_to_string(f).ok()).unwrap_or_default();
                text.lines()
                    .filter_map(|l| {
                        let mut it = l.split_whitespace();
                        let t: f32 = it.next()?.parse().ok()?;
                        let id = it.next()?.to_string();
                        let v: Vec<f32> = it.filter_map(|x| x.parse().ok()).collect();
                        let beams = v.chunks_exact(2).map(|c| ((0.0, 0.0), (c[0], c[1]))).collect();
                        Some((t, id, Scan { beams }, false))
                    })
                    .collect()
            });
            for (t, id, scan, done) in probes.iter_mut() {
                if *done || *t > t_s || *t < t_s - 1.0 {
                    continue;
                }
                *done = true;
                let Some(mut grid) = self.slam.render() else { continue };
                let now = self.slam.tracked();
                let mut cfg = self.search_cfg(now);
                if let Some(m) = std::env::var("MAPLOC_PROBE_MAX_RESID").ok().and_then(|v| v.parse().ok()) {
                    cfg.max_mean_residual_m = m;
                }
                cfg.min_beams_used = cfg.min_beams_used.min(scan.n_valid() as u32 / 2).max(8);
                match relocalize_against_grid(&mut grid, scan, &cfg) {
                    Some(r) => {
                        let basins: Vec<String> = r.basins.iter().map(|(b, e)| format!("{:.3},{:.3},{:.4},{:.4}", b.0, b.1, b.2, e)).collect();
                        eprintln!("PROBE {t:.2} {id} now {:.3},{:.3},{:.4} n {} used {} basins {}", now.0, now.1, now.2, scan.n_valid(), r.n_beams_used, basins.join(";"));
                    }
                    None => eprintln!("PROBE {t:.2} {id} now {:.3},{:.3},{:.4} n {} used 0 basins", now.0, now.1, now.2, scan.n_valid()),
                }
            }
        });
    }

    fn absorb_window(&mut self, pose: Pose2, composite: &Scan, t_s: f32, notes: &mut Vec<Note>) {
        // `MAPLOC_DUMP_WINDOWS=<file>`: every window as one JSON line (time,
        // pose, lost flags, beams as origin+endpoint in the body frame), for
        // offline prototypes.
        if let Ok(path) = std::env::var("MAPLOC_DUMP_WINDOWS") {
            use std::io::Write;
            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                let beams: Vec<String> = composite.beams.iter().map(|&((ox, oy), (ex, ey))| format!("[{ox:.3},{oy:.3},{ex:.3},{ey:.3}]")).collect();
                let _ = writeln!(
                    f,
                    "{{\"t\":{t_s:.3},\"pose\":[{:.4},{:.4},{:.5}],\"lost\":{},\"untrusted\":{},\"rest\":{},\"beams\":[{}]}}",
                    pose.0, pose.1, pose.2, self.lost, self.untrusted, self.rest.is_some(), beams.join(",")
                );
            }
        }
        if self.rest.is_some() {
            self.watch(pose, composite, t_s, notes);
            return;
        }
        self.last_window = Some((pose, composite.clone()));
        let beams = composite.n_valid();
        if beams < self.cfg.min_window_beams {
            notes.push(Note::WindowDiscarded { beams });
            return;
        }

        if self.lost {
            if self.untrusted && !self.asking() {
                return;
            }
            // The offline bench (`MAPLOC_LAB_FROM`): lost stays lost. And
            // where the filter runs the older searches stand aside (see
            // `grid_filter_only`): every wrong place measured with both on
            // came from them, on the real sessions and on the twin.
            let only = grid_filter_only();
            let filter_alone = self.grid_filter()
                && match only.as_str() {
                    "1" => true,
                    "carry" => self.carried_heading,
                    "heading" => self.heading_live,
                    "auto" => self.heading_live && (self.carried_heading || self.after_fall),
                    _ => false,
                }
                // Not for ever: every verdict measured came within 15 stands
                // (twin, 114 of them). Past that the heading it trusts may be
                // wrong (a turn the gyro missed), and the older searches,
                // which need none, come back beside it.
                && self.gf.as_ref().is_none_or(|f| f.stands() < FILTER_ALONE_STANDS);
            if lab_from().is_some_and(|f| t_s >= f) || filter_alone {
                return;
            }
            let Some(mut grid) = self.slam.render() else {
                return;
            };
            let now = self.slam.tracked();

            // The soft seed first: "I was not moved" outranks any search
            // candidate while it stands unrefuted. It must agree with TWO
            // windows before tracking resumes on it: a single static wedge
            // falsely confirmed a real kidnap in the field (residual 0.010
            // at the old pose — the new spot's wall matched the old spot's
            // wall), and the head sweep only decorrelates the second
            // window from the first if we wait for it.
            if let Some((cand, then)) = self.soft_seed.take() {
                let near_shadow = std::mem::take(&mut self.seed_near_shadow);
                let judged = self.check_candidate(&mut grid, composite, cand, then, now);
                if std::env::var_os("RELOC_DEBUG").is_some() {
                    let v = match &judged.1 {
                        Verdict::Confirmed(_, r) => format!("confirmed {r:.3}"),
                        Verdict::Refuted => "refuted".into(),
                        Verdict::Ambiguous => "ambiguous".into(),
                        Verdict::Unjudgeable => "unjudgeable".into(),
                    };
                    eprintln!("    seed ({:.2},{:.2},{:.0}°): {v}", judged.0.0, judged.0.1, judged.0.2.to_degrees());
                }
                let verdict = match &judged.1 {
                    Verdict::Confirmed(..) => "confirmed",
                    Verdict::Refuted => "refuted",
                    Verdict::Ambiguous => "ambiguous",
                    Verdict::Unjudgeable => "unjudgeable",
                };
                let seed_pose = judged.0;
                match judged {
                    (implied, Verdict::Confirmed(pose, resid)) => {
                        self.seed_agreed += 1;
                        // At boot the seed is the pose the session ended
                        // at, and a duck switched on in another room that
                        // looks the same agrees with it in one window: the
                        // agreement has to be unique before it is believed.
                        // A seed found near the shadow's: the shadow's fit, two agreeing
                        // answers after half a metre walked, is the uniqueness
                        // the window alone cannot give in a house of repeated
                        // rooms (the window's test refused right seeds 0.1 m
                        // off four windows running, casa_arredata replays,
                        // 2026-11-12); the valley test below still applies.
                        // `MAPLOC_SEED_NEAR_UNIQUE=1` asks the window's test too.
                        let shadow_vouches = near_shadow && !std::env::var("MAPLOC_SEED_NEAR_UNIQUE").is_ok_and(|v| v == "1");
                        let unique = self.seed_from_map
                            || shadow_vouches
                            || !self.resumed_from_session
                            || self.unique_at(&mut grid, composite, pose) == Some(true);
                        // The valley test is not asked of the shadow's seed
                        // either: kept, it refused a right seed 3 cm off in
                        // casa_arredata and did not stop the apartment's
                        // wrong confirmation of x17, which the windows' own
                        // search made too (2026-09-30).
                        let unique = unique && (self.seed_from_map || !(self.resumed_from_session || self.after_fall) || {
                            let probe = composite.decimated(self.cfg.relocalize_max_beams);
                            !self.valley_blocks(&mut grid, &probe, pose, now, notes)
                        });
                        if self.seed_agreed >= 2 && unique && !self.ray_refused(&mut grid, composite, pose, t_s, notes) {
                            self.resume_at(&mut grid, pose, composite, t_s);
                            notes.push(Note::Relocalized {
                                pose,
                                mean_residual_m: resid,
                            });
                            return;
                        }
                        self.soft_seed = Some((implied, now));
                        self.seed_near_shadow = near_shadow;
                        notes.push(Note::SeedJudged {
                            pose,
                            verdict: if unique { "confirmed" } else { "confirmed, not unique" },
                            agreed: self.seed_agreed,
                            kept: true,
                        });
                        notes.push(Note::RelocalizeCandidate {
                            pose,
                            mean_residual_m: resid,
                        });
                        return;
                    }
                    (implied, Verdict::Refuted) => {
                        // Evidence of displacement: suspicion hardens, the
                        // give-up escape is off the table.
                        self.seed_agreed = 0;
                        if std::mem::take(&mut self.seed_from_map) {
                            notes.push(Note::ShadowSeedRefuted);
                            // The shadow's fit is usually right while the
                            // odometry that carries its seed to now has
                            // drifted 0.5–2.8 m over a long walk (twin
                            // replays, 2026-11-12): this window's own
                            // basins near the seed, one only, become a
                            // seed of the windows' kind — two windows to
                            // agree, the uniqueness and valley tests asked
                            // as of any other seed, not the shadow's
                            // exemption.
                            if let Some(p) = self.seed_near(&mut grid, composite, implied) {
                                notes.push(Note::ShadowSeed { pose: p });
                                self.soft_seed = Some((p, now));
                                self.seed_near_shadow = true;
                            }
                        }
                    }
                    (implied, Verdict::Ambiguous) => {
                        // Keep the hypothesis alive and keep looking, but
                        // spend none of the give-up budget on a window the
                        // map DID judge.
                        self.seed_agreed = 0;
                        self.soft_seed = Some((implied, now));
                        self.seed_near_shadow = near_shadow;
                    }
                    (implied, Verdict::Unjudgeable) => {
                        // `MAPLOC_SEED_UNJUDGED_NEUTRAL` (on): a window the map
                        // cannot judge says nothing, for or against; the run
                        // of agreeing windows waits through it. Reset, the
                        // run never reached two on a woken duck whose windows
                        // alternate judged and too thin (casa_comune wakes,
                        // 2026-11-30: confirmed, unjudgeable, confirmed, ...
                        // for 900 s on a right seed).
                        if !seed_unjudged_neutral() {
                            self.seed_agreed = 0;
                        }
                        self.unjudged += 1;
                        // Never at a boot on a saved map: the seed there
                        // is the pose the session was saved at, and one
                        // saved with the duck down read (-65, -286) —
                        // nothing on the map could judge it, and giving
                        // up "resumed" it (the twin's house2, 2026-09-24).
                        if self.unjudged >= self.cfg.suspect_give_up_windows && !self.after_fall && !self.resumed_from_session {
                            self.resume_at(&mut grid, implied, composite, t_s);
                            notes.push(Note::ResumedUnverified { pose: implied });
                            return;
                        }
                        self.soft_seed = Some((implied, now));
                        self.seed_near_shadow = near_shadow;
                    }
                }
                notes.push(Note::SeedJudged {
                    pose: seed_pose,
                    verdict,
                    agreed: self.seed_agreed,
                    kept: self.soft_seed.is_some(),
                });
            }

            // Then the search's last candidate, if one is pending. (Already
            // two independent windows: one nominated it, this one judges.)
            // (A candidate here was nominated by a search that tested its
            // own uniqueness on the window that found it, or by the boot
            // search through `unique_at`. Testing it again on the window
            // that confirms it refused the truth as often as the alias on
            // the bench — 2026-09-14, both recordings never came home or
            // came home at 434 s — so the second window's job stays what
            // it was: to agree.)
            // A candidate this window does not confirm is dropped, and why
            // is noted.
            let judged = self.pending_reloc.take().map(|(cand, then)| (cand, then, self.check_candidate(&mut grid, composite, cand, then, now)));
            if let Some((_, then, (implied, v @ (Verdict::Ambiguous | Verdict::Unjudgeable | Verdict::Refuted)))) = &judged {
                let verdict = match v {
                    Verdict::Ambiguous => "ambiguous",
                    Verdict::Unjudgeable => "unjudgeable",
                    _ => "refuted",
                };
                let wd = self.cfg.watchdog;
                let a = self.judge_untrusted(&mut grid, composite, *implied, wd.clamp_m, wd.wall_threshold_fp, wd.observed_fp);
                notes.push(Note::RelocalizeCandidateJudged {
                    pose: *implied,
                    verdict,
                    mean_residual_m: a.mean_residual_m,
                    n_observed: a.n_observed,
                    n_beams: a.n_beams,
                    chord_m: (now.0 - then.0).hypot(now.1 - then.1),
                });
            }
            // A window the map cannot judge is no evidence: the candidate
            // waits for one that can (`MAPLOC_UNJUDGED_KEEPS=1`).
            if let Some((cand, then, (_, Verdict::Unjudgeable))) = &judged
                && unjudged_keeps()
            {
                self.pending_reloc = Some((*cand, *then));
            }
            if let Some((cand, then, (_, Verdict::Confirmed(pose, resid)))) = judged
            {
                // At boot, agreement from the spot it was
                // nominated on is not confirmation: keep it pending —
                // nominated where it was, so the chord keeps growing — until
                // the body has moved. A refuted or ambiguous candidate is
                // dropped as before; the searches below leave a pending one
                // alone.
                let chord = (now.0 - then.0).hypot(now.1 - then.1);
                let probe = composite.decimated(self.cfg.relocalize_max_beams);
                // Only on a map from an earlier run that has never known
                // where it is: there nothing near tells the valley's poses
                // apart. A mapping duck lost for a moment relocalizes
                // beside where it was, and refusing that left it resuming
                // unverified — casa_libera's walls 5.6 → 21 cm off on the
                // replay, casa_arredata's map torn.
                if (self.resumed_from_session || self.after_fall) && self.valley_blocks(&mut grid, &probe, pose, now, notes) {
                    // Agreement along a valley is agreement with every
                    // pose on it: dropped, and the search goes on until a
                    // window sees what pins the pose down.
                } else if self.ray_refused(&mut grid, composite, pose, t_s, notes) {
                    // Its rays cross the map's walls: dropped (first, so a
                    // place off the map counts towards saying so).
                } else if self.fenced(pose, notes) {
                    // Metres from where the walk's fit put the duck: dropped.
                } else if self.booting && chord < confirm_travel_m() {
                    self.pending_reloc = Some((cand, then));
                    notes.push(Note::RelocalizeCandidate {
                        pose,
                        mean_residual_m: resid,
                    });
                } else {
                    self.resume_at(&mut grid, pose, composite, t_s);
                    notes.push(Note::Relocalized {
                        pose,
                        mean_residual_m: resid,
                    });
                    return;
                }
            }

            // The carried pose, judged by this window. Refuted window after
            // window, and nothing a tracking match from it fitting either,
            // the duck was carried: the search near it cannot find it, the
            // give-up below must not resume it. The search widens to the
            // whole map under the boot's rules (see `carried_after_windows`).
            let refuted = if self.cfg.carried_after_windows > 0 && (self.hard_lost || self.after_fall || self.sit_near) && !self.booting {
                self.carried_pose_refuted(&mut grid, composite, now)
            } else {
                Some(false)
            };
            match refuted {
                Some(true) => {
                    self.refuted_windows += 1;
                    // After a fall the near search is usually right and
                    // slow (it confirms standing still): it gets four
                    // times the windows before it is given up on.
                    let after = if self.after_fall && !self.hard_lost && !self.held_while_down {
                        self.cfg.carried_after_windows.saturating_mul(FALL_PATIENCE)
                    } else {
                        self.cfg.carried_after_windows
                    };
                    if self.refuted_windows >= after {
                        self.fall_near = false;
                        self.sit_near = false;
                        notes.push(Note::SearchWidened);
                        // Untrusted, so the next job walks it to find
                        // itself first rather than being refused.
                        self.distrust(notes);
                        return;
                    }
                }
                Some(false) => self.refuted_windows = 0,
                None => {}
            }
            // Hard-lost for too long: odometry has carried the pose all
            // along; resume there rather than keep the map cold — unless
            // this window refutes it.
            if self.hard_lost && self.cfg.lost_give_up_windows > 0 && !self.after_fall && refuted != Some(true) {
                self.lost_windows += 1;
                if self.lost_windows > self.cfg.lost_give_up_windows {
                    let here = self.slam.tracked();
                    self.resume_at(&mut grid, here, composite, t_s);
                    notes.push(Note::ResumedUnverified { pose: here });
                    return;
                }
            }
            // No confirmation: search this window for a fresh candidate —
            // with the island's earlier windows when `MAPLOC_ISLAND_WINDOWS`
            // is on (see `island_scan`).
            let island = self.island_scan(now, composite);
            let probe = island.as_ref().unwrap_or(composite).decimated(self.cfg.relocalize_max_beams);
            // ... and turned no more than `hard_lost_search_yaw_rad` from
            // it: a corridor's alias turned half a turn sits a metre off
            // and matches as well as the pose (house2, MuJoCo, 2026-09-27:
            // confirmed at residual 0.002, 180° off, the duck lost for
            // fourteen minutes with odometry knowing it had not turned).
            let (hard_lost, radius, yaw_rad) = (self.hard_lost, self.cfg.hard_lost_search_radius_m, self.cfg.hard_lost_search_yaw_rad);
            let near_enough = |r: &crate::relocalize::RelocalizeResult| {
                !hard_lost
                    || radius <= 0.0
                    || ((r.pose.0 - now.0).hypot(r.pose.1 - now.1) <= radius
                        && (yaw_rad <= 0.0 || wrap_pi(r.pose.2 - now.2).abs() <= yaw_rad))
            };
            // Boot on a saved map: keep every plausible basin and let the
            // viewpoints decide. `multi` off falls back to the single-best
            // agreement below, which is what a kidnap in place wants.
            // The boot's own search: a resumed map, no pose anyone vouches
            // for. Past the boot a "lost" is local, and the search below
            // keeps near the odometry-carried pose — this branch, gated on
            // the session having been resumed, ran for every later loss
            // too and confirmed an alias a metre off, half a turn round.
            if multi_hypothesis() && self.hard_lost && self.resumed_from_session && (self.booting || !local_after_boot()) {
                if let Some(r) = relocalize_against_grid(&mut grid, &probe, &self.search_cfg(now)) {
                    if let Some(truth) = debug_truth_at(t_s) {
                        let c = &self.cfg.relocalize;
                        let a = crate::relocalize::score_pose(&mut grid, &probe, truth, c.clamp_m, c.wall_threshold_fp, self.cfg.watchdog.observed_fp);
                        let near = r.basins.iter().map(|b| (b.0 .0 - truth.0).hypot(b.0 .1 - truth.1)).fold(f32::INFINITY, f32::min);
                        eprintln!(
                            "    boot t {:.1} truth ({:.2},{:.2},{:.0}°) resid {:.3} n {} | best err {:.2} m resid {:.3} | nearest basin {:.2} m of {} | beams {}",
                            t_s, truth.0, truth.1, truth.2.to_degrees(), a.mean_residual_m, a.n_observed,
                            (r.pose.0 - truth.0).hypot(r.pose.1 - truth.1), r.mean_residual_m, near, r.basins.len(), probe.n_valid()
                        );
                    }
                    // Carry what we had to now, then match this window's
                    // basins against it.
                    let odom_now = self
                        .odom_window
                        .last()
                        .map(|&(_, x, y, yaw)| (x, y, yaw))
                        .unwrap_or(now);
                    let carried: Vec<Hypothesis> = self
                        .hypotheses
                        .iter()
                        .map(|h| {
                            let moved = between(h.seen, odom_now);
                            Hypothesis {
                                pose: compose(h.pose, moved),
                                seen: odom_now,
                                hits: h.hits,
                                spot: h.spot,
                                origin: h.origin,
                                travel: h
                                    .travel
                                    .max((odom_now.0 - h.origin.0).hypot(odom_now.1 - h.origin.1)),
                                rsum: h.rsum,
                                rn: h.rn,
                            }
                        })
                        .collect();
                    let agrees = |a: Pose2, b: Pose2| {
                        (a.0 - b.0).hypot(a.1 - b.1) <= self.cfg.relocalize_agree_m
                            && wrap_pi(a.2 - b.2).abs() <= self.cfg.relocalize_agree_rad
                    };
                    // Triangulation: a window from the spot of the last hit
                    // is that look again, not a second viewpoint.
                    let tri = triangulate_on();
                    let spacing = tri_spacing_m();
                    let counts = |h: &Hypothesis| !tri || (odom_now.0 - h.spot.0).hypot(odom_now.1 - h.spot.1) >= spacing;
                    let hit = |h: &Hypothesis| if counts(h) { (h.hits + 1, odom_now) } else { (h.hits, h.spot) };
                    let mut next: Vec<Hypothesis> = Vec::new();
                    for (pose, _resid) in r.basins.iter() {
                        let seen_before = carried
                            .iter()
                            .filter(|h| agrees(h.pose, *pose))
                            .max_by_key(|h| h.hits);
                        let (hits, spot) = seen_before.map_or((1, odom_now), hit);
                        next.push(Hypothesis {
                            pose: *pose,
                            seen: odom_now,
                            hits,
                            spot,
                            origin: seen_before.map_or(odom_now, |h| h.origin),
                            travel: seen_before.map_or(0.0, |h| h.travel),
                            rsum: seen_before.map_or(0.0, |h| h.rsum),
                            rn: seen_before.map_or(0, |h| h.rn),
                        });
                    }
                    // A hypothesis the search did not propose again is not
                    // thereby wrong: the search returns a handful of basins
                    // out of many, and the true one is not always among
                    // them. So SCORE each carried hypothesis against this
                    // window where odometry says it would be. A place that
                    // keeps agreeing after the body has walked is a place;
                    // an alias stops agreeing as soon as the geometry moves.
                    for h in carried.iter() {
                        if next.iter().any(|n| agrees(n.pose, h.pose)) {
                            continue;
                        }
                        let a = self.judge_untrusted(
                            &mut grid,
                            &probe,
                            h.pose,
                            self.cfg.relocalize.clamp_m,
                            self.cfg.relocalize.wall_threshold_fp,
                            self.cfg.watchdog.observed_fp,
                        );
                        let judged = a.n_observed >= self.cfg.relocalize.min_beams_used;
                        if judged && a.mean_residual_m <= self.cfg.relocalize.max_mean_residual_m {
                            let (hits, spot) = hit(h);
                            next.push(Hypothesis { hits, spot, ..*h });
                        } else if tri && !judged {
                            // Looking where the map holds nothing for this
                            // place: no evidence either way.
                            next.push(*h);
                        } else if h.hits > 1 {
                            next.push(Hypothesis {
                                hits: h.hits - 1,
                                ..*h
                            });
                        }
                    }
                    // How well each one fits this window, kept as a running
                    // mean: hits say how often a place came back, not how
                    // well it fits, and an alias a metre and a half off
                    // comes back as often as the truth.
                    if resid_accept() {
                        let mode = resid_score_mode();
                        let c = &self.cfg.relocalize;
                        for h in next.iter_mut() {
                            let a = if mode & 1 == 1 {
                                crate::relocalize::score_pose_rays(&mut grid, &probe, h.pose, c.clamp_m, c.wall_threshold_fp, self.cfg.watchdog.observed_fp, resid_see_through_fp())
                            } else {
                                score_pose(&mut grid, &probe, h.pose, c.clamp_m, c.wall_threshold_fp, self.cfg.watchdog.observed_fp)
                            };
                            if a.n_observed >= c.min_beams_used {
                                // Mode 2: a beam the map cannot judge at this
                                // pose costs half the clamp — a place where
                                // little of what is seen is on the map is not
                                // a good fit, only an unrefuted one.
                                let r = if mode & 2 == 2 {
                                    let unseen = a.n_beams.saturating_sub(a.n_observed) as f32;
                                    (a.mean_residual_m * a.n_observed as f32 + 0.5 * c.clamp_m * unseen) / a.n_beams.max(1) as f32
                                } else {
                                    a.mean_residual_m
                                };
                                h.rsum += r;
                                h.rn += 1;
                            }
                        }
                    }
                    next.sort_by_key(|h| std::cmp::Reverse(h.hits));
                    next.truncate(crate::relocalize::MAX_BASINS);
                    self.hypotheses = next;
                    if std::env::var_os("RELOC_DEBUG").is_some() {
                        let top: Vec<String> = self
                            .hypotheses
                            .iter()
                            .take(4)
                            .map(|h| {
                                format!(
                                    "({:.2},{:.2},{:.0}°) x{} {:.1}m r{:.3}/{}",
                                    h.pose.0,
                                    h.pose.1,
                                    h.pose.2.to_degrees(),
                                    h.hits,
                                    h.travel,
                                    if h.rn > 0 { h.rsum / h.rn as f32 } else { f32::NAN },
                                    h.rn
                                )
                            })
                            .collect();
                        eprintln!("    hyps: {}", top.join("  "));
                    }
                    // One hypothesis clearly ahead of the rest, seen often
                    // enough AND from far enough apart: two windows a
                    // second apart are the same window twice, and every
                    // basin agrees with itself. It is walking between them
                    // that kills an alias.
                    let carried_mode = carried_accept() && self.carried_heading && carry_yaw_deg() > 0.0;
                    let lead = if carried_mode { carried_accept_lead() } else { hypothesis_lead() };
                    // `MAPLOC_RESID_ACCEPT=1`, after a carry: the best-fitting
                    // hypothesis, once seen from spots apart, believed when
                    // every rival that was judged fits worse by a margin.
                    let by_fit = if carried_mode && resid_accept() {
                        let mean = |h: &Hypothesis| h.rsum / h.rn.max(1) as f32;
                        let min_rn = resid_min_windows();
                        self.hypotheses
                            .iter()
                            .filter(|h| h.rn >= min_rn && h.hits >= self.cfg.relocalize_agree_windows && h.travel >= hypothesis_travel_m() && mean(h) <= resid_max_m())
                            .min_by(|a, b| mean(a).total_cmp(&mean(b)))
                            .copied()
                            .filter(|best| {
                                self.hypotheses
                                    .iter()
                                    .filter(|o| o.rn >= 1 && !(o.pose.0 == best.pose.0 && o.pose.1 == best.pose.1))
                                    .all(|o| mean(o) >= mean(best) + resid_margin_m())
                            })
                    } else {
                        None
                    };
                    if let Some(h) = by_fit
                        && self.pending_reloc.is_none()
                        && !self.ray_refused(&mut grid, composite, h.pose, t_s, notes)
                        && !self.fenced(h.pose, notes)
                    {
                        let pose = h.pose;
                        self.resume_at(&mut grid, pose, composite, t_s);
                        notes.push(Note::Relocalized { pose, mean_residual_m: h.rsum / h.rn as f32 });
                        return;
                    }
                    if self.pending_reloc.is_none()
                        && !(carried_mode && resid_accept())
                        && let Some(h) = self.hypotheses.first().copied()
                        && h.hits >= self.cfg.relocalize_agree_windows
                        && h.travel >= hypothesis_travel_m()
                        && self.hypotheses.get(1).is_none_or(|o| h.hits >= o.hits + lead)
                        && !self.ray_refused(&mut grid, composite, h.pose, t_s, notes)
                        && !self.fenced(h.pose, notes)
                    {
                        let pose = h.pose;
                        // After a carry, at the gyro's heading, two looks from
                        // spots apart that agree and no rival: Pollen's two
                        // stops, believed without a third window
                        // (`MAPLOC_CARRIED_ACCEPT=1`).
                        if carried_mode {
                            self.resume_at(&mut grid, pose, composite, t_s);
                            notes.push(Note::Relocalized { pose, mean_residual_m: r.mean_residual_m });
                            return;
                        }
                        self.pending_reloc = Some((pose, now));
                        notes.push(Note::RelocalizeCandidate {
                            pose,
                            mean_residual_m: r.mean_residual_m,
                        });
                    }
                }
                return;
            }
            // A sit's nearby search, like Pollen's, has a few windows: past
            // `MAPLOC_SIT_NEAR_SEARCHES` the whole map is searched (at the
            // gyro's heading when `MAPLOC_CARRY_YAW_DEG` is on). The windows
            // that would refute the carried pose are often unjudgeable on a
            // real duck, and the right answer a metre off was refused for a
            // minute (salone_jj s2, 2026-11-16).
            if self.sit_near && sit_near_searches() > 0 {
                self.near_searches += 1;
                if self.near_searches > sit_near_searches() {
                    self.fall_near = false;
                    self.sit_near = false;
                    notes.push(Note::SearchWidened);
                }
            }
            let rcfg = self.search_cfg(now);
            let searched = relocalize_against_grid(&mut grid, &probe, &rcfg).map(|mut r| {
                if self.fall_near {
                    after_fall_near(&mut r, now, &self.cfg);
                }
                r
            });
            if triangulate_on() {
                let basins = searched.as_ref().map(|r| r.basins.iter().map(|b| b.0).collect()).unwrap_or_default();
                if let Some(pose) = self.triangulate(&mut grid, now, &probe, basins, t_s)
                    && !self.ray_refused(&mut grid, composite, pose, t_s, notes)
                    && !self.fenced(pose, notes)
                {
                    self.resume_at(&mut grid, pose, composite, t_s);
                    notes.push(Note::Relocalized { pose, mean_residual_m: 0.0 });
                    return;
                }
            }
            if let (Some(r), Some(truth)) = (searched.as_ref(), debug_truth_at(t_s)) {
                let c = &self.cfg.relocalize;
                let at = |g: &mut OccupancyGrid, p: Pose2| crate::relocalize::score_pose(g, &probe, p, c.clamp_m, c.wall_threshold_fp, self.cfg.watchdog.observed_fp);
                let (a, b) = (at(&mut grid, truth), at(&mut grid, r.pose));
                eprintln!(
                    "    truth ({:.2},{:.2},{:.0}°) resid {:.3} n {} | best err {:.2} m resid {:.3} n {} | beams {}",
                    truth.0, truth.1, truth.2.to_degrees(), a.mean_residual_m, a.n_observed,
                    (r.pose.0 - truth.0).hypot(r.pose.1 - truth.1), b.mean_residual_m, b.n_observed, probe.n_valid()
                );
            }
            match searched {
                Some(r) if r.accepted && near_enough(&r) => {
                    // Agreement with the previous search, carried to now.
                    let agreed = match self.last_search.take() {
                        Some((prev, then, n)) => {
                            let carried = compose(prev, between(then, now));
                            let d = (carried.0 - r.pose.0).hypot(carried.1 - r.pose.1);
                            let dyaw = wrap_pi(carried.2 - r.pose.2).abs();
                            if d <= self.cfg.relocalize_agree_m
                                && dyaw <= self.cfg.relocalize_agree_rad
                            {
                                n + 1
                            } else {
                                1
                            }
                        }
                        None => 1,
                    };
                    self.last_search = Some((r.pose, now, agreed));
                    if agreed >= self.cfg.relocalize_agree_windows && self.pending_reloc.is_none() {
                        self.pending_reloc = Some((r.pose, now));
                    }
                    notes.push(Note::RelocalizeCandidate {
                        pose: r.pose,
                        mean_residual_m: r.mean_residual_m,
                    });
                }
                Some(r) => notes.push(Note::RelocalizeRejected {
                    best_pose: r.pose,
                    mean_residual_m: r.mean_residual_m,
                }),
                None => {}
            }
            return;
        }

        // The watchdog: score the window against the map before believing
        // it. A window the map can judge but contradicts must not ink — it
        // would paint the kidnapper's room over the real one.
        let wd = self.cfg.watchdog;
        let mut agreement = (0.0_f32, 0u32, beams as u32);
        if let Some(grid) = self.stand_grid.as_mut() {
            let a = score_pose(
                grid,
                composite,
                pose,
                wd.clamp_m,
                wd.wall_threshold_fp,
                wd.observed_fp,
            );
            agreement = (a.mean_residual_m, a.n_observed, a.n_beams);
            // A contradiction carried by the short beams alone is a low
            // thing close to the body (a bed, a box), not a lost pose:
            // quarantined (not inked) but not lost. When the long beams
            // can be judged, they decide.
            let long_says_lost = a.n_long < LOW_THING_MIN_LONG || a.long_residual_m > wd.max_mean_residual_m;
            // Judged where the pose was carried, not where the map puts it:
            // a pose 0.2-0.3 m off contradicts at every window, no window
            // corrects it, and odometry carries it farther — house2 beside
            // the stairwell, MuJoCo 2026-09-28: quarantine after quarantine,
            // the pose 0.44 m off. So first the tracking's own match, as it
            // would run below (its 0.30 m and 0.20 rad, its 0.02 m residual
            // after): where it lands on the map, and the window agrees
            // there, this is drift to correct, not a contradiction.
            let rescue_pose: Option<Pose2> = if watchdog_rescue() && self.cfg.tracking.enabled && a.mean_residual_m > wd.max_mean_residual_m {
                rescue_match(grid, composite, pose).filter(|p| {
                    let b = score_pose(grid, composite, *p, wd.clamp_m, wd.wall_threshold_fp, wd.observed_fp);
                    b.mean_residual_m <= wd.max_mean_residual_m && b.n_observed >= wd.min_observed_beams
                })
            } else {
                None
            };
            let rescued = rescue_pose.is_some();
            if rescued {
                notes.push(Note::WindowRescued { mean_residual_m: a.mean_residual_m });
            }
            if !rescued
                && a.n_observed >= wd.min_observed_beams
                && a.n_observed as f32 >= wd.min_observed_fraction * a.n_beams as f32
                && a.mean_residual_m > wd.max_mean_residual_m
                && long_says_lost
            {
                // Contradicting window: never ink it. One is a suspect
                // (a lean, a passer-by, fresh phantom ink); a run of them
                // is a kidnap.
                self.suspect += 1;
                if self.suspect >= wd.lost_after_windows {
                    self.lost = true;
                    self.suspect = 0;
                    self.pending_reloc = None;
                    self.last_search = None;
                    self.lost_windows = 0;
                    self.refuted_windows = 0;
                    self.hard_lost = true;
                    self.looks.clear();
                    self.shadow_on_any_loss();
                    notes.push(Note::LostTracking {
                        mean_residual_m: a.mean_residual_m,
                        n_observed: a.n_observed,
                    });
                } else {
                    notes.push(Note::WindowQuarantined {
                        mean_residual_m: a.mean_residual_m,
                        n_observed: a.n_observed,
                    });
                }
                return;
            }
            self.suspect = 0;
        }
        // The match's prior is where the stand began (odometry's carry
        // since, the windows' corrections not), in position; the heading's
        // stays the pose's own, for odometry's yaw drifts at a stand and the
        // windows are what correct it. A stand's windows are the same scene
        // seen again, not new evidence: with the prior on the last window's
        // answer, each correction became the next one's starting point, and
        // along a direction the scene barely pins they added up. The twin's
        // duck, standing fourteen minutes before one long wall, had its pose
        // walked 1.56 m along it by 132 corrections of about a centimetre,
        // each improving its window's residual (casa_grande, 2026-10-01; the
        // normal matrix there said 0.3-0.5 of conditioning, the ink's
        // roughness, so the projection below did not catch it). Anchored,
        // the same recording's pose stays within 9 cm of where it stopped.
        let prior = (pose.0 - self.stand_moved.0, pose.1 - self.stand_moved.1, pose.2);
        let mut pose = pose;
        let mut correction: Option<Pose2> = None;
        let tracking = self.tracking_cfg(pose);
        LAST_AFTER.with(|c| c.set(f32::NAN));
        // A rescued window is not corrected by the rescue's match: applied,
        // one of them — a local alias at residual 0.05 — took a replay from
        // 0.06 m to 0.41 m. It is only not called a contradiction; the
        // tracking's own correction, below, stays the judge of the pose.
        if self.cfg.tracking.enabled
            && let Some(grid) = self.stand_grid.as_mut()
            && let Some((delta, before, after, n_used)) =
                tracking_correction(grid, composite, pose, prior, &tracking)
        {
            pose = compose(pose, delta);
            correction = Some(delta);
            let tracked = self.slam.tracked();
            self.slam.set_tracked(compose(tracked, delta));
            let moved = compose(tracked, delta);
            self.last_fix = Some((moved.0, moved.1));
            self.stand_moved.0 += moved.0 - tracked.0;
            self.stand_moved.1 += moved.1 - tracked.1;
            if self.cfg.tracking.cut_on_correction_m > 0.0
                && (moved.0 - tracked.0).hypot(moved.1 - tracked.1)
                    >= self.cfg.tracking.cut_on_correction_m
            {
                self.slam.request_submap_switch();
            }
            notes.push(Note::TrackingCorrected {
                dx: moved.0 - tracked.0,
                dy: moved.1 - tracked.1,
                dyaw: wrap_pi(moved.2 - tracked.2),
                residual_before_m: before,
                residual_after_m: after,
                n_beams_used: n_used,
            });
        }
        let after = LAST_AFTER.with(|c| c.get());
        if after.is_finite() {
            self.track_after.push_back(after);
            if self.track_after.len() > TRACK_AFTER_KEEP {
                self.track_after.pop_front();
            }
        }
        let judged = self.stand_grid.as_mut().map(|grid| window_at_pose(grid, composite, pose, &self.cfg.uncertainty));
        let skip = self.cfg.uncertainty.skip_recent_submaps;
        let independent = if skip == 0 {
            judged.as_ref().and_then(|j| j.info)
        } else {
            self.slam
                .render_older(skip)
                .and_then(|mut older| window_at_pose(&mut older, composite, pose, &self.cfg.uncertainty).info)
        };
        if let Some(info) = independent {
            self.cov = crate::uncertainty::fuse(&self.cov, &info);
        }
        // Settling after a resume: the window corrects the pose, it does not
        // ink, until the corrections have stopped (see `SettleConfig`).
        if let Some((run, held)) = self.settling {
            let st = self.cfg.settle;
            let seen = judged.as_ref().is_some_and(|j| j.n_used >= st.min_beams);
            let small = correction.is_none_or(|d| d.0.hypot(d.1) <= st.max_correction_m && d.2.abs() <= st.max_correction_rad);
            let agrees = judged.as_ref().is_some_and(|j| j.residual_m <= st.max_residual_m);
            let run = if seen && small && agrees {
                run + 1
            } else if seen {
                0
            } else {
                run
            };
            let held = held + 1;
            if run >= st.windows || held > st.max_held_windows {
                self.settling = None;
                notes.push(Note::Settled { held, gave_up: run < st.windows });
            } else {
                self.settling = Some((run, held));
                notes.push(Note::WindowHeld {
                    residual_m: judged.as_ref().map_or(f32::INFINITY, |j| j.residual_m),
                    correction_m: correction.map_or(0.0, |d| d.0.hypot(d.1)),
                });
                return;
            }
        }
        self.ink(pose, composite);
        notes.push(Note::WindowIntegrated {
            beams,
            windows: self.windows,
            mean_residual_m: agreement.0,
            n_observed: agreement.1,
            n_beams: agreement.2,
        });
    }

    /// The tracking correction for `continuous`, where there are no still
    /// windows to carry it: every [`MapperConfig::continuous_correct_s`],
    /// the frames since the last one are composed — each at the pose it was
    /// taken at, which is what makes a moving composite legible — matched
    /// against the map, and the tracked pose moved onto it if the match
    /// clears the same bars a stop-and-scan window must clear.
    ///
    /// The grid it matches against is the one rendered here; rendering is
    /// the expensive part (80–100 ms on the duck), so it happens once per
    /// correction and not per frame.
    fn correct_while_walking(&mut self, t_s: f32, notes: &mut Vec<Note>) {
        if !self.cfg.continuous || self.lost || self.cfg.continuous_correct_s <= 0.0 {
            return;
        }
        if t_s - self.roll_at < self.cfg.continuous_correct_s {
            return;
        }
        self.roll_at = t_s;
        let Some((_, composite)) = self.roll.finish() else {
            return;
        };
        let beams = composite.n_valid();
        if beams < self.cfg.min_window_beams {
            return;
        }
        self.stand_grid = self.slam.render();
        let pose = self.slam.tracked();
        if !self.cfg.tracking.enabled {
            return;
        }
        let tracking = self.tracking_cfg(pose);
        let Some(grid) = self.stand_grid.as_mut() else {
            return;
        };
        let Some((delta, before, after, n_used)) =
            tracking_correction(grid, &composite, pose, pose, &tracking)
        else {
            return;
        };
        let moved = compose(pose, delta);
        self.last_fix = Some((moved.0, moved.1));
        self.slam.set_tracked(moved);
        notes.push(Note::TrackingCorrected {
            dx: moved.0 - pose.0,
            dy: moved.1 - pose.1,
            dyaw: wrap_pi(moved.2 - pose.2),
            residual_before_m: before,
            residual_after_m: after,
            n_beams_used: n_used,
        });
    }

    /// Begin a rest, or end one (see [`RestConfig`]): after the stand's own
    /// bookkeeping, every tick.
    fn rest_step(&mut self, t_s: f32, still: bool, sample: MapperSample, notes: &mut Vec<Note>) {
        // A push out of a rest: carried on while the body is moved and
        // nobody walks it. Past what a nudge is, the duck may have been
        // carried anywhere — a hand that lifts it rarely leaves odometry
        // that tells where.
        if let Some(from) = self.pushed_from {
            let d = between(from, sample.odom);
            if self.engaged || sample.moving || self.lost {
                self.pushed_from = None;
            } else if d.0.hypot(d.1) > PUSH_M || wrap_pi(d.2).abs() > PUSH_RAD {
                self.pushed_from = None;
                self.distrust(notes);
                return;
            } else if still {
                self.pushed_from = None;
            }
        }
        if let Some(rest) = self.rest {
            // A sit or a fall armed the suspicion just above: the search's
            // windows are wanted.
            let why = if self.lost {
                Some("lost")
            } else if self.engaged {
                Some("job")
            } else if !still && !sample.moving {
                Some("pushed")
            } else if !still {
                Some("motion")
            } else {
                None
            };
            if let Some(why) = why {
                self.wake(t_s, why, notes);
                match why {
                    // Seated or fallen while resting: the duck may have
                    // been picked up.
                    "lost" => self.distrust(notes),
                    "pushed" => self.pushed_from = Some(rest.odom),
                    _ => {}
                }
                // ... and a push already past a nudge on its first tick.
                if why == "pushed" {
                    let d = between(rest.odom, sample.odom);
                    if d.0.hypot(d.1) > PUSH_M || wrap_pi(d.2).abs() > PUSH_RAD {
                        self.pushed_from = None;
                        self.distrust(notes);
                    }
                }
            }
            return;
        }
        let rc = self.cfg.rest;
        if rc.enabled
            && rest_switch()
            && still
            && !self.engaged
            && !self.lost
            && self.settling.is_none()
            && let Some(since) = self.still_since
            && t_s - since >= rc.after_s
        {
            // The window under way is the stand's, not a watch's: dropped.
            self.acc = WindowAccumulator::new(self.cfg.accumulator);
            self.window_opened = None;
            // The first watch at once: the pose was just corrected, and
            // its residual is what agreement looks like at this stand.
            self.rest = Some(Rest { since: t_s, next_watch: t_s, watching: false, contradictions: 0, baseline: None, odom: sample.odom });
            notes.push(Note::RestBegan { still_s: t_s - since });
        }
    }

    /// The rest is over. The stand, if it goes on, waits `after_s` again
    /// before the next one, and its windows meanwhile correct the pose as
    /// any stand's: the first of them is the wake's verification, bounded
    /// like every correction (`TrackingConfig::max_correction_m`).
    fn wake(&mut self, t_s: f32, why: &'static str, notes: &mut Vec<Note>) {
        let Some(rest) = self.rest.take() else {
            return;
        };
        if rest.watching {
            self.acc = WindowAccumulator::new(self.cfg.accumulator);
            self.window_opened = None;
        }
        self.still_since = self.was_still.then_some(t_s);
        if why == "job" {
            self.doubt_spent = false;
        }
        // The stand's windows match with their prior where the rest left the
        // pose, not where the stand began: odometry alone carried it since,
        // and a body that slid where odometry did not see it would have its
        // correction pulled back to the old spot.
        self.stand_moved = (0.0, 0.0);
        notes.push(Note::RestEnded { rested_s: t_s - rest.since, why });
    }

    /// A rest's watch: one window judged at the carried pose against the
    /// map the stand began with — the watchdog's judgement and the
    /// tracking's match, neither applied. Agreement, or no judgement, keeps
    /// the rest; a drift wakes it for the windows to correct; contradiction
    /// asks the next window at once, and `doubt_after` in a row make the
    /// pose untrusted (see [`Mapper::distrust`]).
    fn watch(&mut self, pose: Pose2, composite: &Scan, t_s: f32, notes: &mut Vec<Note>) {
        let wd = self.cfg.watchdog;
        let rc = self.cfg.rest;
        let mut w = RestWatch { at_s: t_s, verdict: Watch::Unjudged, residual_m: f32::NAN, n_observed: 0, n_beams: composite.n_valid() as u32, offset_m: 0.0, offset_rad: 0.0 };
        if composite.n_valid() >= self.cfg.min_window_beams
            && let Some(grid) = self.stand_grid.as_mut()
        {
            let a = score_pose(grid, composite, pose, wd.clamp_m, wd.wall_threshold_fp, wd.observed_fp);
            (w.residual_m, w.n_observed, w.n_beams) = (a.mean_residual_m, a.n_observed, a.n_beams);
            let judged = a.n_observed >= wd.min_observed_beams && a.n_observed as f32 >= wd.min_observed_fraction * a.n_beams as f32;
            if judged {
                // Off: past what agreement looks like anywhere
                // (`agree_max_m`), or `drift_residual_m` past what it looked
                // like at this rest's best watch. Only the tracking's own
                // match may call it a drift — what the windows will put back
                // once awake; the watchdog's wider rescue is not asked: a
                // carry it rescued stayed 0.5 m off, rescued at every window
                // and corrected by none (the twin, 2026-10-01).
                let fix = if self.cfg.tracking.enabled { tracking_correction(grid, composite, pose, pose, &self.cfg.tracking) } else { None };
                if let Some((d, ..)) = fix {
                    (w.offset_m, w.offset_rad) = (d.0.hypot(d.1), d.2);
                }
                let base = self.rest.and_then(|r| r.baseline);
                let off = (a.mean_residual_m > rc.agree_max_m && !self.doubt_spent) || base.is_some_and(|b| a.mean_residual_m > b + rc.drift_residual_m);
                w.verdict = if fix.is_some() && (off || w.offset_m >= rc.drift_m || w.offset_rad.abs() >= rc.drift_rad) {
                    Watch::Drifted
                } else if off && !self.windows_tried && a.mean_residual_m <= self.cfg.relocalize_confirm_max_residual_m {
                    // Off, and the watch's own match cannot say where: the
                    // stand's windows, narrower and matched every 3 s, are
                    // asked first. On the twin's last thirty-minute stand
                    // they followed a 12 cm slide the sweep's match could
                    // not (replayed: 3.7 cm mean error awake, 6.6 doubting
                    // at once). Not past what a relocalization would still
                    // confirm (0.10): an awake window that far off inks
                    // where the watchdog does not object.
                    self.windows_tried = true;
                    Watch::Drifted
                } else if off {
                    // Off, and no small correction explains it: a carry, or
                    // a slide past what a window corrects.
                    Watch::Contradicts
                } else {
                    Watch::Agrees
                };
            }
        }
        self.last_watch = Some(w);
        notes.push(Note::RestWatched(w));
        let Some(rest) = self.rest.as_mut() else {
            return;
        };
        rest.watching = false;
        match w.verdict {
            Watch::Contradicts => {
                rest.contradictions += 1;
                if rest.contradictions >= rc.doubt_after {
                    // The map contradicts where odometry kept the duck:
                    // it may have been carried anywhere. Not the watchdog's
                    // search within a metre, which resumes unverified when
                    // it finds nothing: a silent 0.35 m carry on the twin
                    // ended 0.47 m off that way, and the `go_to` after it
                    // arrived 0.48 m off (2026-10-01).
                    self.wake(t_s, "doubt", notes);
                    self.doubt_spent = true;
                    self.distrust(notes);
                } else {
                    // A passer-by, a lean: the next window says.
                    rest.next_watch = t_s;
                }
            }
            Watch::Drifted => self.wake(t_s, "drift", notes),
            Watch::Agrees | Watch::Unjudged => {
                if w.verdict == Watch::Agrees {
                    rest.baseline = Some(rest.baseline.map_or(w.residual_m, |b| b.min(w.residual_m)));
                }
                rest.contradictions = 0;
                rest.next_watch = t_s + rc.watch_every_s;
            }
        }
    }

    /// Tracking resumes at `pose`; the window that earned it inks there.
    /// Triangulation (on unless `MAPLOC_TRIANGULATE=0`): one window's search, in a
    /// house of repeated corners, proposes several places that fit as well
    /// as each other; walking a little and looking again tells them apart,
    /// for an alias that fits from here stops fitting from a spot 30 cm
    /// away. Every lost window's search is kept with where odometry had
    /// the duck (`now`). From the newest window and the newest two others
    /// taken at least `tri_spacing_m()` from it and from each other, every
    /// basin any kept window proposed is carried to now and asked of all
    /// three windows, where odometry says each was taken (a few cm and
    /// degrees around, for odometry's slip). A place all three agree with
    /// is believed only when it is the one such place: two far apart are an
    /// alias the walk has not yet broken.
    fn triangulate(&mut self, grid: &mut OccupancyGrid, now: Pose2, probe: &Scan, basins: Vec<Pose2>, t_s: f32) -> Option<Pose2> {
        self.looks.push_back(Look { seen: now, probe: probe.clone(), basins, t_s });
        while self.looks.len() > TRI_KEEP {
            self.looks.pop_front();
        }
        let spacing = tri_spacing_m();
        let far = |a: Pose2, b: Pose2| (a.0 - b.0).hypot(a.1 - b.1) >= spacing;
        let n = self.looks.len();
        let mut pick: Vec<usize> = vec![n - 1];
        for i in (0..n - 1).rev() {
            if pick.iter().all(|&j| far(self.looks[i].seen, self.looks[j].seen)) {
                pick.push(i);
                if pick.len() == tri_spots() {
                    break;
                }
            }
        }
        if pick.len() < 3 {
            return None;
        }
        let agree_m = self.cfg.relocalize_agree_m;
        let agree_rad = self.cfg.relocalize_agree_rad;
        // Every proposed place, carried to now, once.
        let mut cands: Vec<Pose2> = Vec::new();
        for l in &self.looks {
            for &b in &l.basins {
                let c = compose(b, between(l.seen, now));
                if !cands.iter().any(|o| (o.0 - c.0).hypot(o.1 - c.1) <= 0.1 && wrap_pi(o.2 - c.2).abs() <= 0.1) {
                    cands.push(c);
                }
            }
        }
        let max_resid = tri_max_residual_m();
        // Doubt is cheaper than proof: a rival place counts while it fits
        // under twice the bar the winner must meet. On a map that holds a
        // place a little shifted, the right place and its alias both fit
        // loosely; a strict bar for both let one alias through alone.
        let doubt_resid = 2.0 * max_resid;
        let min_beams = self.cfg.relocalize.min_beams_used;
        let wd = self.cfg.watchdog;
        let clamp = self.cfg.relocalize.clamp_m;
        let wall = self.cfg.relocalize.wall_threshold_fp;
        // The best residual of a look near where a candidate puts it.
        let fit = |grid: &mut OccupancyGrid, look: &Look, at: Pose2| -> Option<f32> {
            let mut best: Option<f32> = None;
            for dx in [-0.05_f32, 0.0, 0.05] {
                for dy in [-0.05_f32, 0.0, 0.05] {
                    for dyaw in [-0.05_f32, 0.0, 0.05] {
                        let a = score_pose(grid, &look.probe, (at.0 + dx, at.1 + dy, at.2 + dyaw), clamp, wall, wd.observed_fp);
                        if a.n_observed >= min_beams && best.is_none_or(|b| a.mean_residual_m < b) {
                            best = Some(a.mean_residual_m);
                        }
                    }
                }
            }
            best
        };
        // A look the map cannot judge at a place (it saw what the map does
        // not hold there) neither confirms nor refutes it: the right place
        // seen towards an unmapped room would otherwise lose to every alias
        // that puts the scan inside the map. One that judges and disagrees
        // refutes; `tri_min_judged()` must agree.
        let mut passing: Vec<(Pose2, f32)> = Vec::new();
        for &c in &cands {
            let mut worst = 0.0_f32;
            let mut ok = true;
            let mut judged = 0;
            for &i in &pick {
                let look = &self.looks[i];
                let at = compose(c, between(now, look.seen));
                match fit(grid, look, at) {
                    Some(r) if r <= doubt_resid => {
                        worst = worst.max(r);
                        judged += 1;
                    }
                    Some(_) => {
                        ok = false;
                        break;
                    }
                    None => {}
                }
            }
            if ok && judged >= tri_min_judged() {
                passing.push((c, worst));
            }
        }
        passing.sort_by(|a, b| a.1.total_cmp(&b.1));
        let tri_debug = std::env::var_os("TRI_DEBUG").is_some();
        if tri_debug {
            let p: Vec<String> = passing.iter().take(4).map(|(c, r)| format!("({:.2},{:.2},{:.0}°) {:.3}", c.0, c.1, c.2.to_degrees(), r)).collect();
            eprintln!("    tri: {} looks, {} cands, passing [{}]", n, cands.len(), p.join("  "));
            if let Some(truth) = debug_truth_at(t_s) {
                let mut line = String::new();
                for &i in &pick {
                    let look = &self.looks[i];
                    let at = compose(truth, between(now, look.seen));
                    let real = debug_truth_at(look.t_s);
                    let off = real.map_or(f32::NAN, |r| (r.0 - at.0).hypot(r.1 - at.1));
                    let offy = real.map_or(f32::NAN, |r| wrap_pi(r.2 - at.2).to_degrees());
                    line += &format!(" [{:.0}s odo-off {:.2}m {:.0}° fit {:?}]", look.t_s, off, offy, fit(grid, look, at).map(|r| (r * 1000.0).round() / 1000.0));
                }
                eprintln!("    tri truth:{line}");
            }
        }
        let (best, worst) = *passing.first()?;
        if worst > max_resid {
            return None;
        }
        let alias = passing.iter().any(|(c, _)| (c.0 - best.0).hypot(c.1 - best.1) > agree_m || wrap_pi(c.2 - best.2).abs() > agree_rad);
        if alias {
            return None;
        }
        Some(best)
    }

    /// A relocalization whose window's rays cross the map's walls (see
    /// [`ray_refuse_frac`]): refused, noted, and the search goes on.
    fn ray_refused(&mut self, grid: &mut OccupancyGrid, scan: &Scan, pose: Pose2, t_s: f32, notes: &mut Vec<Note>) -> bool {
        let frac = ray_refuse_frac();
        if frac <= 0.0 {
            return false;
        }
        let (crossed, judged) =
            crate::relocalize::rays_through_walls(grid, scan, pose, self.cfg.watchdog.observed_fp, resid_see_through_fp());
        if judged < RAY_REFUSE_MIN_JUDGED || (crossed as f32) < frac * judged as f32 {
            return false;
        }
        notes.push(Note::RelocalizeRayRefused { pose, crossed, judged });
        self.ray_refusals += 1;
        let first = *self.ray_first_at.get_or_insert(t_s);
        let enough = ray_off_map_after();
        if enough > 0 && self.ray_refusals >= enough && t_s - first >= ray_off_map_s() && !self.ray_off {
            self.ray_off = true;
            notes.push(Note::OffMapByRays { refusals: self.ray_refusals });
        }
        true
    }

    /// A search's relocalization outside the shadow's fence (see
    /// [`shadow_fence_m`]): refused, noted, and the spell goes on.
    fn fenced(&self, pose: Pose2, notes: &mut Vec<Note>) -> bool {
        let base = shadow_fence_m();
        let Some((place, then)) = self.shadow_fence.filter(|_| base > 0.0) else {
            return false;
        };
        let now = self.slam.tracked();
        let shadow = compose(place, between(then, now));
        let chord = (now.0 - then.0).hypot(now.1 - then.1);
        let distance_m = (pose.0 - shadow.0).hypot(pose.1 - shadow.1);
        if distance_m <= base + envf32("MAPLOC_SHADOW_FENCE_PER_M", 0.1) * chord {
            return false;
        }
        notes.push(Note::RelocalizeFenced { pose, shadow, distance_m });
        true
    }

    fn resume_at(&mut self, grid: &mut OccupancyGrid, pose: Pose2, composite: &Scan, t_s: f32) {
        self.looks.clear();
        self.gf = None;
        (self.off_run, self.off_map) = (0, false);
        (self.ray_refusals, self.ray_off, self.ray_first_at) = (0, false, None);
        self.walk = None;
        // What the confirming window alone says of the pose: the search's
        // odometry since boot vouches for nothing. What it cannot see is
        // capped at the width of the search's own agreement.
        let cap = crate::uncertainty::diagonal(f64::from(self.cfg.relocalize_agree_m), f64::from(self.cfg.relocalize_agree_rad));
        self.cov = match window_information_at(grid, composite, pose, &self.cfg.uncertainty) {
            Some(info) => crate::uncertainty::from_information(&info, &cap),
            None => cap,
        };
        let settle = self.cfg.settle.enabled && (self.resumed_from_session || self.after_fall);
        self.slam.set_tracked(pose);
        self.stand_moved = (0.0, 0.0);
        // Let the submap manager see the jump BEFORE inking: after a
        // cross-room carry the current submap's grid is still anchored at
        // the pre-carry pose, and a composite integrated there is silently
        // clipped to nothing — the travel rule opens (or re-anchors to) a
        // submap that actually covers where the robot now stands. Not on a
        // frozen map (`cfg.frozen`, not `frozen()`, which is false while
        // still lost): the confirming window inked a submap into the saved
        // house at every relocalization in localize — 627 -> 628 at the
        // twin's boot — and a stand that began after it judged its windows
        // against its own ink (residual 0.000 over 1787 beams while the
        // body slid away, casa_grande, 2026-10-01).
        if !self.cfg.frozen {
            self.slam.tick(t_s);
        }
        // Settling: the confirming window inks nothing either.
        if settle {
            self.settling = Some((0, 0));
        } else {
            self.ink(pose, composite);
        }
        self.lost = false;
        self.untrusted = false;
        self.walk_asks = false;
        self.suspect = 0;
        self.unjudged = 0;
        self.seed_agreed = 0;
        self.soft_seed = None;
        self.shadow = None;
        self.seed_from_map = false;
        self.shadow_fence = None;
        self.pending_reloc = None;
        self.last_search = None;
        self.lost_windows = 0;
        self.refuted_windows = 0;
        self.hard_lost = false;
        self.after_fall = false;
        self.fall_near = false;
        self.sit_near = false;
        self.held_while_down = false;
        self.valleys.clear();
        // The boot's global, never-give-up search was for a pose nobody
        // could vouch for. Confirmed, the pose is a pose: a later "lost"
        // — two windows contradicting a frozen map at an unmapped corner
        // — is local, a metre at most in the minute it takes, and the
        // search that stayed global relocalised 77° off across the flat
        // (quacksat's lane1, 2026-09-16). Back to the normal settings.
        if self.booting
            && let Some((radius, give_up)) = self.after_boot.take()
        {
            self.cfg.hard_lost_search_radius_m = radius;
            self.cfg.lost_give_up_windows = give_up;
        }
        self.booting = false;
        self.carried_heading = false;
        self.heading_live = true;
    }

    /// Does the valley test refuse `pose` on this window? A refusal is
    /// noted. With `MAPLOC_VALLEY_CROSS=1`, a valley is not a refusal when an
    /// earlier window refused the same place — carried here by odometry —
    /// along a valley crossing this one by 45° or more: each window alone
    /// lets the pose slide along its own wall, the two together do not.
    /// Replayed (2026-09-25), the valley test refused 84 right poses in 91,
    /// most within 10 cm, one window at a time.
    fn valley_blocks(&mut self, grid: &mut OccupancyGrid, probe: &Scan, pose: Pose2, now: Pose2, notes: &mut Vec<Note>) -> bool {
        let Some(along) = crate::relocalize::valley_at(grid, probe, pose, &self.cfg.relocalize) else {
            return false;
        };
        notes.push(Note::RelocalizeAmbiguous { pose, along });
        if !valley_cross() {
            return true;
        }
        let (agree_m, agree_rad) = (self.cfg.relocalize_agree_m, self.cfg.relocalize_agree_rad);
        let crossed = self.valleys.iter().any(|&(p, then, a)| {
            let implied = compose(p, between(then, now));
            let same = (implied.0 - pose.0).hypot(implied.1 - pose.1) <= agree_m && wrap_pi(implied.2 - pose.2).abs() <= agree_rad;
            // Both directions are the map's (the slide is in map
            // coordinates): comparable as they are.
            same && (a.0 * along.1 - a.1 * along.0).abs() >= std::f32::consts::FRAC_1_SQRT_2
        });
        self.valleys.push((pose, now, along));
        if self.valleys.len() > VALLEYS_KEPT {
            self.valleys.remove(0);
        }
        !crossed
    }

    /// Check one candidate pose against a fresh window, carried to the
    /// candidate-implied pose by the odometry accumulated since it was
    /// proposed. (A plain method, not a closure — a four-parameter closure
    /// is exactly the construct two rustfmt versions disagree about.)
    fn check_candidate(
        &self,
        grid: &mut OccupancyGrid,
        composite: &Scan,
        cand: Pose2,
        tracked_then: Pose2,
        tracked_now: Pose2,
    ) -> (Pose2, Verdict) {
        let wd = self.cfg.watchdog;
        let implied = compose(cand, between(tracked_then, tracked_now));
        // A candidate is not a trusted pose (see `judge_untrusted`).
        let a = self.judge_untrusted(
            grid,
            composite,
            implied,
            wd.clamp_m,
            wd.wall_threshold_fp,
            wd.observed_fp,
        );
        // Two coverage floors on purpose. CONFIRMING needs the strict one
        // (relocalize_confirm_min_fraction): through the ToF keyhole a thin
        // wedge aliases, so agreement on an eighth of the beams is a
        // coincidence. REFUTING only needs the watchdog's floor: the
        // measured kidnap judged 12 % of its beams and contradicted on all
        // of them — a verdict of "cannot judge" there let the give-up
        // escape resume tracking at the kidnapped pose.
        let strong = a.n_observed >= wd.min_observed_beams
            && a.n_observed as f32 >= self.cfg.relocalize_confirm_min_fraction * a.n_beams as f32;
        let weak = a.n_observed >= wd.min_observed_beams
            && a.n_observed as f32 >= wd.min_observed_fraction * a.n_beams as f32;
        let verdict = if strong && a.mean_residual_m <= self.cfg.relocalize_confirm_max_residual_m {
            Verdict::Confirmed(implied, a.mean_residual_m)
        } else if strong || (weak && a.mean_residual_m > wd.max_mean_residual_m) {
            Verdict::Refuted
        } else if weak {
            // Judged, and the judgement fell between agreement and
            // contradiction: evidence exists but is ambiguous. Keep the
            // candidate and keep searching — but this window must not
            // count toward the give-up escape, whose premise is that the
            // map could not judge the pose AT ALL.
            Verdict::Ambiguous
        } else {
            Verdict::Unjudgeable
        };
        (implied, verdict)
    }

    /// Does this window refute the pose odometry carried while lost —
    /// `Some(true)` when it does and no pose a tracking match away is
    /// confirmed instead, `Some(false)` when it does not, `None` when the
    /// window cannot judge it.
    fn carried_pose_refuted(&self, grid: &mut OccupancyGrid, composite: &Scan, now: Pose2) -> Option<bool> {
        match self.check_candidate(grid, composite, now, now, now).1 {
            Verdict::Refuted => {
                let near = rescue_match(grid, composite, now)
                    .is_some_and(|p| matches!(self.check_candidate(grid, composite, p, now, now).1, Verdict::Confirmed(..)));
                Some(!near)
            }
            Verdict::Unjudgeable => None,
            Verdict::Confirmed(..) | Verdict::Ambiguous => Some(false),
        }
    }

    /// The judge for a pose that is NOT trusted: by endpoints. Along the
    /// ray (`relocalize::score_pose_rays`, `MAPLOC_RAY_JUDGE=1`, removed
    /// 2026-09-30) was measured off (2026-09-15): on the two boot
    /// recordings against run 71's map it turned one wrong fix right
    /// (1788872069) and one right fix wrong (1788929139, the kitchen alias
    /// at 57 s) — a true pose in a map with doubled walls has beams that
    /// "cross" a phantom wall, and the judge refuses the truth until an
    /// alias that crosses nothing comes along. The test is right in
    /// principle and needs a tolerance for the map's own noise before it
    /// can be the default.
    fn judge_untrusted(
        &self,
        grid: &mut OccupancyGrid,
        scan: &Scan,
        pose: Pose2,
        clamp_m: f32,
        wall_threshold_fp: i16,
        observed_fp: i16,
    ) -> crate::relocalize::PoseAgreement {
        score_pose(grid, scan, pose, clamp_m, wall_threshold_fp, observed_fp)
    }

    /// Localize only, and localised: the map is frozen once the pose is
    /// tracked on it — while lost or searching the mapper works as in
    /// mapping, so the boot search confirms the way it always did (a
    /// frozen search aliased 110° on explmap1, 2026-09-16).
    /// Freeze the map, or thaw it, at run time: frozen, nothing inks and
    /// the pose is corrected against the map as it is (see `frozen`).
    pub fn set_frozen(&mut self, on: bool) {
        self.cfg.frozen = on;
    }
    /// Whether the map is set frozen (whatever the pose).
    pub fn frozen_set(&self) -> bool {
        self.cfg.frozen
    }
    fn frozen(&self) -> bool {
        self.cfg.frozen && !self.lost
    }
    /// The tracking's configuration at `pose` on this map: a frozen one has
    /// its own bar on where a correction ends (see `frozen_residual_bar`),
    /// once the body has walked `FROZEN_FIX_AFTER_M` from the last correction.
    /// Before that a window is the same scene seen again, and along a wall
    /// the scene barely pins, corrections under the wider bar add up: 0.18 m
    /// walked in a five-minute stand where the inked bar holds it to 0.03
    /// (`a_long_stand_does_not_walk_the_pose_along_a_wall`).
    fn tracking_cfg(&self, pose: Pose2) -> TrackingConfig {
        let mut cfg = self.cfg.tracking;
        // Experiment knobs (real-data tracking, 2026-11-19).
        let envf = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<f32>().ok());
        // The bar from this house's own noise floor: a quantile of the
        // residuals the tracking's match has reached lately, never under
        // the configured bar (the twin's 2 cm sits at its own 25th centile;
        // a real ToF room's at 3.8 cm, where 2 cm refused 46 of 47).
        if let Some(q) = envf("MAPLOC_TRACK_ADAPT_Q")
            && self.track_after.len() >= 8
        {
            let mut v: Vec<f32> = self.track_after.iter().copied().collect();
            v.sort_by(f32::total_cmp);
            let at = v[((v.len() - 1) as f32 * q).round() as usize];
            let cap = envf("MAPLOC_TRACK_ADAPT_CAP").unwrap_or(0.06);
            cfg.max_residual_after_m = cfg.max_residual_after_m.max(at.min(cap));
        }
        if let Some(v) = envf("MAPLOC_TRACK_MAX_AFTER") {
            cfg.max_residual_after_m = v;
        }
        if let Some(v) = envf("MAPLOC_TRACK_MIN_GAIN") {
            cfg.min_improvement = v;
        }
        if let Some(v) = envf("MAPLOC_TRACK_MIN_BEAMS") {
            cfg.min_observed_beams = v as u32;
        }
        if let Some(v) = envf("MAPLOC_TRACK_MIN_FRAC") {
            cfg.min_observed_fraction = v;
        }
        let walked = self.last_fix.is_none_or(|f| (pose.0 - f.0).hypot(pose.1 - f.1) >= FROZEN_FIX_AFTER_M);
        if self.cfg.frozen && walked {
            cfg.max_residual_after_m = frozen_residual_bar();
        }
        cfg
    }

    fn ink(&mut self, pose: Pose2, composite: &Scan) {
        self.windows += 1;
        // The configuration's, not `frozen()`: the window that confirms a
        // pose, inked from `resume_at` while still lost, is no exception.
        if self.cfg.frozen {
            return;
        }
        self.slam
            .integrate_weighted(pose, composite, self.cfg.window_ink_passes.max(1));
    }
}

/// Match `composite` (body frame, taken at `pose`) against `grid` from
/// `pose`, its Gaussian prior on `prior`; return the BODY-FRAME delta to
/// apply, the residual before and after, and the beams used — or `None`
/// when the match is not to be trusted. See [`TrackingConfig`].
/// The watchdog's rescue match (see `watchdog_rescue`): a scan match from
/// the carried pose with a prior wide enough for the drift the tracking's
/// own could not take (0.30 m, 0.20 rad, 0.02 m residual after — built for
/// the small corrections of every window), its result kept only within
/// [`RESCUE_MAX_M`] and [`RESCUE_MAX_RAD`]: a correction, not a search.
fn rescue_match(grid: &mut OccupancyGrid, composite: &Scan, pose: Pose2) -> Option<Pose2> {
    let probe = composite.decimated(512);
    let sm = ScanMatchConfig { prior_sigma_xy: 0.30, prior_sigma_yaw: 0.25, occ_threshold_fp: 150, ..ScanMatchConfig::default() };
    let r = match_scan(grid, &probe, pose, Some(pose), &sm);
    if !r.residual_m.is_finite() {
        return None;
    }
    let (dx, dy, dyaw) = (r.pose.0 - pose.0, r.pose.1 - pose.1, wrap_pi(r.pose.2 - pose.2));
    ((dx * dx + dy * dy).sqrt() <= RESCUE_MAX_M && dyaw.abs() <= RESCUE_MAX_RAD).then_some(r.pose)
}

/// The rescue's largest correction.
const RESCUE_MAX_M: f32 = 0.40;
const RESCUE_MAX_RAD: f32 = 0.30;

thread_local! {
    /// The last tracking match's residual after, when the match had beams
    /// enough to judge (experiment plumbing for `MAPLOC_TRACK_ADAPT_Q`).
    static LAST_AFTER: std::cell::Cell<f32> = const { std::cell::Cell::new(f32::NAN) };
}

const TRACK_AFTER_KEEP: usize = 40;

fn track_dbg(why: &str, seed: &crate::scan_matcher::ScanMatchResult, r: &crate::scan_matcher::ScanMatchResult) {
    if std::env::var_os("MAPLOC_TRACK_DEBUG").is_some() {
        eprintln!(
            "track {why} seed {:.4} after {:.4} obs {}/{} used {} d ({:.3},{:.3},{:.1}°)",
            seed.residual_m, r.residual_m, r.n_beams_observed, r.n_beams_valid, r.n_beams_used,
            r.pose.0 - seed.pose.0, r.pose.1 - seed.pose.1, wrap_pi(r.pose.2 - seed.pose.2).to_degrees()
        );
    }
}

fn tracking_correction(
    grid: &mut OccupancyGrid,
    composite: &Scan,
    pose: Pose2,
    prior: Pose2,
    cfg: &TrackingConfig,
) -> Option<(Pose2, f32, f32, u32)> {
    let probe = composite.decimated(512);
    let sm = ScanMatchConfig {
        prior_sigma_xy: cfg.prior_sigma_xy,
        prior_sigma_yaw: cfg.prior_sigma_yaw,
        // The watchdog's wall definition, so the grid's single-slot
        // distance-field cache is shared instead of rebuilt per window.
        occ_threshold_fp: 150,
        ..ScanMatchConfig::default()
    };
    // Residual at the tracked pose itself: the bar the match must clear.
    let at_seed = match_scan(
        grid,
        &probe,
        pose,
        Some(pose),
        &ScanMatchConfig { max_iters: 0, ..sm },
    );
    let r = match_scan(grid, &probe, pose, Some(prior), &sm);
    if !r.residual_m.is_finite()
        || r.n_beams_observed < cfg.min_observed_beams
        || (r.n_beams_observed as f32) < cfg.min_observed_fraction * r.n_beams_valid as f32
        || r.n_beams_used < cfg.min_observed_beams
    {
        track_dbg("beams", &at_seed, &r);
        return None;
    }
    LAST_AFTER.with(|c| c.set(r.residual_m));
    if at_seed.residual_m.is_finite() && r.residual_m > cfg.min_improvement * at_seed.residual_m {
        track_dbg("gain", &at_seed, &r);
        return None;
    }
    if !at_seed.residual_m.is_finite() || at_seed.residual_m < cfg.min_residual_before_m {
        return None;
    }
    // And it must land somewhere the map and the sensor actually agree.
    if cfg.max_residual_after_m > 0.0 && r.residual_m > cfg.max_residual_after_m {
        track_dbg("after", &at_seed, &r);
        return None;
    }
    track_dbg("ok", &at_seed, &r);
    LAST_AFTER.with(|c| c.set(r.residual_m));
    // Map-frame correction, then projected onto the constrained directions.
    let (mut dx, mut dy) = (r.pose.0 - pose.0, r.pose.1 - pose.1);
    let mut dyaw = wrap_pi(r.pose.2 - pose.2);
    let h = r.hessian;
    // Eigen-decomposition of the translational 2x2 block.
    let (a, b, c) = (h[0][0], h[0][1], h[1][1]);
    let tr = a + c;
    let det = a * c - b * b;
    let disc = ((tr * tr / 4.0) - det).max(0.0).sqrt();
    let (l_max, l_min) = (tr / 2.0 + disc, tr / 2.0 - disc);
    if l_max <= 0.0 {
        return None;
    }
    if l_min < cfg.min_conditioning * l_max {
        // Weak eigenvector: for a symmetric 2x2, (b, l_min - a) or (l_min - c, b).
        let (vx, vy) = if b.abs() > 1e-9 {
            (b, l_min - a)
        } else if a <= c {
            (1.0, 0.0)
        } else {
            (0.0, 1.0)
        };
        let n = (vx * vx + vy * vy).sqrt().max(1e-9);
        let (vx, vy) = (vx / n, vy / n);
        let along = dx * vx + dy * vy;
        dx -= along * vx;
        dy -= along * vy;
    }
    // Yaw stiffness relative to translation (per-beam lever arms are ~1 m,
    // so the units are comparable).
    if h[2][2] < cfg.min_yaw_stiffness * l_max {
        dyaw = 0.0;
    }
    if dx.hypot(dy) > cfg.max_correction_m || dyaw.abs() > cfg.max_correction_rad {
        return None;
    }
    if dx.hypot(dy) < 1e-4 && dyaw.abs() < 1e-4 {
        return None;
    }
    // Back to a body-frame delta at `pose`: pose ⊕ delta = (pose.xy + d, pose.yaw + dyaw).
    let (cy, sy) = (pose.2.cos(), pose.2.sin());
    let delta = (cy * dx + sy * dy, -sy * dx + cy * dy, dyaw);
    Some((delta, at_seed.residual_m, r.residual_m, r.n_beams_used))
}

/// A window judged at `pose` against `grid`: the information it carries
/// about the pose (see [`crate::uncertainty::window_information`]), its
/// per-beam residual there, and how many beams the map could judge.
/// Evaluated, not optimized: the pose is whatever the tracking made of it.
struct WindowAtPose {
    info: Option<crate::uncertainty::Cov3>,
    residual_m: f32,
    n_used: u32,
}

fn window_at_pose(grid: &mut OccupancyGrid, composite: &Scan, pose: Pose2, cfg: &crate::uncertainty::UncertaintyConfig) -> WindowAtPose {
    let probe = composite.decimated(512);
    let at = match_scan(
        grid,
        &probe,
        pose,
        None,
        // The watchdog's wall definition: the distance-field cache is shared.
        &ScanMatchConfig { max_iters: 0, occ_threshold_fp: 150, ..ScanMatchConfig::default() },
    );
    WindowAtPose {
        info: crate::uncertainty::window_information(&at.hessian, at.residual_m, at.n_beams_used, cfg),
        residual_m: at.residual_m,
        n_used: at.n_beams_used,
    }
}

fn window_information_at(
    grid: &mut OccupancyGrid,
    composite: &Scan,
    pose: Pose2,
    cfg: &crate::uncertainty::UncertaintyConfig,
) -> Option<crate::uncertainty::Cov3> {
    window_at_pose(grid, composite, pose, cfg).info
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pipeline::{Slam, SlamConfig};

    /// What the sensor sees standing at `pose` (the robot's TRUE pose) in
    /// a rectangular room (walls at x = ±1.5, y = ±1.1): body-frame
    /// angles, true ranges. Rectangular on purpose — a square room is
    /// 90°-symmetric and a relocalizer handed one is *entitled* to pick a
    /// rotated pose.
    /// Where the mapper paints them is its own business — that gap is what
    /// the kidnap test exercises.
    /// A wall segment inside the room: `x = c` for `y ∈ span`, or `y = c`
    /// for `x ∈ span`.
    enum Seg {
        AtX(f32, (f32, f32)),
        AtY(f32, (f32, f32)),
    }

    /// A 360° scan of the 3.0 × 2.2 m room from `pose`, with these
    /// segments standing in it.
    fn scan_of(pose: Pose2, segs: &[Seg]) -> Scan {
        let mut angles = Vec::new();
        let mut ranges = Vec::new();
        for k in 0..240 {
            let a = -std::f32::consts::PI + k as f32 * (2.0 * std::f32::consts::PI / 240.0);
            let (dx, dy) = ((pose.2 + a).cos(), (pose.2 + a).sin());
            let tx = if dx > 1e-6 {
                (1.5 - pose.0) / dx
            } else if dx < -1e-6 {
                (-1.5 - pose.0) / dx
            } else {
                f32::INFINITY
            };
            let ty = if dy > 1e-6 {
                (1.1 - pose.1) / dy
            } else if dy < -1e-6 {
                (-1.1 - pose.1) / dy
            } else {
                f32::INFINITY
            };
            let mut r = tx.min(ty);
            for seg in segs {
                match *seg {
                    Seg::AtX(c, (lo, hi)) if dx.abs() > 1e-6 => {
                        let td = (c - pose.0) / dx;
                        if td > 0.0 && (lo..=hi).contains(&(pose.1 + td * dy)) {
                            r = r.min(td);
                        }
                    }
                    Seg::AtY(c, (lo, hi)) if dy.abs() > 1e-6 => {
                        let td = (c - pose.1) / dy;
                        if td > 0.0 && (lo..=hi).contains(&(pose.0 + td * dx)) {
                            r = r.min(td);
                        }
                    }
                    _ => {}
                }
            }
            if r.is_finite() && r < 1.9 {
                angles.push(a);
                ranges.push(r);
            }
        }
        Scan::from_polar(&angles, &ranges, (0.0, 0.0), 1e-3)
    }

    /// A head's fan of beams from `pose` onto one long wall (y = 1.2, x in
    /// [-6, 6]) with a jamb against it (x = 0.5, y in [0.6, 1.2]), and nothing
    /// else within range. Along the wall the jamb alone says where the
    /// robot is: a few beams of the fan.
    fn long_wall_scan(pose: Pose2) -> Scan {
        let (mut angles, mut ranges) = (Vec::new(), Vec::new());
        for k in 0..96 {
            let a = -0.6 + k as f32 * (1.2 / 95.0);
            let (dx, dy) = ((pose.2 + a).cos(), (pose.2 + a).sin());
            let mut r = f32::INFINITY;
            if dy > 1e-3 {
                let t = (1.2 - pose.1) / dy;
                if (-6.0..=6.0).contains(&(pose.0 + t * dx)) {
                    r = t;
                }
            }
            if dx.abs() > 1e-3 {
                let t = (0.5 - pose.0) / dx;
                if t > 0.0 && (0.6..=1.2).contains(&(pose.1 + t * dy)) {
                    r = r.min(t);
                }
            }
            if r < 3.5 {
                angles.push(a);
                ranges.push(r);
            }
        }
        Scan::from_polar(&angles, &ranges, (0.0, 0.0), 1e-3)
    }

    /// A long stand in front of a long wall must not walk the pose along
    /// it. The windows of one stand are the same scene seen again, not new
    /// evidence: here each, matched alone, fits a little further along the
    /// wall than the last (the scan's view drifts 1 mm a second while
    /// odometry stands), the way the twin's duck, standing fourteen minutes
    /// before a single wall, had its pose walked 1.56 m along it by 132
    /// corrections of a centimetre each (casa_grande, 2026-10-01). Matched
    /// against the stand's own start, they cannot add up.
    #[test]
    fn a_long_stand_does_not_walk_the_pose_along_a_wall() {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let up = std::f32::consts::FRAC_PI_2;
        // Map the wall from five stands, half a metre apart.
        let mut t = 0.0;
        for (i, x) in [-1.0_f32, -0.5, 0.0, 0.5, 1.0].into_iter().enumerate() {
            if i > 0 {
                t = walk_in(&mut mapper, t, (x - 0.5, 0.0, up), (x, 0.0, up), 2.0, &mut notes, long_wall_scan);
            }
            t = drive_in(&mut mapper, t, (x, 0.0, up), 8.0, &mut notes, long_wall_scan);
        }
        t = walk_in(&mut mapper, t, (1.0, 0.0, up), (0.0, 0.0, up), 2.0, &mut notes, long_wall_scan);
        mapper.set_frozen(true);
        // Stand five minutes at the origin.
        let at = mapper.slam().tracked();
        let (t0, mut next) = (t, t);
        let (mut corrections, mut worst) = (0, 0.0_f32);
        while t < t0 + 300.0 {
            notes.clear();
            mapper.observe(t, MapperSample { odom: (0.0, 0.0, up), moving: false, sitting: false, fallen: false }, &mut notes);
            if t >= next {
                mapper.frame(t, long_wall_scan((0.001 * (t - t0), 0.0, up)));
                next += 1.0 / 15.0;
            }
            corrections += notes.iter().filter(|n| matches!(n, Note::TrackingCorrected { .. })).count();
            let p = mapper.slam().tracked();
            worst = worst.max((p.0 - at.0).hypot(p.1 - at.1));
            t += 0.02;
        }
        assert!(mapper.tracking());
        assert!(corrections > 0, "the windows must have asked for something");
        assert!(worst < 0.10, "the stand walked the pose {worst:.3} m");
    }

    /// The room with a half-divider at x = 0.3, y ∈ [-1.1, 0], which
    /// breaks the rectangle's remaining 180° symmetry.
    fn room_scan(pose: Pose2) -> Scan {
        scan_of(pose, &[Seg::AtX(0.3, (-1.1, 0.0))])
    }

    /// Mapped from three stands in the lumpy room, then fallen at the last.
    fn fallen_in_lumpy_room() -> (Mapper, Vec<Note>, f32) {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let mut t = drive_in(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes, lumpy_room_scan);
        t = drive_in(&mut mapper, t, (0.9, -0.6, -1.2), 8.0, &mut notes, lumpy_room_scan);
        t = drive_in(&mut mapper, t, (-0.9, 0.4, 2.0), 8.0, &mut notes, lumpy_room_scan);
        assert!(mapper.tracking());
        for _ in 0..50 {
            let sample = MapperSample { odom: (-0.9, 0.4, 2.0), moving: false, sitting: false, fallen: true };
            mapper.observe(t, sample, &mut notes);
            t += 0.02;
        }
        notes.clear();
        (mapper, notes, t)
    }

    /// On its feet at `at`, odometry still saying `odom`.
    fn stand_after_fall(mapper: &mut Mapper, t0: f32, at: Pose2, odom: Pose2, secs: f32, notes: &mut Vec<Note>) {
        let (mut t, mut next) = (t0, t0);
        while t < t0 + secs {
            mapper.observe(t, MapperSample { odom, moving: false, sitting: false, fallen: false }, notes);
            if t >= next {
                mapper.frame(t, lumpy_room_scan(at));
                next += 1.0 / 15.0;
            }
            t += 0.02;
        }
    }

    /// The same room with a shelf along the north wall's east half. The
    /// half-divider alone is a few beams out of 240: the mirror image
    /// of the room scores within a hair of the truth on it, and a test
    /// about telling the two apart needs a room in which walking tells
    /// them apart.
    fn lumpy_room_scan(pose: Pose2) -> Scan {
        scan_of(
            pose,
            &[Seg::AtX(0.3, (-1.1, 0.0)), Seg::AtY(0.6, (0.6, 1.5))],
        )
    }

    fn drive(
        mapper: &mut Mapper,
        t0: f32,
        pose: Pose2,
        seconds: f32,
        notes: &mut Vec<Note>,
    ) -> f32 {
        drive_in(mapper, t0, pose, seconds, notes, room_scan)
    }

    /// Walk from `from` to `to` over `seconds` — odometry interpolated,
    /// `moving` set, frames still arriving — so the still window before
    /// the walk closes cleanly instead of straddling a teleport.
    fn walk_in(
        mapper: &mut Mapper,
        t0: f32,
        from: Pose2,
        to: Pose2,
        seconds: f32,
        notes: &mut Vec<Note>,
        scan: fn(Pose2) -> Scan,
    ) -> f32 {
        let mut t = t0;
        let end = t0 + seconds;
        let mut next_frame = t0;
        while t < end {
            let f = ((t - t0) / seconds).clamp(0.0, 1.0);
            let pose = (
                from.0 + f * (to.0 - from.0),
                from.1 + f * (to.1 - from.1),
                wrap_pi(from.2 + f * wrap_pi(to.2 - from.2)),
            );
            mapper.observe(
                t,
                MapperSample {
                    odom: pose,
                    moving: true,
                    sitting: false,
                    fallen: false,
                },
                notes,
            );
            if t >= next_frame {
                mapper.frame(t, scan(pose));
                next_frame += 1.0 / 15.0;
            }
            t += 0.02;
        }
        t
    }

    fn drive_in(
        mapper: &mut Mapper,
        t0: f32,
        pose: Pose2,
        seconds: f32,
        notes: &mut Vec<Note>,
        scan: fn(Pose2) -> Scan,
    ) -> f32 {
        // 50 Hz odometry, 15 Hz frames, robot standing at `pose`.
        let mut t = t0;
        let end = t0 + seconds;
        let mut next_frame = t0;
        while t < end {
            mapper.observe(
                t,
                MapperSample {
                    odom: pose,
                    moving: false,
                    sitting: false,
                    fallen: false,
                },
                notes,
            );
            if t >= next_frame {
                mapper.frame(t, scan(pose));
                next_frame += 1.0 / 15.0;
            }
            t += 0.02;
        }
        t
    }

    /// The whole point of the machine: a kidnap (scans that contradict the
    /// map) flips tracking to lost, nothing inks, and a good window
    /// relocalizes back to the true pose.
    #[test]
    fn a_kidnapped_mapper_stops_relocates_and_resumes() {
        // A sit searching the whole map (the carry nobody saw a hand in is
        // the next test's).
        let cfg = MapperConfig { sit_near: false, ..MapperConfig::default() };
        let mut mapper = Mapper::new(cfg, Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();

        // Build a map from two stands — a second viewpoint fills the
        // divider's occlusion shadow, exactly like a real mapping lap
        // does; a single-viewpoint map penalizes the true post-kidnap
        // pose for beams into the territory only the kidnapper's side of
        // the room can see.
        let mut t = drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        t = drive(&mut mapper, t, (0.9, -0.6, -1.2), 8.0, &mut notes);
        assert!(mapper.windows() >= 2, "the stands must have inked windows");
        assert!(mapper.tracking());

        // The carry: the robot is SAT, carried, and stood back up — the
        // sit arms pose suspicion, which is the kidnap signal geometry
        // cannot fake through the ToF keyhole.
        for _ in 0..50 {
            mapper.observe(
                t,
                MapperSample {
                    odom: (0.0, 0.0, 0.0),
                    moving: false,
                    sitting: true,
                    fallen: false,
                },
                &mut notes,
            );
            t += 0.02;
        }
        assert!(!mapper.tracking(), "a sit must make the pose suspect");

        // Kidnap: odometry still reads the origin, but the robot now really
        // stands at (0.8, 0.5, 0.9) — its scans are the room seen from
        // there, expressed in the body frame odometry believes in. The
        // gyro saw the turn (the heading odometry carries), the position
        // nobody saw.
        let truth = (0.8, 0.5, 0.9);
        let mut next_frame = t;
        let end = t + 20.0;
        let mut relocalized = None;
        while t < end {
            mapper.observe(
                t,
                MapperSample {
                    odom: (0.0, 0.0, truth.2),
                    moving: false,
                    sitting: false,
                    fallen: false,
                },
                &mut notes,
            );
            if t >= next_frame {
                mapper.frame(t, room_scan(truth));
                next_frame += 1.0 / 15.0;
            }
            for note in notes.drain(..) {
                if let Note::Relocalized { pose, .. } = note {
                    relocalized = Some(pose);
                }
            }
            if relocalized.is_some() {
                break;
            }
            t += 0.02;
        }

        let pose = relocalized.expect("the mapper must relocalize after a kidnap");
        let err = (pose.0 - truth.0).hypot(pose.1 - truth.1);
        assert!(err < 0.25, "relocalized {pose:?}, truth {truth:?}");
        assert!(wrap_pi(pose.2 - truth.2).abs() < 0.3);
        assert!(mapper.tracking());
    }

    /// A sit with no hand seen keeps the search near the carried pose: a
    /// carry it cannot see is not taken for a pose far off, and the windows
    /// that refute the carried pose widen the search, as after a fall.
    #[test]
    fn a_sit_holds_the_search_near_until_the_windows_refute_it() {
        let cfg = MapperConfig { sit_near: true, ..MapperConfig::default() };
        let mut mapper = Mapper::new(cfg, Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let mut t = drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        t = drive(&mut mapper, t, (0.9, -0.6, -1.2), 8.0, &mut notes);
        assert!(mapper.tracking());
        for _ in 0..50 {
            mapper.observe(t, MapperSample { odom: (0.0, 0.0, 0.0), moving: false, sitting: true, fallen: false }, &mut notes);
            t += 0.02;
        }
        assert!(!mapper.tracking(), "a sit must make the pose suspect");
        notes.clear();
        let truth = (0.8, 0.5, 0.9);
        let mut next_frame = t;
        let (mut far, mut widened) = (false, false);
        let end = t + 40.0;
        while t < end {
            mapper.observe(t, MapperSample { odom: (0.0, 0.0, 0.0), moving: false, sitting: false, fallen: false }, &mut notes);
            if t >= next_frame {
                mapper.frame(t, room_scan(truth));
                next_frame += 1.0 / 15.0;
            }
            for note in notes.drain(..) {
                match note {
                    Note::Relocalized { pose, .. } if pose.0.hypot(pose.1) > 0.5 => far = true,
                    Note::SearchWidened => widened = true,
                    _ => {}
                }
            }
            t += 0.02;
        }
        assert!(!far, "a sit's search took a pose far from the carried one, standing");
        assert!(widened, "the windows refuting the carried pose must widen the search");
    }

    /// A mapper on the room's map, mapped from two stands, the duck back at
    /// the origin and standing; watches every 20 s to keep the tests short.
    fn mapped_room() -> (Mapper, f32, Vec<Note>) {
        mapped_room_with(MapperConfig::default())
    }

    fn mapped_room_with(cfg: MapperConfig) -> (Mapper, f32, Vec<Note>) {
        let cfg = MapperConfig { rest: RestConfig { watch_every_s: 20.0, ..cfg.rest }, ..cfg };
        let mut mapper = Mapper::new(cfg, Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let mut t = drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        t = walk_in(&mut mapper, t, (0.0, 0.0, 0.0), (0.9, -0.6, -1.2), 2.0, &mut notes, room_scan);
        t = drive(&mut mapper, t, (0.9, -0.6, -1.2), 8.0, &mut notes);
        t = walk_in(&mut mapper, t, (0.9, -0.6, -1.2), (0.0, 0.0, 0.0), 2.0, &mut notes, room_scan);
        assert!(mapper.tracking());
        notes.clear();
        (mapper, t, notes)
    }

    /// Stand at `odom` (odometry) while the sensor sees the room from
    /// `truth`, for `for_s`; true if `stop` said so first.
    #[allow(clippy::too_many_arguments)]
    fn stand_until(
        mapper: &mut Mapper,
        t: &mut f32,
        for_s: f32,
        odom: impl Fn(f32) -> Pose2,
        truth: impl Fn(f32) -> Pose2,
        notes: &mut Vec<Note>,
        stop: impl Fn(&Mapper, &[Note]) -> bool,
    ) -> bool {
        let (mut next_frame, until) = (*t, *t + for_s);
        while *t < until {
            mapper.observe(*t, MapperSample { odom: odom(*t), moving: false, sitting: false, fallen: false }, notes);
            if *t >= next_frame {
                mapper.frame(*t, room_scan(truth(*t)));
                next_frame += 1.0 / 15.0;
            }
            if stop(mapper, notes) {
                return true;
            }
            *t += 0.02;
        }
        false
    }

    /// A long idle stand rests: after a minute still no window corrects the
    /// pose or inks, odometry alone carries it — a body turning slowly in
    /// place, below the still test's bar, is followed — and a watch judges a
    /// window against the map every so often. A job wakes it, and motion.
    #[test]
    fn a_long_idle_stand_rests_and_a_job_or_motion_wakes_it() {
        let (mut mapper, mut t, mut notes) = mapped_room();
        let t0 = t;
        // Turning 0.1°/s in place, as the twin's standing duck does.
        let turn = |t: f32| (0.0, 0.0, (t - t0) * 0.1_f32.to_radians());
        let rested = stand_until(&mut mapper, &mut t, 75.0, turn, turn, &mut notes, |m, _| m.resting());
        assert!(rested, "a minute still and no job: the mapper rests");
        assert!(t - t0 >= 59.0 && t - t0 < 62.0, "rested after {:.1} s", t - t0);
        let windows = mapper.windows();
        notes.clear();
        let mut seen = Vec::new();
        let left = t0 + 200.0 - t;
        stand_until(&mut mapper, &mut t, left, turn, turn, &mut notes, |_, _| false);
        seen.append(&mut notes);
        assert!(mapper.resting(), "{seen:?}");
        assert_eq!(mapper.windows(), windows, "nothing integrates at rest");
        assert!(!seen.iter().any(|n| matches!(n, Note::TrackingCorrected { .. } | Note::WindowIntegrated { .. })));
        let watches: Vec<RestWatch> = seen.iter().filter_map(|n| if let Note::RestWatched(w) = n { Some(*w) } else { None }).collect();
        assert!(watches.len() >= 5, "a watch every 20 s: {}", watches.len());
        assert!(watches.iter().all(|w| w.verdict == Watch::Agrees), "{watches:?}");
        // The pose followed odometry's turn: 200 s at 0.1°/s.
        let p = mapper.slam().tracked();
        assert!((p.2 - turn(t).2).abs() < 0.01, "yaw {:.3} against odometry's {:.3}", p.2, turn(t).2);
        assert!(p.0.hypot(p.1) < 0.05);
        // A job wakes it; the stand goes on, its windows correct again, and
        // with the job still running it does not rest again.
        mapper.set_engaged(true);
        let woke = stand_until(&mut mapper, &mut t, 1.0, turn, turn, &mut notes, |m, _| !m.resting());
        assert!(woke);
        assert!(notes.iter().any(|n| matches!(n, Note::RestEnded { why: "job", .. })), "{notes:?}");
        stand_until(&mut mapper, &mut t, 90.0, turn, turn, &mut notes, |_, _| false);
        assert!(!mapper.resting(), "a job keeps it awake");
        assert!(mapper.windows() > windows, "the windows are back");
        // The job done, a minute more and it rests again; then motion wakes it.
        mapper.set_engaged(false);
        assert!(stand_until(&mut mapper, &mut t, 70.0, turn, turn, &mut notes, |m, _| m.resting()));
        notes.clear();
        let from = turn(t);
        walk_in(&mut mapper, t, from, (0.3, 0.0, from.2), 1.0, &mut notes, room_scan);
        assert!(!mapper.resting());
        assert!(notes.iter().any(|n| matches!(n, Note::RestEnded { why: "motion", .. })), "{notes:?}");
    }

    /// The wake is immediate. A job: the host's word reaches the mapper on
    /// the tick the job began, before its first command can move the body —
    /// so the rest is over on the first sample that carries it, even one
    /// already walking. A push nobody commanded: on the first tick odometry
    /// leaves the still bar (1 cm or 0.05 rad within half a second). Either
    /// way the next stand's windows correct and integrate as ever.
    #[test]
    fn a_job_or_a_push_ends_the_rest_on_its_first_tick() {
        let (mut mapper, mut t, mut notes) = mapped_room();
        let here = |_: f32| (0.0, 0.0, 0.0);
        assert!(stand_until(&mut mapper, &mut t, 75.0, here, here, &mut notes, |m, _| m.resting()));
        // The job is started and its first command is already on the wire:
        // the first sample the mapper sees reads `moving`.
        notes.clear();
        mapper.set_engaged(true);
        mapper.observe(t, MapperSample { odom: here(t), moving: true, sitting: false, fallen: false }, &mut notes);
        assert!(!mapper.resting(), "over on the job's first tick");
        assert!(notes.iter().any(|n| matches!(n, Note::RestEnded { why: "job", .. })), "{notes:?}");
        t += 0.02;
        // Back to rest, the job done.
        mapper.set_engaged(false);
        assert!(stand_until(&mut mapper, &mut t, 75.0, here, here, &mut notes, |m, _| m.resting()));
        // Pushed: 2 cm in 0.1 s, `moving` never set.
        notes.clear();
        let (t0, mut woke_at) = (t, None);
        let pushed = |t: f32| (((t - t0) * 0.2).min(0.02), 0.0, 0.0);
        while t < t0 + 0.5 && woke_at.is_none() {
            mapper.observe(t, MapperSample { odom: pushed(t), moving: false, sitting: false, fallen: false }, &mut notes);
            if !mapper.resting() {
                woke_at = Some(t - t0);
            }
            t += 0.02;
        }
        let woke_at = woke_at.expect("a push wakes the rest");
        assert!(woke_at <= 0.1, "woke {woke_at:.2} s after the push began");
        assert!(notes.iter().any(|n| matches!(n, Note::RestEnded { why: "pushed", .. })), "{notes:?}");
        // The next stand integrates and is judged as any stand's: a nudge
        // leaves the pose trusted.
        let windows = mapper.windows();
        let there = |_: f32| (0.02, 0.0, 0.0);
        stand_until(&mut mapper, &mut t, 8.0, there, there, &mut notes, |_, _| false);
        assert!(mapper.windows() > windows, "windows integrate again after the wake");
        assert!(mapper.tracking() && !mapper.untrusted());
        // Rested again, then turned 0.4 rad by a hand: no nudge.
        assert!(stand_until(&mut mapper, &mut t, 75.0, there, there, &mut notes, |m, _| m.resting()));
        notes.clear();
        let t0 = t;
        let turned = |t: f32| (0.02, 0.0, ((t - t0) * 4.0).min(0.4));
        while t < t0 + 0.5 {
            mapper.observe(t, MapperSample { odom: turned(t), moving: false, sitting: false, fallen: false }, &mut notes);
            t += 0.02;
        }
        assert!(mapper.untrusted() && !mapper.tracking(), "{notes:?}");
        assert!(notes.iter().any(|n| matches!(n, Note::Untrusted)));
    }

    /// A duck carried while it rests feels nothing odometry can tell: the
    /// watch sees the map contradict the carried pose, asks the next window
    /// at once, and two in a row make the pose untrusted. No job asks, and
    /// the search runs all the same (`MAPLOC_UNTRUSTED_WALK_SEARCH=2`, the
    /// default): the legs stay still — the duck does not wander — the
    /// windows come from where it stands, and the search is the boot's:
    /// here the duck was set back where it stood, and "not moved", its
    /// first hypothesis, is confirmed.
    #[test]
    fn a_carry_at_rest_is_untrusted_then_searched_for_with_no_job() {
        let (mut mapper, mut t, mut notes) = mapped_room();
        older_searches(&mut mapper);
        let here = |_: f32| (0.0, 0.0, 0.0);
        assert!(stand_until(&mut mapper, &mut t, 75.0, here, here, &mut notes, |m, _| m.resting()));
        stand_until(&mut mapper, &mut t, 25.0, here, here, &mut notes, |_, _| false);
        assert_eq!(mapper.last_watch().map(|w| w.verdict), Some(Watch::Agrees));
        // Carried: odometry still reads the origin.
        let carried = (0.5, 0.3, 0.4);
        notes.clear();
        assert!(stand_until(&mut mapper, &mut t, 30.0, here, |_| carried, &mut notes, |m, _| m.untrusted()), "{notes:?}");
        let verdicts: Vec<Watch> = notes.iter().filter_map(|n| if let Note::RestWatched(w) = n { Some(w.verdict) } else { None }).collect();
        assert_eq!(verdicts, vec![Watch::Contradicts, Watch::Contradicts], "two in a row, the second at once");
        assert!(notes.iter().any(|n| matches!(n, Note::RestEnded { why: "doubt", .. })));
        assert!(!mapper.tracking() && !mapper.resting());
        // No job: searched for at once, and set back where it stood it is
        // found, trusted again, never resumed unverified.
        assert!(mapper.searching() && mapper.wants_frames(t));
        notes.clear();
        let found = stand_until(&mut mapper, &mut t, 60.0, here, here, &mut notes, |m, _| m.tracking());
        assert!(found, "{notes:?}");
        assert!(!mapper.untrusted());
        let p = mapper.slam().tracked();
        assert!(p.0.hypot(p.1) < 0.1, "{p:?}");
        assert!(!notes.iter().any(|n| matches!(n, Note::ResumedUnverified { .. })));
    }

    /// Driven while it rests — Pollen's own teleop through robotd, which
    /// quack-nav does not hear of, or anybody's `robot.move`: the gait
    /// walks it, `moving` is robotd's step label (any client's walking), and
    /// the motion is explained. Two metres walked from the rest wake it as
    /// "motion", never "pushed", never untrusted; the pose follows odometry,
    /// and the windows of the next stand track as ever. The gait's last
    /// settle after the label is back to "stand" (2 cm in 0.3 s) is no
    /// push: the rest was over.
    #[test]
    fn teleop_walking_at_rest_wakes_it_and_the_pose_stays_trusted() {
        let (mut mapper, mut t, mut notes) = mapped_room();
        let here = |_: f32| (0.0, 0.0, 0.0);
        assert!(stand_until(&mut mapper, &mut t, 75.0, here, here, &mut notes, |m, _| m.resting()));
        notes.clear();
        let away = (0.9, -0.6, -1.2);
        t = walk_in(&mut mapper, t, (0.0, 0.0, 0.0), away, 6.0, &mut notes, room_scan);
        t = walk_in(&mut mapper, t, away, (0.0, 0.0, 0.0), 6.0, &mut notes, room_scan);
        // The settle: standing label, the body still coming to rest.
        let t0 = t;
        let settle = move |t: f32| (((t - t0) / 0.3).min(1.0) * 0.02, 0.0, 0.0);
        stand_until(&mut mapper, &mut t, 0.4, settle, settle, &mut notes, |_, _| false);
        assert!(notes.iter().any(|n| matches!(n, Note::RestEnded { why: "motion", .. })), "{notes:?}");
        assert!(!notes.iter().any(|n| matches!(n, Note::Untrusted | Note::RestEnded { why: "pushed" | "lost" | "doubt", .. })), "{notes:?}");
        assert!(!mapper.untrusted() && mapper.tracking());
        let windows = mapper.windows();
        let there = |_: f32| (0.02, 0.0, 0.0);
        stand_until(&mut mapper, &mut t, 10.0, there, there, &mut notes, |_, _| false);
        assert!(mapper.windows() > windows, "the windows track after the drive");
        let p = mapper.slam().tracked();
        assert!((p.0 - 0.02).hypot(p.1) < 0.1, "{p:?}");
        assert!(!mapper.untrusted() && mapper.tracking());
    }

    /// Carried while it rests: odometry jumps — 0.4 m and 0.5 rad in a tick
    /// — with nobody walking it. Not the gait's: untrusted at once.
    #[test]
    fn a_carried_jump_at_rest_is_untrusted() {
        let (mut mapper, mut t, mut notes) = mapped_room();
        let here = |_: f32| (0.0, 0.0, 0.0);
        assert!(stand_until(&mut mapper, &mut t, 75.0, here, here, &mut notes, |m, _| m.resting()));
        notes.clear();
        mapper.observe(t, MapperSample { odom: (0.4, 0.0, 0.5), moving: false, sitting: false, fallen: false }, &mut notes);
        assert!(mapper.untrusted() && !mapper.tracking(), "{notes:?}");
        assert!(notes.iter().any(|n| matches!(n, Note::RestEnded { why: "pushed", .. })));
        assert!(notes.iter().any(|n| matches!(n, Note::Untrusted)));
    }

    /// A frozen map's own bar on where a correction ends: from the start,
    /// and again once the body has walked from the last correction, not
    /// while it stands where that left it. A map still inked keeps its bar.
    #[test]
    fn a_frozen_map_widens_the_bar_only_once_walked() {
        let (mut mapper, _, _) = mapped_room();
        let inked = TrackingConfig::default().max_residual_after_m;
        let bar = |m: &Mapper, x: f32| m.tracking_cfg((x, 0.0, 0.0)).max_residual_after_m;
        assert_eq!(bar(&mapper, 0.0), inked);
        mapper.set_frozen(true);
        assert_eq!(bar(&mapper, 0.0), FROZEN_MAX_RESIDUAL_AFTER_M);
        mapper.last_fix = Some((0.0, 0.0));
        assert_eq!(bar(&mapper, 0.05), inked);
        assert_eq!(bar(&mapper, FROZEN_FIX_AFTER_M), FROZEN_MAX_RESIDUAL_AFTER_M);
    }

    /// Seated while resting: picked up, maybe. Untrusted.
    #[test]
    fn a_sit_at_rest_untrusts_the_pose() {
        let (mut mapper, mut t, mut notes) = mapped_room();
        let here = |_: f32| (0.0, 0.0, 0.0);
        assert!(stand_until(&mut mapper, &mut t, 75.0, here, here, &mut notes, |m, _| m.resting()));
        notes.clear();
        mapper.observe(t, MapperSample { odom: here(t), moving: false, sitting: true, fallen: false }, &mut notes);
        assert!(mapper.untrusted() && !mapper.resting(), "{notes:?}");
    }

    /// A sit the host asked for (`expect_sit`) keeps the pose: no
    /// suspicion, still tracking through it and after it. The next sit,
    /// unasked, is suspect as ever; and a sit asked for that a hand turns
    /// into a carry is believed a carry once held (see `set_held`).
    #[test]
    fn a_sit_the_host_asked_for_keeps_the_pose() {
        let (mut mapper, mut t, mut notes) = mapped_room();
        let here = (0.0, 0.0, 0.0);
        let mut tick = |m: &mut Mapper, t: &mut f32, sitting: bool, notes: &mut Vec<Note>| {
            m.observe(*t, MapperSample { odom: here, moving: false, sitting, fallen: false }, notes);
            *t += 0.02;
        };
        assert!(mapper.tracking() && !mapper.untrusted());
        mapper.expect_sit(t + 5.0);
        notes.clear();
        for _ in 0..150 {
            tick(&mut mapper, &mut t, true, &mut notes);
        }
        assert!(notes.iter().any(|n| matches!(n, Note::CommandedSit)), "{notes:?}");
        assert!(!notes.iter().any(|n| matches!(n, Note::SuspectAfterSit)), "{notes:?}");
        assert!(mapper.tracking() && !mapper.untrusted() && !mapper.lost, "kept while seated");
        for _ in 0..100 {
            tick(&mut mapper, &mut t, false, &mut notes);
        }
        assert!(mapper.tracking() && !mapper.untrusted(), "kept once up");
        // Unasked (the expectation long past): suspect.
        t += 10.0;
        notes.clear();
        tick(&mut mapper, &mut t, true, &mut notes);
        assert!(notes.iter().any(|n| matches!(n, Note::SuspectAfterSit)), "{notes:?}");
        assert!(!mapper.tracking());
    }

    /// A watch the map agrees with only a little way off is a drift: the
    /// rest ends and the stand's windows correct the pose. (This room's
    /// map, inked from two raw stands, fits a scan no better than 2-4 cm:
    /// the tracking's absolute bar is opened to 5 cm for it, here only.)
    #[test]
    fn a_drifted_watch_wakes_the_windows() {
        let mut cfg = MapperConfig::default();
        cfg.tracking.max_residual_after_m = 0.05;
        let (mut mapper, mut t, mut notes) = mapped_room_with(cfg);
        mapper.set_frozen(true);
        let here = |_: f32| (0.0, 0.0, 0.0);
        assert!(stand_until(&mut mapper, &mut t, 75.0, here, here, &mut notes, |m, _| m.resting()));
        // The body slid 12 cm, so slowly odometry did not see it.
        let slid = |_: f32| (0.12, 0.0, 0.0);
        notes.clear();
        let woke = stand_until(&mut mapper, &mut t, 30.0, here, slid, &mut notes, |m, _| !m.resting());
        assert!(woke, "{notes:?}");
        assert!(notes.iter().any(|n| matches!(n, Note::RestEnded { why: "drift", .. })), "{notes:?}");
        assert!(mapper.tracking());
        stand_until(&mut mapper, &mut t, 20.0, here, slid, &mut notes, |_, _| false);
        let p = mapper.slam().tracked();
        assert!((p.0 - 0.12).hypot(p.1) < 0.05, "corrected to {p:?}");
    }

    /// A robot that sits and stands WITHOUT being moved confirms its own
    /// pose from the first window and resumes mapping.
    #[test]
    fn a_sit_in_place_recovers_in_one_window() {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let mut t = drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        for _ in 0..100 {
            mapper.observe(
                t,
                MapperSample {
                    odom: (0.0, 0.0, 0.0),
                    moving: false,
                    sitting: true,
                    fallen: false,
                },
                &mut notes,
            );
            t += 0.02;
        }
        assert!(!mapper.tracking());
        let before = mapper.slam().tracked();
        drive(&mut mapper, t, (0.0, 0.0, 0.0), 8.0, &mut notes);
        assert!(
            mapper.tracking(),
            "an unmoved robot must confirm its pose and resume"
        );
        let confirmed = notes.iter().rev().find_map(|n| match n {
            Note::Relocalized { pose, .. } => Some(*pose),
            _ => None,
        });
        let pose = confirmed.expect("confirmation shows up as a relocalization");
        assert!((pose.0 - before.0).hypot(pose.1 - before.1) < 0.05);
    }

    /// A duck switched on seated, on a fresh map, maps once it stands: the
    /// sit has nothing to make suspect (Pollen's real sessions start so).
    #[test]
    fn a_duck_woken_seated_on_a_fresh_map_maps_once_it_stands() {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let mut t = 0.0;
        for _ in 0..150 {
            mapper.observe(t, MapperSample { odom: (0.0, 0.0, 0.0), moving: false, sitting: true, fallen: false }, &mut notes);
            t += 0.02;
        }
        assert!(mapper.tracking(), "a sit on an empty map must not make the pose suspect");
        t = drive(&mut mapper, t, (0.0, 0.0, 0.0), 8.0, &mut notes);
        t = walk_in(&mut mapper, t, (0.0, 0.0, 0.0), (0.9, -0.6, -1.2), 2.0, &mut notes, room_scan);
        drive(&mut mapper, t, (0.9, -0.6, -1.2), 8.0, &mut notes);
        assert!(mapper.tracking());
        assert!(mapper.mapped(), "standing windows must ink the map");
        assert!(!notes.iter().any(|n| matches!(n, Note::SuspectAfterSit)), "{notes:?}");
    }

    /// A fall arms the same suspicion as a sit, and an unmoved robot
    /// confirms its pose and resumes.
    #[test]
    fn a_fall_makes_the_pose_suspect_and_recovers() {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        older_searches(&mut mapper);
        let mut notes = Vec::new();
        let mut t = drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        for _ in 0..50 {
            mapper.observe(
                t,
                MapperSample {
                    odom: (0.0, 0.0, 0.0),
                    moving: false,
                    sitting: false,
                    fallen: true,
                },
                &mut notes,
            );
            t += 0.02;
        }
        assert!(!mapper.tracking(), "a fall must make the pose suspect");
        drive(&mut mapper, t, (0.0, 0.0, 0.0), 8.0, &mut notes);
        assert!(
            mapper.tracking(),
            "an unmoved robot must confirm and resume"
        );
    }

    /// A fall drags the body by decimetres: the search finds it from where it
    /// stands, the legs not needed, for the answer lies beside the carried pose.
    #[test]
    fn a_fall_believes_a_search_near_where_it_fell() {
        let (mut mapper, mut notes, t) = fallen_in_lumpy_room();
        older_searches(&mut mapper);
        let here = (-0.45, 0.65, 2.0);
        stand_after_fall(&mut mapper, t, here, (-0.9, 0.4, 2.0), 84.0, &mut notes);
        let pose = notes.iter().find_map(|n| match n {
            Note::Relocalized { pose, .. } => Some(*pose),
            _ => None,
        });
        let pose = pose.expect("the search beside the carried pose must be believed");
        assert!((pose.0 - here.0).hypot(pose.1 - here.1) < 0.25, "came back at {pose:?}, truth {here:?}");
    }

    /// Nothing far from the carried pose is believed after a fall, however
    /// well it fits: a duck on its feet confirmed an alias 2.8 m off, half a
    /// turn round, and tracked it for 7 minutes (casa_ingombra, BAM +
    /// backlash, 2026-11-06). The view here is the map's, so the search does
    /// find it; only the distance from the carried pose refuses it.
    #[test]
    fn a_fall_refuses_a_search_far_from_where_it_fell() {
        let (mut mapper, mut notes, t) = fallen_in_lumpy_room();
        stand_after_fall(&mut mapper, t, (0.9, -0.6, -1.2), (-0.9, 0.4, 2.0), 84.0, &mut notes);
        assert!(
            !notes.iter().any(|n| matches!(n, Note::Relocalized { .. })) && !mapper.tracking(),
            "believed a search far from where it fell"
        );
    }

    /// Sat down after a fall and carried: the sit lifts the fall's limit, and
    /// the search finds the duck where the carry left it.
    #[test]
    fn a_sit_after_a_fall_searches_everywhere_again() {
        let (mut mapper, mut notes, mut t) = fallen_in_lumpy_room();
        older_searches(&mut mapper);
        // The gyro carries the heading through the carry (-1.2 where it
        // stands), the position nobody saw.
        let odom = (-0.9, 0.4, -1.2);
        for _ in 0..50 {
            mapper.observe(t, MapperSample { odom, moving: false, sitting: true, fallen: false }, &mut notes);
            t += 0.02;
        }
        assert!(notes.iter().any(|n| matches!(n, Note::SatAfterFall)));
        let here = (0.9, -0.6, -1.2);
        stand_after_fall(&mut mapper, t, here, odom, 84.0, &mut notes);
        let pose = notes.iter().find_map(|n| match n {
            Note::Relocalized { pose, .. } => Some(*pose),
            _ => None,
        });
        let pose = pose.expect("a sit must lift the limit of the fall");
        assert!((pose.0 - here.0).hypot(pose.1 - here.1) < 0.25, "found at {pose:?}, truth {here:?}");
    }

    /// The lumpy room with two more pieces of furniture, a sideboard by
    /// the south-west corner and a cupboard's side off the north wall: in
    /// the lumpy room alone a pose and its half-turned twin stay level
    /// however far the duck walks, and the boot's search rightly picks
    /// neither.
    fn furnished_room_scan(pose: Pose2) -> Scan {
        scan_of(
            pose,
            &[Seg::AtX(0.3, (-1.1, 0.0)), Seg::AtY(0.6, (0.6, 1.5)), Seg::AtY(-0.3, (-1.5, -0.6)), Seg::AtX(-0.6, (0.5, 1.1))],
        )
    }

    /// Mapped from three stands in the room `scan` sees, frozen, standing
    /// at the last: the navigation's boot, before anything happens to the
    /// duck.
    /// The searches from before the grid filter, which still find the duck
    /// at a cold boot and when the filter's heading is wrong: these tests
    /// carry and drop the duck with a turn the odometry never saw, which the
    /// filter (it trusts the gyro's heading) refuses to answer.
    /// The knobs' defaults are the filter's own.
    #[test]
    fn the_filter_knobs_default_to_the_filter_config() {
        let (k, d) = (filter_cfg(), crate::gridfilter::GridFilterConfig::default());
        assert_eq!((k.scale_m, k.walk_scale, k.mass, k.fit_m, k.yaw_steps), (d.scale_m, d.walk_scale, d.mass, d.fit_m, d.yaw_steps));
        assert_eq!((k.back_stands, k.back_fit_m), (d.back_stands, d.back_fit_m));
        assert_eq!((k.off_stands, k.off_fit_m), (d.off_stands, d.off_fit_m));
    }

    fn older_searches(mapper: &mut Mapper) {
        mapper.cfg.grid_filter = false;
    }

    /// A carry the gyro followed, as a real one: the odometry keeps its
    /// place and turns with the body. The grid filter alone finds the duck
    /// as it walks, and the older searches are not asked.
    #[test]
    fn a_carried_duck_whose_heading_held_finds_itself_by_the_filter() {
        let (mut mapper, mut notes, mut t) = localized_in(furnished_room_scan);
        let before = (-0.9, 0.4, 2.0);
        for _ in 0..150 {
            mapper.set_held(true, false, t, &mut notes);
            mapper.observe(t, MapperSample { odom: before, moving: false, sitting: false, fallen: false }, &mut notes);
            t += 0.02;
        }
        mapper.set_held(false, false, t, &mut notes);
        assert!(!mapper.tracking());
        mapper.set_engaged(true);
        notes.clear();
        let odom = (before.0, before.1, CARRIED_TO.2);
        let found = carried_then_walks(furnished_room_scan, &mut mapper, t, CARRIED_TO, odom, &CARRIED_LEGS, 10.0, &mut notes);
        assert!(found.is_some() && mapper.tracking(), "walking, the filter must find the carried duck");
        assert!(mapper.gf.is_none(), "the filter is dropped once the duck is found");
        let end = CARRIED_LEGS[CARRIED_LEGS.len() - 1];
        let at = mapper.slam().tracked();
        assert!((at.0 - end.0).hypot(at.1 - end.1) < 0.15, "tracked at {at:?}, truth {end:?}");
    }

    fn localized_in(scan: fn(Pose2) -> Scan) -> (Mapper, Vec<Note>, f32) {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let mut t = drive_in(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes, scan);
        t = drive_in(&mut mapper, t, (0.9, -0.6, -1.2), 8.0, &mut notes, scan);
        t = drive_in(&mut mapper, t, (-0.9, 0.4, 2.0), 8.0, &mut notes, scan);
        mapper.set_frozen(true);
        assert!(mapper.tracking());
        notes.clear();
        (mapper, notes, t)
    }

    /// Where the carry puts the duck in the furnished room: from here the
    /// windows contradict the pose it was carried from, and the right
    /// answer lies 0.6 m and a half-turn from it, out of the lost search's
    /// reach.
    const CARRIED_TO: Pose2 = (-0.5, 0.8, -1.0);
    /// A walk from there, as the explorer's search would take it.
    const CARRIED_LEGS: [Pose2; 5] = [(0.0, 0.0, 0.0), (0.9, -0.6, -1.2), (0.0, 0.0, 2.4), (-0.9, 0.4, 2.0), (0.0, 0.0, -0.8)];

    /// Carried: odometry stays at `odom`, the body is at `at` in the room.
    /// Then, odometry following, the body walks from `at` through `legs`
    /// (room frame), standing `stand_s` at each end. The first pose the
    /// mapper trusts again, if any.
    #[allow(clippy::too_many_arguments)]
    fn carried_then_walks(
        scan: fn(Pose2) -> Scan,
        mapper: &mut Mapper,
        mut t: f32,
        at: Pose2,
        odom: Pose2,
        legs: &[Pose2],
        stand_s: f32,
        notes: &mut Vec<Note>,
    ) -> Option<Pose2> {
        // The room → odometry transform the carry left behind.
        let to_odom = |p: Pose2| compose(odom, between(at, p));
        let mut found = None;
        let mut step = |mapper: &mut Mapper, t: f32, truth: Pose2, moving: bool, frame: bool, notes: &mut Vec<Note>| {
            mapper.observe(t, MapperSample { odom: to_odom(truth), moving, sitting: false, fallen: false }, notes);
            if frame {
                mapper.frame(t, scan(truth));
            }
            for n in notes.drain(..) {
                if let Note::Relocalized { pose, .. } | Note::ResumedUnverified { pose } = n
                    && found.is_none()
                {
                    found = Some(pose);
                }
            }
        };
        let mut here = at;
        let mut next = t;
        for leg in std::iter::once(&at).chain(legs.iter()) {
            let (from, to) = (here, *leg);
            let walk_s = 2.0 * (to.0 - from.0).hypot(to.1 - from.1).max(0.25);
            let t0 = t;
            while t < t0 + walk_s {
                let f = ((t - t0) / walk_s).clamp(0.0, 1.0);
                let p = (from.0 + f * (to.0 - from.0), from.1 + f * (to.1 - from.1), wrap_pi(from.2 + f * wrap_pi(to.2 - from.2)));
                step(mapper, t, p, true, t >= next, notes);
                if t >= next {
                    next += 1.0 / 15.0;
                }
                t += 0.02;
            }
            let t0 = t;
            while t < t0 + stand_s {
                step(mapper, t, to, false, t >= next, notes);
                if t >= next {
                    next += 1.0 / 15.0;
                }
                t += 0.02;
            }
            here = to;
        }
        found
    }

    /// Carried off standing, no sit, no fall: the twin's kidnap
    /// (findme_bench, 2026-11-08), every scan contradicting the carried
    /// pose. The watchdog loses it; nothing near fits; the give-up must not
    /// resume the pose the scans refute — it did, 4.8 m off, tracked for
    /// minutes. Standing, nothing may be believed.
    #[test]
    fn a_carried_duck_does_not_resume_the_pose_the_scans_refute() {
        // In the lumpy room, from here, the near search's best answer is
        // the truth at residual 0.02, 2.1 m from the carried pose.
        let (mut mapper, mut notes, t) = localized_in(lumpy_room_scan);
        let at = (-1.0, -0.8, -0.3);
        let found = carried_then_walks(lumpy_room_scan, &mut mapper, t, at, (-0.9, 0.4, 2.0), &[], 120.0, &mut notes);
        if let Some(p) = found {
            assert!((p.0 - at.0).hypot(p.1 - at.1) < 0.25, "believed {p:?} standing at {at:?}");
        }
    }

    /// ... and walking, it finds where the carry left it.
    #[test]
    fn a_carried_duck_finds_itself_walking() {
        let (mut mapper, mut notes, t) = localized_in(furnished_room_scan);
        older_searches(&mut mapper);
        // A job is out (the explorer's search walks it).
        mapper.set_engaged(true);
        // Triangulation counts a place's agreements from spots apart, and
        // in this room the mirror of the truth agrees from three of the
        // five: three more legs, as the explorer's search would walk on.
        let legs: Vec<Pose2> = CARRIED_LEGS.iter().copied().chain([(0.9, -0.6, -1.2), (-0.9, 0.4, 2.0), (0.0, 0.0, -0.8)]).collect();
        let found = carried_then_walks(furnished_room_scan, &mut mapper, t, CARRIED_TO, (-0.9, 0.4, 2.0), &legs, 10.0, &mut notes);
        let p = found.expect("walking, the carried duck must find itself");
        assert!(mapper.tracking());
        let end = legs[legs.len() - 1];
        let at = mapper.slam().tracked();
        assert!((at.0 - end.0).hypot(at.1 - end.1) < 0.25, "found at {p:?}, tracked at {at:?}, truth {end:?}");
    }

    /// Picked up (robotd's detector), carried and set down: the boot's
    /// search finds it once it walks.
    #[test]
    fn a_picked_up_duck_finds_itself_walking() {
        let (mut mapper, mut notes, mut t) = localized_in(furnished_room_scan);
        older_searches(&mut mapper);
        // The gyro carries the heading through the carry (-1.2 where it
        // stands), the position nobody saw.
        let odom = (-0.9, 0.4, -1.2);
        for _ in 0..150 {
            mapper.set_held(true, false, t, &mut notes);
            mapper.observe(t, MapperSample { odom, moving: false, sitting: false, fallen: false }, &mut notes);
            t += 0.02;
        }
        mapper.set_held(false, false, t, &mut notes);
        assert!(notes.iter().any(|n| matches!(n, Note::PickedUp)) && !mapper.tracking() && mapper.untrusted());
        // A job asks: the search runs.
        mapper.set_engaged(true);
        notes.clear();
        carried_then_walks(furnished_room_scan, &mut mapper, t, CARRIED_TO, odom, &CARRIED_LEGS, 10.0, &mut notes);
        assert!(mapper.tracking(), "walking, the duck set down must find itself");
        let end = CARRIED_LEGS[CARRIED_LEGS.len() - 1];
        let at = mapper.slam().tracked();
        assert!((at.0 - end.0).hypot(at.1 - end.1) < 0.25, "tracked at {at:?}, truth {end:?}");
    }

    /// Walking, the detector says "picked up" for under a second (the
    /// twin's exploration, 2026-11-10: 0.84 s at p 0.94): no hand, the
    /// pose kept.
    #[test]
    fn a_second_of_held_on_its_feet_keeps_the_pose() {
        let (mut mapper, mut notes, mut t) = localized_in(furnished_room_scan);
        let odom = (-0.9, 0.4, 2.0);
        for _ in 0..45 {
            mapper.set_held(true, false, t, &mut notes);
            mapper.observe(t, MapperSample { odom, moving: false, sitting: false, fallen: false }, &mut notes);
            t += 0.02;
        }
        mapper.set_held(false, false, t, &mut notes);
        assert!(notes.iter().any(|n| matches!(n, Note::PickedUpDoubted)), "{notes:?}");
        assert!(!notes.iter().any(|n| matches!(n, Note::PickedUp)), "{notes:?}");
        assert!(mapper.tracking() && !mapper.untrusted(), "a second's false pick-up must keep the pose");
    }

    /// Fallen, then carried off while down: the fall's search keeps near
    /// where it fell and refuses the truth; the scans refuting the carried
    /// pose window after window, the search widens, and walking finds it.
    #[test]
    fn a_duck_carried_after_a_fall_finds_itself_walking() {
        let (mut mapper, mut notes, mut t) = localized_in(furnished_room_scan);
        older_searches(&mut mapper);
        for _ in 0..50 {
            mapper.observe(t, MapperSample { odom: (-0.9, 0.4, 2.0), moving: false, sitting: false, fallen: true }, &mut notes);
            t += 0.02;
        }
        notes.clear();
        mapper.set_engaged(true);
        // The fall's near search is given four times the windows: it
        // stands longer at each end before the walk can settle it.
        carried_then_walks(furnished_room_scan, &mut mapper, t, CARRIED_TO, (-0.9, 0.4, 2.0), &CARRIED_LEGS, 30.0, &mut notes);
        assert!(mapper.tracking(), "walking, the duck carried after its fall must find itself");
        let end = CARRIED_LEGS[CARRIED_LEGS.len() - 1];
        let at = mapper.slam().tracked();
        assert!((at.0 - end.0).hypot(at.1 - end.1) < 0.25, "tracked at {at:?}, truth {end:?}");
    }

    /// Down from a fall, the detector says "picked up" for a second — the
    /// policy's stand-up, not a hand (the twin, 2026-11-09). The duck has
    /// not moved: the fall's near search must still find it standing,
    /// not drop the pose for a boot's search that only a walk can settle.
    #[test]
    fn a_pick_up_while_down_from_a_fall_does_not_drop_the_pose() {
        let (mut mapper, mut notes, mut t) = localized_in(furnished_room_scan);
        older_searches(&mut mapper);
        let here = (-0.9, 0.4, 2.0);
        for _ in 0..50 {
            mapper.observe(t, MapperSample { odom: here, moving: false, sitting: false, fallen: true }, &mut notes);
            t += 0.02;
        }
        for _ in 0..50 {
            mapper.set_held(true, true, t, &mut notes);
            mapper.observe(t, MapperSample { odom: here, moving: false, sitting: false, fallen: false }, &mut notes);
            t += 0.02;
        }
        mapper.set_held(false, true, t, &mut notes);
        assert!(notes.iter().any(|n| matches!(n, Note::PickedUpWhileDown)), "{notes:?}");
        assert!(!mapper.untrusted(), "a doubted pick-up must not distrust the pose");
        notes.clear();
        carried_then_walks(furnished_room_scan, &mut mapper, t, here, here, &[], 60.0, &mut notes);
        assert!(mapper.tracking(), "not moved, the fallen duck must find itself standing");
        let at = mapper.slam().tracked();
        assert!((at.0 - here.0).hypot(at.1 - here.1) < 0.25, "tracked at {at:?}, truth {here:?}");
    }

    /// ... and a real hand, lifting it while down for three seconds and
    /// setting it down elsewhere: held past `HELD_BELIEVED_S`, the pick-up
    /// is believed, and walking finds it.
    #[test]
    fn a_duck_picked_up_while_down_finds_itself_walking() {
        let (mut mapper, mut notes, mut t) = localized_in(furnished_room_scan);
        older_searches(&mut mapper);
        // The gyro carries the heading through the carry (-1.2 where it
        // stands), the position nobody saw.
        let odom = (-0.9, 0.4, -1.2);
        for _ in 0..50 {
            mapper.observe(t, MapperSample { odom, moving: false, sitting: false, fallen: true }, &mut notes);
            t += 0.02;
        }
        for _ in 0..150 {
            mapper.set_held(true, true, t, &mut notes);
            mapper.observe(t, MapperSample { odom, moving: false, sitting: false, fallen: false }, &mut notes);
            t += 0.02;
        }
        mapper.set_held(false, true, t, &mut notes);
        // Held three seconds: a hand after all, believed as one standing.
        assert!(notes.iter().any(|n| matches!(n, Note::PickedUp)) && mapper.untrusted(), "{notes:?}");
        mapper.set_engaged(true);
        notes.clear();
        carried_then_walks(furnished_room_scan, &mut mapper, t, CARRIED_TO, odom, &CARRIED_LEGS, 10.0, &mut notes);
        assert!(mapper.tracking(), "walking, the duck lifted while down must find itself");
        let end = CARRIED_LEGS[CARRIED_LEGS.len() - 1];
        let at = mapper.slam().tracked();
        assert!((at.0 - end.0).hypot(at.1 - end.1) < 0.25, "tracked at {at:?}, truth {end:?}");
    }

    /// ... and a hand carrying it away while down, read by the detector as
    /// short pulses a second or two apart (the twin, 2026-11-17): three
    /// within `MAPLOC_DOWN_PULSE_GAP_S` of each other are a hand, believed.
    #[test]
    fn a_burst_of_pick_ups_while_down_is_a_hand() {
        let (mut mapper, mut notes, mut t) = localized_in(furnished_room_scan);
        let odom = (-0.9, 0.4, 2.0);
        for _ in 0..50 {
            mapper.observe(t, MapperSample { odom, moving: false, sitting: false, fallen: true }, &mut notes);
            t += 0.02;
        }
        for pulse in 0..3 {
            for held in [true, false] {
                mapper.set_held(held, true, t, &mut notes);
                t += if held { 0.5 } else { 1.0 };
            }
            if pulse < 2 {
                assert!(!mapper.untrusted(), "pulse {pulse}: still doubted, {notes:?}");
            }
        }
        assert!(notes.iter().any(|n| matches!(n, Note::PickedUp)) && mapper.untrusted(), "{notes:?}");
    }

    /// ... but the duck's own stand-up attempts, one every 15 s, are not.
    #[test]
    fn stand_up_attempts_far_apart_are_not_a_hand() {
        let (mut mapper, mut notes, mut t) = localized_in(furnished_room_scan);
        let odom = (-0.9, 0.4, 2.0);
        for _ in 0..50 {
            mapper.observe(t, MapperSample { odom, moving: false, sitting: false, fallen: true }, &mut notes);
            t += 0.02;
        }
        for _ in 0..4 {
            mapper.set_held(true, true, t, &mut notes);
            t += 0.5;
            mapper.set_held(false, true, t, &mut notes);
            t += 15.0;
        }
        assert!(!notes.iter().any(|n| matches!(n, Note::PickedUp)) && !mapper.untrusted(), "{notes:?}");
    }

    /// A resumed session boots with a suspect pose (the robot may have
    /// been moved while the daemon was off) and confirms it from the
    /// first window when it was not.
    #[test]
    fn a_resumed_session_confirms_before_inking() {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        let path = std::env::temp_dir().join(format!(
            "maploc_mapper_resume_{}.session",
            std::process::id()
        ));
        mapper.slam().save(&path).expect("save");
        let restored = crate::session::SessionState::load(&path)
            .expect("load")
            .expect("present");
        std::fs::remove_file(&path).ok();

        let mut resumed = Mapper::new(
            MapperConfig::default(),
            Slam::from_session(SlamConfig::default(), restored),
        );
        assert!(
            !resumed.tracking(),
            "a resumed map must not vouch for its pose"
        );
        drive(&mut resumed, 100.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        assert!(
            resumed.tracking(),
            "booting where it saved must confirm from the first window"
        );
    }

    /// A wake-up believes nothing it has not walked for. Turning on the
    /// spot — a decimetre of drift a kick, sixteen kicks, 1.6 m of "path"
    /// inside a 30 cm circle — is what four wake-ups in five confirmed
    /// the mirror image on (2026-09-14); legs are what tell an alias from
    /// the truth. So: no confirmation from the spot it woke on, however
    /// long it turns, and a confirmation once it has walked a metre.
    #[test]
    fn a_wake_up_walks_before_it_believes() {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let mut t = drive_in(
            &mut mapper,
            0.0,
            (0.0, 0.0, 0.0),
            8.0,
            &mut notes,
            lumpy_room_scan,
        );
        t = drive_in(
            &mut mapper,
            t,
            (0.9, -0.6, -1.2),
            8.0,
            &mut notes,
            lumpy_room_scan,
        );
        t = drive_in(
            &mut mapper,
            t,
            (-0.9, 0.4, 2.0),
            8.0,
            &mut notes,
            lumpy_room_scan,
        );
        assert!(mapper.windows() >= 3 && mapper.tracking());
        let path = std::env::temp_dir().join(format!(
            "maploc_mapper_wakeup_{}.session",
            std::process::id()
        ));
        mapper.slam().save(&path).expect("save");
        let restored = crate::session::SessionState::load(&path)
            .expect("load")
            .expect("present");
        std::fs::remove_file(&path).ok();

        // Switched on somewhere else in the room. Odometry starts in the
        // world frame here for the test's convenience; the mapper is not
        // told that, its pose is lost from the first window.
        let mut duck = Mapper::resumed_lost(
            MapperConfig::default(),
            Slam::from_session(SlamConfig::default(), restored),
        );
        assert!(!duck.tracking());
        let relocalized = |notes: &mut Vec<Note>| {
            notes.drain(..).find_map(|n| match n {
                Note::Relocalized { pose, .. } => Some(pose),
                _ => None,
            })
        };

        // Sixteen kicks round a 15 cm circle: 1.6 m of path, no chord.
        let (cx, cy) = (-0.8_f32, 0.5_f32);
        let mut at = (cx + 0.15, cy, 0.9);
        for k in 0..16 {
            let a = k as f32 * 0.5;
            let here = (cx + 0.15 * a.cos(), cy + 0.15 * a.sin(), wrap_pi(0.9 + a));
            t = walk_in(&mut duck, t, at, here, 1.5, &mut notes, lumpy_room_scan);
            at = here;
            t = drive_in(&mut duck, t, here, 7.0, &mut notes, lumpy_room_scan);
            assert!(
                relocalized(&mut notes).is_none() && !duck.tracking(),
                "kick {k}: confirmed without leaving the spot"
            );
        }

        // Then legs of 0.4 m, east along the room and south down its far
        // wall: it must come home, and at the truth.
        let mut home = None;
        let legs: [Pose2; 8] = [
            (-0.4, 0.5, 0.0),
            (0.0, 0.5, 0.0),
            (0.4, 0.5, 0.0),
            (0.8, 0.5, 0.0),
            (1.2, 0.5, 0.0),
            (1.2, 0.1, -1.5),
            (1.2, -0.3, -1.5),
            (1.2, -0.7, -1.5),
        ];
        for here in legs {
            t = walk_in(&mut duck, t, at, here, 3.0, &mut notes, lumpy_room_scan);
            at = here;
            t = drive_in(&mut duck, t, here, 7.0, &mut notes, lumpy_room_scan);
            if std::env::var_os("RELOC_DEBUG").is_some() {
                for n in notes.iter() {
                    eprintln!("    leg {here:?}: {n:?}");
                }
            }
            if let Some(pose) = relocalized(&mut notes) {
                home = Some((pose, here));
                break;
            }
        }
        let (pose, truth) = home.expect("walking across the room must bring it home");
        assert!(
            (pose.0 - truth.0).hypot(pose.1 - truth.1) < 0.25
                && wrap_pi(pose.2 - truth.2).abs() < 0.3,
            "came home at {pose:?}, truth {truth:?}"
        );
        assert!(duck.tracking());
    }

    /// Soft suspicion facing territory the map cannot judge gives up
    /// after its budget and resumes at the odometry-carried pose —
    /// without the escape, a robot that sits facing an unmapped corner
    /// would say "searching" forever.
    #[test]
    fn soft_suspicion_gives_up_when_nothing_can_judge() {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let mut t = drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        // Sit (suspicion), then wake up somewhere the map has never seen:
        // odometry says (5, 5) — far outside the mapped room — and the
        // scans are a fixed ring nothing can compare against.
        for _ in 0..50 {
            mapper.observe(
                t,
                MapperSample {
                    odom: (0.0, 0.0, 0.0),
                    moving: false,
                    sitting: true,
                    fallen: false,
                },
                &mut notes,
            );
            t += 0.02;
        }
        assert!(!mapper.tracking());
        let ring: Vec<f32> = (0..240)
            .map(|k| -std::f32::consts::PI + k as f32 * (2.0 * std::f32::consts::PI / 240.0))
            .collect();
        let ranges = vec![1.0f32; 240];
        let scan = || Scan::from_polar(&ring, &ranges, (0.0, 0.0), 1e-3);
        let mut next_frame = t;
        let mut resumed = None;
        let end = t + 60.0;
        while t < end {
            mapper.observe(
                t,
                MapperSample {
                    odom: (5.0, 5.0, 0.0),
                    moving: false,
                    sitting: false,
                    fallen: false,
                },
                &mut notes,
            );
            if t >= next_frame {
                mapper.frame(t, scan());
                next_frame += 1.0 / 15.0;
            }
            for n in notes.drain(..) {
                if let Note::ResumedUnverified { pose } = n {
                    resumed = Some(pose);
                }
            }
            if resumed.is_some() {
                break;
            }
            t += 0.02;
        }
        let pose = resumed.expect("soft suspicion must eventually give up");
        assert!(mapper.tracking());
        // The odometry carried the pose to (5, 5) relative to the seed.
        assert!((pose.0 - 5.0).abs() < 0.1 && (pose.1 - 5.0).abs() < 0.1);
    }

    /// Continuous mode must recover from suspicion the same way
    /// stop-and-scan does: a continuous mapper that sat once used to sweep
    /// its head forever — `lost` was armed on the sit and nothing on the
    /// continuous path could ever clear it.
    #[test]
    fn continuous_mode_recovers_from_suspicion() {
        let mut mapper = Mapper::new(
            MapperConfig {
                continuous: true,
                ..MapperConfig::default()
            },
            Slam::new(SlamConfig::default()),
        );
        let mut notes = Vec::new();
        let mut t = drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        assert!(mapper.tracking());
        for _ in 0..50 {
            mapper.observe(
                t,
                MapperSample {
                    odom: (0.0, 0.0, 0.0),
                    moving: false,
                    sitting: true,
                    fallen: false,
                },
                &mut notes,
            );
            t += 0.02;
        }
        assert!(!mapper.tracking(), "a sit must suspend continuous mapping");
        drive(&mut mapper, t, (0.0, 0.0, 0.0), 10.0, &mut notes);
        assert!(
            mapper.tracking(),
            "an unmoved continuous mapper must confirm its pose and resume"
        );
    }

    /// A displaced robot whose windows the map can judge — even on a
    /// minority of beams — must never exhaust soft suspicion into
    /// ResumedUnverified: refutation lives in the judged beams, and the
    /// give-up escape is only for views the map cannot judge at all.
    #[test]
    fn a_contradicted_seed_never_resumes_unverified() {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let mut t = drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        for _ in 0..50 {
            mapper.observe(
                t,
                MapperSample {
                    odom: (0.0, 0.0, 0.0),
                    moving: false,
                    sitting: true,
                    fallen: false,
                },
                &mut notes,
            );
            t += 0.02;
        }
        assert!(!mapper.tracking());

        // The kidnapped view: ~85 % of beams land beyond the mapped walls
        // (unknown cells — unjudgeable), ~15 % land mid-room in carved
        // free space, far from every wall — judgeable, and contradicting.
        let mut angles = Vec::new();
        let mut ranges = Vec::new();
        for k in 0..1000 {
            let a = -std::f32::consts::PI + k as f32 * (2.0 * std::f32::consts::PI / 1000.0);
            angles.push(a);
            ranges.push(if k % 7 == 0 { 0.9 } else { 1.9 });
        }
        let scan = || Scan::from_polar(&angles, &ranges, (0.0, 0.0), 1e-3);

        let mut next_frame = t;
        let mut debug_once = true;
        let end = t + 90.0; // far past 10 windows' worth of give-up budget
        while t < end {
            mapper.observe(
                t,
                MapperSample {
                    odom: (0.0, 0.0, 0.0),
                    moving: false,
                    sitting: false,
                    fallen: false,
                },
                &mut notes,
            );
            if t >= next_frame {
                mapper.frame(t, scan());
                next_frame += 1.0 / 15.0;
            }
            if let (Some(mut g), Some((p, sc))) =
                (mapper.slam().render(), mapper.last_window().cloned())
            {
                let wd = mapper.cfg.watchdog;
                let a = crate::relocalize::score_pose(
                    &mut g,
                    &sc,
                    p,
                    wd.clamp_m,
                    wd.wall_threshold_fp,
                    wd.observed_fp,
                );
                if debug_once {
                    println!(
                        "window agreement: mean {:.3} over {}/{} ({:.0}%)",
                        a.mean_residual_m,
                        a.n_observed,
                        a.n_beams,
                        100.0 * a.n_observed as f32 / a.n_beams as f32
                    );
                    debug_once = false;
                }
            }
            for n in notes.drain(..) {
                assert!(
                    !matches!(n, Note::ResumedUnverified { .. }),
                    "a judged-and-contradicted pose must never resume unverified"
                );
                if let Note::Relocalized { pose, .. } = n {
                    panic!("nothing should confirm here, got {pose:?}");
                }
            }
            t += 0.02;
        }
        assert!(!mapper.tracking(), "the mapper must still be searching");
    }

    /// Beams into unexplored territory must never read as "lost".
    #[test]
    fn exploring_new_territory_is_not_a_kidnap() {
        let mut mapper = Mapper::new(MapperConfig::default(), Slam::new(SlamConfig::default()));
        let mut notes = Vec::new();
        let t = drive(&mut mapper, 0.0, (0.0, 0.0, 0.0), 8.0, &mut notes);
        // Face the other way from a spot the map has never judged: the
        // scans land in unknown cells.
        drive(&mut mapper, t, (0.4, -0.3, 2.5), 8.0, &mut notes);
        assert!(
            mapper.tracking(),
            "new territory must be mapped, not declared a kidnap"
        );
    }
}

/// One lost window kept for triangulation (see `Mapper::triangulate`).
#[derive(Debug, Clone)]
struct Look {
    seen: Pose2,
    t_s: f32,
    probe: Scan,
    basins: Vec<Pose2>,
}

/// Lost windows kept for triangulation.
const TRI_KEEP: usize = 16;

/// Triangulation (see `Mapper::triangulate`), on by default since
/// 2026-11-18: the twin's A/B over two houses, 12 carries and 24 carries
/// from a fall per arm, together with `MAPLOC_DOWN_PULSES`: wrong poses
/// 2 → 0, relocalizations over 0.5 m off 3 of 38 → 0 of 40.
/// `MAPLOC_TRIANGULATE=0`: off, as before.
fn triangulate_on() -> bool {
    std::env::var("MAPLOC_TRIANGULATE").map_or(true, |v| v != "0")
}

/// `MAPLOC_TRI_SPACING_M`: how far apart, by odometry, the three looks.
fn tri_spacing_m() -> f32 {
    std::env::var("MAPLOC_TRI_SPACING_M").ok().and_then(|v| v.parse().ok()).unwrap_or(0.25)
}

/// `MAPLOC_TRI_SPOTS`: the most looks, apart, asked of a place (three at
/// least before any is believed).
fn tri_spots() -> usize {
    std::env::var("MAPLOC_TRI_SPOTS").ok().and_then(|v| v.parse().ok()).unwrap_or(3).max(3)
}

/// `MAPLOC_TRI_MIN_JUDGED`: of the three looks, how many must judge a
/// place and agree (the rest cannot judge it).
fn tri_min_judged() -> usize {
    std::env::var("MAPLOC_TRI_MIN_JUDGED").ok().and_then(|v| v.parse().ok()).unwrap_or(2)
}

/// `MAPLOC_TRI_MAX_RESID_M`: the residual each of the three looks must
/// stay under at the place.
fn tri_max_residual_m() -> f32 {
    std::env::var("MAPLOC_TRI_MAX_RESID_M").ok().and_then(|v| v.parse().ok()).unwrap_or(0.05)
}

/// `MAPLOC_LAB_FROM=<t_s>`: from then on no relocalization is accepted and
/// `bench::replay` dumps the map and the frames (`MAPLOC_LAB`), for offline
/// prototypes that need the map as the kidnap found it.
pub fn lab_from() -> Option<f32> {
    std::env::var("MAPLOC_LAB_FROM").ok().and_then(|v| v.parse().ok())
}

/// While lost on a map, a Bayes filter on the map's cells gathers every
/// stand's view and every walking second (see `gridfilter`). On unless
/// `MAPLOC_GRID_FILTER=0`. `_S`, `_WALK`, `_MASS`, `_FIT`, `_YAW_DEG`
/// override its scale, the walking seconds' weight (0: none), the belief
/// asked around the peak, the fit asked of the stand's view and the heading
/// window each side of the gyro's hint; `_DEBUG` prints every stand.
fn grid_filter_env() -> bool {
    std::env::var("MAPLOC_GRID_FILTER").map_or(true, |v| v != "0")
}
/// The grid filter's numbers, each as `GridFilterConfig::default()` unless
/// the environment says otherwise.
fn filter_cfg() -> crate::gridfilter::GridFilterConfig {
    let mut cfg = crate::gridfilter::GridFilterConfig::default();
    // The grid filter: how much worse than the best place a view must fit
    // somewhere, in metres, to divide the belief there by e.
    cfg.scale_m = envf32("MAPLOC_GRID_FILTER_S", 0.01);
    // The grid filter: a walking second counts this many times weaker than
    // a stand's view; 0 leaves the walking seconds out.
    cfg.walk_scale = envf32("MAPLOC_GRID_FILTER_WALK", 3.0);
    // The grid filter: the share of the belief asked within 15 cm of its
    // peak before a verdict.
    cfg.mass = envf32("MAPLOC_GRID_FILTER_MASS", 0.9);
    // The grid filter: the mean distance to the walls, in metres, the last
    // stands' joined view may have at the place of the verdict.
    cfg.fit_m = envf32("MAPLOC_GRID_FILTER_FIT", 0.04);
    // The grid filter: how many stands before the verdict's the place must
    // explain too (their joined views, carried back by odometry, fit there);
    // 0 asks only the last stand.
    cfg.back_stands = envf32("MAPLOC_GRID_FILTER_BACK", 1.0).max(0.0) as u32;
    // The grid filter: the mean distance to the walls, in metres, the
    // earlier stands' views may have at the place of the verdict.
    cfg.back_fit_m = envf32("MAPLOC_GRID_FILTER_BACK_FIT", 0.05);
    // The grid filter: how many stands in a row must see nothing the map
    // holds anywhere before the mapper says the duck is off its map; 0
    // never says it.
    cfg.off_stands = envf32("MAPLOC_GRID_FILTER_OFF", 6.0).max(0.0) as u32;
    // The grid filter: the mean distance to the walls, in metres, past
    // which a stand's joined view fits nowhere on the map.
    cfg.off_fit_m = envf32("MAPLOC_GRID_FILTER_OFF_FIT", 0.05);
    // The grid filter: 1 adds "none of these", the duck where the map has
    // nothing, beside the map's places; 0 leaves it out.
    cfg.none = envf32("MAPLOC_GRID_FILTER_NONE", 0.0) > 0.0;
    // The grid filter: "none of these" scores no cell's view better than
    // this mean distance to the walls, in metres (0: as it is).
    cfg.none_floor_m = envf32("MAPLOC_GRID_FILTER_NONE_FLOOR", 0.0);
    // The grid filter: the share of the belief "none of these" starts with
    // and gets back at every view.
    cfg.none_prior = envf32("MAPLOC_GRID_FILTER_NONE_PRIOR", 0.2);
    // The grid filter: the share of "none of these" past which the duck is
    // off its map.
    cfg.none_mass = envf32("MAPLOC_GRID_FILTER_NONE_MASS", 0.9);
    // The grid filter: the share of the circle, in degrees, the last
    // stands' joined view must see before a verdict; 0 asks nothing.
    cfg.min_span_deg = envf32("MAPLOC_GRID_FILTER_MIN_SPAN", 0.0);
    // The grid filter: the heading window each side of the gyro's hint, in
    // degrees, searched in steps of 2.
    let half = envf32("MAPLOC_GRID_FILTER_YAW_DEG", 14.0);
    cfg.yaw_steps = (half / cfg.yaw_step_rad.to_degrees()).round().max(1.0) as i32;
    // The grid filter with no heading (a cold boot): the step, in degrees,
    // of the headings round the whole circle.
    cfg.circle_step_rad = envf32("MAPLOC_GRID_FILTER_COLD_STEP", 4.0).max(1.0).to_radians();
    // The grid filter with no heading: the share of the belief within the
    // usual window round one heading past which it searches that window only.
    cfg.circle_narrow_mass = envf32("MAPLOC_GRID_FILTER_COLD_NARROW", 0.95);
    // The grid filter with no heading: the share of the belief asked within
    // 15 cm of its peak before a verdict.
    cfg.circle_mass = envf32("MAPLOC_GRID_FILTER_COLD_MASS", 0.95);
    cfg
}

/// `MAPLOC_GRID_FILTER_COLD=1`: at a boot on a saved map, where the gyro's
/// heading means nothing in the map's frame, the grid filter runs over the
/// whole circle (see `GridFilter::new_circle`). Off: it waits for a heading.
fn filter_cold() -> bool {
    std::env::var("MAPLOC_GRID_FILTER_COLD").is_ok_and(|v| v == "1")
}
/// `MAPLOC_DEBUG_ERASE=<file>`: replays only. The grid filter is built on
/// the map with everything within a distance of some points back to
/// unknown: a room the map never saw, made out of a recording (see
/// `scripts/reloc-lab/offmap_rs.py`). The file: the distance in metres,
/// then one `x y` a line, in the map's frame.
fn erase_for_the_lab(grid: &mut OccupancyGrid) {
    let Some(text) = std::env::var("MAPLOC_DEBUG_ERASE").ok().and_then(|f| std::fs::read_to_string(f).ok()) else { return };
    let mut nums = text.split_whitespace().filter_map(|v| v.parse::<f32>().ok());
    let Some(d) = nums.next() else { return };
    let pts: Vec<f32> = nums.collect();
    let r = (d / grid.cell()).ceil() as i32;
    for p in pts.chunks_exact(2) {
        let (ci, cj) = grid.world_to_cell(p[0], p[1]);
        for i in ci - r..=ci + r {
            for j in cj - r..=cj + r {
                if grid.in_bounds(i, j) && ((i - ci).pow(2) + (j - cj).pow(2)) as f32 <= (d / grid.cell()).powi(2) {
                    let l = grid.log_at(i as usize, j as usize);
                    grid.add_log_odds_at(i as usize, j as usize, -l);
                }
            }
        }
    }
}
/// `MAPLOC_GRID_FILTER_DEBUG`: the grid filter prints every stand, every
/// walking second and every verdict to stderr, with the time each took.
fn filter_debug() -> bool {
    std::env::var("MAPLOC_GRID_FILTER_DEBUG").is_ok()
}
/// `MAPLOC_GRID_FILTER_ONLY`: when the grid filter searches alone — `auto` (default) after a carry or a fall, `heading` after a sit too, `carry` after a carry only, `1` always, `0` never.
///
/// After a carry or a fall the older searches gave every wrong place
/// measured. They stay beside the filter after a sit in place, which they
/// confirm in one window, and on a resumed session, where no heading was
/// carried; and they rejoin it past `FILTER_ALONE_STANDS` stands.
fn grid_filter_only() -> String {
    std::env::var("MAPLOC_GRID_FILTER_ONLY").unwrap_or_else(|_| "auto".into())
}
/// Frames in a walking second, the frames of it a cell needs, the points it
/// must leave; the points a stand's own view needs to count.
const WALK_FRAMES: u32 = 16;
const WALK_MIN_HITS: u16 = 2;
const WALK_MIN_POINTS: usize = 8;
const FILTER_MIN_POINTS: usize = 8;
/// Stands the filter may take alone before the older searches rejoin it.
const FILTER_ALONE_STANDS: u32 = 20;

/// `MAPLOC_STOP_VIEWS=1`: see `Mapper::stop_search`.
fn stop_views() -> bool {
    std::env::var("MAPLOC_STOP_VIEWS").is_ok_and(|v| v == "1")
}
fn envf32(name: &str, default: f32) -> f32 {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}
/// Stops joined into one view (`MAPLOC_STOP_COMPOSITE`).
fn stop_composite() -> usize {
    envf32("MAPLOC_STOP_COMPOSITE", 3.0) as usize
}
fn stop_max_resid_m() -> f32 {
    envf32("MAPLOC_STOP_MAX_RESID", 0.03)
}
fn stop_margin_m() -> f32 {
    envf32("MAPLOC_STOP_MARGIN", 0.01)
}
fn stop_min_span_deg() -> f32 {
    envf32("MAPLOC_STOP_MIN_SPAN_DEG", 60.0)
}
fn stop_apart_m() -> f32 {
    envf32("MAPLOC_STOP_APART_M", 0.15)
}
/// A stop's cells are 2.5 cm; a cell is an obstacle once this many frames
/// put a return in it; a stop shorter than `STOP_MIN_FRAMES` is a pause in
/// the walk, and one longer than `STOP_MAX_FRAMES` is closed and searched.
const STOP_CELL_M: f32 = 0.025;
const STOP_MIN_HITS: u16 = 3;
const STOP_MIN_FRAMES: u32 = 10;
const STOP_MAX_FRAMES: u32 = 150;
const STOP_MIN_POINTS: usize = 15;
const STOP_AGREE_M: f32 = 0.25;
const STOP_AGREE_RAD: f32 = 0.07;
const STOP_KEEP_CANDIDATES: usize = 3;

/// What one stop saw while lost: the cells that several frames agree
/// hold an obstacle, in the body frame of the stop's start. A one-second
/// window carries a thousand raw returns, noise and floor included; a
/// stop's view carries the few dozen cells that stayed put while the duck
/// stood, which is what Pollen's maploc searches with.
struct StopView {
    /// Where odometry had the duck when the stop began.
    pose: Pose2,
    pts: Vec<(f32, f32)>,
}

struct StopBuilder {
    pose: Pose2,
    frames: u32,
    cells: std::collections::HashMap<(i32, i32), (u16, u32)>,
}

impl StopBuilder {
    fn new(pose: Pose2) -> Self {
        Self { pose, frames: 0, cells: std::collections::HashMap::new() }
    }

    fn add(&mut self, here: Pose2, scan: &Scan) {
        self.frames += 1;
        let rel = between(self.pose, here);
        let (c, sn) = (rel.2.cos(), rel.2.sin());
        for (x, y) in scan.endpoints_body() {
            let (px, py) = (rel.0 + c * x - sn * y, rel.1 + sn * x + c * y);
            let key = ((px / STOP_CELL_M).floor() as i32, (py / STOP_CELL_M).floor() as i32);
            let e = self.cells.entry(key).or_insert((0, 0));
            // One count a frame, however many zones land in the cell.
            if e.1 != self.frames {
                *e = (e.0 + 1, self.frames);
            }
        }
    }

    /// The cells at least `min_hits` frames (and that share of them) put a
    /// return in, as points in the builder's frame.
    fn points(&self, min_hits: u16, min_frac: f32) -> Vec<(f32, f32)> {
        let mut pts: Vec<(f32, f32)> = self
            .cells
            .iter()
            .filter(|(_, v)| v.0 >= min_hits && v.0 as f32 >= min_frac * self.frames as f32)
            .map(|(k, _)| ((k.0 as f32 + 0.5) * STOP_CELL_M, (k.1 as f32 + 0.5) * STOP_CELL_M))
            .collect();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        pts
    }

    fn finish(self) -> Option<StopView> {
        if self.frames < STOP_MIN_FRAMES {
            return None;
        }
        let pts = self.points(STOP_MIN_HITS, envf32("MAPLOC_STOP_HIT_FRAC", 0.0));
        (!pts.is_empty()).then_some(StopView { pose: self.pose, pts })
    }
}

/// `MAPLOC_SHADOW_ANY=1`: see `Mapper::shadow_on_any_loss`.
fn shadow_any() -> bool {
    std::env::var("MAPLOC_SHADOW_ANY").is_ok_and(|v| v == "1")
}

/// `MAPLOC_SHADOW=0`: no shadow map at boot.
fn shadow_enabled() -> bool {
    std::env::var("MAPLOC_SHADOW").map_or(true, |v| v != "0")
}

/// How often the shadow asks, how many answers in a row must agree, and
/// what an answer must be (the homecoming's adoption rule, see quack-nav's
/// `HomecomingConfig`, measured on 27 replayed wakes: 626 of 655 right
/// answers pass, none wrong). The wake bench's 24 wakes and x14's failed
/// one, replayed (2026-09-29): without the shadow 13 confirmed, median
/// 123 s; asking every 60 s for 3 answers, 14 (157 s); every 30 s for 3,
/// 21 (96 s); every 30 s for 2, 23 (67 s) — none wrong, the confirmed
/// poses within 0.18 m: the windows still confirm the seed.
/// `MAPLOC_SHADOW_EVERY_S` and `MAPLOC_SHADOW_ASKS` override them.
fn shadow_ask_every_s() -> f32 {
    std::env::var("MAPLOC_SHADOW_EVERY_S").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0)
}
const SHADOW_MAX_SCORE: f32 = 0.16;
const SHADOW_MAX_MARGIN: f32 = 0.5;
/// A wider margin, when the answers keep saying the same: apartment's
/// duck, woken east of the stairwell, had its walk placed right sixteen
/// times in a row at margins of 0.50–0.84 and was never let in (w3,
/// 2026-09-30). On the 27 replayed wakes, runs of three or more agreeing
/// answers at 0.8 adopted 75 of 82 right sequences and nothing wrong;
/// runs of two let four fits of the other house in. Four in a row here,
/// the asks coming twice as often.
const SHADOW_WIDE_MARGIN: f32 = 0.8;
const SHADOW_WIDE_ASKS: u32 = 4;
const SHADOW_MIN_OVERLAP: f32 = 0.5;
const SHADOW_AGREE_M: f32 = 0.30;
/// `MAPLOC_SHADOW_FENCE_M=<m>` (1.0; 0 turns it off): a search's relocalization this
/// far or more from where the walk's fit put the duck, carried by the
/// odometry since, plus `MAPLOC_SHADOW_FENCE_PER_M` of the chord walked
/// since, is refused. Twin logs, 2026-11-30: every shadow seed of a woken
/// duck was right (73 of 73 within 0.35 m), windows refuted right ones,
/// and the windows' searches then confirmed places metres away — 50 of
/// 59 wrong relocalizations sat more than 1 m from the spell's shadow
/// pose, against 1 of 2652 right ones (a carry the fall rule now clears).
/// Twin A/B at 1.0 m (2026-12-01, 36 wakes per arm): found 31 -> 34, 0 wrong
/// in both, the 78 places refused all wrong (1.1-12.4 m off); real carries
/// (KID k2, k3) identical. On by default at 1.0 m.
fn shadow_fence_m() -> f32 {
    envf32("MAPLOC_SHADOW_FENCE_M", 1.0)
}

/// `MAPLOC_SEED_UNJUDGED_NEUTRAL` (on; `0` turns it off): a window the map
/// cannot judge leaves the soft seed's run of agreeing windows as it was.
/// Twin A/B (2026-11-30, 36 wakes per arm): found 25 -> 31.
fn seed_unjudged_neutral() -> bool {
    std::env::var("MAPLOC_SEED_UNJUDGED_NEUTRAL").map_or(true, |v| v != "0")
}
/// `MAPLOC_SHADOW_MIN_JUDGED=<cells>` (60; 0 turns it off): see `Shadow::ask`.
fn shadow_min_judged() -> f32 {
    std::env::var("MAPLOC_SHADOW_MIN_JUDGED").ok().and_then(|v| v.parse().ok()).unwrap_or(60.0)
}
/// `MAPLOC_SHADOW_RIVALS` (on; `0` turns it off): see `Shadow::rivals`.
fn shadow_rivals() -> bool {
    std::env::var("MAPLOC_SHADOW_RIVALS").map_or(true, |v| v != "0")
}
/// `MAPLOC_SHADOW_MAX_CONTRA` (0.35; 0 turns the gate off): the most an
/// answer of the walk's map may contradict the saved one and still count
/// for the tight rule; the wide rule takes `SHADOW_WIDE_MAX_CONTRA` — see
/// `Shadow::ask`. Replayed (140 casa_comune wakes + the twin's HJ wakes,
/// six maps of a quarter of the house each, 2026-12-11): wrong confirmations
/// 37 → 0; right ones 636 → 636 on the five sound maps, 84 → 64 on the one
/// drawn with 0.55 m of drift, whose doubled walls lie on the walk's floor
/// (one bar of 0.2 for both rules kept 19).
fn shadow_max_contra() -> f32 {
    std::env::var("MAPLOC_SHADOW_MAX_CONTRA").ok().and_then(|v| v.parse().ok()).unwrap_or(0.35)
}
const SHADOW_WIDE_MAX_CONTRA: f32 = 0.2;
/// How far from any wall a contradicting cell must lie: a wall drawn a few
/// cells off is drift, not a different place.
const SHADOW_CONTRA_FAR_M: f32 = 0.15;
fn shadow_asks() -> u32 {
    std::env::var("MAPLOC_SHADOW_ASKS").ok().and_then(|v| v.parse().ok()).unwrap_or(2)
}

/// The lost duck's own map of what it has walked since boot, kept beside
/// the search and asked, every 30 s (`MAPLOC_SHADOW_EVERY_S`), where it
/// sits in the saved map. Two agreeing answers at margin ≤ 0.5 (or four at
/// margin ≤ 0.8, the wide rule), once the duck has walked 0.5 m, make a
/// soft seed that two windows must still confirm. A
/// window of 200 beams in a corridor fits a dozen places; the walk's map
/// fits one. casa_arredata's duck, woken in its corridor, found nothing
/// in 240 s of windows, while its fresh map, once the search gave up,
/// was placed within 8 cm at the first ask (x14, 2026-09-29).
struct Shadow {
    fresh: Mapper,
    saved: OccupancyGrid,
    /// The shadow's pose at its first ask, and the farthest it has been
    /// from there: its answers count once the duck has walked
    /// `confirm_travel_m()` away, as the windows' do — a panorama on one
    /// spot is a map too, and sixteen kicks round a 15 cm circle had it
    /// confirm without leaving the spot (`a_wake_up_walks_before_it_believes`).
    origin: Option<Pose2>,
    chord: f32,
    /// The shadow's pose and the lost mapper's (odometry's) when the
    /// shadow saw its first sample: the seed is carried from there by
    /// odometry, not by the shadow's own tracking.
    starts: Option<(Pose2, Pose2)>,
    next_ask: Option<f32>,
    /// The last passing answer: its fit and the shadow's wall cells then.
    prev: Option<(Pose2, usize)>,
    agreed: u32,
    /// The run of agreeing answers at the wide margin.
    agreed_wide: u32,
    /// Places earlier fitting answers named (`MAPLOC_SHADOW_RIVALS`, at
    /// most eight): re-scored on every ask beside the search's basins.
    rivals: Vec<Pose2>,
}

impl Shadow {
    /// Ask when it is time; the fit of the shadow's frame on the saved map
    /// once `shadow_asks()` passing answers in a row agree.
    fn ask(&mut self, t_s: f32, yaw_window: Option<(f32, f32)>, notes: &mut Vec<Note>) -> Option<Pose2> {
        let here = self.fresh.slam().tracked();
        let origin = *self.origin.get_or_insert(here);
        self.chord = self.chord.max((here.0 - origin.0).hypot(here.1 - origin.1));
        let due = *self.next_ask.get_or_insert(t_s + shadow_ask_every_s());
        if t_s < due {
            return None;
        }
        self.next_ask = Some(t_s + shadow_ask_every_s());
        let mut live = self.fresh.slam().render()?;
        let cfg = crate::align::AlignConfig { yaw_window, ..Default::default() };
        let cells = crate::align::wall_cells(&live, cfg.certain_log);
        let mut found = crate::align::match_maps(&live, &mut self.saved, &cfg);
        if shadow_rivals() {
            // Places earlier fitting answers named, re-scored on today's
            // walk: the search's basins come and go as the walk grows (a
            // hallway's right fit at 0.02 missing from an ask whose best
            // was its mirror at 0.05), the places do not.
            // A basin near a remembered place that scores worse than the
            // place itself gives way to it.
            for p in &self.rivals {
                let Some(c) = crate::align::score_at(&live, &mut self.saved, *p, &cfg) else { continue };
                let near = |q: &Pose2| (q.0 - p.0).hypot(q.1 - p.1) <= SHADOW_AGREE_M && wrap_pi(q.2 - p.2).abs() <= 0.2;
                match found.iter().position(|f| near(&f.pose)) {
                    Some(i) if found[i].score > c.score => found[i] = c,
                    Some(_) => {}
                    None => found.push(c),
                }
            }
            found.sort_by(|a, b| a.score.total_cmp(&b.score));
        }
        let Some(best) = found.first() else {
            self.prev = None;
            self.agreed = 0;
            return None;
        };
        let margin = found.get(1).map_or(1.0, |n| best.score / n.score.max(1e-6));
        // The overlap is a share: a duck whose search walks it past a
        // small saved map (a house a session into its exploration) sees
        // the right fit's share fall under the bar while the walls it
        // judges stay as many (casa_comune wakes, 2026-11-30: 106 judged
        // cells at 0.78, 133 at 0.39, the fit unmoved). That many judged
        // wall cells (`MAPLOC_SHADOW_MIN_JUDGED`, 60) pass as well as the
        // share; alone it once let a hallway's mirror through, which the
        // remembered places (`Shadow::rivals`) now hold back.
        let judged = best.overlap * cells as f32;
        let min_judged = shadow_min_judged();
        // What the walk saw through: saved walls where the walk found floor
        // well clear of any wall it saw, and the walk's walls on saved floor
        // well clear of any saved one. The right overlay contradicts little
        // (median 0.01 on 5003 fitting asks replayed); a hallway's slide or
        // a room the saved map lacks, laid on one it holds, a lot (0.38 on
        // 766): HJ, 2026-12-10, the twin woken at home turned 90° fitted 3 m
        // down the hallway, and in a kitchen the map held 5 % of, a laundry.
        let gate = shadow_max_contra() > 0.0;
        let contra = match gate {
            true => {
                let (wof, _, swf, _) = crate::align::contradictions(&mut live, &mut self.saved, best.pose, &cfg, SHADOW_CONTRA_FAR_M);
                wof.max(swf)
            }
            false => 0.0,
        };
        let fits = best.score <= SHADOW_MAX_SCORE
            && (best.overlap >= SHADOW_MIN_OVERLAP || (min_judged > 0.0 && judged >= min_judged));
        // The wide rule, four answers at a loose margin, is the one a slide
        // or a look-alike room passes: it takes the stricter bar.
        let wide = fits && margin <= SHADOW_WIDE_MARGIN && (!gate || contra <= SHADOW_WIDE_MAX_CONTRA);
        let tight = fits && margin <= SHADOW_MAX_MARGIN && (!gate || contra <= shadow_max_contra());
        let same = self.prev.is_some_and(|(p, c)| (p.0 - best.pose.0).hypot(p.1 - best.pose.1) <= SHADOW_AGREE_M && cells >= c);
        self.agreed = if tight && same { self.agreed + 1 } else if tight { 1 } else { 0 };
        self.agreed_wide = if wide && same { self.agreed_wide + 1 } else if wide { 1 } else { 0 };
        self.prev = (wide || tight).then_some((best.pose, cells));
        notes.push(Note::ShadowAsked { fit: best.pose, score: best.score, margin, overlap: best.overlap, cells, agreed: self.agreed.max(self.agreed_wide), contra });
        // The wide rule reads a run at a loose margin as recognition; with
        // a remembered place elsewhere the loose margin is that place, a
        // hallway's mirror, and only the tight rule counts.
        let contested = shadow_rivals() && self.rivals.iter().any(|p| (p.0 - best.pose.0).hypot(p.1 - best.pose.1) > SHADOW_AGREE_M || wrap_pi(p.2 - best.pose.2).abs() > 0.2);
        let ready = (self.agreed >= shadow_asks() || (self.agreed_wide >= SHADOW_WIDE_ASKS && !contested)) && self.chord >= confirm_travel_m();
        if shadow_rivals() && fits && self.rivals.iter().all(|p| (p.0 - best.pose.0).hypot(p.1 - best.pose.1) > SHADOW_AGREE_M || wrap_pi(p.2 - best.pose.2).abs() > 0.2) {
            if self.rivals.len() >= 8 {
                self.rivals.remove(0);
            }
            self.rivals.push(best.pose);
        }
        if ready {
            self.agreed = 0;
            self.agreed_wide = 0;
            self.prev = None;
            return Some(best.pose);
        }
        None
    }
}
