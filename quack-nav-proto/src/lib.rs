//! The wire between `quack-navd` and its clients.
//!
//! NDJSON, JSON-RPC 2.0, on the daemon's Unix socket — `robotd`'s own
//! shape. This crate holds what both ends must agree on: the version, the
//! method names, the params and results, the error codes. No I/O. The
//! daemon and every client build against it, so a member renamed is a
//! compile error on both sides rather than a silence on the wire.
//!
//! The design is `docs/design/service.md`; the history of the versions is
//! `docs/protocol.md`.
//!
//! # The version
//!
//! [`API_VERSION`] is bumped by every change a client could notice: a new
//! method, a new member, a new event. A skew is logged and served, never
//! refused: an older client does not call what it does not know, a newer
//! one calling a method this daemon lacks gets [`code::METHOD_NOT_FOUND`],
//! an unknown member [`code::INVALID_PARAMS`] naming it.
//!
//! # v1 — the hello
//!
//! [`method::HELLO`]: which version is speaking, which build, which methods
//! and events it serves. `nav.catalog` and `nav.call` are unchanged from
//! before the version existed, and stay.
//!
//! # v2 — events, pushed
//!
//! [`method::SUBSCRIBE`] turns a connection into a stream of
//! [`method::EVENT`] notifications ([`Event`]) on the [`topic`]s asked for,
//! interleaved with the answers to whatever else the client asks on it.
//! Best effort and in order; a subscriber that does not read is closed, not
//! waited for.
//!
//! # v3 — one owner at a time
//!
//! [`method::CLAIM`] gives a connection a short lease: while it holds it the
//! tools that move the duck are refused to every other connection with
//! [`code::LEASED`] and the holder's name. Reads never are, a stop never
//! is (and a stop ends the lease). [`method::RELEASE`], the ttl and the
//! holder's connection closing end it. The [`topic::LEASE`] event says so.
//!
//! # v4 — a queue of jobs
//!
//! [`method::JOBS`] takes steps (`{tool, args}`) and runs them in order on
//! the board, each to its end, saying each end on [`topic::QUEUE`]; the
//! first that fails stops the queue unless `on_failure` is `continue`. With
//! no steps it answers the queue's state; with `stop` it ends it.
//!
//! # v5 — doing, not only walking
//!
//! [`method::ACT`] carries out one of `robotd`'s skills — read from
//! `robot.skills` at run time — as a queue of its own: a walk to `at`
//! first when given, then `robot.do`, watched to its end on the state
//! stream's policy label. The catalogue gains `robot.skills` and
//! `robot.act`, the same for an agent that only knows `nav.call`.
//!
//! # v6 — navigation gives way
//!
//! Navigation is the duck's lowest layer: [`method::SUSPEND`] holds a
//! running journey or exploration still for a holder — a leg in flight
//! ends, nothing walks, the head is left alone, the job keeps everything
//! it knows — and [`method::RESUME`] lets it go; with no holder left the
//! job goes on from wherever the duck then stands, its route planned
//! again and its time budget stretched by the time held. A stop ends a
//! suspended job as any other. The duck's own search for itself (the
//! homecoming at boot, the relocalisation before a job) is held the same
//! way and searches on afterwards. `nav.act` with no walk (`at` absent or
//! `"here"`) during a job suspends it for the skill and resumes it after.
//! The status's `explore.state` reads `suspended` meanwhile, with
//! `explore.suspended` `{by: [{holder, why}], for_s}`; the [`topic::JOB`]
//! event says both.
//!
//! The daemon also yields on its own to another client it sees on
//! robotd's state stream: holder `legs` (a twist not its own), holder
//! `skill` (a skill it did not ask for), each let go after a quiet spell
//! (`QK_YIELD_QUIET_S`, 3 s; `QK_YIELD=off` turns it off).

use serde::{Deserialize, Serialize};

pub const API_VERSION: u32 = 6;

/// The methods `quack-navd` serves.
pub mod method {
    /// Which version is speaking ([`super::HelloResult`]). v1.
    pub const HELLO: &str = "nav.hello";
    /// The tools, each with its JSON schema: the agents' view.
    pub const CATALOG: &str = "nav.catalog";
    /// One tool: `{name, args}`.
    pub const CALL: &str = "nav.call";
    /// The knobs: read, set, reset (the knobs page owns them).
    pub const KNOBS: &str = "nav.knobs";
    /// Under systemd, answer, then restart with the knobs read anew.
    pub const RESTART: &str = "nav.restart";

    /// The connection becomes a stream of events ([`super::SubscribeParams`]). v2.
    pub const SUBSCRIBE: &str = "nav.subscribe";
    /// A notification the daemon writes to a subscriber ([`super::Event`]). v2.
    pub const EVENT: &str = "nav.event";

