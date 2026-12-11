//! The mapper, hosted here: `maploc` on its own worker thread, fed from
//! outside robotd.
//!
//! In the robotd fork this was `robotd/src/maploc.rs`, and the control
//! loop handed it one struct per tick over a channel. The released robotd
//! (daemon-v0.14.4, API 34, and on) publishes everything that struct held on
//! `robot.state` — contact odometry, gravity, trunk height, the measured
//! head joints, `CLOCK_MONOTONIC` — so the same worker runs in this daemon
//! instead, with no change to robotd at all:
//!
//!   - [`feed`] subscribes to `robot.state` (every tick) and to tofd's
//!     `tof.stream`, and turns them into the fork's two events;
//!   - the worker below is the fork's, line for line: stillness, window
//!     vetting, the tracking watchdog, relocalization, the library;
//!   - [`server`] serves the result on a socket of its own in robotd's
//!     `robot.map*` dialect, so every caller of the fork's robotd — this
//!     crate's map lane, the homecoming, the twin's viewer — reads it
//!     unchanged;
//!   - [`sweep`] pans the head at stops, which robotd's loop used to do.
//!
//! Frames are reprojected through the head FK with the IMU-levelled floor
//! filter and handed to [`maploc::mapper::Mapper`], which owns every
//! mapping decision. This file only moves bytes: channel in, log lines,
//! map frames (about once a second) and the pose between them (`map.pose`,
//! every 50 ms) out, the session to disk, and (when `record_dir` is set) a
//! `.mdlg` recording of everything the mapper consumed.

pub mod feed;
pub mod server;
pub mod sweep;
pub mod wire;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::atomic::Ordering as AtomicOrdering;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use duck_ipc_proto as proto;
use kinematics::tof::{Posture, Reprojector};
use maploc::band::{AnchoredBand, BandConfig};
use maploc::mapper::{Mapper, MapperConfig, MapperSample, Note};
use maploc::pipeline::{Slam, SlamConfig};
use maploc::record::SessionRecorder;
use maploc::session::SessionState;
use maploc::submap::Scan;

use crate::config::{MaplocConfig, MaplocMode};
use crate::map::MapFrame;
use wire::{MapAdoptParams, MapMatch, MapMatches, SavedMap};

/// The feed-side channel depth. Sized for ~2 s of ticks plus frames: if the
/// worker stalls longer than that (a relocalize search, say), dropping
/// samples is the correct behaviour — odometry deltas re-fold on the next
/// accepted sample; a dropped depth frame is one of fifteen a second.
const EVENT_BUFFER: usize = 128;

/// ST's status codes for a usable range — the same wire contract
/// `robotctl`'s monitor applies.
const TOF_STATUS_VALID: [u8; 2] = [5, 9];

/// Autosave cadence. Sessions are small (a few hundred KB) and the write is
/// atomic, but flash on the board is not free — once a minute is plenty for
/// a map that took minutes to walk.
const AUTOSAVE_EVERY: Duration = Duration::from_secs(60);

/// Map publish cadence when someone is subscribed.
const PUBLISH_EVERY: Duration = Duration::from_secs(1);
/// The pose's, between frames (see [`crate::map::MapPose`]).
const POSE_EVERY: Duration = Duration::from_millis(50);

/// The band's columns within this of the body are struck off as it
/// stands and walks: the body is there, so it is floor (the drop book's
/// own strike radius, `explore::books::STRIKE_M`).
const BAND_STRIKE_M: f32 = 0.06;

/// One tick's worth of the robot's own state, as `robot.state` carries it.
#[derive(Debug, Clone, Copy)]
pub struct OdomSample {
    /// Contact odometry x, y, yaw.
    pub odom: (f32, f32, f32),
    /// Projected gravity in the trunk frame.
    pub gravity: [f64; 3],
    /// Odometry's trunk height above the floor, metres.
    pub trunk_z: f64,
    /// `[neck_pitch, head_pitch, head_yaw, head_roll]`, measured.
    pub head: [f64; 4],
    /// `CLOCK_MONOTONIC` when the sensors were read, nanoseconds — the
    /// clock `TofFrame::t_ns` shares, so a depth frame can be paired with
    /// the head as it was when the frame was taken.
    pub t_ns: u64,
    /// The loop's own "the robot is doing something" verdict, rebuilt from
    /// what it publishes (see [`feed::moving`]).
    pub moving: bool,
    /// Seated. The mapper never maps from sitting height.
    pub sitting: bool,
    /// Fallen over (the safety layer's verdict).
    pub fallen: bool,
    /// In a hand: robotd's pick-up detector (`safety.picked_up`). Counted as
    /// seated too (see `feed`); the mapper searches as at a boot (see
    /// `maploc::Mapper::set_held`).
    pub held: bool,
}

enum Event {
    Odom(OdomSample),
    Frame(Box<proto::TofFrame>),
    /// Reset everything: map, graph, tracked pose, suspicion — and delete
    /// the saved session.
    Wipe,
    /// Copy the live map into the library under a name, keeping it live.
    SaveAs(String, mpsc::SyncSender<Result<(), String>>),
    /// Replace the live map with a named one from the library, and start
    /// lost: a resumed map is a map to search, never a pose to trust.
    Load(String, mpsc::SyncSender<Result<(), String>>),
    /// Does the live map fit inside a saved one? Candidates, not a verdict.
    Match(Option<String>, mpsc::SyncSender<Result<MapMatches, String>>),
    /// Trade the live map for a saved one at a transform, keeping the
    /// robot's place in it.
    Adopt(MapAdoptParams, mpsc::SyncSender<Result<(), String>>),
    /// Freeze the live map, or thaw it (the house mapped: navigation).
    Freeze(bool, mpsc::SyncSender<Result<(), String>>),
    /// Save and stop; the ack says the session is on disk.
    Shutdown(mpsc::SyncSender<()>),
}

/// Whoever wants `map.frame`s: one bounded sender per `robot.map`
/// subscription. A subscriber that stops reading loses frames, not the
/// worker's time; one that hung up is dropped at the next publish.
#[derive(Clone, Default)]
pub struct Subscribers(Arc<Mutex<Vec<mpsc::SyncSender<Published>>>>);

/// What goes out on a `robot.map` subscription: the map once a second,
/// the pose in between (see [`crate::map::MapPose`]).
#[derive(Debug, Clone)]
pub enum Published {
    Frame(Box<MapFrame>),
    Pose(crate::map::MapPose),
}

impl Subscribers {
    pub fn add(&self) -> mpsc::Receiver<Published> {
        // Room for a second of poses beside a frame: a full queue drops
        // what is sent, and a dropped frame is a second of stale map.
        let (tx, rx) = mpsc::sync_channel(32);
        self.0.lock().expect("subscribers poisoned").push(tx);
        rx
    }

    fn any(&self) -> bool {
        !self.0.lock().expect("subscribers poisoned").is_empty()
    }

    fn send(&self, item: &Published) {
        self.0.lock().expect("subscribers poisoned").retain(|tx| {
            !matches!(tx.try_send(item.clone()), Err(mpsc::TrySendError::Disconnected(_)))
        });
    }
}

/// Handle to the worker. Cheap to clone; the feeds, the server and the
/// sweep each hold one.
#[derive(Clone)]
pub struct Host {
    tx: mpsc::SyncSender<Event>,
    searching: Arc<AtomicBool>,
    /// A rest's watch is due: the sweep pans the head for its window.
    watching: Arc<AtomicBool>,
    /// The map library: a `maps/` directory beside the working session.
    maps: Arc<PathBuf>,
    mode: MaplocMode,
    /// Where rendered maps go.
    pub subscribers: Subscribers,
    /// Whether the navigation is driving the body right now — the head is
    /// the sweep's only then (see [`sweep`]). Set by the host once the
    /// explore job exists ([`Host::set_driving`]); nothing drives before.
    driving: Arc<Mutex<Option<DrivingProbe>>>,
    /// Whether the navigation holds the head itself right now — a look at
    /// the floor ahead: the sweep stands aside and hands nothing back
    /// meanwhile ([`Host::set_head_lent`]).
    lent: Arc<Mutex<Option<DrivingProbe>>>,
}

