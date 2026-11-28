# TODO — Mappa della casa e localizzazione

La direzione e i traguardi sono in [`roadmap.it.md`](roadmap.it.md);
questo file è il lavoro mentre accade, con i suoi numeri.

Stato: deciso, non iniziato (ADR 0005). Prerequisito: quacksat parla
(fatto) e il `maploc` di Pollen entra in robotd (PR upstream 127, aperta).
Principio: **mappatura e localizzazione girano a bordo, dentro robotd**;
quacksat consuma la mappa via IPC come client non privilegiato (modello
padd) e possiede solo lo strato sopra: luoghi con nome, strumenti per
l'agente e, più avanti, la semantica.

Sostituisce la versione del 2026-08-31 di questo file, che assumeva uno
SLAM visivo fuori bordo su server GPU. Quella pista è retrocessa a fase
finale opzionale; il perché è nell'ADR 0005.

Stato al 2026-09-30: costruito, e non dentro robotd. maploc è incluso in
questo repo e gira dentro quack-navd (`mapd`, ADR 0007), che serve
`robot.map` e la libreria di mappe. Fino al 2026-09-22 la navigazione
stava in quacksat (`quacksat-core`), quindi le voci prima di quella data
dicono quacksat per ciò che oggi è quack-nav (ADR 0006). Da allora
quacksat è solo il front end vocale: inoltra i comandi a voce
dell'utente agli strumenti di quack-nav e non fa navigazione.

Stato al 2026-10-26 (ramo `pilot-why`, locale; `main` è a dcafd35,
daemon 0.17; in `main` dal 2026-10-26): **fatto** dal 2026-10-20 — il pilota sulla linea 0.17
smontato differenza per differenza sul gemello (prenotazioni 7,8 cm troppo
vicine, prenotazioni dalla posa del fotogramma, lo stick accanto a un
bordo e le regole del passaggio di mano), il sensore del simulatore
misurato contro la verità del gemello e corretto (i raggi incontrano la
cima di una cosa bassa; l'inclinazione), le case del gemello sul banco e
in addestramento, il pilota v8l-s3 48/48 e più veloce dello stick, una
regola sulle cose prenotate provata e ritirata per una regressione sul
banco, persone che camminano fra le stanze (casa_gente, gli stessi mover
su gemello e banco), uno studio delle nostre tecniche contro quelle del
settore ([docs/study/nav-survey.md](study/nav-survey.md), riassunto in
[nav-survey.it.md](study/nav-survey.it.md)): in linea quasi ovunque, la
guardia del dirupo e il simulatore calibrato cose nostre, il guadagno del
pilota non provato sull'hardware, l'A/B di casa_gente sul gemello (AB16:
il pilota incontra le persone con meno spinte, 33 episodi di contatto
contro 41), l'A/B contro il main congelato (AB17: 48/48 da entrambe le
parti, il pilota 4 s a viaggio più veloce) e v8l-s3 rilasciato come pilota
velstand della linea 0.17 (`pilots/0.17/velstand/`), la zona cieca del
sensore sotto 0,4–0,6 m trovata dietro ogni caduta spericolata e lo
sguardo al pavimento prima di un passo su ciò che la mappa non conosce
(ramo `look-down`: 0 cadute su 25 200 viaggi spericolati, da 13; sul
gemello contro il `main` congelato 48 / 48 con 0 cadute, e le case
esplorate da zero più piene, 76 / 78 % contro 63 / 69 %; unito a `main`
il 2026-10-27), e l'eccesso della svolta sul posto scoperto essere un
comando lasciato in robotd fino al suo deadman (ramo `turn-stop`: uno
stop alla fine di ogni svolta, da 36–47° oltre la chiusura a 3–21°; A/B
48/48 tutti e due i bracci, 0 cadute, le svolte 12–16° oltre il chiesto
invece di 43–44°; rilasciato come v0.3.0-rc3), e il registro d'andatura
(ramo `gait-ledger`: i numeri della camminata — velocità, correzione,
imbardata per unità, coda e velocità della svolta — imparati sulle gambe
della papera stessa e tenuti accanto alla mappa per linea di daemon e
profilo; sul gemello con i prior della linea sbagliata apposta
la velocità imparata a 0,103–0,110 m/s contro gli 0,107 del gemello, 0
cadute; A/B AB20 48/48 su entrambi i bracci, 0 cadute, tempi uguali nel
rumore, il registro portato da una casa all'altra; A/B di esplorazione
e21 da zero in tutte e due le case: mappe piene quanto quelle del main,
24/24 viaggi, 0 cadute, due case imparate a parte che concordano su
velocità e svolta; sullo stack daemon-v0.17.9 di Pollen senza nulla
modificato e col registro vuoto, casa_arredata finita in due sessioni,
12/12, 0 cadute, registro acceso e spento uguali — la camminata non è
cambiata in 0.17.9).
Poi il bordo prenotato dov'è il bordo (ramo `rim-booking`, 2026-11-01:
un disco al punto medio dello span in cui finisce il pavimento, accanto
al punto del raggio, che stava 12–42 cm dentro il buco; la prima
stesura, al suo posto, è costata una caduta in un buco su 12 600 scudi
ed è stata ritirata). E una mossa che finisce dove dice (ramo
`move-ends`, 2026-11-01: uno zero esplicito dopo `robot.move` salvo
tenuta, e alla fine del cammino di un passo di mappatura quando segue
una sosta — sul gemello 1,2 cm e 7° oltre il tempo chiesto dove la
tenuta del deadman ne lasciava 5 cm e 35°; A/B 48/48, 0 cadute, tempi
uguali).
Il dislivello fantasma nel passaggio da 0,49 m del corridoio accanto
alla tromba delle scale — un punto prenotato 0,2–0,3 m fuori dal bordo
su una posa che la mappa ha corretto un attimo dopo, che sigillava il
bagno — ora segue le correzioni della sua posa per 60 s (ramo
`drop-anchors`, 2026-11-02: un fantasma nel passaggio in 0
esplorazioni su 4 con gli agganci contro 1 su 5 senza; pochi eventi,
continuare a contare).
**Da fare**, in ordine: l'ultimo numero scritto del registro,
l'imbardata per unità, che gli impulsi di 0,6 s dello stick non possono
dare come un numero solo (AB21, 2026-10-28: cala col comando, 0,99 rad/s
per unità a |vyaw| 0,3 fino a 0,76 a 0,7, e sotto il guadagno dello
stick fa un anello — una curva di guadagno per taglia di comando, o uno
stick che chiude la rotta sull'odometria) — e quack-control che mostra
`gait`; la velocità della svolta è nel budget della svolta dal 2026-10-28
(ramo `ledger-turn`), campionata da svolte di 0,6 rad o più dal
2026-11-02 (il tempo di una svolta corta è per lo più il suo avvio di
0,40 s), l'assestamento dopo uno stop e i guadagni
sinistra/destra imparati dal 2026-10-29 (ramo `ledger-settle`:
l'assestamento 0,12 s sul gemello contro i 0,6 scritti, le soste mezzo
secondo più corte e i viaggi 9 s più veloci; la correzione di
casa_ingombra a −0,08…−0,11 in tre corse su quattro da allora, misurata
il 2026-10-30 come rumore del campione stesso — l'imbardata di un passo
dritto si disperde di 0,15 rad/s attorno a una deriva di 0,01 — e
curata sul ramo `ledger-trim`: una fila di 3–8 passi dritti per
campione, 128 tenuti), una camminata per stato del corpo dal 2026-10-30
(ramo `ledger-state`: porta qualcosa, letto dal servo del becco di
robotd — cosa faccia alla camminata aspetta una papera col becco, quello
del gemello non si muove mai); un'esplorazione delimitata (dell'utente, 2026-10-27):
"esplora 2×3" nomina i lati della mappa in metri, dalla voce o da
quack-control, e l'esploratore tiene frontiere e viaggi dentro quel
rettangolo intorno a dove è partito, qualunque pavimento ci sia oltre; un
pilota addestrato con le persone
nelle case (`twinlike:casa_gente`) che aspetta o indietreggia davanti a
qualcuno in una porta; le cose sotto i 12 cm incontrate camminando,
misurate sul gemello; le prime raccomandazioni dello studio — intervalli
di confidenza su ogni tasso, un valutatore di rollout stile DWA sulle
azioni del pilota come baseline spiegabile, i libri come strato di costmap
con decadimento nel tempo, una randomizzazione più larga del simulatore;
poi la prima sessione sulla papera vera
([first-duck-session.it.md](first-duck-session.it.md)), prima della quale
nessuno dei numeri sopra è più di quello del gemello.

Manopole citate nelle voci qui sotto che non esistono più: `QK_COMMIT`,
`QK_FOLLOW_ROUTE`, `QK_GOAL_LOOKAHEAD_M`, `QK_MOUTH_AIM`, `QK_TRUSTED_KICK`
(tolte in b6c32fa), `QK_FAST`, `QK_FAST_GOAL`, `QK_FAST_STAND_S`,
`QK_KEEP_ROUTE` (1fffbac, il vecchio percorso dei viaggi), `QK_ARC_FULL`,
`QK_SPIN_TIGHT`, `QK_TURN_AIM` (di quacksat, prima della separazione),
`QK_ARC_RESERVE_M`, `QK_CENTRE`, `QK_DEADBAND_RAD`, `QK_DROP_LEG_S`,
`QK_EXPLORE_NAV`, `QK_GAP_LEG_RESERVE_M`, `QK_GAP_LEG_S`,
`QK_LEG_RESERVE_M`, `QK_LOOKAHEAD_M`, `QK_LOW_BOOK_PUSH_M`, `QK_MOUTH_M`,
`QK_PASSAGE_BOOK`, `QK_PASSAGE_CLIFF_MARGIN_M`, `QK_PASSAGE_HELD`,
`QK_PASSAGE_HUG`, `QK_PASSAGE_LAW`, `QK_PASSAGE_MIN_W`,
`QK_PASSAGE_SENSOR`, `QK_PROP_TURN`, `QK_REFUSED_REARM`, `QK_RIM_OFF`,
`QK_ROUTE_CHECK_M`, `QK_SEAL`, `QK_SMOOTH_PATH`, `QK_SPIN_RAD`,
`QK_STRAIGHT_LOOK_M`, `QK_STRING_PULL_M`, `QK_TRAIL_LEG`, `QK_WALL_FIT`
(2026-09-30, con le vecchie gambe dell'esploratore), `QK_ALIGN_TOL_LEFT_RAD`,
`QK_COST_LANE`, `QK_COST_UNKNOWN`, `QK_FLOOR_STRIKE`, `QK_HOLD_HEADING`,
`QK_LANE_RAILS`, `QK_MAP_STAND_S`, `QK_TRAVEL_OFF_UNKNOWN` (2026-09-30,
esperimenti conclusi: resta il default misurato), `MAPLOC_LOOP_SIGMA_YAW`,
`MAPLOC_MAX_RANGE`, `MAPLOC_MCL`, `MAPLOC_MCL_N`, `MAPLOC_MCL_RESID`,
`MAPLOC_MCL_TRAVEL`, `MAPLOC_MCL_YAW`, `MAPLOC_RAY_JUDGE`, `MAPLOC_SETTLE`
(2026-09-30, lo stesso, di maploc), `MAPLOC_SWEEP`,
`MAPLOC_ODOM_SCALE` (del fork di robotd di allora); le manopole che
esistono sono tutte in [`knobs.it.md`](knobs.it.md), generato dal codice.
L'impostazione `[map] explore_turn` si carica ancora ma dal 2026-09-30 non
guida più nulla.

## Cosa fornisce (o fornirà) upstream

- Sottocrate `maploc/` ospitato da robotd (PR 127): SLAM 2D a submap sul
  ToF 8×8 più odometria di contatto, chiusura dei loop, pose graph,
  rilocalizzazione MCL, pianificatore A* e follower (gli ultimi due
  portati ma dormienti). `[maploc]` in robotd.toml, spento di default;
  sessione persistita e ripristinata al boot; sweep della testa opzionale
  a ogni fermata.
- IPC (API v17 nella PR): sottoscrizione `robot.map` → notifiche
  `map.frame` a ~1 Hz con posa nel frame mappa, flag `tracking`,
  origine/passo della griglia, griglia ternaria (ignota/libera/muro) in
  base64, `n_submaps`, `n_loops`, `windows`, `still`, `seated`.
  `robot.map_wipe` azzera la sessione.
- Già in main: `kinematics::tof::Reprojector` (filtro pavimento, raggi
  consapevoli della posa della testa) e l'IK dello sguardo `robot.look`
  (PR 126).
- Validato sul gemello MuJoCo (PR 202): posa tracciata entro ~6 cm dalla
  verità, odometria grezza in deriva fino a 0,35 m.

## 0. Seguire upstream
- [ ] Seguire le PR 127 e 202 fino al merge; annotare la versione API
      finale e ogni modifica a `MapFrame`/`MapStreamResult`.
- [x] Studio dettagliato del flusso dati di maploc (cosa entra in robotd,
      come viene elaborato, cosa esce) → `docs/study/maploc-dataflow.md`
      + `.mermaid` (2026-09-04).
- [x] Audit delle perdite di posa sul twin → `docs/study/maploc-audit.it.md`
      (2026-09-06): l'odometria del twin è quasi verità, maploc traccia in
      dead reckoning e le sue chiusure di loop spostano la posa al livello
      del rumore di mappa finché il watchdog non grida al rapimento; una
      matrice di bench su cinque registrazioni e una correzione scan-to-map
      della posa (opt-in) sul branch `maploc-study` del worktree. Prossimo
      passo: ricompilare robotd con l'allowance stretto per le chiusure,
      rifare le due regressioni, segnalare a Pollen.
- [x] robotd ricompilato da `maploc-study` con l'allowance stretto per le
      chiusure (0.03 m per submap, tetto 0.30) e le due regressioni rifatte
      (2026-09-06, run 57): 30 min, 37 m, zero tracking lost, zero cadute,
      errore di posa rispetto alla verità mediano 0.12 m / massimo 0.28 (run
      49 su upstream: 0.3–0.5 m dal minuto 5, lost al 15); giro 7/9, zero
      lost, "ingresso" riconosciuto a 0.29 m. Le manovre sul posto coniano
      ancora submap nello stesso punto (86 submap, 189 chiusure nel giro di
      12 minuti, posa mediana 0.23 m): prossimo passo, legare la
      plausibilità di una chiusura alla distanza realmente percorsa fra le
      due submap, non all'indice di submap.
- [x] Esploratore: i tre difetti dietro il sud inesplorato (2026-09-06,
      diagnosticati sul paper twin con le decisioni dell'esploratore
      registrate per stanza del bersaglio): (1) "dritto se libero" guardava
      solo i muri mappati, quindi puntava attraverso la scala e la guardia
      del dislivello rifiutava; ora la corsia dritta evita anche ogni
      dislivello e ostacolo locale registrato. (2) Con il bersaglio dietro e
      senza spazio per un arco (il varco est contro il mobiletto: 84 rifiuti
      in un punto) l'esploratore non aveva una rotazione sul posto; ora un
      kick-then-spin chiuso sullo yaw, tre per punto prima che conti come
      rifiuto. (3) La corsia del dislivello (±0.30 m) non entrava in nessuno
      dei due passaggi accanto alla scala (0.44 e 0.54 m); ora ±0.22, e un
      dislivello registrato occupa 0.10 m nel costmap invece di 0.20. Trovati
      strada facendo: una tappa accettata che non muove il duck (fianco
      contro qualcosa sotto la portata minima del sensore) ora è un rifiuto,
      non una tappa ripetuta 270 volte; un dislivello registrato non viene
      mai dimenticato dal recupero "unseal"; nessuna retromarcia cieca con un
      dislivello a fianco o dietro; il guard del passo giudica un arco anche
      lungo il rumbo di partenza (la caduta del run 58: un arco il cui rumbo
      finale il sensore non aveva mai spazzato è finito nella scala); e ogni
      tappa, compresi i kick di head-for-space e della rotazione, viene prima
      simulata col modello dell'andatura contro i dislivelli registrati
      (margine 0.15 m). Paper twin, 30 semi: rifiuti mediani 184 → 41,
      copertura 29.6 → 32.7 %, cucina 39 → 60 %, urti 27 → 20, bagno
      raggiunto in 2 run e corridoio sud in 4 (mai prima), zero cadute.
      MuJoCo run 59: copertura 33 % (run 57: 26 %), 2 rifiuti in 28 min
      (87), zero cadute, un lost recuperato in 6 s; giro 6/9 con zero lost e
      zero cadute, i tre mancati alla porta della cucina al ritorno (la
      guida in linea retta dello script del giro, non l'esploratore).
      Ancora chiuso: il sud dietro la scala su MuJoCo.
- [x] Il passaggio accanto alla scala, secondo giro (2026-09-06 pomeriggio):
      il paper twin ha mostrato un dislivello fantasma registrato 17 cm
      fuori dal buco (il gestore del rifiuto registrava il dislivello *più
      vicino* a qualunque angolo, un avvistamento stantio di una sosta,
      alla posa corrente) — ora si registra quello nella corsia davanti; la
      regola grossolana "nessuna retromarcia cieca con un dislivello a
      fianco" lasciava un twin fermo 25 minuti nel passaggio ovest (muro
      davanti, buco a fianco, nessuna uscita) — ora la retromarcia viene
      simulata col modello dell'andatura contro i dislivelli registrati,
      come una tappa; e il "frontiere rimaste ma nessuna raggiungibile" del
      run 59 erano due punti del sensore alla porta est (montante, spigolo
      del mobiletto) che sigillavano un varco di 0.42 m da 2.4 m di
      distanza — gli ostacoli registrati a più di 1 m ora possono essere
      dimenticati quando sono loro, e non la mappa, a sigillare il resto
      (tre volte per run). Bloccare le celle di frontiera vicine ai
      dislivelli è stato provato e scartato: mandava il duck prima a sud e
      costava la cucina. Paper twin, 30 semi: copertura e rifiuti come
      prima (33 %, 42), corridoio sud oltre metà in 10 run (5), bagno in 3
      (2), zero cadute. MuJoCo run 60: 27 % in 30 min, 10 rifiuti, zero
      cadute, zero lost, posa mediana 0.10 m; l'unica tappa verso il
      passaggio ovest è stata rifiutata dalla guardia sul percorso (una
      tappa curva che piegava verso il bordo registrato) e il sud è rimasto
      chiuso. Punto di ritorno dello stato del mattino in
      `private/drives/savepoints/explorer-ok-2026-09-06/`.
- [x] Passaggio accanto a un dislivello (2026-09-06 pomeriggio, via
      dell'utente): con un dislivello registrato entro 1 m e il percorso
      pianificato che passa in un varco di 0.43–0.9 m fra un muro mappato e
      i dislivelli, l'esploratore gira sul posto fino all'asse del passaggio
      (direzione del percorso 0.4–1.0 m avanti, tenuta finché i dislivelli
      restano vicini), poi tappe dritte di 1.5 s con una centratura dolce
      fra muro e dislivelli (`steer: false` sul passo, così lo "scosta dal
      muro" del guard non piega la tappa nel buco, come faceva). Per il
      pianificatore un dislivello vale 0.17 m di raggio (più i 0.15 del
      costmap), così il passaggio est di 0.44 m non viene più pianificato;
      il margine della guardia sul percorso è 0.10 m più i 0.10 del
      dislivello (lo 0.20 dell'utente). La rotazione conta un giro a destra
      come un giro a sinistra per il resto del cerchio (l'andatura gira a
      sinistra qualunque sia il segno): chiusa sullo yaw nell'altro verso
      si fermava rivolta al muro sbagliato con il buco alle spalle. Provati
      e scartati: corsia del dislivello più stretta (0.18: il twin urta
      ovunque), ricerca dell'asse per spazio libero (una caduta), blocco
      delle frontiere vicino ai dislivelli. Paper twin, 30 semi: mediana
      33 % come prima, terzo quartile 41 (34), rifiuti 48 (43), urti 15
      (24), corridoio sud oltre metà in 21 run (10), bagno in 8 (4), zero
      cadute, ma 7 run sotto il 25 % (3): l'asse preso dal percorso che
      piega verso il buco nel passaggio, e un avvistamento stantio di
      dislivello prodotto dai frame sempre freschi del twin (artefatto del
      twin). MuJoCo run 63: 42 % in 30 min (record; 62: 34, 59: 33), bagno
      68 %, corridoio sud 94 %, soggiorno 53 %, zero cadute, zero lost,
      posa mediana 0.08 m.
- [x] Sera (2026-09-06): allineamento chiuso sullo yaw per l'ingresso nel
      passaggio, dopo una sonda della rotazione sul twin (i comandi a tempo
      variano del triplo, le rotazioni a destra funzionano, coda 5–10°);
      ogni dislivello visto dal sensore va nei registri dopo una sosta (da
      frame di ≤ 2 s); per il pianificatore un dislivello vale 0.12 m.
      maploc (`maploc-study`): test di unicità nella ricerca di
      relocalizzazione (secondo bacino), accordo fra due ricerche, e resa
      dopo 8 finestre persi con ripresa dall'odometria — i replay dei run
      64 e 65 non si relocalizzano più a 3 m. Paper twin: il modello del
      sensore ora data i frame alla sosta e aggiunge un frame centrato
      fresco (i frame sempre freschi producevano dislivelli fantasma). Nuova
      metrica: budget 90 minuti, completo = ogni stanza ≥ 80 % del suo
      tetto, tempo di completamento, zero cadute → 20/30 completi,
      copertura al tetto (55 %), corridoio sud 30/30, bagno 24/30, zero
      cadute; ma il tempo di completamento è il budget: le fessure tengono
      il duck a girare (147 m). Prossimi: rimandare le frontiere piccole e
      finire quando restano solo quelle; i 6 semi che non vanno a sud e i 4
      sigillati a nord; `robot.go_to` sulla mappa finita.
- [x] Riprodurre il bench offline sul Mac: esempi `evaluate`/`replay` di
      `maploc` sulle registrazioni `.mdlg` committate (2026-09-04: compila
      in secondi, Rust puro; tutte e quattro le righe della tabella della
      PR 202 riprodotte al millimetro; giro pulito 0,031 m di errore medio
      sui muri, 8 submap, 0 loop; il giro specchiato riprodotto con
      `MAPLOC_MIRROR_COLS=1` chiude 3 loop).
- [x] Provare il percorso del gemello MuJoCo (`scripts/duck-sim` +
      `sim-maploc/`) sul Mac: l'unico modo, prima di dicembre, di vedere
      una mappa costruirsi dal vivo (2026-09-04: funziona — `robotd --sim`
      e `tofd --sim` veri + corpo MuJoCo, giro stop-and-scan di 245 s,
      59 finestre, 7 submap, posa tracciata a ~4 cm dalla verità al
      ritorno, 0,035 m di errore medio sui muri; lo stream `map.frame` dal
      vivo letto da un semplice client socket).

## 1. quacksat consuma la mappa (fino al 2026-09-22; poi quack-nav)

**Come misuriamo (adottato il 2026-09-08).** Un singolo run MuJoCo non
distingue dieci punti di copertura dal rumore: nei run 70–77 lo stesso
esploratore ha segnato fra il 31 % e il 53 %. Quindi copertura, rifiuti,
metri camminati e permanenza nelle stanze si decidono sul gemello di carta
con **novanta semi per condizione, appaiati seme per seme** (il gemello è
deterministico per seme, quindi lo stesso seme nelle due condizioni è la
stessa casa e la stessa fortuna); una differenza conta quando i semi che
migliorano superano nettamente quelli che peggiorano, non quando si sposta
una mediana. MuJoCo resta per ciò che la carta non sa modellare — cadute,
pose perse, stipiti, gli errori del sensore di profondità — e per la
sicurezza, dove una sola caduta è un risultato. Entrambi i gemelli devono
riportare zero cadute prima di chiamare qualcosa un miglioramento.

- [x] Sottoscrizione `robot.map` in quacksat-core (client robotd):
      decodificare `map.frame`, tenere l'ultimo frame, esporre posa +
      tracking + griglia. Controllare la versione API; un robotd senza
      `robot.map` risponde METHOD_NOT_FOUND e la funzione resta spenta in
      silenzio (2026-09-04: `quacksat-core/src/map.rs`, config `[map]`,
      cablato nel binario, esempio `map_watch`; entrambi i percorsi
      verificati dal vivo contro il gemello MuJoCo e un `robotd --fake`
      di main).
- [x] Supporto `robotd --fake`: verificare se il finto serve `robot.map`;
      altrimenti una fixture che riproduce una sequenza di frame
      registrata.
      Obsoleto (2026-09-30): la mappa ora la serve `mapd` in quack-navd,
      non robotd (ADR 0007); i banchi riproducono le registrazioni
      `.mdlg`.
- [x] Rilevare "il frame mappa è cambiato" (wipe, ripristino fallito,
      rilocalizzazione dopo un reset di sessione) e invalidare tutto ciò
      che vi è ancorato (2026-09-04: `MapStatus::epoch`, incrementato su
      una regressione di `seq` o sul conteggio delle submap che scende a
      zero — conservativo, perché il filo non porta un id di sessione;
      anche un riavvio che ripristina la sessione lo incrementa).

- [x] Indipendenza operativa dal satellite vocale: la lane mappa, il
      registro e i quattro strumenti vivono nel crate `quack-places`
      (2026-09-04), senza dipendenza da quacksat-core — ospitabile da un
      demone proprio o spostabile in un repository a sé senza modifiche.
      I trasporti (bridge, server MCP) restano in quacksat; estrarre il
      server MCP in un crate condiviso è l'unico passo che manca a un
      demone autonomo. La unit systemd recinta le risorse (Nice,
      CPUWeight, limiti di memoria) così il satellite non costa mai a
      robotd il suo loop.

## 2. Luoghi e `where_am_i` (senza telecamera, senza server)
- [x] Registro dei luoghi: pose con nome nel frame mappa, indicizzate
      per identità della sessione di mappa, salvate nella directory di
      stato di quacksat. Insegnate a voce ("questa è la cucina") o
      dall'agente (2026-09-04: `quacksat-core/src/places.rs`, JSON in
      `[map] places_path`, più ancore per nome, una generazione
      persistita che diventa stantia a un reset della mappa — l'epoca
      della lane mappa o un numero di submap sotto il massimo visto dal
      registro).
- [x] Strumenti per l'agente: `where_am_i()` → luogo più vicino +
      distanza + confidenza del tracking; `list_places()`,
      `remember_place(name)`, `forget_place(name)`. Esporli nella
      allowlist del bridge, nel server MCP lato anatra e nel backend
      `direct` (2026-09-04: nell'unico catalogo servito da ogni percorso —
      bridge via session.start, MCP lato anatra, direct; gli strumenti
      agiscono su un `tools::Robot` che possiede la lane robotd, la lane
      mappa e il registro. Verificato dal vivo via MCP contro il gemello
      MuJoCo: insegna, riconosce, si allontana, wipe → stantio,
      reinsegna).
- [x] Passeggiata di mappatura come comportamento guidato: l'agente (o
      l'utente) conduce un giro stop-and-scan; quacksat riferisce a
      parole il progresso di `windows`/`n_submaps`. Richiede
      `[maploc] enabled = true` sul robot (2026-09-04: `robot.map_status`
      in quack-places — numeri più un suggerimento — e `robot.map_step`
      in quacksat-core — una camminata a tempo poi una sosta di 6 s di
      default, che riferisce `new_windows`; l'agente concatena le tappe
      e racconta. La sosta sta dentro lo strumento così la fermezza è
      garantita a prescindere dalla latenza dell'LLM; una tappa sta nei
      30 s di timeout del bridge. Verificato dal vivo sul gemello
      MuJoCo, che ha insegnato due cose: la policy di cammino non fa
      passi sotto circa 0,25 m/s comandati, quindi il tetto del movimento
      è passato da 0,2 al valore del gamepad di Pollen, 0,3; e un passo
      alla cieca contro un muro non ancora inchiostrato ha ribaltato
      l'anatra — ora `map_status`/`map_step` riferiscono lo spazio libero
      nelle quattro direzioni dalla griglia, e `map_step` rifiuta di
      camminare contro un muro mappato o in spazio non mappato a un palmo
      dal becco. L'anatra si è rialzata da sola e maploc si è
      rilocalizzato. Poi un giro di due stanze sul gemello — corridoio,
      cucina e ritorno, 26 tappe, un rifiuto, nessuna caduta, "ingresso"
      riconosciuto a 26 cm al ritorno — e il vano scala: la mappa ha
      fermato l'anatra a 36 cm dal bordo solo perché il pavimento sopra
      la buca era *ignoto*; visto un muro al di là, i raggi che
      attraversano la buca la segnano libera. I frame di profondità
      invece la vedono (riga bassa 43–47 cm sul pavimento, 100–119 cm o
      nulla sopra la buca, 44 cm attesi), quindi `quack-places` ha un
      **guardiano del vuoto** (`cliff.rs`): legge lo stream di tofd e la
      posa della testa, riproietta con il crate `kinematics` di Pollen, e
      chiama dislivello un ritorno mancante o lungo 1,5× dove dovrebbe
      esserci il pavimento; `map_status` lo riferisce e `map_step`
      rifiuta di camminarci verso. Inoltre: margine di 25 cm dai muri, e
      un muro a meno di 20 cm su un lato fa sterzare la tappa.
      `robot.move` resta senza margine apposta: per avvicinarsi a qualcosa
      e prenderla bisogna arrivarci accanto).
- [x] Gestire con onestà `seated`/`tracking = false` nelle risposte
      ("non sono sicura di dove sono, devo alzarmi e guardarmi intorno")
      (2026-09-04: `where_am_i` risponde `known: false` con il motivo;
      l'insegnamento viene rifiutato. Dettaglio visto sul gemello: prima
      di `robot.enable` robotd riferisce `seated = false` anche con
      l'anatra seduta — il flag viene dal controller, che esiste solo
      dopo l'enable — quindi la posa di una mappa nuova è "fidata" al
      boot; il flag driving di `robot.state` potrà filtrarla in seguito).

- [x] Mappa tutto (2026-09-04): `robot.map_explore` — esplorazione a
      frontiere in `quack-places/src/frontier.rs` (gruppi di frontiera,
      percorsi BFS con muri gonfiati, un waypoint per tappa) guidata da
      un lavoro in background in `quacksat-core/src/explore.rs` che
      cammina con `map_step` (quindi con tutti i guardiani) su una sua
      lane robotd, blocca le frontiere che non riesce a raggiungere,
      arretra dai dislivelli, e si ferma quando non resta nulla di
      raggiungibile. Raggiunta una zona senza nome lascia una domanda; il
      backend `direct` la pronuncia (`ask_phrase`) e la risposta finisce
      in `remember_place`. Il backend `agent` ha bisogno di un evento di
      protocollo per lo stesso — ancora da fare.
- [x] Esploratore messo a punto sul gemello (2026-09-04, corse 22–26):
      tre strati, come i robot lavapavimenti. La mappa pianifica
      (Dijkstra su una costmap con muri gonfiati di 0,15 m, pavimento
      ignoto più caro del noto); il sensore risponde solo per ciò che la
      mappa non sa (un rilevamento diventa un ostacolo locale di 0,05 m
      più gonfiaggio — con 0,10 sigillava un corridoio da 0,4 m accanto
      a un mobiletto); una sosta rimappa l'ignoto. La tappa è
      dimensionata sul pavimento davanti: margine frontale 0,25 m più
      0,10 m di tolleranza dell'andatura, e un *test di corridoio* — il
      corpo è largo 0,19 m (scafo del gemello), con 0,06 m di aria per
      lato un corridoio deve essere largo 0,31 m — che gira verso il lato
      più largo invece di rifiutare. Le frontiere sono ordinate per costo
      del percorso per cella di frontiera (al massimo 40 celle), non per
      sola distanza: la più vicina prima spendeva il 40 % di una corsa
      sui ritagli intorno alla partenza e toccava quattro stanze su sei
      in dodici minuti; il budget predefinito ora è di trenta (corsa 28,
      30 min: 39 m di percorso reale, 25 % del pavimento contro 20 %,
      sempre quattro stanze su sei — e la posa di maploc è scivolata fino
      a 1,9 m per cinque minuti con `tracking` ancora vero, finché una
      chiusura d'anello l'ha riportata a posto). `map_step`
      stesso ora *accorcia* il
      passo al pavimento che ha davanti (campo `shortened` nel risultato)
      e rifiuta solo quando ci sta meno di un secondo di cammino — le
      tappe fisse da 3 s del giro guidato avevano cominciato a fallire
      sugli oggetti visti dal sensore. Recuperi: becco contro qualcosa per
      la mappa *o* per il sensore → un passo indietro limitato; sei
      rifiuti senza tappe in mezzo, oppure "niente di raggiungibile da
      qui" con frontiere ancora aperte → dimentica gli ostacoli locali
      entro 0,6 m, mette da parte quella frontiera, esce in retromarcia,
      sosta (tre volte, poi si arrende onestamente). Il passo indietro usa
      sempre una rotazione positiva: l'andatura del gemello indietreggia
      solo così (misurato due volte; con rotazione negativa il corpo
      resta dov'è). Corse di dodici minuti da avvio pulito: 84–94 tappe,
      14–16 m di percorso reale, ~80 sottomappe, 24–58 chiusure d'anello,
      nessuna caduta, i bordi del vano scale registrati come dislivelli.
      Ancora aperto: gira per minuti su piccole frontiere dietro oggetti
      bassi vicino alla partenza; la posa di maploc scivola fino a 0,5 m
      nella stanza a nord-est (upstream); la domanda "che stanza è?" ha
      bisogno del suo evento di protocollo per l'agente.
- [x] Regola della mano destra (2026-09-05, idea dell'utente, in prova):
      camminare dritto e tenersi al centro tra i muri mappati (`map_step`
      sterza verso la mezzeria quando entrambi i muri sono entro 1,2 m,
      banda morta 5 cm); quando la via è chiusa, girare sempre dallo
      stesso lato (`[map] explore_turn`, destra di default) salvo che il
      corpo non abbia spazio per ruotare da quella parte. "Il lato più
      largo" cambiava idea a ogni tappa e oscillava nei punti stretti; una
      mano sola aggira l'ostacolo e segue il muro fino alla porta
      successiva. Il pianificatore a frontiere resta sopra a scegliere
      dove andare, a vedere le porte dall'altra parte, le isole e la fine.
      Avvertenza: sul gemello la destra è il lato debole (un arco a destra
      gira un terzo di uno a sinistra), perciò il lato è un parametro.
      Commit separato per un revert facile.
- [x] Correzioni `[gait]` (2026-09-05, idea dell'utente): `yaw_trim` e
      `yaw_gain_left/right`, applicate per ultime a ogni comando di
      camminata che il satellite invia andando avanti; default spente
      (0, 1, 1). Perché: misurato sul gemello, una tappa dritta da 3 s
      vira ogni volta di circa 20° a destra (sei tappe: da -9° a -24°, un
      fuori scala), mentre la risposta in rotazione è rumorosa ma non
      sbilanciata (±0,7 girano uguale; ±0,3 quasi). Quindi quel "sterza
      sempre a destra" è l'andatura stessa che vira quando le si chiede di
      andare dritto; `yaw_trim = 0.2` sul gemello. Zero sull'hardware
      finché non lo si misura lì. Se le manopole si rivelano fragili, il
      passo successivo è l'autotaratura: rotazione ottenuta per rotazione
      comandata, tappa dopo tappa, dalla posa della mappa.
- [x] Indietro e gira, e una lezione sulle manovre cieche (2026-09-05,
      osservazione dell'utente): "indietro e ripianifica" chiudeva un
      cerchio — il passo indietro fa scivolare la coda da un lato,
      l'andatura vira dall'altro tornando verso lo stesso obiettivo — così
      ora al passo indietro segue un quarto di giro nel verso configurato,
      poi una sosta di mappatura piena. La sosta è decisiva: la corsa 31,
      con indietro-e-gira e un solo secondo di fermata, ha perso la mappa
      in due minuti (un muro inchiostrato 40 cm fuori posto, la posa
      nell'ignoto, un falso "nessuna frontiera rimasta"); le corse con
      poche giravolte tenevano la posa entro 0,5 m. maploc mappa alle
      soste e tra una sosta e l'altra si fida dell'odometria, e
      l'odometria di un'andatura bipede è pessima negli archi stretti.
      Inoltre: "finito" ora richiede che la mappa non abbia più celle di
      frontiera — altrimenti è "sigillata" e, dal secondo tentativo, il
      pianificatore si stringe alla mezza larghezza del corpo (0,10 m)
      invece del margine di 0,15, che è come la papera esce dalla tasca
      della camera tra letto, comodino e armadio dove finivano le corse
      29 e 30.
- [x] Calibrazione dell'andatura da un giro umano (2026-09-05, idea
      dell'utente): l'utente ha guidato il gemello con le frecce per 21
      minuti (un telecomando curses che registra comando e posa vera a
      10 Hz, sei luoghi nominati), 85 m, nessuna caduta, tutte e sei le
      zone, 57 % del pavimento mappato in una volta contro il 25 % migliore
      dell'esploratore. L'andatura, misurata su 178 s di marcia dritta:
      0,114 m/s e una virata a destra di 2,9 ± 2,5 °/s — reale ma un terzo
      di quella mostrata dalle tappe da 3 s comandate da fermo; le svolte
      ±0,7 con vx 0,3 danno 25,5 e 26,5 °/s, quindi nessuna asimmetria
      di lato (la calibrazione di fabbrica regge; `yaw_gain` resta 1/1,
      `yaw_trim` 0,08 e non 0,2); la rotazione sul posto (vx 0, vyaw 0,7)
      funziona, a circa 17 °/s, rumorosa; la retromarcia dritta va a
      0,08 m/s quando l'andatura è già in passo, mentre da fermo serve una
      rotazione. Chi guidava teneva una mediana di 0,38 m dall'ostacolo
      più vicino avanzando, 10° percentile 0,19 m — il nostro margine
      frontale di 0,25 e il gonfiaggio di 0,15 sono nel suo intervallo.
      Dati in `private/drives/`.

- [x] Memoria della mappa e rilocalizzazione dalla nostra parte
      (2026-09-05, richiesta dell'utente): anche prima che Pollen cabli la
      rilocalizzazione all'avvio, la papera non deve perdere mappa e nomi
      dei luoghi a ogni accensione. Da studiare: cosa espone `robot.map`
      che si possa salvare (griglia e posa sono pubblicate; il grafo delle
      sottomappe no), se al maploc di robotd si possa passare una sessione
      salvata (il `wipe_on_boot` della PR 127 suggerisce che un file di
      sessione esista), e altrimenti un ripiego lato quacksat — conservare
      l'ultima griglia, allineare la mappa fresca a quella (scan-to-map o
      griglia-su-griglia in 2D) appena esistono alcune sottomappe, e
      riancorare il registro dei luoghi al nuovo riferimento. Prima
      parlarne con upstream.
      Fatto (2026-09-30): maploc gira dentro quack-navd (`mapd`, ADR
      0007); la libreria è `robot.map_save/list/load/match`
      (`quack-nav/src/tools.rs`, `mapd/server.rs`) e la rilocalizzazione
      al boot è `quack-nav/src/homecoming/`.
- [x] Iterazione dopo il giro umano (2026-09-05, in prova nella corsa
      39): (1) la frontiera è il bersaglio, il *punto di sosta* sta 0,5 m
      prima lungo il percorso (`Frontier::stand`) — una frontiera sta per
      definizione contro muri e mobili, andarci sopra metteva il becco
      addosso ogni volta; una sosta poco prima la mappa altrettanto bene.
      (2) Indietro e poi dritto: la rotazione che un passo indietro
      richiede è già una correzione di 40° (misurata); il quarto di giro
      che seguiva puntava la parete di fianco e la tappa dopo curvava
      indietro — tolto. (3) Il centraggio in `map_step` è relativo alla
      larghezza del passaggio: correzione piena contro un muro di un
      corridoio da 0,4 m, dove il vecchio guadagno ne dava un decimo. Solo
      sulle tappe dell'esploratore (`centre: true`): sopra lo sterzo di chi
      guida da fuori era una mano estranea sul volante e ha rotto due volte
      il ritorno del giro guidato (5 e 6 su 9).
      Inoltre: le celle di frontiera entro 0,3 m da un ostacolo visto dal
      sensore non sono frontiere (i varchi non inchiostrati del muro est
      creavano frontiere false), i gruppi richiedono 8 celle, l'arrivo è a
      0,3 m dal punto di sosta. (4) Il test sugli ostacoli del sensore è
      una *corsia* larga quanto il corpo (±0,16 m dalla linea di marcia),
      non un cono di ±23°: da mezzo metro il cono conteneva gli stipiti
      di una porta da 0,4 m e la papera non provava mai un passaggio
      stretto (osservazione dell'utente). (5) La panoramica (idea
      dell'utente): a una sosta il sensore vede l'emisfero davanti, quindi
      all'avvio e all'arrivo dove più di metà del pavimento entro 1,5 m è
      ignoto la papera ruota sul posto in quattro passi da 80°, chiusi
      sulla rotta della mappa, con una sosta a ognuno — il giro completo
      visto prima di scegliere; mai due volte entro un metro. Messa a
      punto nelle corse 43–47: da ferma l'andatura non ruota affatto sul
      posto, quindi ogni passo è un secondo di camminata d'avvio e poi
      solo rotazione (~30 °/s, 15 cm di deriva); chiudere il passo sulla
      rotta della mappa a 1 Hz sovraccorreva di 30°, sull'odometria del
      flusso di stato con uno stop anticipato di 20° i passi da 45° escono
      tra 48 e 54° (otto passi, 401°); soste da 8 s, con sei restavano
      settori a metà. Misurato per settori di 30° dopo la panoramica:
      l'anello interno (fino a 0,8 m) noto al 74–100 % in undici settori
      su dodici, il dodicesimo è il vano scale; i buchi esterni stanno
      dietro i muretti. Costo: 1,5 min a panoramica, un terzo di mappa in
      meno in dieci minuti se fatta a ogni punto ignoto (3040 contro 4440
      celle), rifiuti da 32 a 8; perciò si fa solo all'avvio e dove più di
      metà del pavimento davanti entro 1,5 m è ignoto, mai due volte entro
      2,5 m (scelta dell'utente). (6) Dritto se libero (regola
      dell'utente): la tappa punta il punto di sosta stesso quando la
      retta fino a lì, fino a 2 m, non incontra muri mappati nella corsia
      del corpo, e segue il percorso della griglia — a zig-zag per natura,
      con un anticipo di 0,4 m che dava a ogni tappa una piccola sterzata,
      e la somma delle piccole sterzate era una papera che gira sul posto —
      solo quando qualcosa è in mezzo. Le correzioni di rotta partono da
      15° (banda morta 0,25 rad, guadagno 0,6, al massimo 0,2 rad/s).
      (7) Verso lo spazio (regola dell'utente, corsa 49): dopo una
      panoramica e dopo un passo indietro la papera si gira verso la
      direzione con la corsa più lunga di pavimento libero noto sulla
      mappa (24 campioni, almeno 0,6 m) e fa una tappa dritta guardata
      prima che il pianificatore decida — dove i 40° di rotazione del
      passo indietro lasciavano il becco era il caso.
      (8) Accordo mappa-sensore (corse 50–51): a ogni sosta gli ostacoli
      del sensore entro 1,5 m, nelle direzioni in cui la mappa ha un muro,
      o stanno su di esso (entro 0,35 m: accordo) o oltre (disaccordo) —
      vedere attraverso un muro mappato è l'unica cosa che una posa vera
      non può fare. Il pavimento che la mappa mostra oltre un ostacolo non
      è una prova: una mappa in costruzione manca ogni mobile basso, e
      contarlo (corsa 50) ha dato 40 falsi allarmi e 15 panoramiche in
      mezz'ora. Dieci o più oltre, e il triplo di quelli sul muro (tre e
      metà davano nove falsi allarmi nella corsa 51, con la posa giusta),
      fanno una sosta dubbia; due di fila valgono una panoramica perché il mappatore
      chiuda un anello, sei di fila chiudono il lavoro come "posizione
      persa" invece di mappare su una posa falsa (la corsa 49 ha passato
      quindici minuti 3–5 m fuori posto, "tracciata").
      (9) Prima finire la stanza (corsa 52): oltre 2,5 m il punteggio di
      una frontiera cresce con la distanza, così un ritaglio a portata
      batte un'apertura larga due stanze più in là — il criss-cross
      dell'appartamento visto in ogni immagine di mappa finora.
      explore_lite, lo standard ROS, ordina per distanza meno dimensione e
      mette in lista nera una frontiera dopo 30 s senza progresso; il
      nostro è costo per cella con questo fattore di località e la lista
      dei rifiuti. (10) Modalità varco (corsa 52): un passaggio tra la
      larghezza del corpo e 0,6 m è una porta — la tappa sterza sul suo
      asse, fa passi da 1,5 s e chiede a `map_step` i margini da porta
      (`gap`: frontale 0,15 m, tolleranza 0,05, corsia ±0,115 m; anche il
      test di spazio della tappa usa quella corsia e una riserva di 0,20 m
      — con quelli del corridoio non proponeva nemmeno un passo dentro,
      corsa 53). La porta
      da 0,42 m verso lo studio non ha mai lasciato passare la papera con
      i margini del corridoio (una guida da script: 17 retromarce, mai
      oltre la soglia), dove una persona l'ha portata dentro subito. La
      porta è riconosciuta anche dal sensore (qualcosa su entrambi i lati
      entro 0,6 m l'uno dall'altro, davanti e vicino): un mobiletto basso
      che la mappa non ha inchiostrato è uno stipite lo stesso. Corsa 55:
      la papera ha passato da sola la porta da 0,42 m per la prima volta,
      28 % dell'appartamento in trenta minuti (record), 122 tappe, 79
      rifiuti, cucina 49 %, camera 37 %, bagno sfiorato. (11) Anche il
      guardiano del vuoto giudica un dislivello in corsia (±0,30 m dalla
      linea di marcia; un arco lungo la rotta su cui finisce), non nel
      mezzo cerchio davanti: il vano scale di fianco al percorso rendeva
      impraticabile il passaggio da 0,54 m tra esso e il muro, e un bordo
      di dislivello registrato aveva raggio 0,45 m — 0,6 col gonfiaggio —
      che sigillava lo stesso passaggio sulla mappa; ora 0,20 m
      (osservazione dell'utente, corsa 56).
      Fatto (2026-09-30): tenuto — `Frontier::stand` in
      `quack-nav/src/frontier.rs`.
- [x] Il gemello di carta (2026-09-06, idea dell'utente):
      `quacksat-core/examples/paper_twin.rs` fa girare l'esploratore vero
      (`explore.rs`, `frontier.rs`, `tools::plan_step` — i guardiani di
      `map_step`, ora funzione pura) contro un modello cinematico della
      papera nelle scatole dell'appartamento (`apartment.world.json`, dalla
      scena di Pollen): l'andatura misurata (0,114 m/s, 0,65 rad/s per unità
      di rotazione, virata a destra, niente rotazione da ferma, retromarcia
      solo con rotazione positiva), il sensore a raggi con la spazzata della
      testa, la mappa che cresce alle soste, la posa come verità più un
      random walk che le soste riassorbono, un rapimento opzionale.
      L'esploratore ci arriva attraverso il tratto `Body` (anche il `Robot`
      vero lo implementa), con orologio virtuale. Trenta corse da trenta
      minuti simulati in tredici secondi: copertura mediana 29,6 % (18–36),
      114 tappe, 184 rifiuti, 47 m — la fascia del gemello MuJoCo (26–28 %,
      ~110 tappe, 80–170 rifiuti, 30–35 m). Per corsa un log in formato
      watch e un `map.frame`, così `mapshot.py` lo disegna e `mosaic.py`
      affianca le corse; l'utente vuole *vedere* le migliaia di
      simulazioni. Selezionare qui, confermare su MuJoCo, validare
      sull'hardware.
- [x] La scala degli ostacoli (2026-09-07, idea dell'utente): la stessa
      casa con i soli muri, più la tromba delle scale, più i mobili
      grandi, poi completa — trenta semi ciascuna con budget di novanta
      minuti, per vedere quanto costa ogni classe di ostacolo. Soli muri:
      70 % (il tetto), 17 min, un rifiuto — ma dodici su trenta hanno
      camminato fino al budget su una mappa finita, inseguendo schegge.
      La sola tromba: 120 rifiuti, tutti sul suo bordo. Due correzioni
      misurate sulla scala: (1) prima le frontiere grandi (≥ 20 celle,
      ovunque siano) e un criterio di fine — nessun gruppo di quella
      taglia in tutta la mappa, raggiungibile o no, senza contare l'anello
      attorno a un drop, e dodici giri senza trenta celle libere nuove
      chiudono il lavoro; (2) la via d'uscita dall'angolo della tromba: il
      passo indietro si prova intero, a metà e da 0,8 s (il più corto con
      metà del margine sui drop) prima di rinunciare, perché quello intero
      portava il percorso simulato sull'angolo e, non facendone nessuno,
      la papera restava a rifiutare la stessa tappa fino al budget (131
      rifiuti, seme 3). Dopo: muri 30/30 finiti, mediana 16,5 min; muri +
      tromba 30/30, 17 min, 8 rifiuti (da 89), 70 %; + mobili 27/30, 42
      min; casa completa 22/30 complete (da 20), mediana 76 min, 100
      rifiuti (da 134), copertura al tetto, nessuna caduta su 120 corse.
      Restano: il costo dei mobili (copertura minima 28 % su un seme del
      livello 3), gli otto semi incompleti della casa completa (cucina o
      stanza ovest).
- [x] Il run 70 e cosa ha insegnato (pomeriggio del 2026-09-07): il gate
      MuJoCo sulla build della scala, da boot pulito — 73 minuti, 34 %,
      posa entro 5–25 cm per tutto il run, nessuna perdita, nessuna
      caduta, ma un quarto d'ora "chiusa dagli ostacoli locali" nella
      camera e il sud mai tentato. Due cause, trovate ripianificando
      offline sulla mappa del run (`quack-places/examples/replan.rs`: un
      frame salvato, una posa, i libri, una scia): (1) cinque drop
      fantasma sul letto (le righe del ToF che guardano il pavimento
      leggono il mobile basso come un dislivello; il meccanismo nel
      simulatore non è stato inchiodato) più i margini hanno sigillato la
      porta da cui la papera era entrata; (2) i venticinque drop attorno
      alla tromba uccidevano le frontiere entro 0,42 m ciascuno e
      cancellavano l'ingresso del passaggio largo 0,54 m: la frontiera del
      sud (112 celle) sparisce con i libri, c'è senza. Correzioni: **la
      scia** — il percorso del corpo, un punto ogni 5 cm, è una corsia che
      il pianificatore può sempre usare, qualunque cosa dicano gonfiaggio
      e libri (il corpo c'è stato, alla larghezza del corpo); un drop
      uccide le frontiere entro 0,08 m oltre il suo raggio, un ostacolo
      ancora entro 0,30. Il gemello di carta ora mette drop fantasma sui
      mobili bassi (`low` nel file del mondo, un decimo dei fasci da
      pavimento che cadono sul mobile entro mezzo metro dalla sua faccia).
      Casa completa con i fantasmi, trenta semi: 17/30 complete senza
      scia, 21/30 con la scia, 23/30 anche con il raggio dei drop (da 22
      senza fantasmi); copertura minima 26 → 36 %; livelli muri e tromba
      invariati; nessuna caduta su 240 corse. Offline, la mappa del run
      70 mostra ora la frontiera del sud raggiungibile con i libri.
- [x] Le soste nelle stanze, misurate (sera del 2026-09-07, l'occhio
      dell'utente): dalle tracce vere la sosta più lunga in una stanza era
      di 5–11 minuti nei run 59–67 e di 15–32 dal run 69 in poi. Il
      gemello di carta ora la riporta (`stay_max`, `stays5`, `end_s` nel
      riepilogo; `private/drives/dwell.py` per i log MuJoCo, mostrata a
      ogni snapshot). Il sospetto — la lista dei rifiutati riazzerata dopo
      ogni tappa camminata — è stato misurato in tre modi sulla casa
      completa con i fantasmi: dopo ogni tappa 23/30 complete, 76 min, 168
      rifiuti; una volta per lavoro 18/30, 61 min, 114; dopo un metro dal
      punto dell'ultimo azzeramento 21/30, 66 min, 126. La sosta mediana è
      di 12 minuti in tutti e tre: sul gemello di carta non è il
      riazzeramento a trattenere la papera in una stanza, sono i mobili
      (muri + tromba 5 min, + mobili grandi 10, casa completa 12). Nuovo
      default: riazzeramento dopo un metro (`REARM_DIST_M`;
      `QK_REFUSED_REARM` 0/1 per misurare). Gli stalli sulle porte di
      MuJoCo ("nessuno spazio davanti" sugli stipiti) restano il costo
      aperto.
- [x] Uscite dalle porte (notte del 2026-09-07, aperto). La scia ora
      sopravvive al lavoro come i drop (la seconda tranche di un run la
      eredita). La correzione ovvia per i giri sulla porta — girare verso
      la meta invece che verso la mano quando non c'è spazio — ha perso
      sul gemello di carta (casa completa 21/30 → 16/30 complete, rifiuti
      126 → 150; muri + tromba rifiuti 9 → 31, una sosta da 26 minuti) e
      resta dietro `QK_TURN_AIM=1`. Nemmeno una sonda economica su
      MuJoCo (`private/drives/exit_test.py`: guida nella camera NE da boot
      pulito, esplora, cronometra l'uscita) riproduce il run 71: su una
      mappa vuota la papera esce in 30–100 s, perché la frontiera è subito
      fuori dalla porta; il caso del run 71 è una metà nord mappata, un
      obiettivo lontano e cinquanta voci nei libri dopo quindici minuti.
      Quindi il costo delle porte si misura solo con la permanenza sui run
      interi. Prossima idea da provare lì: quando i giri sul posto si
      alternano di segno senza una tappa in mezzo, prendere come rotta le
      prime celle del percorso pianificato (libere per la mappa) e
      permettere una tappa più corta (0,6 s) attraverso un varco visto dal
      sensore.
      Obsoleto (2026-09-30): le giravolte venivano da svolte che
      cominciavano con un calcio camminando; da b8cebfe l'anatra gira
      sul posto oltre la banda morta dell'andatura (1.5 rad/s).
      `QK_TURN_AIM` non c'è più; `QK_GUARD_ARC_FULL` resta
      come manopola (`quack-duck/src/body.rs`).
- [x] La scia come prova per le guardie, l'avanzamento vero dell'arco, il
      giro sul posto negli spazi stretti (notte del 2026-09-07, tutto
      misurato sulla casa completa con i fantasmi, trenta semi, novanta
      minuti; base 55 %, 21/30 complete, 126 rifiuti, 43 urti, sosta più
      lunga 41 min): (1) **una tappa i cui primi 30 cm giacciono sulla
      scia è giudicata con la riserva della porta** (0,20 m, non i 0,35
      del corridoio) — il corpo c'è già stato alla sua larghezza; la
      guardia del dirupo e l'ostacolo visto dal sensore nella corsia
      stretta hanno ancora voce. 26/30 complete, 104 rifiuti, 34 urti,
      sosta più lunga 31 min; tenuta, attiva di default. (2) L'avanzamento
      dell'arco, misurato sulla guida umana: 0,110 m/s in avanti a vyaw
      0,7 contro 0,121 dritto — non il quarto che esploratore e guardia
      del passo assumevano, ed è per questo che la papera finiva contro i
      muri girando (osservazione dell'utente). Giudicare gli archi con
      l'avanzamento vero è giusto e perde male sul gemello di carta, dove
      un urto non costa nulla: esploratore 55 → 38 %, 10/30; guardia 55 →
      40 %. Entrambi dietro interruttore (`QK_ARC_FULL`,
      `QK_GUARD_ARC_FULL`), spenti, un debito da saldare su MuJoCo
      dove un urto ha un prezzo. (3) La regola dell'utente — negli spazi
      stretti una correzione oltre i 35° è un giro sul posto (calcio, poi
      rotazione), non un arco: dimezza le soste più lunghe (31 → 18 min,
      solo nei varchi) ma costa complete (26 → 20) e rifiuti (104 → 182);
      criteri più larghi costano di più (14/30). Dietro
      `QK_SPIN_TIGHT=1` (solo varchi), spenta. **Misurato su MuJoCo
      nella notte (run 73–76b, 60 min ciascuno da boot pulito):**
      controllo 53 % (bagno 81 % al minuto 49, la prima volta su MuJoCo;
      ogni stanza all'80 % del suo tetto a quel punto; una perdita di posa
      al minuto 58, ripresa non verificata con 0,8 m di errore), 42
      rifiuti, 69 giri, 0 stalli; arco vero nell'esploratore 34 %, 114
      giri, 21 stalli, sud mai tentato; arco vero nella guardia 34 %, 77
      rifiuti, 4 perdite di posa; giro sul posto nei varchi 31 %, 140
      giri, 19 stalli, una sosta di 28 minuti nella camera. Nessuna caduta
      in nessuno. Il verdetto della carta regge su MuJoCo: tutti e tre
      restano spenti. Il primo tentativo del run 76 è finito dopo cinque
      minuti nel passaggio accanto alle scale — tre "chiusa" in trenta
      secondi raggiungono STUCK_MAX e chiudono il lavoro: fine troppo
      frettolosa lì. Corretto il 2026-09-08: un tentativo "chiusa" conta
      solo trenta secondi dopo il precedente o dopo 0,20 m di movimento
      del corpo (`STUCK_GAP_S`, `STUCK_MOVE_M`); gemello di carta neutro
      (muri + tromba identico, casa completa 24/30 contro 26/30, rumore;
      nessuna caduta). **La perdita di posa del run 73 al banco**
      (registrazione 1788809590, `private/drives/runs/73-control/bench/
      replay.txt`): la replica non perde mai la posa — errore vero mediano
      5–36 cm per tutto il run e 15–17 cm negli ultimi dieci minuti, dove
      il vivo era a 51–89 cm e ha dichiarato la perdita. Replica e vivo
      coincidono per quaranta minuti (1–16 cm) e poi divergono: la perdita
      è solo del vivo, la discrepanza vivo/replica già nota, ora con un
      caso pulito. Ingredienti misurati: l'odometria grezza di una papera
      che esplora deriva di 0,4–1,2 m (giri sul posto e retromarce; la
      guida umana derivava di 13 cm), e le chiusure d'anello nel soggiorno
      spostano la posa di 10–24 cm l'una a raffica. Il log vivo di robotd
      del run 73 non era stato archiviato (sovrascritto dai run
      successivi); `mujoco_run.sh` ora lo conserva a ogni run. **Panorama e porta del bagno** (2026-09-08): la sosta di due minuti
      che l'utente ha visto nel run 73 era un panorama (otto soste da 8 s
      con un giro tra l'una e l'altra) innescato dalla guardia
      mappa/sensore nel soggiorno; dopo, l'obiettivo è cambiato perché la
      mappa era cambiata e la vecchia frontiera non c'era più — `pick()`
      tiene un obiettivo solo finché è vivo, ed è giusto così. Le soste da
      sei secondi sono state provate e rimesse a otto: una misura
      precedente per settore le trovava spazzate a metà, e il gemello di
      carta non vede la differenza (la sua scansione alla sosta è
      istantanea). Il bagno non ha porta verso lo studio: il muro wG corre
      intero da x 0,5 a 4,0 a y −1, quindi l'unica uscita del bagno è il
      suo varco a x 0,5 (y −2,5..−1,7) e l'unico ingresso dello studio è
      il varco dell'atrio (y −0,2..0,6) — ogni via tra i due passa dalla
      tromba, lato ovest (0,54 m) o striscia est tra il buco e il muro wC
      (0,44 m). Il "giro lungo" del run 73 era l'unico.
- [x] Il passaggio, in tre modi insieme, e la retromarcia con un verso
      (2026-09-08, le regole dell'utente: "se non centra quei 5 cm non
      passerà mai", "filo muro — un urto è un urto, il buco no", "torni
      indietro anche dall'altra parte"). (1) I lati del passaggio sono
      affinati da ciò che il sensore vede accanto al corpo — il muro da un
      lato, il bordo del dislivello dall'altro — invece del muro della
      mappa e dei drop sui libri, che si muovono con l'errore di posa. (2)
      Con un drop da un lato la linea tenuta è a mezza larghezza del corpo
      e poco più dal muro (`HUG_M` 0,16), non al centro: il bordo del
      buco passa da 5 a ~18 cm fuori dalla corsia della guardia. (3) Una
      tappa del passaggio porta `passage`, e la guardia del dirupo del
      passo di mappatura, quando vede il muro a fianco del corpo, giudica
      una corsia di 0,17 m invece di 0,22 — il flag da solo non cambia
      nulla. La larghezza minima del passaggio sale a 0,50 m: a 0,43 la
      striscia di 0,44 m a est della tromba intrappolava due corse su
      trenta una volta che il corpo stava filo muro. (4) La retromarcia
      ha un verso. Misurato sul gemello (`backprobe.py`): da fermo muove
      solo l'imbardata positiva, ma mezzo secondo di quella mette il passo
      in moto e poi −0,7 arretra 0,23 m girando di −87°, e imbardata zero
      arretra dritta (−13°); chi chiama preferisce un verso (coda lontano
      dal drop, lo specchio dell'arco che ha incontrato il muro — che
      ripercorre la via d'ingresso), entrambe le fasi sono giudicate sui
      drop, e tra i versi liberi vince quello la cui traiettoria giace
      sulla scia; il gemello di carta modella la stessa andatura. Gemello
      di carta, trenta semi, novanta minuti, nessuna caduta su novanta
      corse: muri + tromba 17,7 → 16,6 min, rifiuti 10 → 6; mobili grandi
      51 → 37 min, rifiuti 50 → 42, cammino 95 → 68 m; casa completa 64 →
      51 min, sosta più lunga 13 → 10 min, 24/30 complete (26 prima,
      rumore). Su MuJoCo il primo test del passaggio con la papera fatta
      nascere all'imbocco sud (`MICRODUCK_START` aggiunto al body server
      del gemello, `passage_test.py`) è scaduto due volte senza tentare il
      passaggio: su una mappa vuota l'esploratore ha preferito il bagno e
      il soggiorno. Ridisegnato: nascita dentro l'imbocco. **Misurato dall'imbocco della fessura** (nascita a (−0,70, −1,10)
      rivolta a nord, dove il muro ovest comincia e l'unica frontiera
      vicina è l'atrio; sei tentativi per condizione, otto minuti
      ciascuno): base 3 passati, 2 cadute, 1 scaduto, attraversamento
      211 s; centratura sul sensore + filo muro 5 passati, 1 caduta, 0
      scaduti, 202 s. Ogni caduta ha la stessa firma — una tappa rifiutata
      per il dislivello, poi una retromarcia cieca di tre secondi fuori
      dalla scia, e il corpo nel buco pochi secondi dopo: non è la
      primitiva a cadere, è il passo indietro cieco accanto al buco. La
      prima versione della regola ("vicino a un drop, indietro solo sopra
      la scia") ha bloccato la papera all'imbocco: 5 tentativi su 6 hanno
      speso il budget rifiutando, 112 "un dislivello sta dove andrebbe il
      passo indietro" in una sola corsa, perché la papera non aveva ancora
      una scia e ogni direzione aveva un drop. Raffinata e in misura:
      fuori dalla scia vicino a un drop, solo il passo indietro da 0,8 s,
      e solo quando il drop è DAVANTI (un drop di fianco è il caso che
      cadeva). Geometria da ricordare: il muro ovest della tromba comincia
      a y = −1,0 mentre il buco arriva a y = −1,4, quindi il "passaggio" è
      una fessura di 30 cm all'estremità nord del buco; a sud di quella il
      lato ovest si apre sul soggiorno, ed è per questo che una papera
      nata a y = −1,6 sceglieva sempre il soggiorno. **Cosa erano davvero le cadute, e la correzione** (2026-09-08): col
      passo indietro corto la papera ha ripreso a camminare (15 tappe
      contro 0) ma è caduta lo stesso — durante l'*allineamento* della
      primitiva, non durante una tappa. Il meccanismo è dunque ogni
      manovra cieca accanto al buco, giro sul posto compreso: procede a
      chunk di un quarto di secondo senza guardare e deriva di circa 15
      cm, che accanto alla tromba è tutto il margine. Due modifiche: il
      giro sul posto legge il sensore di profondità tra un chunk e l'altro
      e si ferma dov'è se un bordo sta entro 0,30 m dal becco (attivo di
      default: può solo interrompere prima una manovra cieca); e vicino a
      un dislivello, fuori dalla scia, il passo indietro è quello da 0,8 s
      e solo con il dislivello DAVANTI. Cinque tentativi con tutto il
      pacchetto: 5 passati, 0 cadute, 0 scaduti (contro 3/2/1 della base e
      5/1/0 di sensore + filo muro). Da leggere con onestà: in quei cinque
      la guardia del giro non è mai scattata, e quattro attraversamenti su
      cinque hanno camminato ZERO tappe — la papera nasce in mezzo alla
      fessura e 0,55 m di deriva dal panorama e da un passo indietro corto
      bastano a "passare", quindi ciò che si misura è sopravvivere ai
      primi due minuti accanto al buco, non percorrere la fessura. Il
      passo indietro corto è la vittoria di sicurezza (sei passi corti,
      nessuna caduta, contro tre cadute su dodici con quello da tre
      secondi). Percorrere la fessura resta da provare: prossima nascita a
      y = −1,45, a sud del buco, che obbliga a 0,9 m dentro. **Nascita più dura, e perché il pacchetto resta spento**
      (2026-09-08): da y = −1,45, con 0,9 m di fessura da percorrere,
      quattro tentativi per parte: il pacchetto ha attraversato una volta
      in 251 s con sei tappe camminate — l'unico attraversamento vero
      della giornata — la base non ha mai attraversato in quattro; nessuna
      caduta da nessuna parte, perché da sud il lato ovest è aperto e la
      papera di solito va nel soggiorno. Sicurezza su tutto il lavoro
      della fessura: nessuna caduta in nove tentativi col pacchetto,
      contro due su dieci senza. Ma la scala di carta dice che il
      pacchetto costa copertura, e i pezzi si sommano (casa completa,
      trenta semi: base 24–26/30 complete, 119 m camminati; sensore + filo
      muro 18/30, 97 m; passo indietro sulla scia 21/30, 78 m; tutti e tre
      16/30, 55 m — la papera smette di camminare e finisce presto e
      incompleta). Quindi tutti e quattro restano SPENTI di default, e i
      guadagni della giornata sono i due che non costano nulla: il giro
      sul posto sorvegliato dal sensore e il passo indietro corto accanto
      a un dislivello. **La ragione probabile, e la prossima idea**: sul
      gemello di carta ogni mobile basso porta drop fantasma, quindi
      "vicino a un dislivello" è lo stato normale e la regola zittisce il
      recupero ovunque; nella casa vera l'unico dislivello è la tromba. Un
      buco e uno spigolo di mobile si distinguono — lo spigolo mostra un
      dislivello E un ostacolo alla stessa direzione, il buco mostra un
      dislivello con niente dietro. Da misurare: permetterebbe di
      applicare le regole severe solo accanto ai buchi veri. **Costruito e misurato lo stesso giorno**: `record_drops` ora chiede,
      per ogni dislivello visto, se un ostacolo sta alla stessa direzione
      (entro 0,12 rad) e a distanza simile (0,35 m) — in tal caso è lo
      spigolo di quell'ostacolo e finisce sui libri come ostacolo, non
      come buco. I rifiuti della guardia di profondità non cambiano: la
      sicurezza non dipende mai da questo giudizio. Gemello di carta,
      trenta semi: sulla casa completa chiama 1282 dislivelli spigoli e
      392 buchi (tre quarti erano mobili) e copertura, rifiuti e metri
      camminati restano uguali (55,2 %, 100, 120 m; 21/30 complete contro
      24–26 della base, dentro la dispersione già vista); su muri + tromba
      chiama ZERO spigoli — il buco vero non viene mai scambiato — e quel
      livello è identico alla base. Con il pacchetto severo sopra, la casa
      completa recupera parte di ciò che il pacchetto costa (16 → 19/30
      complete) ma non tutto, quindi il pacchetto resta spento e il
      discriminatore va attivo di default. Da confermare su MuJoCo, dove
      dovrebbe anche liberare la porta della camera che cinque drop
      fantasma sul letto avevano chiuso per un quarto d'ora nel run 70:
      serve un run intero da sessanta minuti. **Il run 77 e novanta semi appaiati** (2026-09-08): su MuJoCo il
      meccanismo è risolto — i libri chiudono il run con 6 buchi e 90
      ostacoli (quelli del run 70 erano quasi tutti dislivelli) e attorno
      al letto non c'è più nulla, quindi i drop fantasma non sigillano
      più alcuna porta; nessuna caduta, nessuna posa persa. La copertura è
      stata del 37 %, dentro la banda 31–53 % in cui i singoli run
      oscillano, quindi non decide niente. Decide il gemello di carta:
      novanta semi per condizione, appaiati seme per seme, copertura
      migliore su 30, peggiore su 27, invariata su 33, differenza media
      +0,6 punti contro una dispersione di 9,6 — indistinguibile da zero;
      complete 58/90 contro 59/90; tempo di fine e rifiuti invariati;
      nessuna caduta da nessuna parte. Il discriminatore si guadagna il
      posto per ciò che corregge (uno spigolo di mobile non chiude più una
      porta, e le regole severe si possono riservare ai buchi veri), non
      per la copertura. 
- [x] La ricerca automatica sulle manopole della tappa (2026-09-08, primo
      passo del filone della tappa appresa): dodici costanti del
      pianificatore della tappa — la corsia, le riserve davanti per tappa
      dritta, arco e porta, la corsia e la soglia di porta, le tre soglie
      di rotta, il punto di mira, lo sguardo dritto e la durata della
      tappa in porta — sono ora leggibili dall'ambiente (`QK_*`, ognuna
      col valore misurato in precedenza come default, quindi nulla cambia
      se una ricerca non la imposta), e `private/drives/legsearch.py` le
      campiona a caso, sessanta tentativi da trenta semi, con punteggio
      pari ai semi che finiscono la casa intera e una caduta ovunque che
      squalifica il tentativo. Il tentativo migliore ha battuto i default
      su tre gruppi di semi nuovi appaiati (91–180, 271–360, 361–450): 72
      semi guadagnati contro 42 persi su 270 coppie, p ≈ 0,005, complete
      175/270 → 205/270, nessuna caduta in 540 corse. **E poi non ha retto
      sugli altri livelli.** Arrotondato e misurato su semi nuovi: la casa
      completa non guadagna nulla di significativo (63 → 68, p = 0,53),
      muri + tromba mantiene 90/90 ma impiega il 64 % in più (18,0 → 29,5
      min) con quattro volte e mezzo i rifiuti (8 → 36), e i mobili grandi
      peggiorano (67 → 62). La ricerca era valutata sulla sola casa
      completa e vi si è sovradattata. Non è stato adottato nulla, i
      default restano intatti. La prossima volta il punteggio dev'essere
      i tre livelli insieme — per lo strumento è una riga — e il vincitore
      va confermato su semi nuovi di ogni livello prima di crederci. **Seconda ricerca, valutata sui tre livelli insieme** (2026-09-08):
      il vincitore di sessanta tentativi finisce prima sulla carta (casa
      completa 64 → 52 min, mobili grandi 48 → 41) ma compra quella
      velocità con i rifiuti (113 → 163, 10 → 60, 65 → 92) e, su novanta
      semi nuovi di ogni livello, non guadagna nulla: +31 semi contro −30,
      p = 1,00, e muri + tromba passa da 18 a 23 minuti. Due ricerche, due
      risultati nulli onesti. La lezione riguarda la ricerca, non
      l'esploratore: trenta semi per tentativo non vedono un effetto più
      piccolo dei ±5 case che un gruppo da novanta semi già oscilla, e
      quindi una ricerca casuale su dodici manopole con quel budget
      seleziona rumore; è la conferma su semi nuovi a impedire che venga
      adottato. Se vale un altro giro, servono novanta semi per tentativo
      e le tre o quattro manopole che l'ablazione ha indicato, non dodici;
      altrimenti restano i default, ciascuno misurato uno alla volta
      contro il difetto che correggeva. 
- [x] `go_to`, da punto a punto sulla mappa già costruita (2026-09-09). Il
      pianificatore ha guadagnato `path_to`: lo stesso Dijkstra sulla
      stessa mappa dei costi che usano le frontiere — pavimento noto a
      buon mercato, ignoto caro, muri e libri impassabili, la scia
      camminata sempre percorribile — dalla papera a un punto, con la meta
      agganciata al pavimento percorribile più vicino, così anche un
      bersaglio contro un muro funziona. L'esploratore ha guadagnato una
      modalità meta: quando un lavoro ne porta una, il pianificatore mira
      lì invece che a una frontiera e il lavoro finisce all'arrivo; tutto
      il resto — le tappe, il passaggio accanto a un dislivello, le
      guardie, i libri, i recuperi — è la macchina del lavoro di
      mappatura, estratta in un unico `walk_leg`. Il gemello di carta
      accetta `--goto x,y`: prima mappa, poi ci va, e scrive entrambi i
      percorsi nel frame perché l'immagine mostri quello pianificato sotto
      quello camminato. Trenta semi, cinquanta minuti di mappatura e poi
      una traversata della casa: **arrivata 30/30**, nessuna caduta,
      fermandosi a 0,14 m dal punto, 242 s, nessun rifiuto alla mediana,
      camminando 6,5 m contro un piano di 5,1 (rapporto 1,13: chi segue
      mira a un punto avanti sul percorso e non taglia nulla). Cosa manca
      perché sia uno strumento: `go_to(luogo)` sulla registry dei luoghi
      invece delle coordinate grezze, e l'RPC di goal upstream quando ci
      sarà. **Confermato su MuJoCo** (2026-09-09): quindici minuti di
      mappatura, poi `robot.go_to` verso un punto a 2,04 m nel corridoio
      nord — arrivata in 65 s con nove tappe e un rifiuto, fermandosi a
      0,17 m dal punto sulla propria mappa (0,27 m secondo la verità del
      simulatore, e la differenza è l'errore di posa di maploc in quel
      momento). Lo strumento rifiuta prima di camminare se la mappa non
      mostra alcuna via. Cosa manca perché sia finito: da questa parte
      nulla — `go_to(luogo)` per nome c'è, e l'RPC di goal upstream
      sostituirebbe solo chi segue il percorso, non il piano.
 Inoltre: il giro dal dock su questa build
      (tour72) ha raggiunto 6/9, 0 perdite, 0 cadute — quello del run 69
      era 8/9; i tre mancati sono le tappe di ritorno a sud della cucina,
      guidate dalle linee rette dello script.
- [ ] Una tappa appresa (notte del 2026-09-07, domanda dell'utente: si
      può addestrare la papera a esplorare invece di darle regole?).
      Quello che abbiamo è un esploratore a regole: pianificatore sulle
      frontiere, pianificatore della tappa, guardie. L'apprendimento che
      ci sta è ibrido: tenere pianificatore e guardie (una caduta si
      vieta, non si impara), imparare solo la scelta della tappa — la
      parte regolata a mano con gli interruttori stanotte. Il gemello di
      carta è la palestra: 30 corse da 90 minuti in 15 s, ~2500 volte il
      tempo reale. Passi: (a) una ricerca automatica sui dieci parametri
      della tappa (riserve, soglie di arco e giro, tappa sulla scia) con
      la scala dei trenta semi come punteggio — ancora nessuna rete; (b)
      guide umane registrate con le osservazioni della papera (il ToF
      8×8, non la verità); (c) una piccola policy (stato: finestra locale
      di mappa, ostacoli e drop visti, direzione della frontiera; azione:
      la tappa) addestrata per imitazione e rifinita per rinforzo sul
      gemello di carta, dietro le guardie come `leg()` alternativa, poi
      MuJoCo, poi hardware. Cautele: la carta non prezza gli urti e non ha
      gli stipiti, quindi una policy addestrata lì impara i suoi buchi
      (tre correzioni "giuste" hanno perso lì stanotte); mappa e posa
      restano di maploc; gli errori di una policy non si spiegano.
      microduck-lab (jonathanhawkins, Apache-2.0) allena la camminata (61
      osservazioni → 14 attuatori, PPO su Mac) — lo strato sotto il
      nostro, e la prova che la pipeline è fattibile su Mac.
- [ ] Un'andatura più ferma da provare (notte del 2026-09-07, trovata
      dall'utente): alertform/microduck-walking, fork di microduck_rl con
      una sola modifica di ricompensa (penalità sulla velocità angolare
      del corpo −0,05 → −0,3): 18 % in meno di oscillazione d'imbardata,
      26 % meglio della policy ufficiale su stabilità di rotta e
      inseguimento della velocità, meno cadute, ONNX per lo stack
      ufficiale, Apache-2.0, CUDA per riaddestrare. I nostri tre guai
      d'andatura misurati sono tutti d'imbardata: la deriva a destra (2,9
      °/s), i giri a tempo che variano del triplo con la fase del passo,
      gli archi che avanzano come tappe dritte. Prova economica: caricare
      il loro ONNX nel body server del gemello, ripetere la sonda di
      rotazione e una guida umana breve (deriva, avanzamento in arco), poi
      un run da 60 minuti contro il run 73. Non dà la rotazione sul posto
      da fermo. Una policy non ufficiale sulla papera vera è una scelta a
      parte, da fare con calma. **Provato la notte del 2026-09-08:** il fork non contiene l'ONNX
      (solo la ricetta e un checkpoint rimasto sulla macchina dell'autore),
      quindi l'ablazione è stata riprodotta in microduck-lab sul Mac: due
      camminatori, stesso seme, 3 milioni di passi l'uno (3 min),
      `W_ANG_VEL_XY` 0,05 e 0,3. Entrambi hanno imparato a stare fermi —
      0,000 m/s a comando 0,3 nel valutatore del laboratorio, e nemmeno un
      passo nel gemello — che il README del laboratorio documenta come la
      trappola del budget su CPU: "1,5 milioni di passi da zero comprano
      'non cadere', nient'altro", il warm start distillato cammina ma
      crolla entro un milione di passi di rifinitura, "nessuno ha ancora
      mostrato quale budget lo sfrutti". La via del Mac non può produrre un
      camminatore da confrontare; la via fedele è la pipeline GPU
      (microduck_rl su Hugging Face Jobs, costo e via libera dell'utente).
      Tenuti: `WALK_ONNX` sul lanciatore del gemello e `private/drives/
      gaitprobe.py` (policy ufficiale sul gemello: 0,090 m/s dritto con
      deriva −3,5 °/s, calcio e giro ±28–30 °/s in entrambi i versi,
      retromarcia −0,135 m/s; un client che non scarica i push di robotd
      smette di essere ascoltato dopo un minuto — la sonda ora li scarica).
- [ ] Memoria dei percorsi, tre livelli (2026-09-07, indicazione
      dell'utente): la scia (sopra, per lavoro); un grafo dei percorsi
      persistente in quack-places — luoghi uniti da tratte camminate con
      le loro statistiche (percorrenze, durata, rifiuti, retromarce, drop
      visti, salti di posa), la tratta migliore prima per sicurezza poi
      per tempo, messa alla prova ogni tanto contro la proposta più corta
      della mappa e tenuta solo se ha camminato più pulita, una tratta
      fallita penalizzata e non cancellata; e la mappa metrica sotto
      entrambi. Tratte ancorate ai luoghi, non alle coordinate, e
      verificate mentre si percorrono con il controllo mappa/sensore: la
      posa di maploc è quella che è, e la sessione si azzera al boot.
- [x] Libreria di mappe e rilocalizzazione al boot (2026-09-07,
      indicazione dell'utente): più mappe salvate; al boot la papera fa
      il panorama (un giro intero se serve), prova ogni mappa con la
      ricerca globale sotto le guardie di unicità e accordo, prende
      l'unica corrispondenza convinta, altrimenti mappa nuova e la domanda
      "Qui dove siamo?". Upstream oggi: un solo file di sessione, ripreso
      fidandosi dell'ultima posa, nessuna ricerca al boot, solo
      `robot.map` e `robot.map_wipe`. Serve upstream (prototipo su
      `maploc-study`): `robot.map_list/load/save`, caricare = partire
      "persa dura" e cercare; misurarlo al banco con una sessione salvata
      e una registrazione che parte altrove (il test di rapimento).
      Cautele: la firma di una stanza col ToF 8×8 è povera (la guardia di
      unicità è la difesa); la sessione è bincode senza schema, le mappe
      salvate muoiono a ogni cambio di formato.
      Fatto (2026-09-30), dalla nostra parte e non upstream: la libreria
      in `quack-nav/src/mapd/server.rs`, la ricerca al boot e l'adozione
      in `quack-nav/src/homecoming/mod.rs` + `search.rs`.
- [x] Le tre chiamate esistono, sui rami locali (2026-09-09).
      `robot.map_save <nome>` copia la mappa viva in una cartella `maps/`
      accanto alla sessione di lavoro; `robot.map_list` dice cosa c'è, con
      dimensioni e date; `robot.map_load <nome>` ne rende viva una e fa
      partire il mapper "perso duro" dentro di essa: torna la mappa, mai
      la posa. Un nome è da 1 a 64 caratteri fra lettere, cifre, `-` e
      `_`, rifiutato e non ripulito: chi intendeva `../../etc/passwd` si
      sente dire di no. Il wipe azzera la mappa viva e lascia in piedi la
      libreria. mediad porta le tre chiamate, btd le rifiuta, l'updater le
      dichiara sconosciute; `robotctl robot map-save|map-list|map-load` le
      guida a mano. quacksat espone gli stessi tre strumenti, scritti per
      nome di metodo con `Control::request_method` (tolto il 2026-09-30), perché il
      `duck-ipc-proto` pubblicato non ne ha nessuno: un robotd più vecchio
      risponde METHOD_NOT_FOUND e l'anatra dice "questo robot non ha
      ancora una libreria di mappe" invece di fallire in modo oscuro.
      Misurato contro un robotd finto, da robotctl e attraverso l'MCP:
      una libreria vuota non elenca nulla, un salvataggio compare
      nell'elenco, `../evil` è rifiutato, un nome sconosciuto lo dice, un
      caricamento è adottato con il mapper che cerca, e un wipe lascia
      stare la libreria. Dove sta: ramo `maploc-study` di
      `microduck-pr202`, commit 4692340; quacksat `maploc-track`, commit
      d875888 — locali, non spinti, e chiesti a upstream in
      docs/study/upstream-asks.it.md §5.
- [x] Il riconoscimento sull'IPC (2026-09-09). L'allineamento è uscito
      dall'esempio al banco ed è diventato `maploc::align`, e sul filo
      `robot.map_match` (i candidati, il migliore per primo: nome, dove
      la mappa viva si colloca in quella salvata, il residuo sui muri, la
      quota di pavimento vivo posato su muri salvati e un punteggio) e
      `robot.map_adopt` (scambia la mappa viva con quella salvata,
      componendo la trasformazione con dove il robot si trova in quel
      momento, così il client non deve congelarlo). La posa adottata è
      impostata prima di costruire il mapper, così la finestra di
      conferma giudica quella e non la posa a cui finì il run salvato; il
      robot riparte sospetto, non tracciato. `robotctl robot
      map-match|map-adopt` le guida a mano.
- [x] Il ritorno a casa, e funziona (run home2, 2026-09-09).
      `quacksat-core/src/homecoming.rs`, spento se non `[homecoming]
      enabled = true`: all'avvio carica la mappa salvata più recente e
      resta ferma un minuto nel caso il mapper confermi una posa da solo;
      se non lo fa, azzera, esplora e fa la domanda mappa contro mappa
      ogni tre minuti; adotta quando due domande nominano la stessa mappa
      nello stesso punto (entro 0,3 m) con la mappa viva più grande la
      seconda volta. Sul gemello, nascendo in cucina a 3,5 m dalla base
      con la mappa del run 71 in libreria: la ricerca all'avvio non ha
      trovato nulla nel suo minuto, come previsto; la prima domanda,
      dopo quattro minuti e con 339 celle di muro, ha nominato la mappa a
      (−3,40, 1,00) contro una nascita vera a (−3,50, 1,30); la seconda,
      tre minuti dopo con 551 celle, ha detto (−3,40, 0,95); ha adottato,
      e la posa che ha preso è (−0,66, 1,99) contro un vero (−0,57,
      1,82) — **19 cm**. Ogni domanda è costata 0,6–0,7 s di mappatura
      in pausa. La regola delle due domande è ciò che rende sicura la
      cosa senza una soglia tarata, e costa poco: la risposta era già
      giusta alla prima domanda. Il run home3, dalla stessa nascita, l'ha
      rifatto in modo indipendente — domande a 417 e 575 celle, entrambe
      nello stesso punto entro 5 cm, adozione a (0,16, 2,05) contro un
      vero (0,05, 2,13), **14 cm** — e poi ha ripreso a esplorare sulla
      mappa adottata. Quest'ultima parte ha richiesto due correzioni che
      home2 ha scoperto: aspettare che il lavoro in corso si fermi
      davvero prima di adottare (un panorama dura un minuto, e
      `robot.map_explore` risponde "sto già girando" invece di partire),
      e restare fermi dopo, finché il mapper non conferma il posto
      adottato, perché l'esploratore non parte senza una posa di cui si
      fida.
- [x] Il controllo negativo esiste, e ha smentito la regola (2026-09-09).
      `sim-maploc/houses/flat_b.xml` è una seconda casa per il gemello —
      cinque stanze attorno a un atrio centrale, su una pianta più alta
      che larga, dove l'appartamento è un corridoio con le stanze ai lati
      su una pianta più larga che alta. La sua prima stesura aveva due
      stanze senza alcuna porta (segmenti di muro che si toccavano
      esattamente dove doveva esserci il varco) e un mobile davanti a una
      terza: per questo ora esiste `private/drives/housecheck.py`, che
      ingrossa ogni cosa solida della larghezza dell'anatra, allaga il
      pavimento dal punto di nascita e nomina ciò che non raggiunge. Casa
      B è raggiungibile al 100 % con 14, 20 e 25 cm di franco; casa A
      scende all'86 % a 25.
      Messa in casa B con in libreria solo casa A, l'anatra **ha adottato
      casa A**. Le domande: (−0,25, 1,75) 0,116; (−1,40, −1,85) 0,119;
      (−1,80, −0,60) 0,133; (−1,80, −0,45) 0,124 — le ultime due a 15 cm
      l'una dall'altra con la mappa cresciuta da 728 a 810 celle, cioè
      esattamente ciò che la regola delle due domande era stata istruita
      ad accettare. Quindi "un candidato sbagliato non sopravvive alla
      propria mappa che cresce" è falso com'è scritto: un candidato
      sbagliato può stare fermo per due domande a quattro minuti.
      Ciò che invece separa le due case, su questa evidenza, è il
      punteggio: 0,066–0,092 in casa propria contro 0,116–0,133
      nell'altra, senza sovrapposizione. E il seguito è stato quieto — il
      mapper non ha mai confermato la posa adottata, così l'anatra si è
      fermata invece di camminare convinta; ma aveva già buttato la mappa
      di casa B che aveva costruito, il che dice che l'adozione dovrebbe
      essere a prova e reversibile, non definitiva.
- [x] Lo strumento era sbagliato prima della regola (2026-09-09, sera).
      Un giro a vuoto nella casa PROPRIA — tredici domande, tutte che
      nominano il posto giusto entro 15 cm — ha mostrato il punteggio che
      *peggiora* mentre la mappa cresce: 0,064 a 321 celle di muro, 0,103
      a 766. Quindi "nella casa giusta migliora" era un artefatto di due
      misure, e peggio: le due gamme quasi si toccavano (propria
      0,064–0,103, altrui 0,110–0,142) e una soglia a 0,10 avrebbe
      rifiutato la casa giusta sei volte su tredici.
      La causa non è la casa ma la domanda. La mappa salvata copre il 46 %
      dell'appartamento; quando quella viva cresce oltre i suoi bordi,
      sempre più celle di muro finiscono dove la salvata non ha opinione,
      e lì "quanto dista il muro salvato più vicino" non risponde a nulla.
      Perciò `maploc::align` calcola il residuo **solo sulla
      sovrapposizione** — le celle di cui la mappa salvata sa qualcosa — e
      riporta la quota di sovrapposizione come numero a sé. Ripunteggiate
      offline, le stesse coppie: casa propria 0,109, 0,116, 0,144 contro
      un'altra casa 0,224, 0,227 — un fattore due dove c'erano sette
      millesimi. La stessa grande mappa viva di casa A vale 0,144 contro
      la mappa di A e 0,227 contro quella di B. Il margine sul secondo
      candidato li ordina allo stesso modo: 0,51–0,79 quando è giusto,
      0,96–0,99 quando è sbagliato — un vincitore falso non si distingue
      dalla propria seconda scelta, che è esattamente l'aspetto che ha il
      non riconoscere un posto.
- [x] L'accettazione dev'essere ASSOLUTA, mai "la migliore della
      libreria" (2026-09-09, osservazione dell'utente): l'anatra può
      trovarsi in una casa che non è in nessuna mappa che possiede,
      quindi la domanda deve avere "nessuna di queste" fra le risposte.
      Una mappa si adotta perché supera una barra sua; la classifica fra
      mappe può solo ordinare i candidati che l'hanno già superata. Tre
      esiti: una sola la supera → adotta; più d'una → rifiuta, perché un
      robot non può stare in due case e quella vera potrebbe non essere
      né l'una né l'altra; nessuna → resta sulla mappa fresca e continua
      a esplorare, che è il caso ordinario la prima volta che viene
      accesa da qualche parte.
      Fatto (2026-09-30): una mappa si adotta sulla propria soglia —
      sovrapposizione ≥ 0.5, margine ≤ 0.5, tre richieste concordi — e
      un quasi pareggio si rifiuta (`quack-nav/src/homecoming/mod.rs`,
      3b5d4df).
- [x] Misurato con lo strumento della sovrapposizione, in tutte e due le
      case, dal vivo (2026-09-09, notte). Tredici domande in casa A contro
      la mappa salvata di A: 0,107–0,138, tutte col posto giusto.
      Quattordici domande in casa B con ENTRAMBE le mappe in libreria: ha
      nominato `flat_b` ogni volta, 0,043–0,086, con una posa che non si è
      mai spostata di più di 10 cm; e nelle stesse domande la mappa
      sbagliata valeva 0,187 con il 72 % di sovrapposizione — la stessa
      della giusta, quindi non è penalizzata perché copre meno:
      semplicemente non è quella casa. Offline all'inverso: 0,224 e 0,227.
      Quindi tutto ciò che abbiamo si separa a **0,16**: peggiore giusta
      0,138, migliore sbagliata 0,187.
      Il margine sul secondo candidato non sopravvive al passaggio dal
      banco al vivo — 0,74–0,96 in casa A mentre aveva ragione — quindi
      resta informazione e non regola. La ripetizione invece sopravvive:
      tre domande di fila d'accordo entro 15 cm capitano 5 volte su 13 in
      casa A e 9 su 14 in casa B, quindi pretenderne tre si può.
      Nota che riguarda la mappa: la mappa di casa A prende 0,107–0,138 a
      casa sua, quella di casa B prende 0,043 a casa sua, perché `home` è
      vecchia e ha la propria deriva dentro mentre `flat_b` è stata
      costruita la stessa sera. Una mappa migliore si riconosce meglio —
      i due obiettivi sono lo stesso obiettivo.
- [x] Da misurare ancora con lo strumento della sovrapposizione: le due
      serie a vuoto rifatte dal vivo (il punteggio resta piatto mentre la
      mappa cresce?), casa B con ENTRAMBE le mappe in libreria (la
      risposta giusta è solo `flat_b`), e una terza casa — l'anatra in C
      con A e B in libreria deve dire nessuna. Poi la barra, dalle
      distribuzioni.
      Fatto (2026-09-30): `maploc/examples/wake_match.rs`, 27 risvegli
      in replay: 626 risposte giuste su 655 passano la soglia, nessuna
      dall'altra casa (3b5d4df).
- [x] Prossimo, e misurato prima di decidere: `[homecoming] dry_run =
      true` chiede ogni due minuti e mette a verbale ciò che *avrebbe*
      fatto, così un giro dà tutta la serie invece di fermarsi al primo
      errore. Due serie da raccogliere — casa B contro la mappa di A, e
      casa B contro entrambe una volta mappata e salvata B — e poi una
      regola scelta dalle distribuzioni: un tetto al punteggio, un raggio
      di accordo più stretto di 0,30 m (il falso positivo era a 15 cm),
      tre domande invece di due, o il vincitore che deve battere il
      secondo fra mappe diverse. Restano anche: il caso della base
      misurato dal vivo, e il registro dei luoghi portato oltre lo
      scambio con la stessa trasformazione.
      Fatto (2026-09-30): `dry_run` in `HomecomingConfig`
      (`quack-nav/src/config.rs`); la regola scelta dalle distribuzioni
      (3b5d4df); il caso del dock misurato dal vivo (b95f961).

- [ ] Una finestra non può formarsi mentre la posa è sospetta
      (2026-09-10, trovato costruendo il banco di velocità). Dopo
      `robot.map_adopt`, stare fermi e girare sul posto produce finestre
      da 15–48 raggi, che il mapper scarta come troppo magre
      (`min_window_beams` 60) — quindi la conferma di cui la posa adottata
      ha bisogno non può mai arrivare, e l'anatra resta persa su una mappa
      la cui posa era giusta a pochi centimetri. Le stesse soste, quando
      traccia, danno composite da 1000–2400 raggi.
      Il sospetto è il voto dell'accumulatore: tiene un raggio solo se più
      fotogrammi della finestra hanno visto la sua cella terminale, e
      mentre la posa è sospetta la testa spazza di ±0,9 rad per allargare
      il campo, così fotogrammi consecutivi guardano altrove e poche celle
      raccolgono voti. Una difesa dal rumore che svuota la finestra
      proprio quando la finestra conta. È probabilmente anche il motivo
      per cui la rilocalizzazione all'accensione è sempre parsa debole. Da
      misurare: raggi per finestra con la spazzata accesa e spenta, e il
      `min_frames` del voto contro la velocità della spazzata.

- [x] 2026-10-01: i luoghi con nome sopravvivono a un'accensione. Il
      registro teneva una generazione e la incrementava quando robotd
      riportava meno submap di quante mai viste; ogni avvio col ritorno a
      casa parte su una mappa nuova (`wipe_on_boot`) e solo dopo carica
      quella salvata ("loaded the newest map", poi "confirmed … on the
      saved map map=casa_grande"), quindi qualunque chiamata nel frattempo
      rendeva stantio ogni luogo: un "places: the map was reset" per
      sessione dopo la prima nei log di navd di x24 su casa_grande, e sul
      gemello vivo (/tmp/qc-twin) due riavvii di quack-navd hanno lasciato
      `cucina` e `soggiorno` alla generazione 5 in un file alla 7 — su una
      papera vera, ogni accensione perdeva i nomi e "vai in cucina"
      falliva. Ora un luogo porta la discendenza della mappa su cui è
      stato insegnato, tenuta dal registro col nome della mappa salvata
      (coniata a un wipe, a un'esplorazione nuova o a un reset non
      chiesto; ripresa a un caricamento o un'adozione): `pending` finché
      la posa non è confermata su quella mappa, `other_map` mentre ne è
      viva un'altra, `stale` solo quando la mappa non c'è più. La regola
      delle meno submap non c'è più; l'epoca della lane resta, per un
      reset che nessuno ha chiesto. I file di versione 1 migrano
      ([README-places](../quack-nav/README-places.it.md#a-quale-mappa-appartiene-un-luogo)).

## 2b. Una mappa sola, tenuta giusta (2026-09-09, direzione dell'utente)

La libreria va in soffitta. **Una mappa sola**: l'anatra la tiene, la
migliora navigando, e la sostituisce quando le si dice di esplorare
daccapo. Conta invece che quell'unica mappa sia giusta — "una mappa
perfetta, senza derive o spostamenti" — e che l'anatra si muova in fretta
da un punto a un altro. Il riconoscimento sopravvive al cambio,
semplificato: all'accensione la domanda non è più *quale* casa ma *questa,
sì o no*, che è la stessa misura contro una libreria di uno, con la barra
qui sopra. Rifiutare non costa nulla: esplora e chiede.

- [x] Un numero per "perfetta" (2026-09-09). `private/drives/mapquality.py`
      valuta una mappa contro la casa stessa, non contro un'altra mappa: i
      muri stanno nel file del mondo, quindi la verità è disponibile.
      Prima adatta la mappa alla verità in modo rigido — dove sta
      l'origine della mappa è un accidente di dove l'anatra si è accesa —
      e ciò che sopravvive all'adattamento è la qualità: i percentili di
      spostamento, la quota oltre 10 cm, i fantasmi oltre 25 cm (una mappa
      derivata disegna lo stesso corridoio due volte, e la seconda copia
      cade in mezzo al pavimento libero) e la copertura delle superfici di
      muro vere. Il nuovo esempio `dump_frame` di `maploc` trasforma una
      sessione salvata nello stesso JSON che porta un frame di mappa dal
      vivo, così una mappa su disco e una in volo si misurano con un
      unico strumento.
      A che punto siamo, e non è dove la direzione chiede:

      | mappa | mediana | 90° perc. | oltre 10 cm | fantasmi | copertura |
      |---|---|---|---|---|---|
      | run 71 (il riferimento) | 0 cm | 20 cm | 21,0 % | 6,9 % | 46 % |
      | casa A, 30 min stasera | 0 cm | 25 cm | 18,7 % | 8,0 % | 39 % |
      | casa B, 30 min stasera | 0 cm | 20 cm | 21,6 % | 3,4 % | 39 % |

      La mediana è zero — la maggior parte dei muri mappati sta esatta su
      quelli veri — e un quinto è fuori di più di 10 cm, con il 3–8 %
      raddoppiato. Quel quinto è il bersaglio.
- [x] Da dove veniva quel quinto, e metà se n'è andata (2026-09-10).
      La correzione della posa era già accesa, quindi il sospettato era il
      chiuditore d'anelli — ed era lui, ma non per il motivo previsto. Le
      chiusure servono: rigiocando una sessione senza nessuna, i muri
      fuori posto salgono al 27 % contro il 21 % con esse. Sbagliato era
      quanto ci si credeva. L'arco diceva all'ottimizzatore che la posa
      relativa di due sottomappe era nota a 5 cm — una cella e mezza — e
      il grafo si piegava per accontentare ogni chiusura che i rettangoli
      ripetuti dell'appartamento producevano.
      Allargato a 40 cm e 14°, su sette sessioni rigiocate in due case:
      meglio in sei su sette, media dei muri fuori posto 21,1 % → 13,4 %,
      media dei muri raddoppiati 5,4 % → 3,4 %. Sulla registrazione di
      riferimento 20,8 % → 3,6 %. Dal vivo, mezz'ora in casa A: muri
      raddoppiati **8,0 % → 1,1 %**, 90° percentile 25 cm → 15 cm,
      peggiore 55 cm → 40 cm; i muri fuori posto si muovono appena
      (18,7 → 17,1), perché un giro dal vivo è un percorso diverso e non
      un confronto controllato.
      E la mappa che ne è venuta riconosce meglio la sua casa: la serie
      delle domande è passata da 0,107–0,138 a **0,058–0,112**, i margini
      da 0,74–0,96 a 0,34–0,43. Una mappa più vera è una mappa più facile
      da riconoscere.
- [ ] Ciò che NON è risolto: la sensibilità in sé. La stessa
      registrazione, con la fiducia sull'arco spostata di poco, cade
      ancora fra il 3,6 % e il 29 % di muri fuori posto — l'esito è
      caotico in quel parametro, e 40 cm è un posto più tollerante dove
      stare, non una cura. Un nucleo di Huber sugli archi era il rimedio
      ovvio ed è stato misurato: con archi da 40 cm nessun residuo arriva
      a 1,5 sigma e non scatta mai; con archi da 5 cm scatta e il
      risultato è una lotteria (una registrazione +17 punti, un'altra
      −21). Va in produzione spento, `OptimizerConfig::huber_delta`, con
      la misura scritta accanto. Una cura vera deve impedire a una singola
      chiusura sbagliata di dominare: un vincolo commutabile, un consenso
      fra chiusure, o la validazione di una chiusura contro la mappa che
      produrrebbe.
- [x] Strumenti per questo lavoro: `mapquality.py` (una mappa contro i
      muri veri della casa), `dump_frame` di `maploc` (una sessione
      salvata come frame di mappa dal vivo) e `OUT_SESSION` di `evaluate`
      (la mappa costruita da una riprova, salvata come la salva il robot).
      Insieme: rigiocare qualunque registrazione con qualunque
      impostazione e misurare la mappa che ne esce, in una quindicina di
      secondi. E per giunta: una mappa misurata contro la casa sbagliata
      legge 40–50 % di muri fuori posto contro il ~20 % di quella giusta,
      quindi la qualità della mappa fa anche da prova d'identità.
- [ ] Muoversi in fretta. Oggi ogni tappa è cammina-e-fermati, e la sosta
      serve a *mappare*. Su pavimento già mappato e con una posa di cui si
      fida, all'anatra non serve: `go_to` può camminare di continuo col
      sensore di profondità come unico guardiano. Prima la misura — quanto
      ci mette dalla cucina alla camera com'è adesso — poi la modalità
      veloce, e lo stesso numero dopo.

- [x] Quanto è veloce, e le soste non sono il grasso (2026-09-10).
      `private/drives/speed_test.py` e `speed_run.sh`: l'anatra mappa da
      sola per sette minuti, poi le si chiede di attraversare ciò che ha
      mappato, con la verità presa dal server del corpo. Due tragitti da
      tre metri costano **221 s e 192 s**, con arrivo a 9-15 cm — una
      velocità utile di 0,013-0,015 m/s contro un passo di 0,121. Nove
      decimi del viaggio non sono avanzamento.
      La cura ovvia — togliere la sosta fra le tappe su pavimento già
      mappato, fermandosi ogni quinta per tenere onesta la posa — è stata
      costruita e misurata, e non paga: 235 s e 214 s, nessun guadagno, e
      l'anatra ha camminato 8,5 m e 8,7 m per fare gli stessi tre metri,
      con sette tappe che non l'hanno mossa affatto contro una e undici
      retromarce contro quattro. Va in produzione spenta
      (`QK_FAST_GOAL=1` l'accende).
      Cosa ha insegnato: la sosta non è solo il modo in cui la fermata
      raggiunge la mappa, è anche ciò che mette un frame fresco e una posa
      corretta davanti al piano della tappa successiva. Ripartire su un
      piano stantio significa sbattere negli angoli che il piano non
      conosceva.
      Dove va davvero il viaggio: 7-8 m camminati per farne 3, tredici
      giri sul posto per strada, e circa 60 s dei 200 passati a
      camminare. **Il percorso e i giri sono il bersaglio**, non le soste
      — una questione di chi segue il percorso, e dietro di essa la posa:
      a metà giro la convinzione distava 0,70 m dal vero, abbastanza per
      far vedere al pianificatore muri dove c'è pavimento.
      (Una parola per chi legge dopo: `robot.go_to` parla nel sistema
      della mappa dell'anatra, la cui origine è dove si è accesa. Dargli
      coordinate del mondo l'ha mandata a camminare verso un punto fuori
      dall'appartamento ed è costato un giro. Ora `speed_test.py`
      converte.)

- [x] Dimezzato: la corda tirata dritta, e niente panorami per strada
      (2026-09-10). Due modifiche, ciascuna misurata sugli stessi due
      tragitti da tre metri:
      **La mira.** Un percorso su griglia è a scalini, e chi lo seguiva
      puntava al punto otto celle più avanti, così la direzione voluta
      ballava di mezzo quadrante alternandosi — tredici giri sul posto per
      viaggio, da 64° a 101° l'uno. Ora punta al punto più lontano del
      percorso raggiungibile in linea retta, con la corsia libera sia sui
      muri sia sugli appunti locali (`QK_SMOOTH_PATH=0` torna al vecchio
      modo). Giri 13 → 7, e tappe a vuoto, retromarce e rifiuti tutti → 0.
      **I panorami.** Cronometrando ogni giro del ciclo si è visto che la
      tappa normale dura 4,4 s e va benissimo, mentre uno o due giri per
      viaggio duravano 78 s e 113 s — panorami, in mezzo a un tragitto su
      pavimento già mappato, pari al 60–76 % dell'intero viaggio. Il
      panorama è il modo in cui un lavoro di mappatura impara una stanza
      mai vista; un viaggio non ha nulla da impararci, e se incontra
      davvero dell'ignoto i guardiani rifiutano il passo e il pianificatore
      gira intorno. Saltato quando il lavoro ha un obiettivo. (Inoltre: il
      panorama vedeva la richiesta di stop solo alla fine, così un
      `map_explore {stop}` restava inascoltato per cento secondi. Ora
      controlla fra un passo e l'altro.)
      Insieme: **221 s → 106 s e 192 s → 124 s**, rapporto percorso/retta
      2,48 → 1,67 e 2,07 → 1,89, velocità utile 0,013–0,015 →
      **0,025–0,029 m/s**, con la stessa precisione d'arrivo (15–21 cm).
      Il giro più lungo del ciclo è passato da 113 s a 8,6 s.
      Resta la tappa in sé: 1,5 s di cammino e 3 di sosta, quindi ancora un
      quinto della velocità di passo. Togliere la sosta era stato misurato
      e non pagava *prima* di queste due modifiche; vale la pena richiederselo
      ora che il percorso è dritto.

- [x] La sosta resta, deciso per ripetizione (2026-09-10). Cinque
      tragitti da tre metri per ogni impostazione, dopo le correzioni sui
      panorami e sulla mira: sosta piena da 3 s 135 · 136 · 133 · 135 ·
      185 s; breve da 1,5 s 87 · 126 · 86 · 156 · 197; nessuna 63 · 110 ·
      113 · 137 · 81. Le mediane scendono (135 → 126 → 110) ma le
      dispersioni si sovrappongono quasi del tutto: su cinque misure la
      differenza non si distingue dal rumore fra un giro e l'altro — lo
      stesso rumore che ha dato 106 s e 135 s per la stessa identica
      configurazione in due giri diversi.
      Ciò che invece si distingue: con la sosta piena quattro tragitti su
      cinque cadono entro tre secondi l'uno dall'altro, nessuna tappa
      manca di muovere l'anatra e non ci sono retromarce. Senza, una e
      tre; con niente, cinque e undici. Quindi la sosta compra
      prevedibilità e un corpo che non va a sbattere, a un prezzo nascosto
      dentro il rumore. Resta (`QK_FAST_GOAL=1`, `QK_FAST_STAND_S` per
      riprendere il discorso).
- [x] Una posa migliore non rende il viaggio più veloce — rende
      l'arrivo vero (2026-09-12). Con la barra assoluta sulla correzione,
      cinque viaggi da tre metri per casa A
      (`private/drives/speed_run.sh`), lo stesso percorso della serie di
      riferimento di settembre: **82 · 135 · 171 · 133 · 111 s** contro
      **135 · 136 · 133 · 135 · 185**. Mediana 133 contro 135 — lo stesso
      numero. Rapporto fra percorso e linea retta da 1,51 a 2,50, lo
      stesso girovagare; 19 giri sul posto; nessuna retromarcia, nessuno
      stallo, nessuna caduta.
      Ciò che è cambiato sta sotto. `posetrack` ha girato per tutto il
      tempo: deriva mediana **3,5 cm mentre mappava e 7,8 cm durante i
      viaggi, al peggio 18,9 cm**, dove il giro che fece da riferimento
      aveva la convinzione a 0,70 m dalla verità a metà viaggio. Prima
      l'anatra si fermava a 15 cm dalla meta *su una mappa a sua volta
      sbagliata di due terzi di metro*; adesso quei 15 cm sono quasi tutto
      l'errore che c'è.
      Quindi la posa non è mai stata ciò che rendeva lento il viaggio, e
      la nota di prima — una convinzione a 0,70 m "fa vedere al
      pianificatore muri dove c'è pavimento" — non ha retto alla prova: il
      pianificatore girovaga uguale con una posa dieci volte migliore.
      Restano da accusare la tappa in sé — 1,5 s di cammino contro 3 di
      sosta — e l'abitudine del follower di girare sul posto. Vale la pena
      ricronometrare il ciclo con i viaggi separati dalla mappatura.
      (La mappa attraversata dai viaggi: 9,9 % di muro oltre i 10 cm,
      0,1 % di fantasmi, su sette minuti di mappatura invece di venti.)

- [x] I secondi del viaggio, contati (2026-09-12). L'esploratore
      cronometra ogni passaggio del proprio ciclo, quindi i cinque viaggi
      qui sopra si sono potuti aprire senza rifare il giro —
      `private/drives/legtime.py` divide un log alle chiamate di
      `robot.go_to` e attribuisce ogni passaggio. Su 631 s e 111 tappe:

      | | secondi | quota |
      |---|---|---|
      | fermo in piedi | 333 | **52,8 %** |
      | in cammino | 173 | 27,3 % |
      | a girare sul posto | 89 | 14,1 % |
      | tutto il resto | 6 | 1,0 % |

      Non si nasconde nulla. La pianificazione, l'attesa di un fotogramma
      nuovo della mappa, i rifiuti — insieme circa un secondo su cento.
      **Metà del viaggio è l'anatra ferma in piedi**, tre secondi per
      volta, e la sosta esiste per dare al mappatore una finestra immobile.
      I giri sul posto sono 12 su cinque viaggi ma da 7,4 s l'uno, e si
      addensano: un viaggio ne ha persi 37 in cinque giri e ha impiegato
      170 s dove il suo gemello ne impiegava 133.
      Questo riapre la decisione di settembre. La sosta fu tenuta perché
      toglierla costava tappe che non spostavano l'anatra e retromarce —
      con una convinzione a 0,70 m dalla verità, la sosta era anche ciò
      che teneva onesta la posa. Ora la posa sta a 8 cm. `QK_FAST_GOAL=1`
      (sosta ogni quinta tappa su pavimento già mappato) merita di nuovo
      gli stessi cinque viaggi.

- [x] Adesso la sosta può andarsene — un quarto del viaggio in meno
      (2026-09-12, `QK_FAST_GOAL=1`, di nuovo gli stessi cinque viaggi).
      A settembre la sosta doveva restare; ma era con una convinzione a
      0,70 m dalla verità, dove la sosta era anche ciò che teneva onesta
      la posa. Con la barra sulla correzione non deve più pagare quel
      prezzo, e la risposta si ribalta:

      | | con la sosta | sosta ogni quinta tappa |
      |---|---|---|
      | velocità utile, per viaggio | .026 .024 .018 .022 .029 | **.041 .052 .015 .033 .034** |
      | mediana | 0,024 m/s | **0,034 m/s** |
      | tutti e cinque, retta su tempo totale | 0,023 m/s | **0,029 m/s** |
      | secondi per i cinque | 631 | **462** |

      Più veloce su quattro viaggi su cinque. Dove sono finiti i secondi:
      sosta 333 → 51 s, cammino 173 → 223, giri sul posto 89 → 98, e 58 s
      nuovi dentro le tappe stesse — gli impulsi di allineamento e le
      guardie del passo, che la tappa non ha chiesto e che crescono quando
      nessuna sosta ha appena corretto la direzione.
      **Quanto costa.** L'anatra girovaga di più: 2,56 m camminati per
      ogni metro guadagnato contro 1,94. La posa peggiora un poco ma
      tiene — deriva mediana 9,4 cm contro 7,8, al peggio 19,5 contro
      16,6, quindi la sosta ogni quinta tappa fa il suo mestiere. Nessuna
      caduta, nessun rilocalizzarsi.
      **Il viaggio storto.** Uno dei cinque ha impiegato 198 s e camminato
      12,2 m per farne 3,0 — sette giri sul posto da 54,6 s complessivi e
      39,5 s di impulsi di allineamento. (Letto dapprima come un posto
      della casa, perché il lento con la sosta passava di là. La seconda
      coppia qui sotto dice altro: ogni serie di cinque ne ha uno storto,
      in un verso o nell'altro, con l'una o l'altra impostazione.)
      Su cinque campioni e con quel valore anomalo, merita un'altra coppia
      prima di diventare il comportamento normale; l'effetto è più grande
      del rumore fra un giro e l'altro che a settembre nascose il 10 %, ma
      non al punto che una ripetizione sia sprecata.

- [x] Venti viaggi, e la sosta se ne va — `QK_FAST_GOAL` è ora il
      comportamento normale (2026-09-12). Una seconda coppia di serie, una
      per impostazione, per sciogliere il dubbio dei cinque campioni.
      Dieci viaggi per impostazione:

      | | sosta a ogni tappa | sosta ogni quinta |
      |---|---|---|
      | velocità utile, mediana | 0,024 m/s | **0,032 m/s** |
      | media | 0,023 | **0,032** |
      | tutti e venti, retta su tempo totale | 0,022 m/s | **0,028 m/s** |
      | camminato per metro guadagnato | 2,12 | 2,60 |
      | deriva durante i viaggi, mediana | 7,4 cm | 10,8 cm |
      | fermata dalla meta, mediana | 0,14 m | **0,12 m** |

      L'anatra svelta vince in **78 dei 100 accoppiamenti**, e un test di
      permutazione sulla differenza delle medie dà p = 0,016 a una coda —
      quindi non è il rumore fra un giro e l'altro che a settembre nascose
      il 10 %. Ventinove per cento più veloce contando ogni viaggio da
      capo a fondo. La sosta era il 53 % dei secondi di un viaggio e ora è
      l'11 %; il cammino era il 27 % e ora è il 49 %.
      **Acceso di suo** in `explore.rs`, con `QK_FAST_GOAL=0` per
      rimettere la sosta. Solo quando c'è una meta: un lavoro di
      mappatura continua a fermarsi a ogni tappa, che è il suo mestiere.
      **Quanto costa**, e va tenuto d'occhio: l'anatra girovaga una volta
      e mezza tanto, e la posa deriva una volta e mezza tanto (10,8 cm
      contro 7,4 di mediana; al peggio 22,5 contro 23,2, quindi la coda è
      la stessa). La sosta ogni quinta tappa è ciò che regge tutto questo,
      ed è la prima cosa da cambiare se la deriva sale sull'anatra vera,
      il cui sensore è più rumoroso del gemello.
      **Il viaggio storto è sfortuna, non un posto.** Ogni serie di cinque
      ne ha uno che impiega dal doppio al quadruplo e cammina 10-12 m per
      farne 3 — con la sosta e senza, in entrambi i versi
      dell'appartamento. Inseguire quel valore anomalo vale più di un
      altro secondo tolto alla mediana: è il 30-40 % del tempo totale in
      ogni serie.

- [x] Gliel'ho detto a voce, ed è andata (2026-09-12). L'intera catena
      fatta girare insieme per la prima volta da quando la mappa è buona,
      sul gemello: parola di risveglio → VAD → riconoscitore → qwen3:8b
      con il catalogo degli strumenti → robotd → il corpo. L'anatra ha
      mappato per sei minuti, ha imparato `cucina` dove si trovava e
      `salotto` a 3,6 m, e poi le è stato chiesto, a voce:

      > — Dove ti trovi adesso?
      > — Sono nel salotto! Quack!          (`robot.where_am_i`)
      > — Portami in cucina.
      > — Vado in cucina! Quack!            (`robot.go_to {"place":"cucina"}`)

      Lo strumento l'ha scelto da sé, dal nome imparato pochi minuti
      prima, e si è messa in cammino. Lo esegue
      `private/drives/voicedemo.{sh,py}`; `fakevoice.py` fa le veci dei due
      capi per cui su questo Mac non abbiamo server — un riconoscitore in
      dialetto OpenAI che restituisce ciò che il microfono a copione ha
      appena "detto", e una voce che annota le risposte. Tutto ciò che sta
      in mezzo è vero. `voice.py` è quel microfono: zeri a 48 kHz stereo
      e, al momento giusto, la *forma* di qualcuno che parla, che è quanto
      basta alla modalità di risveglio `energy`.
      **Quello che non ha fatto: arrivare.** Ha percorso 3,5 m dei 3,6 ed
      è finita fuori dai 300 s di bilancio dello strumento a 1,70 m dalla
      meta — 68 tappe, il 16 % del tempo a girare sul posto, il 19 % in
      impulsi di allineamento, due stalli e un rifiuto. Il viaggio storto,
      e stavolta è toccato proprio a quello richiesto.
      **E nessuno è stato avvisato.** `go_to` ritorna subito, il modello
      dice "vado" e non guarda più, quindi l'anatra è rimasta a 1,70 m
      dalla cucina senza dire nulla. Riferire la fine di un viaggio — un
      secondo turno, un "ci sono" o un "non sono riuscita a passare" — non
      c'è, ed è la prima cosa che un utente noterebbe.
      **Due correzioni al prodotto, trovate strada facendo.** Alla
      richiesta di andare in cucina il modello ha chiamato dapprima
      `robot.map_explore`: il prompt di sistema parlava solo di ricordare i
      posti, e la descrizione di `go_to` si apriva con "Walk to a place the
      duck knows". Ora il prompt dice che andare in una stanza per nome è
      `go_to` e mai `map_explore`, e la descrizione dello strumento si apre
      con le parole che una persona dice davvero. A un modello da 8
      miliardi di parametri, quello che gira in casa, serve; a uno grande
      no.
      **Due difetti del banco, entrambi miei, entrambi da ricordare.** Una
      frase detta mentre l'anatra parla ancora viene scartata di proposito
      (non c'è cancellazione dell'eco, quindi il microfono sentirebbe la
      propria voce) e il backend svuota ciò che resta — il banco ora
      aspetta il silenzio e ripete se non è stata sentita. E il verdetto
      cercava `tool=robot.go_to` in un registro colorato, con i codici di
      escape proprio lì in mezzo: un viaggio riuscito è stato riferito
      come un rifiuto.

- [x] E l'intera conversazione, da capo a fondo (2026-09-12, dopo aver
      riscaricato il modello — il Mac era stato svuotato e con esso i pesi
      di Ollama, il che aveva trasformato un giro in tre `404`):

      > — Dove ti trovi adesso?
      > — Sono nel salotto.                     (`robot.where_am_i`)
      > — Portami in cucina.
      > — Sono in camino per la cucina.         (`robot.go_to {"place":"cucina"}`)
      > — Ci sei arrivata in cucina?
      > — Sì, sono arrivata in cucina!          (`robot.where_am_i`)

      Tre metri percorsi in circa 110 s, fermandosi a **0,42 m**
      dall'ancora che le era stata insegnata — dentro il raggio di 1,5 m
      del posto, quindi l'ultima risposta non è un vanto ma una lettura.
      Entrambe le risposte sono arrivate dopo una chiamata a uno
      strumento: l'anatra ha guardato prima di parlare.
      Due cose su cui restare onesti. L'italiano è quello di un modello da
      8 miliardi di parametri ("Il mappatura", "Sono in camino"), e la
      promessa dei "circa 30 secondi" è inventata — l'anatra non ha idea
      di quanto duri un viaggio e niente nel catalogo glielo dice. E
      riferisce ancora solo se interrogata: l'arrivo è conoscibile, non
      annunciato.

- [x] Quanto valgono i mobili, e cosa non sono (2026-09-13). Una copia
      spoglia di casa A — stessi muri, stesse porte, stessi pavimenti,
      nemmeno un mobile, 100 % raggiungibile — come controllo, per
      distinguere il girovagare dell'anatra dall'ingombro del mondo. Dodici
      viaggi lì contro nove nella casa arredata, stesso codice:

      | | arredata | spoglia |
      |---|---|---|
      | viaggio mediano | 99 s | **80 s** |
      | velocità utile | 0,031 m/s | **0,040 m/s** |
      | **camminato per metro guadagnato** | **2,06** | **2,13** |
      | viaggio peggiore | 181 s | 131 s |
      | viaggi oltre 150 s | 2 su 9 | **0 su 12** |
      | stalli nel giro intero | 13 | **16** |
      | rifiuti | 72 | 33 |

      Svuotare la casa rende l'anatra un quarto più veloce e toglie i
      disastri — ma **non la fa girovagare di meno**, e non le impedisce di
      bloccarsi. Due numeri chiudono due questioni:
      **Il girovagare è nostro.** 2,13 m camminati per metro guadagnato con
      assolutamente nulla in mezzo, contro 2,06 in una casa piena di
      mobili. Qualunque cosa disegni quegli anelli, non è il mondo.
      **E uno stallo è soprattutto l'andatura, non un urto.** Sedici in una
      casa vuota contro tredici in una arredata. Il dato di prima — tre
      quarti degli stalli entro 35 cm di un mobile — era vero e fuorviante:
      casa A ha mobili quasi dappertutto, e l'anatra si blocca altrettanto
      spesso dove non ce ne sono.
      Quel che i mobili costano davvero sono i rifiuti — 72 contro 33 — e
      la coda lunga, perché uno stallo accanto a un oggetto vero scrive un
      fantasma nei libri, ed è il fantasma a mandare il viaggio dall'altra
      parte della casa.
      Quindi: la casa spoglia è il banco per il lavoro sul seguipercorso,
      dove il rumore ha una sorgente in meno; la casa arredata resta quella
      in cui l'anatra viene giudicata. E il riconoscimento degli oggetti,
      quando verrà, non sarà ciò che la fa camminare dritta — dritta non ci
      cammina nemmeno in una stanza vuota.

- [x] L'orizzonte allungato, e il soffitto trovato (2026-09-13). Mirare
      a un metro lungo il percorso invece che a 0,4 è stato misurato su
      dodici viaggi nella casa vuota contro venti: mediana 86 s contro 80,
      0,036 m/s di velocità utile contro 0,040, 2,44 m camminati per metro
      contro 2,11 (p = 0,84 a una coda — nessun guadagno da nessuna
      parte). Una mira lontana tiene ferma la direzione ma punta
      attraverso gli angoli che il percorso a griglia aggira, e la tappa
      che la segue deve tornare indietro. Rimesso a 0,4;
      `QK_GOAL_LOOKAHEAD_M` lo lascia misurabile. È la terza ricostruzione
      di fila del seguipercorso che non cambia nulla — mira tenuta,
      rotazione proporzionale, orizzonte allungato — quindi la domanda
      successiva doveva essere cosa sappia fare il corpo.
      **Quanto dritto cammina questa papera?**
      `private/drives/straightline.py` guida il corpo ad anello aperto,
      senza mappa e senza mira, dieci secondi per volta con spazio davanti,
      e legge la verità del gemello:

      | | percorso su corda | fuori dalla linea | deriva di imbardata |
      |---|---|---|---|
      | vyaw 0, senza trim | 1,15 · 1,24 · 1,46 | 0,35–0,42 m | +0,7° · **−47,9°** · +31,1° |
      | con il trim 0,08 | 1,23 · 1,24 · 1,24 | 0,04–0,15 m | −7,7° · +4,5° · −5,4° |

      Ne escono due cose. **Il trim non è un vezzo**: senza, l'anatra
      sbanda di trenta-cinquanta gradi in un metro e finisce a 40 cm dalla
      linea che le era stata detta — nessun seguipercorso tiene una retta
      su un corpo così — e quel trim è stato misurato una volta sola, da
      una guida umana, su un gemello. Andrà rimisurato sull'anatra vera, e
      probabilmente dovrà misurarselo da sé.
      **E il pavimento dell'andatura è 1,24.** Con il trim acceso e niente
      davanti, per fare un metro in linea d'aria ne cammina un quarto in
      più: il dondolio è una curva. Quindi un viaggio non potrà mai andare
      oltre gli 0,097 m/s con questa andatura, e i 2,11 m per metro di
      oggi sono 1,24 di andatura e 1,70 di percorso e giri sopra di essa.
      **Non è il corpo a essere lento.**

- [x] La curva di sterzo dell'andatura, misurata e invertita — e ai viaggi
      non importa (2026-09-13). `private/drives/yawcurve.py` percorre la
      scala delle richieste di imbardata e legge la verità del gemello, tre
      prove per punto, ciascuna scartata se il corpo non stava davvero
      camminando (la prima passata misurò un'anatra incastrata in un
      angolo: 0,003 m/s in avanti e "il 13 % di quanto chiesto", che è un
      muro, non un'andatura — l'utente se n'è accorto guardando il
      visualizzatore).

      | chiesto | consegnato, andatura nuda | con il trim 0,08 di quacksat | con trim e guadagni |
      |---|---|---|---|
      | sinistra | 65 % | 82 % | **95 %** |
      | destra | 80 % | 62 % | **101 %** |

      Ne escono due fatti sull'andatura. **Il corpo consegna circa il 70 %
      di una richiesta di rotazione**, su tutta la scala, quindi ogni
      correzione calcolata dal seguipercorso arriva corta. **Ed è
      asimmetrico**: fra destra e sinistra ballano quindici punti, e il
      trim — che esiste per impedire alla papera di sbandare a destra
      quando le si dice di andare dritta — scambia quale lato è debole.
      `GaitConfig` porta `yaw_gain_left`/`yaw_gain_right` dall'inizio,
      documentati e mai riempiti; 1,34 e 1,58 fanno consegnare al corpo
      quanto gli si chiede, verificato con la stessa passata. Il comando
      corretto ora è limitato a 0,9 rad/s, oltre i quali la curva è piatta
      e rallenta soltanto il passo (0,124 m/s a 0,15, 0,101 a 0,9).
      **E i viaggi non si muovono.** Otto viaggi con i guadagni contro
      venti senza, nella casa vuota: 84 s contro 80, 0,037 m/s di velocità
      utile contro 0,040, 2,15 m camminati per metro contro 2,11
      (p = 0,73). L'errore di direzione a inizio tappa resta di 30° alla
      mediana. Le correzioni ora arrivano intere, e l'errore si ricrea lo
      stesso — quindi non era la consegna.
      I guadagni restano: un corpo che fa quello che gli si dice va tenuto
      comunque, e sull'anatra vera questa curva andrà rimisurata da capo (è
      il primo lavoro di dicembre).

- [ ] **Dove sta davvero il girovagare**, ora che il seguipercorso è stato
      ricostruito quattro volte per nulla (mira tenuta, rotazione
      proporzionale, orizzonte allungato, guadagni di rotazione calibrati —
      tutti nulli). La distanza camminata si scompone, nella casa vuota:

      | | fattore |
      |---|---|
      | la casa stessa: cammino più corto che i muri consentono | 1,19 |
      | la rotta del pianificatore rispetto a quel minimo | 1,20 |
      | il dondolio dell'andatura, misurato ad anello aperto | 1,24 |
      | quel che resta al seguipercorso | 1,19 |
      | **misurato, camminato per metro guadagnato** | **2,11** |

      La quota del seguipercorso è la più piccola delle tre modificabili, e
      quattro tentativi non l'hanno spostata. **La rotta è il margine più
      grande**: il pianificatore consegna 1,43 volte la linea retta dove la
      casa ne consentirebbe 1,19, e quel 20 % sono le scalinate della
      griglia e i buchi di una mappa costruita da un'anatra che si ferma a
      guardare. È lì che si va adesso — non su un altro controllore.

- [x] Pavimento ignoto a prezzo ridotto: nullo (2026-09-13). Il
      pianificatore ha sempre attraversato le celle ignote a tre volte il
      costo del pavimento noto (`COST_UNKNOWN` 30 contro `COST_FREE` 10),
      il che in una casa mappata attraverso un cuneo di 45° basta a mandare
      l'anatra a fare il giro largo attorno a un varco che semplicemente
      non ha mai guardato. A 13, su otto viaggi nella casa vuota contro
      ventotto: velocità utile media 0,0434 m/s contro 0,0430, e **un
      viaggio con l'ignoto a buon mercato batte uno con l'ignoto caro in
      esattamente 50 accoppiamenti su 100**. Le mediane lusingano (74 s
      contro 84, 1,88 m camminati per metro contro 2,14) e gli
      accoppiamenti dicono che è il campione piccolo a parlare. Anche la
      rotta consegnata alla partenza si è mossa appena: 1,43× contro 1,46×.
      Lasciato a 30; `QK_COST_UNKNOWN` lo teneva misurabile (tolta il 2026-09-30).

- [ ] **Cosa offre maploc che non abbiamo mai usato** (scansione
      2026-09-13). La superficie del daemon è piccola — `enabled`, `mode`,
      `map_path`, `wipe_on_boot`, `search_sweep`, `record_dir` — e solo
      `mode` è su un valore mai provato (`stop_and_scan`; `continuous`
      integra mentre cammina, ed è il prossimo esperimento). `search_sweep`
      è già acceso, ed è ciò che rende una sosta un composito di ~150°
      invece del cuneo da 45° dove capita che guardi la testa.
      Tre moduli dentro la libreria non sono collegati a nulla:
      **`planner.rs`** — lo stesso A*, ma con semplificazione greedy a
      linea di vista dentro il pianificatore, "così l'anatra non riceve uno
      zig-zag rumoroso dall'espansione a otto vicini". Il nostro il percorso
      non lo liscia mai; liscia la mira, a valle.
      **`follower.rs`** — gira-poi-vai con isteresi: entra in "vai" sotto
      0,25 rad di errore di direzione, ne esce sopra 0,45, velocità in
      avanti scalata per `cos(errore)`. Il commento dice il perché:
      *"un'andatura bipede oscilla in imbardata a ogni passo; una soglia
      sola faceva partire e fermare il moto in avanti attorno a quella."* È
      l'ondeggiare su cui questo elenco ha passato una giornata, nominato e
      risolto da chi ha scritto l'andatura. Non è adottabile alla lettera —
      comanda `vx = 0` mentre gira, e questa andatura da ferma non gira
      (0,2°/s, misurato) — ma l'isteresi e il coseno sono esattamente ciò
      che manca al nostro seguipercorso, che fa sempre archi.
      **`mcl.rs`** — un filtro particellare che si rilocalizza su una
      mappa salvata, restringendo una nuvola di pose in pochi secondi. Il
      nostro ramo usa invece il `relocalize.rs` a forza bruta, e il
      risveglio esplora per minuti prima di poter chiedere. Vale la pena
      provarlo al risveglio.

- [x] La mappatura continua, fino in fondo (2026-09-13). La modalità che
      inchiostra ogni fotogramma mentre cammina, provata perché l'utente
      ha chiesto come mai un'anatra che viaggia non riempie mai gli ignoti
      — in stop-and-scan non può, perché la mappa prende solo ciò che vede
      da ferma.

      | continuous, casa vuota | n | mediana | m/s medio | camminato/m | vince | mappe, % muro oltre 10 cm |
      |---|---|---|---|---|---|---|
      | com'è, con le soste | 25 | 71 s | 0,0430 | 2,09 | 59/100 | 1,1 · 1,3 · 2,5 · 16,6 · 6,9 · 5,7 |
      | senza soste (`QK_MAP_STAND_S=0`, tolta il 2026-09-30) | — | — | — | — | — | **posizione persa dopo due minuti** |
      | corretta in cammino (`continuous_correct_s`) | 4 | 64 s | 0,0485 | 1,92 | 57/100 | **12,0 · 23,2** |

      **Cosa fa bene.** I viaggi aggiungono mappa: +2.335 e +4.494 celle
      conosciute ogni cinque viaggi, dove lo stop-and-scan ne aggiunge
      zero. Gli stalli calano (9 contro 16), la rotta si accorcia (1,41×
      contro 1,46×), e vince 59 accoppiamenti su 100 in velocità — l'unico
      vantaggio sullo stop-and-scan liscio che una modalità abbia mostrato.
      **Cosa ha che non va, letto in `mapper.rs`.** `frame()` inchiostra e
      ritorna; la correzione della posa vive dentro il percorso della
      finestra immobile e non viene mai chiamata. Continuous è odometria
      più chiusure d'anello finché il robot cammina. La sua deriva è 17,7
      cm di mediana nel giro peggiore contro 9 dello stop-and-scan, 32 cm
      di picco, e la mappa di quel giro è fuori posto al 16,6 %. Tolte le
      soste — che in questa modalità non inchiostrano nulla — il cane da
      guardia del robot dichiara persa la posizione dopo due minuti: la
      sosta rallentava l'emorragia, non la fermava.
      **La cura che abbiamo provato, e perché ha peggiorato.** Una finestra
      scorrevole — i fotogrammi dell'ultimo secondo, composti ciascuno alla
      propria posa, senza voto (il voto svuota una finestra in movimento:
      il primo tentativo ha corretto la posa zero volte) — confrontata con
      la mappa ogni secondo con le stesse barre di una finestra da ferma.
      Scatta: 97 correzioni su 771 tentativi in un giro, residui
      0,069 → 0,015. E le mappe sono le peggiori della giornata, 12,0 % e
      23,2 %, con la deriva di un giro a 51 cm di picco. Continuous
      inchiostra ogni fotogramma subito, quindi una correzione verso un
      pezzo di mappa sbagliato viene inchiostrata prima che qualcosa possa
      smentirla — la retroazione positiva che la barra assoluta esiste per
      fermare, senza più una finestra che la fermi. Manopola lasciata a
      zero. Una correzione che potesse funzionare qui tratterrebbe
      l'inchiostro finché la posa non è confermata, che è un altro
      mappatore e una domanda di progetto per Pollen.
      **Verdetto: spenta.** `MAPLOC_MODE` resta `stop_and_scan`.
      **Una ritrattazione.** La casella "continuous con la spazzata"
      (sweep1, sweep2 — 44/100, mappe 6,9 e 5,7 %) **non aveva la
      spazzata**. Il lanciatore del gemello copia `target/debug/robotd` e
      le compilazioni della serata erano `--release`; il binario in uso
      aveva due giorni. Quella casella è quindi una ripetizione
      accidentale di continuous liscio, e i suoi numeri stanno nella
      tabella sopra come tali. La spazzata in continuous non è provata. (Il
      binario del lanciatore ora si verifica con `strings` dopo ogni
      compilazione; la trappola è in memoria.)
      **E la testa in continuous non pana mai** — `search_sweep` è
      condizionata allo stop-and-scan nel ciclo di robotd — ed è per questo
      che quella modalità mappa più celle e copre meno superficie di muro
      (41 % contro 47 %). La toppa che la fa spazzare in entrambe le
      modalità, e più stretta in cammino, è nel fork, non misurata.

- [x] La corsia campionata per intero: la prima modifica al seguipercorso
      che ha pagato (2026-09-14). `lane_clear` controllava tre binari — il
      centro e i due bordi del corpo — ogni mezza cella lungo la direzione;
      con celle da 5 cm e 16 cm di semilarghezza restavano 8 cm per lato
      che nessun binario toccava, e una cella di muro lì, larga quanto una
      gamba di tavolo o uno stipite, passava per libera. Ora campiona ogni
      mezza cella anche di traverso. Inchiodato da una prova che mette una
      cella di muro in quel buco e mostra i binari mancarla; una revisione
      avversaria (quattro lenti, ogni rilievo riletto da un confutatore)
      non ha trovato difetti di funzionamento.
      Misurato dove vivono gli urti, la casa arredata, bracci alternati
      giro per giro:

      | casa arredata | n | mediana | m/s medio | camminato/m | stalli per 100 tappe | ai mobili | rifiuti spazio | giri sul posto | **vince sui binari** |
      |---|---|---|---|---|---|---|---|---|---|
      | tre binari | 8 | 118 s | 0,029 | 2,58 | 7,1 | 8 | 2 | 23 | — |
      | **larghezza piena** | 9 | **78 s** | **0,039** | **2,21** | **4,8** | 6 | **0** | **13** | **74/100** |

      Un terzo di stalli in meno, i giri sul posto quasi dimezzati, nessun
      rifiuto per mancanza di spazio, e 74 accoppiamenti su 100 — dove
      quattro modifiche al seguipercorso prima di questa ne vincevano
      45-49. Il meccanismo, a lettura: una tappa che partiva verso uno
      stipite che la mappa aveva ma i binari non vedevano ora parte
      altrove, e lo stallo, la retromarcia e il giro che seguivano non
      avvengono. (Due serie precedenti a larghezza piena erano nulle — ogni
      meta rifiutata con "già in cammino" — perché la sonda di
      raggiungibilità del banco lasciava acceso il proprio go_to; ora
      aspetta.)
      `QK_LANE_RAILS=3` teneva i binari misurabili (tolta il 2026-09-30). Non misurato: la stessa
      modifica nella casa vuota, dove c'è poco contro cui urtare.

- [x] Impegnarsi sulla mira — gira-poi-vai con isteresi, adattato dal
      `follower.rs` inutilizzato di maploc — misurato e bocciato
      (2026-09-14). Un pannello di giudici (tre progetti indipendenti, tre
      giudici) l'ha scelto e ne ha scritto prima le previsioni; il gemello
      le ha poi rifiutate quasi tutte. Casa vuota, quattro serie per
      braccio, alternate:

      | | vecchio seguipercorso | impegno sulla mira | previsto |
      |---|---|---|---|
      | viaggi | 13 | 17 | |
      | mediana | 67 s | 90 s | ≤ 72 s |
      | m/s medio | 0,046 | 0,034 | ≥ 0,048 |
      | camminato per metro | 1,80 | 2,51 | ≤ 1,92 |
      | stalli | 14 | 33 | |
      | giri sul posto | 6 | 18 | invariati |
      | tappe "vai" | — | 28 % | ≥ 60 % |
      | errore di direzione, tutte le tappe | 32° | 35° | ≤ 22° |
      | cambi di segno fra tappe "vai" | — | 44 % | ≤ 15 % |
      | **vince sul vecchio** | — | **28/100** | ≥ 60 |

      Il perché, letto nei numeri: la porta d'ingresso è la banda morta,
      0,25 rad, e un corpo che comincia ogni piano a 30° di errore quasi
      mai la supera — così l'anatra ha vissuto nelle tappe di rotazione,
      che sono le curve e gli archi a tempo, e ha girato sul posto tre volte
      tanto. La banda dritta più larga del vecchio seguipercorso (0,35 rad)
      e la sua disponibilità a camminare anche un po' storta facevano più di
      quanto sembrasse.
      Tenuto dietro `QK_COMMIT=1`, spento. Del lavoro del pannello resta
      l'osservazione che la mira tenuta del 2026-09-12 non è mai stata
      tenuta (un punto del percorso 0,15 m più avanti spunta ogni 0,18 m
      camminati), annotata su quella voce.

- [x] MCL al risveglio: collegato, misurato al banco, spento
      (2026-09-14). `maploc/src/mcl.rs` — il filtro particellare che la
      sua stessa intestazione dice "il runtime collega sotto
      pending_relocalize" — non era collegato a nulla. Da un flusso di
      lettura e progetto (tre lettori, due progettisti, un confutatore
      ciascuno) sono usciti due progetti; entrambi confutati su dettagli, ed
      entrambi i confutatori hanno confermato gli stessi fatti: nessuna
      porta sul movimento propria, una soglia di muro diversa da quella del
      mappatore (200 contro 150), e una verosimiglianza che valutava i
      raggi finiti in celle *non mappate* come se la mappa fosse completa —
      il che trascina la nuvola verso ciò che è mappato.
      Costruito il più piccolo dei due, dentro il mappatore: su una mappa
      ripresa il filtro viene seminato (un quinto attorno alla posa
      salvata), alimentato con ogni fotogramma e ogni tick di odometria
      mentre è persa — in cammino o da ferma, che la ricerca a finestre
      immobili non può usare — e quando si blocca e il corpo ha spazzato
      0,8 rad e percorso 0,10 m, la sua posa entra in `pending_reloc` come
      qualunque candidato della forza bruta, perché la finestra immobile
      successiva la giudichi. Le celle non mappate ora valgono 0,20 fisso
      e restano fuori dal residuo del blocco. `MAPLOC_MCL=1` (tolta il 2026-09-30); `_N`, `_YAW`,
      `_TRAVEL`, `_RESID` per esplorare.
      Al banco di riproduzione, due registrazioni accese sulla mappa
      salvata del giro 71:

      | registrazione | ricerca | rilocalizzata a | giusta? (vs verità, 30 s dopo) | persa di nuovo | verità finale |
      |---|---|---|---|---|---|
      | 1788872069 | forza bruta | 252,6 s | **sì** — 0,01 | — | 0,036 |
      | 1788872069 | **MCL** | **35,9 s** | **no** — 0,36 · 0,29 · 0,25, imbardata sbagliata di 58° | a 54,7 s; la forza bruta ripara a 240,6 s | 0,044 |
      | 1788929139 | forza bruta | 220,4 s | così così — 0,20 · 0,16 | — | 0,357 |
      | 1788929139 | **MCL** | **38,6 s** | così così — 0,12 · 0,18 · 0,12 · 0,20 | — | **0,118** |

      Sei volte più veloce al verdetto, e un verdetto su due sbagliato: un
      blocco con l'imbardata fuori di 58° che la finestra immobile ha
      confermato (residuo 0,036, sotto la barra) e il cane da guardia ha
      colto diciannove secondi dopo. Le porte non aiutano — la scansione su
      imbardata 0,8/1,5 rad, percorso 0,10/0,30 m e residuo 0,05/0,08 non
      ha cambiato nulla, perché a 36 s il corpo le ha superate tutte e il
      blocco era lì ad aspettare. L'alias è del filtro, e la cura è quella
      che entrambi i confutatori hanno nominato: una prova di unicità prima
      di proporre — valutare la posa bloccata e il miglior bacino rivale
      con il matcher a forza bruta, e proporre solo se il rivale è peggiore
      dello stesso 0,6 che la forza bruta pretende da sé. Non costruita;
      spento finché non lo è. (Il vecchio banco del risveglio,
      onmap-1788872069.txt, si rilocalizzava a 24,1 s con il codice di quel
      giorno; la forza bruta di oggi ci mette 252 s sulla stessa
      registrazione — la barra sulla correzione del 2026-09-12 rifiuta ciò
      che quel giorno accettava. Annotato, non inseguito.)

- [x] MCL al risveglio, con la prova di unicità: mai sbagliato al banco,
      una volta migliore, non più sei volte più veloce (2026-09-14). Prima
      che il blocco del filtro venga proposto, la posa bloccata viene
      valutata sull'ultimo composito da fermo e alla ricerca a forza bruta
      si chiede il miglior bacino altrove (oltre 0,40 m o 35°); il blocco
      è proposto solo se batte quel rivale con il rapporto che la forza
      bruta pretende da sé (`uniqueness_ratio` 0,6) e con abbastanza raggi
      giudicati, altrimenti la nuvola viene riseminata per metà attorno a
      esso e va avanti.

      | registrazione | ricerca | rilocalizzata a | giusta? | verità finale |
      |---|---|---|---|---|
      | 1788872069 | forza bruta | 252,6 s | sì (0,01) | 0,036 |
      | 1788872069 | MCL, senza prova | 35,9 s | **no** (0,36), persa a 54,7 s | 0,044 |
      | 1788872069 | **MCL + unicità** | 252,6 s | sì (0,01) — l'alias rifiutato, il verdetto è della forza bruta | 0,036 |
      | 1788929139 | forza bruta | 220,4 s | così così (0,20 · 0,16) | 0,357 |
      | 1788929139 | MCL, senza prova | 38,6 s | così così (0,12 · 0,18) | 0,118 |
      | 1788929139 | **MCL + unicità** | **174,4 s** | **sì (0,06 · 0,03 · 0,07)** | **0,013** |

      La prova fa ciò per cui è nata: il blocco fuori di 58° sulla prima
      registrazione non arriva mai alla finestra, e sulla seconda la
      proposta del filtro a 174 s è quella giusta dove quella della forza
      bruta a 220 s era fuori di un quarto di metro — il giro finisce a
      0,013 m dalla verità contro 0,357. Quel che se n'è andato è la
      velocità: un blocco che superi la prova ha bisogno di un composito
      che la forza bruta possa giudicare, e quelli vengono solo dalle
      finestre immobili, quindi il filtro non può più battere le finestre
      al verdetto di minuti; le batte al verdetto *giusto*. Due
      registrazioni sono due; su questa evidenza è sicuro e talvolta
      migliore, e resta dietro `MAPLOC_MCL=1` (tolta il 2026-09-30) finché il gemello non ci si
      sarà risvegliato sopra una dozzina di volte.

- [x] La prova di unicità, corretta dalla revisione: giusta su
      entrambe, tre volte più veloce della forza bruta (2026-09-14). La
      revisione avversaria della prima prova ha fatto passare una lente
      sola prima del limite di sessione, e quella lente ha trovato tre
      difetti che reggevano sul codice: il blocco veniva giudicato alla
      posa *attuale* del filtro contro un composito misurato all'ultima
      sosta, senza riportarlo indietro; `own` e il rivale erano valutati
      con metriche diverse (`score_pose`, solo gli estremi osservati,
      contro `score_offsets`, ogni raggio), quindi il rapporto non era la
      prova della forza bruta; e un blocco rifiutato veniva riseminato
      attorno alla posa rifiutata, dove si ribloccava in 25 fotogrammi e
      incontrava di nuovo la stessa finestra. Tutti e tre corretti: il
      blocco viene riportato alla posa della finestra e proposto come
      candidato a quella finestra; `own` è il bacino che la ricerca a
      forza bruta trova al blocco e il rivale il miglior bacino altrove,
      stessi numeri da entrambe le parti; un rifiuto semina la nuvola sui
      bacini rivali e fa ripartire le porte sul movimento; un giudizio per
      finestra; una finestra magra non è un verdetto.

      | registrazione | forza bruta | prima prova | **prova corretta** |
      |---|---|---|---|
      | 1788872069 | 252,6 s, giusta, finale 0,036 | 252,6 s, giusta | **73,3 s, giusta (0,01–0,05), finale 0,009** |
      | 1788929139 | 220,4 s, un quarto di metro fuori, finale 0,357 | 174,4 s, giusta | **72,6 s, giusta (0,03–0,05), finale 0,020** |

      Nessun alias, nessuna perdita, e un verdetto in 73 s dove la forza
      bruta ne impiega 220–253. Sempre due registrazioni e sempre
      `MAPLOC_MCL=1` (tolta il 2026-09-30); la prova di risveglio sul gemello — una dozzina di
      risvegli sulla mappa salvata, con `duckwatch.py` a leggere il momento
      in cui dice casa — è ciò che la renderebbe predefinita.

- [x] Dodici risvegli sulla mappa salvata, e cosa ha detto il gemello
      (2026-09-14). Sei posizioni di partenza in sei stanze della casa
      arredata, ciascuna una volta con il filtro particellare e una senza;
      il risveglio sta fermo e gira fino a 240 s, poi cancella ed esplora;
      420 s in tutto. Giudicati dalla convinzione dell'anatra contro la
      verità nel momento in cui dice casa. (Prima è stato necessario
      correggere il giro: `vyaw` da solo non fa girare questa andatura, e
      una sosta di quattro secondi non ha mai lasciato chiudere una
      finestra — vedi il commit del risveglio. Il primo risveglio dopo la
      correzione è tornato a casa in 126 s a 0,15 m.)

      | partenza | senza filtro | con filtro |
      |---|---|---|
      | cucina | 117 s, **4,89 m, 174°** | 132 s, 0,10 m, 2° |
      | soggiorno | 6 s, **2,17 m, 180°** | 6 s, **2,17 m, 180°** |
      | corridoio | 111 s, 0,05 m, 1° | 111 s, 0,13 m, 4° |
      | studio | 138 s, **1,76 m, 179°** | mai |
      | camera | 12 s, **3,85 m, 138°** | 89 s, **5,90 m, 89°** |
      | bagno | mai | mai |
      | **giuste / sbagliate / mai** | **1 / 4 / 1** | **2 / 2 / 2** |

      **Sei conferme su nove sono sbagliate.** Il percorso del risveglio
      conferma immagini speculari, e in entrambi i bracci, perché le
      proposte del filtro sono state respinte ogni volta dalla prova di
      unicità (5 su 6, 11 su 11, 21 su 21 blocchi) e le conferme sono
      venute dalla ricerca a finestre immobili, che gira comunque. Due
      generi di sbaglio: i rettangoli ripetuti della casa confermati a 180°
      dopo un minuto o due di giri (cucina, studio); e la *posa salvata*
      confermata in sei secondi quando l'anatra era stata portata in
      un'altra stanza (soggiorno, camera) — una finestra che concorda con
      la mappa alla posa in cui la sessione era finita, e un'anatra accesa
      dall'altra parte della casa crede di essere dove era stata spenta.
      Quindi la ricerca al risveglio su questa evidenza non aiuta e non
      nuoce — non ha proposto nulla di sbagliato, e nulla di giusto — e il
      difetto che doveva curare è più profondo del filtro: la conferma a
      finestre immobili accetta da sé gli alias al risveglio, il seme
      morbido più di tutto. La prova di unicità che ora vincola il blocco
      del filtro è ciò che manca a quelle conferme, e applicarla a loro è la
      prossima cosa da provare. Fino ad allora il risveglio non è
      affidabile dopo un trasporto, che è il caso per cui esiste.
      `MAPLOC_MCL` (tolta il 2026-09-30) resta a richiesta.

- [x] Dodici risvegli, terza tornata: gli alias da sei secondi sono
      spariti, quelli del filtro no (2026-09-14). Prima sono entrate tre
      correzioni al risveglio, ciascuna trovata da un risveglio fallito: il
      giro è un colpo di gamba (`vyaw` da solo non fa girare questa
      andatura), la sosta è di sei secondi (quattro non lasciavano mai
      chiudere una finestra), e un giro rifiutato indietreggia invece di
      essere ritentato contro un letto. E il "a casa in sei secondi" della
      tornata precedente non era affatto un alias: il risveglio leggeva il
      fotogramma della mappa nello stesso secondo in cui la caricava, e
      quel fotogramma — della mappa appena buttata — diceva ancora
      `tracking`. Ora crede solo a un fotogramma più nuovo di quello con
      cui è partito.

      | partenza | forza bruta | filtro particellare |
      |---|---|---|
      | cucina | 195 s, **4,94 m** | 48 s, **3,65 m, 91°** |
      | soggiorno | 114 s, 0,08 m, 3° ✓ | 66 s, 0,38 m, **168°** |
      | corridoio | 111 s, 0,09 m, 1° ✓ | 33 s, **3,11 m, 172°** |
      | studio | 153 s, **1,71 m** | 132 s, **4,66 m, 179°** |
      | camera | caduta a 3 s (la caduta all'abilitazione del gemello) | 180 s, 0,32 m, 0° ✓ |
      | bagno | mai | mai |
      | **giuste / sbagliate / mai** | **2 / 2 / 1** | **1 / 4 / 1** |

      Con il filtro il risveglio è più veloce e più sbagliato: quattro
      alias su cinque, a 33–132 s, quasi tutti a 180°. Nella prima tornata
      i suoi blocchi venivano respinti ogni volta; ora, riseminato sui
      rivali e con le porte ripartite, insiste finché non arriva una
      finestra su cui l'alias *è* l'incastro unico — in una cucina di
      rettangoli quella finestra esiste anche per l'immagine speculare — e
      la finestra successiva, girata sul posto a un metro di distanza,
      concorda. Il banco a due registrazioni aveva detto l'opposto perché
      lì l'anatra esplorava: le sue finestre venivano da metri di distanza,
      ed è questo che distingue un alias dalla verità. **L'unicità su una
      finestra non è evidenza; il percorso fra una finestra e l'altra lo
      è.** Il ramo a più ipotesi lo dice già (due finestre e 1,5 m), e un
      risveglio che gira sul posto non ci arriva mai.
      `MAPLOC_MCL` (tolta il 2026-09-30) resta spento. La prossima modifica al risveglio non è
      un'altra rete: è far camminare l'anatra — qualche giro, poi tappe
      brevi sorvegliate — e rifiutare qualunque conferma al risveglio
      senza mezzo metro di percorso fra la finestra che ha nominato una
      posa e quella che la conferma.

- [x] Perché il bagno non torna "mai" a casa, e l'ufficio ci torna
      sbagliato (2026-09-14, l'ipotesi dell'utente: il bagno non è mai
      stato mappato). Giusto. Sulla mappa salvata contro cui sono stati
      giudicati i risvegli, il 92% delle celle di pavimento del bagno è
      ancora ignoto, e il 70% di quelle dell'ufficio; cucina, soggiorno e
      corridoio sono mappati per intero. Una papera che si sveglia in
      bagno vede muri che la mappa non ha mai disegnato, quindi nessun
      bacino combacia e la ricerca consuma i suoi quattro minuti; una che
      si sveglia in ufficio vede una stanza disegnata per un terzo, e il
      miglior incastro sta altrove. Due righe "mai/sbagliato" delle
      tabelle qui sopra sono quindi copertura, non riconoscimento, e il
      rimedio sta nel giro, non nel matcher: mappare le stanze prima di
      chiedere di esservi riconosciuti. La serie dei risvegli resta com'è
      (le altre quattro stanze sono la prova), e la prossima mappa per un
      banco di risvegli si prende dopo un giro che entra in ogni stanza.

- [x] velstand, l'andatura di main dal set di policy v5, misurata contro
      alpha (2026-09-14, dopo il merge; la regola dell'utente per oggi:
      le tarature si fanno in una stanza grande e vuota, altrimenti la
      prova misura i mobili). `velstand.onnx` di upstream è una rete sola
      che cammina su un twist e sta ferma a comando zero
      (`stand = "none"`); alpha è la coppia da cui viene ogni numero
      finora. Il lanciatore del gemello prende `GAIT=alpha|velstand`; i
      set di policy sono parcheggiati in `private/` perché main non li
      distribuisce più. Una scena nuova, `arena.xml` — una stanza vuota
      di 12 × 12 m — sostituisce gli appartamenti per le tarature: nel
      flat le spazzate scartavano prove contro i muri, nell'arena ogni
      prova è stata tenuta.

      | arena, anello aperto | alpha (trim 0.08) | velstand (grezza) |
      |---|---|---|
      | dritto, 10 s: percorso | 1.50 m (0.150 m/s) | 1.29 m (0.129 m/s) |
      | percorso su corda | 1.23 | 1.23–1.34 |
      | deriva di imbardata in 10 s | −20° … +17° | −42° … −78° (destra) |
      | bias a richiesta zero | ≈ −0.05 rad/s | **−0.13 rad/s** |
      | guadagno grezzo sinistra / destra | — | 0.66 / 0.46 |
      | girarsi da ferma sul posto | 1.0° / 1.5° in 5 s | 0.6° / 0.5° in 5 s |
      | dopo un calcio di 1 s, vx 0 vyaw ±0.7 | +103° / −160° in 5 s | +99° / −148° in 5 s |

      Le leggi dell'andatura sopravvivono quindi alla rete nuova: non si
      gira da ferma, calcio e poi rotazione, una deriva a destra da
      compensare — solo di più. La taratura propria di velstand, fittata
      dalla curva grezza e corretta una volta: **trim 0.16, guadagni 1.63
      sinistra / 1.58 destra**, che la spazzata restituisce poi al 104 % /
      102 % del chiesto, ogni prova tenuta
      (`private/drives/quacksat-velstand.toml`). Quella di alpha, per il
      verbale nella stessa arena: 98 % / 98 %.
      Una cosa che la taratura ha fatto emergere per entrambe: **il
      limite 0.9 sull'imbardata non è il soffitto.** La curva grezza di
      alpha si appiattiva a 0.9 chiesto, ma coi guadagni continua a salire
      (chiesto 0.9 → 0.81 / 1.00 ottenuto), e velstand arriva a 0.9 rad/s
      ottenuti con 1.63 inviato — al prezzo della velocità in avanti
      (0.08 m/s in cima). Il limite ora è `[gait] yaw_max` (default 0.9,
      invariato per alpha; 1.7 nel file di velstand). Se i viaggi vogliano
      quel giro in più è una misura a parte.
      **La prima serie è stata nulla, e il motivo è di upstream:** su
      velstand maploc non ha mai visto la papera ferma — `still=false
      moving=true window_frames=0` per tutto il giro, l'esploratore ha
      chiuso con "0 finestre" e nessuna cella inchiostrata. Il `moving` di
      robotd è `busy || label == "walk"`, e senza rete di stazione
      l'etichetta è `walk` anche da ferma. Corretto nel worktree
      (`Step::walking`: l'etichetta quando esiste una rete di stazione, la
      soglia di stazione quando non esiste — `7329594`); lo stesso flag
      alimenta `safeToRestart`, che avrebbe detto all'updater "sta
      camminando" per sempre. Scritto in `docs/study/upstream-asks.md`
      §6a. Dopo la correzione una spazzata da ferma chiude di nuovo le
      finestre (`kept=171 windows=4` in dieci secondi).
      **Viaggi, e il verdetto: velstand resta spenta** (`vel1 → alp1 →
      vel2 → alp2`, poi `vel3`, flat arredato, alternate):

      | | alpha (alp1, alp2) | velstand (vel1, vel2, vel3) |
      |---|---|---|
      | serie completate | 2 su 2 | **1 su 3** — vel2 e vel3 sono cadute in un giro nei primi minuti e non si sono più rialzate |
      | tempo di viaggio, mediana | 94 s | 113 s |
      | guadagnato | 0,033 m/s | 0,031 m/s |
      | percorso / dritto | 2,62 | 1,95 |
      | stalli (8 / 4 viaggi) | 17 | 3 |
      | costo di rotta | 1,46× | 1,52× |
      | deriva di posa, mediana / max | 0,12 / 0,29 m · 0,06 / 0,20 m | 0,05 / 0,12 m |
      | muri entro 10 cm | 39 % · 43 % | 35 % |
      | **batte la baseline** | — | **50 / 100** |

      Nell'unica serie finita velstand cammina più dritta e stalla meno,
      ed è più lenta per questo — una moneta, 50/100, come i numeri
      dell'arena prevedevano (0,129 contro 0,150 m/s in dritto, meno da
      guadagnare da un inseguitore che già vaga 1,95 per 1). Quello che
      decide sono le altre due serie: **con `stand = "none"` non c'è
      niente che rialzi la papera.** La rete di stazione di alpha è ciò
      che raddrizza un gemello caduto (il "non si è rialzata"
      dell'esploratore è un'attesa esattamente di quello); velstand non
      ha una rete simile, il `limp_fall` di upstream riconsegna a una rete
      di stazione e per questo è spento di default per lei, e una papera
      velstand caduta resta dove cade — il frame finale dice `seated:
      true` e ogni viaggio è rifiutato. Due serie su tre perse così non
      sono un'andatura da lasciare sola in una casa.
      Tenuti: il braccio `GAIT` sul lanciatore, il file di taratura
      velstand, l'arena, il knob `yaw_max` (default invariato) e la
      correzione a robotd — quella è giusta qualunque rete cammini. Alpha
      resta l'andatura; da rivedere quando upstream darà a velstand un
      modo di rialzarsi (una skill di rialzo, o `limp_fall` con un
      bersaglio di stazione).
      Fatto (2026-09-30): misurato, 9309af2.

- [x] Camminare prima di credere (2026-09-14, sera). Tre pezzi, poi una
      tornata di sei risvegli contro la tornata tre.
      **Il mapper** (`9e54857`): il "travel" di un'ipotesi è la corda da
      dove è stata vista la prima volta, non il percorso — una papera che
      gira sul posto deriva un decimetro a calcio, dodici calci
      "camminavano" 1,5 m dentro un cerchio di 30 cm, ed è così che
      l'immagine speculare veniva confermata. Al boot un candidato è
      confermato solo dopo 0,5 m fra nomina e conferma
      (`MAPLOC_CONFIRM_TRAVEL`), in attesa nel frattempo. Test in una
      stanza con una mensola: sedici calci non confermano mai, le gambe
      attraverso la stanza portano a casa sulla verità.
      **L'homecoming** (`f8afb08`): tre calci di giro, poi due gambe da
      3 s per ogni giro, tutte sotto le guardie di `map_step`; un passo
      rifiutato indietreggia, poi gira. La guardia del sensore funziona
      prima che la mappa garantisca (voleva una posa tracciata; su una
      mappa salvata non c'è).
      **E la scoperta del giorno** (`2d797ba`): al primo risveglio con le
      gambe, ogni gamba era rifiutata da "qualcosa a 0,37 m avanti" —
      anche nella casa vuota, in ogni direzione. Un frame ToF reale
      proiettato con la cinematica metteva ogni ritorno di pavimento delle
      righe vicine 7–20 cm *sopra* il pavimento. `robot.state.head` è la
      testa *comandata* (gli offset della spazzata), e il cliff watch
      proiettava con quella da quando esiste; la policy di cammino tiene
      collo e testa inclinati in giù di 0,23 / 0,46 rad. Quindi il
      pavimento era un ostacolo a 0,37 m nella direzione della spazzata.
      L'esploratore non ci inciampava solo perché le sue gambe sono
      ≤1,5 s (bisogno ≈0,35 m < 0,37) — che è anche il motivo per cui sono
      1,5 s — e il rilevatore di buchi portava la stessa inclinazione. La
      testa ora viene dai `joints` misurati. Dopo il fix: ostacolo più
      vicino 1,37 m (il muro vero), gamba da 3 s accettata.
      **Ogni numero dell'esploratore prima di questo porta quel
      fantasma**: i viaggi, la lunghezza della gamba, gli "ostacoli
      fantasma" di tipo A — da rimisurare prima di fidarsi di un vecchio
      verdetto.

      | spawn | tornata 3 (giri sul posto) | tornata 4 (camminando) |
      |---|---|---|
      | cucina | 195 s, **4,94 m** ✗ | 195 s, 0,21 m, 1° ✓ |
      | soggiorno | 114 s, 0,08 m ✓ | 153 s, 0,84 m, 33° ~ |
      | corridoio | 111 s, 0,09 m ✓ | 156 s, 0,44 m, **123°** ✗ |
      | ufficio | 153 s, **1,71 m** ✗ | 168 s, **1,46 m, 179°** ✗ |
      | camera | caduta | mai (nessun candidato in 7 min, 13 gambe su 21 rifiutate dal letto) |
      | bagno | mai | mai |
      | **giusti / sbagliati / mai** | 2 / 2 / 1 (+1 caduta) | **1 (+1 impreciso) / 2 / 2** |

      Non è meglio, e lo si dice. La cucina ora è giusta (era l'immagine
      speculare); il corridoio è diventato un alias di *direzione* —
      posizione quasi giusta, 123° di verso: due muri paralleli sono
      uguali anche dopo 0,5 m di gamba, e il gemello a 180° continua a
      concordare finché non compare una porta. Mezzo metro non è prova in
      un corridoio; lo è un cambio di geometria. La regola che manca è
      sulla classifica, non sulla distanza: all'ipotesi in testa basta un
      colpo più della seconda, e uno è rumore. Quindi un margine di
      vantaggio (`MAPLOC_HYP_LEAD`, 3, `f763a3a`) e la tornata cinque con
      le ipotesi tracciate:

      | spawn | tornata 3 | tornata 4 | tornata 5 (margine 3) |
      |---|---|---|---|
      | cucina | 4,94 m ✗ | 0,21 m ✓ | 0,20 m, verso 157° (?) · ripetuta: mai |
      | soggiorno | 0,08 m ✓ | 0,84 m ~ | 0,82 m ~ (stesso scarto, stesso punto) |
      | corridoio | 0,09 m ✓ | 123° ✗ | mai · ripetuta con giro-via: mai |
      | ufficio | 1,71 m ✗ | 179° ✗ | 170° ✗ |
      | camera | caduta | mai | mai |
      | bagno | mai | mai | mai |

      Cosa dicono le tracce, e non è ciò per cui il margine era stato
      messo:
      1. **Nemmeno i colpi sono prova.** Nel corridoio la testa aveva
         ×36 contro ×7 — ed era il gemello a 180°. Una fermata di 7 s
         chiude due o tre finestre, tutte dallo stesso punto, e tutte
         concordano col gemello quanto con la verità. Conta solo la
         corda, e la corda è rimasta a 0,8 m in sette minuti.
      2. **La mobilità è il soffitto.** 12–15 gambe su ~20 rifiutate per
         giro, da mobili veri a 0,3–0,45 m (il corridoio della cucina fra
         isola e bancone è largo 0,85 m; il corridoio 1,5 m): una gamba
         da 3 s vuole 0,7 m liberi davanti, le gambe cieche puntano dove
         le ha lasciate l'ultimo giro, e girare via dal lato nominato
         (`c1efa02`) non ha cambiato il conto. La papera si è mossa di
         0,6–0,8 m in sette minuti dove il cancello vuole 1,0 più 0,5.
      3. **La copertura spiega ufficio e bagno** (70 % e 92 % ignoti
         sulla mappa salvata; la camera è mappata, 15 %). Una papera che
         si sveglia nella parte non mappata di una stanza può combaciare
         solo con la parte mappata, e in un rettangolo la parte mappata
         vista dall'altro capo *è* l'immagine speculare — l'alias
         dell'ufficio a ogni tornata.
      4. Gli 0,8 m del soggiorno sono lo stesso scarto nello stesso
         punto due volte, dove la tornata tre era tornata entro 8 cm un
         metro più in là: probabilmente è la mappa salvata a essere
         storta lì. Da misurare.
      5. I "157°" di verso in cucina nella tornata cinque non sono
         verificati (l'harness stampava una sola imbardata allora); la
         ripetizione con entrambe non è tornata a casa (12 gambe
         rifiutate nel corridoio della cucina). Aperto.

      **Dove lascia il risveglio.** I cancelli sono giusti — nulla che
      giri sul posto viene più confermato, e l'immagine speculare della
      cucina è sparita — ma le gambe cieche non possono comprare il metro
      e mezzo di percorso che pretendono in una stanza arredata. Il
      prossimo passo non è un altro cancello: l'homecoming deve camminare
      con le gambe dell'esploratore (pianificate su ciò che il sensore
      vede, con le stesse guardie, tenendo il corridoio) — "esplora
      finché ti riconosci", il flusso descritto dall'utente il primo
      giorno — e il banco dei risvegli ha bisogno di una mappa che entri
      in ogni stanza. Tenuti: corda (1,0 m), corda di conferma (0,5 m),
      margine di vantaggio (innocuo, non la leva), giri-poi-gambe con
      indietreggio e giro-via.
      Fatto (2026-09-30): i giri di risvegli sono stati fatti (bc91d4a e
      i commit che seguono).

- [x] I viaggi senza il fantasma (2026-09-15, 00:30 — l'ordine
      dell'utente: prima rimisurare esplorazione e go_to, poi il risveglio
      con le gambe dell'esploratore, poi l'onestà del "non lo so").
      `fix1`, `fix2` contro `alp1`, `alp2` della stessa sera — stesso
      codice tranne la testa del cliff watch (`2d797ba`):

      | | col fantasma (alp1, alp2) | senza (fix1, fix2) |
      |---|---|---|
      | tempo di viaggio, mediana | 94 s | 104 s |
      | guadagnato | 0,033 m/s | 0,029 m/s |
      | percorso / dritto | 2,62 | 2,29 |
      | stalli (8 viaggi) | 17 | 11 |
      | viaggio peggiore | 207 s | 234 s (tre da 14–16 m in fix2) |
      | deriva di posa, mediana | 0,12 · 0,06 m | 0,06 · 0,06 m |
      | muri entro 10 cm | 39 · 43 % | 42 · 36 % |
      | **batte la baseline** | — | **33 / 100** |

      Più dritto e meno stalli, ma non più veloce, e `fix2` ha girato in
      tondo tre volte. Il fantasma non era ciò che rendeva lenti i viaggi;
      il sensore ora dice il vero, e resta perché è vero, non perché ha
      pagato. Quello che cambia è il *soffitto*: le gambe più lunghe di
      1,5 s non sono più rifiutate dal pavimento, quindi la lunghezza della
      gamba si può misurare come manopola per la prima volta — dopo, a
      risveglio chiuso.
- [x] Tornata sei: esplora finché ti riconosci (2026-09-15, notte). Il
      flusso descritto dall'utente il primo giorno era già costruito
      (`robot.map_match` e adozione su due domande concordi, 2026-09-09) e
      il banco dei risvegli non lo aveva mai lasciato girare: 240 s di
      ricerca al boot, poi un budget di 420 s che finiva prima della
      seconda domanda. Ora: ricerca al boot 90 s, poi esplora e chiedi
      ogni 120 s, budget 900 s, e la voce aperta chiusa strada facendo —
      una **soglia assoluta** sulla risposta (`[homecoming]
      adopt_max_score` 0,16: le risposte giuste facevano 0,043–0,138, le
      sbagliate da 0,187 in su, 2026-09-09). Stessi sei spawn, mappa del
      `run 71` (ufficio 70 % e bagno 92 % ignoti), posizione letta
      all'adozione e 25 s dopo:

      | spawn | tornata 5 (solo ricerca al boot) | tornata 6 (esplora e riconosci) |
      |---|---|---|
      | cucina | 0,20 m, verso ? | 405 s, **12 cm, 1°** → 9 cm, 0° a +25 s |
      | soggiorno | 0,82 m | 363 s, **19 cm** → 17 cm, 15° |
      | corridoio | mai | 477 s, **8 cm** all'adozione (era entrata in camera) |
      | camera | mai | 426 s, **16 cm** |
      | ufficio (70 % ignoto) | 170° ✗ | 360 s, **sbagliata: ha adottato la camera** (2,3 m) — sotto |
      | bagno (92 % ignoto) | mai | 633 s, **7 cm** → 15 cm: è uscita fino al soggiorno e lì si è riconosciuta |
      | **giusti / sbagliati / mai** | 1 / 1 / 3 | **5 / 1 / 0** |

      Cinque su sei, tutti entro 20 cm, e il bagno è il migliore: una
      stanza che la mappa non ha, e la papera non se l'è inventata — ha
      esplorato finché è arrivata in una stanza che la mappa ha.
      L'ufficio è il fallimento che conta, e i suoi numeri dicono perché:
      una mappa fresca di una stanza che quella salvata ha appena
      accennata combacia con la vicina identica (la camera) a 0,091 e
      0,093 — sotto la soglia. Due cose nelle stesse risposte la separano
      da ogni adozione giusta della notte: il margine del secondo (0,97 e
      0,84 contro 0,23–0,68) e quanto la mappa viva è cresciuta fra le
      due domande (+24 % contro +61–213 %). Entrambe ora sono soglie di
      rifiuto (`adopt_max_margin` 0,80, `adopt_min_growth` 1,5,
      `e20f367`); rifiutare costa due minuti di esplorazione, adottare
      male costa ogni go_to successivo. (Il margine era stato accantonato
      il 2026-09-09 perché allora le risposte giuste nel flat A arrivavano
      a 0,96; se ora rifiuta una giusta, il costo è un'altra domanda, non
      una casa sbagliata.) Ripetizione dell'ufficio con le soglie:
      **nessuna adozione in 15 min** — le prime due domande rifiutate dal
      margine (0,84), le tre successive dalla crescita (+40 %, +9 %,
      +6 %: la stessa risposta ripetuta non è una seconda occhiata), e
      l'ultima, con la mappa cresciuta a 722 celle, già in movimento
      verso il vero a 0,150. "Non lo so" è la risposta giusta per una
      stanza che la mappa non ha; con più tempo si riconosce uscendo,
      come ha fatto il bagno. Tornata sette (tutti e sei gli spawn con
      le tre soglie) in coda come conferma.
      Due difetti del banco trovati e corretti strada facendo, da sapere:
      l'harness leggeva la posa prima che l'adozione fosse finita (il
      lavoro di esplorazione ci mette fino a un minuto a fermarsi) e
      chiamava caduta nei primi tre secondi, quando la papera si sta
      ancora alzando dal boot seduto; e un robotd orfano di una coda
      uccisa teneva il socket IPC, per cui cinque risvegli di fila sono
      "caduti" su un demone collegato a un corpo morto.
      `try-maploc-local.sh up` ora uccide i nostri orfani.
      Aperto: il verso riportato discorda dalla verità di ~55° in due
      giri mentre la posizione segue il corpo (rec11: 15°, rec14: 0° —
      quindi non sistematico); da guardare, non urgente, perché go_to
      consuma la posizione.
- [x] Tornata sette: le soglie confermate, e una in più trovata
      (2026-09-15, 02:00). Stessi sei spawn, esplora-e-riconosci con
      punteggio ≤ 0,16, margine ≤ 0,80, crescita ≥ 1,5×:

      | spawn | tornata 7 |
      |---|---|
      | cucina | 375 s, 12 cm, 2° → 9 cm, 3° |
      | soggiorno | 417 s, 23 cm → 16 cm |
      | corridoio | 375 s, 6 cm → **1 cm, 0°** |
      | camera | 429 s, 21 cm → 9 cm, 5° |
      | bagno (92 % ignoto) | nulla in 900 s — cinque domande rifiutate dal margine (0,95–1,00), la sesta sopra soglia: **onesto** |
      | ufficio (70 % ignoto) | primo giro nullo (il robotd precedente stava ancora uscendo e il nuovo è morto sul lock — `up` ora aspetta); ripetuto: **sbagliato, di nuovo la camera** |
      | **giusti / sbagliati / nulla** | **4 / 1 / 1** |

      Il secondo fallimento dell'ufficio è mio: una domanda rifiutata
      dal margine restava comunque come prima della coppia, e la
      successiva (0,076, margine 0,55, +52 %) ha concordato con lei — una
      risposta rifiutata che conferma se stessa. Corretto: un rifiuto non
      semina nulla (`5de7d7e`). E l'ufficio mostra il quarto segnale, che
      è quello che dà il nome al problema: la **sovrapposizione**, la
      quota dei muri della mappa viva che cade dove quella salvata ha
      un'opinione. Ogni adozione giusta della notte stava a 0,74–0,81;
      l'ufficio a 0,69, 0,66 e 0,52 — la maggior parte di ciò che la
      papera ha mappato sta dove la mappa salvata non è mai stata, quindi
      ciò che combacia è la vicina identica. `adopt_min_overlap` 0,70,
      con ufficio e cucina di controllo ripetuti sotto.
      **Con la soglia:** l'ufficio dice "non lo so" per tutti i 15
      minuti — la camera proposta sei volte, rifiutata sei volte (una dal
      margine a 0,82, cinque dalla sovrapposizione a 0,49–0,61); la
      cucina di controllo torna a casa a 513 s, **6 cm**, sovrapposizione
      0,74–0,76, con la crescita che le costa una domanda. Dove sta il
      risveglio ora, su una mappa che ha quattro stanze su sei: ogni
      stanza mappata riconosciuta entro 20 cm (1–23 cm all'adozione,
      1–17 cm dopo 25 s di cammino), le due stanze non mappate risposte
      onestamente o uscendo in una mappata, e nessuna adozione sbagliata
      sopravvive alle quattro soglie. Ciò che resta è la mappa, non il
      riconoscitore: un giro che entra in ogni stanza rende bagno e
      ufficio stanze ordinarie.
- [ ] La mappa che ha ogni stanza (2026-09-15, mattina — l'ordine
      dell'utente: prima la mappa completa e la qualità per stanza, e la
      matematica dello SLAM controllata strada facendo).
      **La matematica:** letta modulo per modulo in
      `docs/study/maploc-math-review.md`. La geometria è giusta ovunque
      sia stata controllata — SE(2), gli jacobiani del matcher, la
      trasformata di distanza, la linearizzazione dell'ottimizzatore del
      grafo (rifatta a mano), i sistemi di riferimento del chiusore
      d'anelli, la nostra proiezione agli autovettori, il modello ad
      ancora dell'odometria. Ciò che è sbagliato è un modello, non una
      formula: il giudice che conferma una posa candidata valuta solo gli
      estremi e non chiede mai se un raggio abbia *attraversato* un muro
      — la cecità in cui è vissuto ogni alias della settimana. Un giudice
      lungo il raggio (`score_pose_rays`, `af9fed4`) ora esiste, con un
      test che inganna il giudice a estremi e non quello sul raggio;
      sulle due registrazioni di boot ha corretto un alias e ne ha creato
      un altro (una posa vera in una mappa con muri doppi "attraversa"
      anche lei muri fantasma), quindi resta spento (`MAPLOC_RAY_JUDGE=1`, tolta il 2026-09-30)
      finché non tollera il rumore della mappa. Trovato anche: i ritorni
      di pavimento vengono buttati (`flatten` tiene solo i colpi sui
      muri), quindi la mappa non impara mai il pavimento libero se non
      lungo i raggi dei muri — i rifiuti "solo 0,08 m di pavimento noto"
      vengono da lì.
      **Copertura, per stanza** (quota di celle di pavimento su cui la
      mappa ha un'opinione):

      | mappa | cucina | soggiorno | corridoio | camera | ufficio | bagno |
      |---|---|---|---|---|---|---|
      | run 71 (quella del banco dei risvegli) | 81 % | 91 % | 93 % | 85 % | 30 % | 8 % |
      | full1, esploratore 30 min | 85 % | **13 %** | 95 % | 68 % | **92 %** | 6 % |

      Mappe complementari; l'esploratore ha passato gli ultimi dieci
      minuti di full1 a puntare la porta del soggiorno senza passarci.
      Soggiorno e bagno stanno entrambi oltre le due corsie da 0,45–0,55 m
      ai lati della tromba delle scale, e un giro guidato sulla verità
      del gemello con `map_step` (`roomtour.py`) lì è stato rifiutato 158
      volte in otto minuti — corsia e margine della guardia non ci
      stanno. Nemmeno far crescere a mano una mappa salvata funziona nel
      modo ingenuo: una mappa caricata parte persa, e col cancello della
      corda nulla che giri sul posto viene mai confermato (il mio
      cancello, che fa il suo lavoro). Quindi la mappa si fa crescere
      come fa la papera da sola — boot su di essa, riconoscimento
      esplorando, adozione, esplorazione che continua (`growmap.sh`).
      **Farla crescere, tre giri:** la regola di adozione ha avuto
      bisogno di due correzioni in più strada facendo — la soglia di
      crescita bocciava cinque risposte identiche e giuste su una mappa
      passati i primi minuti (×1,5, poi ×1,2; ora 1,0, nessuna crescita
      pretesa: margine e sovrapposizione hanno preso da soli entrambe le
      adozioni sbagliate) e tre domande concordi di fila hanno sostituito
      la coppia (`adopt_asks`, `d2cb2a8`, `cdcc932`). Poi:

      | mappa | cucina | soggiorno | corridoio | camera | ufficio | bagno | muri ≤10 cm |
      |---|---|---|---|---|---|---|---|
      | full1 (30 min da zero) | 85 % | 13 % | 95 % | 68 % | 92 % | 6 % | 52 % |
      | grow1 (+12 min) | 86 % | 17 % | 95 % | 89 % | 91 % | 5 % | 57 % |
      | grow2 (+30 min) | 86 % | 19 % | 95 % | 88 % | 95 % | 7 % | — |

      L'esploratore finisce la stanza in cui sta prima di lasciarla, e ha
      speso grow1 e grow2 a finire camera e ufficio; soggiorno e bagno
      sono le uniche frontiere rimaste. grow3 (+30 min): camera 91 %,
      ufficio 96 %, e **ancora nessuno dei due** — tutto il giro speso fra
      corridoio e camera, bloccata da un buco *sui libri dell'esploratore*
      a (−0,09, −0,20), mezzo metro a nord del bordo vero della tromba,
      che sigilla il corridoio verso il soggiorno. La voce sui libri è
      messa alla proiezione a pavimento della zona di buco
      (`record_drops`), e una zona a cavallo del bordo la segnala in
      anticipo; un buco fantasma non viene mai cancellato nemmeno quando
      la papera poi ci sta sopra. È la prossima correzione, ed è piccola:
      segnare il bordo dove è stimato, e cancellare un buco sui libri su
      cui la papera è poi stata. (`full5`, un giro che non ha adottato e
      ha esplorato una mappa fresca, è entrato in entrambe le stanze da
      solo — le corsie sono aperte.)
- [x] Il passaggio stretto, come formula (2026-09-15, la richiesta
      dell'utente: "lo spazio c'è, la papera è piccola, a mano ci passa,
      deve passarci da sola"). Cosa la rifiutava: la guardia dei buchi
      voleva 0,35 m di margine in una corsia di ±0,22 m lungo il *verso
      attuale*, e la centratura fra i muri contava solo i muri mappati —
      la tromba delle scale sulla mappa non è mai un muro, quindi accanto
      a lei niente centrava il corpo, che derivava verso il bordo, e il
      bordo veniva rifiutato.
      **Il modello** (`quack-places/src/passage.rs`): un passaggio è due
      bordi laterali L, R — muri mappati, buchi e ostacoli visti dal
      sensore — campionati al corpo e a 0,3 m. Larghezza `W = min(L+R)`;
      scarto dal centro `e = (L−R)/2`; sbieco del verso rispetto
      all'asse `θ = ½[atan(ΔL/0,3) − atan(ΔR/0,3)]`; imbardata
      `vyaw = 0,4·e/(W/2) + 0,6·θ` tagliata a ±0,5; e **se ci sta lo si
      chiede alla gamba sterzata**, srotolata con la gait misurata contro
      le linee dei bordi: almeno `b + τ` = 0,10 + 0,05 m per lato, dove un
      lato dentro cui il corpo già sta va lasciato (mai avvicinato, 3 cm
      guadagnati) — sfiorare un muro è un urto, sfiorare un buco è una
      caduta, e la guardia dei buchi giudica la stessa gamba srotolata
      con la sua regola. In `map_step`: gambe ≤ 1,5 s, margini di porta,
      l'imbardata del passaggio sopra quella del chiamante, bordi
      laterali ricordati per una spazzata intera (frame tenuti 8 s), un
      muro a fianco prolungato nell'ignoto, le cose sulla linea del verso
      non contate come bordi, rifiuti che dicono il giro da fare.
      **Misurato** (`lanetest.sh`, la corsia ovest da 0,54 m): da nord 7
      passi / 53 s poi 6 / 45 s; da sud 6 / 44 s; ogni rifiuto rimasto
      era un errore di verso che il rifiuto stesso nominava. Il giorno
      prima: 158 rifiuti in otto minuti, mai passata. E l'esploratore da
      solo (`full5`, su una mappa fresca): in soggiorno e in bagno da
      sé, per la prima volta da quando il flat esiste.
      **Simulate a secco** (`legsim.py`, `explsim.py`, immagini in
      `private/drives/runs/legsim/`): un viaggio A→B col follower di oggi
      urta l'isola della cucina alla gamba 7 (un arco creduto da 3 cm/s
      ne fa 11) e non arriva; con ogni gamba simulata sulla mappa prima
      di farla arriva in 14 gambe, 3,98 m per 3,11, zero urti. Il modello
      di esplorazione dice ciò che poi ha detto il gemello: una gamba
      simulata senza la legge del passaggio è troppo timida (zero urti, e
      due stanze mai entrate); le due cose vanno insieme.
      Anche, dalla domanda dell'utente "pianifica a ogni sosta, e
      controlla dove finisce l'arco?": sì a ogni sosta (A* verso la meta,
      mira 0,4 m lungo la rotta), e no — la fine dell'arco non è
      controllata, il suo avanzamento è modellato a un quarto del vero, e
      un rifiuto gira verso il lato libero, non verso la mira. Dopo la
      mappa: simulare ogni gamba prima di farla (come nel passaggio), e
      girare verso la mira.
- [x] Due domande dell'utente, con risposta dal codice (2026-09-15).
      **"Se la posa è sbagliata, Dijkstra pianifica attraverso un muro —
      cosa fa la papera quando la rotta non coincide con la realtà?"**
      Ogni gamba è giudicata dal sensore, qualunque cosa dica la mappa,
      quindi una gamba verso un muro vero viene rifiutata, non camminata;
      il rifiuto segna l'ostacolo alla posa *creduta* — coerente con la
      credenza, storto nel mondo — e il pianificatore gira intorno a un
      fantasma (il viaggio storto di tipo A); tre rifiuti abbandonano la
      meta, una striscia scatena `unseal`; e la posa in sé è messa in
      dubbio a due livelli, il cane da guardia di maploc (finestre che
      contraddicono la mappa) e la striscia mappa-sensore
      dell'esploratore — entrambi dopo 2–3 soste, cioè dopo che la rotta
      sbagliata è stata percorsa un po'. Ciò che manca è il livello di
      mezzo: la rotta non viene mai confrontata con ciò che il sensore
      vede adesso. Da aggiungere con la simulazione della gamba: srotolare
      il primo mezzo metro di rotta contro il sensore, e due soste in
      contraddizione rendono subito sospetta la posa.
      **"La camera, come fa lo SLAM ovunque?"** Sì, in quest'ordine di
      resa per sforzo: (1) riconoscimento visivo del luogo a ogni sosta
      (un piccolo embedding sull'NPU, `mediad` porta già i fotogrammi) —
      dà il nome della stanza e della vista, esattamente ciò che il ToF a
      45° non può, per il risveglio e per rifiutare chiusure d'anello fra
      stanze che in camera sembrano diverse; (2) AprilTag a porte e dock —
      l'unico modo perché una mappa *coincida* con la realtà al
      centimetro, al prezzo di adesivi in casa; (3) odometria visiva per
      ultima — scala monoculare dal ToF, ORB in Rust a 5 Hz sull'RK3566,
      una testa che ondeggia: incerta finché non misurata. Tutto legato a
      dicembre per la camera vera; MuJoCo può renderizzare fotogrammi per
      prototipare (1) e (2). Prima di tutto ciò, i tre difetti gratis
      della revisione matematica (pavimento libero, giudice sul raggio, σ
      degli archi) migliorano la stessa mappa senza sensori nuovi.
      Corretto strada facendo: l'esploratore rispondeva al rifiuto "gira
      sul posto" della legge del passaggio con un passo indietro — venti
      di fila (grow5); ora gira come gli viene detto (`dfd78ad`).
      Fatto (2026-09-30) tranne la camera: il livello intermedio esiste
      — `route_contradicted` / `ROUTE_CHECK_M`
      (`quack-nav/src/explore/guarded.rs`, chiamato da
      `explore/mod.rs`). La camera resta aperta per l'hardware vero.
- [x] La sessione fresca caduta nella tromba delle scale (fresh1,
      2026-09-15 pomeriggio: first look 600 s, poi porta del soggiorno +
      600 s, poi porta del bagno). Mappa pulita — 1316 celle muro, mediana
      0 cm, peggiore 17 cm, zero fantasmi, ~100 submap — ma il 47 % delle
      superfici, il go_to alla porta del soggiorno fermo 2,6 m prima, e
      verso il bagno il duck è entrato nella tromba da nord: rotta per
      (−0,15, −0,69), il bordo, nessun rifiuto. Non la regola dello
      strike (mai scattata), non la guardia: **i libri non passavano mai
      da un job all'altro**. `start_job` azzerava lo status (`local`,
      `trail` svuotati) e solo dopo li leggeva per il job nuovo — da
      quando il passaggio è stato scritto (86cd5b9, 2026-09-07) ogni
      `go_to`/`explore` partiva cieco, e il buco rifiutato dodici volte
      andando in soggiorno era sparito andando in bagno. Corretto: letti
      prima dell'azzeramento (`ExploreStatus::begin_job`, con test). Ogni
      corsa a più job prima di questo (growmap, roomgrow, le gambe dello
      homecoming) ha camminato ogni segmento con i libri vuoti.
      `roomgrow.py` inoltre continuava a lanciare explore/go_to dopo FELL:
      da fermare alla prima caduta.
      **fresh2** (stesso piano, libri che passano): nessuna caduta — il
      bordo della tromba è restato sui libri tra i job e il duck l'ha
      costeggiato due volte; porta del bagno raggiunta a 0,12 m (34 s),
      cucina a 0,20 m (138 s); pavimento mappato 54 % (bagno 68 %, ovest
      45 %) contro 38 %; superfici muro 49 % vs 47 %; rifiuti 21 (8 drop)
      vs 23 (11). Meno precisa dove è più estesa — 18 % delle celle muro
      oltre 10 cm, peggiore 25 cm, zero fantasmi: una traslazione di 30 cm
      del sud-est, nata attraversando il passaggio accanto alla tromba
      (deriva 9 → 21 cm in due minuti, chiusure di loop 84 → 88 in dieci)
      e tenuta per tutto il bagno; ~190 submap alla fine. La porta del
      soggiorno mancata di 2,6 m in ENTRAMBE le corse, da lati opposti
      ((+0,56, +0,29) e (−2,62, +0,70)): il prossimo difetto vero, e il
      motivo per disegnare la rotta pianificata nel viewer del gemello.
      L'explore del bagno (600 s) è uscito dal bagno ed è risalito a
      nord-ovest: le frontiere tirano il duck verso l'ignoto più grande,
      non verso la stanza in cui è stato mandato. Difetto di script:
      `snap.sh` disegna la scia dell'`explore*.log` più recente (full5),
      non del job in corso.
- [x] Il secondo giro umano, giudicato contro le guardie (2026-09-15,
      idea dell'utente: "ti faccio vedere io come passare dagli spazi
      stretti, e lo registriamo"). Diciassette minuti, ogni stanza una
      volta, quattordici soglie marcate (`teleop.py`), con `shadow.py`
      che registra a 2 Hz quello che il duck crede accanto alla verità
      (posa creduta, clearance, guardia del cliff, libri, submap) e
      `shadowjudge.py` che applica le guardie a posteriori. **La mappa,
      `house1`**: 72 % delle superfici muro entro 10 cm (l'explorer al
      meglio 49 %), 60 % del pavimento, mediana 0 cm, zero fantasmi, 103
      submap — ora la mappa di riferimento in libreria. Un difetto solo,
      globale: tutta la mappa ruotata di −5°, l'heading scivolato in modo
      regolare (−1° a 3 min, −4° a 7,5, −5° a 13) e nessuna delle sei
      chiusure di loop l'ha rimesso a posto; deriva di posizione 18 cm
      media, 44 cm massima. È di maploc, con una registrazione pulita da
      mostrare a monte. **Falsi rifiuti: nessuno.** Dei 174 momenti
      fermo-poi-cammino (98 con la guardia che aveva guardato avanti)
      nessuno sarebbe stato rifiutato dal margine muro (0,25), dal
      margine cliff (0,35) o dall'ostacolo in corsia (0,25): l'umano è
      sempre ripartito con ≥ 0,30 m liberi davanti (mediana 1,23). Quindi
      le guardie non sono ciò che ferma l'explorer a 2,6 m dalla porta
      del soggiorno — lo sono il pianificatore, il follower o le gambe di
      passaggio. **Scoperta laterale:** camminando senza fermarsi la
      guardia era cieca nel 97 % dei campioni — per progetto giudica i
      frame solo da fermo e li dimentica dopo 3 s; bene per l'explorer
      (una fermata prima di ogni leg), nessuna protezione per chi guida
      `robot.move` in continuo (un agente, un teleop). Da decidere nel
      design della corsia `robot.move` prima di dicembre. **Come l'umano
      prende i passaggi:** la corsia da 0,54 m sull'asse (+1 cm mediana,
      tre fermate dentro, in cammino il 39 % del tempo), quella da 0,44 m
      a −5 cm (peggiore 14 cm, heading entro ±23°), le porte con 5–13
      fermate entro 0,5 m dalla soglia e girando nell'11–31 % dei
      campioni: allinearsi prima, entrare dritto, correggere a piccoli
      tocchi — gira-poi-vai, il follower di Pollen, voce (2) della lista
      del 13. Dati in `private/drives/runs/house1/`.
- [x] La posa, agganciata (notte del 2026-09-15 → 09-16, la priorità
      dell'utente: "se la posa non è ancorata perfettamente alla mappa
      avremo sempre problemi"). Tre risultati, ciascuno misurato contro la
      verità del gemello con `poseabs.py` (assoluto; il vecchio
      `posetrack` confrontava spostamenti dal primo campione e leggeva una
      mappa caricata dopo quel campione come un alias di 110° — un
      artefatto, corretto).
      **(1) La deriva di heading da fermo era lo sweep della testa**: ogni
      frame di profondità veniva proiettato con la testa del tick
      *successivo* (~12 ms, misurati). Tre sessioni di mappatura
      scivolavano di +0,56…+0,88°/min da fermo; con lo sweep spento
      +0,03/−0,23; fermo senza alcun movimento, zero. Corretto nel
      worktree (`robotd/src/maploc.rs`: il frame è accoppiato alla testa
      del suo istante, interpolata, più 5 ms di anticipo misurati con una
      scala): +0,17/+0,22°/min. Una mappa dell'explorer di 46 minuti con
      il robotd corretto (`explmap1`): 70 % delle superfici muro, fit a
      −1° (house1 era −5°), heading ≤ 2° e posizione 2–10 cm per tutta la
      sessione. Richiesta a monte §6c.
      **(2) Mappare su una mappa adottata ruota la posa**: map1 confermata
      a 5 cm / 0° e a 40° un minuto dopo — chiusure di loop tra i submap
      nuovi e quelli caricati. `MaplocMode::Localize` (worktree): la mappa
      si congela una volta che la posa vi è tracciata, le finestre di
      stillness servono solo alla correzione di tracking; loc1/2/5/7/9
      hanno tenuto 7–20 cm e 1–5° per 10–15 min ciascuna.
      **(3) La ricerca al boot può aliasare con il giudice sugli
      endpoint**: loc3 confermata a 0,9 m di distanza e da lì 4–6 m di
      errore. Una scala di boot su explmap1: `MAPLOC_RAY_JUDGE=1` (tolta il 2026-09-30) 4/4
      giuste, heading ≤ 0,5°; il giudice sugli endpoint 4 giuste + quell'alias,
      heading fino a 3,8°. Giudice a raggi, dunque. (Poi misurato spento,
      2026-09-15: ha anche reso sbagliata una posa giusta dove la mappa aveva
      muri doppi; `MAPLOC_RAY_JUDGE` (tolta il 2026-09-30) è spento per default, vedi
      `maploc/src/mapper.rs` `ray_judge`.)
      Cosa dicono poi i viaggi: con la posa buona (7–11 cm, ~1°) il duck
      ha comunque mancato la porta del soggiorno 4 volte su 5 — alla
      bocca nord della tromba, dove la rotta del pianificatore taglia
      l'angolo NW del buco e il guardiano rifiuta a ragione; l'umano
      quell'angolo non l'ha mai preso (corsia ovest dal sud, corsia est
      dal nord). Le corsie del giro umano ora stanno nel libro di terra e
      sono percorribili, ma il pianificatore non le *preferisce* — e
      quando gliele si è fatte preferire (`QK_COST_LANE=5`, lane2; tolta il 2026-09-30) ha
      seguito l'umano nella corsia da 0,44 m a est della tromba, che la
      legge del passaggio vieta al corpo (0,50). Quindi dal corridoio la
      tromba oggi è impassabile per il duck da ogni lato: l'angolo NW
      troppo stretto per le sue guardie, la corsia est sotto la sua
      soglia, il sud raggiungibile solo dal soggiorno. Altri due fatti
      della giornata: in `localize` una sessione si è "persa" a metà
      viaggio e si è ri-localizzata a 77° (lane1) — con la mappa
      congelata, ogni finestra che contraddice un angolo non mappato va
      al watchdog invece che all'inchiostro; e l'heading di loc10 è salito
      a 7,6° negli ultimi cinque minuti. Prossimo, in quest'ordine: il
      primo mezzo metro di rotta giudicato contro il sensore prima di un
      leg (il "livello intermedio"); i passaggi della tromba decisi come
      politica (ammettere 0,44 con la corsia del corpo, oppure affrontare
      la bocca NW di fronte dalla fine del corridoio); la regola del
      "perso" in localize (una finestra che contraddice la mappa congelata
      in un'area non mappata non è una contraddizione). Le serie di
      comportamento del 15 sono superate: misuravano rumore a 10°.
- [x] Il pomeriggio del 16: la fiducia, e le sue due cadute. Le regole
      dell'utente, in ordine: "il duck deve passare a est e a ovest della
      tromba", "non legare la sua rotta al mio giro — ragiona da solo, gli
      serve solo più fiducia", "stringi i margini, i rifiuti devono essere
      quasi nulli". Fatto, ognuno come manopola: inflazione del pianificatore
      0,10 (`QK_INFLATE_M`, era 0,15), margine del pianificatore attorno a
      un bordo 0,17 (`QK_DROP_INFLATE` 0,05, era 0,10+0,12), guardiano a
      0,18 dai muri e 0,25 dal bordo a fine leg (`QK_WALL_MARGIN_M`,
      `QK_CLIFF_MARGIN_M`; erano 0,25/0,35), passaggio minimo 0,30 misurato
      muro→(bordo − 0,10) (`QK_PASSAGE_MIN_W`, era 0,50), simulatore del leg
      a 0,15 dal bordo (0,13 nei leg di passaggio), livello intermedio a
      0,12 da un ostacolo visto, la bocca delimitata anche dai drop e con
      0,10 m per lato, niente allargamento in un passaggio, yaw senza calcio
      per uscire dalla gabbia di un passaggio, la legge del passaggio solo
      con un drop davanti o di fianco. E la modalità Localize NON era
      congelata fino alle 14:40 — due delle quattro costruzioni del mapper
      in robotd non avevano il flag (ora una funzione di config sola) —
      quindi ogni numero "localize" prima di frozen6 era mapping mascherato;
      il confronto loc/map del mattino è nullo, quello da frozen6 in poi
      regge: posa 2–7 cm / < 2°, zero chiusure di loop, cinque sessioni.
      Viaggi su house2 da frozen6: porta del soggiorno 5/6 (150–245 s),
      bagno 4/5 (100–122 s), cucina 1/5, attraverso la tromba nei due
      versi. DUE CADUTE: frozen12 (su pavimento aperto 40 cm a ovest del
      bordo, durante un allineamento di passaggio che non doveva
      innescarsi — i drop del bordo sud erano "vicini" un metro dietro; z
      non registrata, il meccanismo è un'ipotesi: il passo indietro cieco
      dell'allineamento contro il muro ovest) e frozen13 (giù dal bordo
      ovest: la nuova esenzione dei libri per i drop entro il margine dal
      corpo ha lasciato passare il calcio di uno spin oltre il bordo, il
      controllo "drop sotto il becco" veniva dopo il calcio). Entrambe
      corrette (f53fe69, d6de279): esenzione solo per drop di fianco o
      dietro, niente calcio con un drop sotto il becco, posetrack registra
      z. La lezione da tenere: una regola che toglie un rifiuto dei libri
      deve dire "mai per un drop davanti". Strumenti del giorno:
      `costshot.py` (la vista del pianificatore come immagine: margini,
      libri, rotta), i raggi del guardiano nel viewer
      (`map_status.cliff.rays`), `poseabs.py`. Aperto: il bordo registrato
      10–16 cm prima del vero (la distanza al centro della zona per un beam
      il cui impronta è a metà sul vuoto) — calibrare contro la verità; la
      gamba della cucina; il residuo +0,2°/min dello sweep.
- [x] Il gait, in retromarcia, rimisurato (2026-09-16, `backprobe2.py`, da
      fermo, due volte ciascuno): indietro con yaw +0,7 per 0,8 s gira a
      +9°/s e si sposta di 1–2 cm; con yaw −0,7 gira a −11,7°/s e si sposta
      di 1 cm; per 1,5 s il passo con +yaw arretra di 6–10 cm a +12…16°/s
      mentre quello con −yaw gira a −7,5°/s e non arretra affatto; solo yaw
      2–3°/s (nulla). Quindi l'appunto del 6 ("retromarcia solo con yaw
      positivo") era giusto sull'arretrare e sbagliato sul girare: il passo
      indietro corto gira in entrambi i versi, che è ciò che serve a un giro
      negli spazi stretti — parte con 0,8 s di quello, yaw verso l'aim
      (7df79a0), il corpo entro 2 cm.
- [x] La sera del 16: il pianificatore al comando. Le regole dell'utente,
      in ordine, ciascuna misurata su house2 (congelata, giudice a raggi):
      niente guardie in viaggio (`QK_NO_GUARDS=1` — ogni leg, calcio e
      impulso alla cieca); la rotta seguita fedelmente (`QK_FOLLOW_ROUTE=1`:
      aim a 0,3 m, niente scorciatoia dritta, leg ≤ 1,5 s, giro sul posto
      oltre 20°); la rotta tirata tra i suoi angoli ma entro 0,20 m da
      quella di Dijkstra (`QK_PULL_ROUTE`, entrambe disegnate); modalità
      fast (`QK_FAST=1`: nessuna fermata dopo un leg, una per la posa ogni
      20 s / 1,5 m, una per qualcosa davanti al massimo ogni 10 s); la
      rotta tenuta tra un piano e l'altro (`QK_KEEP_ROUTE`); l'aim mai
      dietro il becco; il pianificatore a 0,12 dai muri; i giri vicino agli
      ostacoli secondo ciò che il gait sa fare (camminando con ≥ 0,45 m
      davanti, in retro a destra quasi sul posto, a sinistra al massimo un
      secondo — `backprobe2.py`); il passo indietro solo se chiusa da ogni
      lato, la ricerca al boot che gira sul posto invece. La tabella del
      giorno (`daytable.py`; viaggi in secondi, ✓ = entro 0,35 m veri):

| session | configuration | legs (s) | arrived | total | pose |
|---|---|---|---|---|---|
| frozen6 | congelata + guardie ridotte | 160✓ + 122✓ + 342✓ | 3/3 | 624 | 6 cm / 0.5° |
| frozen7 | idem | 244✓ + 120✓ + 421✗ | 2/3 | 785 | 8 cm / 0.8° |
| frozen10 | margini coerenti | 160✓ + 102✓ + 421✗ | 2/3 | 683 | 6 cm / 1.3° |
| noguard1 | senza guardie | 130✓ + 85✓ + 206✓ | 3/3 | 421 | 6 cm / 0.8° |
| noguard2 | + rotta fedele | 95✓ + 110✓ + 192✓ | 3/3 | 397 | 6 cm / 0.9° |
| fast4 | + fast + tiraggio | 83✓ + 69✓ + 159✓ | 3/3 | 311 | 8 cm / 0.9° |
| fast5 | idem | 119✓ + 88✓ + 147✓ | 3/3 | 354 | 16 cm / 1.8° |
| fast6 | + rotta appiccicosa | 84✓ + 85✓ + 151✓ | 3/3 | 320 | 6 cm / 0.6° |
| rooms2 | corridoio→studio→soggiorno→cucina | 91✓ + 122✓ + 169✓ | 3/3 | 382 | 6 cm / 0.5° |
| rooms3 | idem | 79✓ + 99✓ + 148✓ | 3/3 | 326 | 6 cm / 0.5° |

      Le tre porte: 624 s al mattino → 311–354 s; le ultime sei sessioni
      18 viaggi su 18, nessuna caduta; le stanze nuove (studio, soggiorno,
      cucina, con la tromba in mezzo) 6/6 al primo tentativo, studio →
      soggiorno a 0,056 m/s resi. Da decidere: QUANDO le guardie tornano
      accese — oggi battute senza, ma con la tromba già sui libri; una
      prima passeggiata in una casa nuova non ha libri. Aperti anche: la
      calibrazione del bordo (registrato 10–16 cm prima), e le tre
      richieste sulla ricerca al boot.
- [x] Opzione: una rotta "appiccicosa" (sera del 2026-09-16, dell'utente).
      La rotta viene ripianificata a ogni fermata e tremola — pochi
      centimetri di posa scelgono un'altra scalinata di costo uguale, un
      drop registrato o cancellato la sposta di una cella, i corner del
      tiraggio si muovono. Fatto (`QK_KEEP_ROUTE`, acceso di default,
      73781f5): la rotta è tenuta e accorciata al corpo a meno che i libri
      siano cambiati, una gamba sia stata rifiutata, il corpo sia a 0,40 m
      da essa, non sia più passabile, o abbia 30 s. Misurata fast6: 320 s
      per le tre porte, come fast4 con meno svolte.
- [x] Il default su mappa congelata (notte del 2026-09-16, dell'utente:
      "rendiamoli default nei viaggi su mappa congelata"). `Body::frozen_map`
      legge la modalità maploc di robotd (`localize`) dall'ack della mappa;
      in un viaggio lì le tre regole sono accese senza pomello — niente
      guardie, rotta seguita, modalità fast — e `QK_NO_GUARDS`,
      `QK_FOLLOW_ROUTE`, `QK_FAST` diventano interruttori a tre vie (`1`
      acceso, `0` spento, assente il default). Mappatura e ricerca al boot
      tengono guardie e fermate: una mappa nuova non ha libri. ATTENZIONE:
      vale anche per la papera vera, il giorno che camminerà una mappa
      salvata in `localize` — lì le gambe di un viaggio sono cieche, la
      mappa e i libri sono ciò che la tiene in piedi. Primo giro senza
      alcun pomello (tour1, camera → studio → bagno): 3/3, 67 + 123 +
      110 s, bagno a 0,05 m veri. Trovato lì, quattro volte, un fantasma:
      la prima gamba dopo un giro sul posto cammina 4 cm nei suoi 1,5 s
      (il gait che si scalda), la regola dello "stallo" l'ha letta come un
      urto e ha iscritto un ostacolo a 0,15 m davanti, la rotta appiccicosa
      gli ha girato attorno negli ultimi centimetri (l'utente: "il tragitto
      viene ricalcolato indietro rispetto alla papera"; il puntino rosso
      nella porta del bagno su costshot). Un urto ora è uno stallo che si
      ripete (`stalls_in_row`); tour2 lo misura.
- [ ] I libri valgono la posa con cui sono scritti (notte del 2026-09-16).
      tour2 (cieco, mappa congelata) ha cancellato il bordo ovest della
      tromba — otto drop in sette secondi — con il corpo davvero a 9–17 cm
      dal bordo e creduto sopra (posa a 12–17 cm in cammino): corretto, un
      percorso cieco non cancella nulla e non deposita corsie (fd8c445).
      Il passaggio di re-iscrizione con le guardie accese (rim1) è stato
      peggio: fermo a nord della tromba con la posa 16–17 cm a ovest della
      verità, i punti del bordo visti dal sensore si sono spostati con
      essa, e la portata di 0,30 m dietro il bordo lungo raggi obliqui ha
      dipinto trenta drop fantasma fino a 36 cm dentro il pavimento del
      corridoio — corridoio sigillato, rotta per la cucina, dove la papera
      si è trascinata l'ostacolo piccolo. Ucciso prima che scrivesse il
      libro; i 39 drop tenuti (copia in private/drives/runs/house2/
      ground-after-tour2.json). Decisione dell'utente: teniamo i 39 così —
      il bordo della rotta cade allora sul bordo ovest stesso, "passa a
      filo, ma passa, al momento". Aperti, in ordine: (1) la portata dietro
      il bordo è sbagliata sui raggi obliqui (dietro il bordo lungo il
      raggio c'è il pavimento accanto al buco) — portata solo quasi
      perpendicolare, o nessuna su una mappa con libri; (2) una regola su
      QUANDO si può scrivere sui libri: solo con la posa buona, e maploc
      non ne dà una misura (il punteggio del giudice a raggi è il
      candidato); (3) gli ostacoli bassi non sono visti né iscritti dalle
      gambe — trascinati.
- [x] tour1/tour2, camera → studio → bagno coi default: 3/3 entrambi,
      67 + 123 + 110 = 300 s e 56 + 119 + 102 = 277 s; bagno a 0,05 e
      0,14 m veri.
- [x] La ricerca al boot guarda prima di camminare (notte del 2026-09-16,
      dell'utente: "rendere il boot più veloce"). Misurato prima: i boot
      di oggi 65–243 s (mediana 176), e quelli da 65 s sono il pavimento —
      i cancelli di maploc (un candidato dopo 1,0 m di corda, un vantaggio
      di 3 finestre, una conferma dopo altri 0,5 m; MAPLOC_HYP_TRAVEL /
      _HYP_LEAD / _CONFIRM_TRAVEL), otto passi di cammino + fermata di 6 s.
      Il resto erano rifiuti: 8–23 nei boot da 170–240 s (calci nel muro
      davanti a cui la papera si sveglia, gambe rifiutate alla tromba,
      giri indietro sulla propria scia), 1–2 in quelli da 65 s. Ora
      (d878834): il primo passo è un'occhiata (una fermata, la testa
      spazza); la gamba va lungo la direzione più libera nel cono
      (ostacoli e bordi di drop in una corsia larga quanto il corpo, dai
      frame della guardia; prima un giro camminato per le direzioni fuori
      dal naso); mai una gamba dentro 0,6 m — chiusa, un giro secondo ciò
      che il gait sa fare verso il lato più libero, una fermata, un'altra
      occhiata; una scia a stima delle fermate, e una direzione che ci
      riporta sopra vale quanto quella distanza; dritto finché c'è un
      metro davanti (ogni svolta è corda non fatta — look6 ha zigzagato
      ±40° per dieci gambe). Su mappa congelata nessun ripiego su mappa
      nuova: la ricerca continua (altri tre budget). Boot su house2, la
      politica com'è ora: look10–12 75 / 79 / 67 s; le versioni precedenti
      look1–8 68 / 94 / 71 / 106 / 110 / 119 / 74 / 67 s — nessun rifiuto,
      posa 2–9 cm a cinque minuti. Cosa ha insegnato la scala, a caro
      prezzo: (a) un giro camminato verso la direzione più libera con
      0,20 m davanti viene rifiutato per sempre (look7 v1, dieci volte) —
      con meno di 0,45 m davanti il giro è sul posto; (b) sul posto il
      gait gira solo in retro con la yaw, e quel giro è un transitorio —
      −11,7°/s su 0,8 s, ~1°/s su 4 s (look7 v2: sei comandi da 4 s per
      7°) — quindi impulsi, uno alla volta, misurati sull'odometria dopo
      1,5 s di pausa, e col gait già in passo un impulso gira 35–55°, non
      9°; (c) un map_step con vx < 0 non fa nulla (la guardia non giudica
      all'indietro): il passo indietro al becco è cieco (`robot.move`);
      (d) **look9 È CADUTA nella tromba**: un impulso in retro cieco
      accanto al buco ha spostato il corpo di 0,5 m — la retro con la yaw
      è incontrollata e la guardia non guarda dietro. REGOLA: con un drop
      in vista niente di cieco e niente all'indietro; solo calci guardati
      (`map_step`, 0,6 s). Tre boot da allora, nessuna caduta; il mattino
      deve alla scala altri cinque prima di fidarsi della regola.
- [x] Boot + tutta la casa in un colpo (2026-09-17 00:07, house1tour):
      boot 116 s (13 passi, 2 rifiuti, due giri da chiusa di 84° e 71°
      con impulsi misurati), poi camera 23 s, studio 104 s, bagno 99 s,
      soggiorno 66 s (dal fianco della tromba), cucina 100 s, corridoio
      35 s — 6/6, 427 s di viaggi, 543 s in tutto, nessun rifiuto, nessuno
      stallo, nessuna cancellazione, nessuna caduta; 7–20 cm veri dai
      goal, posa 8–9 cm / 0,6–1,0° a cinque e dieci minuti.
- [x] Un boot con la schiena al muro (2026-09-17, spawn-bed: nata in
      camera rivolta al letto, nove minuti ferma, mai confermata). I raggi
      (`rays.py`) dicono che lì la guardia vedeva giusto — ostacoli a
      0,58–0,78 m in tutto il cono, nessun drop — e l'errore era mio:
      0,58 m era "chiusa" (soglia 0,6), e gli impulsi in retro l'hanno
      inchiodata al muro dietro. Fatte le due richieste dell'utente: (1)
      uno SCAN DELL'ORIZZONTE al boot quando la prima occhiata non mostra
      un metro davanti — quarti di giro sul posto come gira il panorama
      dell'esploratore (un calcio camminato attraverso la guardia, poi
      yaw sola a ~30°/s, chiusa sull'odometria; il calcio accorciato a
      0,5 s su parola dell'utente, e mette ancora il gait in passo: 85–91°
      per quarto), una fermata e un'occhiata a ciascuno, fermato appena
      un'occhiata mostra 1,5 m di pavimento; poi un giro verso la
      direzione più libera di tutte; (2) il giro sul posto è quel
      calcio-poi-yaw ovunque (prima un passo indietro, cieco e solo senza
      drop in vista, quando la guardia rifiuta il calcio), gli impulsi in
      retro solo per un piccolo giro a destra — il gemello gira a sinistra
      qualunque sia il segno; gambe proporzionate allo spazio (0,45 m ora
      è una gamba, corta). Camera: 185 s, poi 154 s col calcio corto;
      corridoio 79 / 79 / 78 s (8 passi, nessun rifiuto, posa 3–5 cm).
      Ancora visto: "0,19 m tutt'intorno" per un'occhiata dopo un urto
      (tronco inclinato?) — passa all'occhiata successiva.
- [x] I libri, mattino del 17 — misurato, poi due falle chiuse. (1) Il
      residuo della finestra ferma contro la mappa NON misura la verità
      della posa (rim2, 93 finestre accanto alla verità: Spearman −0,42;
      `agreecheck.py`): nessun segnale di qualità della posa nell'uscita
      di maploc, per ora. (2) La falla non era la posa: rim2 (guardie
      accese, posa 1–10 cm) ha re-iscritto tredici punti del bordo, nove
      dentro il buco, e il salvataggio del libro ne ha cancellati dodici —
      contro le CORSIE, che `map_named` fondeva nella scia e che stanno a
      10–15 cm dal bordo; il libro non poteva mai riavere il bordo. Le
      corsie sono una lista a sé (790412a); rim3 ne ha re-iscritti undici
      e li ha tenuti tutti: 51 drop (copia in runs/house2/ground-51.json).
      (3) La portata dietro un bordo si aggiunge solo dove il raggio lo
      colpisce di petto. Poi il giro cieco della casa sui 51: 6/6 —
      camera 47, studio 93, bagno 130, soggiorno 70, cucina 103,
      corridoio 29 s (472 s; boot 79 s), la verità a 20 cm dal bordo
      ovest nel punto più vicino (ieri: sopra), posa 8 cm, libro intatto.
      Il viaggio con le guardie dal fianco della tromba fallisce ancora
      (rim2/rim3: gambe da 421 e 447 s) — il nodo guardie-vs-tromba del
      16, oggi non toccato.
- [x] Una MODALITÀ GUIDA, come funzione (2026-09-17, dell'utente: "il
      giro umano è quasi perfetto; questa modalità deve esserci"). Oggi è
      uno script privato (`drivesetup.sh`) più il registratore ombra, e i
      libri sono venuti dopo, dalle sessioni con le guardie. Voluta in
      quacksat: l'umano guida (app, tastiera, `robot.move` via MCP), la
      papera mappa e scrive i libri strada facendo — i drop della guardia
      iscritti dalle sue fermate, la guardia come rete di sicurezza che
      rifiuta il passo nel buco anche se lo chiede l'umano — e la mappa
      salvata col suo libro alla fine. Ciò che il giro del 2026-09-16 ha
      fatto a mano.
      Fatto (2026-09-30): `map_explore` con `{"watch": true}` — guida
      qualcun altro, l'anatra mette a libro solo ciò che vede a ogni
      sosta (`quack-nav/src/tools.rs`, a9f46e4).
- [x] Il nodo della tromba, 2026-09-17/18 — dove sta. Fatto e tenuto: il
      muro come guida (hug acceso di default, l'asse è la linea del muro
      dalla mappa, la rotta dal lato del muro con 0,25 da un punto del
      bordo); un calcio rifiutato prima fa spazio, e nulla di cieco o
      all'indietro con un drop in vista o sui libri entro 0,8 m
      (pulsazioni solo oltre 0,35); un drop che non lascia spazio è un
      rifiuto da drop; l'allineamento con calcio guardato poi yaw
      (turnprobe: l'impulso camminato girava −1…+18° col suo segno, +13°
      contro, 6 cm avanti ogni volta; calcio-poi-yaw 9–28°/s nel verso
      giusto, 5 cm); un bordo rifiutato tre volte di fila è sigillato per
      il pianificatore, corsie comprese, e la rotta gira intorno. MuJoCo,
      guardie accese, corridoio → soggiorno → corridoio: rim7 3/3
      (213/216 s), rim8 1/3, rim11 metà (237 s andata), rim12/13 0/3 —
      una su tre. Il gemello di carta (`paper30.sh`, regola dell'utente:
      trenta prove prima di MuJoCo) con l'impulso modellato come misurato
      dice lo stesso: 10/30 con entrambi gli allineamenti; con l'impulso
      ideale 21/30 contro 15/30, quindi quel numero era del modello. Il
      margine dal bordo scandito 0,25 → 0,08 sul banco: nessuna caduta,
      nessun guadagno (0,25 il più veloce). VERDETTO: un passaggio di
      0,6 m accanto a un buco, con le guardie, è al limite del gait — non
      sa girare di precisione vicino a un drop — e riesce una volta su tre
      qualunque sia il primitivo. Il sigillo è la risposta (girare dalla
      cucina), ma il gemello di carta non può misurarlo: la sua
      esplorazione non mappa mai il soggiorno (32–36 % in 900 s), e i
      viaggi con `--books` vagano nell'ignoto. PROSSIMO: un mondo
      `--known` per il gemello di carta (mappa piena dall'inizio, come
      house2), poi il sigillo misurato lì e su MuJoCo; i viaggi ciechi non
      sono toccati da tutto questo (house3tour 6/6, 499 s).
      Obsoleto (2026-09-30): superato dal pavimento fidato più sotto; il
      punto della tromba è chiuso in docs/study/baseline-twin.md ("punto
      2 chiuso", tag baseline-twin-2026-09-21).
- [x] Camminare dritto a colpetti — misurato, formula registrata, tenuta
      spenta (2026-09-18, dell'utente: "se tira a destra colpetti a
      sinistra, brevissimi, e raddrizza"). `straightprobe.py`/
      `straightrun.sh` (gemello nuovo per gruppo, in soggiorno verso sud):
      ad anello aperto a vx 0,3 col trim 0,08 il gait deriva +3,5°/s in
      media (−0,1 … +10 — il trim del 6 ora sovracorregge), 1–14 cm di
      deriva laterale al metro; un colpetto di ±1,0 sul filo dentro una
      camminata gira ≈ 50°/s × durata (0,2 s → 10°, 0,3 s → 15°, a
      sinistra un po' più che a destra, erratico oltre 0,3 s: +5 / −18 /
      −48 a 0,5 s); chiuso sulla yaw odometrica ogni 0,2 s — soglia 3°,
      colpetti 0,2 s: 1–3 cm/m, rotta −2 … −7°, 6–9 colpetti in 4 s; 5° /
      0,15 s: 1–3 cm/m, ±4° (un −13), 0–3 colpetti; 4° / 0,1 s: 3–13
      cm/m. Quindi: soglia 4°, colpetto 0,2 s. Nell'esecutore delle gambe
      (`timed_move_held`, `QK_HOLD_HEADING=1`, tolta il 2026-09-30) e nel modello del gemello
      di carta. Sul banco nessun cambio al passaggio della tromba (8/30
      contro 10/30, rumore). Su MuJoCo il giro cieco a sei goal: 634 s con
      la tenuta su ogni gamba non ad arco, 682 s sulle sole gambe dritte,
      contro 472–499 s — le gambe dell'esploratore durano 1–1,5 s, la
      deriva tocca la soglia una volta a gamba e il colpetto da 10°
      risponde: uno zigzag. Tenuta SPENTA di default; la formula è per le
      camminate dritte lunghe (una gamba di corridoio da 3 s e più, una
      modalità guida). Per allinearsi al muro e percorrere dritto un
      corridoio stretto, come chiede l'utente, le gambe dovrebbero essere
      lunghe con la tenuta accesa — un esperimento per la legge del
      passaggio (una gamba tenuta da 3 s invece di due da 1,5).
- [x] Il nodo della tromba, il 18, sera e notte: sonda D fatta
      (allineamento ±30° → +0,4…+5,5° girando a destra, −8…−13° a
      sinistra, dentro la tolleranza di 11° — da stringere a ~7° per la
      sinistra); la gamba tenuta da 3 s c'è (`QK_PASSAGE_HELD`) e su
      MuJoCo non è stata esercitata: rim14 ha sigillato la bocca dopo i
      rifiuti ed È ANDATA INTORNO dalla cucina — la prima volta — poi 2
      min alla porta cucina/soggiorno (0,8 m, presa di sbieco, lo stipite
      nel cono) e il budget di 420 s è scaduto a 1,5 m (`GOTO_MAX_S` in
      speed_test.py, 600 per il giro lungo); rim15 con 600 s: alla bocca
      l'"asse allontanato dal drop" (tre passi da 0,17 rad) ha messo
      l'asse nel muro e ogni allineamento fallito è costato 70 s, quattro
      di fila. La scala della tromba, guardie accese, corridoio →
      soggiorno → corridoio (gambe in s, ✓ entro 0,35 m): rim2
      421✗+64✓+49✓ · rim3 26✓+447✗+142✓ · rim4 24✓+459✗+64✓ · rim5
      17✓+150✓+421✗ · rim6 24✓+423✓+422✗ · **rim7 22✓+213✓+216✓** · rim8
      48✓+433✗+109✓ · rim9 6✓+420✗+119✓ · rim10 21✓+453✗+144✓ · rim11
      24✓+237✓+434✗ · rim12 25✓+424✗+440✗ · rim13 27✓+453✗+441✗ · rim14
      20✓+423✗+424✗ · rim15 27✓+461✗. LA MIGLIORE: rim7 (commit 67b44a1 —
      giro calcio-poi-yaw, passo per fare spazio, margine dal bordo 0,15
      nel passaggio, vecchio allineamento a impulsi, niente hug, niente
      sigillo, pianificatore a 0,17 dal punto del bordo), l'unica andata e
      ritorno; rim11 (muro come guida) la migliore andata dopo di lei.
      Tutto ciò che è venuto dopo rim11 (allineamento a calcio, sigillo,
      asse del muro dell'hug, gamba tenuta) ha misurato peggio su MuJoCo e
      non meglio sul banco con l'impulso misurato (10/30 in ogni caso).
      Per migliorare da rim7: rifare la configurazione di rim7 tre volte
      per conoscerne il tasso vero (rim8 era lo stesso codice e ha
      fallito), poi cambiare UNA cosa alla volta, prima sul banco — il
      costo dell'allineamento (70 s a fallimento) e l'asse spinto nel muro
      sono i due guasti con un nome.
      Obsoleto (2026-09-30): come sopra — pavimento fidato; punto 2 di
      baseline-twin chiuso (tag baseline-twin-2026-09-21).
- [x] rim7 riprodotta (2026-09-18, mezzogiorno): la sua configurazione
      esatta (`QK_PASSAGE_HUG=0 QK_ALIGN_KICK=0 QK_PASSAGE_HELD=0
      QK_PASSAGE_CLIFF_MARGIN_M=0.15 QK_SEAL=0`, e il raggio del drop del
      pianificatore 0,12 con `QK_DROP_PLAN_RADIUS_M`) altre cinque volte su
      MuJoCo, guardie accese, corridoio → soggiorno → corridoio: soggiorno
      0/5 (459, 420, 425, 436, 424 s), nessuna caduta. Con rim8, sei
      repliche e nessuna andata e ritorno: il 3/3 di rim7 era un'estrazione
      su sei. VERDETTO, definitivo per questo mese: il passaggio con le
      guardie accanto alla tromba riesce una volta su cinque in ogni
      configurazione provata (rim2–15 e le repliche), e il banco con
      l'impulso misurato concorda; è il gait (niente giro preciso sul posto
      accanto a un drop), non le regole. Ciò che regge: i viaggi ciechi sui
      libri (6/6, 472–499 s), il giro intorno col sigillo (rim14: la rotta
      dalla cucina, budget 600 s per finirla), e la modalità guida per
      scrivere i libri. Il passaggio resta aperto come studio, non come
      compito: `queue-rim7.sh` lo ripete.
      Obsoleto (2026-09-30): come sopra — pavimento fidato; punto 2 di
      baseline-twin chiuso (tag baseline-twin-2026-09-21).
- [x] PAVIMENTO FIDATO — l'idea dell'utente (2026-09-18 pomeriggio): "in
      esplorazione usare Dijkstra verso il punto conosciuto più lontano e
      seguire il tragitto come nei giri ciechi; se funziona vale ovunque".
      Misurata sul banco prima di tutto (trenta prove, esplora poi il
      soggiorno oltre la tromba): guardie accese 14/30, 0 cadute; gambe
      cieche col bordo NON sui libri 23/30 ma 7 cadute; cieche col bordo
      sui libri 6/30, 3 cadute — tutte calci/impulsi ciechi da 0,6–1 s
      sul bordo est; MuJoCo cieca su mappa congelata coi libri 54/54
      gambe, 0 cadute. Dunque il giro cieco non si fida di Dijkstra ma di
      Dijkstra su una mappa che ha i buchi sui libri, con una posa da
      6 cm. La forma che regge: una gamba è cieca solo sul pavimento che
      il sensore ha giudicato da una fermata (visto, bordo iscritto) o
      che il corpo ha percorso; guardata altrove; calci e impulsi vicino
      a un drop iscritto restano guardati. Alla tromba: una fermata alla
      bocca iscrive il bordo, la gamba cieca percorre il passaggio a 20 cm
      — ciò che la guardia oggi rifiuta (1 su 5) — purché il bordo sia
      iscritto con la posa buona (i 17 cm di rim1 erano veleno). Il
      bersaglio resta la frontiera (il punto più lontano è la richiesta
      del boot). Le parole dell'utente (più tardi lo stesso giorno): "in
      esplorazione le fermate sono prioritarie; l'idea si aggancia dopo
      che la papera ha mappato correttamente muri e buche" — quindi una
      rotta verso la prossima frontiera è cieca sul tratto già mappato
      (muri sulla mappa, buche sui libri) e guardata, con la sua fermata,
      solo sull'ultimo tratto verso l'ignoto. Cosa porta: passaggi stretti
      in esplorazione e nelle case senza libri, meno rifiuti; le fermate
      restano. PIANO (lunedì 2026-09-21, coi giri guidati): il gating sul
      gemello di carta, trenta prove, cadute = veto; poi MuJoCo su una
      casa fresca dal corridoio, contro explmap1 (46 min, corridoio sud al
      22°).
      Fatto (2026-09-30): costruito, vedi la voce seguente —
      `quack-nav/src/explore/trusted.rs` (6e702e9 nella storia del
      satellite, 766814a qui).
- [x] PAVIMENTO FIDATO, costruito e misurato (2026-09-18 pomeriggio/sera,
      commit 6e702e9, e889ffc, 091a7f4). `explore/trusted.rs`: celle da
      5 cm percorse dal corpo (0,10 attorno alla scia) o giudicate
      pavimento dai frame di una fermata (lungo ogni raggio fino a 0,9 m,
      o 0,12 prima del bordo / ostacolo visto); una gamba la cui traiettoria
      nel modello del gait, fianco compreso, sta lì sopra — e che i LIBRI
      lasciano libera (un raggio tra due colonne sfiora il bordo e "vede
      pavimento" 7 cm oltre) — cammina cieca; calci e impulsi mai;
      mappatura e viaggio guardato (`QK_TRUSTED_FLOOR`). La precisazione
      dell'utente rispettata: le fermate restano, la guardia tiene l'ultimo
      tratto verso l'ignoto. Ne discende anche: un passo indietro sulla
      propria scia è permesso con un drop in vista (la ricerca al boot è
      stata ferma sette minuti sul bordo nord senza via d'uscita, rim16).
      Banco: esplora + soggiorno 17–20/30 (mediana 88–98 s, 0 rifiuti)
      contro 14/30 (117 s), 0 cadute in 150 corse; esplorazione da sola
      stessa copertura, corridoio sud oltre la tromba raggiunto il doppio
      delle volte. MuJoCo, guardie accese, corridoio → soggiorno →
      corridoio: rim18 3/3 (28, 287, 155 s, 34 gambe cieche, 7 rifiuti,
      18 cm dal bordo); trust1 andata ✗; trust2 andata ✓ 151 s (record con
      le guardie), ritorno ✗; trust3 andata ✗ — ma ha sigillato la bocca,
      è andata intorno dalla cucina con 42 gambe cieche ed è scaduta alla
      porta cucina/soggiorno. Quindi il passaggio in sé si percorre cieco
      quando il corpo arriva alla bocca allineato; i fallimenti sono tutti
      lo stesso — alla bocca col buco in vista la legge del passaggio
      chiede un giro di 80°, il calcio è rifiutato, gli impulsi girano 10°,
      ogni allineamento costa 70 s e fallisce. PROSSIMO (lunedì):
      "arretrare per girare" — con un drop in vista e il calcio rifiutato,
      indietro sulla scia (fidata) di 0,3 m fin dove il drop esce dalla
      corsia della guardia, girare lì col calcio, rientrare allineata; e la
      porta cucina/soggiorno per il giro intorno.
- [x] ARRETRARE PER GIRARE, costruito e misurato (sera del 2026-09-18,
      commit 7568b6e, 36b27d9). Il calcio rifiutato accanto a un drop
      arretra lungo la scia — validata sul pavimento fidato, perché la scia
      è troppo rada (cinquanta punti, il più vicino dietro a 12–15 cm) — di
      circa 0,3 m, poi calcia lì; niente yaw a vuoto accanto a un drop
      (girava 2°/s per 10 s a tentativo, 70 s per allineamento); impulsi in
      retro ammessi sul pavimento fidato qualunque sia la distanza del
      drop; il controllo della rotta ignora un ostacolo visto accanto a una
      rotta su pavimento fidato (il muro ovest, tredici ripianificazioni
      alla bocca). MuJoCo, guardie accese, corridoio → soggiorno →
      corridoio: retreat6 3/3 (28, 132, 173 s — record con le guardie, rim7
      era 213/216), retreat7 3/3 (24, 237, 227 s), retreat8 andata ✗
      (sigillo, giro dalla cucina, scaduta a 600 s). Con rim18 e trust2: il
      passaggio guardato accanto alla tromba è ora 4 andate su 6 e 3
      andata-e-ritorno su 5, contro 1 su 5 stamattina; nessuna caduta
      (banco 20/30, 0 cadute su 30). Ciò che fallisce ora è la porta
      cucina/soggiorno del giro intorno entro il budget — la stessa di
      rim14.
- [x] Sera del 18, dopo "arretrare per girare": il giro cieco a sei goal
      rifatto 6/6, 534 s (51, 105, 129, 101, 107, 41), nessuna caduta —
      nessuna regressione dalle modifiche al gait di oggi (il pavimento
      fidato è spento in modalità cieca). Con le guardie, corridoio →
      studio → cucina → soggiorno: studio 91 s ✓ (dalla sua porta di
      0,8 m), cucina 198 s ✓ (oltre il lato nord della tromba e la porta
      cucina del corridoio), soggiorno ✗ — 3,5 min alla bocca della
      tromba, il sigillo, il giro dalla cucina, la porta cucina/soggiorno
      PASSATA in 1,5 min (la prima volta con le guardie), dentro il
      soggiorno, e il budget scaduto a 1,7 m dal goal. Quindi il giro
      intorno funziona da capo a fondo e vuole un budget proporzionato
      alla rotta (una bocca fallita 3,5 min + 10 m a 0,03 m/s), o un
      sigillo più rapido. `GOTO_MAX_S` per gli script.
- [x] Punto 1, i libri e la posa (mattino del 2026-09-19). Un segnale di
      qualità della posa è stato costruito e misurato: a ogni fermata gli
      ostacoli visti contro i muri mappati — distanza mediana e uno
      scan-match intorno alla posa (±0,30 m, ±10°; `explore/fit.rs`,
      `fitcheck.py`). Tre sessioni, 64 fermate accanto alla verità (pose
      1–17 cm): nessuna correlazione (ρ −0,39, −0,48, +0,03). VERDETTO: un
      ToF 8×8 su una mappa a 5 cm non distingue a una fermata una posa a
      3 cm da una a 17; non c'è un segnale per fermata con cui vincolare i
      libri. Tenuto come diagnostica nel log e nello stato. Ciò che ferma i
      fantasmi di rim1, con la regola del pavimento fidato dell'utente: un
      punto di drop che cade su pavimento PERCORSO dal corpo non viene
      iscritto (un buco non è dove la papera ha camminato; il pavimento
      visto non vale — ha lo stesso errore di posa del frame). Banco 20/30,
      0 cadute; veto1 su MuJoCo libri 51 → 58, nulla vietato a 6–13 cm di
      posa. Il rischio residuo resta quello: una mappa congelata con la
      posa da fermi a 15 cm e oltre iscrive il bordo 15 cm spostato, e solo
      il giro umano o una seconda sessione con posa migliore lo corregge.
- [x] Punto 5, persa in localize (2026-09-19). Tre parti. (1) maploc
      (worktree 6bbd19d): la ricerca globale senza rinuncia del boot
      finisce con la conferma — una "persa" successiva cerca entro un
      metro e rinuncia dopo otto finestre, così l'alias a 77° di lane1
      dall'altra parte della casa non può ripetersi. (2) L'esploratore: su
      mappa congelata i libri sopravvivono a un salto della posa (sono
      della mappa; svuotarli mandava la gamba cieca successiva sulla tromba
      senza nulla sui libri). (3) La scoperta, con uno strumento di
      rapimento sul gemello (`kidnap.py`, `losttest.sh`: la papera spostata
      di 0,6 m lungo il corridoio a metà viaggio, senza avviso): l'errore
      di posa lì è INVISIBILE a maploc — uno spostamento longitudinale in
      un corridoio non ha una feature che lo riveli; maploc si è dichiarata
      persa, ha cercato vicino, ha proposto la posa creduta stessa, ha
      ripreso non verificata, e i 0,6 m sono rimasti fino alla fine (lost3,
      lost6). Ciò che ha tenuto in piedi la papera: il sensore. I frame ora
      si giudicano anche in cammino (marchiati `moving`; ogni query da
      fermi invariata), una gamba cieca è rifiutata per un buco vero nella
      sua corsia, e un buco in vista entro un metro chiude la modalità
      cieca per tutto finché non esce dalla vista. lost4 (senza frame in
      cammino) è caduta; lost5 (impulsi ciechi dopo il rifiuto) è caduta;
      lost6: nessuna caduta, soggiorno raggiunto a 35–48 cm dal bordo con
      0,65 m di errore, goal mancato di 0,5 m senza saperlo. Banco: cieca
      coi libri 29–30/30, 0 cadute in 90 corse. Giro cieco 566 s, 6/6.
      RESTA APERTO, di maploc: un errore di posa lungo un corridoio si
      ripara solo quando una feature entra in vista, e la rinuncia lo
      lascia lì — il goal viene mancato; il viaggio dovrebbe chiudersi con
      una fermata-e-conferma al goal.
- [x] Punto 6, ostacoli bassi e dinamici (pomeriggio del 2026-09-19;
      dell'utente: "in casa la gente sposta e lascia cose sul
      pavimento"). Misurato prima (`lowprobe.py`, un cubetto di 7 cm e una
      palla di 8 cm a 0,3–1,1 m davanti): da fermi entrambi letti come
      ostacoli a 0,22 m da 0,3 e 0,37 da 0,5 — visti bene; oltre 0,6 m
      sono nella nuvola ma il "più vicino" della guardia è un muro; in
      cammino nulla (i frame non erano giudicati). Il gemello ha avuto due
      op per questo (`place_object`, `object`; `placeobj.py`,
      `objtruth.py`, `dyntest.sh`: un cubetto posato davanti alla papera in
      cammino, la sua verità letta alla fine). Costruito: la guardia degli
      ostacoli in cammino — gamba cieca rifiutata per qualcosa di basso in
      una corsia larga quanto il corpo, entro l'avanzamento della gamba +
      0,25, in un cono di ±15°, visto da due frame, non su un muro mappato;
      e una cosa entro 0,35 m chiude la modalità cieca anche per i calci.
      La scala che l'ha formata: dyn1 (0,6 m) fermata a 0,30; dyn2 (0,4 m,
      portata fissa) ci è passata sopra; dyn3 fermata a 0,28; house15tour
      27 rifiuti su stipiti a 17–27° → il cono; dyn4 (corsia 0,08) mancato
      → 0,12; house16tour la porta cucina 272 s → muri mappati esclusi;
      dyn7 il calcio del giro ci è passato sopra → niente calci ciechi con
      una cosa davanti; dyn8, dyn9: cubetto intatto, goal raggiunto. Giro
      cieco dopo 517 s, 6/6, nessuna caduta; banco 29/30. Ciò che resta,
      onestamente: una cosa che compare di fianco o dietro la spazzata
      della testa non è vista; una persona che si muove è un muro che si
      muove — il controllo della rotta ripianifica intorno a ciò che una
      fermata vede, nulla insegue un bersaglio.
- [x] Punto 7, esplorazione fresca rimisurata (sera del 2026-09-19; la
      sessione `roomgrow` come explmap1, 46 min: prima occhiata 600 s, poi
      porta del soggiorno, porta del bagno e cucina). explmap2: 40 min, 6
      stanze su 7 (mai lo studio), muri 56 % (explmap1 70 %), posa fino a
      35 cm / 8° — sei minuti ferma contro il muro ovest accanto alla
      tromba per il divieto di retro entro 0,8 m, col sensore che diceva
      0,19 m davanti: il passo indietro CORTO ora è giudicato dal controllo
      di traiettoria dei libri (corretto). explmap3: 50 min, tutte e 7 le
      stanze, muri 61 %, posa 4–12 cm / ≤ 1,4°, nessuna caduta — ma "un
      passaggio troppo stretto" rifiutato duecento volte sullo stesso punto
      da un frame vecchio otto secondi: ripetuto, la papera gira verso il
      lato più libero (corretto). explmap4: al 5,6° minuto la papera è
      entrata IN CAMERA tra il letto e i comodini (posa 12 cm, giusta) e
      maploc ha dichiarato il tracking perso — "le scansioni contraddicono
      la mappa, residuo 0,35" — ogni trenta secondi per il resto della
      sessione (quarantena, persa, rinuncia, ripresa non verificata, di
      nuovo contraddizione); quacksat, avvisata "non sicura della
      posizione", è rimasta ferma quattro minuti e le tre gambe delle
      stanze sono state rifiutate. NUOVO e serio per le case arredate: il
      watchdog di maploc legge l'arredo basso visto da vicino (un letto da
      20 cm) come contraddizione della mappa e in modalità mappatura non ne
      esce; la posa era giusta per tutto il tempo. Non è una regressione
      delle modifiche della settimana (explmap1 non era mai entrata così a
      fondo in camera); il divario di qualità della mappa (56–61 % contro
      70 %) è in parte la rotta che la papera ha preso (ovest prima) e in
      parte gli stalli sopra. PROSSIMO: (a) la regola "persa" di maploc in
      mappatura — una contraddizione da cose sotto 30 cm è arredo, non
      posa persa (richiesta upstream); (b) quacksat: quando maploc resta
      persa con posa stabile e fit buono, continuare a mappare invece di
      stare ferma; (c) rifare explmap ×3 per il tasso vero.
      FATTO (notte del 2026-09-19 → 20): (a) il cane da guardia di maploc
      conta solo i raggi lunghi (≥ 0,7 m; una contraddizione da cose sotto
      i 30 cm è mobilia, worktree d22e403) — explmap5 con questo: 44 min,
      6 stanze su 7 (mai la camera), muri 58 %, ZERO "tracking lost"
      nella sessione, posa 5–27 cm a metà sessione, nessuna caduta;
      (b) quacksat: una posa non fidata che sta ferma 20 s con un fit
      sotto 0,10 è "stabile non fidata" — continua a mappare, con le
      guardie, una sosta e un fit a ogni giro (`STABLE_UNTRUSTED_S/FIT_M`);
      (c) il tasso vero vuole altre sessioni (explmap2–5: 6/7, 7/7, ✗
      persa, 6/7; muri 56–61 %).
- [x] La notte del 19 → 20, i punti rimasti in un passaggio (l'istruzione
      permanente dell'utente: correggi, testa, nessuna regressione,
      commit). Costruiti e misurati, prima la carta (cieco 29/30 e
      guardato 15/30, entrambi identici all'ultimo commit, 0 cadute) poi
      MuJoCo: (3) il budget del giro largo — un bordo sigillato aggiunge
      300 s al budget del viaggio, una volta (`GO_ROUND_EXTRA_S`); (4) il
      boot in cucina — un'occhiata fresca chiusa dove la scansione aveva
      visto spazio prende la gamba della scansione; gli impulsi di retro
      che girano 5° da fermi per una richiesta di 34° (quattro giri,
      100 s) passano al calcio e allo yaw per il giro lungo; la cucina
      375 → 344/332 s; (8) l'allineamento a sinistra — una tolleranza
      sinistra più stretta (0,12 rad) costava arrivi alla carta (27/30
      cieco, 13/30 guardato contro 29 e 15), quindi è un knob
      (`QK_ALIGN_TOL_LEFT_RAD`, di default lo 0,2 comune; tolta il 2026-09-30) per il gemello,
      non un default; (10) il mondo `--known` del gemello di carta: la
      mappa è quella del mondo, congelata, niente esplorazione — le
      bench dei viaggi, finalmente (`KNOWN=1 paper30.sh`): cieco 20/30
      dal corridoio, guardato 0/30 — il sigillo arriva dopo tre rifiuti
      e il budget cresce, ma l'isola e gli sgabelli della cucina di carta
      chiudono la porta cucina/soggiorno da nord (un varco di 0,2 m),
      quindi il giro largo lì non ha strada: geometria del mondo, non
      l'esploratore; l'arrivo — "arrivata" giudicato sulla posa DOPO la
      sosta: una correzione che la sposta via dal goal manda avanti il
      viaggio, una volta (il fit era stato provato come giudice e falliva
      ogni arrivo a 0,16–0,20 per nulla, house18tour 645 s — non correla
      con la verità, punto 1); la gamba cieca chiede una posa fidata.
      Negativo nuovo dalla scala di boot: nata nello studio, la papera si
      è INCASTRATA sullo stipite della porta dello studio — 0,10 m tutto
      attorno, la retromarcia non muoveva nulla, la posa ferma al
      centimetro per otto minuti (spawn-off, nessuna conferma in 700 s;
      128 s il giorno prima). Correzione: chiusa tre volte di fila senza
      muoversi e senza buche in vista, un calcio camminato con lo yaw,
      cieco (`wedged`); lo studio 117 s dopo. MuJoCo dopo tutto questo:
      il giro cieco a sei goal house19tour 6/6, 549 s (41, 103, 132, 87,
      133, 53), nessuna caduta; la scala di boot — camera 111 s (154),
      soggiorno 112 s (83), bagno 159 s (125, una scansione per una
      prima occhiata di 0,98 m), studio 117 s (128), cucina 332 s (375);
      posa a cinque minuti 4–8 cm. Guardato, corridoio → soggiorno →
      corridoio: goround1 andata — sigillo a 3 min, budget cresciuto a
      900 s, alla porta cucina/soggiorno a 7,5 min quando l'attesa di
      460 s di `speed_test.py` l'ha tagliata (corretto: lo script aspetta
      il budget più l'estensione); goround2 andata ✗ — DIECI MINUTI alla
      bocca e nessun sigillo: 172 giri rifiutati accanto alla buca
      ("nessuna via indietro; nessun giro qui") e solo una GAMBA
      rifiutata per la buca contava per il sigillo — corretto, dodici
      giri rifiutati accanto a una buca senza una gamba in mezzo
      sigillano il bordo come le gambe (`TURNS_REFUSED_SEAL`); goround2
      ritorno — sigillo, giro largo per la cucina e 14 min alla porta
      cucina/soggiorno DAL LATO CUCINA ("nessuna via al goal da qui", la
      rotta che oscilla 3,0/5,25 m con la posa): gli sgabelli davanti a
      quella porta sono il varco da 0,2 m del mondo di carta anche in
      MuJoCo. Quindi il giro largo per la cucina è una via solo dal lato
      soggiorno; dal lato cucina è il negativo della notte. goround3,
      con il sigillo per giri: 3/3 (28, 246, 266 s) — andata per il
      passaggio, ritorno sigillato al bordo sud-ovest e attorno per la
      via corta. Nessuna caduta in nessuna corsa.
- [x] Punto 2, la bocca della tromba — le tre prove e quella che ha
      retto (pomeriggio del 2026-09-20; dell'utente: "proviamo tutte e
      tre, analizziamo, poi decidiamo"; poi "procediamo con la D,
      risolviamo i problemi sul gemello"). Misurato sul mondo noto del
      gemello di carta, guardie accese, sigillo spento, così si misura
      il solo passaggio (riferimento 24/30, 396 s, 83 rifiuti): (A) una
      sosta di approccio 0,5 m prima della bocca, allineamento lì —
      20/30, peggio, rimossa; (B) `QK_MOUTH_AIM`, fuori dalla linea
      centrale alla bocca la mira è la linea 0,4 m avanti — 29/30,
      116 s, 0 rifiuti, ma su MuJoCo non si attiva mai, perché i libri
      coprono tutto il bordo e il passaggio non è mai letto "alla
      bocca"; un knob; (C) `QK_TRUSTED_KICK`, il calcio corto cieco su
      pavimento fidato col buco in vista — 28/30, non più veloce; un
      knob. Ciò su cui MuJoCo falliva davvero (mouthB1): l'ASSE del
      passaggio oscillava tra −2,0 e −2,9 da una sosta all'altra — la
      linea del muro letta come la direzione del raggio più vicino
      ruotata di 90°, a 10–13 cm da un muro seghettato dalle celle di
      5 cm, una cella valendo 25–50° — cinquanta allineamenti, le gambe
      dritte dentro il muro. (D) `QK_WALL_FIT`: la linea stimata sulle
      CELLE di muro (la facciata entro 0,25 m dalla più vicina, una PCA
      sui centri delle celle; i colpi dei raggi sono quantizzati a mezza
      cella e davano qualche grado a caso, 5/30), e la direzione tenuta
      piegata verso la linea (inseguimento 0,5 m avanti, ±0,35 rad) —
      l'asse esatto da solo camminava a 8 cm dal bordo, perché i 15° di
      inclinazione dell'asse vecchio erano per caso la correzione
      laterale (3/30). D: 30/30, 106 s, 0 rifiuti; B+D uguale; il bench
      standard 15 → 18–23/30. D è il default del viaggio guardato.
      MuJoCo con D (guardie accese, corridoio → soggiorno → corridoio,
      boot da 60 s ogni volta): asse stabile (3–4 allineamenti per
      andata contro 8–10), e ogni fallimento un difetto a sé, corretto
      man mano — (i) una gamba da 3 s rifiutata per un bordo a 0,58 m
      per UN centimetro, tre volte in un secondo sul posto, e il sigillo
      per questo (mouthD3): le gambe, cieche e guardate, si accorciano
      per finire al margine dal bordo visto (`BLIND_LEG_MIN_S`; solo il
      viaggio guardato, il cieco ripianifica ed è più veloce), e un
      rifiuto per drop conta di nuovo per il sigillo solo dopo 5 cm di
      moto o 5 s (`DROP_REFUSAL_MOVED_M/AGAIN_S`); (ii) il bordo
      sigillato con la papera a 0,42 m dal punto, dentro l'inflazione, e
      "nessuna via al goal" per sempre (rimD1): la partenza del planner
      cerca una cella percorribile fino a 1,5 m (`START_REACH_FAR_M`);
      (iii) la fine di un muro a 0,13 m incolpata a un bordo a 0,56 m
      ("no room" nomina il drop se ce n'è uno entro 0,6 m), sei rifiuti
      per drop sul posto, allargato, sigillato, mandata attorno alla
      casa (rimD3): il rifiuto nomina il limite più vicino; (iv) i
      viaggi guardati SCRIVEVANO il libro di terra — i 58 drop di house2
      sono diventati 66 in tre corse, i punti di rifiuto della guardia
      iscritti con la posa del momento, fino a 0,7 m dentro il
      corridoio, e rimE2 è stata rifiutata per loro: su mappa congelata
      con libro di terra un drop si iscrive solo entro 0,20 m da uno già
      iscritto (`DROP_CONFIRM_M`), e il libro riportato a 58
      (`runs/house2/ground-58-2026-09-20.json`). Andata-ritorno: mouthD
      ✗✓ ✓✗ ✗(giro ✓)✓; rimD ✗✓ ✓✓ ✓✗; rimE1 ✓✓ (271, 226 s, nessun
      sigillo); nessuna caduta. Resta aperto alla bocca: l'approccio dal
      lato est del corridoio arriva 12 cm a est della linea sul drop
      d'angolo (mouthD1) — la rotta, non la legge.
      SERA: i libri e la posa, ancora. Anche iscritto solo entro 0,20 m
      da un drop già nei libri, il bordo veniva RE-ISCRITTO spostato
      dell'errore di posa di ogni corsa e camminava dentro il passaggio
      (39 → 58 → 62 in tre corse; rimG3 dieci minuti senza più una
      corsia fra libri e muro): un viaggio su mappa congelata col suo
      libro di terra ora non iscrive alcun drop — il libro di terra lo
      scrive la sessione di mappatura. E la posa nel passaggio varia da
      corsa a corsa: 3–5 cm medi nelle corse passate (retreat6,
      goround3, rimE1), 7–9 cm medi con punte di 13–17 cm in quelle no
      (rimD1, rimF1, rimG1) — maploc ha tenuto un errore laterale di
      16 cm per 80 s senza correggerlo (un solo muro, dall'altra parte
      il buco). Il gemello di carta ha avuto `--bias dx,dy` (un offset
      costante del frame della mappa, posa riportata = verità + bias) e
      lo riproduce: con D il passaggio nel mondo noto è 30/30 a 10 cm,
      25/30 a 15 cm ovest, 13/30 a 15 cm est, 13/30 a 20 cm; i lati dal
      sensore in min con la mappa 26, 9, 0/30; in sostituzione
      (`QK_PASSAGE_SENSOR=2`, nuovo) 24, 6, 13/30 — il ToF guarda
      avanti e il muro di fianco lo vede solo a tratti. Nessuna caduta
      in 720 prove: la guardia regge, il planner non passa. Quindi il
      punto 2 ora è un enunciato: LA BOCCA PASSA SE LA POSA È ENTRO
      10 CM; oltre è di maploc, non della legge del passaggio (punto 1).
      I dodici andata-ritorno della giornata: il passaggio 1 su 2; i tre
      di chiusura sul libro a 39 con i viaggi che non scrivono: rimH —
      3/3 andata-ritorno, SEI passaggi su sei, nessun sigillo, nessuna
      caduta, il libro ancora a 39 (andata 304, 223, 196 s; ritorno 169,
      155, 248 s; posa nel passaggio 7 cm medi, 11 cm max). Il record
      guardato resta quello di retreat6 (132/173 s); il passaggio ora si
      fa ogni volta che la posa lo permette.
- [x] Lunedì 2026-09-21 mattina: ripresi i viaggi ciechi, rimessi a
      posto i libri, e il giro guidato che li scrive (il piano
      dell'utente). Due CADUTE all'angolo nord-ovest della tromba nel
      giro cieco, entrambe fatte dalla notte: il libro a 39 (quello
      dell'utente del 17, `ground-after-tour2`) NON ha punti sul bordo
      ovest — i primi giri ciechi passavano il bordo entro `STRIKE_M`
      0,15 e il colpo della scia li ha cancellati, come l'utente
      ricordava — e la notte aveva spento ogni iscrizione su mappa
      congelata, voti delle soste e punti dei rifiuti insieme; gli
      undici giri senza cadute avevano entrambi (house20tour, tutto
      spento; house22tour, solo i rifiuti spenti: il bordo rifiutato mai
      nei libri, la rotta è rimasta, la gamba di passaggio è entrata nel
      buco). Ora: il viaggio cieco iscrive come ha sempre fatto; solo il
      viaggio GUARDATO non iscrive nulla da un rifiuto (dove lo
      strisciamento è stato misurato); il libro a 66 (della notte, 12
      punti ovest di cui 8 a 15–25 cm dentro il passaggio) ha chiuso la
      papera nel passaggio (house21tour: rifiutata da un drop iscritto a
      5 cm, nessun passo indietro concesso); il libro a 51 (del 17,
      11:00, sette punti ovest a x −0,39…−0,51 — il bordo è a −0,40) è
      quello giusto: house24tour 6/6, 519 s, nessuna caduta, libro
      invariato. I due occhi dell'utente sulla rotta: (1) la rotta tirata
      tagliava fino al bordo — il tiraggio può scostarsi 0,20 m da
      Dijkstra — quindi un tratto raddrizzato ora non si avvicina a un
      drop iscritto più della rotta che sostituisce (inchiodarla a una
      cella di Dijkstra vicino ai drop faceva zigzagare la mira sulla
      scala, mondo noto 7/30); (2) Dijkstra stesso stava al bordo perché
      le celle di CORSIA (la scia camminata, posata lungo il bordo dai
      giri ciechi) erano esenti dal prezzo di vicinanza a muri e drop —
      ora le corsie lo pagano. Carta: mondo noto cieco 20 → 22/30,
      guardato col sigillo 30/30 invariato. IL GIRO GUIDATO:
      `robot.map_explore {"watch": true}` — un job di sorveglianza non
      comanda nulla, segue la scia, e a ogni fermata di 2 s vota i drop
      dei frame come la sosta di una gamba; `drivewatch.sh` fa il boot
      sulla mappa salvata e passa il gemello a `teleop.py`. L'utente ha
      guidato la tromba (stairwell1, 29 soste): 3 punti di bordo votati
      (l'angolo nord-ovest, due a sud-ovest), e il colpo a 0,15 ha
      cancellato OTTO punti veri del bordo a cui la guida era passata a
      20–30 cm — la regola dell'utente: cancellato solo dove ci è
      passata col corpo — `STRIKE_M` 0,06, che ha cancellato i due punti
      davvero calpestati (17 e 26 cm dentro il pavimento). Il libro
      guidato: 52 (`runs/house2/ground-52-guided-2026-09-21.json`, ora
      il riferimento): house25tour 6/6, 485 s, nessuna caduta, libro
      invariato. Visto su di esso: il FIANCO della papera ha urtato un
      cubetto basso a 15–20 cm di lato durante una gamba cieca (obj_3
      alla bocca nord del passaggio) — la guardia degli ostacoli in
      cammino guarda solo la corsia davanti; gli ostacoli di lato nelle
      gambe cieche restano aperti (punto 6). Inoltre: macOS svuota
      `/tmp/dsm/maps/` dei file non toccati da tre giorni a mezzanotte
      (house2.session sparita); una copia sta in `runs/house2/`.
- [x] Lunedì pomeriggio: i dati derivati dal giro guidato, e le soste
      fitte accanto ai drop. Da stairwell1 (293 s, 11,5 m, cinque
      marcatori attorno alla tromba): la corsia tenuta dall'utente — il
      centro del corpo a 0,35 m dal bordo vero nel passaggio ovest
      (0,31–0,41), 0,30–0,31 a est e a sud, cioè il fianco a 20–24 cm dal
      bordo, quel che chiede la guardia, e 0,19 dal muro ovest (il muro
      come guida); la posa guidando piano con una sosta ogni 30–40 cm —
      4,8 cm medi su tutto il giro, 1,6 cm medi (2 max) nel passaggio
      ovest contro 7–17 cm dei viaggi guardati; i tre punti di bordo
      votati vengono dalle due soste con posa a 1–2 cm, e sono esatti o
      7–11 cm conservativi. Misurato (l'utente: prima misure, modifiche
      se migliora): gambe ≤ 2 s e soste da 6 s entro 1 m da un drop
      iscritto, A/B sull'andata-ritorno guardato, tre coppie interlacciate
      sul libro 52 — passaggi 6/6 contro 5/6, nessun sigillo contro 30
      (base3: sigillo, giro largo fallito, 901 s), rifiuti 3/13/14 contro
      17/28/56, posa nel tratto 5,6–6,5 cm medi contro 7,0–8,9, i picchi
      di 12–14 cm invariati, i passaggi riusciti un quarto più lenti
      (mediana 283 s contro 224). Non i 2 cm della guida: i picchi
      vengono da altro (i giri sul posto, 16–29 per andata in entrambi i
      casi). Reso default del viaggio guardato (`DROP_STAND_S`,
      `DROP_LEG_S`; i knob restano); mappatura e viaggio cieco intatti.
      Sempre dal pomeriggio: la ricerca al boot è stata nove minuti ferma
      45 cm a nord della tromba, lo stesso sguardo ogni sei secondi — il
      calcio del giro rifiutato, in silenzio, con la buca davanti (il
      primo tentativo di dense1): tre sguardi così di fila con una buca
      davanti al becco fanno un passo indietro cieco (allontanarsi da una
      buca davanti è allontanarsi; la regola contro la retro cieca era per
      la buca di fianco, look9).
- [x] Lunedì sera: i giri sul posto accanto al bordo — misurati, e non
      sono la causa. Le tracce di posa (1 Hz) di undici corse accanto ai
      loro log: 168 giri nel tratto (43 allineamenti, 94 giri verso la
      mira, 31 "no room") cambiano l'errore di −0,4…0 cm ciascuno,
      1272 s di rotazione −0,002 cm/s — i giri non aggiungono nulla. I
      16 picchi sopra i 10 cm si scompongono così: cammino +56,6 cm in
      451 s (0,125 cm/s, 2,5× la media), giri +19,3 in 314 s, soste
      +12,9 in 612 s — LE SOSTE NON CORREGGONO nel tratto (i muri corrono
      col moto e non vincolano nulla lungo di esso); le correzioni
      arrivano a salti rari (19 verso la verità, 4 via, in undici
      corse). Il vettore d'errore ai picchi è sempre lo stesso,
      (+0,02…+0,05, +0,07…+0,10): la posa di mappa resta 8–10 cm
      INDIETRO rispetto al corpo lungo l'asse del corridoio. Due ipotesi
      misurate, entrambe cadute: (1) la scansione della testa nelle soste
      (`MAPLOC_SWEEP=false`, tre andata-ritorno): 4,8/9,1/6,7 cm medi
      contro base 7,0/8,9/7,8 — rumore — e una corsa ha perso il tracking
      per 247 s e fallito il ritorno con 84 sigilli (la scansione è ciò
      che rilocalizza); (2) la scala dell'odometria, 0,98 della verità
      sulle gambe corte della papera contro 1,01 nella guida umana
      continua: `MAPLOC_ODOM_SCALE=1.02` nel robotd del worktree (knob
      verificato nell'ambiente del processo) ha lasciato la posa a 0,984
      della verità e peggiorato il passaggio (11,1 cm medi, offset +0,10
      a nord, ritorno fallito) — il ritardo è dello SCAN MATCHER, che
      tira indietro la posa lungo un corridoio, non dell'odometria: di
      maploc, upstream. Quel che resta vero per la bocca: la posa nel
      tratto è 5–9 cm medi con picchi di 12–14 qualunque cosa quacksat
      faccia su soste, gambe, giri o testa; le soste fitte (il
      pomeriggio) comprano robustezza, non precisione. Inoltre oggi: la
      fine di una sessione di Claude cancella il suo scratchpad in `/tmp`
      e `/tmp/dsm` con esso — libro e mappa tornano da `runs/house2/`.
- [x] Martedì 2026-09-22: ostacoli di lato nelle gambe cieche (il
      cubetto preso col fianco alla bocca del passaggio, house25tour).
      Una prova costruita apposta: `sidetest.sh` / `sidetrial.py` — boot
      sulla mappa salvata, un go_to cieco all'estremo del corridoio, e
      quando il corpo cammina verso il goal (moto vero stabile ed entro
      30° dal goal) un cubo da 7 cm viene messo 0,45 m avanti e 10–16 cm
      di lato rispetto al moto; il verdetto è se il cubo si è mosso e
      quanto il centro del corpo si è avvicinato (piazzarlo sulla rotta
      istantanea o su quella pianificata lo metteva a 0,37–0,44 m dal
      percorso vero — il percorso cieco si scosta 20 cm dalla rotta). La
      scala sul lato destro, dove la gait vira, col codice del 21: 16 cm
      COLPITO (trascinato 1,9 m) e pulita, 13 cm pulita, 10 cm COLPITO
      (spinto 36 cm, mai visto). Tre cause, nei log: (1) il cono ±15°
      della guardia cieca escludeva un cubo a 0,25 m a 18° dentro la
      corsia di 12 cm — il cono ora si allarga a corta distanza fino
      all'angolo della corsia (`QK_BLIND_CONE_LANE=0` per il vecchio);
      (2) una cosa bassa si legge 10–17 cm più vicina del vero, e la
      rotta attorno al punto iscritto passava sul cubo — iscritto 12 cm
      oltre la lettura, un po' più largo (`LOW_BOOK_PUSH_M`); (3) UN
      DIFETTO: il rifiuto della gamba cieca viene dai frame IN CAMMINO,
      ma `note_obstacle_ahead` interrogava quelli da fermo, non trovava
      nulla, iscriveva il muro della mappa a due metri, e la rotta
      ripianificata passava dritta sul cubo ("planning anew,
      same_books=true", sideB013r) — ora si interrogano i frame in
      cammino quando quelli da fermo non hanno nulla. La scala con tutte
      e tre: 6/6 pulite (16/13/10 cm due volte), centro del corpo a
      0,12–0,28 m dal cubo; con (1)+(2) sole 2 colpi su 4. Quel che
      resta: un cubo da 7 cm che compare a metà gamba sotto il becco può
      non essere visto in cammino — il riproiettore conta un raggio come
      pavimento dall'85 % dell'altezza del sensore, 4,5 cm a 30 cm, e il
      dondolio del tronco in cammino fa lampeggiare una cima da 7 cm a
      cavallo della soglia (due prove a 10 cm con 0 rifiuti): un limite
      del sensore per cose sotto ~9 cm, non di una regola. Carta
      invariata (guardato 22/30, cieco 25/30); giro cieco a sei goal
      house26tour 6/6, 495 s (41, 119, 135, 60, 108, 32), nessuna
      caduta, libro 52 → 53 (un voto di sosta).
- [x] La ricerca al boot accanto alla tromba (pomeriggio del
      2026-09-22; la scala delle nascite con una settima, "north": 0,10,
      −0,30 rivolta a sud, 45 cm dal bordo, dove due boot si erano
      piantati e uno era caduto). Nove prove lì. Cosa hanno mostrato i
      log, in ordine: (1) un settore che la testa non ha ancora spazzato
      legge "0,00 libero", che la ricerca leggeva come "qui il pavimento
      finisce" — rivolta a est si dichiarava chiusa con sinistra e
      avanti mai guardati, e la sua uscita calciava alla cieca verso il
      buco a 8 cm: un `Look` ora dice se ogni settore è stato guardato, e
      uno non guardato fa stare ferma a guardare invece di decidere;
      (2) il calcio cieco dell'uscita "incastrata" va solo verso un lato
      che la testa HA guardato e che mostra `WEDGE_KICK_FREE_M` di
      pavimento; (3) il conteggio dei giri che non muovono nulla veniva
      dal valore di ritorno di `turn_to`, che sulla via degli impulsi
      restituisce la direzione chiesta qualunque cosa abbiano fatto gli
      impulsi — ora è misurato dall'odometria; (4) LA CADUTA (north6): il
      passo indietro cieco era concesso ogni volta che la scia stava
      dietro, bordo o no — e un punto della scia stava proprio SUL bordo,
      così un impulso di retro da 1,5 s col bordo a 0,10 m davanti ce
      l'ha portata dentro. Nessuna retromarcia cieca finché il sensore
      vede una buca, scia o no, e il calcio dell'uscita solo senza nulla
      in vista. La scala dopo le correzioni, nove boot "north" in tutto:
      confermata a 272, 218, 345, 659, 217 s, quattro stalli a 700 s, UNA
      caduta (quella ora corretta); le sei nascite ordinarie invariate
      (corridoio 88 s, cucina 331, camera 112, soggiorno 70, bagno 129,
      studio 119, nessuna caduta). Quel che resta: da quel punto la
      ricerca si pianta ancora circa una volta su due — gira sul posto
      fra verdetti "chiusa" di 0,10–0,44 m senza fare corda, e solo i
      cancelli di maploc possono chiuderla.
- [x] La ricerca al boot, due richieste (sera del 2026-09-16, dell'utente):
      (1) in Localize il ripiego "nessuna conferma → mappa fresca ed
      esplora" non ha senso (nulla può inchiostrare; "non è sicura della
      posizione" e resta lì — primo boot di fast2, 12 rifiuti nel corridoio
      da 0,4 m in 240 s): continuare a cercare invece (forza bruta, MCL), e
      far usare ai passi della ricerca i margini ridotti; (2) mentre cerca
      non deve ripassare dove è già stata — la ricerca ha bisogno di punti
      di vista nuovi, quindi deve esplorare (frontiere, la scia come luoghi
      già visti) invece di girovagare su se stessa — e la regola
      dell'utente per farlo: puntare ogni volta al punto libero più
      lontano, allontanandosi da dove sta; è la distanza che dà al
      riconoscitore muri nuovi da confrontare. (3) La ricerca non vede
      gli ostacoli piccoli — il duck se li trascina (l'occhio dell'utente,
      sera del 2026-09-16): i suoi passi sono giudicati dal guardiano, ma
      le cose basse sotto il cono del ToF e quelle di fianco al corpo
      restano invisibili; da vedere se la ricerca debba camminare con i
      libri dell'explorer e i raggi degli ostacoli del sensore, non solo
      con i suoi rifiuti.
      Fatto (2026-09-30), (1) e (2): su una mappa congelata la ricerca
      continua invece di una mappa nuova
      (`quack-nav/src/homecoming/mod.rs`); la tappa della ricerca va
      dove il guardiano ha visto più spazio e una direzione che torna
      sulla propria scia conta come corta (`homecoming/search.rs`). (3)
      non affrontato.
- [ ] Cosa fanno i lavapavimenti che potremmo fare anche noi (2026-09-10,
      domanda dell'utente — perché mappano un piano intero senza sbagliare
      di un millimetro?). Gran parte della risposta è che giocano un altro
      gioco: un LIDAR rotante vede 360° in un colpo, migliaia di punti al
      secondo, e il contorno completo di una stanza ha un solo modo di
      combaciare con la mappa, mentre uno spicchio di 45° su un muro
      liscio ci scivola sopra liberamente — che è insieme il nostro
      aliasing, le nostre chiusure d'anello dubbie e le corrispondenze con
      l'immagine speculare. E rotolano su encoder sopra un pavimento
      piano, dove noi camminiamo con un sensore su una testa su un corpo
      che beccheggia.
      Tre dei loro trucchi sono alla nostra portata, in quest'ordine:
      **Raddrizzare a rette.** La mappa sul loro telefono non è la griglia
      grezza: i muri sono ricondotti a segmenti dritti e angoli retti. Una
      casa è fatta di segmenti e la nostra griglia non lo sa. Attacca
      proprio il numero che vogliamo abbassare.
      **Ancorarsi alla base.** Ci tornano e si riancorano a ogni giro, il
      che cancella la deriva accumulata contro un riferimento che non si
      muove mai. Il gemello una base ce l'ha e non la usiamo per nulla.
      **Prima il perimetro.** Il loro primo giro è quasi sempre lungo i
      muri, e tenere una parete in vista è ciò che rende ben condizionata
      la stima. L'esplorazione a frontiere copre benissimo e ancora
      malissimo.

- [x] L'anatra nella casa con le curve (2026-09-10). Casa C mappata per
      25 minuti, poi misurata contro la propria geometria:

      | | casa A | casa B | casa C |
      |---|---|---|---|
      | mediana | 0 cm | 0 cm | **5 cm** |
      | 90° perc. | 25 cm | 20 cm | **42 cm** |
      | oltre 10 cm | 18,7 % | 21,6 % | **32,9 %** |
      | raddoppiati | 8,0 % | 3,4 % | **18,9 %** |

      L'immagine dice ciò che i numeri non dicono. L'isola tonda e il
      tramezzo curvo sono mappati con nettezza — le due cose che temevo di
      più. Manca invece **la grande baia dolce**: il pavimento sotto di
      essa risulta esplorato, quindi l'anatra ci è passata, ma del muro
      restano solo pezzi. La ragione non è la curvatura ma l'incidenza
      radente — una parete concava ampia vista da dentro rimanda echi
      lungo sé stessa, e un raggio radente o non torna o viene scartato
      dal filtro che separa il pavimento dai muri. Lo stesso sensore
      traccia un cilindro a un metro e perde un muro dolce a tre.
      Quindi il 32,9 % non si legge "le curve sono difficili", si legge
      **"ciò che il sensore vede di striscio non arriva in mappa"**, e
      casa C ne ha semplicemente molto di più. Varrà anche per l'anatra
      vera, e peggio, perché un muro vero riflette meno gentilmente di uno
      simulato.
      E risolve la questione del raddrizzamento dall'altro lato: in una
      casa così, chi tira rette avrebbe pochissima evidenza vera proprio
      dove la mappa è più povera, e riempirebbe il vuoto con una propria
      invenzione. La rettitudine va nella correzione della posa, non nel
      disegno dei muri.
      (Due strumenti su tre mostravano di nascosto la casa sbagliata fino
      a questa prova: l'immagine della mappa disegnava le scatole di casa
      A sopra la mappa di casa C, e poi disegnava i muri ruotati di casa C
      senza ruotarli. Corretti entrambi. Le cifre di qualità non ne sono
      state toccate: quello strumento aveva imparato la rotazione prima.)

- [x] **Una correzione: lo strumento di misura sceglieva allineamenti
      sbagliati** (2026-09-10, tardi). `mapquality.py` adatta la mappa alla
      casa in modo rigido prima di valutarla, e l'adattamento minimizzava
      la *mediana* delle distanze — che si minimizza splendidamente con un
      allineamento che incolla qualche muro e rovina tutti gli altri. Ne ha
      scelto uno: la stessa mappa di casa C leggeva 36,3 % oltre 10 cm con
      l'allineamento scelto (−8°) e 22,2 % con uno a quattro gradi di
      distanza. Ora l'adattamento minimizza direttamente la quota oltre 10
      cm, con la mediana solo come spareggio.
      Ogni cifra misurata prima di questo è viziata, e i salti non monotoni
      che facevano sembrare caotico un parametro erano in buona parte
      l'adattamento che saltava fra allineamenti. Rimisurate, le tre mappe
      dal vivo di stasera danno:

      | | casa A | casa B | casa C |
      |---|---|---|---|
      | oltre 10 cm | 4,9 % | 11,2 % | 22,5 % |
      | raddoppiati | 0,9 % | 1,5 % | 15,1 % |
      | copertura | 49 % | 49 % | 51 % |

      Entrambe le decisioni della giornata sopravvivono alla correzione,
      una più grande di come sembrava. L'allargamento delle chiusure
      d'anello (5 cm → 40 cm), appaiato per registrazione a pari portata:
      casa C 29,3 % → 14,4 %, casa A 13,4 % → 1,9 % e 14,2 % → 8,0 %, casa
      B 13,2 % → 5,4 % — quattro su quattro, e i muri raddoppiati di casa C
      dal 20,6 % allo 0,5 %.
- [x] **L'accumulatore tiene solo i primi due metri**
      (`AccumulatorConfig::max_range_m` = 2.0, "il rumore del sensore oltre
      questo punto costa più di quanto la copertura renda"). Il sensore
      arriva a quattro. È il motivo per cui la metà lontana di una stanza
      aperta non entra mai in mappa, e per cui l'ampia baia di casa C manca
      dalla sua mappa — non la curvatura, e nemmeno l'incidenza radente: il
      ToF simulato è un raycast puro senza alcun modello di incidenza, il
      che corregge quanto questo stesso file diceva un'ora prima.
      Alzandolo a 3 m, appaiato per registrazione: casa C 14,4 % → **1,2 %**
      con la copertura dal 48 % al 62 %; casa A 8,0 % → 1,1 %; casa A 1,9 %
      → 8,8 %; casa B 5,4 % → 5,1 %. Due meglio, una peggio, una pari — e
      la forma della cosa ha senso, perché in un appartamento stretto oltre
      i due metri c'è poco da guadagnare e solo rumore da perdere.
      Promettente, non decisa: vuole ripetizioni, e vuole il rumore del
      sensore vero a tre metri, che è un numero di upstream e non del
      gemello.
      Fatto (2026-09-30): 3 m è il default (`maploc/src/accumulator.rs`,
      `max_range_m` 3.0); `MAPLOC_MAX_RANGE` lo sovrascriveva (tolta il
      2026-09-30; resta `ACC_RANGE` del banco), e 2.5 m in
      replay su 18 registrazioni (93.1 % contro 91.7 %, rumoroso) non
      l'ha cambiato (ec23fb5).

- [x] Una politica di cammino che sa girare sul posto (2026-09-11, su
      segnalazione dell'utente: uduckmoves.com, un registro comunitario di
      politiche per il Microduck, Apache-2.0, 18 mosse, 8 con dichiarazione
      di prova su hardware). Due fatti prima di tutto: la "Alpha Dynamic
      Walk" del registro ha lo stesso SHA256 dell'`alpha_walking.onnx` che
      già usiamo, quindi quella voce è la nostra andatura; e il caricatore
      di robotd passa l'ingresso col nome `obs` e legge la prima uscita
      comunque si chiami, quindi qualunque modello 61 → 14 si innesta
      senza modifiche, quanto ai tensori.
      `backlash.onnx` (Genesis, rifinita con ±1° di gioco simulato su ogni
      servo) è 61 → 14 e **cammina**, quindi la disposizione delle
      osservazioni è compatibile. Confrontata con l'alpha sul gemello, una
      ripetizione:

      | | alpha | backlash |
      |---|---|---|
      | dritto | +0,123 m/s | +0,128 m/s |
      | sbandamento | −4,8 °/s | −8,5 °/s |
      | **giro sul posto da fermo** | **+0,2 °/s** | **+28 / −32 °/s** |
      | arco +0,7 | +38,3 °/s | −1,3 °/s (verso sbagliato) |
      | arco −0,7 | −32,0 °/s, avanzando | −26,8 °/s, senza avanzare |
      | retromarcia | −0,122 m/s | −0,084 m/s |
      | cadute | 0 | 0 |

      Girare sul posto è la capacità che più manca all'esploratore: oggi
      ogni cambio di direzione in uno spazio stretto costa prima un calcio
      in avanti, ed è da lì che vengono i tredici giri per tre metri,
      diverse tappe rifiutate e una parte delle retromarce. Ma gli archi
      sono rotti — chiesto un arco a sinistra gira di un grado dalla parte
      sbagliata — e l'esploratore vive di archi, con `GAIT_M_PER_S` e le
      frazioni di avanzamento in arco tutte misurate sull'alpha.
      Quindi: candidato serio, non un ricambio. Gli serve un giro intero
      sul gemello (qualità della mappa, cadute, tempi di percorrenza) e,
      se regge, chi segue il percorso va ritarato attorno a un'andatura
      che sa perniare — il ramo del giro sul posto smette di essere
      l'ultima risorsa. Con l'avvertenza che accompagna tutto ciò che
      viene da quel registro: nessuna delle politiche Genesis ha mai
      camminato su un'anatra fisica.
      Obsoleto (2026-09-30): la policy ufficiale gira sul posto oltre la
      sua banda morta — 50–60°/s a ±1.5 rad/s, il corpo entro 4 cm
      (b8cebfe).

- [x] La politica che pernia perde lo stesso (2026-09-11). Un giro intero
      di mappatura da 25 minuti in casa A con ciascuna andatura, stesso
      codice, stessa casa:

      | | alpha | backlash |
      |---|---|---|
      | oltre 10 cm | **1,6 %** | 14,0 % |
      | fantasmi | **0,0 %** | 5,8 % |
      | copertura | 46 % | 43 % |
      | cadute | 0 | 0 |
      | giri sul posto | 33 | **27** |
      | tappe rifiutate | **2** | 11 |
      | retromarce | **7** | 14 |

      Girare sul posto paga un poco — sei giri in meno — ma gli archi
      rotti costano cinque volte i rifiuti e il doppio delle retromarce, e
      lo sbandamento (−8,5 °/s contro −4,8) diventa deriva della posa, e
      la deriva sfuma la mappa. Per questo robot **un cammino pulito conta
      più di uno manovriero**: un'andatura che va dove è puntata fa una
      mappa migliore, e una mappa migliore rende tutto il resto più
      facile. Quindi resta alpha, e il valore del registro per noi è il
      fatto che una politica 61 → 14 si innesti affatto: la porta è
      aperta quando ne comparirà una più educata.
      Quel giro con alpha è anche la migliore mappa dal vivo mai
      misurata: 1,6 % di muri fuori posto e nessun muro raddoppiato. È il
      riferimento da battere, ed è la ripetizione che mancava sulla
      portata a tre metri — dal vivo, in casa A, tre metri è ottimo. La
      contraddizione di stanotte resta confinata a casa C, dove abbiamo
      una misura sola.
- [ ] Mentre l'anatra cammina, il ToF non arriva che ai guardiani
      (2026-09-11, domanda dell'utente). `Mapper::frame` si apre con
      `if !self.was_still { return false }`: in stop-and-scan ogni
      fotogramma che arriva mentre il corpo si muove viene scartato prima
      che qualcuno lo guardi. Gli stessi fotogrammi alimentano però il
      guardiano del vuoto, i guardiani della tappa e gli appunti
      dell'esploratore — la sicurezza legge il sensore di continuo — ma
      nulla di ciò che si vede in movimento arriva alla mappa. A 15 Hz una
      tappa di tre secondi ne butta una quarantina, e su un giro è la
      maggior parte dei dati raccolti.
      La ragione è buona: camminando la posa è stima a naso e il torso
      beccheggia, e l'inchiostro steso a una posa sbagliata è lo sfumato
      che abbiamo passato una notte a togliere. Ma
      `MapperConfig::continuous` esiste già e non l'abbiamo mai misurata,
      e ora c'è lo strumento per giudicarla. La via di mezzo da provare
      per prima: **scavare il pavimento libero in movimento, inchiostrare
      i muri solo da fermi** — lo spazio libero perdona un errore di posa
      dove un muro non lo perdona, e la copertura del pavimento (39–51 %)
      è proprio ciò che manca e ciò che fa scattare quei panorami da
      novanta secondi.

- [x] **La diretta e la riprova differiscono, e NON per l'orologio**
      (2026-09-11, corretto la stessa mattina). Il secondo giro di casa C
      ha mappato al 36,3 % di muri oltre 10 cm e 27,1 % raddoppiati; **la
      sua stessa registrazione, rigiocata con lo stesso codice e gli
      stessi parametri, dà 8,5 % e 1,7 %**. Stessi dati, quattro volte
      l'errore — l'anomalia di settembre, ritrovata e stavolta con un
      numero.
      La prima spiegazione scritta qui era sbagliata ed è ritirata: è vero
      che il worker vivo timbra i fotogrammi con `started.elapsed()` e non
      con l'`at_us` del sensore, ma **anche il registratore timbra ogni
      record col proprio `started.elapsed()`, ed è quello che la riprova
      usa** — quindi i due percorsi corrono sullo stesso orologio, jitter
      compreso. Verificati ed esclusi insieme a esso: la costruzione della
      posa, il filtro degli stati, lo specchio delle colonne, la modalità
      continua e il determinismo del mapper (nessun orologio e nessun
      generatore casuale non seminato nel percorso vivo; l'unica HashMap
      che conta viene solo interrogata, e mcl rompe già i pareggi per
      coordinata).
      Ciò che è accertato è che le due mappe differiscono nel *contenuto*,
      non solo nell'allineamento: dal vivo 815 celle di muro e 121
      sottomappe, in riprova 600 e 114. Un mapper deterministico nutrito
      con la stessa sequenza non può farlo, quindi le sequenze differiscono
      — e scoprire come è la prossima cosa da fare. Il piano: rigiocare una
      registrazione due volte e confrontare le mappe, il che separa "il
      banco non è deterministico" da "la registrazione non è ciò che il
      mapper ha visto".
- [x] Casa C a tre metri, quattro giri (2026-09-11): 22,5 % a due metri,
      poi 36,3 %, **3,7 %** e **4,8 %** a tre, con la copertura 51 → 34,
      60, 55 %. Il 36,3 % era il giro qui sopra, quello rovinato
      dall'orologio. Quindi i tre metri reggono anche nella casa curva, e
      il banco aveva ragione fin dall'inizio.

- [x] **Il banco è affidabile, dopotutto** (2026-09-11, pomeriggio). La
      divergenza fra diretta e riprova non si è riprodotta sotto
      controllo. Un giro di casa C ha conservato il registro del demone, e
      il conteggio del mapper vivo corrisponde quasi esattamente alla
      riprova della registrazione di quel giro — 61 635 campioni di
      odometria contro 61 905, 17 243 fotogrammi contro 17 319, 278
      finestre contro 280, 100 sottomappe contro 100, con differenze pari
      ai cinque secondi fra l'ultima riga di stato e la fine del file. Le
      mappe poi concordano a un decimo di punto: 21,7 % di muri oltre 10
      cm dal vivo, 21,6 % in riprova; 15,5 % raddoppiati contro 15,0 %.
      Quindi il 36,3 % contro 8,5 % di stamattina era quasi certamente una
      registrazione accoppiata al giro sbagliato da parte nostra: quella
      riprova mostrava 114 sottomappe e 600 celle di muro dove la sessione
      viva ne aveva 121 e 815, che non è l'aspetto di uno stesso giro.
      L'anomalia di settembre resta una domanda aperta, ma nulla qui la
      sostiene, e del banco ci si può fidare come sostituto di una diretta.
- [x] **Quanto costa mappare, che non avevamo mai chiesto** (2026-09-11,
      osservazione dell'utente: il processore della papera è un RK3566,
      quattro Cortex-A55 e un gigabyte, e il thread di mappatura li divide
      con la parola di risveglio e un ciclo di controllo a 50 Hz).
      Rigiocando la stessa sessione da 1238 secondi: 1,08 s di CPU con la
      portata dell'accumulatore a due metri, 1,30 s a tre, 1,46 s a
      quattro — quindi **il passaggio a tre metri costa il 20 % di CPU in
      più**, e la mappatura nel suo insieme gira a circa 950 volte il
      tempo reale su un core di questo Mac, cioè un millesimo di esso.
      Portato su un A55 a forse un decimo della velocità, fanno 80–120
      volte il tempo reale: attorno all'uno per cento di un core, e il
      venti per cento in più di quell'uno per cento è nulla. I tre metri
      sono sostenibili.
      Con tre avvertenze: la riprova misura il solo mapper, mentre il
      demone vivo disegna anche una griglia ogni secondo e scrive sette
      megabyte di sessione al minuto sulla flash; il lavoro pesante non è
      la media ma gli eventi — una rilocalizzazione a forza bruta, una
      raffica di chiusure d'anello — e cadono proprio quando la posa serve
      di più; e questi sono i volumi di dati del gemello.
      Ridimensiona anche l'esperimento sul carico di stamattina: se
      mappare costa l'uno per cento di un core, cinque core occupati non
      dovrebbero contare, e 11,0 % contro 18,2 % su una coppia sola, in
      una casa i cui giri vanno dal 3,7 % al 36,3 %, non dice ancora
      nulla. **D'ora in poi ogni parametro ha anche una colonna di CPU.**

- [x] **Perché un giro su tre esce sfumato, e non è un parametro**
      (2026-09-11). Sette registrazioni della stessa casa, rigiocate con
      il resoconto di tutto ciò che il mapper ha fatto accanto alla
      qualità della mappa prodotta:

      | registrazione | fuori posto | raddoppiati | finestre | **chiusure** |
      |---|---|---|---|---|
      | 1789073165 | 1,2 % | 0,2 % | 388 | 22 |
      | 1789109158 | 3,0 % | 0,0 % | 330 | 32 |
      | 1789112972 | 3,2 % | 0,1 % | 293 | 33 |
      | 1789110708 | 4,7 % | 0,0 % | 336 | 19 |
      | 1789076196 | 8,5 % | 1,7 % | 345 | 29 |
      | 1789114222 | 12,6 % | 5,0 % | 290 | **15** |
      | 1789122541 | 21,6 % | 15,0 % | 280 | **15** |

      I due giri peggiori hanno chiuso quindici anelli ciascuno; i buoni da
      diciannove a trentatré. Il confronto è pulito: quei due e il giro al
      3,2 % duravano tutti e tre esattamente 1200 s. Quindi non sono le
      chiusure a sfumare la mappa, è una mappa senza chiusure a derivare —
      coerente col fatto che spegnerle del tutto costa il 27 %.
      E un anello si chiude solo dove l'anatra ripassa vicino a dove è già
      stata. L'esplorazione a frontiere non torna mai indietro di
      proposito, quindi **quante chiusure faccia un giro è un accidente
      della sua forma**: ed è tutta la bimodalità.
      Due tentativi di rimedio nel grafo, entrambi misurati, nessuno
      risolutivo: allargare la ricerca delle chiusure da 1,5 a 2,5 m salva
      cinque registrazioni su sette (21,6 → 14,2, 12,6 → 11,5, 8,5 → 4,7)
      e rovina le due migliori (1,2 → 17,5, 3,2 → 16,1), quindi la mediana
      peggiora e la CPU sale del 50–70 %; e rinnegare l'arco peggiore
      (`OptimizerConfig::reject_sigmas`, ora nell'ottimizzatore) aiuta un
      poco ovunque — 21,6 → 18,7, 1,2 → 0,9 — e va in produzione spento.
- [x] **Quindi il rimedio sta nel camminare, non nel risolutore**: far
      chiudere gli anelli all'anatra di proposito. Sa già dov'è stata (la
      scia), e `go_to` sa portarcela. Ogni pochi minuti interrompere
      l'esplorazione, tornare in un punto ben mappato, sostare, e
      riprendere — il trucco della base dei lavapavimenti e la loro
      passata perimetrale, nei nostri termini. È la prossima cosa da
      costruire, e lo strumento per giudicarla è la tabella qui sopra: un
      giro che si riancora deve mostrare più chiusure e meno dispersione,
      non solo una media migliore.
      Fatto (2026-09-30): il ri-ancoraggio, l'anatra rimandata indietro
      a chiudere un loop (2da3acd); nessuna rivisita parte accanto a un
      dislivello (4898d26).

- [x] Riancoraggio costruito e misurato, e la teoria che lo reggeva
      confutata (2026-09-11, `explore.rs`). Ogni tre minuti l'esploratore
      interrompe, torna al punto più vicino della propria scia fra quelli
      lasciati un po' prima, ci sosta e riprende — il ritorno alla base
      del lavapavimenti, con `go_to` a fare il cammino. `QK_REANCHOR=0` lo
      spegne. Sedici giri di casa C:

      | | mediana | media | peggiore |
      |---|---|---|---|
      | senza ritorni (7 giri) | 4,7 % | 7,8 % | 21,6 % |
      | **ritorni, leggeri (6)** | **3,6 %** | **4,9 %** | **12,3 %** |
      | ritorni, forzati (3) | 6,6 % | 8,4 % | 17,2 % |

      La versione leggera aiuta, soprattutto nella coda cattiva. Quella
      forzata — bersagli a cinque metri invece di dieci, sosta di dieci
      secondi perché la visita diventi una sottomappa propria, ricerca più
      larga — **non è meglio del non fare nulla**, e confuta l'idea su cui
      era costruita. Più ritorni hanno effettivamente alzato il conto
      delle chiusure, e le mappe non hanno seguito: un giro ha chiuso
      ventidue anelli e ha comunque sbagliato il 17,2 % dei muri con
      l'11,7 % raddoppiati, dove ventidue chiusure avevano dato lo 0,7 %.
      Più occasioni di chiudere sono anche più occasioni di chiudere sul
      posto sbagliato, e una chiusura falsa disegna il corridoio due
      volte.
      Quindi il conto delle chiusure **è correlato a una buona mappa e non
      la causa**. Probabilmente entrambi discendono dalla forma del
      cammino: un giro che resta compatto deriva meno e ripassa di più.
      Sedici giri coprono ormai da 0,5 % a 21,6 % con tutti i parametri
      che abbiamo provato, e a dirimerlo servirebbe una misura della
      deriva stessa invece che delle sue conseguenze — la posa contro la
      verità, secondo per secondo, che il gemello può dare e che non
      abbiamo mai tracciato.
      Ciò che va in produzione sono i parametri leggeri.
- [x] Seguire upstream per un RPC tipo `robot.goto` (pianificatore e
      follower esistono nel crate, non sono cablati). Se entro dicembre
      non compare nulla, proporlo come PR sul repo Pollen con l'anatra in
      mano.
      Obsoleto (2026-09-30): doppione del §3, già spuntato — `go_to` è
      nostro, in quack-nav.
- [x] Strumento `go_to(place)` sopra di esso: pianifica, segue, riferisce
      arrivo o fallimento; l'evitamento ToF di M9 è compito di upstream,
      non nostro.
      Obsoleto (2026-09-30): doppione del §3, già spuntato.
- [ ] `look_at` tramite il `robot.look` esistente.

- [x] **La deriva stessa, finalmente** (2026-09-11 sera,
      `private/drives/posetrack.py` e `driftlook.py`). Ogni numero finora
      misurava la conseguenza della deriva su una mappa finita; questo
      scrive la convinzione accanto alla verità una volta al secondo
      mentre l'anatra lavora, come *spostamenti dal proprio inizio*, così
      i due riferimenti non devono essere allineati. `driftlook.py` stampa
      poi la forma del giro e ogni salto oltre i 5 cm con le righe del
      demone di quei secondi.
      Due giri di casa C, e tre cose che non sapevamo: la deriva non
      cresce, **oscilla** — 3 → 6 → 22 → 1 → 15 cm in un giro, 5 → 4 → 28
      → 15 → 6 nell'altro — quindi il sistema si corregge davvero, e più
      volte; la posa viva è **migliore di quanto le mappe lasciassero
      credere**, mai oltre 35 cm e per lo più sotto i 15, mediana 7–9 cm;
      e i salti hanno cause miste, alcuni su una correzione contro la
      mappa o una chiusura d'anello, altri su nulla che il registro
      mostri, cioè odometria che se ne va fra una sosta e l'altra.
      La conseguenza conta più dei numeri. Se la posa vaga fino a 25 cm e
      torna, ma un quinto dei muri della mappa è fuori di più di 10 cm con
      alcuni disegnati due volte, allora **il guasto non è la posa ma che
      l'inchiostro resta dove è stato steso**: un muro segnato con 25 cm
      di deriva ci rimane dopo che la posa è rientrata, e lo stesso muro
      visto due volte da pose distanti 25 cm è il corridoio doppio.
      Entrambi i giri hanno dato mappe buone (6,6 % e 2,4 %, nessun
      fantasma) con la posa oltre i 10 cm per il 37–41 % del tempo — una
      conferma silenziosa dello stop-and-scan, dove l'inchiostro scende
      solo alle soste e una sosta è subito dopo una correzione. Ciò che
      manca è la stessa traccia su un giro **cattivo**, che capita circa
      una volta su tre. Il tracciatore resta attaccato a ogni giro d'ora
      in poi.

- [x] **Cinque interventi, una sola firma** (2026-09-11, il risultato
      della sera, ed è negativo). Allargare la ricerca delle chiusure, un
      nucleo di Huber, rinnegare l'arco peggiore, forzare il
      riancoraggio, tagliare la sottomappa quando la posa viene corretta:
      ognuno di essi migliora quattro o cinque registrazioni su sette e
      rovina le altre, con oscillazioni da dieci a venticinque punti nei
      due sensi, e nessuno sposta la mediana. La qualità della mappa è
      **caoticamente sensibile** — un confine di sottomappa spostato, un
      peso d'arco cambiato, e quali chiusure avvengano riorganizza tutta
      la mappa. Tutti e cinque vanno in produzione spenti o leggeri.
      Cosa significa per il lavoro: smettere di inseguire la media
      tarando. O si riduce la varianza, o si mette l'anatra in condizione
      di accorgersi che la mappa è venuta male e rifarla.
- [x] L'anatra non sa ancora distinguere da sola una mappa buona da una
      cattiva (2026-09-11). Due autodiagnosi provate, nessuna utilizzabile:
      **il proprio accordo di finestra** — quanto ogni sosta combacia con
      ciò che è già disegnato — non predice affatto la verità: sulle sette
      registrazioni la mappa peggiore (21,6 % di muri fuori posto)
      concorda con le proprie finestre a 0,018, meglio dello 0,022 di una
      mappa al 3,0 %. Ogni finestra è giudicata alla propria posa, quindi
      una mappa localmente coerente e globalmente sbagliata passa l'esame.
      **I muri doppi cercati nella mappa stessa** (`maphealth.py`: una
      cella di muro, pavimento mappato, un'altra cella di muro entro 30 cm
      — una forma che una casa non ha) è debolmente informativo: mette il
      giro peggiore in cima all'1,0 % e il migliore in fondo allo 0,4 %,
      ma dà 0,4 % anche a un giro sbagliato del 12,6 %. Promettente in
      linea di principio, troppo debole così com'è.
      Un'autodiagnosi utilizzabile è ciò che permetterebbe all'anatra di
      tenere onestamente una sola mappa — la direzione di tutto il filone
      — quindi merita un altro tentativo: una misura di coerenza globale
      invece che locale.

- [x] **La posa era la malata, dopotutto, e la cura è venuta dalla
      traccia** (2026-09-11, tardi — il risultato più forte del lavoro sul
      gemello). Cinque tracce di deriva, non due, e la correlazione è
      monotona su tutte: deriva mediana 6,8 cm ha dato una mappa sbagliata
      del 2,4 %, 9,0 ha dato 6,6 %, 10,4 ha dato 11,1 %, 11,6 ha dato
      11,5 %, 14,0 ha dato 12,2 %. La conclusione precedente che la posa
      fosse innocente veniva da due giri ed era sbagliata.
      La traccia ha poi mostrato il meccanismo invece di suggerirlo. La
      correzione tira la posa sulla mappa; **questo ripara la deriva
      finché la mappa è giusta e la rinforza appena la mappa è storta**.
      Nel giro peggiore i salti verso l'alto cadevano ognuno su una
      correzione — 19 → 37 cm, 15 → 29, 34 → 47 — e ciascuna migliorava il
      residuo della propria finestra allontanandosi dal vero, finché la
      posa ha superato il metro. L'inchiostro steso a quella posa rendeva
      poi la mappa ancora più storta: un anello di retroazione.
      Spegnere la correzione è meglio in aggregato (mediana 4,7 % →
      3,4 %, media 7,8 → 4,9) ma rovina due registrazioni che la
      correzione stava salvando — 3,0 % → 14,6 % e 1,2 % → 6,4 %. Non è un
      meccanismo buono o cattivo: è un meccanismo senza guardia.
      La guardia sta nei numeri: le correzioni dannose finivano con un
      residuo attorno a 0,055 m, quelle utili a 0,009–0,026. Quindi una
      correzione deve ora **atterrare anche sotto una barra assoluta**
      (`TrackingConfig::max_residual_after_m`, due centimetri), non solo
      migliorare rispetto a dov'era:

      | | mediana | media | peggiore |
      |---|---|---|---|
      | com'era | 4,7 % | 7,8 % | 21,6 % |
      | correzione spenta | 3,4 % | 4,9 % | 14,6 % |
      | **con la barra** | **1,2 %** | **2,5 %** | **10,9 %** |

      Meglio su sei registrazioni su sette e su tutte e tre le statistiche
      insieme, cosa che nessuno dei cinque tentativi precedenti aveva
      ottenuto; a tre centimetri invece di due dà 2,1 / 4,8 / 16,0. I due
      giri che erano i peggiori escono a 0,0 % e 0,9 %. Conferma dal vivo
      in corso.

- [x] La barra confermata dal vivo (2026-09-12). Tre giri nuovi di casa C
      con `max_residual_after_m` a due centimetri, contro i sette
      precedenti:

      | | mediana | media | peggiore |
      |---|---|---|---|
      | prima | 4,7 % | 7,8 % | 21,6 % |
      | **dopo** | **2,0 %** | **4,1 %** | **8,6 %** |

      Ciò che è sparito è la coda cattiva: prima un giro su tre finiva
      oltre il 12 % e uno toccò il 21,6 %. Anche la posa è più regolare —
      deriva mediana 5,9, 6,1 e 6,5 cm, mai oltre 26, dove il giro
      peggiore di prima aveva superato i 127.
      Uno dei tre (8,6 %, 2,8 % raddoppiati) aveva la *migliore* posa del
      gruppo — mediana 6,1 cm, mai oltre 24 — quindi una posa buona non
      garantisce più una mappa buona. È un guasto diverso da quello appena
      curato: non una deriva che la mediana veda, ma qualcosa di locale e
      raro, una manciata di finestre inchiostrate nel momento sbagliato o
      una chiusura che ha spostato sottomappe già scritte. Per quel giro
      esistono entrambe le tracce, quindi lo si può cercare invece che
      indovinare.

## 2c. Le metriche standard, e test che tengono le regole (2026-09-25)
- [x] ATE e RPE, come li riportano tutti: il campionatore della posa
      (`scripts/twin/houses/poseerr.py`) registra la posizione e la verità
      ogni 5 s ma non l'angolo; aggiungerlo, esportare le due traiettorie
      in formato TUM, e calcolare ATE (errore di traiettoria assoluto, RMSE)
      e RPE (errore relativo per metro percorso) con `evo`. Entrambi vanno
      nelle tabelle di `docs/results.md`, così i numeri si confrontano con
      quelli pubblicati per altri sistemi. Le registrazioni vecchie danno la
      parte di posizione; per l'angolo serve un giro nuovo.
- [x] Percorsi golden: la rotta del pianificatore (Dijkstra e il filo teso)
      su una serie di scene fisse — una porta, un passaggio accanto a un
      buco, un corridoio, pavimento libero — salvata una volta e confrontata
      a ogni build, così una modifica alla rotta si vede come un test che
      fallisce e non tre giri del gemello dopo (il primo taglio della
      centratura, regredito sul gemello di carta, si sarebbe visto subito).
- [x] Test su proprietà (`proptest`): su mappe e libri generati a caso, le
      regole come verità invece che come esempi — nessuna rotta attraverso
      un muro, nessun filo teso a meno di 0.6 m da un drop, nessuna
      rotazione sul posto più vicina di 0.15 m a un bordo, nessun ostacolo
      registrato con il raggio di un drop.
- [x] CI: i test unitari, i percorsi golden, i test su proprietà e il
      gemello di carta a ogni push (già nel debito tecnico del README).

## 2d. Fase due (ADR 0009), sviluppata sul branch `phase-2`, ora su `main`
- [x] Passo 0, le misure (2026-09-25): tutto il 2c qui sopra, ATE/RPE
      della release in docs/results.it.md (dal vivo e in replay), e
      `maploc/examples/trajectory.rs`, il banco di replay deterministico.
      Il viaggio del gemello di carta sul mondo noto arriva 26/30, non il
      30/30 misurato prima delle ultime modifiche alla rotta della
      release: il cancello della CI lo tiene lì. Non ancora in CI:
      rustfmt (il codice non è formattato; decisione a parte) e clippy.
- [x] Passo 1, l'incertezza della posa (2026-09-25): la covarianza c'è
      (maploc::uncertainty, `pose_uncertainty` in map_status), onesta in
      media su una mappa nuova, troppo sicura su una ripresa, non ancora
      un allarme. La degenerazione dalla Hessiana non sostituisce il test
      della valle (gli alias che rifiuta sono ben condizionati);
      l'assestamento dopo una ripresa è misurato e spento. I dettagli in
      docs/results.it.md.
- [ ] Prima che una decisione si appoggi alla covarianza: farne un
      allarme. Due piste dal passo 1 — lo scostamento della mappa salvata
      è invisibile a ogni finestra (una sessione ripresa ha bisogno di un
      prior sulla mappa, non solo sulla posa), e una finestra giudicata
      contro l'inchiostro lasciato dalla propria deriva non dice nulla
      (giudicarla contro le submap vecchie ha aiutato, r fino a +0.6).
- [ ] Il test della valle rifiuta pose giuste il 92 % delle volte (84 su
      91, in replay): il passo 4 deve tenere le sue 7 catture (tutte un
      alias in casa_arredata) e far passare il resto.
- [x] Passo 2: costmap a strati e Regulated Pure Pursuit.
      Provato e non adottato (2026-09-30): la costmap a strati (e7b8e07)
      ha perso su MuJoCo e la fascia lineare è tornata il default
      (7488321), poi rimossa (e26fa4a); Regulated Pure Pursuit misurato
      dietro `QK_RPP` (ba8d6f9) e annullato (e5e7aaa).
- [x] 2026-09-28: l'homecoming diviso in due, la decisione
      (`homecoming/mod.rs`) e la ricerca al boot (`search.rs`).
- [x] 2026-09-28: `scripts/twin/houses/wake_bench.py`, risvegli da punti
      sparsi per la casa giudicati contro la verità (`WAKE_TURN` per gli
      stessi punti girati di 180°).
- [x] 2026-09-29: `map.pose`, la posa ogni 50 ms tra i frame a 1 Hz;
      l'errore d'angolo dal vivo, così come campionato, da 17° RMS a
      circa 2°.
- [x] 2026-09-29: la registrazione `.mdlg` porta i timestamp degli orologi
      di robotd e di tofd (v2, record di odometria da 53 byte) e il banco
      abbina la testa come dal vivo; replay entro 2–4 cm (mediana) dal
      vivo.
- [x] 2026-09-29: l'homecoming adotta con sovrapposizione 0.50 e margine
      0.50, chiedendo ogni 60 s, tre domande
      (`maploc/examples/wake_match.rs`, 27 risvegli rigiocati: passano 626
      delle 655 risposte giuste, nessuna sbagliata).
- [x] 2026-09-29/30: la mappa ombra — una papera persa su una mappa salvata
      tiene una mappa del suo cammino e ogni 30 s chiede dove combacia; 37
      risvegli rigiocati, confermati da 13 a 35, nessuno sbagliato; sul
      gemello 23 risvegli su 24 giusti, mediane 87–123 s contro 126–192 s.
- [x] 2026-09-29: `quack-nav/examples/drop_replay.rs`, dove cadono i drop
      di una registrazione secondo la posa rigiocata e secondo la verità
      (`BOOK=`).
- [x] 2026-09-30: la posa di una rilocalizzazione non viene più portata
      via dal congelamento causato dal suo stesso salto (0.43 m / 7° nel
      corridoio dell'apartment, x17 — non un alias); 20 sessioni, ATE
      media da 0.1045 a 0.0975 m.
- [x] 2026-09-30: un sensore coperto non è un buco (`OCCLUDED_MM`,
      `OCCLUDED_SHARE`): spariti i 18 buchi fantasma sul letto
      dell'apartment.
- [x] 2026-09-30: daemon-v0.15.0 (API 37) sul branch `microduck-015`,
      pushato, non unito: quattro sessioni per casa, nessuna regressione;
      registrate le velocità dei giunti della testa (record di odometria
      da 69 byte), `maploc/examples/head_motion.rs` (su quel branch): una testa che gira non
      costa quasi niente alla mappa.
- [x] 2026-09-30: casa_grande (`gen.py ... casa_grande`), 9 x 7 m, un
      corridoio che gira di 90°, due buche, niente che blocchi: 16/16
      viaggi, 8/8 risvegli (mediana 84 s), 0 cadute, muri al 99 %, 0
      fantasmi.
- [x] 2026-09-30: la fine di una sessione sul pezzo di ignoto più grande
      (< 4.5 m² senza frontiere raggiungibili: la casa è mappata), non
      sulle celle di frontiera che una mappa arredata tiene sempre.
- [x] 2026-09-30: le manopole col nome di quacksat ora sono `QK_*`
      (`QK_TRAIL`, `QK_TRAIL_LEG`, `QK_EDGE_DISCRIMINATE`,
      `QK_REFUSED_REARM`, `QK_SPIN_WATCH`, `QK_PASSAGE_SENSOR`,
      `QK_PASSAGE_HUG`, `QK_GUARD_ARC_FULL`); i vecchi nomi `QUACKSAT_*` non si
      leggono più (`quack_duck::env::qk`), e `places_path` è per default
      `/var/lib/quack-nav/places.json`. quacksat è solo il front end
      vocale.
- [x] 2026-09-30: tolto il vecchio percorso delle gambe dell'esploratore —
      `walk_leg`, la legge del passaggio accanto a un drop (`passage`),
      `leg`, `refusal`, `route_contradicted`, il filo teso, la mira al
      centro accanto a un drop, il sigillo e l'allargamento — con le sue
      29 manopole (elencate in cima). Girava solo con `QK_EXPLORE_NAV=0`:
      l'esplorazione va alle sue frontiere sul loop dei viaggi da 67cde18
      (2026-09-29, `navigate.rs`), e ogni viaggio da 1fffbac. 2.030 righe
      di Rust in meno, `explore/mod.rs` 2.942 → 2.052; il gate del gemello
      di carta identico al byte (explore 40 run, 0 cadute, 53,2 %; go_to
      30/30). La mano di `[map] explore_turn` guidava solo quelle gambe:
      si carica ancora, e non fa nulla.
- [x] 2026-09-30: tolte otto manopole di esperimenti conclusi, ognuna al
      default misurato migliore (elencate in cima): niente cancellazione
      dei buchi registrati sul pavimento visto, una corsia al prezzo di
      una cella libera, l'ignoto a 30, la corsia campionata su tutta la
      larghezza, l'angolo tenuto solo sulle gambe che lo chiedono, la
      sosta di 3 s del bastone in esplorazione, l'esplorazione che pianifica
      attraverso l'ignoto, una sola tolleranza di allineamento nei due
      versi. Con loro: il piano del visore via l'MCP di quacksat
      (`QUACK_NAV_MCP`, `QUACK_NAV_MCP_TOKEN`; il visore chiede a
      `QUACK_NAV_SOCKET`), e voci pub che nessuno chiamava
      (`ExploreHandle::forget_ground`, `Grid::unknown_around`,
      `Control::request_method`, i limiti della testa in
      `quack_duck::body`). Il gate del gemello di carta identico al byte.
- [x] 2026-09-30: tolte nove manopole di maploc di esperimenti conclusi,
      ognuna al default misurato (elencate in cima): la sigma d'angolo
      delle chiusure di loop 0.24, la portata dell'accumulatore 3 m,
      nessun assestamento dopo una ripresa, nessun filtro a particelle al
      boot (`MAPLOC_MCL` e le sue quattro; il modulo `mcl.rs` resta, codice
      di Pollen, e se ne va `Mapper::boot_search`), i candidati giudicati
      dagli estremi, non lungo il raggio. I banchi tengono i loro
      override (`LOOP_SIGMA_YAW`, `ACC_RANGE`). Il gate del gemello di
      carta identico al byte, e i replay `evaluate`/`trajectory` di dieci
      sessioni registrate (apartment, casa_grande, da zero e riprese)
      identici al byte prima e dopo.
- [x] 2026-10-01: i resti delle rimozioni qui sopra trovati da un audit.
      Le gambe dell'esploratore non leggono più `passage`, `gap`, `spin`
      né `cliff_margin_m` (nulla di suo li imposta da quando è andato il
      vecchio percorso delle gambe; `robot.map_step` li tiene per un
      chiamante esterno), e se ne vanno `PASSAGE_DROP_PATH_MARGIN_M` e
      `frontier::waypoint` (usato solo da un test). Gli script delle case
      del gemello saltano una sessione, un giro o un risveglio il cui
      gemello non è partito invece di aspettare su un log vuoto.
      `scripts/knobs.py` legge `TRACK` com'è (1 accesa, altrimenti spenta;
      assente: quella della config), dà il default di
      `MAPLOC_HEAD_LEAD_MS` in ms, e il suo controllo incrociato copre
      anche i nomi letti con `env::var`/`envf`/... I `__pycache__`
      tracciati fuori da git. Il gate del gemello di carta identico al
      byte.
- [x] 2026-10-01: una chiusura di loop può correggere l'angolo di 4° al
      massimo (`MAPLOC_LOOP_CAP_YAW`, 0.45 -> 0.07 rad). Con la verità
      fitta (x17–x19) chiusure singole chiedevano 16–21° mentre l'angolo
      della posa era giusto a 2°, e il grafo, diluendole, piegava comunque
      l'angolo di 4–9° quando ne arrivavano abbastanza insieme: le
      chiusure che chiedono 2° o più spesso iniettano errore, e nessuna
      caratteristica di una chiusura (residuo, raggi, dispersione dei
      testimoni — `MAPLOC_LOOP_DEBUG=1` li stampa) separava le giuste
      dalle sbagliate; un tetto sì. Venti sessioni rigiocate di tre
      corse, media dell'ATE RMS per tetto: 0.45 rad 0.0946 m, 0.15 0.0939,
      0.10 0.0905, 0.07 0.0891 (8 sessioni meglio, 2 peggio, l'escursione
      peggiore 0.36 -> 0.28 m, RMS dell'angolo 2.40° -> 2.21°), 0.05
      0.0911, 0.04 0.0898. Dal vivo sul gemello (protocollo final_house,
      quattro sessioni da 1800 s e un giro di `go_to` per corsa): con 0.07
      (x20, x22, x23) l'errore mediano dell'angolo è stato 0.63–0.92° in
      tutte e cinque le corse, con 0.45 (x18, x19, x21) 0.97–1.26° in
      tutte e quattro; il suo RMS più basso in casa_grande (1.40–2.03°
      contro 2.08–2.39°), misto in casa_arredata (1.80–2.76° contro
      2.22–2.38°), dove lo gonfia il ritardo nelle giravolte qui sotto.
      Muri sulla verità 95–100 % contro 96–99 %, pavimento noto 94–96 % in
      entrambi i casi, ogni viaggio arrivato (6/6, 8/8), nessuna caduta,
      buchi fantasma 0–1 contro 0–2.
- [x] 2026-10-01: `main` fissato a daemon-v0.15.0 (API 37; prima
      daemon-v0.14.4, API 34). Le API 35–37 sono aggiunte: `velocities`
      (rad/s) e `currents_ma` (corrente presente, mA, in modulo) su
      `robot.state`, indicizzate come `JOINT_NAMES` e assenti quando non
      riportate, e due campi di `update.status`; `kinematics` non cambia.
      L'unica modifica: la fixture `RobotState` della lane nomina i due
      campi nuovi. 153 test, il gate del gemello di carta identico al
      byte.
- [x] ~~Perché alcune chiusure di loop misurano male l'angolo (x13: 5° di
      errore, la posa dal vivo 35 cm fuori, σ 0.08 m); si misura con la
      verità fitta (`LOOP_LOG`, `POSEERR_DT=0.5`). Sigma d'angolo del loop
      a 0.5 provata e tolta: i parametri di maploc si giudicano su almeno
      12 sessioni.~~ Risposto in parte (2026-10-01): perché una chiusura
      misuri male non si sa — nulla di ciò che porta lo dice — ma la sua
      correzione d'angolo ha un tetto di 4°, vedi la voce qui sopra.
- [x] 2026-10-01: una sosta lunga non fa più camminare la posa lungo un
      muro. Su casa_grande (localize, quack-navd su `control-contract`) un
      `go_to` è arrivato a (1,00, 2,20) e la papera è rimasta ferma ~14
      minuti: 132 "tracked pose corrected against the map", ognuna sotto i
      3 cm e ognuna a migliorare il residuo della sua finestra (~0,013 ->
      0,010 m), sommate dx +1,56 m, dy -0,13 m; la posa sulla mappa è finita
      a (2,54, 1,94), la verità a (1,19, 1,93), e ogni `go_to` falliva "no
      way to … on the map". La registrazione (`1790876371.mdlg`, la
      `casa_grande` salvata caricata a 10 s, congelata) la rigioca con
      `trajectory`: 132 correzioni, dx +1,586, dy -0,123, la posa a (2,56,
      1,96). Causa: la papera guardava un solo muro lungo (quello a nord
      della casa, angolo 61° -> 140°: girava sul posto, odometria +80° in
      14 min, traslazione sotto i 4 cm), e il match di ogni finestra
      prendeva come prior la risposta della finestra prima, così ogni
      correzione diventava la partenza della successiva. Lungo il muro la
      scena non dice quasi nulla — un match libero dalla verità e dalla
      posa finiscono entrambi a residui di 0,0002-0,006 m ovunque fra x
      1,1 e 2,6 — ma la matrice normale, sulla ruvidità dell'inchiostro,
      dava un condizionamento mediano di 0,34 (la soglia della proiezione è
      0,10), e nulla veniva proiettato via: |correzione| media 11,6 mm
      lungo l'autovettore debole, 4,0 mm di traverso. Non l'odometria (6 mm
      / 38 mm in x/y nella sosta), non la testa, non l'inchiostro
      (congelata: 628 submap per tutto il tempo). Corretto: le finestre di
      una sosta tengono il prior, in posizione, dove la sosta è cominciata
      (col trasporto dell'odometria da allora, senza le loro correzioni);
      quello dell'angolo resta della posa, perché le finestre correggono la
      deriva d'angolo dell'odometria. Lo stesso replay: 85 correzioni, la
      posa sempre entro 9,4 cm da dove si era fermata, 2,7 cm alla fine.
      Quaranta sessioni di dieci corse (x17-x24, apartment, casa_arredata,
      casa_grande; s1 da zero, s2-s4 sulla sessione prima), ATE RMS medio
      0,0913 -> 0,0920 m, mediana 0,0918 -> 0,0932, 14 meglio e 14 peggio
      di oltre 5 mm, il peggiore +5,3 cm (x24-grande s2, 82 -> 81 loop):
      rumore. Ancorando anche l'angolo 0,0920 (8 meglio, 13 peggio);
      facendo anche partire il match dall'ancora 0,0935. Test:
      `a_long_stand_does_not_walk_the_pose_along_a_wall` (0,24 m prima,
      0,04 dopo). Il cancello del gemello di carta identico al byte. Da
      verificare dal vivo: `go_to`, poi 15 minuti ferma col campionatore
      della verità.
- [x] ~~2026-10-01: la papera del gemello gira sul posto mentre sta ferma:
      +80° in 14 minuti dopo quel `go_to` (odometria e verità d'accordo:
      61° -> 140°), circa 0,1°/s, sotto la soglia del test di fermo. Perché
      — un `vyaw` rimasto (l'ultimo passo dello stick chiedeva 0,024 rad/s),
      o il controllore in piedi — non si sa.~~ Risposto (2026-10-01): la
      rete in piedi sul gemello, non quack-nav. Una papera che non ha mai
      camminato — casa_grande, `HOMECOMING=off`, abilitata e lasciata in
      piedi, nessun `robot.move`, nessun comando alla testa mai inviato
      (`robot.state`: policy `stand`, `move.requested` e `move.applied`
      [0, 0, 0] a ogni campione, `limited_by` `deadman`, testa a 0) — ha
      girato di +49,5° in 522 s (0,095°/s, odometria e verità al decimo di
      grado) ed è scivolata di 8,5 cm: lo stesso ritmo di dopo il `go_to`.
      Il twist di robotd è una EMA (`control.cmd_alpha`) che si spegne
      entro un secondo dall'ultimo intento, e il deadman azzera comunque
      l'obiettivo; la rete in piedi si sceglie sotto 0,05 di modulo e
      riceve quel che resta, qui zero. Quindi la policy in piedi di MuJoCo
      deriva con comando nullo; se lo faccia la papera vera non è misurato.
      Niente da correggere in quack-nav: la sosta (sotto) segue la
      rotazione con l'odometria.
- [x] 2026-10-01: **la sosta: lunghe pause da ferma** (`RestConfig`,
      maploc). La papera sta spesso ferma dieci minuti, a volte trenta.
      Ferma da un minuto senza un lavoro che guidi il corpo (la maniglia di
      esplorazione di quack-navd: `go_to`, esplorazione, giro dei bordi,
      l'esplorazione del ritorno a casa), il mapper si riposa: nessuna
      finestra integra o corregge la posa, la porta solo l'odometria, e
      mapd smette di riproiettare i frame di profondità che scarterebbe.
      Una *guardia* giudica una finestra contro la mappa alla posa portata
      all'inizio della sosta e ogni 120 s, senza applicare niente; la testa
      spazza una volta per lei (6 s, la finestra lunga una spazzata), perché
      una testa ferma ha visto la papera che girava guardare un angolo che
      la mappa non sapeva giudicare (78 raggi su 895, poi 1 su 960).
      Verdetti: `agrees`; `drifted` quando il match del tracciamento
      sposterebbe la posa (5 cm, 0,05 rad) o spiega un residuo fuori — oltre
      0,06 m, o 0,01 m oltre la migliore guardia della sosta — e, la prima
      volta in una sosta, quando niente lo spiega (si chiede prima alle
      finestre, sotto un residuo di 0,10): la sosta finisce e le finestre
      correggono, con il loro prior riancorato dove la sosta ha lasciato la
      posa; `contradicts` quando è fuori e inspiegato dopo di allora,
      richiesto subito, e due di fila rendono la posa dubbia: persa, come la
      rende il watchdog, cercata entro 1 m e 0,6 rad, ripresa non
      verificata dopo 8 finestre come farebbe una sosta sveglia. Una sosta
      che ha già dubitato non dubita di nuovo sullo stesso residuo (sul
      gemello veniva richiesto ogni 72 s). Un lavoro, qualunque movimento,
      una spinta, una seduta o una caduta chiudono la sosta al primo tick.
      Esposto: `resting` e `rest_watch` in `robot.map_status` e
      `map.frame`; il log dice quando si riposa, ogni guardia, ogni
      risveglio e perché. `MAPLOC_REST=0` tiene sveglia ogni sosta.
      Misurato. *Perché la papera del gemello gira e scivola da ferma*: vedi
      la voce sopra (la rete in piedi, non quack-nav). In una sosta (dal
      vivo, 2026-10-01, una build iniziale) è scivolata di 0,78 m di lato in
      trenta minuti con l'odometria a 9 mm — da sveglia, rigiocata, la posa
      non l'ha seguita neanche così (0,775 m alla fine; l'ancora della
      sosta di 0fad2c0 la tiene, l'odometria non la vede). *Dal vivo,
      trenta minuti dopo un `go_to` a soggiorno* (casa_grande, localize,
      verità ogni secondo): corsa 3 (guardie con la spazzata, prima delle
      ultime due regole): la papera ha girato di 139° ed è scivolata di
      22 cm, la posa in media a 5,5 cm dalla verità (mediana 5,2, al peggio
      11,2), l'angolo entro ~1°; un dubbio a ~11 cm rilocalizzato in 15 s.
      L'ultima corsa dal vivo: scivolata di 12,5 cm, errore medio 7,9 cm
      (al peggio 13,4), un dubbio, la ricerca vicino alla posa non ha saputo
      far meglio e ha ripreso non verificata, e nessun dubbio dopo.
      *Rigiocate* (le quattro lunghe soste registrate, codice finale,
      sosta spenta -> accesa, errore medio): 0,088 -> 0,057 m (corsa 3),
      0,037 -> 0,046 (l'ultima corsa), 0,394 -> 0,394 (lo scivolamento di
      0,78 m), 0,237 -> 0,266 (la registrazione di 0fad2c0, giudicata su
      una verità ferma): pari, gli errori peggiori pari o più bassi. Da
      sveglia dal vivo per confronto (`MAPLOC_REST=0`, 10 minuti nello
      stesso punto): la papera è scivolata di 9,7 cm, errore medio 12,0 cm,
      al peggio 18,2. *Risveglio*: un `go_to` dalla sosta l'ha chiusa
      0,12-0,13 s dopo la chiamata (la maniglia del lavoro si legge a ogni
      tick di `robot.state`, prima che il primo comando del lavoro possa
      muovere il corpo); la prima finestra integrata 2,2 s dopo la chiamata,
      prima della prima rotazione del viaggio (4,7-5,1 s: la pianificazione
      del percorso); il viaggio cammina sulla posa portata dalla sosta —
      quella che la guardia ha giudicato negli ultimi due minuti — e le sue
      soste (ogni 0,4 m, dopo ogni rotazione di 0,5 rad) la correggono,
      limitate (0,30 m, 0,20 rad); arrivi a 0,10 e 0,15 m. Un rapimento con
      scossone (0,58 m, 0,4 rad) l'ha svegliata sull'angolo dell'odometria
      0,14 s dopo, il watchdog l'ha persa, la ricerca l'ha ritrovata in
      20 s (0,14 m). Uno silenzioso (0,30 m, angolo intatto): la guardia
      successiva, 124 s dopo, ha visto il suo residuo passare da 0,012 a
      0,091 e ne ha dubitato. *Niente resta degradato dopo un risveglio*: le
      finestre integrano dalla prima finestra della sosta seguente
      (stop_and_scan inchiostra di nuovo, un test lo verifica), la guardia
      dei dislivelli legge tofd per conto suo, `map.pose` è arrivata a
      15,8-16/s a riposo come da sveglia, i campi del frame seguono. *CPU*:
      quack-navd sul Mac, tutto il demone, il 2,72 % di un core fermo da
      sveglio contro il 2,00-2,35 % a riposo; il replay di una sessione di
      37 minuti con una sosta di 30, 21,9 s -> 11,9 s di CPU. *Corpus*: le
      quaranta sessioni di 0fad2c0 con `MAPLOC_REST=0` identiche al byte;
      con la sosta, che in un replay nessun lavoro trattiene, 13 sessioni
      di 7 corse si riposano almeno una volta: ATE RMS medio 0,0920 ->
      0,0913 m, mediana 0,0932 -> 0,0890, 2 meglio e 4 peggio di oltre 5 mm
      (peggiore +9,3 mm, x19-grande s3; migliore -4,6 cm, x24-grande s2), le
      altre 27 uguali: rumore. Test: sosta e risveglio, un lavoro o una
      spinta che la chiudono al primo tick, un trasporto dubitato e
      ritrovato, un dubbio non richiesto di nuovo, una deriva corretta.
      Aperto: lo scivolamento che la rete in piedi del gemello fa lungo un
      muro si vede appena da qualunque finestra, sveglia o a riposo — 10-13
      cm di errore dopo mezz'ora, da sveglia non meglio. E la ricerca del
      dubbio: con il codice finale un trasporto silenzioso di 0,35 m è
      stato visto dalla guardia successiva (120 s dopo, residuo 0,040 ->
      0,249) e messo in dubbio, ma la ricerca entro un metro non ha
      confermato niente nelle sue 8 finestre e la posa è ripresa non
      verificata a 0,47 m, come avrebbe fatto una sosta sveglia; il `go_to`
      dopo ha perso la posa in una sosta ed è arrivato a 0,48 m. La ricerca
      globale che si fa dopo una caduta ha confermato un alias a 3,8 m da
      una sola vista da ferma (rigiocato), quindi non è la risposta; il
      cammina-e-guarda del ritorno a casa, o nessuna resa quando la sosta
      aveva visto la mappa d'accordo proprio in quel punto, sono i
      candidati — non misurati.
- [x] 2026-10-01: una rilocalizzazione non inchiostra più la mappa
      congelata. La finestra che confermava una posa inchiostrava tramite
      `resume_at` mentre il mapper era ancora perso (`frozen()` è falso
      allora), così ogni avvio e ogni recupero in localize aggiungeva una
      submap alla casa salvata — 627 -> 628 all'avvio del gemello, quella
      che contava la voce di 0fad2c0 sopra — e una sosta cominciata dopo
      giudicava le sue finestre contro il proprio inchiostro (residuo 0,000
      su 1787 raggi mentre la papera scivolava). `resume_at` e `ink`
      leggono il `frozen` della configurazione. Trenta sessioni (s2-s4 del
      corpus) rigiocate congelate, 0fad2c0 -> questa: una submap in meno
      ciascuna, ATE RMS medio 0,1183 -> 0,1169 m, mediana 0,1098 -> 0,0971,
      4 meglio e 4 peggio di oltre 5 mm (peggiore +3,4 cm, x23-grande s2):
      rumore. La modalità di mappatura non cambia (il corpus identico al
      byte).
- [x] 2026-10-02: **una papera spostata mentre si riposava ritrova
      dov'è prima di partire** (dell'utente: può essere spostata ovunque
      senza saperlo). Ogni dubbio sorto a riposo rende la posa *non fidata*
      (`Mapper::untrusted`): due guardie contraddette dalla mappa, una spinta
      fuori dalla sosta oltre un urtino (odometria 5 cm o 0,15 rad senza
      che nessuno la faccia camminare — un trasporto gira subito l'angolo
      IMU del gemello), una seduta o una caduta. Non fidata è il perso di un
      avvio sulla mappa viva — cercata su tutta la mappa, "non spostata" il
      seme morbido, la mappa ombra che cammina con lei, niente ripreso non
      verificato — ma cercata solo mentre un lavoro lo chiede: nessuna
      finestra, nessuna riproiezione, nessuna spazzata mentre la papera sta
      ferma senza niente da fare. Un `go_to` o un `map_explore` chiesto
      allora risponde `relocalizing: true` e passa la sua chiamata al
      rilocalizzatore (`quack-nav/src/relocate.rs`), che fa la ricerca
      cammina-e-guarda del ritorno a casa (`homecoming::find_pose`, budget
      4 × `boot_search_s`) e ripete la chiamata quando maploc conferma;
      `explore.state` è `relocalizing` con "the duck may have been moved:
      finding where it is first", la meta accanto; non trovata nel budget, il
      lavoro fallisce e niente ha camminato verso la meta; uno stop la ferma.
      Una sosta fidata parte subito come prima. `untrusted` viaggia in
      `map.frame` e `robot.map_status`. Inoltre: il mapper della mappa ombra
      era costruito con la configurazione della mappa viva, così in localize
      era congelato, non inchiostrava niente e non chiedeva mai (in nessuno
      degli avvii in localize del gemello); ora non è mai congelato e non si
      riposa mai. Dal vivo (casa_grande, localize, verità ogni secondo), il
      codice finale: una sosta di trenta minuti dopo un `go_to` (la papera
      ha girato da 66° a 155° ed è scivolata di 8 cm): guardie d'accordo, una
      deriva ha svegliato le finestre a 888 s, errore medio 10,0 cm, mediana
      9,6, al peggio 17,2 (lo scivolamento non visto, come da sveglia); (c)
      un `go_to` da quella sosta fidata: svegliata 0,13 s dopo la chiamata,
      prima finestra a 2,2 s, primo passo a 2,7 s, arrivata 76 s dopo a
      0,27 m (era partita a 0,17 m); (a) in cucina la prima guardia
      contraddiceva già i 0,28 m dell'arrivo ed è seguito un trasporto
      silenzioso di 0,35 m: non fidata alla seconda guardia, 6 s dopo; il
      `go_to` si è rilocalizzato in 71 s (6 passi, confermata a 0,05 m), il
      viaggio è partito 2 s dopo, arrivata 154 s dopo la chiamata a 0,15 m;
      (b) portata a 3,3 m in un'altra stanza e girata di 86° durante la
      sosta: non fidata allo stesso tick (la spinta), il `go_to` ha trovato
      la posa in 70 s (il fit dell'ombra a 62 s, confermata a 69 s, a
      0,02 m), arrivata 161 s dopo la chiamata a 0,02 m. quack-navd il 2,2 %
      di un core del Mac a riposo, il 2,0 % non fidata e ferma, il 6,5 %
      mentre la ricerca camminava. Corpus con il codice finale:
      `MAPLOC_REST=0` identico al byte a 0fad2c0 (40/40); con la sosta ATE
      medio 0,0920 -> 0,0913 m, 2 meglio e 4 peggio di oltre 5 mm, nessuna
      sessione non fidata (un replay non ha lavori, quindi un replay non
      fidato non cercherebbe più: non è successo). Test: non fidata finché
      un lavoro non chiede, una spinta e una seduta che tolgono fiducia, il
      rilocalizzatore che fa partire il viaggio solo dopo la conferma, che
      fallisce o si ferma senza far partire niente.
- [x] 2026-10-02: **`robot.move` ha la guardia del dirupo, sempre
      accesa** (dell'utente: un `robot.move` in avanti sul bordo di una
      scala ci cadeva — era una mossa cieca a tempo senza nessuna guardia,
      e ci guidano il "vai avanti" dell'agente vocale e la scheda Avanzate
      di quack-control). Il ciclo a tempo
      (`quack_duck::body::timed_move_guarded`) chiede a una guardia prima
      del primo comando e a ogni tick; `tools::guarded_move` risponde
      dall'ultimo secondo di frame della guardia, anche quelli in cammino,
      come giudica la gamba cieca (`hole_in_lane_walking`: un buco vero,
      non il piede di un muro, due frame d'accordo quando ce ne sono due):
      un bordo vicino entro `MOVE_DROP_REACH_M` 0,40 m (becco 0,15, inerzia
      e latenza ~0,08, margine) nella corsia `MOVE_DROP_LANE_M` 0,17 m la
      ferma, inviato uno zero esplicito (una decisione, non un keepalive).
      Indipendente dalla posa e dalla mappa. Coperte: le mosse in avanti,
      la corsia girata con la componente laterale; non coperte: la
      retromarcia, i passi laterali puri (il sensore guarda avanti e in
      basso); non giudicate: le rotazioni sul posto; `off` senza guardia o
      senza sensore. La risposta: `done`, `stopped`, `walked_s`,
      `cliff_guard`. Solo le mosse dei chiamanti (vedi la voce su x25 più
      sotto): le gambe della papera stessa passano da
      `tools::internal_move`; anche il `blind_move` del gemello di carta è
      senza guardia (gate invariato). Dal
      vivo, casa_grande (VIEWER on), la papera davanti al buco del soggiorno
      a 1,15 m: i primi 3 s camminati, la seconda fermata dopo 1,71 s col
      tronco a 0,56 m dal bordo (i frame in cammino mettono il bordo a
      0,00–0,88 m: l'estremo vicino ignoto, quindi la guardia ferma
      subito), la successiva dopo 0,61 s, poi ogni chiamata rifiutata a 0 s
      (da ferma, bordo a 0,35–0,80 m). Nove chiamate su 4 m di pavimento
      libero: nessuno stop falso. Test: corsia, portata e accordo della
      guardia; le parole della copertura; `robot.move` contro un robotd
      finto — cammina sul libero, fermato a 0,2 s da frame inviati a metà,
      rifiutato sul bordo, la retromarcia non coperta; la guardia del ciclo
      a tempo e il suo unico zero.
- [x] 2026-10-02: **`map_step` su una posa incerta: il solo sensore.** Il
      passo controllava i muri mappati alla posa creduta — il muro davanti,
      i lati del passaggio, lo scostarsi dal muro e il centrarsi — e solo
      `tracking` li condizionava. Ora `tools::pose_known` (tracking e non
      `untrusted`) li condiziona tutti, anche lo spazio libero in un rifiuto
      e nella risposta: su una posa persa o non fidata sarebbero giudicati
      nel posto sbagliato, quindi restano fuori, e valgono solo i controlli
      del sensore di profondità (la guardia del dirupo, l'ostacolo nella
      corsia, "fermati prima" dove non ha guardato). `StepPlan::sensor_only`;
      il `checks` della risposta è `"position uncertain: checks from the
      sensor only"` (altrimenti `"map and sensor"`), con un suggerimento. I
      libri dell'esploratore (`drop_on_path`) sono dell'esploratore, non del
      passo, e l'esploratore cammina solo su una posa fidata. Test: un muro
      mappato a 0,25 m davanti rifiuta il passo su una posa fidata e non su
      una non fidata o persa (solo sensore, nessuna sterzata, lunghezza
      piena); un buco visto dal sensore lo rifiuta ancora, senza spazio
      libero dalla mappa; una direzione non guardata chiede ancora la sosta.
      I frame del gemello di carta sono sempre fidati: gate invariato.
- [ ] Più avanti: **un controllo di coerenza sensore-mappa a ogni passo** —
      quello che il sensore di profondità vede in una sosta contro quello
      che la mappa mostra alla posa creduta (muri visti dove la mappa ha
      pavimento, pavimento dove ha muri), così che anche una posa sbagliata
      ma ancora `tracking` ricada sui controlli del solo sensore (`fit.rs`
      lo misura nelle soste dell'esploratore; `map_step` non ancora).
- [x] 2026-10-02: **guidare la papera in giro liberamente non le fa
      perdere la posizione** (dell'utente: qualcuno la porta solo in giro,
      con `robot.move`, `map_step` o col teleop di Pollen — il gamepad
      tramite `padd`, la console — che la muove tramite robotd senza che
      quack-nav lo sappia). Verificato, non cambiato: il "qualcuno la sta
      facendo camminare" della sosta è `MapperSample::moving`, ricostruito
      in `mapd::feed` da `robot.state.policy`, l'etichetta di passo di
      robotd (daemon-v0.15.0, `robotd/src/control.rs`): `walk` ogni volta
      che il twist di comando smussato (`move.applied`, una EMA
      dell'ultimo `robot.move` di qualunque client) supera la soglia di
      stazione (0,05) — il camminare di qualunque client, anche del
      teleop; sotto, la rete di stazione tiene il corpo fermo, quindi
      `move.applied` non aggiunge nulla che l'etichetta non dica. Un
      movimento con etichetta `walk` (o di un'abilità, un calcio) sveglia
      la sosta come "motion": la posa segue l'odometria, niente non
      fidato, le finestre della sosta dopo la correggono come sempre. Solo
      un movimento che l'andatura non spiega — odometria oltre 5 cm o 0,15
      rad senza camminare (un trasporto, un sollevare e riappoggiare), una
      seduta, una caduta — la rende `untrusted`; le soglie restano. Test:
      camminata 2,2 m andata e ritorno durante la sosta (`moving`, engaged
      falso), gli ultimi 2 cm di assestamento sotto l'etichetta di stazione:
      "motion", mai non fidata, tracking, finestre integrate, la posa entro
      0,1 m; un salto da trasporto di 0,4 m e 0,5 rad in un tick: "pushed",
      non fidata subito. Dal vivo (casa_grande): a riposo, guidata 16 s a
      vx 0,3 tramite robotd a 50 Hz, come fa `padd` (l'andatura ha deviato:
      1,17 m netti, 108° girati) — "rest over — the body walked",
      untrusted falso, tracking, lo spostamento della posa della mappa
      (0,97, −0,66) contro quello vero (0,973, −0,658), le finestre dopo
      integrate. **robotd non ha protezione dai dislivelli**
      (daemon-v0.15.0: il deadman, l'escursione dei giunti, i target
      finiti e il rilevatore di caduta; legge tofd solo per il theremin):
      il teleop di Pollen scende da una scala, e la guardia di quack-nav
      non può fermare un guidatore che non sente. Chiesto a monte
      (`docs/study/upstream-asks.it.md` §8: uno stop sui dislivelli nello
      strato di sicurezza di robotd, alimentato da tofd,
      `move.limited_by = "cliff"`), detto nella nota di sicurezza del
      README.
- [x] 2026-10-02: **il movimento autonomo della papera: detto,
      fermabile, e poi fermo** (dell'utente: il ritorno a casa può muovere
      la papera da sola — la ricerca guarda-e-cammina all'avvio,
      l'esplorazione su mappa nuova del passo 3, una sessione progressiva,
      la rilocalizzazione della sosta prima di un lavoro — ma deve dirlo,
      uno STOP deve fermare tutto, e dopo uno STOP la papera non deve
      ripartire da sola in quell'accensione, e dev'essere libera di essere
      guidata a mano). `ExploreStatus::self_started` (perché, mentre si
      muove), `explore.state` `searching` per la ricerca all'avvio
      (`homecoming::search`, `ExploreHandle::search_began/ended`), il
      motivo in `explore.reason`, un suggerimento di `map_status`, una riga
      di avviso una volta quando parte ("the duck is moving on its own —
      …; robot.go_to {"stop": true} stops it"). Lo stop dell'utente
      (`ExploreHandle::user_stop`, da `go_to`/`map_explore` `stop`, lo STOP
      di quack-control) imposta un fermo condiviso con gli handle dei
      lavori (`ExploreHandle::child`): ogni mossa autonoma — un thread che
      guida da sé (`tools::mark_self_driven`: il ritorno a casa, il
      rilocalizzatore) o il robot di un lavoro — finisce entro un tick (la
      guardia del ciclo a tempo), la sua sosta è accorciata, e la mossa o il
      lavoro successivi sono rifiutati ("stopped by the user: …"); il
      ritorno a casa controlla il fermo a ogni passo ed esce ("homecoming:
      stopped by the user; not searching again until asked"). Il fermo dura
      finché l'utente non chiede un lavoro (`go_to`, `map_explore`). Lo stop
      agisce prima del lucchetto del robot (`tools::before_the_lock`, dalla
      corsia del chiamante del demone): la ricerca all'avvio tiene il
      lucchetto per un passo intero, e uno STOP che lo aspettava arrivava
      7–8 s dopo con la gamba camminata (dal vivo: 0,18 e 0,33 m dopo la
      chiamata); con questo, 0,15 s e 3 cm di inerzia. Un `robot.move` o
      `map_step` a mano mentre la papera si muove da sola ferma quel
      movimento e obbedisce (`stopped_own` nella risposta); mentre corre un
      lavoro chiesto dall'utente, entrambi sono rifiutati (`map_step` da
      ora, come documentato). Dal vivo (casa_grande, localize, ritorno a
      casa acceso, la papera nata nello studio): `searching`,
      self_started, il suggerimento e la riga di avviso al caricamento;
      STOP durante una gamba: risposta in 0,15 s, `stopped`,
      `stopped_by_user`, il ritorno a casa uscito 3 s dopo, 30 s ferma
      dopo (7 mm di deriva in piedi); `robot.move` a mano subito dopo:
      camminato 2 s; a un nuovo avvio, un `robot.move` a mano durante la
      gamba della ricerca: obbedito subito, la ricerca fermata
      (`stopped_own`); `map_step` a mano sulla posa persa: camminato,
      `checks` "position uncertain: checks from the sensor only". Test: la
      ricerca all'avvio detta, un `go_to` nel frattempo informato su come
      fermarla, lo STOP che ferma e tiene, la mossa e il lavoro autonomi
      rifiutati durante il fermo senza nulla inviato, una mossa a mano
      subito dopo e durante; la gamba in corso di un lavoro finita a 0,2 s
      dallo stop dell'utente, con uno zero; uno STOP che raggiunge un passo
      che tiene il lucchetto in meno di 0,5 s; la rilocalizzazione segnata
      come autonoma.
- [ ] **quacksat: dirlo ad alta voce** — quack-navd non ha un canale per
      spingere un annuncio al front end vocale (quacksat interroga
      `nav.take_question` per il "dove siamo?" dell'esploratore, nient'altro).
      Finché non c'è, quacksat dovrebbe interrogare `robot.map_status` e
      parlare una volta quando `explore.self_started` diventa vero ("Sto
      cercando dove sono — dimmi stop per fermarmi"), e una volta quando
      `stopped_by_user` tiene; oppure quack-navd si dota di un
      `nav.take_announcement` come `nav.take_question`.
- [x] 2026-10-02: **la guardia sempre accesa è solo dei chiamanti.** x25
      (casa_arredata, esplorazione da zero, move-guards): le gambe a bastone
      dell'esploratore passano da `Body::blind_move`, che era
      `execute("robot.move")` e quindi portava la nuova guardia — 17 gambe
      fermate vicino al buco vero del corridoio (x 2,0–2,6), spesso a 0,00
      s, quattro in 20 ms; l'esploratore poi "sealed in by local obstacles"
      e "stuck on this spot again and again" (mai in x22/x24), poi ha fatto
      il giro di un buco a (−0,42, 0,14) che non c'è. Ora la separazione è
      esplicita: lo strumento `robot.move`, chiamato da un client
      (nav.call), è `guarded_move`; le mosse della papera stessa —
      `Body::blind_move` per l'esploratore, il giro dei bordi e i viaggi,
      `homecoming::blind_move` per gli impulsi e le rotazioni della ricerca
      — chiamano `tools::internal_move`, la mossa a tempo com'era prima
      (fermata solo dallo STOP dell'utente), e una chiamata autonoma o di un
      lavoro che arriva allo strumento per nome è dirottata lì. Test: lo
      stesso buco a 0,3 m davanti ferma il `robot.move` di un chiamante e
      né il `blind_move` di un lavoro, né lo strumento dal robot del lavoro,
      né la mossa di un thread autonomo. Trovato strada facendo, non
      sistemato qui: il bastone ignora la risposta di `blind_move` e legge
      un passo che non ha mosso il corpo come uno stallo, tre come un urto,
      e mette a registro un ostacolo al naso (`STALLS_TURN`) — un passo che
      torna subito (rifiutato, robotd perso, il fermo dell'utente) gira in
      millisecondi e registra ostacoli fantasma. I punti del buco fantasma
      non li ha registrati la guardia (i dislivelli si registrano solo con
      `record_drops` nelle soste; la papera è passata per x ≈ −0,4 alle
      08:49, nove minuti prima del primo stop): come ci siano finiti resta
      aperto.
- [ ] Il bastone dovrebbe leggere la risposta di `blind_move`: un passo
      rifiutato o accorciato non è un urto, e non va ripetuto senza una
      sosta.
- [x] 2026-10-02: una casa dichiarata completa non viene congelata dopo
      un'accensione in `stop_and_scan` (il default della papera): il
      ritorno a casa conferma la posa sulla mappa salvata e naviga, ma
      maploc continua a disegnarci (casa_grande 627 → 630 sottomappe,
      "still window integrated" mentre naviga soltanto). `localize`
      congela la mappa caricata appena la posa è confermata;
      `stop_and_scan` deve fare lo stesso quando la casa della mappa è
      `done` (o dichiarata dall'utente). Trovato dalla prova della vita in
      stop_and_scan del 2026-10-02 (accensione, "esplora da capo", go_to
      sulla mappa appena congelata, riaccensioni altrove); da correggere
      dopo, su un branch a parte.
      **Corretto.** La causa: il ritorno a casa congelava una casa completa
      solo dentro `resume_exploring`, che usciva subito con `resume_explore`
      spento (il default del gemello, e della prova). Ora `robot.map_load`
      e `robot.map_adopt` congelano una casa completa appena la caricano
      (`tools::freeze_if_done`), come `localize` congela ogni mappa: il
      mapper cerca ancora come quando mappa (il congelamento morde una
      volta confermata la posa) e non disegna niente; la risposta porta
      `frozen`. Il ritorno a casa la ricongela alla conferma (idempotente),
      lo dice con o senza `resume_explore`, e dopo un'adozione non chiede
      più di esplorare una casa completa. `map_explore` su una casa
      completa è rifiutato come prima (`fresh` cancella, la mappa nuova
      non è mai congelata); una sessione sotto un altro `save_as` prima
      scongela una mappa congelata a run time. Sul gemello (casa_grande, la
      mappa dalla cucina, completa, stop_and_scan, HOMECOMING on, WIPE on,
      RESUME off), due accensioni: "the map is frozen" al caricamento e di
      nuovo a "home", 495 sottomappe dal caricamento alla fine (4 min e un
      go_to di 3,4 m; 12 min e un go_to di 4,5 m dopo la riaccensione
      altrove), `map_explore {}` rifiutato, uno sotto `save_as` "prova" la
      scongela ("live again", tornano le guardie del viaggio). Il log dice
      ancora "still window integrated" su una mappa congelata, come in
      `localize`: la finestra è giudicata e contata, non disegnata.
- [x] 2026-10-02: la percentuale della casa e la regola di fine sessione
      contano l'ignoto FUORI dalla casa quando il riferimento della mappa
      non è allineato con essa. "Esplora da capo" dalla cucina ha iniziato
      una mappa nella posa della papera, ruotata di ~204° rispetto alla
      casa: dopo due turni 45,2 m² di pavimento noto (la vecchia mappa
      completa: 47,1 m²), ma "50 %", "restano 44,6 m²", "bloccata: il pezzo
      ignoto più grande, 16,2 m², non è raggiungibile" — la griglia segue
      gli assi della mappa, i suoi angoli stanno oltre i muri, e il loro
      ignoto conta come casa. Mai visto nei banchi del gemello, che partono
      sempre dall'origine verso +x. Contare solo l'ignoto racchiuso dai
      muri (scartare i pezzi che toccano il bordo della griglia, o che
      stanno fuori dal contorno chiuso dei muri) in
      `largest_unknown_piece_m2`, `left_m2` e nella percentuale.
      **Corretto** (`explore::walls_box`): il riquadro in cui si conta
      l'ignoto è ruotato sui muri — la rotazione che allinea meglio le
      celle di muro su righe e colonne (mezzo grado, poi un ventesimo); gli
      assi della mappa restano finché le allineano almeno al 90 % (ogni
      mappa di x24 e x26: 0,93–1,00; la mappa dalla cucina 0,49), e un
      riquadro ruotato perde una cella per lato (un muro obliquo è una
      scaletta, e la striscia fra i suoi gradini e il riquadro univa i
      pezzi della casa attraverso ogni varco). Niente riempimento dal bordo
      della griglia: un muro esterno con un varco, o non ancora visto, lo
      fa entrare in casa. La mappa dalla cucina (`maploc/examples/dump_frame
      --as-navd`, letta da `quack-nav/examples/frontiers`): 55 % → 83 %,
      restano 37,9 → 9,5 m², pezzo più grande 15,4 → 2,2 m² (la vecchia
      mappa allineata della stessa casa: 80 %, 11,6, 2,7). Le due mappe
      ruotate di 15/30/45/200/290° sulla carta: 82–83 %, 9,5–9,9 m²,
      2,2–2,4 m². Le 19 mappe di x24 e x26 (allineate): identiche alla
      cella. Il cancello del gemello di carta: identico. Cosa non conta:
      quello che sta oltre il riquadro dei muri — un varco in un muro
      esterno non fa entrare niente da fuori, e una stanza di cui non si è
      visto nessun muro resta fuori dal riquadro, come prima su una mappa
      allineata. Le frontiere non cambiano: su nessuna delle due mappe una
      cella di frontiera dà solo su ignoto fuori dal riquadro (nessuna
      cella libera sta fuori).
- [ ] 2026-10-03: una posa non fidata resta tale fino a un lavoro — dopo
      14 h ferma sul gemello (la policy di stand del simulatore ha portato
      la papera 2,3 m da sola) la posa era a 1,38 m ed era giustamente non
      fidata dal secondo controllo in disaccordo, e nulla l'ha più
      giudicata. Continuare il controllo leggero anche da non fidata
      (senza camminare né correggere): quando la mappa torna d'accordo —
      la papera rimessa dov'era — la fiducia torna da sola, e il prossimo
      go_to parte subito invece di cercare. Misurare prima il rischio di
      una fiducia sbagliata (un alias che va d'accordo). Prova
      (2026-10-03): dopo ~16 h ferma la posa era ancora a 1,38 m e non
      fidata; un `go_to` verso la cucina si è rilocalizzato in 97 s (6
      passi) ed è arrivato a 0,21 m dalla cucina vera — il rilocalizzatore
      fa il suo lavoro; il controllo risparmierebbe la ricerca.
- [x] 2026-10-03: **le prove della v0.2.0-rc2**, misurate sul gemello dopo
      le modifiche qui sopra, per le note di rilascio. *Banco dei risvegli
      in localize* (`WAKE_MODE=localize`, 2026-10-02, su 2a5a124: gli 8
      punti di partenza di casa_grande e i 6 di casa_arredata, poi gli
      stessi girati di 180°): 28/28 confermati giusti, nessuno sbagliato,
      nessuno mai, mediana 87 s (75–141 s), 0,01–0,15 m dalla verità, 0
      cadute. *x26* (il protocollo final-house su c7d352f, esplorazione da
      zero: casa_grande quattro sessioni, casa_arredata tre): muri sulla
      verità 98 % in entrambe (`map_vs_truth.py`), pavimento noto 96 % e
      94 %, 0 dislivelli fantasma. *La prova della vita in stop_and_scan*
      (2026-10-02, casa_grande, col congelamento della casa completa):
      un'accensione sulla mappa completa salvata, "esplora da capo" dalla
      cucina — tre turni, il terzo finito da sé, completa all'86 % —,
      `complete`, quattro `go_to` sulla mappa appena congelata, poi due
      riaccensioni altrove con due `go_to` ciascuna: 9/9 `go_to` arrivati
      (0,09–0,30 m dalla meta secondo la verità), 0 cadute, 438 sottomappe
      per tutti i giri dopo le riaccensioni.
- [ ] 2026-10-02: uno STOP senza niente in corso imposta comunque il blocco,
      così il ritorno a casa non avvia niente finché l'utente non chiede
      un lavoro (f36f51b): farlo valere solo quando qualcosa partito da
      sé si stava muovendo — decisione dell'utente, su un branch a parte.
- [ ] 2026-10-01: durante una giravolta veloce sul posto la posa della
      mappa può restare ferma fino a ~1.5 s, poi recuperare (x22
      casa_arredata: angolo sbagliato di 93° per 1.5 s con la posizione
      entro 5 cm). Visto in ogni corsa di casa_arredata da x18, mai in
      casa_grande. Il massimo dell'angolo di `traj_metrics` ne è gonfiato:
      leggere l'RMS e la mediana.
- [x] I risvegli dell'apartment a est del vano scala sono lenti: le
      finestre rifiutano per minuti un seme giusto. 2026-10-18, rimisurati:
      12 su 12 giusti, mediana 108 s, uno di 289 s (chiusa nell'ufficio);
      non più un limite (docs/results.it.md, Limiti noti).
- [ ] 2026-10-01: velocità e carico (corrente presente) dei servo su
      `robot.state` da robotd 0.15 (API v36: `velocities`, rad/s;
      `currents_ma`, mA): studiare il carico come rilevatore d'urto per
      gli ostacoli che il ToF non vede.
- [ ] 2026-10-02: un gradino invece di un buco — mai provato. Un gradino
      in discesa (pochi centimetri verso un pavimento più basso, un
      soggiorno ribassato, una soglia) e uno in salita (una pedana, una
      soglia rialzata): la guardia del dirupo e `QK_EDGE_DISCRIMINATE`
      registrano un gradino in discesa come un buco da evitare (dovrebbero:
      la papera non sa scenderlo), leggono l'alzata di un gradino in salita
      come muro o come ostacolo basso, e la mappa disegna il bordo al posto
      giusto? Serve una scena del gemello con gradini di varie altezze (2,
      5, 10, 15 cm, in salita e in discesa) e le misure della sonda del
      dirupo su di essi.
- [ ] 2026-10-02: ostacoli temporanei, da rimisurare — il punto 6
      (2026-09-19) aveva costruito la guardia degli ostacoli in cammino
      sulla gamba cieca del vecchio percorso, tolto da 9975422
      (2026-09-30): verificare che i viaggi e il cammino dell'esplorazione
      (`explore/navigate.rs`, `stick.rs`) si fermino ancora per un oggetto
      lasciato davanti alla papera che cammina (`place_object` del gemello,
      `dyntest.sh`), e cosa succede quando viene tolto — gli ostacoli
      registrati nelle soste si dimenticano (la memoria locale di 3 s, "il
      planner lo evita d'ora in poi" dopo blocchi ripetuti), o una sedia
      tolta continua a chiudere una porta? Una persona che passa: ancora
      "un muro che si muove".
      2026-10-13: quattro regole per le cose che si muovono
      (docs/results.it.md, "Ostacoli in movimento"), tra cui le cose a
      libro dimenticate sul pavimento visto; in casa_porta del gemello
      (qualcuno in una porta) non ha mai dovuto scattare. Una sedia tolta
      da una porta che chiudeva: ancora da misurare.
- [ ] 2026-10-03: la prima sessione sulla papera vera, secondo la
      checklist [first-duck-session.it.md](first-duck-session.it.md):
      sicurezza, installazione dei tre pacchetti di release, CPU, memoria,
      temperatura e frequenze sull'RK3566, prove a fasi (sensori, movimenti
      e la guardia del dirupo su un bordo sicuro, una stanza mappata,
      ritorno a casa su segni di nastro, go_to, riposo e un rapimento, voce,
      STOP), e le registrazioni riportate per l'`evaluate` di `maploc`
      contro il metro.

## 3. `go_to` (fatto in quack-nav, senza RPC upstream)
- [x] ~~Seguire upstream per un RPC tipo `robot.goto`~~ — non serve:
      pianificatore e follower girano in quack-nav (`robot.go_to`,
      `explore/navigate.rs`).
- [x] Strumento `go_to(place)`: `robot.go_to` cammina fino a un posto noto
      o a un punto della mappa e riferisce arrivo o fallimento.
- [ ] `look_at` tramite il `robot.look` esistente.

## 4. Più avanti, opzionale: semantica dalla telecamera (fuori bordo)
- [ ] Solo se luoghi + `where_am_i` si rivelano insufficienti: frame da
      mediad (`get_frame` o WebRTC), un server locale che etichetta ciò
      che l'anatra vede e arricchisce il registro dei luoghi ("cucina:
      forno, frigo"). Il video di casa non lascia mai il server locale.
- [ ] Scene graph a vocabolario aperto e `where_is(object)` /
      `describe_surroundings()` restano in questa fase.

## 5. L'app della mappa (studio, 2026-10-01)
- [ ] Un'app come quella di un robot aspirapolvere — mappa e posa dal
      vivo, tocca-e-vai, luoghi e stanze, controllo dell'esplorazione, e
      una chat con l'agente di quacksat — che funzioni anche fuori casa
      tramite il rendezvous di Pollen. Studiata in
      [`study/map-app.it.md`](study/map-app.it.md): mediad instrada solo
      `proto::Call`, quindi la proposta è un nostro adattatore registrato
      come producer a sé (`quack-linkd`), più una richiesta upstream di
      rotte di estensione. Aspetta le risposte dell'utente (§8 dello
      studio) e la domanda a Pollen se un producer di terzi è benvenuto.

Deciso il 2026-10-01: **prima la gestione locale** — una pagina in un
browser sulla rete di casa, servita sull'anatra da `quack-control`, un
piano di controllo in un repository a sé; quack-nav tiene il contratto che
usa ([control-contract.it.md](control-contract.it.md); studio, "Decisione
2026-10-01"). Il resto è rimandato, invariato come piano:

- [ ] 2026-10-01: l'accesso remoto sul canale di Pollen — `quack-linkd`,
      un nostro adattatore registrato come producer a sé sul rendezvous,
      con la sua lista ammessa (studio §1.2, §4 A).
- [ ] 2026-10-01: la richiesta upstream di rotte di estensione
      (`/etc/robot/ext.d/`, mediad che inoltra un prefisso registrato al
      nostro socket) — studio §4 C.
- [ ] 2026-10-01: il token Hugging Face dell'adattatore — un suo login
      device-flow, mai `/etc/robot/hf-token`, scope più stretti se HF lo
      consente (studio §5 "Token").
- [ ] 2026-10-01: le domande per Pollen — un producer di terzi, la rotta
      di estensione, CORS, il limite di dimensione di `POST /send`, gli
      scope (studio §8).
- [ ] 2026-10-01: la chat con quacksat nell'app — `chat.sock`, il lock di
      turno condiviso con la voce, `chat.subscribe`, `text.utterance`
      (studio §3, §7 fase 2).
- [ ] 2026-10-01: la voce dall'app — il riconoscitore della piattaforma o
      lo STT di quacksat con un upload Opus (studio §3, §8 domanda 4).
- [ ] 2026-10-01: l'app Tauri 2, prima desktop poi iOS/Android, con le
      notifiche (studio §6, §7 fase 6).
- [ ] 2026-10-01: le stanze come aree — un poligono e un punto d'arrivo,
      `where_am_i` per contenimento (studio §7 fase 3).
- [ ] 2026-10-01: zone vietate e muri virtuali — uno strato di costo nel
      pianificatore e nell'esploratore, salvato per mappa (studio §7 fase 4).
- [ ] 2026-10-01: la gestione delle mappe — rinomina, cancella, cambia,
      esporta (`map_rename`, `map_delete`; studio §7 fase 5). La pagina di
      quack-control non offre la libreria delle mappe, di proposito (la sua
      vista avanzata raggiunge ogni strumento del catalogo, `map_load`
      compreso, dietro una conferma).
- [ ] 2026-10-01: `rename_place`, e letture che un `map_step` in corso
      non blocca (studio §7 fase 1, colonna quack-navd).

## Rischi e domande aperte
- **Il maploc dal vivo scivola dove il suo stesso replay non scivola
  (2026-09-05).** Sul gemello, con una mappa da 94 sottomappe ereditata da
  un giro umano, la posa `robot.map` dal vivo è saltata fino a 4,6 m e
  `tracking` è caduto, mentre `maploc/examples/evaluate`, rigiocando la
  stessa registrazione `.mdlg`, ha tracciato l'intera sessione entro 4 cm
  di mediana e 0,29 m di massimo proprio in quella finestra, senza mai
  perdersi. Il carico CPU è escluso (build release, microfono cadenzato,
  Mac scarico). Quindi la pipeline dal vivo di robotd — tempi dei
  fotogrammi, il gate di immobilità, la spazzata di ricerca, o fotogrammi
  persi — differisce dal banco. La registrazione
  `microduck-pr202/recordings/1788604159.mdlg` (79 min) e il log del replay
  (`private/drives/replay-1788604159.txt`) sono la prova da portare
  upstream. Finché non si capisce, esplorare su una grande mappa ereditata
  è inaffidabile sul gemello; le corse da zero (mappe piccole) sono rimaste
  entro 0,5 m. Terzo caso, la stessa sera: corsa 49 da zero, 5000 celle,
  Mac scarico — posa dal vivo sbagliata di 0,6–0,8 m dal minuto 10,
  tracciamento perso al minuto 15, poi rilocalizzata 3–5 m fuori posto e
  rimasta lì "tracciata"; il replay di quella registrazione
  (`1788627740.mdlg`) ha tracciato per tutta la sessione, 0,49 m nel
  peggiore dei casi. Quindi né il carico né la dimensione della mappa: il
  maploc dal vivo di robotd differisce dal suo banco. La nostra difesa è
  un controllo di accordo mappa-sensore alle soste (una posa falsa fa
  vedere al sensore muri dove la mappa mostra pavimento) — vedi
  l'esploratore.
- La PR 127 è senza review e in conflitto con main: la forma dell'IPC
  può ancora cambiare. Costruire contro una versione API fissata,
  aspettarsi un bump.
- ~~La rilocalizzazione al boot non è ancora cablata in robotd~~
  (superato: l'homecoming, `quack-nav/src/homecoming/`, rilocalizza sul
  mapper di quack-navd). Le etichette dei luoghi sopravvivono ancora solo
  quanto la mappa salvata; il registro tollera un reset con la sua
  generazione (`places.rs`).
- Alcune chiusure di loop misurano male l'angolo, e la covarianza di maploc
  non segnala la deriva che ne segue (σ 0.08 m a 0.35 m di errore, x13): i
  buchi fantasma si registrano dove li mette la posa. Dal 2026-10-01 una
  chiusura gira l'angolo di 4° al massimo; perché alcune misurino male
  resta ignoto (§2d).
- I risvegli dell'apartment a est del vano scala erano lenti (le finestre
  rifiutavano per minuti un seme giusto); rimisurati il 2026-10-18: 12/12
  giusti, mediana 108 s (§2d).
- La mappatura stop-and-scan è lavoro deliberato: qualcuno deve portare
  l'anatra in giro con delle pause. Progettare il giro guidato, non darlo
  per scontato.
- Passo delle celle, estensione della mappa e costo CPU sull'RK3566 vanno
  misurati sull'hardware (dicembre); maploc è "la cosa più affamata di
  CPU che il robot possa fare", e la wake word di quacksat condivide gli
  stessi quattro core.
- Più anatre: una mappa per robot per ora; una mappa condivisa è un
  problema di upstream, se mai arriverà.
- Nessun file di licenza su `microduck_maploc_rs`; il codice dentro il
  repo Pollen è Apache-2.0. ~~Lo consumiamo via IPC, non lo incorporiamo.~~
  Dall'ADR 0007 `maploc` è incluso come crate del workspace (il
  `maploc-quacknav` del fork, con il `NOTICE` che riconosce la PR 127 di
  Pollen).
- **Cose basse sul pavimento e un tronco che inciampa** (issue #1, il port
  di Yuda Aminadav su DuckSpace, 2026-11-10; risposto il 2026-11-23 dal
  codice, niente ancora riprodotto). Da fare, in ordine: (1) una casa del
  gemello con una ciabatta da 22 mm e un cavo, per riprodurre sul codice
  Rust il falso dirupo a un inciampo e il blocco dei piedi; (2) la guardia
  del dirupo declassa invece di ignorare: un fotogramma preso mentre
  l'assetto cambia in fretta non registra nulla e non scarta nulla, il
  punto si rimisura a tronco fermo, e un dislivello si registra solo dopo
  un tempo di assestamento (oggi lo stato del corpo arriva a 20 Hz, non
  sincrono con il fotogramma di profondità: 3–4° di beccheggio non
  riportato leggono 1,5× la distanza attesa sui raggi più radenti);
  (3) le cose basse e morbide come terza categoria accanto a muro e
  dislivello: sotto circa 3–3,5 cm tutto è pavimento per la riproiezione
  (85 % dell'altezza del sensore), tra 3,5 e 5 cm la guardia vede e la
  mappa non conserva, e sotto resta solo lo stallo — provare i piccoli
  rialzi (15–30 mm) nelle righe basse da ferma; (4) riferire sulla issue.
  Promesso lì.
- **N6 — i limiti del padrone** ([roadmap](roadmap.it.md), richiesto di
  nuovo il 2026-11-23; nessuno dei tre è ancora nel codice):
  - [ ] zone vietate: disegnate sulla mappa, uno strato di costo che il
        pianificatore e l'esploratore rispettano entrambi, salvato con la
        mappa (la voce del 2026-10-01 del §5, studio §7 fase 4);
  - [ ] un'esplorazione limitata a un rettangolo: "esplora 2×3" dà i lati
        in metri, frontiere e viaggi restano dentro, intorno a dove la
        papera è partita (dell'utente, 2026-10-27);
  - [ ] uno spot di ricarica come luogo nominato, a cui la papera si può
        mandare come a ogni altro e a cui, più avanti, torna da sola prima
        di doverlo fare.
  Fatto quando sul gemello la papera non entra mai in una zona vietata nei
  giri soliti e chiude le sessioni allo spot di ricarica.
- **Un avvio a freddo dove la mappa non ha niente** (2026-11-24, in coda
  dopo le prove sul gemello del controllo sulla sosta precedente, del
  verdetto "fuori mappa" e dell'inizio della ricerca). "Questo non è sulla
  mia mappa" lo dice il filtro a griglia, e il filtro gira solo con una
  direzione portata dal giroscopio: dopo un trasporto o una caduta dentro
  una sessione. Una papera spenta, spostata in una stanza che la mappa non
  ha mai visto e riaccesa non ha direzione, quindi girano solo le ricerche
  di prima, che camminano e guardano per tutto il tempo (240 s, altri 720
  su una mappa congelata).
  - [x] Il filtro senza direzione: tutte le direzioni a 4° finché la
        credenza non ne sceglie una, poi ±14° (`MAPLOC_GRID_FILTER_COLD=1`,
        spento). Mac 60–250 ms a sosta; gemello 24/24 giuste contro 20/24,
        mediana 69 s contro 137 s; registrazioni reali 20 giuste contro 5
        (2026-11-26).
  - [ ] Il suo costo sulla CPU della papera, poi acceso di default. Sul
        Mac con le celle da 5 cm: 3,7–6,2 ms a sosta, al peggio 33–76 ms,
        76–128 MB (2026-11-28); un ripasso pronto di 6 trasporti reali
        aspetta la papera (dicembre o gennaio).
  - [x] Il conto "fuori mappa" su quello, misurato sulle registrazioni
        reali con la mappa cancellata e la direzione buttata via: debole, 6
        su 36 dopo circa 230 s, 2 pose false.
  - [ ] Una regola fuori mappa migliore per il filtro a freddo (sul giro
        intero c'è sempre una direzione che combacia entro 5 cm).
  - [ ] Il verdetto fuori mappa delle ricerche di default in una casa
        storta: 2 su 10 in casa_storta, 6 pose false a 2,1–6,3 m (GF12,
        2026-11-27).
  - [ ] Perché i percorsi sul gemello sono caduti 5 volte invece di 3 con
        soffitto del ToF, pendenza del pavimento e finestra di direzione
        accesi (casa_ingombra, tutte recuperate; 2026-11-27).
  - [ ] Poi cosa segue il verdetto: una mappa della stanza nuova (la mappa
        ombra tenuta come propria), e una mappa per stanza nella libreria.
