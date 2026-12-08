# Il contratto di controllo

Il filo su cui viaggiano questi tool — `nav.hello`, la versione, i codici d'errore — è
[`protocol.it.md`](protocol.it.md); il servizio intorno a loro è [`design/service.it.md`](design/service.it.md).

Che cosa offre quack-navd a un programma che lo gestisce — una vista della
mappa, un piano di controllo, uno script. Scritto il 2026-10-01 per
[quack-control](https://github.com/andreagenovese/quack-control) (la
pagina web locale, un repository a sé, pubblico dal 2026-10-02; la
decisione è in [study/map-app.it.md](study/map-app.it.md),
"Decisione 2026-10-01"), e per qualsiasi altro client: tutto qui sono i
socket del demone, niente è di quack-control. Copia inglese:
[control-contract.md](control-contract.md).

## I due socket

| socket | percorso di default (chiave di config) | che cosa serve |
|---|---|---|
| nav | `/run/quack-nav/nav.sock` (`socket`) | gli strumenti (`nav.catalog`, `nav.call`), le manopole (`nav.knobs`), `nav.restart` |
| mappa | `/run/quack-nav/map.sock` (`[maploc] socket`) | la mappa dal vivo (`robot.map`: `map.frame`, `map.pose`) e la libreria delle mappe, nel dialetto `robot.map*` di robotd |

Sono entrambi socket unix, modo 0660, gruppo `robot`
(`quack-nav/src/sockets.rs`): un client gira come un utente in `robot` —
che è anche il diritto di guidare l'anatra, quindi un client che serve la
rete porta con sé quel diritto. Con `[maploc] enabled = false` la mappa
arriva invece dal socket di robotd (`NavdConfig::map_socket`).

Il protocollo è JSON-RPC 2.0, un oggetto JSON per riga (NDJSON) in
entrambe le direzioni, un thread per chiamante. Una richiesta con un `id`
riceve esattamente una riga di risposta. Errori: `-32700` non è JSON,
`-32601` metodo o strumento inesistente, `-32000` uno strumento ha
rifiutato — il suo `message` è il motivo, scritto per essere mostrato a una
persona.

## nav.catalog e nav.call

```json
{"jsonrpc":"2.0","id":1,"method":"nav.catalog","params":{}}
{"jsonrpc":"2.0","id":2,"method":"nav.call","params":{"name":"robot.go_to","args":{"x":1.2,"y":-0.4}}}
```

`nav.catalog` risponde con una lista di `{name, description, parameters}`,
i parametri in JSON Schema — la stessa lista che riceve un agente, quindi
un client può costruirci un modulo per strumento. `nav.call` ne esegue uno,
e il suo `result` è il JSON dello strumento. Le chiamate prendono un solo
lock: girano una alla volta, e una chiamata aspetta quella prima. Quasi
tutte rispondono in millisecondi; `robot.map_explore` `{"complete": true}`
aspetta fino a due minuti che una sessione in corso salvi.
`robot.map_explore` e `robot.go_to` avviano un lavoro in background e
rispondono subito.

Che cosa usa una vista della mappa:

