# Il protocollo

Il filo di quack-navd: NDJSON, JSON-RPC 2.0, sul suo socket Unix (`socket` nella configurazione,
`/run/quack-nav/nav.sock` sulla papera). I tipi sono quelli del crate `quack-nav-proto`; il design
è [`design/service.it.md`](design/service.it.md); i tool dietro `nav.call` sono
[`control-contract.it.md`](control-contract.it.md).

Un client manda per primo `nav.hello` e registra cosa riceve. Una differenza di versione si
registra e si serve, mai si rifiuta: un client più vecchio non chiama ciò che non conosce; un
metodo che questo daemon non ha risponde `METHOD_NOT_FOUND` (−32601), un campo sconosciuto
`INVALID_PARAMS` (−32602) che lo nomina.

## Metodi

| metodo | da | parametri | risultato |
|---|---|---|---|
| `nav.hello` | v1 | `{client?, api_version?}` — chi chiede e la versione contro cui è compilato, per il log del daemon | `{api_version, daemon_version, revision, methods, events}` |
| `nav.subscribe` | v2 | `{topics?}` — tutti se assente | `{topics}` concessi; un argomento sconosciuto rifiutato per nome. Da lì la connessione porta le notifiche `nav.event`; una volta per connessione |
| `nav.claim` | v3 | `{holder, ttl_s?, token?}` — un nome per le persone, 60 s di base e 300 al più, il token quando si rinnova da un'altra connessione | `{token, holder, ttl_s}`; −32010 quando un'altra connessione lo tiene |
| `nav.release` | v3 | `{token?}` — la connessione di chi lo tiene può ometterlo | `{released, holder?}` |
| `nav.jobs` | v4 | `{steps: [{tool, args}…], on_failure?}` per partire (1–32 passi, `stop` di base o `continue`); `{}` per lo stato; `{stop: true}` per finirla | `{queued, on_failure}`; `{running, steps, done}`; `{stopping}` |
| `nav.act` | v5 | `{skill, at?}` — una skill che `robot.skills` nomina; `at` `"here"` (predefinito), il nome di un posto o `{x, y}` | `{queued, started}`; la fine su `queue` |
| `nav.suspend` | v6 | `{holder, why?}` — un nome per chi prende il corpo, e un motivo per il log | `{suspended, new_holder, holders}`; rifiutato quando nessun viaggio o esplorazione è in corso e la papera non sta cercando sé stessa |
| `nav.resume` | v6 | `{holder}` | `{released, suspended, holders}` — `suspended` resta vero finché un altro lo tiene |
| `nav.catalog` | prima di v1 | — | i tool, ciascuno `{name, description, parameters}` |
| `nav.call` | prima di v1 | `{name, args}` | la risposta del tool; un errore del tool è −32000 col suo messaggio |
| `nav.knobs` | prima di v1 | vedi [`knobs.it.md`](knobs.it.md) | |
| `nav.restart` | prima di v1 | — | `{restarting, reason?, hint?}` |

## Eventi (v2)

Dopo `nav.subscribe` il daemon scrive `{"jsonrpc": "2.0", "method": "nav.event", "params":
{topic, seq, t, data}}` su quella connessione, tra le risposte a qualunque altra cosa vi si
chieda. `seq` conta da 1 per connessione senza buchi; `t` sono i secondi monotoni del daemon. Al
meglio e in ordine: un iscritto indietro di più di 256 eventi viene tolto e la sua connessione
chiusa. Interrogare `robot.map_status` resta corretto.

| argomento | quando | dati |
|---|---|---|
| `job` | lo stato di un lavoro cambia; per un viaggio, appena la sua meta è nota (una partenza senza meta è detta esplorazione tre secondi dopo) | `{state, kind, goal, reason, self_started, suspended?}` — `kind` `journey`, `explore` o `own` (il moto proprio della papera); `state` `suspended` mentre è trattenuto (v6), `suspended` allora `{by: [{holder, why}], for_s}` |
| `job.progress` | una volta al secondo mentre un lavoro gira | `{legs, refusals, target_distance_m, route_m}` |
| `pose` | la posa della mappa diventa fidata o non fidata | `{tracking, untrusted, pose}` |
| `fall` | il corpo si siede o cade mentre un lavoro gira | `{pose}` |
| `question` | l'esploratore chiede cos'è un posto | `{pose}` |
| `lease` | il prestito è stato preso o è finito (v3) | `{state, holder, why}` |
| `queue` | una coda è partita, un passo è finito, la coda è finita (v4) | `{state, …}` (sotto) |

## Il prestito (v3)

