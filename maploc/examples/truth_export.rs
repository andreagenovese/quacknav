//! A `.mdlg` replayed through the mapper, written as Pollen's `maploc
//! replay --export` (version 1), so their ground-truth scorer
//! (`maploc_truth`'s `mtruth evaluate`, `SLAM_JJ_Salon_with_GT`) scores our
//! mapper on their recordings as it scores theirs.
//!
//!     cargo run -p maploc --release --features kinematics --example truth_export -- \
//!         <session.mdlg> <replay.json>
//!
//! What goes in, on the robot's clock (the latest `robot.state`'s `t_ns`):
//! - `keyframes`: every window the mapper inked, at the pose it tracked
//!   then (`live`). Our graph optimises submaps, not windows, so `final`
//!   is the same pose carried by its submap's anchor correction at the end.
//! - `poses`: the tracked pose every 0.1 s, `null` while the mapper does
//!   not track.
//! - `events`: "lost" (contradicted, suspect after a sit or a fall,
//!   untrusted after a rest) and "relocalized", as the scorer reads them.
//! - `grid`: the final map, `#` occupied, `.` free, `?` unknown.
//!
//! `MIN_WINDOW_BEAMS` lowers the window's beam floor for a duck whose head
//! someone else drives (25 on Pollen's sessions); `NOTES=1` prints every
//! note with its time. The tally of notes ends the run.

use std::fmt::Write as _;
use std::path::PathBuf;

use maploc::mapper::{Mapper, MapperConfig, Note};
use maploc::pipeline::{Slam, SlamConfig};
use maploc::pose_graph::{between, compose};
use maploc::replay::Record;
use maploc::submap::Pose2;

struct Kf {
    t_ns: u64,
    odom: Pose2,
    live: Pose2,
    submap: usize,
    anchor: Option<Pose2>,
}

fn p3(p: Pose2) -> String {
    format!("[{},{},{}]", p.0, p.1, p.2)
}

fn main() {
    let usage = "usage: truth_export <session.mdlg> <replay.json>";
    let mut args = std::env::args().skip(1);
    let session: PathBuf = args.next().expect(usage).into();
    let out: PathBuf = args.next().expect(usage).into();

    // Pollen's recordings are a real duck's: its depth frames pair with the
    // head 60 ms before their stamp, as quack-navd's default on the duck
    // (the bench's own default, 5 ms, is the twin's).
    if std::env::var_os("MAPLOC_HEAD_LEAD_MS").is_none() {
        // SAFETY: before any thread is spawned.
        unsafe { std::env::set_var("MAPLOC_HEAD_LEAD_MS", "-60") };
    }

    // `MIN_WINDOW_BEAMS`: quack-navd sweeps the head at every stop and a
    // window has 60 beams or more; a duck whose head someone else drives
    // (Pollen's sessions: a pad) stops with fewer.
    let mut cfg = MapperConfig::default();
    cfg.min_window_beams = std::env::var("MIN_WINDOW_BEAMS").ok().and_then(|v| v.parse().ok()).unwrap_or(cfg.min_window_beams);
    let mut mapper = Mapper::new(cfg, Slam::new(SlamConfig::default()));
    let mut t_ns = 0u64;
    let (mut kfs, mut poses, mut events) = (Vec::<Kf>::new(), String::new(), String::new());
    let mut last_pose_t = 0u64;
    let (mut kinds, mut n_frames) = (std::collections::BTreeMap::<String, u32>::new(), 0u32);
    let print_notes = std::env::var("NOTES").is_ok_and(|v| v == "1");
    maploc::bench::replay(&session, &mut mapper, f32::INFINITY, |step| {
        if let Record::Odom(o) = step.record {
            t_ns = o.t_ns;
        }
        if t_ns == 0 {
            return true;
        }
        let slam = step.mapper.slam();
        if let Record::Tof(_) = step.record {
            n_frames += 1;
        }
        for note in step.notes {
            let name = format!("{note:?}");
            if print_notes {
                eprintln!("{:.1} {name}", step.t_s);
            }
            *kinds.entry(name.split([' ', '{', '(']).next().unwrap_or("").to_string()).or_insert(0u32) += 1;
            let (kind, text) = match note {
                Note::WindowIntegrated { .. } => {
                    let submap = slam.n_submaps().saturating_sub(1);
                    kfs.push(Kf {
                        t_ns,
                        odom: step.mapper.last_odom().unwrap_or((0.0, 0.0, 0.0)),
                        live: slam.tracked(),
                        submap,
                        anchor: slam.anchor(submap),
                    });
                    ("keyframe", format!("{note:?}"))
                }
                Note::LostTracking { .. } | Note::SuspectAfterSit | Note::SuspectAfterFall | Note::Untrusted => ("lost", format!("{note:?}")),
                Note::Relocalized { .. } => ("relocalized", format!("{note:?}")),
                _ => continue,
            };
            let _ = write!(events, "{}{{\"t_ns\":{t_ns},\"kind\":\"{kind}\",\"text\":{}}}", if events.is_empty() { "" } else { "," }, serde_json::to_string(&text).unwrap());
        }
        if t_ns >= last_pose_t + 100_000_000 {
            last_pose_t = t_ns;
            let tracking = step.mapper.tracking();
            let pose = if tracking { p3(slam.tracked()) } else { "null".into() };
            let lost = if tracking { "null" } else { "\"lost\"" };
            let _ = write!(poses, "{}{{\"t_ns\":{t_ns},\"pose\":{pose},\"lost\":{lost}}}", if poses.is_empty() { "" } else { "," });
        }
        true
    })
    .expect("replay the session");

    eprintln!("frames {n_frames}, notes {kinds:?}");
    let slam = mapper.slam();
    let mut keyframes = String::new();
    for (id, k) in kfs.iter().enumerate() {
        // The window's pose in its submap, carried by where the graph put the submap at the end.
        let fin = match (k.anchor, slam.anchor(k.submap)) {
            (Some(a0), Some(a1)) => compose(a1, between(a0, k.live)),
            _ => k.live,
        };
        let _ = write!(
            keyframes,
            "{}{{\"id\":{id},\"t_ns\":{},\"odom\":{},\"live\":{},\"final\":{},\"in_map\":true}}",
            if id == 0 { "" } else { "," },
            k.t_ns,
            p3(k.odom),
            p3(k.live),
            p3(fin)
        );
    }
    let grid = slam.render().map(|g| {
        let rows: Vec<String> = (0..g.height())
            .map(|i| {
                let row: String = (0..g.width())
                    .map(|j| {
                        let lo = g.log_at(i, j);
                        if lo > 150 { '#' } else if lo < -50 { '.' } else { '?' }
                    })
                    .collect();
                serde_json::to_string(&row).unwrap()
            })
            .collect();
        format!(
            "{{\"res\":{},\"origin\":[{},{}],\"w\":{},\"h\":{},\"rows\":[{}]}}",
            g.cell(),
            g.cfg().x_range.0,
            g.cfg().y_range.0,
            g.width(),
            g.height(),
            rows.join(",")
        )
    });
    let json = format!(
        "{{\"version\":1,\"keyframes\":[{keyframes}],\"poses\":[{poses}],\"events\":[{events}],\"grid\":{},\"grids\":[]}}",
        grid.unwrap_or_else(|| "null".into())
    );
    std::fs::write(&out, json).expect("write replay.json");
    eprintln!("{}: {} keyframes, {} submaps, {} loops", out.display(), kfs.len(), slam.n_submaps(), slam.n_loops());
}
