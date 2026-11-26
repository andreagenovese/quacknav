//! A Bayes filter on the map's own cells, for a duck that is lost on a map
//! it has.
//!
//! The one-shot searches ask one view where it fits and gate the answer; a
//! view through a 45° wedge fits in several places, and the gates throw
//! most answers away. Here nothing is thrown away: a belief over (heading
//! offset, y, x) is carried by odometry and multiplied by what every view
//! says of every place — the stands' views and, more weakly, what the duck
//! sees a second at a time while it walks. Places that fit one view by
//! chance stop fitting as the duck moves on.
//!
//! The heading is the gyro's, carried across the carry; the belief keeps a
//! few offsets around it (it drifts by degrees, not tens). The position
//! starts uniform over the floor the map knows free.
//!
//! The filter only ranks places, and ranks them even when the true one is
//! not on the map yet. So the verdict needs two things: most of the belief
//! within a step of its peak, and the last stand's view fitting there in
//! absolute terms.
//!
//! Measured on Pollen's ground-truth sessions (2026-11-21, 72 kidnaps cut
//! out of two recordings), the filter alone with a window of ±14°: 55 within
//! 15 cm, 4 between 15 and 17 cm, 13 never answered (±8°: 46, 2, 24; the
//! gyro's hint is 9 to 13° off late in one recording). On the twin (144
//! carries, falls and falls with a carry): 115 right and none wrong, against
//! 104 and 4 for the searches it replaces.

use crate::grid::OccupancyGrid;
use crate::pose_graph::{between, compose, wrap_pi};
use crate::submap::Pose2;

#[derive(Debug, Clone, Copy)]
pub struct GridFilterConfig {
    /// Heading offsets around the gyro's hint: ± this many steps of `yaw_step_rad`.
    pub yaw_steps: i32,
    pub yaw_step_rad: f32,
    /// A view's mean distance to the walls, worse than the best place's by
    /// this much, makes a place e times less likely.
    pub scale_m: f32,
    /// A walking second counts this many times less than a stand.
    pub walk_scale: f32,
    /// The share of the belief spread back over the whole floor at every view.
    pub uniform_mix: f32,
    /// Odometry's blur: a floor and a share of the distance walked.
    pub sigma0_m: f32,
    pub sigma_per_m: f32,
    /// The verdict: this much of the belief within `radius_m` of the peak...
    pub mass: f32,
    pub radius_m: f32,
    /// ...after this many stands, this far apart...
    pub min_stands: u32,
    pub min_travel_m: f32,
    /// ...and the stand's view no farther than this from the walls there.
    pub fit_m: f32,
    /// ...and the place explains the stands before it: carried back by
    /// odometry, the joined views of the last `back_stands` stands fit
    /// there within `back_fit_m`. Without it the belief, which only ranks
    /// places, gathers on one while no view fits anywhere — a duck set down
    /// where the map has nothing — and the first view that does fit there
    /// passes for a verdict (10 false ones in 72 real carries with the map
    /// erased around the duck, 2 with one stand asked, none with two; lab,
    /// 2026-11-23). 0 asks nothing.
    pub back_stands: u32,
    pub back_fit_m: f32,
    /// "This is not on my map": this many stands in a row whose joined view
    /// fits nowhere on the map within `off_fit_m`. On 72 real carries (lab,
    /// 2026-11-23), 6 stands and 5 cm: never called before a right verdict
    /// (0 of 46), called in 6 of the 26 never found, and in 50 of 72 with
    /// the map erased within 0.5 m of the duck's path, after about a
    /// minute. 0 never calls it.
    pub off_stands: u32,
    pub off_fit_m: f32,
    /// "None of these": a hypothesis beside the map's cells that the duck
    /// stands nowhere the odometry can follow on the map — where the map has
    /// nothing. It scores each view as a belief spread anew over the whole
    /// floor would (the mean of every cell's likelihood), with no memory of
    /// the stands before: lookalikes that fit one view each, never the same
    /// place along the walk. The map's cells keep that memory, so on the map
    /// the place the duck walks through outscores it, and off the map it
    /// gathers the belief. A cell's view is scored no better than at
    /// `none_floor_m` here (0: as it is). It starts with `none_prior` of the
    /// belief and gets that share of `uniform_mix` back at every view. A
    /// verdict's 90 % is then asked of the map and this together; past
    /// `none_mass` the duck is off its map. Off unless `none`.
    pub none: bool,
    pub none_floor_m: f32,
    pub none_prior: f32,
    pub none_mass: f32,
    /// The verdict asks the stands' joined view to see at least this much
    /// of the circle round the duck, in degrees (10° bins); a lookalike
    /// that follows a narrow view along the walk must then fit all round
    /// too. 0 asks nothing.
    pub min_span_deg: f32,
    /// With no heading at all (a cold boot: the duck may have been turned
    /// while off), the filter is built over the whole circle in steps of
    /// `circle_step_rad` (see [`GridFilter::new_circle`]), the walking
    /// seconds left out, and narrows to the usual window round the heading
    /// the belief has chosen once `circle_narrow_mass` of it stands within
    /// that window.
    pub circle_step_rad: f32,
    pub circle_narrow_mass: f32,
    /// A verdict of a filter born with no heading asks this much of the
    /// belief within `radius_m` instead of `mass`: some 12 times the
    /// headings hold as many more lookalikes. On the 72 real carries with
    /// the heading thrown away (2026-11-26): at 0.9, 22 right and 5 wrong
    /// besides the 3 every search gets wrong; at 0.95, 19 right and none.
    pub circle_mass: f32,
    /// A point's distance to the walls counts up to this.
    pub clamp_m: f32,
    pub wall_fp: i16,
    pub free_fp: i16,
}