    /// A lease on the duck's motion ([`super::ClaimParams`]). v3.
    pub const CLAIM: &str = "nav.claim";
    /// The lease given back ([`super::ReleaseParams`]). v3.
    pub const RELEASE: &str = "nav.release";

    /// A queue of jobs run on the board ([`super::JobsParams`]). v4.
    pub const JOBS: &str = "nav.jobs";

    /// One of robotd's skills, carried out as a job ([`super::ActParams`]). v5.
    pub const ACT: &str = "nav.act";

    /// The running job held still for a holder ([`super::SuspendParams`]). v6.
    pub const SUSPEND: &str = "nav.suspend";
    /// A holder lets the job go ([`super::ResumeParams`]). v6.
    pub const RESUME: &str = "nav.resume";

    /// Every method this version serves, in the order `nav.hello` lists them.
    pub const ALL: [&str; 12] = [HELLO, CATALOG, CALL, KNOBS, RESTART, SUBSCRIBE, CLAIM, RELEASE, JOBS, ACT, SUSPEND, RESUME];
}

/// The event topics. v2.
pub mod topic {
    /// A job's state changed: `{state, kind, goal, reason, self_started,
    /// suspended}` — `state` `suspended` while something holds the job
    /// still (v6), `suspended` then `{by: [{holder, why}], for_s}`.
    pub const JOB: &str = "job";
    /// At most once a second while a job runs: `{legs, refusals, target_distance_m, route_m}`.
    pub const JOB_PROGRESS: &str = "job.progress";
    /// The map's pose became trusted, or stopped being: `{tracking, untrusted, pose}`.
    pub const POSE: &str = "pose";
    /// The body is down or seated during a job: `{pose}`.
    pub const FALL: &str = "fall";
    /// The explorer asks the person what a place is: `{pose}`.
    pub const QUESTION: &str = "question";
    /// The lease was taken, given back, ended by a stop, by its ttl or by
    /// its connection: `{state, holder, why}`. v3.
    pub const LEASE: &str = "lease";
    /// A queue's step ended, or the queue did: `{state, index?, tool?, ok?, reason?}`. v4.
    pub const QUEUE: &str = "queue";

    pub const ALL: [&str; 7] = [JOB, JOB_PROGRESS, POSE, FALL, QUESTION, LEASE, QUEUE];
}

/// JSON-RPC error codes. The first four are the specification's; the
/// daemon's own start at −32000.
pub mod code {
    pub const PARSE_ERROR: i64 = -32700;
    pub const INVALID_REQUEST: i64 = -32600;
    pub const METHOD_NOT_FOUND: i64 = -32601;
    pub const INVALID_PARAMS: i64 = -32602;
    /// A tool answered with an error: its message says why.
    pub const TOOL_ERROR: i64 = -32000;
    /// Another connection holds the lease on the duck's motion; the message
    /// names it. v3.
    pub const LEASED: i64 = -32010;
}

/// `nav.hello` takes nothing, or what the client wants known about itself
/// for the daemon's log. Unknown members are refused, as everywhere.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HelloParams {
    /// Who is asking ("quacksat", "quack-control", an agent's name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client: Option<String>,
    /// The protocol version the client was built against.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub api_version: Option<u32>,
}

/// What `nav.hello` answers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HelloResult {
    pub api_version: u32,
    /// The daemon's package version.
    pub daemon_version: String,
    /// The source revision the running binary was built from, when the
    /// build knew it (`QUACK_NAV_REVISION` at build time); `null` otherwise.
    /// Always serialised, so the wire's shape does not depend on the value.
    pub revision: Option<String>,
    /// The methods served, [`method::ALL`] of this version.
    pub methods: Vec<String>,
    /// The event topics a subscription may ask for (none before v2).
    pub events: Vec<String>,
}

impl HelloResult {
    /// The hello of this build: the version, the methods and the events
    /// this crate names, with the daemon's own version and revision.
    pub fn of_this_build(daemon_version: &str, revision: Option<&str>) -> Self {
        Self {
            api_version: API_VERSION,
            daemon_version: daemon_version.to_string(),
            revision: revision.map(str::to_string),
            methods: method::ALL.iter().map(|m| m.to_string()).collect(),
            events: topic::ALL.iter().map(|t| t.to_string()).collect(),
        }
    }
}

/// `nav.subscribe`: the topics wanted, all of them when absent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SubscribeParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topics: Option<Vec<String>>,
}

/// What `nav.subscribe` answers: the topics granted (an unknown one is
/// refused by name, not dropped).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubscribeResult {
    pub topics: Vec<String>,
}

