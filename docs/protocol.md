# The protocol

quack-navd's wire: NDJSON, JSON-RPC 2.0, on its Unix socket (`socket` in the config,
`/run/quack-nav/nav.sock` on the duck). The types are the `quack-nav-proto` crate's; the design
is [`design/service.md`](design/service.md); the tools behind `nav.call` are
[`control-contract.md`](control-contract.md).

A client sends `nav.hello` first and logs what it gets. A version skew is logged and served,
never refused: an older client does not call what it does not know; a method this daemon lacks
answers `METHOD_NOT_FOUND` (−32601), an unknown member `INVALID_PARAMS` (−32602) naming it.

## Methods

| method | since | params | result |
|---|---|---|---|
| `nav.hello` | v1 | `{client?, api_version?}` — who asks and the version it was built against, for the daemon's log | `{api_version, daemon_version, revision, methods, events}` |
| `nav.subscribe` | v2 | `{topics?}` — all when absent | `{topics}` granted; an unknown topic refused by name. From then on the connection carries `nav.event` notifications; once per connection |
| `nav.claim` | v3 | `{holder, ttl_s?, token?}` — a name for people, 60 s by default and 300 at most, the token when renewing from another connection | `{token, holder, ttl_s}`; −32010 when another connection holds it |
| `nav.release` | v3 | `{token?}` — the holder's own connection may leave it out | `{released, holder?}` |
| `nav.jobs` | v4 | `{steps: [{tool, args}…], on_failure?}` to start (1–32 steps, `stop` by default or `continue`); `{}` for the state; `{stop: true}` to end it | `{queued, on_failure}`; `{running, steps, done}`; `{stopping}` |
| `nav.act` | v5 | `{skill, at?}` — a skill `robot.skills` names; `at` `"here"` (default), a place's name or `{x, y}` | `{queued, started}`; the end on `queue` |
| `nav.suspend` | v6 | `{holder, why?}` — a name for whoever takes the body, and a reason for the log | `{suspended, new_holder, holders}`; refused when no journey or exploration runs and the duck is not searching for itself |
| `nav.resume` | v6 | `{holder}` | `{released, suspended, holders}` — `suspended` stays true while another holder holds |
| `nav.catalog` | before v1 | — | the tools, each `{name, description, parameters}` |
| `nav.call` | before v1 | `{name, args}` | the tool's answer; a tool's own error is −32000 with its message |
| `nav.knobs` | before v1 | see [`knobs.md`](knobs.md) | |
| `nav.restart` | before v1 | — | `{restarting, reason?, hint?}` |

## Events (v2)

After `nav.subscribe` the daemon writes `{"jsonrpc": "2.0", "method": "nav.event", "params":
{topic, seq, t, data}}` on that connection, between the answers to anything else asked on it.
`seq` counts from 1 per connection without gaps; `t` is the daemon's monotonic seconds. Best
effort and in order: a subscriber more than 256 events behind is dropped and its connection
closed. Polling `robot.map_status` stays correct.

| topic | when | data |
|---|---|---|
| `job` | a job's state changes; for a journey, once its goal is known (a start with no goal is said as an exploration three seconds on) | `{state, kind, goal, reason, self_started, suspended?}` — `kind` `journey`, `explore` or `own` (the duck's own motion); `state` `suspended` while held (v6), `suspended` then `{by: [{holder, why}], for_s}` |
| `job.progress` | once a second while a job runs | `{legs, refusals, target_distance_m, route_m}` |
| `pose` | the map's pose becomes trusted or untrusted | `{tracking, untrusted, pose}` |
| `fall` | the body sits or falls while a job runs | `{pose}` |
| `question` | the explorer asks what a place is | `{pose}` |
| `lease` | the lease was taken or ended (v3) | `{state, holder, why}` |
| `queue` | a queue started, a step ended, the queue ended (v4) | `{state, …}` (below) |

## The lease (v3)

Without a lease anyone may drive, as before. A connection that claims holds the duck's motion:
`robot.go_to`, `robot.map_explore`, `robot.map_step` and `robot.move` from any other connection
answer −32010 naming the holder. Reads always pass. **A stop always passes** — `robot.go_to` or
`robot.map_explore` with `{"stop": true}` — and ends a lease held by someone else. A lease ends at
`nav.release`, at its ttl, and when the holder's connection closes; the `lease` topic says
`{state, holder, why}` (an end by the ttl is said at the next call that finds it).

## The queue (v4)