impl Default for GridFilterConfig {
    fn default() -> Self {
        Self {
            yaw_steps: 7,
            yaw_step_rad: 2.0_f32.to_radians(),
            scale_m: 0.01,
            walk_scale: 3.0,
            uniform_mix: 0.02,
            sigma0_m: 0.02,
            sigma_per_m: 0.10,
            mass: 0.9,
            radius_m: 0.15,
            min_stands: 2,
            min_travel_m: 0.15,
            fit_m: 0.04,
            back_stands: 1,
            back_fit_m: 0.05,
            off_stands: 6,
            off_fit_m: 0.05,
            none: false,
            none_floor_m: 0.0,
            none_prior: 0.2,
            none_mass: 0.9,
            min_span_deg: 0.0,
            circle_step_rad: 4.0_f32.to_radians(),
            circle_narrow_mass: 0.95,
            circle_mass: 0.95,
            clamp_m: 0.10,
            wall_fp: 150,
            free_fp: -50,
        }
    }
}

pub struct GridFilter {
    cfg: GridFilterConfig,
    w: usize,
    h: usize,
    cell: f32,
    x0: f32,
    y0: f32,
    /// Distance to the nearest wall, clamped.
    dist: Vec<f32>,
    free: Vec<bool>,
    n_free: usize,
    /// `nd` planes of `h * w`.
    belief: Vec<f32>,
    /// The share of the belief on "none of these" (`GridFilterConfig::none`).
    none: f32,
    nd: usize,
    /// The heading offsets: `bias + (k - steps) * step` for `k < nd`. The
    /// config's window round the gyro's hint (bias 0), or the whole circle
    /// (`circle`) until it narrows round the heading it has chosen.
    steps: i32,
    step: f32,
    bias: f32,
    circle: bool,
    /// Born over the whole circle (it keeps the stricter verdict once narrowed).
    cold: bool,
    /// The odometry-carried pose at the last view.
    prev: Option<Pose2>,
    stands: u32,
    first: Option<Pose2>,
    /// How far the heading has turned from stand to stand, summed (rad).
    turned: f32,
    last_stand: Option<Pose2>,
    /// The last stands that gave no verdict: where odometry had the duck
    /// and the joined view it had there (see `GridFilterConfig::back_stands`).
    past: std::collections::VecDeque<(Pose2, Vec<(f32, f32)>)>,
}

/// The peak of the belief and how much of it stands around the peak.
#[derive(Debug, Clone, Copy)]
pub struct Peak {
    pub pose: Pose2,
    pub mass: f32,
}