type DrivingProbe = Arc<dyn Fn() -> bool + Send + Sync>;

/// Until when a sit is the navigation's own (see [`expect_sit`]).
static SIT_EXPECTED: Mutex<Option<Instant>> = Mutex::new(None);

/// The navigation is about to sit the body itself (`sit_toggle` asked of
/// robotd): a sit that begins within `secs` keeps the pose (maploc's
/// `Mapper::expect_sit`) — it was asked for, not a carry.
pub fn expect_sit(secs: f64) {
    *SIT_EXPECTED.lock().expect("sit expectation poisoned") = Some(Instant::now() + Duration::from_secs_f64(secs));
}

/// The seconds left of that expectation, if any.
fn sit_expected_left() -> Option<f32> {
    let until = (*SIT_EXPECTED.lock().expect("sit expectation poisoned"))?;
    let left = until.saturating_duration_since(Instant::now());
    (!left.is_zero()).then(|| left.as_secs_f32())
}

impl Host {
    /// Feed one `robot.state` tick. Never blocks: a full channel drops the
    /// sample, and the next one carries the newer truth anyway.
    pub fn observe(&self, sample: OdomSample) {
        let _ = self.tx.try_send(Event::Odom(sample));
    }

    /// Feed one depth frame.
    pub fn frame(&self, frame: proto::TofFrame) {
        let _ = self.tx.try_send(Event::Frame(Box::new(frame)));
    }

    /// Ask the worker to reset the mapping session. False when the channel
    /// is jammed.
    pub fn wipe(&self) -> bool {
        self.tx.try_send(Event::Wipe).is_ok()
    }

    /// Freeze the live map (the house mapped), or thaw it.
    pub fn freeze(&self, on: bool) -> Result<(), String> {
        self.ask(|ack| Event::Freeze(on, ack))
    }

    /// Copy the live map into the library under `name`. Blocks until the
    /// worker has written it.
    pub fn save_as(&self, name: &str) -> Result<(), String> {
        self.ask(|ack| Event::SaveAs(name.to_string(), ack))
    }

    /// Adopt a named map from the library, lost inside it.
    pub fn load(&self, name: &str) -> Result<(), String> {
        self.ask(|ack| Event::Load(name.to_string(), ack))
    }

    /// Ask whether the live map sits inside a saved one. Runs on the
    /// mapper thread, so mapping pauses for the length of the search.
    pub fn matches(&self, name: Option<&str>) -> Result<MapMatches, String> {
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if self.tx.send(Event::Match(name.map(str::to_string), ack_tx)).is_err() {
            return Err("the mapper is not running".into());
        }
        // Generous: the search is a coarse-to-fine sweep of every saved
        // map, and on the robot's own processor that is seconds each.
        match ack_rx.recv_timeout(Duration::from_secs(120)) {
            Ok(r) => r,
            Err(_) => Err("the mapper did not answer in time".into()),
        }
    }

    /// Adopt a saved map at a transform, keeping the robot's place.
    pub fn adopt(&self, params: MapAdoptParams) -> Result<(), String> {
        self.ask(|ack| Event::Adopt(params.clone(), ack))
    }

    fn ask<F>(&self, event: F) -> Result<(), String>
    where
        F: FnOnce(mpsc::SyncSender<Result<(), String>>) -> Event,
    {
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if self.tx.send(event(ack_tx)).is_err() {
            return Err("the mapper is not running".into());
        }
        match ack_rx.recv_timeout(Duration::from_secs(10)) {
            Ok(r) => r,
            Err(_) => Err("the mapper did not answer in time".into()),
        }
    }

    /// What the library holds, read straight off the disk: the worker owns
    /// the map, not the directory, and a listing must answer while the
    /// worker is busy searching.
    pub fn list(&self) -> Vec<SavedMap> {
        let mut out = Vec::new();
        let Ok(dir) = std::fs::read_dir(self.maps.as_path()) else {
            return out; // no library yet is an empty library
        };
        for entry in dir.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("session") {
                continue;
            }
            let Some(name) = path.file_stem().and_then(|n| n.to_str()) else {
                continue;
            };
            let meta = entry.metadata().ok();
            out.push(SavedMap {
                name: name.to_string(),
                bytes: meta.as_ref().map(|m| m.len()).unwrap_or(0),
                saved_at: meta
                    .as_ref()
                    .and_then(|m| m.modified().ok())
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_secs())
                    .unwrap_or(0),
            });
        }
        out.sort_by(|a, b| a.name.cmp(&b.name));
        out
    }

    /// Save the session and stop the worker, waiting briefly for the disk.
    pub fn shutdown(&self) {
        let (ack_tx, ack_rx) = mpsc::sync_channel(1);
        if self.tx.send(Event::Shutdown(ack_tx)).is_ok() {
            let _ = ack_rx.recv_timeout(Duration::from_secs(3));
        }
    }

    /// Is the mapper's pose suspect or lost right now? The sweep reads it.
    pub fn searching(&self) -> bool {
        self.searching.load(Ordering::Relaxed)
    }

    /// Is a rest's watch due (see maploc's `RestConfig`)? The sweep pans
    /// the head for its window.
    pub fn watching(&self) -> bool {
        self.watching.load(Ordering::Relaxed)
    }

    pub fn mode(&self) -> MaplocMode {
        self.mode
    }

    /// Tell the sweep how to know that the navigation drives the body (an
    /// explore job, a journey, the homecoming's exploring).
    pub fn set_driving(&self, probe: impl Fn() -> bool + Send + Sync + 'static) {
        *self.driving.lock().expect("driving probe poisoned") = Some(Arc::new(probe));
    }

    pub fn driving(&self) -> bool {
        let probe = self.driving.lock().expect("driving probe poisoned").clone();
        probe.is_some_and(|p| p())
    }

    /// Tell the sweep how to know that the navigation holds the head itself
    /// (a look at the floor ahead, `ExploreHandle::lend_head`).
    pub fn set_head_lent(&self, probe: impl Fn() -> bool + Send + Sync + 'static) {
        *self.lent.lock().expect("head lease probe poisoned") = Some(Arc::new(probe));
    }

    pub fn head_lent(&self) -> bool {
        let probe = self.lent.lock().expect("head lease probe poisoned").clone();
        probe.is_some_and(|p| p())
    }
}

/// Start the worker, its two feeds and the head sweep. The server is the
/// caller's to start ([`server::serve`]), on whatever socket it chooses.
pub fn spawn(config: &MaplocConfig, robotd_socket: &str, tof_socket: &str) -> Host {
    let (tx, rx) = mpsc::sync_channel(EVENT_BUFFER);
    let map_path = PathBuf::from(&config.map_path);
    let maps = Arc::new(maps_dir(&map_path));
    let searching = Arc::new(AtomicBool::new(false));
    let watching = Arc::new(AtomicBool::new(false));
    let subscribers = Subscribers::default();
    let host = Host {
        tx,
        searching: searching.clone(),
        watching: watching.clone(),
        maps,
        mode: config.mode,
        subscribers: subscribers.clone(),
        driving: Arc::default(),
        lent: Arc::default(),
    };

    let worker_config = config.clone();
    let driving = host.driving.clone();
    std::thread::Builder::new()
        .name("maploc".into())
        .spawn(move || {
            lower_this_thread(WORKER_NICE_STEP);
            worker(&worker_config, rx, &subscribers, &searching, &watching, &driving)
        })
        .expect("spawning the maploc thread cannot fail");

    let body = feed::spawn(host.clone(), robotd_socket.to_owned(), tof_socket.to_owned());
    if config.search_sweep {
        sweep::spawn(host.clone(), body, robotd_socket.to_owned());
    }
    host
}

/// How far below the rest of the daemon the mapper runs. robotd's loop is
/// at nice 0 and quack-navd's unit puts the daemon at 5; the fork ran this
/// worker inside robotd at 10, so a relocalize search or a `map_match` —
/// seconds of a full core — weighed a tenth of the control loop when the
/// board's four cores were all busy. Here too: 5 + 5. The explorer, the
/// guard and the feeds stay at the daemon's own level, the explorer
/// because it steers, the feeds because they only read and hand on.
const WORKER_NICE_STEP: i32 = 5;

