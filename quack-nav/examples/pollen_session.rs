//! A duckslam recording (Pollen's `SLAM_JJ_Salon_with_GT`: `state.jsonl`,
//! `tof.jsonl`) as a `.mdlg`, the recording quack-navd's mapper writes live,
//! so maploc's bench replays a real duck's walk through our mapper exactly
//! as it replays the twin's.
//!
//!     cargo run -p quack-nav --release --example pollen_session -- <session dir> <out.mdlg> \
//!         [--axial] [--pitch-offset-deg 3] [--lead-ms -60] [--check-fk]
//!
//! Each `robot.state` becomes an odometry record as `mapd::feed` reads it
//! (the head from the measured joints, `moving` from the step label and,
//! under "walk", from the applied twist, `sitting` on "sit" and "held"),
//! each `tof.frame` a depth frame;
//! in the order they reached the recorder, stamped with its clock. The
//! frames keep the robot's `t_ns`, so the bench pairs them with the head
//! as live does.
//!
//! The sensor corrections of `quack_nav::tofcal`, here applied to the
//! recording instead (the bench reads none of quack-navd's knobs):
//! `--axial` writes each zone's range along its beam, `--pitch-offset-deg`
//! adds to the head's pitch, and `--lead-ms` (default 5, as live) is folded
//! into the frames' stamps — replay the result with `MAPLOC_HEAD_LEAD_MS=0`.
//! `--check-fk` prints our head kinematics' sensor pose next to the one the
//! duck published, now and then.

use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use kinematics::tof::Reprojector;
use maploc::record::{FLAG_FALLEN, FLAG_MOVING, FLAG_SITTING, MAGIC, STREAM_ODOM, STREAM_TOF, VERSION};
use serde_json::Value;

const HEAD_JOINTS: usize = 5;

enum Rec {
    Odom { odom: [f32; 3], gravity: [f32; 3], trunk_z: f32, head: [f32; 4], flags: u8, t_ns: u64 },
    Tof { ranges_m: Vec<f32>, status: Vec<u8>, t_ns: u64 },
}

fn lines(path: &Path) -> impl Iterator<Item = Value> {
    let file = std::fs::File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    BufReader::new(file).lines().map_while(Result::ok).filter_map(|l| serde_json::from_str(&l).ok())
}

fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn main() {
    let usage = "usage: pollen_session <session dir> <out.mdlg> [--axial] [--pitch-offset-deg D] [--lead-ms MS] [--check-fk]";
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (dir, out): (PathBuf, PathBuf) = match args.get(..2) {
        Some([d, o]) => (d.into(), o.into()),
        _ => panic!("{usage}"),
    };
    let flag = |name: &str| args.iter().any(|a| a == name);
    let value = |name: &str, default: f64| -> f64 {
        args.iter().position(|a| a == name).map_or(default, |i| args.get(i + 1).and_then(|v| v.parse().ok()).expect(usage))
    };
    let axial = flag("--axial");
    // `--events <file>`: the pick-up detector's transitions, "<s> held|released"
    // on the recording's clock, for MAPLOC_REPLAY_EVENTS.
    let events_out: Option<String> = std::env::args().skip_while(|a| a != "--events").nth(1);
    let (mut held_now, mut held_at) = (false, Vec::<(u64, bool)>::new());
    let pitch_off = value("--pitch-offset-deg", 0.0).to_radians();
    let lead_ns = (value("--lead-ms", 5.0) * 1e6) as i64;
    let rp = Reprojector::alpha();
    let beams = rp.beams().to_vec();
    let check_fk = flag("--check-fk");
    // The sessions were walked on velstand: it stands under "walk", and
    // only the applied twist and its settle tell a stop.
    quack_duck::gait::set_active(quack_duck::gait::Profile::Velstand);

    let mut recs: Vec<(u64, Rec)> = Vec::new();
    let mut stillness = quack_duck::gait::Stillness::default();
    for v in lines(&dir.join("state.jsonl")) {
        let (Some(arr), Some(p)) = (v["arrival_ns"].as_u64(), v.get("params")) else { continue };
        if p.get("imu").is_none() {
            continue;
        }
        let joints: Vec<f64> = p["joints"].as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default();
        let Some(h) = joints.get(HEAD_JOINTS..HEAD_JOINTS + 4) else { continue };
        // `CHECK_FK=1`: our head kinematics against the sensor pose the duck published.
        if check_fk && recs.len().is_multiple_of(2000) {
            let ours = rp.sensor_in_trunk([h[0], h[1], h[2], h[3]]);
            let theirs = &p["frames"]["tof"];
            let fwd = ours.quat.rotate([1.0, 0.0, 0.0]);
            eprintln!("{} head {:.2?} ours pos {:.3?} fwd {:.3?} | theirs pos {} quat {}", p["policy"], h, ours.pos, fwd, theirs["pos"], theirs["quat"]);
        }
        let t_ns = p["t_ns"].as_u64().unwrap_or(0);
        let policy = p["policy"].as_str().unwrap_or("");
        let applied = [f(&p["move"]["applied"][0]), f(&p["move"]["applied"][1]), f(&p["move"]["applied"][2])];
        let moving = if policy == "walk" { stillness.moving("walk", applied, t_ns) } else { !matches!(policy, "stand" | "sit" | "held") };
        let pos = &p["odom"]["position"];
        let g = &p["safety"]["gravity"];
        let mut flags = 0;
        if moving {
            flags |= FLAG_MOVING;
        }
        // As quack-navd's feed reads robot.state: `sitting` on "sit" only;
        // the pick-up detector (`safety.picked_up`) goes to the mapper apart,
        // as `set_held` (written with `--events` for MAPLOC_REPLAY_EVENTS).
        if policy == "sit" || (policy == "held" && events_out.is_none()) {
            flags |= FLAG_SITTING;
        }
        let up = p["safety"]["picked_up"].as_bool().unwrap_or(false);
        if up != held_now {
            held_now = up;
            held_at.push((arr, up));
        }
        if p["safety"]["fallen"].as_bool().unwrap_or(false) {
            flags |= FLAG_FALLEN;
        }
        recs.push((
            arr,
            Rec::Odom {
                odom: [f(&pos[0]) as f32, f(&pos[1]) as f32, f(&p["odom"]["yaw"]) as f32],
                gravity: [f(&g[0]) as f32, f(&g[1]) as f32, f(&g[2]) as f32],
                trunk_z: f(&pos[2]) as f32,
                head: [h[0] as f32, (h[1] + pitch_off) as f32, h[2] as f32, h[3] as f32],
                flags,
                t_ns,
            },
        ));
    }
    for v in lines(&dir.join("tof.jsonl")) {
        let (Some(arr), Some(p)) = (v["arrival_ns"].as_u64(), v.get("params")) else { continue };
        let mm: Vec<f64> = p["distance_mm"].as_array().map(|a| a.iter().map(f).collect()).unwrap_or_default();
        let status: Vec<u8> = p["status"].as_array().map(|a| a.iter().map(|s| s.as_u64().unwrap_or(0) as u8).collect()).unwrap_or_default();
        if mm.len() != 64 || status.len() != 64 {
            continue;
        }
        let ranges_m = mm
            .iter()
            .enumerate()
            .map(|(i, &d)| {
                let r = d / 1000.0;
                (if axial && beams[i][0] > 0.1 { r / beams[i][0] } else { r }) as f32
            })
            .collect();
        let t_ns = (p["t_ns"].as_u64().unwrap_or(0) as i64 + lead_ns).max(1) as u64;
        recs.push((arr, Rec::Tof { ranges_m, status, t_ns }));
    }
    recs.sort_by_key(|(arr, _)| *arr);
    let t0 = recs.first().map_or(0, |r| r.0);

    let mut w = BufWriter::new(std::fs::File::create(&out).expect("create out.mdlg"));
    w.write_all(MAGIC).unwrap();
    w.write_all(&VERSION.to_le_bytes()).unwrap();
    w.write_all(&0u64.to_le_bytes()).unwrap();
    let (mut n_odom, mut n_tof) = (0, 0);
    for (arr, rec) in &recs {
        let ts_us = (arr - t0) / 1000;
        w.write_all(&ts_us.to_le_bytes()).unwrap();
        match rec {
            Rec::Odom { odom, gravity, trunk_z, head, flags, t_ns } => {
                w.write_all(&[STREAM_ODOM]).unwrap();
                w.write_all(&(11u32 * 4 + 1 + 8).to_le_bytes()).unwrap();
                for v in [odom[0], odom[1], odom[2], gravity[0], gravity[1], gravity[2], *trunk_z, head[0], head[1], head[2], head[3]] {
                    w.write_all(&v.to_le_bytes()).unwrap();
                }
                w.write_all(&[*flags]).unwrap();
                w.write_all(&t_ns.to_le_bytes()).unwrap();
                n_odom += 1;
            }
            Rec::Tof { ranges_m, status, t_ns } => {
                w.write_all(&[STREAM_TOF]).unwrap();
                w.write_all(&((12 + 64 * 4 + 64 + 8) as u32).to_le_bytes()).unwrap();
                w.write_all(&(*arr as f64 / 1e9).to_le_bytes()).unwrap();
                w.write_all(&[8, 8, 0, 0]).unwrap();
                for r in ranges_m {
                    w.write_all(&r.to_le_bytes()).unwrap();
                }
                w.write_all(status).unwrap();
                w.write_all(&t_ns.to_le_bytes()).unwrap();
                n_tof += 1;
            }
        }
    }
    w.flush().unwrap();
    if let Some(path) = &events_out {
        let text: String = held_at.iter().map(|(arr, up)| format!("{:.3} {}\n", (arr.saturating_sub(t0)) as f64 / 1e9, if *up { "held" } else { "released" })).collect();
        std::fs::write(path, text).expect("write events");
        eprintln!("{path}: {} pick-up transitions", held_at.len());
    }
    eprintln!("{}: {n_odom} states, {n_tof} frames (axial {axial}, pitch +{:.1}°, lead {} ms)", out.display(), pitch_off.to_degrees(), lead_ns / 1_000_000);
}
