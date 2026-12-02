//! Brute-force relocalize against a saved global map.
//!
//! Used for kidnapped-robot recovery: given a single ToF scan and a
//! prior occupancy grid (e.g. the global render of a loaded session),
//! search over `(x, y, yaw)` candidates and return the pose with the
//! smallest mean per-beam residual against the grid's distance field.
//!
//! Cost is O(N_free × N_yaw × N_beams). On a 4×4 m room at 5 cm cells,
//! that's ~6400 free cells × 36 yaw bins × 64 beams = ~15 M lookups —
//! a few hundred ms of one-shot search at the start of a session, then
//! we go back to the regular live SLAM pipeline.
//!
//! Two-stage search: a coarse pass over the full grid at `cfg.coarse_xy_stride`
//! cells / `cfg.coarse_yaw_bins` bins, followed by a refinement pass at
//! single-cell / fine-bin resolution around the best coarse candidate.

use crate::grid::OccupancyGrid;
use crate::pose_graph::wrap_pi;
use crate::submap::Scan;

#[derive(Debug, Clone)]
pub struct RelocalizeConfig {
    /// Coarse stride over (x, y) free cells.
    pub coarse_xy_stride: usize,
    /// Coarse number of yaw bins covering 0..2π.
    pub coarse_yaw_bins: usize,
    /// Half-width of the local refinement window (cells).
    pub refine_xy_radius: usize,
    /// Refinement yaw bins covering ±`refine_yaw_half_rad`.
    pub refine_yaw_bins: usize,
    pub refine_yaw_half_rad: f32,
    /// Acceptance threshold on the mean per-beam residual (metres).
    pub max_mean_residual_m: f32,
    /// Minimum number of valid beams a candidate must explain.
    pub min_beams_used: u32,
    /// Per-beam residual is clamped to this so a single very-far beam
    /// can't dominate the mean (matches the Hector saturation trick).
    pub clamp_m: f32,
    /// Fixed-point log-odds threshold above which a cell counts as a
    /// wall for the distance-field score. 0 = use every barely-positive
    /// cell (legacy); ~200 = require 3+ net hits to confirm a wall, so
    /// transient ToF flickers in the saved map don't pull the search
    /// off-target.
    pub wall_threshold_fp: i16,
    /// Uniqueness: the winner is accepted only when its residual is at
    /// most this fraction of the runner-up basin's (a distinct seed,
    /// ≥ 0.4 m / 35° away). Measured on the twin: in a symmetric flat two
    /// basins scored 0.013 and 0.020 and the wrong one won; a pose that
    /// barely beats another is ambiguity, not a pose.
    pub uniqueness_ratio: f32,
    /// Threshold for the SEE-THROUGH penalty (a ray crossing a wall).
    /// Deliberately higher than `wall_threshold_fp`: a single window's
    /// floor phantoms land as one-window ink, and treating them as
    /// opaque mass-clamps every ray from the next stop nearby — the
    /// measured false-LOST of field test four. Crossing only counts
    /// against a wall more than one window confirmed.
    pub see_through_fp: i16,
    /// Only headings within `half` of `centre` (radians), when known: after
    /// a carry, a sit or a fall the gyro's heading still holds while the
    /// position is gone, and a whole-circle search finds the room's
    /// symmetric twins as good as the pose (Pollen's maploc searches the
    /// whole map at the gyro's heading, ±8°). `None`: the whole circle.
    pub yaw_window: Option<(f32, f32)>,
}

impl RelocalizeConfig {
    fn yaw_allowed(&self, yaw: f32, slack: f32) -> bool {
        self.yaw_window.is_none_or(|(c, half)| wrap_pi(yaw - c).abs() <= half + slack)
    }
}