`nav.jobs` runs its steps in order on the board. A step is a tool and its args as `nav.call`
takes them; a step that starts a job (`robot.go_to`, `robot.map_explore`) ends when the job does
— `done` is a success, `failed` or `stopped` a failure with the job's reason — and any other step
ends with its answer. Each step's end is said on the `queue` topic (`{state: "step", index, tool,
ok, reason}`), and the queue's (`{state: "done" | "failed" | "stopped", steps}`). On the first
failure the queue stops unless `on_failure` is `continue`. A stop — `nav.jobs {"stop": true}` or
the user's `robot.go_to {"stop": true}` — ends the step under way and the queue. One queue at a
time. It moves the duck, so a lease held by another connection refuses it, and its steps run
with the lease of the connection that asked.

## Acting (v5)

`nav.act {skill, at?}` carries out one of `robotd`'s skills as a queue of its own: a walk to `at`
first when it is given, then `robot.do`, watched to its end on the state stream's policy label —
it begins when the label leaves `walk`/`stand` and ends when it comes back. The skill step
answers `{skill, ran_s, label, body}` (`body` the gait ledger's state: `free` or `carrying`), or
fails with the reason: robotd refused it, it never began, it did not end in its time (its table
length and 6 s, or 12 s and 6 s when the table gives none), or the body fell or was held — except `sit_toggle` sitting down, whose end is the body
seated with its label held 2.5 s. A queue's walk refused because the pose is not trusted yet (just
after a sit, a rise) waits up to a minute for the map to vouch for it, then tries once more. The
skills are read from `robot.skills` at run time; an unknown one is refused naming the ones the
duck has. The catalogue carries the same as two tools for an agent that only knows `nav.call`:
`robot.skills` (nothing moves) and `robot.act {skill, at?}` (starts the queue, answers at once);
`robot.act` may also be a step of `nav.jobs`. Acting moves the duck: it respects the lease, and
a stop ends it.

## Giving way (v6)

Navigation is the duck's lowest layer: whoever else takes the body has it, and the job goes on
afterwards from wherever the duck then stands, without losing its pose. A running journey or
exploration is **suspended** — the leg in flight ends with one zero twist, nothing of the job
walks, the map's head sweep stands aside — and **resumed** when the last holder lets go: the
route is planned again from the duck's pose, the time budget is stretched by the time held, and
a body left sitting is stood up (`sit_toggle`) before the job's next leg. The duck finding itself
on its own — the homecoming's search at boot, the relocalisation before a job (state `searching` or
`relocalizing`) — is suspended the same way: it waits between its steps, then looks again from
where the duck stands, its time stretched by the time held; a duck the other client moved
meanwhile is searched for like a carried one. A suspended job is never
abandoned on its own; a stop ends it as any other. The mapper keeps tracking all along, whoever
drives: a sit asked through quack-navd keeps the pose (no carry is suspected).

Three ways in:

- **Explicit**: `nav.suspend {holder, why?}` … `nav.resume {holder}`, by a higher daemon (one that
  recognises a person and plays with them, say). Several holders may hold at once; the job
  resumes when none is left. A lease does not refuse it: giving way is always allowed.
  While suspended, `robot.move` through quack-navd is obeyed — a hand moving the duck — and
  stops nothing: what was suspended goes on afterwards.
- **A skill here**: `nav.act` with no walk (`at` absent or `"here"`) while a job runs suspends it
  under the holder `nav.act`, runs the skill, resumes it, and answers the skill's own answer with
  `job_resumed`.
- **Implicit**: another client on `robotd` — a pad, an app, a skill asked of robotd directly — is
  seen on robotd's state stream (10 Hz) and the job yields on its own. Holder `legs`: a fresh,
  non-zero twist that is not quack-navd's (by `move.source` where robotd names its sender, API
  v60 on; else by the twists quack-navd sent in the last 1.5 s, so an anonymous pad counts too).
  Holder `skill`: a policy label that is neither `walk`, `stand` nor a state of the body's own
  (`held`, `homing`, `rest`, a fall), and not a skill quack-navd asked for. Each lets go after
  `QK_YIELD_QUIET_S` (3 s) with nothing foreign seen; `QK_YIELD=off` turns this off. A pad
  connected and idle keeps sending zero twists when the duck's own autonomous mode is off; that
  cuts the walk without driving it, so it does not suspend the job: `robot.map_status`'s hint says
  so instead.
- **The head**: robotd publishes the head with no sender, and its own look-around moves it while
  nobody steers, so the stream alone cannot say whose it is. quack-navd asks for the head only
  for a look at the floor ahead before a step onto floor the map does not vouch for; it then
  reads the head robotd publishes. If another client's next command undid the look, the job is
  suspended under the holder `head` before that step: the head is not fought for, and nothing is
  handed back. It asks again every 3 s (one command, undone at once while the other steers) and
  goes on once the look takes. Steps on floor the map knows need no look and are not held. A
  head another client posed once and then left is taken back by the next look, as robotd's own
  look-around takes it after 2 s of nobody steering. With `QK_YIELD=off` the head is not read.

## A client in Rust

`quack-nav-client` (in this workspace) is a blocking client on these types: `Client::connect`,
`hello` (a daemon from before `nav.hello` answers as a v0, its tools still work), `catalog`,
`call(tool, args)`, and `subscribe(socket, topics)` — the events on a connection of their own, as
an iterator. `cargo run -p quack-nav-client --example watch -- <socket> [topic…]` prints them.

## Error codes

| code | meaning |
|---|---|
| −32700 | the line was not JSON |
| −32601 | no such method, or no such tool |
| −32600 | a second `nav.subscribe` on the same connection |
| −32602 | a param this method does not take, named |
| −32010 | another connection holds the lease on the duck's motion; the message names it |
| −32000 | the tool answered with an error: its message says why |

## History

- **v6** (2026-12-06) — giving way: `nav.suspend`, `nav.resume`, the job state `suspended`;
  `nav.act` here during a job; the job yields to other clients on its own.
- **v5** (2026-11-02) — acting: `nav.act`; the tools `robot.skills` and `robot.act`.
- **v4** (2026-11-02) — a queue of jobs: `nav.jobs`, the `queue` topic.
- **v3** (2026-11-02) — one owner at a time: `nav.claim`, `nav.release`, the code −32010, the
  `lease` topic.
- **v2** (2026-11-02) — events: `nav.subscribe`, `nav.event`, the topics `job`, `job.progress`,
  `pose`, `fall`, `question`.
- **v1** (2026-11-02) — `nav.hello`. The version on the wire, the methods and events a build
  serves. `nav.catalog`, `nav.call`, `nav.knobs` and `nav.restart` as they were.