impl GridFilter {
    /// A filter on the map as it stands; `None` on a map with no free floor.
    pub fn new(grid: &mut OccupancyGrid, cfg: GridFilterConfig) -> Option<Self> {
        let (w, h) = (grid.width(), grid.height());
        let g = *grid.cfg();
        let field = grid.distance_field_shared(cfg.wall_fp - 1);
        let dist: Vec<f32> = field.iter().map(|d| d.min(cfg.clamp_m)).collect();
        let log = grid.log_raw();
        // The floor the map knows free, two cells out, never a wall.
        let known: Vec<bool> = log.iter().map(|&l| l <= cfg.free_fp).collect();
        let mut free = vec![false; w * h];
        for i in 0..h {
            for j in 0..w {
                if log[i * w + j] >= cfg.wall_fp {
                    continue;
                }
                // Two rounds of 4-neighbour dilation: within two steps.
                'near: for di in -2i32..=2 {
                    for dj in -2i32..=2 {
                        if di.abs() + dj.abs() > 2 {
                            continue;
                        }
                        let (a, b) = (i as i32 + di, j as i32 + dj);
                        if a >= 0 && b >= 0 && (a as usize) < h && (b as usize) < w && known[a as usize * w + b as usize] {
                            free[i * w + j] = true;
                            break 'near;
                        }
                    }
                }
            }
        }
        let n_free = free.iter().filter(|&&f| f).count();
        if n_free == 0 {
            return None;
        }
        let nd = (2 * cfg.yaw_steps + 1) as usize;
        let mut f = Self { cfg, w, h, cell: g.cell, x0: g.x_range.0, y0: g.y_range.0, dist, free, n_free, belief: Vec::new(), none: 0.0, nd, steps: cfg.yaw_steps, step: cfg.yaw_step_rad, bias: 0.0, circle: false, cold: false, prev: None, stands: 0, first: None, turned: 0.0, last_stand: None, past: std::collections::VecDeque::new() };
        f.restart();
        Some(f)
    }

    /// A filter with no heading to go by: every heading of the circle, in
    /// steps of `circle_step_rad`. Some 11 times a stand's work at 2°
    /// (250–280 ms on the Mac against 23–25 ms, real recordings,
    /// 2026-11-26), so 4° steps and no walking seconds until it narrows.
    pub fn new_circle(grid: &mut OccupancyGrid, cfg: GridFilterConfig) -> Option<Self> {
        let mut f = Self::new(grid, cfg)?;
        f.step = cfg.circle_step_rad;
        f.steps = (std::f32::consts::PI / f.step).floor() as i32;
        // One heading fewer than the full span when it would close the
        // circle on itself (−180° and +180° are one).
        f.nd = (2 * f.steps + 1).min((std::f32::consts::TAU / f.step).round() as i32) as usize;
        (f.circle, f.cold) = (true, true);
        f.restart();
        Some(f)
    }

    /// Whether the headings searched are still the whole circle.
    pub fn is_circle(&self) -> bool {
        self.circle
    }

    /// The whole circle no longer: once `circle_narrow_mass` of the belief
    /// stands within the usual window round its heaviest heading, the
    /// filter goes on over that window alone, at the usual step.
    fn narrow(&mut self) {
        let n = self.w * self.h;
        let marg: Vec<f64> = (0..self.nd).map(|k| self.belief[k * n..(k + 1) * n].iter().map(|&v| f64::from(v)).sum()).collect();
        let total: f64 = marg.iter().sum();
        let Some(kb) = (0..self.nd).max_by(|&a, &b| marg[a].total_cmp(&marg[b])) else { return };
        let centre = self.delta(kb);
        let half = self.cfg.yaw_steps as f32 * self.cfg.yaw_step_rad + 0.5 * self.step;
        let within: f64 = (0..self.nd).filter(|&k| wrap_pi(self.delta(k) - centre).abs() <= half).map(|k| marg[k]).sum();
        if total <= 0.0 || within / total < f64::from(self.cfg.circle_narrow_mass) {
            return;
        }
        let (old, old_nd, old_step, old_steps, old_bias) = (std::mem::take(&mut self.belief), self.nd, self.step, self.steps, self.bias);
        (self.steps, self.step, self.bias, self.circle) = (self.cfg.yaw_steps, self.cfg.yaw_step_rad, centre, false);
        self.nd = (2 * self.steps + 1) as usize;
        let mut belief = vec![0.0f32; self.nd * n];
        for k in 0..self.nd {
            // The old heading nearest this one; its plane shared among the
            // new headings that fall on it.
            let d = wrap_pi(self.delta(k) - old_bias);
            let ko = ((d / old_step).round() as i32 + old_steps).rem_euclid(old_nd as i32) as usize;
            belief[k * n..(k + 1) * n].copy_from_slice(&old[ko * n..(ko + 1) * n]);
        }
        self.belief = belief;
        self.normalise_with(true);
    }

    /// Whether the filter was built on a grid of this shape.
    pub fn fits(&self, grid: &OccupancyGrid) -> bool {
        let g = grid.cfg();
        self.w == grid.width() && self.h == grid.height() && self.x0 == g.x_range.0 && self.y0 == g.y_range.0
    }

    /// Back to knowing nothing of the position (a hand carried the duck).
    pub fn restart(&mut self) {
        self.none = if self.cfg.none { self.cfg.none_prior } else { 0.0 };
        let u = (1.0 - self.none) / (self.n_free * self.nd) as f32;
        self.belief = (0..self.nd).flat_map(|_| self.free.iter().map(move |&f| if f { u } else { 0.0 })).collect();
        self.prev = None;
        self.stands = 0;
        self.first = None;
        self.turned = 0.0;
        self.last_stand = None;
        self.past.clear();
    }

    /// A stand that gave no verdict, kept for the next ones to answer to.
    pub fn remember(&mut self, at: Pose2, composite: &[(f32, f32)]) {
        self.past.push_back((at, composite.to_vec()));
        while self.past.len() > self.cfg.back_stands.max(1) as usize {
            self.past.pop_front();
        }
    }

    pub fn stands(&self) -> u32 {
        self.stands
    }

    /// The share of the belief on "none of these".
    pub fn none(&self) -> f32 {
        self.none
    }

    pub fn cfg(&self) -> &GridFilterConfig {
        &self.cfg
    }

    /// What a stand's judgement can read, one JSON object: for the lab
    /// that asks whether a learned judge could decide sooner than the fixed
    /// bars (`scripts/reloc-lab/judge`). `travel` from the first stand,
    /// `mass` at the peak and `rival` the most of the belief standing
    /// anywhere two radii or more from it, `fit` of the joined view at the
    /// peak, `back` of the stand before carried back there, `anywhere` the
    /// best fit on the whole map.
    pub fn features(&self, at: Pose2, composite: &[(f32, f32)]) -> String {
        let peak = self.peak(at.2);
        let fit = self.fit(composite, peak.pose, at.2);
        let back = fit.and_then(|(_, pose)| {
            let (then, view) = self.past.back()?;
            let r = ((0.10 / self.cell).ceil() as i32).max(2);
            self.fit_within(view, compose(pose, between(at, *then)), then.2, r).map(|v| v.0)
        });
        // The rival: the heaviest disc whose centre is two radii or more away.
        let (w, h, n) = (self.w, self.h, self.w * self.h);
        let r = (self.cfg.radius_m / self.cell).round() as i32;
        let (pi, pj) = (((peak.pose.1 - self.y0) / self.cell).floor() as i32, ((peak.pose.0 - self.x0) / self.cell).floor() as i32);
        let mut m = vec![0.0f32; n];
        for k in 0..self.nd {
            for c in 0..n {
                m[c] += self.belief[k * n + c];
            }
        }
        let mut rival = 0.0f32;
        let step = r.max(1);
        let mut i = 0;
        while i < h as i32 {
            let mut j = 0;
            while j < w as i32 {
                if (i - pi).abs().max((j - pj).abs()) >= 2 * r {
                    let mut s = 0.0;
                    for a in (i - r).max(0)..=(i + r).min(h as i32 - 1) {
                        for b in (j - r).max(0)..=(j + r).min(w as i32 - 1) {
                            s += m[a as usize * w + b as usize];
                        }
                    }
                    rival = rival.max(s);
                }
                j += step;
            }
            i += step;
        }
        let travel = self.first.map_or(0.0, |f| (at.0 - f.0).hypot(at.1 - f.1));
        let num = |v: Option<f32>| v.map_or("null".to_string(), |v| format!("{v:.4}"));
        format!(
            "{{\"n\":{},\"none\":{:.4},\"travel\":{travel:.3},\"turned\":{:.3},\"points\":{},\"mass\":{:.4},\"rival\":{rival:.4},\"fit\":{},\"back\":{},\"anywhere\":{},\"peak\":[{:.3},{:.3},{:.4}],\"at\":[{:.3},{:.3},{:.4}]}}",
            self.stands, self.none, self.turned, composite.len(), peak.mass, num(fit.map(|f| f.0)), num(back), num(self.fit_anywhere(composite, at.2)),
            peak.pose.0, peak.pose.1, peak.pose.2, at.0, at.1, at.2
        )
    }

    fn delta(&self, k: usize) -> f32 {
        self.bias + (k as i32 - self.steps) as f32 * self.step
    }

    /// The map's cells and "none of these" back to a sum of one; `keep_none`
    /// leaves "none of these" as it is and scales the map's to the rest.
    fn normalise_with(&mut self, keep_none: bool) {
        let s: f64 = self.belief.iter().map(|&v| f64::from(v)).sum();
        if s > 1e-30 {
            let k = if keep_none {
                (f64::from(1.0 - self.none) / s) as f32
            } else {
                let t = s + f64::from(self.none);
                self.none = (f64::from(self.none) / t) as f32;
                (1.0 / t) as f32
            };
            self.belief.iter_mut().for_each(|v| *v *= k);
        } else {
            let (prev, stands, first) = (self.prev, self.stands, self.first);
            self.restart();
            (self.prev, self.stands, self.first) = (prev, stands, first);
        }
    }

    fn normalise(&mut self) {
        self.normalise_with(false);
    }

    /// Odometry since the last view: every heading offset's plane slides by
    /// its own vector and blurs with the distance.
    fn advance(&mut self, at: Pose2) {
        let Some(prev) = self.prev else { return };
        let d = between(prev, at);
        let sigma = self.cfg.sigma0_m.hypot(self.cfg.sigma_per_m * d.0.hypot(d.1)) / self.cell;
        let (w, h, n) = (self.w, self.h, self.w * self.h);
        let radius = (4.0 * sigma).ceil().max(1.0) as i32;
        let kernel: Vec<f32> = {
            let k: Vec<f32> = (-radius..=radius).map(|i| (-0.5 * (i as f32 / sigma).powi(2)).exp()).collect();
            let s: f32 = k.iter().sum();
            k.iter().map(|v| v / s).collect()
        };
        let mut tmp = vec![0.0f32; n];
        let mut tmp2 = vec![0.0f32; n];
        for k in 0..self.nd {
            let hd = prev.2 + self.delta(k);
            let (sx, sy) = ((hd.cos() * d.0 - hd.sin() * d.1) / self.cell, (hd.sin() * d.0 + hd.cos() * d.1) / self.cell);
            let plane = &mut self.belief[k * n..(k + 1) * n];
            // Bilinear shift: out[i][j] = in[i - sy][j - sx].
            let (fx, fy) = (sx.floor(), sy.floor());
            let (ax, ay) = (sx - fx, sy - fy);
            let (ox, oy) = (fx as i32, fy as i32);
            for i in 0..h as i32 {
                for j in 0..w as i32 {
                    let at = |a: i32, b: i32| -> f32 {
                        if a >= 0 && b >= 0 && (a as usize) < h && (b as usize) < w { plane[a as usize * w + b as usize] } else { 0.0 }
                    };
                    let (i0, j0) = (i - oy, j - ox);
                    tmp[i as usize * w + j as usize] = (1.0 - ay) * ((1.0 - ax) * at(i0, j0) + ax * at(i0, j0 - 1)) + ay * ((1.0 - ax) * at(i0 - 1, j0) + ax * at(i0 - 1, j0 - 1));
                }
            }
            // Separable Gaussian, nothing beyond the edges.
            for i in 0..h {
                for j in 0..w as i32 {
                    let mut s = 0.0;
                    for (q, kv) in kernel.iter().enumerate() {
                        let b = j + q as i32 - radius;
                        if b >= 0 && (b as usize) < w {
                            s += kv * tmp[i * w + b as usize];
                        }
                    }
                    tmp2[i * w + j as usize] = s;
                }
            }
            for i in 0..h as i32 {
                for j in 0..w {
                    let mut s = 0.0;
                    for (q, kv) in kernel.iter().enumerate() {
                        let a = i + q as i32 - radius;
                        if a >= 0 && (a as usize) < h {
                            s += kv * tmp2[a as usize * w + j];
                        }
                    }
                    plane[i as usize * w + j] = s;
                }
            }
        }
        // The heading offset drifts a little too.
        if self.nd > 1 {
            let kd: [f32; 3] = {
                let e = (-0.5f32 / 0.25).exp();
                [e / (1.0 + 2.0 * e), 1.0 / (1.0 + 2.0 * e), e / (1.0 + 2.0 * e)]
            };
            let old = self.belief.clone();
            for k in 0..self.nd {
                let (lo, hi) = (k.saturating_sub(1), (k + 1).min(self.nd - 1));
                for c in 0..n {
                    self.belief[k * n + c] = if self.free[c] { kd[0] * old[lo * n + c] + kd[1] * old[k * n + c] + kd[2] * old[hi * n + c] } else { 0.0 };
                }
            }
        }
        // What odometry carries off the floor is the blur's, not evidence.
        self.normalise_with(true);
    }

    /// The points' cell offsets at a heading, and how many fall off any map.
    fn offsets(&self, pts: &[(f32, f32)], yaw: f32) -> Vec<(i32, i32)> {
        let (c, s) = (yaw.cos(), yaw.sin());
        pts.iter().map(|&(x, y)| (((s * x + c * y) / self.cell).round() as i32, ((c * x - s * y) / self.cell).round() as i32)).collect()
    }

    /// The view's mean clamped distance to the walls with the body at cell (i, j).
    fn cost_at(&self, off: &[(i32, i32)], i: i32, j: i32) -> f32 {
        let (w, h) = (self.w as i32, self.h as i32);
        let mut s = 0.0;
        for &(di, dj) in off {
            let (a, b) = (i + di, j + dj);
            s += if a >= 0 && b >= 0 && a < h && b < w { self.dist[(a * w + b) as usize] } else { self.cfg.clamp_m };
        }
        s / off.len() as f32
    }

    /// A view from the odometry-carried pose `at` (its heading is the gyro's
    /// hint): `pts` in the body's frame there. A stand's view, or a walking
    /// second's (`walk`), which weighs less.
    pub fn observe(&mut self, at: Pose2, pts: &[(f32, f32)], walk: bool) {
        if walk && self.circle {
            return;
        }
        self.advance(at);
        self.prev = Some(at);
        if pts.is_empty() {
            return;
        }
        let n = self.w * self.h;
        let scale = self.cfg.scale_m * if walk { self.cfg.walk_scale } else { 1.0 };
        let mut cost = vec![0.0f32; self.nd * n];
        let mut best = f32::INFINITY;
        for k in 0..self.nd {
            let off = self.offsets(pts, at.2 + self.delta(k));
            for i in 0..self.h {
                for j in 0..self.w {
                    let c = i * self.w + j;
                    if self.free[c] {
                        let v = self.cost_at(&off, i as i32, j as i32);
                        cost[k * n + c] = v;
                        best = best.min(v);
                    }
                }
            }
        }
        for k in 0..self.nd {
            for c in 0..n {
                if self.free[c] {
                    self.belief[k * n + c] *= (-(cost[k * n + c] - best) / scale).exp();
                }
            }
        }
        let with_none = self.cfg.none;
        if with_none {
            let floor = self.cfg.none_floor_m;
            let mut sum = 0.0f64;
            for k in 0..self.nd {
                for c in 0..n {
                    if self.free[c] {
                        sum += f64::from((-(cost[k * n + c].max(floor) - best).max(0.0) / scale).exp());
                    }
                }
            }
            self.none *= (sum / (self.n_free * self.nd) as f64) as f32;
        }
        self.normalise();
        if self.cfg.uniform_mix > 0.0 {
            let share = if with_none { self.cfg.none_prior } else { 0.0 };
            let u = self.cfg.uniform_mix * (1.0 - share) / (self.n_free * self.nd) as f32;
            let keep = 1.0 - self.cfg.uniform_mix;
            self.none = keep * self.none + self.cfg.uniform_mix * share;
            for k in 0..self.nd {
                for c in 0..n {
                    if self.free[c] {
                        self.belief[k * n + c] = keep * self.belief[k * n + c] + u;
                    }
                }
            }
        }
        if !walk && self.circle {
            self.narrow();
        }
        if !walk {
            self.stands += 1;
            self.first.get_or_insert(at);
            if let Some(l) = self.last_stand.replace(at) {
                self.turned += wrap_pi(at.2 - l.2).abs();
            }
        }
    }

    /// Where the belief peaks (the disc that holds the most of it) and how
    /// much of it stands within the radius; the heading is `hint` plus the
    /// likeliest offset there.
    pub fn peak(&self, hint: f32) -> Peak {
        let (w, h, n) = (self.w, self.h, self.w * self.h);
        let mut m = vec![0.0f32; n];
        for k in 0..self.nd {
            for c in 0..n {
                m[c] += self.belief[k * n + c];
            }
        }
        // Integral image, for the sums around every cell.
        let mut ii = vec![0.0f64; (w + 1) * (h + 1)];
        for i in 0..h {
            let mut row = 0.0f64;
            for j in 0..w {
                row += f64::from(m[i * w + j]);
                ii[(i + 1) * (w + 1) + j + 1] = ii[i * (w + 1) + j + 1] + row;
            }
        }
        let r = (self.cfg.radius_m / self.cell).round() as i32;
        let boxed = |i: i32, j: i32| -> f64 {
            let (a0, a1) = ((i - r).max(0) as usize, ((i + r + 1).min(h as i32)) as usize);
            let (b0, b1) = ((j - r).max(0) as usize, ((j + r + 1).min(w as i32)) as usize);
            ii[a1 * (w + 1) + b1] - ii[a0 * (w + 1) + b1] - ii[a1 * (w + 1) + b0] + ii[a0 * (w + 1) + b0]
        };
        let (mut bi, mut bj, mut bv) = (0i32, 0i32, -1.0f64);
        for i in 0..h as i32 {
            for j in 0..w as i32 {
                let v = boxed(i, j);
                if v > bv {
                    (bi, bj, bv) = (i, j, v);
                }
            }
        }
        let c = bi as usize * w + bj as usize;
        let k = (0..self.nd).max_by(|&a, &b| self.belief[a * n + c].total_cmp(&self.belief[b * n + c])).unwrap_or(0);
        Peak { pose: (self.x0 + (bj as f32 + 0.5) * self.cell, self.y0 + (bi as f32 + 0.5) * self.cell, hint + self.delta(k)), mass: bv as f32 }
    }

    /// The best a view fits within two cells and one heading step of a pose:
    /// (mean distance to the walls, the pose it is reached at).
    pub fn fit(&self, pts: &[(f32, f32)], pose: Pose2, hint: f32) -> Option<(f32, Pose2)> {
        self.fit_within(pts, pose, hint, 2)
    }

    /// The best a view fits anywhere on the floor the map knows, at any
    /// heading of the window around `hint`: its mean distance to the walls
    /// there. Large, stand after stand, where the map has nothing of what
    /// the duck sees (see `GridFilterConfig::off_stands`).
    pub fn fit_anywhere(&self, pts: &[(f32, f32)], hint: f32) -> Option<f32> {
        if pts.is_empty() {
            return None;
        }
        let mut best = f32::INFINITY;
        for k in 0..self.nd {
            let off = self.offsets(pts, hint + self.delta(k));
            for i in 0..self.h {
                for j in 0..self.w {
                    if self.free[i * self.w + j] {
                        best = best.min(self.cost_at(&off, i as i32, j as i32));
                    }
                }
            }
        }
        best.is_finite().then_some(best)
    }

    /// [`Self::fit`] within `r` cells.
    fn fit_within(&self, pts: &[(f32, f32)], pose: Pose2, hint: f32, r: i32) -> Option<(f32, Pose2)> {
        if pts.is_empty() {
            return None;
        }
        let (i, j) = (((pose.1 - self.y0) / self.cell).floor() as i32, ((pose.0 - self.x0) / self.cell).floor() as i32);
        let k = ((wrap_pi(pose.2 - hint - self.bias) / self.step).round() as i32).clamp(-self.steps, self.steps);
        let mut best: Option<(f32, Pose2)> = None;
        // At the circle's coarse step, the fine step's headings in between.
        let (fine, sub) = if self.circle { (self.cfg.yaw_step_rad, (self.step / self.cfg.yaw_step_rad).round().max(1.0) as i32) } else { (self.step, 1) };
        for dk in (k * sub - sub)..=(k * sub + sub) {
            if !self.circle && (dk < -self.steps || dk > self.steps) {
                continue;
            }
            let yaw = hint + self.bias + dk as f32 * fine;
            let off = self.offsets(pts, yaw);
            for a in (i - r).max(0)..=(i + r).min(self.h as i32 - 1) {
                for b in (j - r).max(0)..=(j + r).min(self.w as i32 - 1) {
                    let v = self.cost_at(&off, a, b);
                    if best.is_none_or(|(e, _)| v < e) {
                        best = Some((v, (self.x0 + (b as f32 + 0.5) * self.cell, self.y0 + (a as f32 + 0.5) * self.cell, yaw)));
                    }
                }
            }
        }
        best
    }

    /// After a stand at `at`: the pose of that stand, if the belief has
    /// gathered and the stand's joined view (`composite`) fits there.
    pub fn verdict(&self, at: Pose2, composite: &[(f32, f32)]) -> Option<(Pose2, Peak, f32)> {
        let first = self.first?;
        if self.stands < self.cfg.min_stands || (at.0 - first.0).hypot(at.1 - first.1) < self.cfg.min_travel_m {
            return None;
        }
        if self.cfg.min_span_deg > 0.0 && span_deg(composite) < self.cfg.min_span_deg {
            return None;
        }
        let peak = self.peak(at.2);
        if peak.mass < if self.cold { self.cfg.circle_mass } else { self.cfg.mass } {
            return None;
        }
        let (resid, pose) = self.fit(composite, peak.pose, at.2)?;
        if resid > self.cfg.fit_m {
            return None;
        }
        let back = self.cfg.back_stands as usize;
        if self.past.len() < back {
            return None;
        }
        // Odometry's own error over a stand or two: 10 cm of slack.
        let r = ((0.10 / self.cell).ceil() as i32).max(2);
        for (then, view) in self.past.iter().rev().take(back) {
            let there = compose(pose, between(at, *then));
            if self.fit_within(view, there, then.2, r).is_none_or(|(e, _)| e > self.cfg.back_fit_m) {
                return None;
            }
        }
        Some((pose, peak, resid))
    }
}