impl Default for RelocalizeConfig {
    fn default() -> Self {
        // Tight defaults — we'd rather reject and search more frames
        // than declare a wrong pose locked. The two-stage search
        // doesn't cost a lot at 5 cm resolution, and a real ToF scan
        // captured from the *correct* pose against a clean global
        // render gives mean per-beam residuals well under 5 cm.
        Self {
            coarse_xy_stride: 2,
            coarse_yaw_bins: 36,
            refine_xy_radius: 4,
            refine_yaw_bins: 11,
            refine_yaw_half_rad: 10.0_f32.to_radians(),
            max_mean_residual_m: 0.05,
            min_beams_used: 24,
            clamp_m: 0.15,
            wall_threshold_fp: 200,
            uniqueness_ratio: 0.6,
            see_through_fp: 300,
            yaw_window: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RelocalizeResult {
    pub pose: (f32, f32, f32),
    pub mean_residual_m: f32,
    pub n_beams_used: u32,
    /// The best refined pose in another basin, and its residual — what
    /// the uniqueness test compares against. `None` with one seed only.
    pub runner_up: Option<((f32, f32, f32), f32)>,
    /// Every basin the search thinks plausible, best first, the winner
    /// included: one still window of an 8×8 ToF in a flat of repeated
    /// rectangles cannot tell them apart, so the caller may keep them all
    /// and let a second viewpoint decide (2026-09-09).
    pub basins: Vec<((f32, f32, f32), f32)>,
    /// True iff `mean_residual_m <= cfg.max_mean_residual_m` and
    /// `n_beams_used >= cfg.min_beams_used`.
    pub accepted: bool,
}

/// Score a single (cx, cy) candidate against a precomputed distance
/// field, with the beam endpoints already rotated by the candidate yaw.
/// Precomputing the offsets per yaw removes all trig from the inner loop —
/// the offsets are constant across every (cx, cy) at a given yaw, which is
/// ~1600 cells in the coarse pass. Returns `(sum_clamped_residual, n_in_map)`.
///
/// **Every beam is counted.** A beam whose endpoint falls outside the map
/// contributes the full clamp penalty rather than being skipped: skipping
/// let a wrong pose that throws most of its beams off the map get scored
/// on whatever cherry-picked subset happened to land on a wall — measured
/// on real sessions, such poses scored mean residuals near zero from a
/// tenth of the scan and beat the true pose everywhere. The returned
/// count is the number of beams that actually landed in the map, so the
/// caller can still gate on coverage.
///
/// Index conversion is floor-based (truncation aliased a one-cell band
/// outside the min borders onto row/col 0).
/// A wall the ray would have had to see *through* is as damning as an
/// endpoint in free space. Without this check, endpoints-only scoring has
/// a degenerate optimum: any pose that throws its whole scan into a dense
/// blob of wall cells scores near zero — measured on real sessions, such
/// poses beat the true one by an order of magnitude. One sample at the
/// ray's midpoint breaks the degeneracy for a fraction of a ray-cast's
/// cost.
#[inline]
#[allow(clippy::too_many_arguments)] // a hot kernel fed unpacked grid metadata on purpose
fn score_offsets(
    cx: f32,
    cy: f32,
    offsets: &[(f32, f32)],
    field: &[f32],
    log: &[i16],
    see_through_fp: i16,
    w: usize,
    h: usize,
    x_min: f32,
    y_min: f32,
    cell: f32,
    clamp_m: f32,
) -> (f32, u32) {
    let mut sum = 0.0_f32;
    let mut n = 0u32;
    for &(ox, oy) in offsets {
        let hx = cx + ox;
        let hy = cy + oy;
        let j = ((hx - x_min) / cell).floor() as i32;
        let i = ((hy - y_min) / cell).floor() as i32;
        if i < 0 || j < 0 || (i as usize) >= h || (j as usize) >= w {
            sum += clamp_m;
            continue;
        }
        // Midpoint of the (approximate) ray from the pose to the endpoint:
        // seeing through a confident wall costs the full clamp — but only
        // when the crossed cell is well away from the endpoint's. A beam
        // that ENDS on a wall at close range or grazing incidence has its
        // midpoint inside that same wall's cells, and clamping it punishes
        // the beam for hitting the very wall it measured (the measured
        // false-LOST of field test four: a robot 10 cm from a divider had
        // 4 200 of 10 800 beams "seeing through" the divider they hit).
        let mj = ((cx + ox * 0.5 - x_min) / cell).floor() as i32;
        let mi = ((cy + oy * 0.5 - y_min) / cell).floor() as i32;
        if mi >= 0
            && mj >= 0
            && (mi as usize) < h
            && (mj as usize) < w
            && ((mi - i).abs() > 1 || (mj - j).abs() > 1)
            && log[(mi as usize) * w + (mj as usize)] > see_through_fp
        {
            sum += clamp_m;
            n += 1;
            continue;
        }
        let d = field[(i as usize) * w + (j as usize)];
        sum += d.min(clamp_m);
        n += 1;
    }
    (sum, n)
}

/// Rotate the body-frame endpoints by `yaw` — the candidate is a BODY
/// pose, and each offset already carries the sensor origin.
fn beam_offsets(endpoints: &[(f32, f32)], yaw: f32) -> Vec<(f32, f32)> {
    let (sy, cy) = yaw.sin_cos();
    endpoints
        .iter()
        .map(|&(bx, by)| (cy * bx - sy * by, sy * bx + cy * by))
        .collect()
}

/// How well a scan agrees with the map at one given pose — the tracking
/// watchdog's number.
#[derive(Debug, Clone, Copy)]
pub struct PoseAgreement {
    /// Mean clamped per-beam residual over the beams the map can judge.
    pub mean_residual_m: f32,
    /// The same over the LONG beams alone (endpoint beyond
    /// [`LONG_BEAM_M`] from the body), and how many there were. A
    /// kidnap contradicts long and short beams alike; a low thing seen
    /// close — a bed 20 cm high, a metre off — contradicts the short
    /// ones only, and is not a lost pose (quacksat's explmap4,
    /// 2026-09-19: lost for good in a bedroom with the pose right).
    pub long_residual_m: f32,
    pub n_long: u32,
    /// Beams the map could judge: endpoint in a cell it has an opinion on
    /// (|log-odds| ≥ `observed_fp`), or a ray that would have had to see
    /// through a confident wall.
    pub n_observed: u32,
    /// All valid beams in the scan.
    pub n_beams: u32,
}

/// Score a scan against the map at a *known* pose. Beams landing in
/// unexplored cells are excluded from the mean and from `n_observed` —
/// walking into a new room must read as "cannot judge", never as "wrong".
/// A kidnapped robot, by contrast, throws beams into territory the map
/// knows well and disagrees with everywhere: high `n_observed`, high mean.
///
/// Endpoint distances only — no see-through term. The see-through clamp
/// exists to break a degeneracy of the SEARCH (a wrong pose burying its
/// scan in a wall blob); at a trusted pose there is nothing to exploit,
/// and the clamp's failure mode — punishing beams that hit a wall the
/// robot stands right next to — false-fired the watchdog in the field.
/// A beam is long past this endpoint range: what a low thing close to
/// the body cannot reach.
pub const LONG_BEAM_M: f32 = 0.7;

pub fn score_pose(
    grid: &mut OccupancyGrid,
    scan: &Scan,
    pose: (f32, f32, f32),
    clamp_m: f32,
    wall_threshold_fp: i16,
    observed_fp: i16,
) -> PoseAgreement {
    score_pose_with(grid, scan, pose, clamp_m, wall_threshold_fp, observed_fp, None)
}

/// [`score_pose`] for a pose that is NOT trusted — a relocalize
/// candidate, a boot hypothesis, an alias under test — with the term the
/// trusted-pose judge deliberately lacks: **a beam may not pass through a
/// confident wall on its way to its endpoint.** The endpoint distance
/// alone is blind along the ray: a pose in the next room whose every
/// beam crosses the shared wall to land on the far wall of the room the
/// robot is actually in scores exactly like the truth — which is the
/// mirror image, the identical neighbour, the corridor's 180° twin, every
/// alias that got confirmed on the twin (2026-09-14/15). The search has a
/// one-sample midpoint test; a candidate's confirmation had none, so it
/// was nominated by a judge with one eye and confirmed by one with none.
///
/// Here the ray is walked cell by cell (Bresenham, the same walk that
/// inked it), and a cell above `see_through_fp` strictly before the last
/// two cells of the ray counts the beam as a contradiction at the clamp
/// and as observed. The two-cell grace is the search's graze exemption:
/// a beam that ends on a wall at close range or grazing incidence passes
/// through that wall's own cells first, and must not be punished for
/// hitting the very wall it measured (the false-LOST of field test four).
/// Cost: one lookup per ray cell — fine for a few judgements per window,
/// which is what this is for; the search keeps its midpoint sample.
#[allow(clippy::too_many_arguments)]
pub fn score_pose_rays(
    grid: &mut OccupancyGrid,
    scan: &Scan,
    pose: (f32, f32, f32),
    clamp_m: f32,
    wall_threshold_fp: i16,
    observed_fp: i16,
    see_through_fp: i16,
) -> PoseAgreement {
    score_pose_with(
        grid,
        scan,
        pose,
        clamp_m,
        wall_threshold_fp,
        observed_fp,
        Some(see_through_fp),
    )
}

/// How many of a scan's beams, at `pose`, pass through a confident wall
/// of the map (a cell above `see_through_fp`) before their endpoint, out
/// of the beams the map can judge (endpoint in a cell it has an opinion
/// on, or a ray that crossed). The last two cells before the endpoint are
/// the endpoint's own wall and exempt, as in [`score_pose_rays`]. A pose
/// in the wrong room fits its beams' ENDPOINTS to whatever walls are near
/// them; its rays cross the walls between.
pub fn rays_through_walls(
    grid: &mut OccupancyGrid,
    scan: &Scan,
    pose: (f32, f32, f32),
    observed_fp: i16,
    see_through_fp: i16,
) -> (u32, u32) {
    let cfg_g = *grid.cfg();
    let (w, h) = (grid.width(), grid.height());
    let (cell, x_min, y_min) = (cfg_g.cell, cfg_g.x_range.0, cfg_g.y_range.0);
    let log = grid.log_raw();
    let (sy, cy) = pose.2.sin_cos();
    let (mut crossed_n, mut judged) = (0u32, 0u32);
    for &((obx, oby), (bx, by)) in &scan.beams {
        let ex = pose.0 + cy * bx - sy * by;
        let ey = pose.1 + sy * bx + cy * by;
        let j = ((ex - x_min) / cell).floor() as i32;
        let i = ((ey - y_min) / cell).floor() as i32;
        if i < 0 || j < 0 || (i as usize) >= h || (j as usize) >= w {
            continue;
        }
        let ox = pose.0 + cy * obx - sy * oby;
        let oy = pose.1 + sy * obx + cy * oby;
        let oj = ((ox - x_min) / cell).floor() as i32;
        let oi = ((oy - y_min) / cell).floor() as i32;
        let mut crossed = false;
        crate::grid::bresenham(oi, oj, i, j, |ci, cj, _at_end| {
            if crossed || ci < 0 || cj < 0 || (ci as usize) >= h || (cj as usize) >= w {
                return;
            }
            if (ci - i).abs() <= 2 && (cj - j).abs() <= 2 {
                return;
            }
            if log[(ci as usize) * w + (cj as usize)] > see_through_fp {
                crossed = true;
            }
        });
        if crossed {
            crossed_n += 1;
            judged += 1;
        } else if log[(i as usize) * w + (j as usize)].abs() >= observed_fp {
            judged += 1;
        }
    }
    (crossed_n, judged)
}

#[allow(clippy::too_many_arguments)]
fn score_pose_with(
    grid: &mut OccupancyGrid,
    scan: &Scan,
    pose: (f32, f32, f32),
    clamp_m: f32,
    wall_threshold_fp: i16,
    observed_fp: i16,
    see_through_fp: Option<i16>,
) -> PoseAgreement {
    let field = grid.distance_field_shared(wall_threshold_fp);
    let cfg_g = *grid.cfg();
    let (w, h) = (grid.width(), grid.height());
    let (cell, x_min, y_min) = (cfg_g.cell, cfg_g.x_range.0, cfg_g.y_range.0);
    let log = grid.log_raw();

    let (sy, cy) = pose.2.sin_cos();
    let (mut sum, mut n_observed, mut n_beams) = (0.0_f32, 0u32, 0u32);
    let (mut long_sum, mut n_long) = (0.0_f32, 0u32);
    for &((obx, oby), (bx, by)) in &scan.beams {
        n_beams += 1;
        let is_long = (bx - obx).hypot(by - oby) >= LONG_BEAM_M;
        let ex = pose.0 + cy * bx - sy * by;
        let ey = pose.1 + sy * bx + cy * by;
        let j = ((ex - x_min) / cell).floor() as i32;
        let i = ((ey - y_min) / cell).floor() as i32;
        if i < 0 || j < 0 || (i as usize) >= h || (j as usize) >= w {
            continue; // off the map: nothing to compare against
        }
        if let Some(fp) = see_through_fp {
            let ox = pose.0 + cy * obx - sy * oby;
            let oy = pose.1 + sy * obx + cy * oby;
            let oj = ((ox - x_min) / cell).floor() as i32;
            let oi = ((oy - y_min) / cell).floor() as i32;
            let mut crossed = false;
            crate::grid::bresenham(oi, oj, i, j, |ci, cj, _at_end| {
                if crossed || ci < 0 || cj < 0 || (ci as usize) >= h || (cj as usize) >= w {
                    return;
                }
                // The last two cells before the endpoint are the
                // endpoint's own wall: exempt.
                if (ci - i).abs() <= 2 && (cj - j).abs() <= 2 {
                    return;
                }
                if log[(ci as usize) * w + (cj as usize)] > fp {
                    crossed = true;
                }
            });
            if crossed {
                sum += clamp_m;
                n_observed += 1;
                if is_long {
                    long_sum += clamp_m;
                    n_long += 1;
                }
                continue;
            }
        }
        let lo = log[(i as usize) * w + (j as usize)];
        if lo.abs() < observed_fp {
            continue; // unexplored cell: cannot judge this beam
        }
        let r = field[(i as usize) * w + (j as usize)].min(clamp_m);
        sum += r;
        n_observed += 1;
        if is_long {
            long_sum += r;
            n_long += 1;
        }
    }
    PoseAgreement {
        mean_residual_m: if n_observed > 0 {
            sum / n_observed as f32
        } else {
            0.0
        },
        long_residual_m: if n_long > 0 { long_sum / n_long as f32 } else { 0.0 },
        n_long,
        n_observed,
        n_beams,
    }
}

/// How many rival basins are worth carrying to the next viewpoint.
pub const MAX_BASINS: usize = 8;

/// The degeneracy test (see [`valley_at`]): how far a pose is slid, and
/// how little worse the slid pose may score and still be "just as good".
pub const VALLEY_SHIFT_M: f32 = 0.30;
pub const VALLEY_MARGIN_M: f32 = 0.015;

/// Whether the scan pins `pose` down, or leaves a valley through it: the
/// pose slid [`VALLEY_SHIFT_M`] in eight directions, the yaw kept, onto
/// floor the map knows, scored as the search scores. A slid pose within
/// [`VALLEY_MARGIN_M`] of the pose's own score, and itself acceptable, is
/// a valley: the scan constrains the pose across it and not along it —
/// a long plain wall, a corridor. Returns that direction (a unit vector)
/// when there is one.
///
/// The uniqueness test compares BASINS, seeds at least 0.4 m apart, and
/// a valley is not two basins but one long one: on the twin's
/// casa_arredata (2026-09-23) the boot confirmed a pose 1.7 m along the
/// living room's east wall from the truth at residual 0.001–0.03, and the
/// journeys after it walked on it.
pub fn valley_at(grid: &mut OccupancyGrid, scan: &Scan, pose: (f32, f32, f32), cfg: &RelocalizeConfig) -> Option<(f32, f32)> {
    let field = grid.distance_field_shared(cfg.wall_threshold_fp);
    let log: Vec<i16> = grid.log_raw().to_vec();
    let cfg_g = *grid.cfg();
    let (w, h) = (grid.width(), grid.height());
    let (cell, x_min, y_min) = (cfg_g.cell, cfg_g.x_range.0, cfg_g.y_range.0);
    let valid: Vec<(f32, f32)> = scan.endpoints_body().collect();
    if valid.is_empty() {
        return None;
    }
    let offsets = beam_offsets(&valid, pose.2);
    let score = |x: f32, y: f32| {
        let (sum, n) = score_offsets(x, y, &offsets, &field, &log, cfg.see_through_fp, w, h, x_min, y_min, cell, cfg.clamp_m);
        (sum / offsets.len() as f32, n)
    };
    let (own, _) = score(pose.0, pose.1);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::FRAC_PI_4;
        let (dx, dy) = (a.cos(), a.sin());
        let (x, y) = (pose.0 + VALLEY_SHIFT_M * dx, pose.1 + VALLEY_SHIFT_M * dy);
        let (j, i) = (((x - x_min) / cell).floor(), ((y - y_min) / cell).floor());
        if i < 0.0 || j < 0.0 || i as usize >= h || j as usize >= w || !grid.is_known_free(i as usize, j as usize) {
            continue;
        }
        let (slid, n) = score(x, y);
        if n >= cfg.min_beams_used && slid <= own + VALLEY_MARGIN_M && slid <= cfg.max_mean_residual_m {
            return Some((dx, dy));
        }
    }
    None
}

/// Search the grid for the best matching pose. Returns the global
/// minimum-residual candidate (ignoring acceptance — caller checks
/// `accepted` to decide whether to use the pose).
pub fn relocalize_against_grid(
    grid: &mut OccupancyGrid,
    scan: &Scan,
    cfg: &RelocalizeConfig,
) -> Option<RelocalizeResult> {
    // Cheap Arc clone of the cached field (no 100–200 KB copy) so we can
    // drop the mutable borrow before the search loop accesses immutable
    // grid methods.
    let field = grid.distance_field_shared(cfg.wall_threshold_fp);
    let log: Vec<i16> = grid.log_raw().to_vec();
    let cfg_g = *grid.cfg();
    let w = grid.width();
    let h = grid.height();
    let cell = cfg_g.cell;
    let x_min = cfg_g.x_range.0;
    let y_min = cfg_g.y_range.0;

    let valid: Vec<(f32, f32)> = scan.endpoints_body().collect();
    if (valid.len() as u32) < cfg.min_beams_used {
        return None;
    }

    // Free-cell candidate centres, computed once (shared by every yaw).
    let stride = cfg.coarse_xy_stride.max(1);
    let mut centres: Vec<(f32, f32)> = Vec::new();
    for ci in (0..h).step_by(stride) {
        for cj in (0..w).step_by(stride) {
            if !grid.is_known_free(ci, cj) {
                continue;
            }
            centres.push((
                x_min + (cj as f32 + 0.5) * cell,
                y_min + (ci as f32 + 0.5) * cell,
            ));
        }
    }
    if centres.is_empty() {
        return None;
    }

    let two_pi = 2.0 * std::f32::consts::PI;
    let coarse_yaw_bins = cfg.coarse_yaw_bins.max(1);
    let dyaw = two_pi / coarse_yaw_bins as f32;

    // Phase 1 — coarse pass, parallel over yaw bins (each bin is
    // independent: one offset table, one sweep over the centres). Each
    // bin keeps its own small top list; merged below. Keeping several
    // candidates (not just the winner) lets refinement examine
    // runners-up — in near-symmetric rooms the true pose routinely
    // coarse-scores second or third. Scoped threads, one chunk of yaw
    // bins per core, instead of a rayon dependency: the parallelism is
    // embarrassing and the pool would sit idle the rest of the session.
    const PER_YAW_TOP: usize = 4;
    let score_yaw_bin = |yi: usize| -> Vec<RelocalizeResult> {
        let yaw = -std::f32::consts::PI + yi as f32 * dyaw;
        let offsets = beam_offsets(&valid, yaw);
        let mut top: Vec<RelocalizeResult> = Vec::with_capacity(PER_YAW_TOP + 1);
        for &(cx, cy) in &centres {
            let (sum, n) = score_offsets(
                cx,
                cy,
                &offsets,
                &field,
                &log,
                cfg.see_through_fp,
                w,
                h,
                x_min,
                y_min,
                cell,
                cfg.clamp_m,
            );
            if n < cfg.min_beams_used {
                continue;
            }
            // Mean over EVERY beam — off-map beams carry the clamp.
            let mean = sum / (offsets.len() as f32);
            if top.len() == PER_YAW_TOP && mean >= top.last().unwrap().mean_residual_m {
                continue;
            }
            let cand = RelocalizeResult {
                pose: (cx, cy, yaw),
                mean_residual_m: mean,
                n_beams_used: n,
                runner_up: None,
                basins: Vec::new(),
                accepted: false,
            };
            let at = top.partition_point(|c| c.mean_residual_m <= mean);
            top.insert(at, cand);
            top.truncate(PER_YAW_TOP);
        }
        top
    };
    let n_threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(coarse_yaw_bins);
    let mut candidates: Vec<RelocalizeResult> = std::thread::scope(|scope| {
        let score_yaw_bin = &score_yaw_bin;
        let handles: Vec<_> = (0..n_threads)
            .map(|t| {
                scope.spawn(move || {
                    let mut out = Vec::new();
                    let mut yi = t;
                    while yi < coarse_yaw_bins {
                        if cfg.yaw_allowed(-std::f32::consts::PI + yi as f32 * dyaw, dyaw) {
                            out.extend(score_yaw_bin(yi));
                        }
                        yi += n_threads;
                    }
                    out
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| handle.join().expect("scoring cannot panic"))
            .collect()
    });
    if candidates.is_empty() {
        return None;
    }
    candidates.sort_by(|a, b| a.mean_residual_m.total_cmp(&b.mean_residual_m));

    // Deduplicate to the top-K spatially distinct seeds: a good pose is
    // surrounded by near-identical coarse candidates that would waste
    // the refinement budget re-examining the same basin.
    const TOP_K: usize = 5;
    const MIN_SEP_M: f32 = 0.40;
    const MIN_SEP_YAW: f32 = 0.60; // ~35°
    let mut seeds: Vec<RelocalizeResult> = Vec::with_capacity(TOP_K);
    for c in candidates {
        let dup = seeds.iter().any(|s| {
            let dx = s.pose.0 - c.pose.0;
            let dy = s.pose.1 - c.pose.1;
            let dyw = wrap_pi(s.pose.2 - c.pose.2).abs();
            dx * dx + dy * dy < MIN_SEP_M * MIN_SEP_M && dyw < MIN_SEP_YAW
        });
        if !dup {
            seeds.push(c);
        }
        if seeds.len() >= TOP_K {
            break;
        }
    }

    // Phase 2 — local refinement around every seed; global best wins, and
    // the best of the OTHER seeds is kept as the runner-up.
    let mut best: Option<RelocalizeResult> = None;
    let mut per_seed: Vec<RelocalizeResult> = Vec::with_capacity(seeds.len());
    let r_xy = cfg.refine_xy_radius as i32;
    let yaw_bins = cfg.refine_yaw_bins.max(1);
    let yaw_step = if yaw_bins == 1 {
        0.0
    } else {
        2.0 * cfg.refine_yaw_half_rad / (yaw_bins - 1) as f32
    };
    for seed in &seeds {
        let mut seed_best: Option<RelocalizeResult> = None;
        let (bx, by, byaw) = seed.pose;
        let bj = ((bx - x_min) / cell).floor() as i32;
        let bi = ((by - y_min) / cell).floor() as i32;
        for yi in 0..yaw_bins {
            let yaw = byaw - cfg.refine_yaw_half_rad + yi as f32 * yaw_step;
            if !cfg.yaw_allowed(yaw, 0.0) {
                continue;
            }
            let offsets = beam_offsets(&valid, yaw);
            for ddi in -r_xy..=r_xy {
                for ddj in -r_xy..=r_xy {
                    let ci = bi + ddi;
                    let cj = bj + ddj;
                    if ci < 0 || cj < 0 || (ci as usize) >= h || (cj as usize) >= w {
                        continue;
                    }
                    if !grid.is_known_free(ci as usize, cj as usize) {
                        continue;
                    }
                    let cx = x_min + (cj as f32 + 0.5) * cell;
                    let cy = y_min + (ci as f32 + 0.5) * cell;
                    let (sum, n) = score_offsets(
                        cx,
                        cy,
                        &offsets,
                        &field,
                        &log,
                        cfg.see_through_fp,
                        w,
                        h,
                        x_min,
                        y_min,
                        cell,
                        cfg.clamp_m,
                    );
                    if n < cfg.min_beams_used {
                        continue;
                    }
                    let mean = sum / (offsets.len() as f32);
                    let cand = RelocalizeResult {
                        pose: (cx, cy, wrap_pi(yaw)),
                        mean_residual_m: mean,
                        n_beams_used: n,
                        runner_up: None,
                        basins: Vec::new(),
                        accepted: false,
                    };
                    if seed_best.as_ref().is_none_or(|b| mean < b.mean_residual_m) {
                        seed_best = Some(cand.clone());
                    }
                    if best.as_ref().is_none_or(|b| mean < b.mean_residual_m) {
                        best = Some(cand);
                    }
                }
            }
        }
        if let Some(sb) = seed_best {
            per_seed.push(sb);
        }
    }

    let mut best = best.or_else(|| seeds.into_iter().next())?;
    best.pose.2 = wrap_pi(best.pose.2);
    // The runner-up: the best refined pose of a seed in another basin.
    best.runner_up = per_seed
        .iter()
        .filter(|r| {
            let dx = r.pose.0 - best.pose.0;
            let dy = r.pose.1 - best.pose.1;
            let dyw = wrap_pi(r.pose.2 - best.pose.2).abs();
            dx * dx + dy * dy >= MIN_SEP_M * MIN_SEP_M || dyw >= MIN_SEP_YAW
        })
        .min_by(|a, b| a.mean_residual_m.total_cmp(&b.mean_residual_m))
        .map(|r| (r.pose, r.mean_residual_m));
    // Every distinct basin, best first — the winner and its rivals.
    {
        let mut basins: Vec<((f32, f32, f32), f32)> = Vec::new();
        for r in std::iter::once(&best).chain(per_seed.iter()) {
            let far = basins.iter().all(|(p, _)| {
                let (dx, dy) = (p.0 - r.pose.0, p.1 - r.pose.1);
                dx * dx + dy * dy >= MIN_SEP_M * MIN_SEP_M
                    || wrap_pi(p.2 - r.pose.2).abs() >= MIN_SEP_YAW
            });
            if far {
                basins.push((r.pose, r.mean_residual_m));
            }
        }
        basins.sort_by(|a, b| a.1.total_cmp(&b.1));
        basins.truncate(MAX_BASINS);
        best.basins = basins;
    }
    let unique = best
        .runner_up
        .is_none_or(|(_, r)| best.mean_residual_m <= cfg.uniqueness_ratio * r);
    // What the search actually had to work with, for the debug line below.
    let probe_beams = scan.endpoints_body().count().max(1) as f32;
    if std::env::var_os("RELOC_DEBUG").is_some() {
        eprintln!(
            "    reloc: best ({:.2}, {:.2}, {:.0}°) residual {:.4} beams {}/{} share {:.2} runner-up {:?}",
            best.pose.0, best.pose.1, best.pose.2.to_degrees(), best.mean_residual_m,
            best.n_beams_used, probe_beams as u32, best.n_beams_used as f32 / probe_beams,
            best.runner_up.map(|(p, r)| (format!("({:.2},{:.2})", p.0, p.1), r)),
        );
    }
    best.accepted = best.mean_residual_m <= cfg.max_mean_residual_m
        && best.n_beams_used >= cfg.min_beams_used
        && unique;
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{GridConfig, OccupancyGrid};

    fn make_test_room() -> OccupancyGrid {
        // 4×4 m square room, walls at ±2 m, room is "L"-shaped to break
        // 4-fold symmetry: a chunk is missing in the +x/+y quadrant so
        // the relocalize candidate can be unambiguous.
        let mut g = OccupancyGrid::new(GridConfig {
            x_range: (-2.5, 2.5),
            y_range: (-2.5, 2.5),
            cell: 0.05,
        });
        // Outer walls — cast each ray a few times so the wall cells
        // accumulate enough log-odds to clear a reasonable `wall_threshold_fp`.
        let n = 200;
        for _ in 0..4 {
            for i in 0..n {
                let t = -2.0 + 4.0 * (i as f32 / (n - 1) as f32);
                g.integrate_ray(0.0, 0.0, t, 2.0, true);
                g.integrate_ray(0.0, 0.0, t, -2.0, true);
                g.integrate_ray(0.0, 0.0, 2.0, t, true);
                g.integrate_ray(0.0, 0.0, -2.0, t, true);
            }
        }
        // Asymmetric divider.
        for _ in 0..4 {
            for i in 0..n / 2 {
                let t = 0.0 + 2.0 * (i as f32 / ((n / 2) as f32));
                g.integrate_ray(0.0, 0.0, t, 0.5, true);
            }
        }
        g
    }

    /// Two rooms side by side, the right one a metre narrower, a 360° scan
    /// taken in the left one. Put the scan in the right room at the same
    /// distance from the shared wall: the beams toward the shared wall
    /// agree, and the beams the other way run THROUGH the right room's far
    /// wall to end in territory the map never saw. The endpoint judge
    /// skips those as unjudgeable and is left with the agreeing half — the
    /// office-fits-the-bedroom alias exactly. The ray judge sees the wall
    /// they crossed.
    #[test]
    fn the_ray_judge_sees_through_the_far_wall() {
        let mut g = OccupancyGrid::new(GridConfig {
            x_range: (-4.5, 4.5),
            y_range: (-2.5, 2.5),
            cell: 0.05,
        });
        // Left room x ∈ [-4, 0], right room x ∈ [0, 3], y ∈ [-2, 2]; each
        // inked from its own centre so no ray crosses the shared wall
        // while drawing it.
        let n = 400;
        for _ in 0..4 {
            for k in 0..n {
                let f = k as f32 / (n - 1) as f32;
                let t = -4.0 + 4.0 * f;
                g.integrate_ray(-2.0, 0.0, t, 2.0, true);
                g.integrate_ray(-2.0, 0.0, t, -2.0, true);
                let tr = 3.0 * f;
                g.integrate_ray(1.5, 0.0, tr, 2.0, true);
                g.integrate_ray(1.5, 0.0, tr, -2.0, true);
                let u = -2.0 + 4.0 * f;
                g.integrate_ray(-2.0, 0.0, -4.0, u, true);
                g.integrate_ray(-2.0, 0.0, 0.0, u, true);
                g.integrate_ray(1.5, 0.0, 3.0, u, true);
                g.integrate_ray(1.5, 0.0, 0.0, u, true);
            }
        }
        // A 360° scan from (-2, 0): ranges to the left room's walls.
        let (mut angles, mut ranges) = (Vec::new(), Vec::new());
        for k in 0..180 {
            let a = -std::f32::consts::PI + k as f32 * (2.0 * std::f32::consts::PI / 180.0);
            let (dx, dy) = (a.cos(), a.sin());
            let tx = if dx > 1e-6 { 2.0 / dx } else if dx < -1e-6 { -2.0 / dx } else { f32::INFINITY };
            let ty = if dy > 1e-6 { 2.0 / dy } else if dy < -1e-6 { -2.0 / dy } else { f32::INFINITY };
            angles.push(a);
            ranges.push(tx.min(ty));
        }
        let scan = Scan::from_polar(&angles, &ranges, (0.0, 0.0), 0.05);
        let truth = (-2.0, 0.0, 0.0);
        // The alias: 2 m from the shared wall inside the right room, whose
        // far wall is only 1 m beyond it.
        let alias = (2.0, 0.0, 0.0);
        let eyes_shut_truth = score_pose(&mut g, &scan, truth, 0.5, 200, 50);
        let eyes_shut_alias = score_pose(&mut g, &scan, alias, 0.5, 200, 50);
        assert!(eyes_shut_truth.mean_residual_m < 0.05, "{eyes_shut_truth:?}");
        assert!(
            eyes_shut_alias.mean_residual_m < 0.05,
            "the endpoint judge is expected to be fooled: {eyes_shut_alias:?}"
        );
        let rays_truth = score_pose_rays(&mut g, &scan, truth, 0.5, 200, 50, 300);
        let rays_alias = score_pose_rays(&mut g, &scan, alias, 0.5, 200, 50, 300);
        assert!(rays_truth.mean_residual_m < 0.05, "the truth crosses nothing: {rays_truth:?}");
        assert!(
            rays_alias.mean_residual_m > 0.10,
            "the beams that run through the far wall must count: {rays_alias:?}"
        );
    }

    #[test]
    fn valley_in_a_corridor_none_in_a_room() {
        // A corridor 1 m wide and 5 m long, inked from along its axis.
        let mut g = OccupancyGrid::new(GridConfig { x_range: (-3.0, 3.0), y_range: (-1.0, 1.0), cell: 0.05 });
        for _ in 0..4 {
            for k in 0..=100 {
                let x = -2.4 + 4.8 * k as f32 / 100.0;
                g.integrate_ray(x, 0.0, x, 0.5, true);
                g.integrate_ray(x, 0.0, x, -0.5, true);
            }
            for k in 0..=20 {
                let y = -0.45 + 0.9 * k as f32 / 20.0;
                g.integrate_ray(0.0, y, 2.5, y, true);
                g.integrate_ray(0.0, y, -2.5, y, true);
            }
        }
        // Seen from its middle with a short reach: the two side walls only.
        let (angles, ranges): (Vec<f32>, Vec<f32>) = (0..36)
            .map(|k| -std::f32::consts::FRAC_PI_2 + k as f32 / 35.0 * std::f32::consts::PI)
            .map(|a| (a, g.cast_ray(0.0, 0.0, a, 0.9)))
            .filter(|(_, r)| *r > 0.0)
            .unzip();
        let scan = Scan::from_polar(&angles, &ranges, (0.0, 0.0), 1e-6);
        let cfg = RelocalizeConfig { min_beams_used: 10, ..RelocalizeConfig::default() };
        let along = valley_at(&mut g, &scan, (0.0, 0.0, 0.0), &cfg).expect("a corridor's middle is a valley");
        assert!(along.0.abs() > 0.9, "the valley runs along the corridor: {along:?}");

        // The L-shaped room, seen whole: pinned down.
        let mut room = make_test_room();
        let truth = (0.5_f32, -0.5_f32, 0.0_f32);
        let (angles, ranges): (Vec<f32>, Vec<f32>) = (0..36)
            .map(|k| -std::f32::consts::FRAC_PI_2 + k as f32 / 35.0 * std::f32::consts::PI)
            .map(|a| (a, room.cast_ray(truth.0, truth.1, truth.2 + a, 4.0)))
            .filter(|(_, r)| *r > 0.0)
            .unzip();
        let scan = Scan::from_polar(&angles, &ranges, (0.0, 0.0), 1e-6);
        assert!(valley_at(&mut room, &scan, truth, &RelocalizeConfig::default()).is_none());
    }

    #[test]
    fn relocalize_finds_known_pose() {
        let mut grid = make_test_room();
        // Simulated scan: at ground truth (0.5, -0.5, 0.0) cast 36 beams
        // and use the grid raycasts as ranges.
        let truth = (0.5_f32, -0.5_f32, 0.0_f32);
        let n_beams = 36;
        let mut angles = Vec::new();
        let mut ranges = Vec::new();
        for k in 0..n_beams {
            // ±90° fan in body frame.
            let a = -std::f32::consts::FRAC_PI_2
                + (k as f32 / (n_beams - 1) as f32) * std::f32::consts::PI;
            let r = grid.cast_ray(truth.0, truth.1, truth.2 + a, 4.0);
            if r > 0.0 {
                angles.push(a);
                ranges.push(r);
            }
        }
        let scan = Scan::from_polar(&angles, &ranges, (0.0, 0.0), 1e-6);
        let cfg = RelocalizeConfig::default();
        let res = relocalize_against_grid(&mut grid, &scan, &cfg)
            .expect("relocalize returns a candidate");
        assert!(
            res.accepted,
            "expected accepted, got mean_residual={:.3} m, n={}",
            res.mean_residual_m, res.n_beams_used
        );
        // Should land within a couple of cells of ground truth and within
        // a few degrees of the right yaw.
        let dx = res.pose.0 - truth.0;
        let dy = res.pose.1 - truth.1;
        let dist = (dx * dx + dy * dy).sqrt();
        assert!(
            dist < 0.20,
            "position {:.2} m off truth ({:?} vs {:?})",
            dist,
            res.pose,
            truth
        );
        let dyaw = (res.pose.2 - truth.2).abs();
        assert!(
            dyaw < 0.20 || (2.0 * std::f32::consts::PI - dyaw) < 0.20,
            "yaw {:.1}° off truth",
            dyaw.to_degrees()
        );
    }
}