/// Lower the calling thread's priority by `step`. Linux only: there
/// `setpriority(PRIO_PROCESS, 0)` means the calling thread, elsewhere the
/// whole process, which would slow the explorer with it.
fn lower_this_thread(step: i32) {
    #[cfg(target_os = "linux")]
    // SAFETY: plain syscalls on the calling thread; a failure leaves the
    // priority as it was, which is only less polite.
    unsafe {
        let now = libc::getpriority(libc::PRIO_PROCESS, 0);
        if libc::setpriority(libc::PRIO_PROCESS, 0, now + step) != 0 {
            tracing::debug!("maploc: the worker could not lower its priority");
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = step;
}

/// The map library lives beside the working session, so an installation
/// that moves `map_path` moves its maps with it.
fn maps_dir(map_path: &Path) -> PathBuf {
    map_path.parent().unwrap_or_else(|| Path::new(".")).join("maps")
}

/// Every name the library holds.
fn saved_names(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("session"))
        .filter_map(|p| p.file_stem().and_then(|n| n.to_str()).map(str::to_string))
        .collect()
}

/// Where one named map is kept. The name has already been checked
/// ([`wire::valid_name`]), so it cannot climb out of the directory.
/// Where the duck stands on a map about to be loaded, from where the live
/// map sits on it — `None` unless the fit is clear (the shadow's gates:
/// residual, overlap, and the runner-up well behind). `MAPLOC_LOAD_SEED=0`
/// turns it off.
fn load_seed(mapper: &Mapper, loaded: &mut Slam) -> Option<(f32, f32, f32)> {
    if std::env::var("MAPLOC_LOAD_SEED").is_ok_and(|v| v == "0") {
        return None;
    }
    let live = mapper.slam().render()?;
    let mut saved = loaded.render()?;
    let found = maploc::align::match_maps(&live, &mut saved, &maploc::align::AlignConfig::default());
    let best = found.first()?;
    let margin = found.get(1).map(|next| best.score / next.score.max(1e-6)).unwrap_or(0.0);
    (best.score <= 0.16 && best.overlap >= 0.5 && margin <= 0.5).then(|| maploc::pose_graph::compose(best.pose, mapper.slam().tracked()))
}

fn map_file(map_path: &Path, name: &str) -> PathBuf {
    maps_dir(map_path).join(format!("{name}.session"))
}

fn worker(
    config: &MaplocConfig,
    rx: mpsc::Receiver<Event>,
    map_tx: &Subscribers,
    searching: &AtomicBool,
    watching: &AtomicBool,
    driving: &Mutex<Option<DrivingProbe>>,
) {
    let map_path = PathBuf::from(&config.map_path);
    if let Some(dir) = map_path.parent()
        && let Err(e) = std::fs::create_dir_all(dir)
    {
        tracing::warn!(error = %e, dir = %dir.display(), "maploc: cannot create the session's directory");
    }
    let slam = if config.wipe_on_boot {
        tracing::info!("maploc: starting fresh (wipe_on_boot)");
        Slam::new(SlamConfig::default())
    } else {
        match SessionState::load(&map_path) {
            Ok(Some(session)) => {
                tracing::info!(path = %map_path.display(), "maploc: resumed saved session");
                Slam::from_session(SlamConfig::default(), session)
            }
            Ok(None) => Slam::new(SlamConfig::default()),
            Err(e) => {
                tracing::warn!(error = %e, path = %map_path.display(), "maploc: saved session unreadable; starting fresh");
                Slam::new(SlamConfig::default())
            }
        }
    };
    let mut mapper = Mapper::new(mapper_config(config), slam);
    // The band (2.5D, maploc's `band`) saved beside the session.
    let mut band = if config.wipe_on_boot { AnchoredBand::new(BandConfig::default()) } else { load_band(&map_path) };
    // Whether the band changed since it was last saved, and since it was
    // last rendered; and the library map it also belongs to while frozen.
    let (mut band_unsaved, mut band_stale) = (false, true);
    let mut band_library: Option<PathBuf> = None;
    let mut band_rendered: Option<String> = None;

    if !mapper.tracking() {
        tracing::info!("maploc: resumed map with a suspect pose — confirming before anything inks");
    }

    let mut recorder = config.record_dir.as_ref().map(PathBuf::from).and_then(|dir| {
        if let Err(e) = std::fs::create_dir_all(&dir) {
            tracing::warn!(error = %e, dir = %dir.display(), "maploc: cannot create record_dir");
            return None;
        }
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let path = dir.join(format!("{stamp}.mdlg"));
        match SessionRecorder::create(&path) {
            Ok(rec) => {
                tracing::info!(path = %path.display(), "maploc: recording session");
                Some(rec)
            }
            Err(e) => {
                tracing::warn!(error = %e, "maploc: cannot open recording; not recording");
                None
            }
        }
    });

    let reprojector = Reprojector::alpha();
    let started = Instant::now();
    let mut latest: Option<OdomSample> = None;
    // The last two seconds of samples, for pairing a depth frame with the
    // head as it was at the frame's own time (see `head_at`).
    let mut recent: std::collections::VecDeque<OdomSample> = std::collections::VecDeque::with_capacity(128);
    let mut lag_sum_us: i64 = 0;
    let mut lag_n: u64 = 0;
    let mut pending: std::collections::VecDeque<Box<proto::TofFrame>> = std::collections::VecDeque::new();
    let mut notes: Vec<Note> = Vec::new();
    let mut last_publish = Instant::now();
    let mut last_pose = Instant::now();
    let mut last_save = Instant::now();
    let mut seq = 0u64;
    let mut unsaved = false;
    // The last pose the duck knew on this map: a save while it is lost
    // writes the map with it (see `Event::SaveAs`).
    let mut known_pose: Option<(maploc::submap::Pose2, Instant)> = None;
    // The live map is the fresh one started at boot, its origin where the
    // duck woke (see `Event::Load`).
    let mut fresh_since_boot = config.wipe_on_boot;
    let mut rendered: Option<RenderedGrid> = None;
    let mut render_stale = true;
    // One line every 5 s says what mapping is actually doing.
    let mut last_status = Instant::now();
    let (mut n_odom, mut n_frames, mut n_frames_kept) = (0u64, 0u64, 0u64);

    searching.store(mapper.searching(), Ordering::Relaxed);

    // Blocking recv; the feeds hold senders for the life of the process,
    // so the loop ends on `Shutdown`.
    while let Ok(event) = rx.recv() {
        match event {
            Event::Odom(sample) => {
                if let Some(rec) = recorder.as_mut()
                    && rec
                        .odom(
                            sample.odom,
                            sample.gravity.map(|g| g as f32),
                            sample.trunk_z as f32,
                            sample.head.map(|h| h as f32),
                            sample.moving,
                            sample.sitting,
                            sample.fallen,
                            sample.t_ns,
                        )
                        .is_err()
                {
                    tracing::warn!("maploc: recording write failed; recording stopped");
                    recorder = None;
                }
                // A job driving the body keeps the mapper from resting (see
                // maploc's `RestConfig`): a `go_to` from a rest wakes it.
                let probe = driving.lock().expect("driving probe poisoned").clone();
                mapper.set_engaged(probe.is_some_and(|p| p()));
                if let Some(left) = sit_expected_left() {
                    mapper.expect_sit(started.elapsed().as_secs_f32() + left);
                }
                // Down: tilted more than ~30° off upright (gravity's z
                // above −0.85): lying where it fell.
                mapper.set_held(sample.held, sample.gravity[2] > -0.85, started.elapsed().as_secs_f32(), &mut notes);
                mapper.observe(
                    started.elapsed().as_secs_f32(),
                    MapperSample {
                        odom: sample.odom,
                        moving: sample.moving,
                        sitting: sample.sitting,
                        fallen: sample.fallen,
                    },
                    &mut notes,
                );
                if mapper.tracking() && !mapper.untrusted() && !sample.sitting && !sample.fallen {
                    band.strike(mapper.slam(), BAND_STRIKE_M);
                    band_stale = true;
                }
                latest = Some(sample);
                recent.push_back(sample);
                while recent.len() > 128 {
                    recent.pop_front();
                }
                n_odom += 1;
                while let Some(frame) = pending.front() {
                    let bracketed = paired_ns(frame.t_ns) <= sample.t_ns;
                    let stale = sample.t_ns.saturating_sub(frame.t_ns) > 200_000_000;
                    if !bracketed && !stale {
                        break;
                    }
                    let frame = pending.pop_front().expect("front seen");
                    if ingest(
                        &frame,
                        &sample,
                        &recent,
                        &mut lag_sum_us,
                        &mut lag_n,
                        &reprojector,
                        &mut mapper,
                        &mut band,
                        started.elapsed().as_secs_f32(),
                        &mut n_frames_kept,
                    ) {
                        (band_unsaved, band_stale) = (true, true);
                    }
                }
            }
            Event::Shutdown(ack) => {
                if unsaved {
                    match mapper.slam().save(&map_path) {
                        Ok(()) => tracing::info!(path = %map_path.display(), "maploc: session saved"),
                        Err(e) => tracing::warn!(error = %e, "maploc: final save failed"),
                    }
                }
                if band_unsaved {
                    save_band(&band, &map_path, mapper.frozen_set().then_some(band_library.as_deref()).flatten());
                }
                if let Some(rec) = recorder.as_mut() {
                    let _ = rec.flush();
                }
                let _ = ack.send(());
                return;
            }
            Event::Wipe => {
                mapper = Mapper::new(mapper_config(config), Slam::new(SlamConfig::default()));
                fresh_since_boot = false;
                if let Err(e) = std::fs::remove_file(&map_path)
                    && e.kind() != std::io::ErrorKind::NotFound
                {
                    tracing::warn!(error = %e, "maploc: wipe could not delete the session file");
                }
                band.clear();
                band_library = None;
                (band_unsaved, band_stale) = (false, true);
                let _ = std::fs::remove_file(maploc::band::band_path(&map_path));
                unsaved = false;
                known_pose = None;
                rendered = None;
                render_stale = true;
                tracing::info!("maploc: session wiped by request");
            }
            Event::Freeze(on, ack) => {
                mapper.set_frozen(on);
                tracing::info!(frozen = on, "maploc: the map is {}", if on { "frozen: the house is mapped, nothing inks" } else { "live again" });
                let _ = ack.send(Ok(()));
            }
            Event::SaveAs(name, ack) => {
                let path = map_file(&map_path, &name);
                // A session keeps the pose it was saved at, and the next
                // boot on it starts from there. Saved while the duck does
                // not know where it is — down after a fall, carried, lost —
                // that pose is a guess: the twin's house2, saved with the
                // duck fallen at the stairwell, booted at (-65, -286). So a
                // lost duck saves the map with the last pose it knew: the
                // map is whole, nothing inks while lost, and refusing threw
                // a session's map away for a fall in its last minutes
                // (3 house runs in 16, BAM twin, 2026-11-08). Lost since the
                // map was loaded or wiped, it knew none: refused.
                let at = if mapper.tracking() {
                    Ok(None)
                } else if let Some((pose, when)) = known_pose {
                    tracing::info!(
                        name,
                        ago_s = format!("{:.0}", when.elapsed().as_secs_f64()),
                        x = format!("{:.2}", pose.0),
                        y = format!("{:.2}", pose.1),
                        "maploc: lost now; the map is saved with the last pose the duck knew"
                    );
                    Ok(Some(pose))
                } else {
                    Err("the duck does not know where it is right now (after a fall, a carry or a loss); save once its pose is confirmed again".to_string())
                };
                let result = at
                    .and_then(|at| std::fs::create_dir_all(maps_dir(&map_path)).map(|()| at).map_err(|e| format!("cannot create the map library: {e}")))
                    .and_then(|at| {
                        match at {
                            None => mapper.slam().save(&path),
                            Some(pose) => mapper.slam().save_at(&path, pose),
                        }
                        .map_err(|e| format!("cannot write the map: {e}"))
                    });
                if result.is_ok() {
                    save_band(&band, &path, None);
                    band_library = Some(path.clone());
                }
                match &result {
                    Ok(()) => tracing::info!(name, path = %path.display(), "maploc: map saved to the library"),
                    Err(e) => tracing::warn!(name, error = %e, "maploc: map not saved"),
                }
                let _ = ack.send(result);
            }
            Event::Load(name, ack) => {
                let path = map_file(&map_path, &name);
                let loaded = match SessionState::load(&path) {
                    Ok(Some(session)) => Ok(session),
                    // A missing file and an empty one read the same here,
                    // and the caller has to tell them apart.
                    Ok(None) if !path.exists() => Err(format!("no map is saved as \"{name}\"")),
                    Ok(None) => Err(format!("the map \"{name}\" is empty")),
                    Err(e) => Err(format!("cannot read the map \"{name}\": {e}")),
                };
                let result = match loaded {
                    Err(e) => Err(e),
                    Ok(mut session) => {
                        // A duck wakes where it was switched off, and waking
                        // moves it: standing up turned the twin's duck 16°
                        // in its first five seconds. The fresh map the boot
                        // started on has its origin where the duck woke, so
                        // its pose is that motion: carried onto the pose the
                        // session was saved at, it is where "not moved" puts
                        // the duck now. Left out, the seed was 16° off and
                        // refuted at its first window, and the global search
                        // took two to four minutes over what the seed
                        // confirms in one (casa_arredata on the twin, the
                        // perfect map, 2026-09-28). The seed is judged as
                        // ever: agreement twice, unique, no valley.
                        if fresh_since_boot {
                            session.tracked = maploc::pose_graph::compose(session.tracked, mapper.slam().tracked());
                        }
                        let mut slam = Slam::from_session(SlamConfig::default(), session);
                        // A duck that knows where it is on the live map was
                        // not moved by the load: where the live map sits on
                        // the loaded one carries its pose there, and that
                        // is the seed — judged as ever, so a duck the map
                        // contradicts searches on. The session's own saved
                        // pose is where it stood when the file was written,
                        // and the search took 100-160 s on the twin from it
                        // (tools_test, 2026-11-30).
                        let seed = (!fresh_since_boot && mapper.tracking()).then(|| load_seed(&mapper, &mut slam)).flatten();
                        if let Some(seed) = seed {
                            tracing::info!(
                                x = format!("{:.2}", seed.0),
                                y = format!("{:.2}", seed.1),
                                "maploc: the live map sits on the loaded one; the pose there is the seed"
                            );
                            slam.set_tracked(seed);
                        }
                        fresh_since_boot = false;
                        mapper = if seed.is_some() {
                            Mapper::resumed_lost_vouched(mapper_config(config), slam)
                        } else {
                            Mapper::resumed_lost(mapper_config(config), slam)
                        };
                        known_pose = None;
                        band = load_band(&path);
                        band_library = Some(path.clone());
                        (band_unsaved, band_stale) = (true, true);
                        // The loaded map is now the live one: autosave must
                        // write it to the working path.
                        unsaved = true;
                        rendered = None;
                        render_stale = true;
                        notes.clear();
                        tracing::info!(
                            name,
                            submaps = mapper.slam().n_submaps(),
                            "maploc: map adopted from the library; searching for the pose"
                        );
                        Ok(())
                    }
                };
                if let Err(e) = &result {
                    tracing::warn!(name, error = %e, "maploc: map not loaded");
                }
                let _ = ack.send(result);
            }
            Event::Match(only, ack) => {
                let started = Instant::now();
                let result = match mapper.slam().render() {
                    None => Err("the robot has no map yet to compare".to_string()),
                    Some(live) => {
                        let cfg = maploc::align::AlignConfig::default();
                        let live_cells = maploc::align::wall_cells(&live, cfg.certain_log) as u32;
                        let names: Vec<String> = match &only {
                            Some(name) => vec![name.clone()],
                            None => saved_names(&maps_dir(&map_path)),
                        };
                        let mut matches = Vec::new();
                        for name in names {
                            let path = map_file(&map_path, &name);
                            let session = match SessionState::load(&path) {
                                Ok(Some(session)) => session,
                                Ok(None) => continue,
                                Err(e) => {
                                    tracing::warn!(name, error = %e, "maploc: unreadable saved map");
                                    continue;
                                }
                            };
                            let Some(mut saved) = Slam::from_session(SlamConfig::default(), session).render() else {
                                continue;
                            };
                            let found = maploc::align::match_maps(&live, &mut saved, &cfg);
                            if let Some(best) = found.first() {
                                matches.push(MapMatch {
                                    name,
                                    x: best.pose.0,
                                    y: best.pose.1,
                                    yaw: best.pose.2,
                                    wall_residual_m: best.wall_residual_m,
                                    overlap: best.overlap,
                                    floor_on_wall: best.floor_on_wall,
                                    score: best.score,
                                    margin: found.get(1).map(|next| best.score / next.score.max(1e-6)).unwrap_or(1.0),
                                });
                            }
                        }
                        matches.sort_by(|a, b| a.score.total_cmp(&b.score));
                        Ok(MapMatches { live_cells, matches, reason: None })
                    }
                };
                if let Ok(answer) = &result {
                    tracing::info!(
                        live_cells = answer.live_cells,
                        candidates = answer.matches.len(),
                        best = answer.matches.first().map(|m| m.name.as_str()).unwrap_or("-"),
                        took_s = format!("{:.1}", started.elapsed().as_secs_f32()),
                        "maploc: asked whether this map sits inside a saved one"
                    );
                }
                let _ = ack.send(result);
            }
            Event::Adopt(p, ack) => {
                let path = map_file(&map_path, &p.name);
                let result = match SessionState::load(&path) {
                    Ok(Some(session)) => {
                        // The transform carries a point on the live map to
                        // its twin on the saved one, so where the robot
                        // stands now is that transform applied to where it
                        // stands on the live map — composed here, so the
                        // robot may keep walking while the client decides.
                        let here = mapper.slam().tracked();
                        let pose = maploc::pose_graph::compose((p.x, p.y, p.yaw), here);
                        let mut slam = Slam::from_session(SlamConfig::default(), session);
                        // Before the mapper is built: a mapper made from a
                        // session arms its suspicion on the pose the slam
                        // holds at that moment.
                        slam.set_tracked(pose);
                        mapper = Mapper::new(mapper_config(config), slam);
                        band = load_band(&path);
                        band_library = Some(path.clone());
                        (band_unsaved, band_stale) = (true, true);
                        if config.mode == MaplocMode::Localize {
                            tracing::info!("maploc: localize mode — the loaded map is frozen once the pose is confirmed on it");
                        }
                        unsaved = true;
                        rendered = None;
                        render_stale = true;
                        notes.clear();
                        tracing::info!(
                            name = p.name,
                            x = format!("{:.2}", pose.0),
                            y = format!("{:.2}", pose.1),
                            "maploc: saved map adopted; the robot keeps its place, unconfirmed"
                        );
                        Ok(())
                    }
                    Ok(None) if !path.exists() => Err(format!("no map is saved as \"{}\"", p.name)),
                    Ok(None) => Err(format!("the map \"{}\" is empty", p.name)),
                    Err(e) => Err(format!("cannot read the map \"{}\": {e}", p.name)),
                };
                if let Err(e) = &result {
                    tracing::warn!(name = p.name, error = %e, "maploc: map not adopted");
                }
                let _ = ack.send(result);
            }
            Event::Frame(frame) => {
                n_frames += 1;
                if let Some(rec) = recorder.as_mut()
                    && rec
                        .tof(frame.at_us as f64 / 1e6, frame.t_ns, frame.rows, frame.cols, &frame.distance_mm, &frame.status)
                        .is_err()
                {
                    tracing::warn!("maploc: recording write failed; recording stopped");
                    recorder = None;
                }
                if latest.is_none() {
                    continue;
                }
                // A frame newer than every odometry sample waits for the
                // next tick, so the head can be read at the frame's own
                // instant (see `head_at`).
                if frame.t_ns > 0 && recent.back().is_some_and(|s| s.t_ns < paired_ns(frame.t_ns)) {
                    pending.push_back(frame);
                    while pending.len() > 8 {
                        pending.pop_front();
                    }
                    continue;
                }
                let sample = latest.expect("checked above");
                if ingest(
                    &frame,
                    &sample,
                    &recent,
                    &mut lag_sum_us,
                    &mut lag_n,
                    &reprojector,
                    &mut mapper,
                    &mut band,
                    started.elapsed().as_secs_f32(),
                    &mut n_frames_kept,
                ) {
                    (band_unsaved, band_stale) = (true, true);
                }
            }
        }

        for note in notes.drain(..) {
            log_note(note);
        }
        // Known: tracking, not distrusted, on its feet (a fall or a sit
        // turns the mapper lost at once, until a window confirms a pose).
        if mapper.tracking()
            && !mapper.untrusted()
            && latest.as_ref().is_some_and(|s| !s.sitting && !s.fallen)
        {
            known_pose = Some((mapper.slam().tracked(), Instant::now()));
        }
        if mapper.slam_mut().take_dirty() {
            unsaved = true;
            render_stale = true;
        }
        searching.store(mapper.searching(), Ordering::Relaxed);
        watching.store(mapper.watch_due(started.elapsed().as_secs_f32()), Ordering::Relaxed);

        if last_status.elapsed() >= Duration::from_secs(5) {
            last_status = Instant::now();
            tracing::info!(
                odom = n_odom,
                frames = n_frames,
                kept = n_frames_kept,
                windows = mapper.windows(),
                still = mapper.still(),
                tracking = mapper.tracking(),
                moving = latest.as_ref().is_some_and(|s| s.moving),
                sitting = latest.as_ref().is_some_and(|s| s.sitting),
                fallen = latest.as_ref().is_some_and(|s| s.fallen),
                window_frames = mapper.window_frames(),
                submaps = mapper.slam().n_submaps(),
                resting = mapper.resting(),
                "maploc: status"
            );
            if let Some(rec) = recorder.as_mut()
                && rec.flush().is_err()
            {
                tracing::warn!("maploc: recording flush failed; recording stopped");
                recorder = None;
            }
        }

        if map_tx.any() && last_publish.elapsed() >= PUBLISH_EVERY {
            last_publish = Instant::now();
            // The grid re-renders only when the map changed; the pose,
            // tracking and posture fields ride every frame.
            if render_stale || rendered.is_none() {
                rendered = render_grid(&mapper);
                render_stale = false;
                band_stale = true;
            }
            if let Some(grid) = &rendered {
                if band_stale {
                    band_rendered = render_band(&band, &mapper, grid);
                    band_stale = false;
                }
                seq += 1;
                let seated = latest.as_ref().is_some_and(|s| s.sitting || s.fallen);
                let now_s = started.elapsed().as_secs_f32();
                let mut frame = frame_from(&mapper, grid, seq, seated, now_s);
                frame.band = band_rendered.clone();
                map_tx.send(&Published::Frame(Box::new(frame)));
                last_pose = Instant::now();
            }
        }

        // The pose between frames, only on the map the last frame drew: a
        // wipe, a load or an adoption clears `rendered`, and no pose goes
        // out until the new map's first frame has.
        if rendered.is_some() && seq > 0 && map_tx.any() && last_pose.elapsed() >= POSE_EVERY {
            last_pose = Instant::now();
            let seated = latest.as_ref().is_some_and(|s| s.sitting || s.fallen);
            map_tx.send(&Published::Pose(pose_from(&mapper, seq, seated)));
        }

        if (unsaved || band_unsaved) && last_save.elapsed() >= AUTOSAVE_EVERY {
            last_save = Instant::now();
            if unsaved {
                match mapper.slam().save(&map_path) {
                    Ok(()) => unsaved = false,
                    Err(e) => tracing::warn!(error = %e, "maploc: autosave failed"),
                }
            }
            if band_unsaved {
                // A frozen map does not change, so its band is still that
                // map's: the library's copy learns too (the next boot loads
                // the map from the library).
                save_band(&band, &map_path, mapper.frozen_set().then_some(band_library.as_deref()).flatten());
                band_unsaved = false;
            }
        }
    }
}

fn log_note(note: Note) {
    match note {
        Note::WindowIntegrated { beams, windows, mean_residual_m, n_observed, .. } => {
            tracing::info!(
                beams,
                windows,
                agree = format!("{mean_residual_m:.3}/{n_observed}"),
                "maploc: still window integrated"
            );
        }
        Note::WindowDiscarded { beams } => {
            tracing::info!(beams, "maploc: window too thin to judge or ink; discarded");
        }
        Note::WindowQuarantined { mean_residual_m, n_observed } => {
            tracing::info!(
                residual = format!("{mean_residual_m:.3}"),
                n_observed,
                "maploc: window contradicts the map; quarantined"
            );
        }
        Note::WindowRescued { mean_residual_m } => {
            tracing::info!(
                residual = format!("{mean_residual_m:.3}"),
                "maploc: window off the map where the pose was carried, back on it after the tracking's match; drift, not a contradiction"
            );
        }
        Note::SuspectAfterSit => tracing::info!("maploc: robot sat — pose suspect until a window confirms it"),
        Note::CommandedSit => tracing::info!("maploc: robot sat as asked (a skill of ours) — the pose is kept"),
        Note::SuspectAfterFall => tracing::info!("maploc: robot fell — pose suspect until a window confirms it"),
        Note::SatAfterFall => tracing::info!("maploc: seated since the fall — the search is global again"),
        Note::OffMap { stands, best_fit_m } => {
            tracing::warn!(stands, best_fit = format!("{best_fit_m:.3}"), "maploc: nothing seen in these stands is anywhere on the map — the duck stands where the map has nothing");
        }
        Note::PickedUp => tracing::info!("maploc: picked up — the pose is untrusted; the next job finds it first, searching the whole map"),
        Note::PickedUpWhileDown => tracing::info!("maploc: picked up while down from a fall — maybe its own stand-up; the near search goes on, and widens if the scans refute it"),
        Note::PickedUpDoubted => tracing::info!("maploc: picked up on its feet — believed if held 2 s; the detector also fires for a second while it walks"),
        Note::SearchWidened => tracing::warn!("maploc: the scans refute the pose it was carried to, window after window — carried off; searching the whole map"),
        Note::ResumedUnverified { pose } => {
            tracing::warn!(
                x = format!("{:.2}", pose.0),
                y = format!("{:.2}", pose.1),
                "maploc: nothing could judge the pose; resumed unverified"
            );
        }
        Note::RelocalizeCandidate { pose, mean_residual_m } => {
            tracing::info!(
                x = format!("{:.2}", pose.0),
                y = format!("{:.2}", pose.1),
                yaw = format!("{:.2}", pose.2),
                residual = format!("{mean_residual_m:.3}"),
                "maploc: relocalize candidate; awaiting confirmation"
            );
        }
        Note::ShadowAsked { fit, score, margin, overlap, cells, agreed, contra } => {
            tracing::info!(
                x = format!("{:.2}", fit.0),
                y = format!("{:.2}", fit.1),
                yaw = format!("{:.2}", fit.2),
                score = format!("{score:.3}"),
                margin = format!("{margin:.2}"),
                overlap = format!("{overlap:.2}"),
                cells,
                agreed,
                contra = format!("{contra:.2}"),
                "maploc: the map walked since boot fits the saved one here"
            );
        }
        Note::ShadowSeed { pose } => {
            tracing::info!(
                x = format!("{:.2}", pose.0),
                y = format!("{:.2}", pose.1),
                yaw = format!("{:.2}", pose.2),
                "maploc: the walk's fits agree; the pose they give awaits the windows"
            );
        }
        Note::OffMapByRays { refusals } => {
            tracing::warn!(refusals, "maploc: off the map — every place the search proposed has the window's rays through the map's walls");
        }
        Note::RelocalizeRayRefused { pose, crossed, judged } => {
            tracing::info!(
                x = format!("{:.2}", pose.0),
                y = format!("{:.2}", pose.1),
                crossed,
                judged,
                "maploc: a place refused — the window's rays would pass through the map's walls"
            );
        }
        Note::SeedJudged { pose, verdict, agreed, kept } => {
            tracing::debug!(
                x = format!("{:.2}", pose.0),
                y = format!("{:.2}", pose.1),
                yaw = format!("{:.2}", pose.2),
                verdict,
                agreed,
                kept,
                "maploc: a window judged the seed"
            );
        }
        Note::ShadowSeedRefuted => {
            tracing::info!("maploc: a window refuted the walk's pose; searching on");
        }
        Note::RelocalizeFenced { pose, shadow, distance_m } => {
            tracing::info!(
                x = format!("{:.2}", pose.0),
                y = format!("{:.2}", pose.1),
                shadow_x = format!("{:.2}", shadow.0),
                shadow_y = format!("{:.2}", shadow.1),
                distance_m = format!("{distance_m:.2}"),
                "maploc: a search's place refused — metres from where the walk's fit put the duck"
            );
        }
        Note::RelocalizeCandidateJudged { pose, verdict, mean_residual_m, n_observed, n_beams, chord_m } => {
            tracing::info!(
                x = format!("{:.2}", pose.0),
                y = format!("{:.2}", pose.1),
                yaw = format!("{:.2}", pose.2),
                verdict,
                residual = format!("{mean_residual_m:.3}"),
                observed = format!("{n_observed}/{n_beams}"),
                chord_m = format!("{chord_m:.2}"),
                "maploc: relocalize candidate dropped — this window did not confirm it"
            );
        }
        Note::RelocalizeAmbiguous { pose, along } => {
            tracing::info!(
                x = format!("{:.2}", pose.0),
                y = format!("{:.2}", pose.1),
                along = format!("{:.0}°", along.1.atan2(along.0).to_degrees()),
                "maploc: relocalize candidate not believed — the scan leaves a valley through it"
            );
        }
        Note::LostTracking { mean_residual_m, n_observed } => {
            tracing::warn!(
                residual = format!("{mean_residual_m:.3}"),
                n_observed,
                "maploc: scans contradict the map here — tracking lost, searching"
            );
        }
        Note::Relocalized { pose, mean_residual_m } => {
            tracing::info!(
                x = format!("{:.2}", pose.0),
                y = format!("{:.2}", pose.1),
                yaw = format!("{:.2}", pose.2),
                residual = format!("{mean_residual_m:.3}"),
                "maploc: relocalized"
            );
        }
        Note::RelocalizeRejected { best_pose, mean_residual_m } => {
            tracing::debug!(
                x = format!("{:.2}", best_pose.0),
                y = format!("{:.2}", best_pose.1),
                residual = format!("{mean_residual_m:.3}"),
                "maploc: relocalize attempt rejected"
            );
        }
        Note::TrackingCorrected { dx, dy, dyaw, residual_before_m, residual_after_m, n_beams_used } => {
            tracing::info!(
                dx = format!("{dx:.3}"),
                dy = format!("{dy:.3}"),
                dyaw = format!("{dyaw:.3}"),
                residual = format!("{residual_before_m:.3}->{residual_after_m:.3}"),
                beams = n_beams_used,
                "maploc: tracked pose corrected against the map"
            );
        }
        Note::LoopClosed { n_loops, dx, dy, dyaw } => {
            tracing::info!(
                loops = n_loops,
                dx = format!("{dx:.3}"),
                dy = format!("{dy:.3}"),
                dyaw = format!("{dyaw:.3}"),
                "maploc: loop closed; tracked pose corrected"
            );
        }
        Note::WindowHeld { residual_m, correction_m } => {
            tracing::debug!(
                residual = format!("{residual_m:.3}"),
                correction = format!("{correction_m:.3}"),
                "maploc: settling after the resume; window corrects the pose, inks nothing"
            );
        }
        Note::RestBegan { still_s } => {
            tracing::info!(
                still_s = format!("{still_s:.0}"),
                "maploc: resting — a long idle stand: no window corrects the pose, odometry carries it, a watch judges one against the map now and then"
            );
        }
        Note::RestWatched(w) => {
            tracing::info!(
                verdict = w.verdict.as_str(),
                residual = format!("{:.3}", w.residual_m),
                observed = format!("{}/{}", w.n_observed, w.n_beams),
                offset_m = format!("{:.3}", w.offset_m),
                offset_deg = format!("{:.1}", w.offset_rad.to_degrees()),
                "maploc: rest watch — one window judged against the map, nothing applied"
            );
        }
        Note::RestEnded { rested_s, why } => {
            let what = match why {
                "doubt" => "the map contradicts the pose",
                "drift" => "the pose drifted: the windows correct it again",
                "job" => "a job drives the body",
                "motion" => "the body walked",
                "pushed" => "the body was moved with nobody walking it",
                _ => "the duck sat or fell",
            };
            if why == "doubt" {
                tracing::warn!(rested_s = format!("{rested_s:.0}"), why, "maploc: rest over — {what}");
            } else {
                tracing::info!(rested_s = format!("{rested_s:.0}"), why, "maploc: rest over — {what}");
            }
        }
        Note::Untrusted => {
            tracing::warn!("maploc: the duck may have been moved while it rested — the pose is untrusted; the next job finds it first");
        }
        Note::Settled { held, gave_up } => {
            if gave_up {
                tracing::warn!(held, "maploc: settling gave up — the map could not judge; inking resumes");
            } else {
                tracing::info!(held, "maploc: pose settled on the map; inking resumes");
            }
        }
    }
}

/// The wire frame's 64 zones as metres, `None` where the sensor said the
/// measurement is not to be trusted.
fn decode_ranges(frame: &proto::TofFrame) -> Option<[Option<f64>; maploc::flat::N_ZONES]> {
    const N: usize = maploc::flat::N_ZONES;
    if frame.distance_mm.len() != N || frame.status.len() != N {
        return None;
    }
    let mut out = [None; N];
    for (slot, (&mm, &status)) in out.iter_mut().zip(frame.distance_mm.iter().zip(frame.status.iter())) {
        if TOF_STATUS_VALID.contains(&status) && mm > 0 {
            *slot = Some(f64::from(mm) / 1000.0);
        }
    }
    Some(out)
}

/// A rendered composite, already trinarized and base64'd — everything in a
/// [`MapFrame`] that only changes when the map's ink does.
struct RenderedGrid {
    x_min: f32,
    y_min: f32,
    cell_m: f32,
    rows: u32,
    cols: u32,
    cells: String,
}

fn render_grid(mapper: &Mapper) -> Option<RenderedGrid> {
    let grid = mapper.slam().render()?;
    let mut cells = Vec::with_capacity(grid.width() * grid.height());
    for i in 0..grid.height() {
        for j in 0..grid.width() {
            let lo = grid.log_at(i, j);
            cells.push(if lo > 150 {
                2u8
            } else if lo < -50 {
                1
            } else {
                0
            });
        }
    }
    Some(RenderedGrid {
        x_min: grid.cfg().x_range.0,
        y_min: grid.cfg().y_range.0,
        cell_m: grid.cell(),
        rows: grid.height() as u32,
        cols: grid.width() as u32,
        cells: wire::b64_encode(&cells),
    })
}

/// The band on the rendered grid's cells, base64'd.
fn render_band(band: &AnchoredBand, mapper: &Mapper, grid: &RenderedGrid) -> Option<String> {
    let view = band.view(mapper.slam());
    (!view.is_empty()).then(|| wire::b64_encode(&view.render(grid.x_min, grid.y_min, grid.cell_m, grid.rows as usize, grid.cols as usize)))
}

/// The band saved beside the session at `session`; empty when there is
/// none or it cannot be read.
fn load_band(session: &Path) -> AnchoredBand {
    AnchoredBand::load(BandConfig::default(), session).unwrap_or_else(|e| {
        tracing::warn!(error = %e, path = %maploc::band::band_path(session).display(), "maploc: the band is unreadable; starting it afresh");
        AnchoredBand::new(BandConfig::default())
    })
}

/// The band beside the working session, and beside `library` too.
fn save_band(band: &AnchoredBand, session: &Path, library: Option<&Path>) {
    for path in std::iter::once(session).chain(library) {
        if let Err(e) = band.save(path) {
            tracing::warn!(error = %e, path = %maploc::band::band_path(path).display(), "maploc: the band was not saved");
        }
    }
}

/// The pose fields of [`frame_from`], for the frame `seq`.
fn pose_from(mapper: &Mapper, seq: u64, seated: bool) -> crate::map::MapPose {
    let f = frame_fields(mapper);
    crate::map::MapPose { seq, x: f.0, y: f.1, yaw: f.2, tracking: f.3, seated, pose_sigma: f.4 }
}

/// Pose, tracking and sigma, as both the frame and the pose carry them.
fn frame_fields(mapper: &Mapper) -> (f64, f64, f64, bool, Option<crate::map::PoseSigma>) {
    let (x, y, yaw) = mapper.slam().tracked();
    let sigma = mapper.pose_covariance().map(|c| {
        let s = maploc::uncertainty::sigmas(&c);
        crate::map::PoseSigma {
            xy_major_m: s.xy_major_m,
            xy_minor_m: s.xy_minor_m,
            major_axis_deg: s.major_axis.1.atan2(s.major_axis.0).to_degrees(),
            yaw_deg: s.yaw_rad.to_degrees(),
        }
    });
    (f64::from(x), f64::from(y), f64::from(yaw), mapper.tracking() && mapper.slam().n_submaps() > 0, sigma)
}

/// The wire frame: the cached grid plus everything that moves every second.
/// `now_s` is the mapper's clock, for the age of the last rest's watch.
fn frame_from(mapper: &Mapper, grid: &RenderedGrid, seq: u64, seated: bool, now_s: f32) -> MapFrame {
    let (x, y, yaw, tracking, pose_sigma) = frame_fields(mapper);
    MapFrame {
        seq,
        x,
        y,
        yaw,
        tracking,
        x_min: grid.x_min,
        y_min: grid.y_min,
        cell_m: grid.cell_m,
        rows: grid.rows,
        cols: grid.cols,
        cells: grid.cells.clone(),
        n_submaps: mapper.slam().n_submaps() as u32,
        n_loops: mapper.slam().n_loops() as u32,
        windows: mapper.windows(),
        still: mapper.still(),
        seated,
        frozen: mapper.frozen_set(),
        pose_sigma,
        resting: mapper.resting(),
        untrusted: mapper.untrusted(),
        off_map: mapper.off_map(),
        band: None,
        rest_watch: mapper.last_watch().map(|w| crate::map::RestWatchSeen {
            verdict: w.verdict.as_str().to_string(),
            ago_s: f64::from((now_s - w.at_s).max(0.0)).round(),
            residual_m: w.residual_m.is_finite().then(|| (f64::from(w.residual_m) * 1000.0).round() / 1000.0),
            observed: w.n_observed,
            beams: w.n_beams,
            offset_m: (f64::from(w.offset_m) * 1000.0).round() / 1000.0,
            offset_deg: (f64::from(w.offset_rad).to_degrees() * 10.0).round() / 10.0,
        }),
    }
}

/// The odometry sample as it was at `t_ns`: the two samples around that
/// instant, the head angles, gravity and height interpolated between
/// them, the rest from the later one. `None` when the frame carries no
/// time or the ring does not bracket it — the caller then falls back to
/// the latest sample. Also returns how far behind the frame the latest
/// sample was, microseconds, for the log.
fn head_at(recent: &std::collections::VecDeque<OdomSample>, t_ns: u64) -> Option<(OdomSample, i64)> {
    if t_ns == 0 || recent.len() < 2 {
        return None;
    }
    let last = recent.back()?;
    if last.t_ns < t_ns {
        return None;
    }
    let after = recent.iter().position(|s| s.t_ns >= t_ns)?;
    if after == 0 {
        return None;
    }
    let (a, b) = (&recent[after - 1], &recent[after]);
    let span = (b.t_ns - a.t_ns) as f64;
    let f = if span > 0.0 { (t_ns - a.t_ns) as f64 / span } else { 1.0 };
    let mix = |x: f64, y: f64| x + (y - x) * f;
    let mut paired = *b;
    for k in 0..4 {
        paired.head[k] = mix(a.head[k], b.head[k]);
    }
    for k in 0..3 {
        paired.gravity[k] = mix(a.gravity[k], b.gravity[k]);
    }
    paired.trunk_z = mix(a.trunk_z, b.trunk_z);
    Some((paired, (last.t_ns as i64 - t_ns as i64) / 1000))
}

/// Counters for the head pairing's log (see `ingest`).
struct Pairing {
    paired: AtomicU64,
    fell_back: AtomicU64,
    d_yaw_mdeg: AtomicU64,
    d_yaw_max_mdeg: AtomicU64,
}
static PAIRING: Pairing = Pairing { paired: AtomicU64::new(0), fell_back: AtomicU64::new(0), d_yaw_mdeg: AtomicU64::new(0), d_yaw_max_mdeg: AtomicU64::new(0) };

/// One depth frame into the mapper, projected with the odometry sample of
/// its own instant when the ring brackets it, else with `sample`.
#[allow(clippy::too_many_arguments)]
fn ingest(
    frame: &proto::TofFrame,
    sample: &OdomSample,
    recent: &std::collections::VecDeque<OdomSample>,
    lag_sum_us: &mut i64,
    lag_n: &mut u64,
    reprojector: &Reprojector,
    mapper: &mut Mapper,
    band: &mut AnchoredBand,
    t_s: f32,
    n_frames_kept: &mut u64,
) -> bool {
    // Resting, a frame is reprojected only for a watch's window.
    if !mapper.wants_frames(t_s) {
        return false;
    }
    let Some(ranges) = decode_ranges(frame) else {
        return false;
    };
    // Pair the frame with the head at the instant its depth was taken
    // (see `head_lead_ns`).
    let at = paired_ns(frame.t_ns);
    let latest = *sample;
    let sample = match head_at(recent, at) {
        Some((paired, lag_us)) => {
            *lag_sum_us += lag_us;
            *lag_n += 1;
            if *lag_n == 200 {
                tracing::info!(
                    mean_lag_ms = format!("{:.1}", *lag_sum_us as f64 / 200.0 / 1000.0),
                    "maploc: depth frames paired with the head at their own time"
                );
            }
            PAIRING.paired.fetch_add(1, AtomicOrdering::Relaxed);
            paired
        }
        None => {
            PAIRING.fell_back.fetch_add(1, AtomicOrdering::Relaxed);
            *sample
        }
    };
    // How far the head used for this frame sits from the latest sample's:
    // what the pairing changes, logged every 600 frames with the share
    // paired (a head sweeping at a stand, paired off by tens of
    // milliseconds, points every beam degrees wrong — the replay of
    // casa_arredata's first session: walls 91 % on paired to the last
    // sample before the frame, 97 % paired to the frame's own time).
    let d_yaw_mdeg = ((sample.head[2] - latest.head[2]).abs().to_degrees() * 1000.0) as u64;
    PAIRING.d_yaw_mdeg.fetch_add(d_yaw_mdeg, AtomicOrdering::Relaxed);
    PAIRING.d_yaw_max_mdeg.fetch_max(d_yaw_mdeg, AtomicOrdering::Relaxed);
    let n = PAIRING.paired.load(AtomicOrdering::Relaxed) + PAIRING.fell_back.load(AtomicOrdering::Relaxed);
    if n % 600 == 0 {
        let (p, f) = (PAIRING.paired.swap(0, AtomicOrdering::Relaxed), PAIRING.fell_back.swap(0, AtomicOrdering::Relaxed));
        let (d, dmax) = (PAIRING.d_yaw_mdeg.swap(0, AtomicOrdering::Relaxed), PAIRING.d_yaw_max_mdeg.swap(0, AtomicOrdering::Relaxed));
        tracing::info!(
            paired = p,
            fell_back = f,
            head_yaw_vs_latest_mean_deg = format!("{:.2}", d as f64 / 1000.0 / (p + f).max(1) as f64),
            head_yaw_vs_latest_max_deg = format!("{:.2}", dmax as f64 / 1000.0),
            "maploc: head pairing over the last 600 frames"
        );
    }
    let posture = Posture { gravity: sample.gravity, trunk_height_m: (sample.trunk_z > 0.02).then_some(sample.trunk_z) };
    let flat = maploc::flat::flatten(reprojector, &ranges, sample.head, &posture);
    // The band books only what a standing body saw with its pose tracked:
    // walking, the trunk pitches and the frame's pose is a guess (the
    // cliff guard's rule, and the mapper's own).
    let booked = !sample.moving
        && !sample.sitting
        && !sample.fallen
        && mapper.still()
        && mapper.tracking()
        && !mapper.untrusted()
        && band.observe(mapper.slam(), &flat.rays);
    if flat.angles_body.is_empty() {
        return booked;
    }
    let scan = Scan::from_polar(&flat.angles_body, &flat.ranges, flat.sensor_xy, 1e-3);
    if mapper.frame(t_s, scan) {
        *n_frames_kept += 1;
    }
    booked
}

/// `MAPLOC_HEAD_LEAD_MS`: the frame is paired with the head and the trunk's
/// tilt this much after its stamp; negative is before. 5 ms by default: on
/// the twin, with 0 the standing drift was +0.17/+0.22°/min, with 20 and 40
/// negative (2026-09-16); on Pollen's real recordings (salone_jj s2, s3)
/// every frame's hits placed at the true pose land on the room's obstacles
/// best between 0 and 20 ms (78–81 % within 5 cm), −60 ms worse (70–75 %),
/// 2026-11-16.
fn head_lead_ns() -> i64 {
    static V: std::sync::OnceLock<i64> = std::sync::OnceLock::new();
    *V.get_or_init(|| {
        std::env::var("MAPLOC_HEAD_LEAD_MS")
            .ok()
            .and_then(|v| v.parse::<f64>().ok())
            .filter(|ms| ms.is_finite())
            .map(|ms| (ms * 1e6) as i64)
            .unwrap_or(5_000_000)
    })
}

/// The instant a frame stamped `t_ns` pairs with the head (0: unstamped).
fn paired_ns(t_ns: u64) -> u64 {
    if t_ns == 0 {
        return 0;
    }
    (t_ns as i64).saturating_add(head_lead_ns()).max(1) as u64
}

/// The mapper's config from `[maploc]` — one place, so a mode is not
/// forgotten by one of the four constructions (Localize was, 2026-09-16).
fn mapper_config(config: &MaplocConfig) -> MapperConfig {
    MapperConfig {
        continuous: config.mode == MaplocMode::Continuous,
        frozen: config.mode == MaplocMode::Localize,
        ..MapperConfig::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(t_ns: u64, yaw: f64) -> OdomSample {
        OdomSample {
            odom: (0.0, 0.0, 0.0),
            gravity: [0.0, 0.0, -1.0],
            trunk_z: 0.12,
            head: [0.0, 0.0, yaw, 0.0],
            t_ns,
            moving: false,
            sitting: false,
            fallen: false,
            held: false,
        }
    }

    /// The renice is the worker's alone: the thread that asked is lower,
    /// the rest of the daemon is where it was.
    #[cfg(target_os = "linux")]
    #[test]
    fn only_the_worker_thread_is_lowered() {
        let before = unsafe { libc::getpriority(libc::PRIO_PROCESS, 0) };
        let inside = std::thread::spawn(|| {
            lower_this_thread(WORKER_NICE_STEP);
            unsafe { libc::getpriority(libc::PRIO_PROCESS, 0) }
        })
        .join()
        .unwrap();
        assert_eq!(inside, before + WORKER_NICE_STEP);
        assert_eq!(unsafe { libc::getpriority(libc::PRIO_PROCESS, 0) }, before);
    }

    #[test]
    fn a_frame_gets_the_head_of_its_own_instant() {
        let ring: std::collections::VecDeque<OdomSample> =
            [sample(1_000_000, 0.0), sample(21_000_000, 0.2), sample(41_000_000, 0.4)].into_iter().collect();
        let (paired, lag_us) = head_at(&ring, 11_000_000).expect("bracketed");
        assert!((paired.head[2] - 0.1).abs() < 1e-9, "{}", paired.head[2]);
        assert_eq!(lag_us, 30_000);
        let (paired, _) = head_at(&ring, 21_000_000).unwrap();
        assert!((paired.head[2] - 0.2).abs() < 1e-9);
        assert!(head_at(&ring, 0).is_none());
        assert!(head_at(&ring, 50_000_000).is_none());
        assert!(head_at(&ring, 500_000).is_none());
    }
}