/// How much of the circle round the duck a view sees: its points' bearings
/// in 10° bins, the bins hit times ten.
pub fn span_deg(pts: &[(f32, f32)]) -> f32 {
    let mut bins = [false; 36];
    for &(x, y) in pts {
        let a = y.atan2(x).to_degrees().rem_euclid(360.0);
        bins[((a / 10.0) as usize).min(35)] = true;
    }
    bins.iter().filter(|b| **b).count() as f32 * 10.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::GridConfig;

    /// An L-shaped room with a pillar: no two places look alike over a walk.
    fn room() -> OccupancyGrid {
        let mut g = OccupancyGrid::new(GridConfig { x_range: (-1.0, 3.0), y_range: (-1.0, 3.0), cell: 0.05 });
        let walls: Vec<((f32, f32), (f32, f32))> = vec![((0.0, 0.0), (2.0, 0.0)), ((2.0, 0.0), (2.0, 1.0)), ((2.0, 1.0), (1.2, 1.0)), ((1.2, 1.0), (1.2, 2.0)), ((1.2, 2.0), (0.0, 2.0)), ((0.0, 2.0), (0.0, 0.0)), ((0.5, 0.6), (0.6, 0.6))];
        for _ in 0..8 {
            for &(a, b) in &walls {
                let n = (((b.0 - a.0).hypot(b.1 - a.1)) / 0.02) as usize;
                for k in 0..=n {
                    let t = k as f32 / n as f32;
                    g.integrate_ray(0.6, 0.3, a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1), true);
                }
            }
        }
        g
    }

    /// What a duck at `pose` sees of the room's walls, in its own frame.
    fn view(pose: Pose2) -> Vec<(f32, f32)> {
        let walls: Vec<((f32, f32), (f32, f32))> = vec![((0.0, 0.0), (2.0, 0.0)), ((2.0, 0.0), (2.0, 1.0)), ((2.0, 1.0), (1.2, 1.0)), ((1.2, 1.0), (1.2, 2.0)), ((1.2, 2.0), (0.0, 2.0)), ((0.0, 2.0), (0.0, 0.0))];
        let (c, s) = (pose.2.cos(), pose.2.sin());
        let mut out = Vec::new();
        for (a, b) in walls {
            let n = (((b.0 - a.0).hypot(b.1 - a.1)) / 0.05) as usize;
            for k in 0..=n {
                let t = k as f32 / n as f32;
                let (dx, dy) = (a.0 + t * (b.0 - a.0) - pose.0, a.1 + t * (b.1 - a.1) - pose.1);
                let (x, y) = (c * dx + s * dy, -s * dx + c * dy);
                if x > 0.1 && x.hypot(y) < 1.5 && (y / x).abs() < 0.45 {
                    out.push((x, y));
                }
            }
        }
        out
    }

    #[test]
    fn the_belief_gathers_on_the_place_as_the_duck_walks() {
        let mut g = room();
        let mut f = GridFilter::new(&mut g, GridFilterConfig::default()).expect("free floor");
        // Truth: a walk through the room, turning. Odometry: the same walk
        // from somewhere else, with the heading right (the gyro's).
        let truth: Vec<Pose2> = vec![(0.5, 0.3, 0.0), (0.8, 0.3, 0.6), (1.0, 0.5, 1.5), (0.9, 0.9, 2.4), (0.6, 1.2, 1.6), (0.6, 1.5, 0.4)];
        let off = (1.7f32, -0.4f32);
        let mut verdict = None;
        for &p in &truth {
            let at = (p.0 + off.0, p.1 + off.1, p.2);
            let v = view(p);
            f.observe(at, &v, false);
            if let Some((pose, _, _)) = f.verdict(at, &v) {
                verdict = Some((pose, p));
                break;
            }
            f.remember(at, &v);
        }
        let (pose, p) = verdict.expect("a verdict before the walk ends");
        assert!((pose.0 - p.0).hypot(pose.1 - p.1) < 0.12, "verdict {pose:?} for truth {p:?}");
    }

    /// A cold boot: the odometry's frame turned 92° from the map's, so the
    /// gyro's heading says nothing. Over the whole circle the belief finds
    /// the place and the heading, and narrows to the usual window.
    #[test]
    fn with_no_heading_the_whole_circle_finds_the_place() {
        let mut g = room();
        let mut f = GridFilter::new_circle(&mut g, GridFilterConfig::default()).expect("free floor");
        assert!(f.is_circle());
        let truth: Vec<Pose2> = vec![(0.5, 0.3, 0.0), (0.8, 0.3, 0.6), (1.0, 0.5, 1.5), (0.9, 0.9, 2.4), (0.6, 1.2, 1.6), (0.6, 1.5, 0.4), (0.4, 1.0, -1.2), (0.5, 0.5, -0.4)];
        let (th, off) = (1.6f32, (1.7f32, -0.4f32));
        let (c, s) = (th.cos(), th.sin());
        let mut verdict = None;
        for &p in &truth {
            let at = (c * p.0 - s * p.1 + off.0, s * p.0 + c * p.1 + off.1, p.2 + th);
            let v = view(p);
            f.observe(at, &v, false);
            if let Some((pose, _, _)) = f.verdict(at, &v) {
                verdict = Some((pose, p));
                break;
            }
            f.remember(at, &v);
        }
        let (pose, p) = verdict.expect("a verdict before the walk ends");
        assert!(!f.is_circle(), "narrowed before the verdict");
        assert!((pose.0 - p.0).hypot(pose.1 - p.1) < 0.12, "verdict {pose:?} for truth {p:?}");
        assert!(wrap_pi(pose.2 - p.2).abs() < 0.1, "heading {} for {}", pose.2, p.2);
    }

    /// The same walk, but what the duck saw at the stands before fits
    /// nowhere: the belief gathers all the same (it only ranks places), the
    /// last view fits, and the place still does not explain the walk.
    #[test]
    fn a_place_that_does_not_explain_the_stand_before_gives_no_verdict() {
        let truth: Vec<Pose2> = vec![(0.5, 0.3, 0.0), (0.8, 0.3, 0.6), (1.0, 0.5, 1.5), (0.9, 0.9, 2.4), (0.6, 1.2, 1.6), (0.6, 1.5, 0.4)];
        let ghost: Vec<(f32, f32)> = (0..40).map(|k| (0.37 + 0.011 * k as f32, -0.5 + 0.031 * k as f32 + if k % 3 == 0 { 0.2 } else { 0.0 })).collect();
        let walk = |back_stands: u32| {
            let mut g = room();
            let mut f = GridFilter::new(&mut g, GridFilterConfig { back_stands, ..GridFilterConfig::default() }).expect("free floor");
            truth.iter().any(|&p| {
                let at = (p.0 + 1.7, p.1 - 0.4, p.2);
                let v = view(p);
                f.observe(at, &v, false);
                let found = f.verdict(at, &v).is_some();
                f.remember(at, &ghost);
                found
            })
        };
        assert!(walk(0), "asked of the last stand only, the walk gives a verdict");
        assert!(!walk(1), "the stand before must fit there too");
    }

    /// "None of these": on the walk through the room it stays small and the
    /// verdict comes; where each stand's view fits some place but never the
    /// one the odometry carried the last to (a room the map does not hold,
    /// full of lookalikes), it gathers the belief and no verdict comes.
    #[test]
    fn none_of_these_gathers_only_off_the_map() {
        let cfg = GridFilterConfig { none: true, ..GridFilterConfig::default() };
        let truth: Vec<Pose2> = vec![(0.5, 0.3, 0.0), (0.8, 0.3, 0.6), (1.0, 0.5, 1.5), (0.9, 0.9, 2.4), (0.6, 1.2, 1.6), (0.6, 1.5, 0.4)];
        let mut g = room();
        let mut f = GridFilter::new(&mut g, cfg).expect("free floor");
        let mut found = false;
        for &p in &truth {
            let at = (p.0 + 1.7, p.1 - 0.4, p.2);
            let v = view(p);
            f.observe(at, &v, false);
            assert!(f.none() < 0.3, "none {} on the map", f.none());
            found = found || f.verdict(at, &v).is_some();
            f.remember(at, &v);
        }
        assert!(found, "a verdict on the map");
        // Views of the room from places the walk never goes near.
        let elsewhere: Vec<Pose2> = vec![(1.7, 0.5, 0.6), (0.3, 1.7, 2.4), (0.9, 0.2, 1.5), (0.2, 0.9, 0.0), (1.0, 1.5, 1.6), (1.6, 0.8, 0.4)];
        let mut f = GridFilter::new(&mut g, cfg).expect("free floor");
        for (&p, &q) in truth.iter().zip(&elsewhere) {
            let at = (p.0 + 1.7, p.1 - 0.4, p.2);
            let v = view((q.0, q.1, p.2));
            f.observe(at, &v, false);
            assert!(f.verdict(at, &v).is_none());
            f.remember(at, &v);
        }
        assert!(f.none() > 0.5, "none {} off the map", f.none());
    }

    #[test]
    fn a_view_that_fits_nowhere_gives_no_verdict() {
        let mut g = room();
        let mut f = GridFilter::new(&mut g, GridFilterConfig::default()).expect("free floor");
        // A wall the room does not have, seen from two places.
        let ghost: Vec<(f32, f32)> = (0..40).map(|k| (0.37 + 0.011 * k as f32, -0.5 + 0.031 * k as f32 + if k % 3 == 0 { 0.2 } else { 0.0 })).collect();
        f.observe((0.5, 0.5, 0.3), &ghost, false);
        f.observe((0.9, 0.7, 0.3), &ghost, false);
        assert!(f.verdict((0.9, 0.7, 0.3), &ghost).is_none());
        // A clutter no wall of the room explains fits nowhere on the map,
        // where the room's own view does.
        let d = GridFilterConfig::default();
        let clutter: Vec<(f32, f32)> = (0..36).map(|k| (0.3 + 0.25 * (k % 6) as f32, -0.6 + 0.25 * (k / 6) as f32)).collect();
        assert!(f.fit_anywhere(&clutter, 0.3).expect("points") > d.off_fit_m);
        let at = (1.0, 1.0, 0.3);
        assert!(f.fit_anywhere(&view(at), at.2).expect("points") < d.fit_m);
    }
}
