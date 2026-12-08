# quack-nav

Navigazione per il [Microduck](https://pollen-robotics.com/microduck/):
dove si trova la papera, e come arriva da un'altra parte.

Un demone (`quack-navd`) e la libreria che ci sta sotto. Ospita da sé il
mapper — `maploc`, in questo workspace, derivato da quello di Pollen (PR
upstream 127) — sopra il robotd **rilasciato** di Pollen, e aggiunge tutto
quello che ci sta sopra: una guardia del dirupo che
giudica i raggi verso il basso del sensore 8×8 contro il pavimento, un
planner su mappa dei costi, un registro dei posti che le persone le
hanno insegnato, un esploratore che mappa una casa da solo, un
homecoming che riconosce la casa all'avvio — e un *gemello di carta*
che fa girare tutto questo contro un modello cinematico della papera,
migliaia di volte all'ora, così una regola si misura prima di crederci.

![Un go_to sul gemello MuJoCo](docs/media/go_to.gif)

*Un `go_to` sul gemello MuJoCo, casa_grande, sulla mappa che la papera ha
esplorato da sola: 5,2 m in linea d'aria dalla camera in fondo alla
cucina, percorsi in 123 s e mostrati 6 volte più veloci. La linea
tratteggiata è il percorso fatto, la linea davanti alla papera la rotta
pianificata, le macchie rosse i dislivelli che ha registrato
(2026-10-01).*

Progetto indipendente, non affiliato a Pollen Robotics. Apache-2.0.
Separato da [quacksat](https://github.com/andreagenovese/quacksat) il
2026-09-22 (ADR 0006), con la storia di ogni misura che l'ha fatto.
quacksat ora è solo il front end vocale: inoltra i comandi a voce
dell'utente agli strumenti di quack-nav e non fa navigazione.

> **Un esperimento — da prendere con le pinze.** Tutto quello che c'è qui
> ha girato solo sul gemello MuJoCo e su quello di carta, mai su una
> papera fisica. Un robot che cammina vicino alle scale può cadere e
> rompersi: se lo provi su hardware vero, tienilo lontano dai dislivelli e
> stagli accanto. I numeri in [docs/results.it.md](docs/results.it.md)
> sono quello che ha misurato il gemello, non una promessa di cosa farà
> una casa vera. Dove sta andando, nella forma della roadmap di Pollen:
> [docs/roadmap.it.md](docs/roadmap.it.md).
>
> Ogni mossa che manda quack-nav — `robot.move` e `robot.map_step`
> compresi — si ferma davanti a un dislivello che il sensore di profondità
> vede (solo le mosse in avanti). **Il teleop di Pollen (il gamepad, la
> console) non passa da quack-nav, e robotd non ha una sua protezione dai
> dislivelli**: guidata così la papera scende da una scala come cammina sul
> pavimento (una richiesta a monte,
> [docs/study/upstream-asks.it.md §8](docs/study/upstream-asks.it.md)).
> Guidarla in giro a mano non le fa perdere la posizione: il camminare
> spiega il movimento; solo un trasporto, una seduta o una caduta le fanno
> cercare dov'è.

Release attuale: **v0.3.0-rc3**, una release candidate validata sui gemelli —
[note di rilascio](docs/release-notes-v0.3.0-rc3.it.md) (precedenti: [0.3.0-rc2](docs/release-notes-v0.3.0-rc2.it.md), [0.3.0-rc1](docs/release-notes-v0.3.0-rc1.it.md), [0.2.0-rc2](docs/release-notes-v0.2.0-rc2.it.md), [0.2.0-rc1](docs/release-notes-v0.2.0-rc1.it.md)), [changelog](CHANGELOG.it.md).

> **Due cose da sapere prima di installare la v0.3.0**
>
> 1. **Dite a quack-nav quale camminata usa la vostra papera.** Le papere
>    di Pollen escono con la policy di camminata **velstand**, ed è il
>    default di quack-nav: `[gait] profile = "velstand"` in
>    `/etc/robot/quack-nav.toml`. Se avete passato robotd ad **alpha**
>    (`alpha_walking` + `alpha_stand`), impostate `profile = "alpha"`. Il
>    profilo porta velocità, rotazione e quanto il corpo impiega a fermarsi
>    dopo uno stop; quello sbagliato fa sbagliare alla papera i propri
>    passi. [La camminata](#la-camminata).
> 2. **Ha un modello neurale di navigazione, facoltativo.** Una piccola
>    rete (un MLP, esportato in ONNX ed eseguito in Rust puro) può scegliere
>    ogni passo di un viaggio al posto delle regole scritte a mano, un
>    modello per camminata (e, per velstand, per linea del daemon); scudi
>    rigidi attorno la tengono lontana dai
>    buchi. Spento di default: impostate
>    `QK_RL_POLICY=/var/lib/quack-nav/pilots` per usarlo. [Il pilota](#il-pilota).

## A cosa serve

Una papera che sa dov'è la si può mandare da qualche parte.
`quack-navd` risponde per questo su un socket unix, nel dialetto di
robotd — NDJSON, JSON-RPC 2.0 — così può guidarla qualunque cosa: un
satellite vocale, un agente, un bridge ROS, uno script.

```sh
# il catalogo che annuncia
printf '{"jsonrpc":"2.0","id":1,"method":"nav.catalog","params":{}}\n' | nc -U /run/quack-nav/nav.sock

# dove sono?
printf '{"jsonrpc":"2.0","id":2,"method":"nav.call","params":{"name":"robot.where_am_i","args":{}}}\n' | nc -U /run/quack-nav/nav.sock

# mappa la casa, poi vai in cucina
… {"name":"robot.map_explore","args":{}}
… {"name":"robot.go_to","args":{"place":"cucina"}}
```

Dodici tool: `robot.where_am_i`, `robot.remember_place`,
`robot.forget_place`, `robot.list_places`, `robot.map_status`,
`robot.map_step`, `robot.map_explore`, `robot.go_to`, `robot.map_save`,
`robot.map_list`, `robot.map_load`, `robot.map_match` — ognuno con i
parametri in JSON Schema, pronti da proiettare sui tool OpenAI o su MCP
da chi li ospita.

## Come si usa

Cosa può chiedere un utente alla papera, con un satellite vocale o con
qualunque cosa parli il socket:

- **"Esplora la casa."** L'esplorazione è progressiva: una sessione per
  carica (un tempo, o la batteria sotto il 25 %), ognuna riprende da dove si
  era fermata la precedente e salva la mappa alla fine. Dopo la carica
  successiva la papera ritrova la mappa, ritrova se stessa su di essa e
  continua (`[homecoming] resume_explore`), finché non resta niente di grande
  — allora la casa è completa. Svegliata dove la mappa non ha niente (una
  stanza mai mappata), lo dice e chiede di essere riportata nella parte
  mappata della casa.
- **"A che punto è la mappa?"** `robot.map_status` → `house.percent_mapped`,
  le sessioni fatte, completa o no.
- **"Esplorazione completata."** L'utente chiude la mappa com'è
  (`map_explore complete`): salvata, dichiarata completa, congelata.
- **Una mappa nuova.** `map_explore fresh` risponde cosa si perderebbe e
  aspetta `confirmed`; la mappa salvata viene sostituita solo quando salva la
  prima sessione della nuova.
- **Andare nei posti.** Su una mappa finita la papera non esplora più, anche
  dopo un riavvio: torna a casa, congela la mappa (appena la carica, con o
  senza `resume_explore`) e naviga — alla cieca dove la mappa conosce il
  pavimento, con la guardia dove non lo conosce.
  `robot.go_to` verso un posto con nome o un punto; `robot.remember_place`
  dà un nome a dove si trova.
- **Quando si muove da sola.** Dopo un'accensione la papera può camminare
  per conto suo — cercando dov'è sulla mappa salvata, esplorando per
  riconoscere la casa, ritrovandosi prima di un lavoro dopo essere stata
  spostata. Permesso, ma detto: `robot.map_status` →
  `explore.self_started` e il motivo (`explore.state` `searching`
  all'avvio), un avviso nel log, un suggerimento. **STOP** —
  `robot.go_to {"stop": true}`, il pulsante di quack-control — la ferma
  subito e tiene: niente la rimette in moto da sola in quell'accensione
  finché non si chiede un lavoro. Un `robot.move` o `robot.map_step` mentre
  si muove da sola ferma quel movimento e obbedisce (`stopped_own` nella
  risposta); dopo uno STOP funzionano subito — su una posa persa o non
  fidata giudicati dal solo sensore di profondità, con la guardia del
  dirupo di `robot.move` accesa.
- **Tavoli, letti, una vasca.** La mappa è una pianta: quello che la
  papera incontra alla propria altezza ma che i raggi passano sotto o sopra
  — il piano di un tavolino a 14–22 cm, il bordo di un letto, quello di una
  vasca — lì risulta pavimento libero. Così il mapper tiene anche uno
  **strato** (band): per ogni cella di 5 cm, dieci fette di 2,5 cm da 5 a
  30 cm, riempite dai ritorni e svuotate, fetta per fetta, dai raggi che le
  attraversano; registrato solo da ferma con la posa fidata, tenuto per
  submap come la mappa e salvato accanto a lei (`<mappa>.band`). La
  navigazione legge come muro quello che lo strato contiene; una scrivania
  a 34 cm non c'è, e la papera ci passa ancora sotto. Un ritorno entro
  10 cm da un muro che la mappa 2D della sua stessa submap ha già è
  lasciato alla mappa: registrato nello strato ingrossava i muri dal lato
  libero e stringeva i passaggi. `QK_BAND=0` lo spegne. Sui primi 30
  minuti dell'appartamento sul gemello, ripassati: il 97 % delle sue celle
  entro 10 cm dai mobili (i muri della mappa: 98 %); il tavolino, il letto
  e la vasca bloccati dove la mappa ne aveva come muro lo 0–4 %. Sul
  gemello contro main (docs/results.it.md): 48/48 viaggi da entrambe le
  parti, nessuna caduta, e l'esplorazione dichiarata finita prima.

Il progetto è l'ADR 0008.

## I crate

L'architettura in breve — gli strati, i due flussi, esempi di integrazione
(shell, Python, Rust, un agente LLM): [docs/architecture/architecture.it.md](docs/architecture/architecture.it.md),
anche in [PDF](docs/architecture/architecture.it.pdf).

- **`quack-duck`** — la lane di robotd (un client JSON-RPC sul suo
  socket unix), i limiti della gait, i comandi del corpo. Un client
  della papera, niente di più; lo usa anche il satellite.
- **`quack-nav`** — il client della mappa, la guardia del dirupo, il
  planner, il registro dei posti, l'esploratore, l'homecoming, i tool,
  il gemello di carta, il runtime del pilota e `quack-navd`.
- **`quack-rl`** — il campo d'addestramento del pilota: case generate, il
  simulatore che esegue il ciclo di viaggio di quack-navd stesso, il
  banco, la taratura dalle tracce di una papera (`scripts/rl` guida
  l'addestramento).

## Cosa è stato misurato

**[`docs/results.it.md`](docs/results.it.md)** ha i numeri della release, i
criteri con cui si giudicano e i limiti noti. In breve, sul gemello MuJoCo con
tre case: nessuna caduta in 11 sessioni di esplorazione e 51 viaggi; il 90 %
dei viaggi arrivati (la build di `main`, stesse mappe: 63 %); ogni posa
confermata entro 20 cm dalla verità; 5 criteri di release su 7, contando a
metà quelli parziali.

Prima di questo, tre settimane sul gemello, scritte mentre accadevano in
[`docs/todo-map.it.md`](docs/todo-map.it.md) e
[`docs/study/baseline-twin.it.md`](docs/study/baseline-twin.it.md). In
breve:

- **Viaggi ciechi su mappa salvata**: sei goal per un appartamento,
  6/6, circa otto minuti, nessuna caduta — corsa dopo corsa dal
  2026-09-16.
- **Il boot**: la papera si sveglia dove l'hanno portata, riconosce la
  casa che ha salvato e conferma la posa. Al banco dei risvegli
  (2026-09-30, 12 partenze sparse in due case, poi le stesse girate di
  180°): 23 su 24 giuste, nessuna sbagliata, nessuna caduta; mediane di
  87–105 s, e 105–123 s girate (174–192 s e 126–135 s prima della mappa
  ombra).
- **Una casa mai usata per mettere a punto nulla** (casa_grande,
  2026-09-30: sette ambienti, un corridoio che gira di 90°, due buche):
  16/16 viaggi, 8/8 risvegli (mediana 84 s), nessuna caduta, muri al 99 %
  sulla verità.
- **La tromba delle scale**: il passaggio accanto a un buco, largo
  0,54 m, camminato con le guardie accese quando la posa sta entro
  10 cm — e perché a decidere è la posa, non le regole (lo scan matcher
  resta indietro di 8–10 cm lungo un corridoio: misurato, non supposto).
- **Lunghe soste da ferma** (2026-10-01): dopo un minuto senza un
  lavoro il mapper si riposa — l'odometria porta la posa, ogni due minuti
  una finestra lunga una spazzata della testa è giudicata contro la mappa,
  niente viene corretto — e un lavoro, un movimento o una spinta lo
  svegliano al primo tick (un `go_to`: 0,12 s). In soste di trenta minuti
  sul gemello, la cui papera in piedi gira e scivola da sola, la posa è
  rimasta in media a 5,5-7,9 cm dalla verità, più o meno quanto da
  sveglia, con meno CPU. Spostata mentre si riposa — una guardia
  contraddetta dalla mappa, una spinta, una seduta, una mano che la
  solleva (il rilevatore di presa di robotd,
  tenuta 2 s) — la posa non è più fidata, e
  il prossimo `go_to` cammina e guarda finché non trova dov'è prima di
  partire (portata a 3,3 m in un'altra stanza: trovata in 70 s, arrivata a
  2 cm). Una papera persa dopo una caduta si ritrova allo stesso modo: il
  `go_to` non viene più rifiutato. Un posto è creduto solo quando punti
  distanti sono d'accordo, e una papera caduta sollevata a mano conta come
  trasportata (2026-11-18, A/B sul gemello su 36 prove per parte: pose
  sbagliate 2 → 0). Dal 2026-11-23 la risposta dopo un trasporto o una
  caduta viene da un filtro su tutta la mappa, alimentato da ogni sosta e
  da ogni secondo di cammino (A/B sul gemello, 144 prove per parte: giuste
  104 → 115, sbagliate 4 → 0, ritrovata dopo un trasporto in 86 s contro
  164; [risultati](docs/results.it.md)).
- **Contro il mapper di Pollen**: sul gemello (2026-11-14, una prova per
  casa) il nostro ha esplorato di più in 6 case su 7 senza cadute, dove
  `autod` è caduto due volte; avanti su 72
  sequestri tagliati dalle registrazioni reali di Pollen (57 ritrovati
  contro 50); indietro su quelle registrazioni ripassate per intero
  (2026-12-04, salone_jj s2 e s3): trasporti reali ritrovati 1 su 10
  contro 5, soste a 3,6 / 8,3 cm di mediana contro 2,8 / 5,5, muri della
  mappa entro 5 cm 0,61 / 0,48 contro 0,80 / 0,71. Due cause trovate,
  corrette di default dal 2026-12-04 (4 su 10 offline, il gemello
  invariato): i limiti noti in [docs/results.it.md](docs/results.it.md).
- **Cose per terra**: un cubetto di 7 cm accanto a una gamba cieca
  viene visto e aggirato; sotto i ~9 cm la soglia del pavimento del
  sensore lo perde mentre cammina.
- **Persone che camminano fra le stanze** (2026-10-26, casa_gente:
  quattro persone su tragitti per le porte e il passaggio accanto alla
  scala, e un gatto, gli stessi mover sul gemello e sul banco): sul banco
  il pilota arriva l'89 % delle volte con 2,2 contatti con le persone a
  viaggio, lo stick l'84 % con 8,0; quello che si perde è la papera che
  urta qualcuno fermo in una porta invece di aspettare o indietreggiare —
  la lezione del prossimo pilota ([docs/results.it.md](docs/results.it.md),
  "Secondo giro sulla linea 0.17").

## Il gemello di carta

`quack-nav/examples/paper_twin.rs` è l'esploratore fatto girare contro
un modello cinematico della papera in un appartamento di scatole: il
planner vero, le guardie vere, il lavoro vero — con la gait, il sensore
di profondità e la deriva della posa modellati su ciò che il gemello
MuJoCo ha misurato. Trenta prove durano un minuto:

```sh
cargo run --release --example paper_twin -- \
    quack-nav/examples/apartment.world.json /tmp/out --runs 30 --goto -2.64,-2.12 --books
```

`--known` congela il mondo come mappa (la bench dei viaggi), `--bias
dx,dy` sposta il frame della mappa dal mondo (quel che un errore di posa
vero fa a un passaggio).

## Il pilota

**Un modello neurale di navigazione, uno per camminata e linea del daemon, facoltativo.** Una piccola rete che sceglie le mosse dello stick dalla rotta davanti,
dall'ultimo secondo del sensore di profondità e dalla mappa attorno al
corpo, addestrata su centinaia di migliaia di viaggi simulati in case
generate con ciò che la mappa non sa lungo la strada (cose posate dopo,
animali e piedi che attraversano, porte socchiuse, passaggi accanto a una
buca), con scudi perché nessuna mossa che chiede porti la papera oltre un
bordo che conosce o all'indietro alla cieca; spento finché `QK_RL_POLICY`
non nomina il suo file. Con esso, una taratura: `QK_RL_TRACE` registra i
passi della papera, e `scripts/rl/calibrate.sh` adatta il simulatore a
essi, riaddestra, e fa volare il pilota nuovo solo se lì batte lo stick.
- **Cosa decide**: una di 9 mosse per ogni passo (un passo dritto o
  curvo, una svolta sul posto, una retromarcia, un'attesa) da 351 numeri
  (la rotta davanti, 1,4 s di frame di profondità, 1,6 m di mappa, le
  ultime mosse). Mai la rotta: la pianifica Dijkstra, il pilota la cammina
  soltanto.
- **Il modello**: un MLP 351 → 256 → 256 → 9, addestrato per imitazione
  (DAgger) poi con PPO in un simulatore che esegue il ciclo di viaggio di
  quack-navd stesso, tarato sulle tracce del gemello MuJoCo, esportato come
  `pilot.json` (ciò che carica quack-navd, Rust puro) e `pilot.onnx` (la
  stessa rete, per qualunque runtime ONNX).
- **Uno per camminata, e per linea del daemon**: `pilots/alpha/`
  (v3-r7-mujoco), `pilots/velstand/` (v3-r7-velstand, linea 0.16) e
  `pilots/0.17/velstand/` (v8l-s3-velstand, linea 0.17) sono nel pacchetto
  d'installazione, in `/var/lib/quack-nav/pilots/`. Con `QK_RL_POLICY` che
  nomina quella cartella, quack-navd prende quello di `[gait] profile`
  sulla linea del daemon in uso; un pilota non guida mai una camminata o
  una linea su cui non è stato addestrato (guida lo stick).
- **Gli scudi**: la guardia dei buchi, nessun passo attraverso un drop sul
  libro, niente retromarcia alla cieca, niente spinte; due mosse rifiutate
  o quattro svolte di fila e il passo è dello stick. Un pilota si rilascia
  solo se nessun cervello, nemmeno uno che sceglie a caso, cade in un buco
  sul banco di prova.
- **Misurato**: banco di prova, 420 viaggi, numeri di alpha: il pilota al
  97,1 %, 3 ribaltamenti, lo stick al 93,3 %, 20. Sul simulatore tarato su
  velstand 95,2 % contro 94,8 %, 4 ribaltamenti contro 18. Sul gemello
  MuJoCo, casa_ingombra, velstand: il pilota 12 su 12, nessuna caduta.
  Sulla linea 0.17 (daemon-v0.17.6 + set v8) il pilota v8l-s3, addestrato
  sulle tracce e sulle case del gemello con il sensore del simulatore
  messo a vedere come quello del gemello: 48/48 sul gemello, nessuna
  caduta, 2,2 e 4,4 s a viaggio più veloce dello stick (casa_ingombra,
  casa_arredata; 2026-10-25), e contro lo stick del `main` congelato di
  nuovo 48/48, 4,2 e 3,9 s più veloce (AB17, 2026-10-26) — il primo su
  quella linea non più lento dello stick, e quello rilasciato per essa.
  Per ora solo i gemelli: su una papera va prima tarato.

Tutto — il progetto, gli scudi, i numeri, i limiti:
[docs/rl-pilot.it.md](docs/rl-pilot.it.md).

## Farlo girare

Rust 1.89 o più recente; la prima compilazione scarica da GitHub i crate
`duck-ipc-proto` e `kinematics` di Pollen (tag daemon-v0.17.6). Una sola
compilazione gira su ogni daemon dalla v0.14.4: ciò che è cambiato dopo è
facoltativo sul filo.

```sh
git clone https://github.com/andreagenovese/quacknav.git && cd quacknav
cargo build --release
target/release/quack-navd /etc/robot/quack-nav.toml
```

`quack-nav/quack-nav.example.toml` (i commenti lì sono in inglese):

```toml
socket = "/run/quack-nav/nav.sock"
robotd_socket = "/run/robotd.sock"

[map]
enabled = true
tof_socket = "/run/tofd/tof.sock"
places_path = "/var/lib/quack-nav/places.json"

[homecoming]
enabled = true          # riconosce la casa all'avvio e si riprende la sua mappa
resume_explore = true   # esplora ancora dopo ogni carica finché la casa è completa

[maploc]
enabled = true          # ospita qui il mapper, con il robotd ufficiale
mode = "stop_and_scan"  # oppure "localize" quando la casa è mappata
map_path = "/var/lib/quack-nav/maploc.session"

[gait]
profile = "velstand"    # the walk robotd runs: "velstand" (Pollen's default since
                        # policy set v5) or "alpha" (alpha_walking + alpha_stand)
```

L'esempio non mette `daemon`: quack-navd chiede a robotd quale daemon è
([Il daemon](#il-daemon)).

Con `[maploc]` acceso, `quack-navd` fa girare da sé il `maploc` di Pollen
(il crate `maploc` di questo workspace): legge `robot.state` e lo stream
di profondità di tofd, muove la testa a ogni sosta e serve la mappa su
`/run/quack-nav/map.sock` nel dialetto `robot.map*` di robotd. In robotd
non cambia niente — la release (dalla daemon-v0.14.4 in poi) pubblica
tutto ciò che serve al mapper. Spento, la mappa arriva da un robotd che ospita maploc da sé.

`quack-nav/systemd/quack-navd.service` e `quack-nav/systemd/sysusers.d/`
lo installano come servizio non privilegiato accanto a robotd
([Installare sulla papera](#installare-sulla-papera)); l'unità
esegue `/usr/local/bin/quack-navd /etc/robot/quack-nav.toml` e crea
`/run/quack-nav/` per i socket. Lanciato a mano fuori da quell'unità,
`/run/quack-nav/` deve esistere ed essere scrivibile — `[maploc] socket` ha
come predefinito `/run/quack-nav/map.sock` anche quando `socket` è altrove —
altrimenti il demone si ferma subito, nominando il percorso e la via d'uscita:

```text
Error: cannot bind the map socket /run/quack-nav/map.sock: No such file or directory (os error 2) — its directory /run/quack-nav does not exist (systemd's RuntimeDirectory= creates it; by hand: mkdir -p /run/quack-nav or set `[maploc] socket`)
```

Un file di configurazione che non si legge o non si interpreta viene
nominato allo stesso modo. Parte
anche senza robotd e tofd e li aspetta (intanto gli strumenti rispondono "no
map yet"); senza la papera, il gemello MuJoCo fa le veci di entrambi ([scripts/twin/README.it.md](scripts/twin/README.it.md)).

I test e la soglia del gemello di carta, come li fa girare la CI
(`.github/workflows/ci.yml`):

```sh
cargo test --workspace --release --features maploc/kinematics
python3 scripts/knobs.py --check
cargo build --release -p quack-nav --example paper_twin
mkdir -p /tmp/paper-twin
python3 scripts/ci/paper_twin_gate.py target/release/examples/paper_twin \
    quack-nav/examples/apartment.world.json /tmp/paper-twin
```

### Installare da una release

Niente copia del repository e niente compilazione: ogni release dalla
v0.2.0-rc2 in poi porta un pacchetto d'installazione,
`quack-nav-<versione>-aarch64-linux.tar.gz`, con il suo `.sha256` (quello
della v0.2.0-rc2 è stato aggiunto dopo, attorno al suo stesso binario; la
v0.2.0-rc1: solo il binario nudo). Contiene il binario per
la scheda, l'unità, l'utente di servizio, la configurazione d'esempio,
`install-on-duck.sh` e un `README-install.it.md` passo per passo (inglese:
`README-install.md`). La papera dev'essere già preparata da microduck
(robotd, tofd, il gruppo `robot`); al tuo computer servono ssh, scp, tar e
shasum.

```sh
V=0.3.0-rc3     # il tag della release senza la v
gh release download "v$V" --repo andreagenovese/quacknav \
    --pattern "quack-nav-$V-aarch64-linux.tar.gz*"
# oppure: curl -LO https://github.com/andreagenovese/quacknav/releases/download/v$V/quack-nav-$V-aarch64-linux.tar.gz
#         (e lo stesso URL con .sha256)
shasum -a 256 -c "quack-nav-$V-aarch64-linux.tar.gz.sha256"   # stampa OK
tar xzf "quack-nav-$V-aarch64-linux.tar.gz" && cd "quack-nav-$V"
./install-on-duck.sh --dry-run microduck@192.168.1.42   # facoltativo: stampa ogni comando, non si collega
./install-on-duck.sh microduck@192.168.1.42
```

Lo script trova i suoi file accanto a sé (`bin/quack-navd`, `systemd/`,
`quack-nav.example.toml`) e fa ciò che descrive
[Installare sulla papera](#installare-sulla-papera): binario, unità e
utente sostituiti, `/etc/robot/quack-nav.toml` installato solo se non c'è,
il servizio abilitato e riavviato.

**La configurazione**, sulla papera (`sudo nano /etc/robot/quack-nav.toml`,
poi `sudo systemctl restart quack-navd`). L'esempio va bene per una papera
standard; cosa guardare su una vera:

| chiave | nell'esempio | quando cambiarla |
|---|---|---|
| `robotd_socket` | `/run/robotd.sock` | robotd ascolta altrove |
| `[map] tof_socket` | `/run/tofd/tof.sock` | tofd ascolta altrove (lo leggono la guardia dei dislivelli e il mappatore) |
| `[maploc] mode` | `"stop_and_scan"` | la mappa cresce a ogni sosta; `"localize"` quando la casa è mappata (la mappa resta com'è salvata, la posa si corregge su di essa) |
| `[maploc] map_path` | `/var/lib/quack-nav/maploc.session` | la sessione di lavoro; le mappe con un nome sono in `maps/` accanto |
| `[map] places_path` | `/var/lib/quack-nav/places.json` | i luoghi con un nome |
| `[homecoming] enabled`, `resume_explore` | `true`, `true` | spenti: la papera non fa nulla da sé all'avvio, né riprende a esplorare dopo una ricarica |
| `socket` | `/run/quack-nav/nav.sock` | dove quacksat e quack-control trovano quack-navd |
| `daemon` | assente (`"auto"`) | `"0.16"` o `"0.17"` per dire quale daemon di Pollen invece di chiederlo a robotd (vedi sotto) |
| `[gait] profile` | `"velstand"` | `"alpha"` quando robotd cammina con `alpha_walking` + `alpha_stand` (vedi sotto) |

I percorsi devono restare sotto `/var/lib/quack-nav/` o `/run/quack-nav/`:
l'unità non lascia scrivere il demone altrove. Una chiave che il demone non
conosce lo ferma con un messaggio che la nomina (`journalctl -u
quack-navd`). Tutte le chiavi e i loro predefiniti:
`quack-nav/src/config.rs`.

### Il daemon

I daemon di Pollen non camminano tutti allo stesso modo: dalla
daemon-v0.16.2 la papera usa il set di policy v8, il cui velstand è più
lento in avanti (0,095 m/s contro 0,115) e gira circa il doppio (una
rotazione sul posto a 1,0 fa 65°/s, dove quello del set v7 quasi non si
muoveva). Una sola chiave sceglie per quale daemon guida quack-navd:

```toml
daemon = "auto"     # il default: robotd dice quale è all'avvio
daemon = "0.16"     # la camminata del set v7: fino alla daemon-v0.16.1, e dalla v0.19.0
daemon = "0.17"     # la camminata del set v8: dalla daemon-v0.16.2 alla v0.18.x
```

Va bene anche una release (`"0.16.1"`, `"0.17.6"`). Con `"auto"` — o senza
`daemon`, come in ogni configurazione scritta prima — quack-navd lo chiede
a robotd all'avvio (`hello`) e, se robotd non risponde entro 30 s, prende
la linea più nuova, perché le papere di Pollen si aggiornano da sole; il
log dice quale ha preso (`journalctl -u quack-navd | grep daemon:`). Dalla
daemon-v0.19.0 Pollen è tornata al velstand del set v7 (i set v9 e v10 lo
portano byte per byte), e il suo aggiornamento può cambiare set senza un
daemon nuovo; così con `"auto"` quack-navd chiede prima a robotd quale file
gira nello slot della camminata (`robot.policies`) e la riconosce dai suoi
byte; solo un file che non conosce lo rimanda alla versione. Una
linea scritta vince su robotd, che è solo detto nel log quando non
coincide. Il daemon decide i numeri di velstand e quale pilota può volare
([docs/rl-pilot.it.md](docs/rl-pilot.it.md)); alpha è uguale su ogni
linea. I numeri di ogni linea stanno in un file a sé,
`quack-duck/src/daemon/v0_16.rs` e `v0_17.rs`.

Quei numeri sono prior. **Il registro d'andatura** misura la camminata
sulle gambe della papera stessa — un passo libero in avanti dà la
velocità, una fila di passi la correzione che tiene dritta la camminata
(l'imbardata di un passo solo è il dondolio del passo; la correzione
tiene 128 campioni dove gli altri ne tengono 32), una gamba lunga in
curva l'imbardata per unità di comando, gli impulsi curvi dello stick
l'imbardata per unità di ciascun lato (i due insieme, i guadagni
sinistra e destra), una svolta sul posto la sua velocità e, letta sulla
mappa alla gamba dopo, la sua coda, il flusso di stato del corpo
l'assestamento dopo uno stop — e posa la mediana degli ultimi 32
campioni sopra il prior quando ne ha 5 (la correzione 10, un lato 16),
vincolata intorno a lui (una sessione sbagliata non porta la papera
lontano). Sta accanto alla mappa, `/var/lib/quack-nav/gait-ledger.json`,
per linea di daemon e profilo, così ogni avvio parte da dove è arrivato
l'ultimo e una linea nuova di Pollen parte dai suoi prior; e per stato
del corpo, letto da robotd — un becco comandato chiuso e tenuto aperto
da ciò che ha dentro è una papera che porta qualcosa, con una camminata
sua che parte dai numeri di quella libera e impara con metà dei
campioni. `robot.gait` lo riporta e lo
dimentica a richiesta; `robot.map_status` lo porta come `gait`;
`QK_GAIT_LEDGER=0` lascia stare i prior
([docs/control-contract.it.md](docs/control-contract.it.md), il modulo
`quack-nav/src/ledger.rs`).

**Accanto alla papera autonoma di Pollen.** Dalla 0.21 la papera può
vivere da sola (`autod`: gira per casa, sonnecchia, insegue il puntino di
un laser, gioca a palla; si accende con `robotctl autonomous on` o con un
tag `autonomous_mode`). robotd non fa da arbitro, e `autod` cede solo al
gamepad, quindi un nostro lavoro lo combatterebbe passo dopo passo.
quack-navd si presenta per nome su ogni connessione (`hello {client:
"quack-navd"}`, API v60) e osserva l'interruttore: uno strumento che
muove la papera prima spegne `autod`, e lo riaccende quando non gira
nessun lavoro e niente di nostro ha mosso la papera da 30 s
(`QK_AUTONOMY_RESUME_S`, come `autod` aspetta un gamepad fermo).
`QK_AUTONOMY=refuse` invece rifiuta gli strumenti che muovono, `ignore`
guida accanto a lui. Mentre la papera è autonoma il risveglio aspetta e
lo sweep della testa della mappa segue solo un nostro lavoro; il
suggerimento di `robot.map_status` lo dice. Un robotd prima della 0.21
non riporta mai l'interruttore, e lì non cambia niente (il modulo
`quack-nav/src/autonomy.rs`).

**La navigazione cede il passo.** Andare da qualche parte non è mai la
prima cosa per la papera. Un altro client che guida le gambe (un gamepad,
un'app) o esegue una skill su robotd mentre è in corso un viaggio,
un'esplorazione o la ricerca di sé all'accensione lo sospende, e riprende 3 s dopo che l'altro ha
lasciato, da dove la papera si trova: il percorso ripianificato, la
posizione mantenuta per tutto il tempo. Un daemon più in alto può fare lo
stesso apposta (`nav.suspend` / `nav.resume`, per esempio per una persona
che ha riconosciuto), e una skill chiesta con `nav.act` durante un lavoro
lo sospende per la skill. A un altro client che guida la testa la testa
non si contende: uno sguardo al pavimento prima di un passo aspetta che sia
libera, mentre la camminata sul pavimento che la mappa conosce va avanti.
`QK_YIELD=off` spegne la parte implicita
([docs/protocol.it.md](docs/protocol.it.md), v6; il modulo
`quack-nav/src/others.rs`).

### La camminata

quack-nav deve sapere quale policy di camminata usa
robotd, e `[gait] profile` lo dice. Le papere di Pollen escono con
**velstand** (una sola rete che cammina e sta in piedi; dal set di policy
v5 in poi). **alpha** (`alpha_walking` + `alpha_stand`) è ancora nel set, e
ogni numero prima del 2026-10-08 è stato misurato con lei; per usarla,
sulla papera:

```sh
robotctl policy load walk alpha_walking.onnx
robotctl policy load stand alpha_stand.onnx
```

e qui `profile = "alpha"` (velstand è il default quando `[gait]`
manca). Entrambe sono
validate sul gemello MuJoCo con daemon-v0.16.1: 48 viaggi su 48 con
velstand, 47 su 48 con alpha, la posa entro 6–7 cm (mediana) —
[docs/results.it.md](docs/results.it.md), "daemon 0.16.1 e velstand". Il
profilo porta i numeri della camminata (velocità, rotazione, quanto il
corpo impiega a fermarsi dopo uno stop); un profilo non cambia mai l'altro.

**Controllarlo**: `systemctl status quack-navd`, `journalctl -u quack-navd
-f`, e la chiamata `nc -U` sotto
[Installare sulla papera](#installare-sulla-papera). **Aggiornare**: il
pacchetto della release più nuova, verificato e scompattato, il suo
`./install-on-duck.sh` allo stesso modo; configurazione, mappe e luoghi
restano. **Disinstallare**: i comandi sotto
[Installare sulla papera](#installare-sulla-papera).

### Compilare per la papera

Non serve compilare: la CI compila `quack-navd` per la scheda a ogni push
(l'artifact `quack-navd-aarch64-linux` del job `aarch64`: il binario nudo e
il pacchetto d'installazione, ciascuno con il suo sha256, impacchettato da
`scripts/package.sh <versione> <binario> <cartella>`), e ogni tag `v*` li
allega alla
[release su GitHub](https://github.com/andreagenovese/quacknav/releases)
([Installare da una release](#installare-da-una-release); resta il binario
nudo `quack-navd-aarch64-linux`, da copiare in `/usr/local/bin/quack-navd`).
Per compilarlo da sé:

La scheda della papera è una Radxa Zero 3 (RK3566, aarch64) con Armbian
26.2.x e l'userland di Debian 13 (Trixie), glibc 2.41. Un Mac con Apple
silicon ha la stessa CPU ma non lo stesso sistema operativo, quindi
`quack-navd` si compila in cross per `aarch64-unknown-linux-gnu` con
[cargo-zigbuild](https://github.com/rust-cross/cargo-zigbuild): `zig cc` fa
da linker e porta con sé gli stub della glibc, senza Docker. La glibc minima
è fissata a 2.31 — la stessa del `cargo board` di microduck — così il
binario si carica sulla scheda qualunque glibc abbia la macchina che
compila.

```sh
# una volta, su un Mac (il rustup di Homebrew è keg-only e non tocca il suo `rust`)
brew install rustup zig cargo-zigbuild
/opt/homebrew/opt/rustup/bin/rustup toolchain install stable --profile minimal \
    --target aarch64-unknown-linux-gnu
# a ogni compilazione
scripts/cross-build.sh
```

Lo script trova la toolchain di rustup, esegue
`cargo zigbuild --release -p quack-nav --bin quack-navd --target aarch64-unknown-linux-gnu.2.31`
e controlla il risultato:

```text
target/aarch64-unknown-linux-gnu/release/quack-navd: ELF 64-bit LSB pie executable, ARM aarch64, version 1 (SYSV), dynamically linked, interpreter /lib/ld-linux-aarch64.so.1, for GNU/Linux 2.0.0, stripped
glibc required: GLIBC_2.30
```

Il linker di zig stampa un avviso innocuo (`ignoring deprecated linker
optimization setting '1'`). Il binario è stato fatto girare in un container
`debian:trixie` arm64 (glibc 2.41): parte, crea i due socket e aspetta
robotd e tofd. Su Linux lo stesso script funziona (`rustup target add
aarch64-unknown-linux-gnu`, zig dalla distribuzione o `pip install
ziglang`, `cargo install cargo-zigbuild`); in alternativa
[`cross`](https://github.com/cross-rs/cross) con Docker o Podman
(`cross build --release -p quack-nav --bin quack-navd --target
aarch64-unknown-linux-gnu`), oppure un semplice `cargo build --release -p
quack-nav --bin quack-navd` su una qualunque macchina Linux aarch64, scheda
compresa (lento lì: quattro core Cortex-A55).

### Installare sulla papera

La scheda dev'essere già preparata da microduck: robotd e tofd in
funzione, e il gruppo `robot` a cui appartengono i loro socket. Ecco
tutto ciò che quack-nav aggiunge:

| sulla papera | da questo repo |
|---|---|
| `/usr/local/bin/quack-navd` | il binario compilato in cross |
| `/etc/systemd/system/quack-navd.service` | `quack-nav/systemd/quack-navd.service` |
| `/etc/sysusers.d/quack-nav.conf` (utente `quacknav`) | `quack-nav/systemd/sysusers.d/quack-nav.conf` |
| `/etc/robot/quack-nav.toml` | `quack-nav/quack-nav.example.toml` (la configurazione qui sopra) |
| `/run/quack-nav/{nav,map}.sock` | creati dall'unità (`RuntimeDirectory=`), modo 0660, gruppo `robot` |
| `/var/lib/quack-nav/` (luoghi, sessioni, `maps/`) | creata dall'unità (`StateDirectory=`), di `quacknav` |
| `/var/lib/quack-nav/knobs.env` (facoltativo) | le manopole, scritte da `nav.knobs` ([docs/control-contract.it.md](docs/control-contract.it.md)), lette dall'unità a ogni avvio |
| `/var/lib/quack-nav/gait-ledger.json` | il registro d'andatura: ciò che la papera ha imparato del proprio cammino, tenuto fra un avvio e l'altro (`robot.gait`, [docs/control-contract.it.md](docs/control-contract.it.md)) |

L'unità esegue il demone come `quacknav` con `robot` come gruppo
supplementare (raggiunge i socket 0660 di robotd e di tofd, e dà i suoi
due a `robot`), a nice 5, sotto i 320 MB, con il filesystem in sola
lettura tranne la sua directory di stato.

Un solo comando dalla macchina di sviluppo, dopo `scripts/cross-build.sh`:

```sh
scripts/install-on-duck.sh microduck@192.168.1.42
```

`microduck` è l'account dell'immagine della scheda (nei documenti di
Pollen e in `duckctl` dal 2026-10-01; le immagini più vecchie avevano
`radxa`).

Copia i quattro file con `scp`, poi con `sudo` sulla papera installa il
binario, l'unità e l'utente, installa la configurazione solo se
`/etc/robot/quack-nav.toml` non c'è (una già modificata resta), copia un
vecchio `/var/lib/quacksat/places.json` se `/var/lib/quack-nav/` non ne ha
uno, e abilita e riavvia il servizio, stampando ogni comando che esegue.
Rilanciato, è l'aggiornamento. `SSH_OPTS="-p 2222"` passa opzioni a ssh e
scp; `--dry-run` stampa ogni comando, compreso lo script che lancerebbe
sulla papera, e non si collega a niente; un secondo argomento installa un
altro binario (un percorso da dove lo si lancia). Da una copia del
repository prende i file dal repository, da un pacchetto di release
scompattato quelli accanto a sé (cerca `bin/quack-navd` vicino a sé). A
mano, lo stesso:

```sh
# sulla macchina di sviluppo
scp target/aarch64-unknown-linux-gnu/release/quack-navd \
    quack-nav/systemd/quack-navd.service quack-nav/systemd/sysusers.d/quack-nav.conf \
    quack-nav/quack-nav.example.toml microduck@192.168.1.42:/tmp/
# sulla papera
sudo install -m 755 /tmp/quack-navd /usr/local/bin/quack-navd
sudo install -m 644 /tmp/quack-navd.service /etc/systemd/system/quack-navd.service
sudo install -m 644 /tmp/quack-nav.conf /etc/sysusers.d/quack-nav.conf
sudo systemd-sysusers /etc/sysusers.d/quack-nav.conf
sudo install -D -m 644 /tmp/quack-nav.example.toml /etc/robot/quack-nav.toml   # solo la prima volta
sudo systemctl daemon-reload && sudo systemctl enable --now quack-navd
```

Per controllarlo:

```sh
systemctl status quack-navd
journalctl -u quack-navd -f
# da un utente del gruppo `robot` (o con sudo)
printf '{"jsonrpc":"2.0","id":1,"method":"nav.call","params":{"name":"robot.where_am_i","args":{}}}\n' \
    | nc -U -q1 /run/quack-nav/nav.sock
```

**Aggiornare**: di nuovo `scripts/install-on-duck.sh`, oppure a mano
`sudo systemctl stop quack-navd`, `sudo install -m 755 /tmp/quack-navd
/usr/local/bin/quack-navd`, `sudo systemctl start quack-navd` (fermarlo
salva prima la sessione di mappatura). **Un vecchio registro dei luoghi**:
la 0.1.0 lo teneva in `/var/lib/quacksat/places.json`, che non si legge
più — `sudo install -D -o quacknav -g quacknav -m 644
/var/lib/quacksat/places.json /var/lib/quack-nav/places.json`, poi un
riavvio. **Disinstallare**:

```sh
sudo systemctl disable --now quack-navd
sudo rm /usr/local/bin/quack-navd /etc/systemd/system/quack-navd.service /etc/sysusers.d/quack-nav.conf
sudo systemctl daemon-reload
# restano apposta: la configurazione, /etc/robot/quack-nav.toml, e le mappe
# e i luoghi, /var/lib/quack-nav/ — toglili (e `sudo userdel quacknav`)
# solo per dimenticare la casa
```

Lo script, l'unità e la disinstallazione sono stati provati in un container
Debian 13 arm64 avviato con systemd, con sshd, un utente `radxa` con sudo e
un gruppo `robot` (`systemd-analyze verify` passa; i socket nascono 0660
`quacknav:robot`; `nc -U` riceve una risposta da un utente di `robot`), da
una copia del repository e, dal 2026-10-03, da un pacchetto scompattato
senza repository (installazione, aggiornamento, vecchi luoghi copiati,
disinstallazione). Non ancora su una scheda vera.

## Il controllo da un browser

Una pagina sulla rete di casa che mostra la mappa dal vivo e guida
l'anatra — tocca e vai, stop, luoghi, esplorazione, le manopole — è
**quack-control**, un repository a sé (deciso il 2026-10-01; vedi
[docs/study/map-app.it.md](docs/study/map-app.it.md), "Decisione
2026-10-01"). Gira sull'anatra accanto a quack-navd e parla con i suoi due
socket; questo repository tiene solo il contratto che usa, aperto a
qualsiasi altro client: [docs/control-contract.it.md](docs/control-contract.it.md)
— i socket, `nav.catalog` e `nav.call`, il flusso della mappa, `nav.knobs`
(il file d'ambiente delle manopole, `/var/lib/quack-nav/knobs.env`, che
l'unit legge a ogni avvio) e `nav.restart` (salva la sessione ed esce,
perché systemd riavvii il demone con quelle).

## Debito tecnico, e dove va

Detto chiaramente, così nessuno deve scoprirlo da sé: questo è un prototipo
misurato con rigore, non uno stack di navigazione all'altezza degli standard
del settore.

- **L'esploratore è un accumulo di regole.** Ognuna — la legge dei passaggi
  accanto a un drop, prima via dal bordo, i punti da evitare, gambe cieche e
  guardate, corsie, pavimento fidato — viene da una
  caduta o da uno stallo misurati sul gemello, e i perché sono nel codice e
  negli ADR. Insieme sono difficili da ragionare, e le loro soglie sono state
  tarate su tre case simulate (due generate): possono essere adattate al gemello.
- **Il codice lo mostra.** `explore/mod.rs` è di circa 2.500
  righe; 47 interruttori `QK_*` nell'ambiente (e 19 `MAPLOC_*`, tutti elencati in [`docs/knobs.it.md`](docs/knobs.it.md), generato dal codice); le gambe sono
  `serde_json::Value`; i recuperi decidono sui *messaggi* di errore
  (`why.contains("° right")` nella ricerca del ritorno a casa), che una frase riformulata rompe.
- **La localizzazione è fatta di soglie, non di confidenza.** Lo standard
  (AMCL, SLAM Toolbox, Cartographer) porta una covarianza; qui una posa è
  fidata o no. Il test della valle di maploc è un sostituto empirico
  dell'analisi di degenerazione di uno scan matcher.
- **La pianificazione non è a strati.** Nav2 ha un pianificatore globale, un
  controllore locale, una costmap a strati (ostacoli, inflazione, zone vietate)
  e i recuperi in un behavior tree. Qui: Dijkstra, un filo teso, gambe a
  stop-and-go, e recuperi sparsi nell'esploratore. Il libro dei drop è uno
  strato di costmap in tutto tranne che nel nome.
- **Test.** 223 test che passano e 1 ignorato (2026-10-26). Il gemello di carta gira in CI
  come soglia su semi fissi (esplorazione 40 × 1200 s, `go_to` 30;
  `.github/workflows/ci.yml`, `scripts/ci/paper_twin_gate.py`); oltre a
  quello, il comportamento si verifica con giri di ore, non deterministici,
  sul gemello MuJoCo.
- **Solo simulazione.** Il sensore, il pavimento e il passo veri sposteranno
  molti dei numeri.

Una parte è della papera: un sensore a tempo di volo 8×8 con 45° di campo, un
passo che non ruota sotto una certa velocità, la mappatura solo da fermi,
niente ROS a bordo — Nav2 così com'è qui non girerebbe. La direzione è tenere
il comportamento e dargli le forme del settore:

1. errori tipizzati al posto delle stringhe confrontate;
2. l'esploratore come macchina a stati (o behavior tree) di parti piccole e
   testate;
3. drop, corsie e punti da evitare come strati di costmap;
4. la confidenza della posa come misura (la matrice dell'informazione della
   scan match), non un sì o un no;
5. il gemello di carta in CI, con i criteri di release di `docs/results.md`
   come soglia (la soglia gira; le sue barre sono numeri a semi fissi, non
   quei criteri);
6. la papera fisica.

## Stato

Misurato sul gemello MuJoCo (`microduck_rl` + robotd); la papera fisica
arriva a dicembre 2026. Due modi di farlo girare:

- **robotd ufficiale** (daemon-v0.17.6, o v0.16.1) con `[maploc] enabled`: il
  mapper sta in `quack-navd`. È la configurazione rilasciata; i numeri di
  [`docs/results.it.md`](docs/results.it.md) sono stati misurati dalla
  daemon-v0.14.4 alla v0.17.6, ogni sezione dice quale.
- **Un robotd che ospita maploc** — la PR 127 upstream, ancora aperta,
  più la libreria di mappe di `docs/study/upstream-asks.md` §5, che vive su
  un fork di `pollen-robotics/microduck` — con `[maploc]` spento.

`main` gira contro entrambe le linee di daemon di Pollen — daemon-v0.17.6
(API 44, set di policy v8) e daemon-v0.16.1 (API 41); la chiave `daemon`
ne nomina una o lascia decidere robotd — validato sul gemello su ciascuna
con entrambe le camminate ([docs/results.it.md](docs/results.it.md):
quattro giri per casa, nessuna regressione in arrivi, cadute o risvegli;
la linea 0.17 più lenta per la camminata del set v8). Le sue aggiunte
sono facoltative sul filo, quindi lo stesso `quack-navd` gira anche su
una scheda ancora alla daemon-v0.14.4.

**Fatto** dal 2026-10-20 (ramo `pilot-why`, in `main` dal 2026-10-26):
il pilota sulla linea 0.17 smontato differenza per differenza sul
gemello; il sensore e le case del simulatore resi quelli del gemello; il
pilota v8l-s3 rilasciato per velstand su quella linea (48/48 sul gemello
contro lo stick del `main` congelato, 4 s a viaggio più veloce, nessuna
caduta); persone che camminano fra le stanze sul gemello e sul banco allo
stesso modo (casa_gente); uno studio delle tecniche del settore contro le
nostre; lo sguardo al pavimento prima di un passo su ciò che la mappa non
conosce (la zona cieca del sensore sotto 0,4–0,6 m era dietro ogni caduta
spericolata; 0 su 25 200 viaggi con lo sguardo, unito il 2026-10-27);
l'eccesso della svolta sul posto, che era robotd a tenere l'ultimo
comando fino al suo deadman, chiuso con uno stop alla fine di ogni svolta
(le svolte 12–16° oltre il chiesto invece di 43–44°, unito il
2026-10-27). **Da fare**, in ordine: la tenuta della gamba camminata fino
al deadman, misurata e modellata; un registro d'andatura (i numeri del
cammino imparati sulle gambe della papera stessa, tenuti accanto alla
mappa); un'esplorazione delimitata ("esplora 2×3"); un pilota addestrato
con le persone nelle case; le cose sotto i 12 cm incontrate camminando,
misurate sul gemello; le prime raccomandazioni dello studio; poi la prima
sessione sulla papera vera. Il dettaglio datato è lo stato in cima a
[docs/todo-map.it.md](docs/todo-map.it.md); le misure sono in
[docs/results.it.md](docs/results.it.md) ("Secondo giro sulla linea
0.17") e il confronto con le tecniche consolidate del settore in
[docs/study/nav-survey.md](docs/study/nav-survey.md) (in inglese).

La prima sessione sulla papera vera — sicurezza, installazione, misure,
prove a fasi e cosa riportare per il banco — è una checklist:
[docs/first-duck-session.it.md](docs/first-duck-session.it.md).