Senza prestito chiunque può guidare, come prima. Una connessione che lo chiede tiene il moto della
papera: `robot.go_to`, `robot.map_explore`, `robot.map_step` e `robot.move` da qualunque altra
connessione rispondono −32010 nominando chi lo tiene. Le letture passano sempre. **Uno stop passa
sempre** — `robot.go_to` o `robot.map_explore` con `{"stop": true}` — e chiude un prestito tenuto
da altri. Un prestito finisce con `nav.release`, allo scadere del ttl, e quando la connessione di
chi lo tiene si chiude; l'argomento `lease` dice `{state, holder, why}` (una fine per ttl si dice
alla prima chiamata che la trova).

## La coda (v4)

`nav.jobs` esegue i suoi passi in ordine sulla scheda. Un passo è un tool coi suoi argomenti come
li prende `nav.call`; un passo che avvia un lavoro (`robot.go_to`, `robot.map_explore`) finisce
quando finisce il lavoro — `done` è un successo, `failed` o `stopped` un fallimento col motivo del
lavoro — e ogni altro passo finisce con la sua risposta. La fine di ogni passo si dice
sull'argomento `queue` (`{state: "step", index, tool, ok, reason}`), e quella della coda (`{state:
"done" | "failed" | "stopped", steps}`). Al primo fallimento la coda si ferma salvo che
`on_failure` sia `continue`. Uno stop — `nav.jobs {"stop": true}` o il `robot.go_to {"stop": true}`
dell'utente — chiude il passo in corso e la coda. Una coda alla volta. Muove la papera, quindi un
prestito tenuto da un'altra connessione la rifiuta, e i suoi passi girano col prestito della
connessione che l'ha chiesta.

## Fare (v5)

`nav.act {skill, at?}` esegue una delle skill di `robotd` come una coda sua: prima una camminata
fino a `at` quando c'è, poi `robot.do`, sorvegliato fino alla fine sull'etichetta della policy del
flusso di stato — comincia quando l'etichetta lascia `walk`/`stand` e finisce quando ci torna. Il
passo della skill risponde `{skill, ran_s, label, body}` (`body` lo stato del registro della
camminata: `free` o `carrying`), oppure fallisce col motivo: robotd l'ha rifiutata, non è mai
cominciata, non è finita nel suo tempo (la durata della tabella più 6 s, o 12 s più 6 s quando la
tabella non ne dà), o il corpo è caduto o è stato tenuto — tranne `sit_toggle` che si siede, la cui fine è il corpo
seduto con l'etichetta ferma per 2,5 s. Una camminata della coda rifiutata perché la posa non è
ancora fidata (subito dopo una seduta, un'alzata) aspetta fino a un minuto che la mappa la
convalidi, poi riprova una volta. Le skill si leggono da `robot.skills` a
run time; una sconosciuta è rifiutata nominando quelle che la papera ha. Il catalogo porta lo
stesso come due tool per un agente che conosce solo `nav.call`: `robot.skills` (niente si muove) e
`robot.act {skill, at?}` (avvia la coda, risponde subito); `robot.act` può anche essere un passo
di `nav.jobs`. Fare muove la papera: rispetta il prestito, e uno stop lo chiude.

## Cedere il passo (v6)

La navigazione è lo strato più basso della papera: chiunque altro prenda il corpo lo ha, e il job
riprende dopo da dove la papera si trova, senza perdere la posizione. Un viaggio o
un'esplorazione in corso viene **sospeso** — il tratto in volo finisce con un twist a zero, niente
del job cammina, la spazzata della testa della mappa si fa da parte — e **ripreso** quando l'ultimo
che lo tiene lo lascia: il percorso si ripianifica dalla posizione della papera, il budget di
tempo si allunga del tempo trattenuto, e un corpo rimasto seduto viene rialzato (`sit_toggle`)
prima del tratto successivo del job. La papera che cerca sé stessa per conto suo — la ricerca del
ritorno a casa all'accensione, la rilocalizzazione prima di un job (stato `searching` o
`relocalizing`) — si sospende allo stesso modo: aspetta tra un passo e l'altro, poi guarda di nuovo
da dove la papera si trova, col suo tempo allungato del tempo trattenuto; una papera spostata
dall'altro client nel frattempo viene cercata come una trasportata. Un job sospeso non viene mai abbandonato da solo; uno stop lo
termina come ogni altro. Il mapper continua a tracciare per tutto il tempo, chiunque guidi: una
seduta chiesta tramite quack-navd mantiene la posizione (nessun trasporto viene sospettato).

Tre modi:

- **Esplicito**: `nav.suspend {holder, why?}` … `nav.resume {holder}`, da un daemon più in alto
  (uno che riconosce una persona e ci gioca, per esempio). Più holder possono tenerlo insieme; il
  job riprende quando non ne resta nessuno. Il prestito non lo rifiuta: cedere il passo è sempre
  permesso. Durante la sospensione `robot.move` tramite quack-navd viene eseguito — una mano che
  sposta la papera — e non ferma niente: quello che era sospeso riprende dopo.
- **Una skill qui**: `nav.act` senza camminata (`at` assente o `"here"`) durante un job lo
  sospende con l'holder `nav.act`, esegue la skill, lo riprende, e risponde con la risposta della
  skill più `job_resumed`.
- **Implicito**: un altro client su `robotd` — un pad, un'app, una skill chiesta direttamente a
  robotd — si vede nello stream di stato di robotd (10 Hz) e il job cede da solo. Holder `legs`:
  un twist recente, non nullo, che non è di quack-navd (da `move.source` dove robotd nomina il
  mittente, API v60 in poi; altrimenti dai twist che quack-navd ha mandato nell'ultimo secondo e
  mezzo, così conta anche un pad anonimo). Holder `skill`: un'etichetta di policy che non è
  `walk`, `stand` né uno stato del corpo (`held`, `homing`, `rest`, una caduta), e non una skill
  chiesta da quack-navd. Ognuno lascia dopo `QK_YIELD_QUIET_S` (3 s) senza nulla di estraneo;
  `QK_YIELD=off` lo spegne. Un pad collegato e fermo continua a mandare twist a zero quando la
  modalità autonoma della papera è spenta; questo taglia la camminata senza guidarla, quindi non
  sospende il job: lo dice invece il suggerimento di `robot.map_status`.
- **La testa**: robotd pubblica la testa senza mittente, e il suo sguardo intorno la muove quando
  nessuno la guida, quindi lo stream da solo non dice di chi è. quack-navd chiede la testa solo
  per uno sguardo al pavimento davanti, prima di un passo su un pavimento di cui la mappa non è
  sicura; poi legge la testa che robotd pubblica. Se il comando successivo di un altro client ha
  annullato lo sguardo, il job si sospende sotto l'holder `head` prima di quel passo: la testa non
  si contende e non si riporta al centro. Richiede ogni 3 s (un comando, annullato subito finché
  l'altro guida) e prosegue quando lo sguardo riesce. I passi sul pavimento che la mappa conosce
  non chiedono lo sguardo e non si fermano. Una testa che un altro client ha posato una volta e
  poi lasciato viene ripresa dallo sguardo successivo, come la riprende lo sguardo intorno di
  robotd dopo 2 s in cui nessuno la guida. Con `QK_YIELD=off` la testa non si legge.

## Un client in Rust

`quack-nav-client` (in questo workspace) è un client bloccante su questi tipi: `Client::connect`,
`hello` (un daemon di prima di `nav.hello` risponde come una v0, i suoi tool funzionano ancora),
`catalog`, `call(tool, args)`, `claim`/`release` (v3), `jobs`/`jobs_state`/`jobs_stop` (v4), `act` (v5), e `subscribe(socket, topics)` — gli eventi su una connessione loro,
come un iteratore. `cargo run -p quack-nav-client --example watch -- <socket> [argomento…]` li
stampa.

## Codici d'errore

| codice | significato |
|---|---|
| −32700 | la riga non era JSON |
| −32601 | nessun metodo, o nessun tool, con quel nome |
| −32600 | un secondo `nav.subscribe` sulla stessa connessione |
| −32602 | un parametro che questo metodo non prende, nominato |
| −32010 | un'altra connessione tiene il prestito sul moto della papera; il messaggio la nomina |
| −32000 | il tool ha risposto con un errore: il suo messaggio dice perché |

## Storia

- **v6** (2026-12-06) — cedere il passo: `nav.suspend`, `nav.resume`, lo stato del job
  `suspended`; `nav.act` qui durante un job; il job cede da solo agli altri client.
- **v5** (2026-11-02) — fare: `nav.act`; i tool `robot.skills` e `robot.act`.
- **v4** (2026-11-02) — una coda di lavori: `nav.jobs`, l'argomento `queue`.
- **v3** (2026-11-02) — un proprietario alla volta: `nav.claim`, `nav.release`, il codice
  −32010, l'argomento `lease`.
- **v2** (2026-11-02) — eventi: `nav.subscribe`, `nav.event`, gli argomenti `job`,
  `job.progress`, `pose`, `fall`, `question`.
- **v1** (2026-11-02) — `nav.hello`. La versione sul filo, i metodi e gli eventi che una build
  serve. `nav.catalog`, `nav.call`, `nav.knobs` e `nav.restart` com'erano.