impl SubscribeParams {
    /// The topics this asks for, checked against [`topic::ALL`].
    pub fn granted(&self) -> Result<Vec<String>, String> {
        let asked: Vec<String> = match &self.topics {
            None => topic::ALL.iter().map(|t| t.to_string()).collect(),
            Some(t) => t.clone(),
        };
        if let Some(bad) = asked.iter().find(|t| !topic::ALL.contains(&t.as_str())) {
            return Err(format!("no topic `{bad}` (there are: {})", topic::ALL.join(", ")));
        }
        Ok(asked)
    }
}

/// One `nav.event` notification's params.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub topic: String,
    /// Per connection, from 1, without gaps: a client can tell it missed one.
    pub seq: u64,
    /// The daemon's monotonic seconds.
    pub t: f64,
    pub data: serde_json::Value,
}

/// `nav.claim`: who claims, for how long (at most 300 s), and the token of
/// the lease it holds when renewing from another connection.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClaimParams {
    pub holder: String,
    #[serde(default = "ClaimParams::default_ttl")]
    pub ttl_s: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

impl ClaimParams {
    fn default_ttl() -> f64 {
        60.0
    }
}

/// What `nav.claim` answers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClaimResult {
    pub token: String,
    pub holder: String,
    /// Seconds until it ends unless renewed.
    pub ttl_s: f64,
}

/// `nav.release`: the lease's token (the holder's own connection may leave
/// it out).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token: Option<String>,
}

/// `nav.jobs`: steps to run, what to do when one fails, or a stop. With
/// neither steps nor stop it answers the queue's state.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobsParams {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<Vec<JobStep>>,
    /// `stop` (the default) or `continue`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_failure: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<bool>,
}

/// One step: a tool and its args, as `nav.call` takes them.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JobStep {
    pub tool: String,
    #[serde(default)]
    pub args: serde_json::Value,
}

/// `nav.act`: the skill, by the name `robot.skills` gives it, and where:
/// absent or `"here"` as the duck stands, a named place, or `{x, y}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActParams {
    pub skill: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<serde_json::Value>,
}

/// `nav.suspend`: who holds the running job (or the duck's own search) still, and why (said in the
/// status and the job event). The same holder asking again only changes
/// the why. v6.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuspendParams {
    pub holder: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// `nav.resume`: the holder that lets the job go. v6.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResumeParams {
    pub holder: String,
}

/// What a skew between the client's build and the daemon's means, for the
/// client's log: never a reason to stop.
pub fn skew(client: u32, daemon: u32) -> Option<String> {
    use std::cmp::Ordering::*;
    match client.cmp(&daemon) {
        Equal => None,
        Less => Some(format!("the daemon speaks v{daemon}, this client v{client}: what came after v{client} is not used")),
        Greater => Some(format!("the daemon speaks v{daemon}, this client v{client}: what came after v{daemon} answers METHOD_NOT_FOUND")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hello_names_this_version_and_its_methods() {
        let h = HelloResult::of_this_build("0.3.0", None);
        assert_eq!(h.api_version, API_VERSION);
        assert_eq!(h.methods, method::ALL);
        let v = serde_json::to_value(&h).unwrap();
        assert!(v.get("revision").is_some_and(|r| r.is_null()), "always serialised: {v}");
        let back: HelloResult = serde_json::from_value(v).unwrap();
        assert_eq!(back, h);
    }

    #[test]
    fn an_unknown_member_of_the_hello_is_refused_by_name() {
        let e = serde_json::from_value::<HelloParams>(serde_json::json!({"client": "x", "colour": "blue"})).unwrap_err();
        assert!(e.to_string().contains("colour"), "{e}");
        assert_eq!(serde_json::from_value::<HelloParams>(serde_json::json!({})).unwrap(), HelloParams::default());
    }

    #[test]
    fn a_subscription_grants_what_exists_and_names_what_does_not() {
        assert_eq!(SubscribeParams::default().granted().unwrap().len(), topic::ALL.len());
        let p = SubscribeParams { topics: Some(vec!["job".into(), "fall".into()]) };
        assert_eq!(p.granted().unwrap(), vec!["job", "fall"]);
        let e = SubscribeParams { topics: Some(vec!["weather".into()]) }.granted().unwrap_err();
        assert!(e.contains("weather"), "{e}");
        assert_eq!(HelloResult::of_this_build("x", None).events, topic::ALL);
    }

    #[test]
    fn a_skew_is_said_not_refused() {
        assert_eq!(skew(1, 1), None);
        assert!(skew(1, 3).unwrap().contains("not used"));
        assert!(skew(3, 1).unwrap().contains("METHOD_NOT_FOUND"));
    }
}