| chiamata | che cosa dà o fa |
|---|---|
| `robot.map_status` | `pose` (x, y, yaw), `pose_uncertainty` (`xy_m`, `xy_minor_m`, `along_deg`, `yaw_deg`, una sigma; null quando è persa), `tracking`, `seated`, `mode`; `resting` (vero durante una lunga sosta senza far niente: nessun lavoro da un minuto e il corpo fermo — la posa la porta l'odometria e ogni due minuti una finestra è giudicata contro la mappa, la testa che spazza una volta per lei, senza correggere niente; un lavoro, un movimento o una spinta la chiudono subito) e `untrusted` (vero quando la papera può essere stata spostata durante la sosta — una guardia contraddetta dalla mappa, una spinta oltre un urtino, una seduta, una caduta, o una presa in mano che il rilevatore di robotd segnala, creduta se dura 1 s (i falsi impulsi della camminata duravano 0,84 s sul gemello): `tracking` è falso, e la posa viene cercata subito senza che un lavoro lo chieda — le gambe ferme, la testa che scorre, le finestre da dove la papera sta (`MAPLOC_UNTRUSTED_WALK_SEARCH`, 0 aspetta un lavoro come prima del 2026-12-04) — e il prossimo `go_to` o `map_explore` cammina e guarda finché ritrova prima la posa) e `off_map` (vero quando la papera, persa sulla sua mappa, per sei soste di fila non ha visto niente che la mappa contenga da nessuna parte, oppure ha visto rifiutare tre posti perché lì i raggi della scansione attraverserebbero i muri della mappa, il primo da almeno 150 s, senza accettarne nessuno: è in un'altra stanza, o in una parte mai mappata; la ricerca della posa finisce lì e il lavoro che la chiedeva fallisce con "the duck stands in a place that is not on its map … carry it back into the mapped house", `robot.where_am_i` risponde `known: false` con le stesse parole e il suggerimento le ripete; di nuovo falso quando una posa è trovata o la papera viene portata oltre) e `rest_watch` (l'ultimo di quei giudizi, null prima del primo: `verdict` `agrees`, `unjudged`, `drifted` — la sosta finisce perché le finestre correggano la posa — o `contradicts` — due di fila rendono la posa non fidata; `ago_s`, `residual_m`, `observed` su `beams`, `offset_m` e `offset_deg`, di quanto la mappa avrebbe spostato la posa); `house` (`map`, `percent_mapped`, `sessions`, `done`); `explore` — il lavoro: `state` (`idle`, `relocalizing` — un lavoro chiesto su una posa non fidata, la papera che cammina e guarda finché non trova dov'è, `goal` impostato, il motivo "the duck may have been moved: finding where it is first" —, `searching` — la ricerca guarda-e-cammina del ritorno a casa all'avvio, nessuno l'ha chiesta —, `running`, `done`, `stopped`, `failed`), `reason` (mentre la papera si muove da sola e il lavoro non ha ancora un motivo, perché si muove), `self_started` (vero mentre la papera si muove da sola: la ricerca o l'esplorazione del ritorno a casa, la rilocalizzazione prima di un lavoro — permesso, detto, e fermato da `robot.go_to` `stop`), `stopped_by_user` (lo stop dell'utente tiene: niente rimette in moto la papera da sola finché non si chiede un lavoro; `reason` "stopped by the user; not searching again until asked"), `route` e `route_raw` (`[[x, y], …]`), `aim`, `goal` (`[x, y]`), `local` (`[[x, y, r], …]`: r ≥ 0,10 m un dislivello nei registri, meno un ostacolo), `progress`, `question_pending`; `gait` — ciò che riporta `robot.gait` (sotto) |
| `robot.list_places` | di ogni luogo `name`, `radius_m`, `state` (`usable`, `pending` — la papera non si è ancora ritrovata sulla mappa del luogo, `other_map` — è viva un'altra mappa salvata, `stale` — la sua mappa non c'è più; vedi [README-places](../quack-nav/README-places.it.md#a-quale-mappa-appartiene-un-luogo)), `stale` (il vecchio flag: `other_map` o `stale`), `map` (la mappa salvata a cui appartiene, o null), `distance_m` (solo luoghi usabili), e `at` — `{x, y}`, l'ancora a cui va `go_to`; `live_map`, il nome salvato della mappa viva (null se ignota o mai salvata) |
| `robot.go_to` | `{"x", "y"}` un punto, `{"place"}` un nome, `{"stop": true}` ferma qualunque lavoro sia in corso (anche una rilocalizzazione) e qualunque cosa la papera faccia da sola (la ricerca all'avvio, l'esplorazione avviata dal ritorno a casa) — subito, prima che finisca il passo in corso — e tiene: niente rimette in moto la papera da sola finché non si chiede un lavoro. Lo STOP di quack-control lo manda. Un `go_to` mentre la papera si muove da sola è rifiutato, nominando cosa si muove e lo stop. Su una posa non fidata, o persa (dopo una caduta, per esempio; `QK_GO_TO_LOST=0` la rifiuta, come prima), la risposta porta `relocalizing: true` e il motivo: il viaggio parte quando la posa è confermata, oppure il lavoro fallisce (`explore.reason`) senza aver camminato verso la meta |
| `robot.map_explore` | `{}` avvia una sessione, `{"stop": true}` la ferma, `{"complete": true}` chiude la mappa così com'è; `fresh` sostituisce la mappa e chiede `confirmed`. Su una casa dichiarata completa risponde `started: false`, `done: true` (una mappa nuova solo con `fresh`); una sessione sotto un altro `save_as` su una mappa congelata a run time prima la scongela |
| `robot.map_load`, `robot.map_adopt` | `{"name"}` (adopt: e `x`, `y`, `yaw`): la mappa salvata diventa quella viva. Una casa dichiarata completa (`house.done`) viene congelata appena caricata o adottata, come `localize` congela ogni mappa — qualunque cosa dica `[homecoming] resume_explore`: la posa si cerca ancora come quando si mappa, e niente si disegna; la risposta porta allora `frozen` (true, o false se il congelamento è stato rifiutato) |
| `robot.remember_place` | `{"name"}` dove sta l'anatra; `{"name", "x", "y"}` un punto di pavimento mappato |
| `robot.forget_place` | `{"name"}` |
| `robot.move` | `{"vx", "vy", "vyaw", "duration_s"}` (≤ 3 s): una mossa a tempo, nessuna guardia della mappa, la guardia del dirupo del sensore di profondità sempre accesa (mosse in avanti). Finisce dove dice: uno zero esplicito dopo il suo tempo (altrimenti robotd terrebbe l'ultimo comando fino al suo deadman, mezzo secondo oltre — circa 5 cm di cammino o un terzo di angolo retto); `"hold": true` tiene invece l'ultimo comando, per una mossa a cui un'altra segue subito. Risponde `{"done": true, "walked_s", "cliff_guard", "held"}`, oppure `{"done": false, "stopped": "a drop ahead (depth sensor): its edge … m away, …", "walked_s", "cliff_guard"}` quando un buco entro 0,40 m nella sua corsia l'ha fermata (inviato uno zero esplicito). Mentre la papera si muove da sola la mossa ferma quel movimento e obbedisce, e la risposta porta `stopped_own` (cos'era); mentre corre un lavoro chiesto dall'utente è rifiutata — a meno che il lavoro sia sospeso (`nav.suspend`): allora viene eseguita, una mano che sposta la papera, e il lavoro riprende da lì (v6). `cliff_guard`: `on`, `not covered: backing up …`, `not covered: a sidestep …`, `not judged: a turn in place …`, `off: …` |
| `robot.skills` | `{}`: le skill della papera come `robotd` le ha ora — `{skills: [{name, duration_s}]}`, quelle della tabella e le built-in. Niente si muove (v5) |
| `robot.act` | `{skill, at?}`: una di loro, fatta come un lavoro — prima una camminata fino a `at` (il nome di un posto o `{x, y}`) quando c'è, poi `robot.do`, sorvegliato fino alla fine; parte in background e risponde `{queued, started}`, la fine sull'argomento `queue` degli eventi e in `nav.jobs {}`. Senza camminata (`at` assente o `"here"`) mentre è in corso un viaggio o un'esplorazione, o la papera cerca sé stessa: il lavoro viene sospeso per la skill e ripreso dopo, e la risposta è quella della skill (`{skill, ran_s, label, body, job_resumed}`). Vedi [protocol.it.md](protocol.it.md) (v5, v6) |
| `robot.gait` | `{}` riporta il registro d'andatura — ciò che la papera ha imparato del proprio cammino, tenuto fra un avvio e l'altro (`/var/lib/quack-nav/gait-ledger.json`, `ledger_path`): `on`, `walk` (`<linea daemon>/<profilo>`, e `/carrying` dopo mentre il corpo porta qualcosa), `state` (`free` o `carrying`: il becco comandato chiuso e tenuto aperto oltre il suo target di 12° per un secondo è qualcosa nel becco, sotto i 6° è vuoto — letto dal flusso di stato di robotd, mai indovinato), `mouth_gap_rad` (quel divario, l'ultimo visto; null dove il daemon non riporta la giuntura), `walks` (le chiavi note), `fast` (vero su un cammino che porta: i suoi numeri contano con metà dei campioni e partono da quelli del cammino libero), `legs` (campioni presi), `numbers` — per ognuno di `m_per_s`, `yaw_trim`, `yaw_rate_per_unit`, `coast_rad`, `turn_rate_rad_s`, `settle_s`, `ypu_pulse_left`, `ypu_pulse_right`: `prior` (il numero nel codice; su un cammino che porta, quello del cammino libero com'è), `learned` (posato sopra, null sotto `min_samples`: 5, la correzione 10, un lato 16), `samples` (tenuti, gli ultimi 32 al più — la correzione 128, `keep`), `seen` (da sempre), `unit`; `trim_run` (`min_steps` 3, `max_steps` 8, `pending_steps`: un campione della correzione è una fila di passi dritti consecutivi, non un passo solo). `{"reset": true}` dimentica i campioni di questo cammino (valgono i prior finché nuove gambe non insegnano di nuovo) e risponde `forgot: true`. `{"on": false}` con `QK_GAIT_LEDGER=0`. Niente si muove |
| `robot.map_step` | `{"vx", "vy", "vyaw", "walk_s", "stop_s"}`: un passo con le guardie, poi una sosta — il cammino finisce con uno zero esplicito quando segue una sosta (`stop_s` > 0), così la sosta comincia dove il cammino ha detto e non mezzo secondo di deadman di robotd oltre; un passo senza sosta lascia il passo in corsa per il prossimo. La risposta: `walked_s`, `stood_s`, `new_windows`, `tracking`, `pose`, `clearance`, `cliff`, `steered`, `shortened`, `hint`, e `checks` — `"map and sensor"`, oppure `"position uncertain: checks from the sensor only"` quando la posa era persa o `untrusted`: muri, passaggi e sterzate della mappa sono rimasti fuori (giudicati alla posa creduta lo sarebbero nel posto sbagliato), `clearance` è null, e valgono solo i controlli del sensore di profondità. Come `robot.move`: `stopped_own` quando ha fermato il movimento autonomo della papera, rifiutato mentre corre un lavoro chiesto dall'utente |

Tutte le coordinate sono della mappa dal vivo, in metri.

## La mappa dal vivo: robot.map sul socket della mappa

```json
{"jsonrpc":"2.0","id":1,"method":"robot.map","params":{}}
```

La risposta `{"accepted", "enabled", "mode"}`, poi notifiche sulla stessa
connessione finché il chiamante non se ne va:

- `map.frame`, una al secondo: `seq`, la posa (`x`, `y`, `yaw`,
  `tracking`, `still`, `seated`, `frozen`, `pose_sigma`, `resting` e
  `untrusted` — assenti quando sono falsi — e `rest_watch`, come in `robot.map_status`), la griglia
  (`x_min`, `y_min`, `cell_m`, `rows`, `cols`, e `cells`: base64, un byte
  per cella, 0 ignota, 1 libera, 2 muro, per righe, riga 0 a `y_min`),
  `band` (assente finché la papera non si è guardata intorno da ferma: lo
  strato 2.5D sulle stesse celle, un byte per cella, 0 non visto, 1 libero
  all'altezza della papera, 2–11 qualcosa d'ingombro dalla fetta `byte − 2`
  in su — fette di 2,5 cm da 0,05 m a 0,30 m — e 12–21 lo stesso con un
  raggio visto passarci sotto, il piano di un tavolino o il bordo di un
  letto; la navigazione legge 2–21 come muro, `QK_BAND=0` no), e
  `n_submaps`, `n_loops`, `windows`. Un salto di decine di submap è
  un'altra mappa (caricata, adottata, cancellata): una scia disegnata sulla
  vecchia non vuol dire niente sulla nuova.
- `map.pose`, ogni 50 ms tra un frame e l'altro: `seq` (il frame a cui
  appartiene), `x`, `y`, `yaw`, `tracking`, `seated`, `pose_sigma`.

`scripts/twin/viewer/maploc_overlay.py` le legge entrambe.

## Le manopole: nav.knobs e knobs.env

Quasi tutta la taratura sono variabili d'ambiente
([knobs.it.md](knobs.it.md)), lette dall'ambiente del processo, che niente
da fuori può cambiare. Quindi:

- l'unit legge `/var/lib/quack-nav/knobs.env` a ogni avvio
  (`EnvironmentFile=-`, facoltativo) — la chiave di config `knobs_env`
  nomina lo stesso file per il demone;
- `nav.knobs` lo legge e lo scrive, come utente del demone (la directory di
  stato è di `quacknav`, non del client):

```json
{"jsonrpc":"2.0","id":1,"method":"nav.knobs","params":{}}
{"jsonrpc":"2.0","id":2,"method":"nav.knobs","params":{"set":{"QK_CLIFF_MARGIN_M":"0.3","QK_TRAIL":null}}}
{"jsonrpc":"2.0","id":3,"method":"nav.knobs","params":{"reset_all":true}}
```

La risposta è `{"env_file", "restart_needed", "knobs": […]}`, ogni manopola
come la tiene `quack-nav/src/knobs.json` — `name`, `group` (`QK`,
`MAPLOC`), `type` (`number`; `switch` `0`/`1`; `choice` con `options`;
`flag`, `1` accesa e assente spenta; `text`), `default` (null quando il
codice non ne ha), `read_as`, `where`, `doc` —
più `saved` (il valore del file, o null: il default) e `running` (quello di
questo processo). `restart_needed` dice che i due differiscono da qualche
parte. `null` in `set` toglie un valore. Un valore che non rispetta il tipo
della sua manopola è rifiutato e non si scrive niente; le righe del file
che non sono manopole (un `RUST_LOG`, un commento) restano. La lista è
generata dal codice da `scripts/knobs.py` — solo le manopole lette dai
sorgenti di quack-navd, non quelle dei banchi né l'oracolo del gemello
(`QK_ORACLE_*`, che sostituiscono la mappa o la posa con la verità del
simulatore) — e il CI controlla che sia aggiornata. Un `default` che nel
codice è una costante è dato col suo valore; uno che dipende dal modo si
legge `0.12 (guarded: 0.20)`.

## nav.restart

```json
{"jsonrpc":"2.0","id":1,"method":"nav.restart","params":{}}
```

Sotto systemd: `{"restarting": true}`, poi il demone se ne va come con
SIGTERM — il lavoro in corso fermato, la sessione di mappatura salvata, i
socket rimossi — e il `Restart=always` dell'unit lo riavvia circa 5 s dopo,
rileggendo il file. La homecoming gira come all'avvio: l'anatra si alza,
trova la mappa e se stessa sopra. I client perdono entrambi i socket per
quei secondi e si riconnettono. Altrove (il gemello, una shell) risponde
`{"restarting": false, "reason": …}` e resta: sul gemello lo fa
`scripts/twin/twin.sh restart-navd`, che legge `$STATE/knobs.env` allo
stesso modo.

`nav.knobs` e `nav.restart` sono metodi, non strumenti: non sono in
`nav.catalog`, quindi un agente che innesta il catalogo nei suoi strumenti
(quacksat) non li vede mai.

## Stabilità

Additivo dentro una linea di release: campi e metodi si aggiungono, non si
rinominano né si tolgono, senza una riga nel [CHANGELOG](../CHANGELOG.it.md).
Un client dovrebbe ignorare i campi che non conosce e trattare un `at`
mancante o un metodo mancante (`-32601`) come un quack-navd più vecchio.
