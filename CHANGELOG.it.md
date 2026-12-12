# Changelog

Le modifiche rilevanti di quack-nav. Il formato segue
[Keep a Changelog](https://keepachangelog.com/it-IT/1.1.0/); le versioni
seguono il [Semantic Versioning](https://semver.org/lang/it/) (prima della
1.0 una versione minore può rompere qualcosa). Copia inglese:
[CHANGELOG.md](CHANGELOG.md).

Ogni numero qui sotto è stato misurato sul gemello MuJoCo o su quello di
carta, mai su una papera fisica; i dettagli sono in
[docs/results.it.md](docs/results.it.md) e
[docs/todo-map.it.md](docs/todo-map.it.md).

## [Unreleased]

### Misurato

- **La risposta del cammino confrontata con la mappa salvata, misurato**
  (2026-12-11, ramo `shadow-contra` c31966a, gemello MuJoCo): sei mappe
  salvate di casa_comune disegnate in parte (un quarto della casa ciascuna).
  Offline, ogni risveglio registrato rigiocato: conferme sbagliate 11 → 4,
  giuste 637 → 637 sulle cinque mappe sane; su quella disegnata con 0,55 m
  di deriva, giuste 73 → 60, sbagliate 5 → 5. Contro `main` (4734bea), 12
  risvegli da tutta la casa su quelle mappe: giusti 2 → 4, risposte
  sbagliate del cammino 3 → 1 (8,8, 2,8 e 0,44 m contro 0,40 m, la storta
  della mappa stessa), 0 cadute in entrambi. Il banco solito: ritrovarsi 20 →
  21 su 24 giusti, 0 sbagliati in entrambi; risvegli 12/12 in entrambi;
  percorsi 48/48 in entrambi, cadute 2 → 1. Dettagli in
  [docs/results.it.md](docs/results.it.md).
- **Una mappa disegnata in parte, misurato** (2026-12-09, ramo
  `comune-standdown` 36a401e, gemello MuJoCo): una nuova esplorazione di
  casa_comune (4 × 30 min, 50 % della casa, il corridoio al 98 %) si è
  ritrovata 16 volte su 16 da casa con `main` così com'è: le rinunce erano
  della mappa al 35 %. Su quella mappa, offline, 116 risvegli registrati:
  giusti 73 → 97, sbagliati 0 → 0, mediana 103 → 90 s; i 50 di casa_ingombra
  32 → 34, nessuno sbagliato; i trasporti reali di Pollen invariati. Contro
  `main` (8b00415): risvegli in casa_comune sulla mappa al 35 % 8 su 8 contro
  5 su 8; ritrovarsi 19 contro 17 su 24 giusti, 0 sbagliati contro 1;
  risvegli in casa_ingombra 4/4 in entrambi; percorsi 48/48 in entrambi, 4
  cadute contro 2, tutte rialzate, nessuna con la ricerca del cammino
  attiva. Dettagli in [docs/results.it.md](docs/results.it.md).
- **Anche la testa cede il passo, misurato** (2026-12-08/09, branch
  `head-watch` ffcdc49, gemello MuJoCo): un viaggio in casa_arredata con un
  altro client che guida la testa per 25 s, tre giri: il job si è trattenuto
  sotto `head` prima di un passo in 2 su 3 (24,7 e 21,1 s) ed è ripartito
  con lo sguardo fatto appena la testa è stata lasciata; nel terzo nessun
  passo ha voluto uno sguardo mentre era guidata. Tutti e 6 i viaggi
  arrivati, con o senza la guida; 0 trattenute senza nessuno alla testa, lo
  sguardo spontaneo di robotd mai preso per un altro client. Contro `main`
  (085cc21) senza nessuno alla testa: ritrovarsi 21 contro 18 giuste su 24,
  0 sbagliate in entrambi; viaggi 48/48 in entrambi, 1 caduta contro 2;
  risvegli 7 contro 9 su 10, 0 sbagliati, ogni rinuncia di casa_comune;
  nessuna trattenuta, cessione o avviso sulla testa in nessun log. Dettagli
  in [docs/results.it.md](docs/results.it.md).
- **Anche la ricerca di sé cede il passo, misurato** (2026-12-08, branch
  `suspend-search` 24a2708, gemello MuJoCo): la ricerca del ritorno a casa
  in casa_comune interrotta da un pad, dal sit o dal calcio di robotd, da
  `nav.suspend`, da `nav.act` o da una mossa a mano dentro una trattenuta:
  11 risvegli su 14 ritrovati contro 9 dello stesso codice senza il branch,
  0 sbagliati e 0 cadute in entrambi, ogni trattenuta dall'holder atteso, 0
  cessioni false; una mossa a mano non ferma più la ricerca (2 ritrovati
  contro 2 mai) e un sit con `nav.act` si rialza e continua a cercare (2
  rinunce su `main`). Contro `main` senza interruzioni: ritrovarsi 20
  contro 18 giuste su 24, 0 sbagliate in entrambi; viaggi 48/48 in
  entrambi, 4 cadute contro 1 (tutte rialzate; l'A/B precedente le aveva al
  contrario); risvegli 7 contro 8 su 10, 0 sbagliati, ogni rinuncia la
  ricerca intera di casa_comune senza niente trattenuto. Dettagli in
  [docs/results.it.md](docs/results.it.md).
- **La navigazione cede il passo, misurato** (dal 2026-12-05 al
  2026-12-07, branch `suspend` 2c2f4e3, gemello MuJoCo): interrotti da un
  pad senza nome, dal sit o dal calcio di robotd, o da `nav.act`, 6 viaggi
  su 6 sono arrivati e ogni esplorazione ha corso il suo tempo, 0 cessioni
  false, posa da 1 a 20 cm dopo il rilascio. Contro `main` senza
  interruzioni: ritrovarsi 20 contro 19 giuste su 24, 0 sbagliate in
  entrambi; viaggi 48/48 e 0 cadute contro 47/48 e 2; risvegli 9 su 10
  contro 10 su 10, quello sbagliato (10,2 m, casa_comune) una falsa
  rilocalizzazione che `main` aveva già sullo stesso risveglio. Dettagli in
  [docs/results.it.md](docs/results.it.md).
- **Le registrazioni reali di Pollen, rimisurate a sessioni intere**
  (2026-12-04, `main` af20009, salone_jj s2 e s3, valutate dal `mtruth` di
  Pollen): trasporti reali ritrovati 1 su 10 contro i 5 del maploc di
  Pollen, nessuno sbagliato; soste a 3,6 / 8,3 cm di mediana contro 2,8 /
  5,5; muri della mappa entro 5 cm 0,61 / 0,48 contro 0,80 / 0,71. Ancora
  indietro; i 72 sequestri (57 contro 50) segnano la papera come impegnata
  e misurano solo la ricerca. Due cause trovate: nessuna ricerca dopo un
  trasporto creduto senza un lavoro di quack-navd (le sessioni di Pollen
  sono guidate col pad), e un sollevamento tenuto meno di 2 s resta un
  dubbio, con le sue finestre scritte 1,1 m più in là. Cambiate entrambe
  offline: 4 su 10; ora entrambe di default (Cambiato, sotto). Limiti noti
  in [docs/results.it.md](docs/results.it.md).

### Aggiunto

- **La navigazione cede il passo (API v6).** La navigazione è lo strato
  più basso della papera: un pad, un'app, una skill o un daemon più in
  alto prende il corpo sopra un viaggio o un'esplorazione in corso, e il
  lavoro riprende dopo da dove la papera si trova, con la posizione
  mantenuta per tutto il tempo. `nav.suspend {holder, why?}` /
  `nav.resume {holder}` per un daemon che decide (una persona incontrata,
  un gioco); `nav.act` qui durante un lavoro lo sospende per la skill; e
  quack-navd cede da solo a un altro client che vede nello stream di
  stato di robotd — un twist che non è suo (`legs`, compreso un pad
  anonimo), una skill che non ha chiesto (`skill`) — e riprende dopo 3 s
  di quiete (`QK_YIELD`, `QK_YIELD_QUIET_S`). Alla ripresa il percorso si
  ripianifica, il budget di tempo si allunga del tempo trattenuto, e un
  corpo rimasto seduto si rialza. Una seduta chiesta tramite quack-navd
  mantiene la posizione. Un lavoro sospeso non viene mai abbandonato da
  solo; uno stop lo termina. La ricerca di sé della papera (il ritorno a
  casa all'accensione, la rilocalizzazione prima di un lavoro) si
  trattiene allo stesso modo e poi continua a cercare; una mossa a mano
  durante la sospensione non ferma niente. A un altro client che guida la
  testa la testa non si contende: uno sguardo al pavimento prima di un
  passo trattiene il lavoro sotto `head` finché lo sguardo riesce, e i
  passi sul pavimento che la mappa conosce vanno avanti. Lo stato del
  lavoro `suspended`,
  `suspend`/`resume` in `quack-nav-client`. Vedi
  [docs/protocol.it.md](docs/protocol.it.md).

- **Un confronto sul gemello col mapper e l'esploratore di Pollen.**
  `scripts/twin/pollen/run1.sh` fa girare una casa da zero sul demone
  0.21.1 con i due mapper uno accanto all'altro sullo stesso movimento (il
  nostro maploc e il mapd di Pollen) e un solo guidatore, il nostro
  esploratore o l'autod di Pollen, e valuta le due mappe e le due
  traiettorie allo stesso modo, ciascuna allineata al mondo dalla propria
  traiettoria. Quattro case nuove sul gemello: le due stanze di prova di
  Pollen (`pollen_vslam`, `pollen_salotto`) e due su cui nessuno dei due
  ha tarato (`casa_nuova_l`, `casa_nuova_open`); una scatola ora può
  essere un cilindro o sollevata, come il piano di un tavolo.

- **Le registrazioni reali di Pollen, ripassate nel nostro mapper.**
  `maploc/examples/truth_export` (feature `kinematics`) trasforma una
  sessione registrata nelle pose che legge lo strumento di Pollen per la
  verità a terra, e `quack-nav/examples/pollen_session` converte le loro
  sessioni; le manopole solo per il ripasso (`MAPLOC_DEBUG_TRUTH`,
  `MAPLOC_DUMP_SCANS`, …) sono nella [pagina delle manopole](docs/knobs.it.md).
  Alcune idee di ricerca provate lì restano nel codice, spente di default
  (`MAPLOC_ISLAND_WINDOWS`, `MAPLOC_SHADOW_ANY`, `MAPLOC_DOUBT_AS_SIT`, …):
  nessuna ha ritrovato più trasporti.
- **Un banco offline per il ritrovarsi**, sulle registrazioni reali di
  Pollen: `MAPLOC_LAB` salva la mappa come la trova un sequestro e ogni
  fotogramma successivo, e `scripts/reloc-lab` contiene i prototipi
  provati lì (il filtro, due soste d'accordo, ipotesi tardive, firme dei
  posti, strati in altezza) e camminate simulate sulle mappe dei casi.
- **findme_bench** conserva il tratto di log di navd di ogni prova
  (`trials/navd-<tipo>-<k>.log`).
- **findme_bench**: `FINDME_K` ripete prove scelte; una papera che robotd
  dice ancora caduta alla fine di una prova è `down`, non `never`.

### Modificato

- **La risposta del cammino conta solo se non contraddice la mappa
  salvata** (maploc, predefinito; 2026-12-11). Su una mappa disegnata in
  parte la mappa del cammino poteva combaciare con una stanza somigliante a
  8 m, o con il corridoio spostato di 3 m, con un buon punteggio: il
  combaciare si giudica solo dove entrambe le mappe hanno un'opinione. Ora
  ogni risposta è controllata anche nei due sensi, i muri del cammino sul
  pavimento della mappa salvata e i muri salvati sul pavimento del cammino,
  ciascuno ad almeno 0,15 m da ogni muro dell'altra: una posizione giusta ne
  contraddice circa l'1 %, una sbagliata circa il 38 %. La regola stretta
  accetta al più 0,35 (`MAPLOC_SHADOW_MAX_CONTRA`, `0` la spegne), quella
  larga 0,2. `maploc/examples/wake_probe` stampa i posti migliori di ogni
  domanda, quello vero e le loro contraddizioni.

- **Una papera svegliata si ritrova su una mappa disegnata solo in parte**
  (maploc, predefiniti; 2026-12-09). Sulla mappa salvata di casa_comune dopo
  una sessione (35 % della casa) un risveglio da casa trovava il posto giusto
  entro un minuto e poi lo perdeva: meno di metà dei muri visti stavano sulla
  mappa, le risposte successive della ricerca indicavano l'immagine
  speculare del corridoio, e la posizione giusta, con la papera ormai in una
  stanza che la mappa non ha, non poteva essere giudicata da nessuna
  finestra. Ora il cammino ricorda i posti in cui ha combaciato e li
  ricalcola a ogni domanda, accanto a quelli della ricerca
  (`MAPLOC_SHADOW_RIVALS`); 60 celle di muro giudicate bastano quanto la metà
  (`MAPLOC_SHADOW_MIN_JUDGED`, prima spento); quattro risposte larghe non
  danno più una posizione finché un posto ricordato altrove resta in gara; e
  la posizione del cammino è creduta salvo che i raggi della finestra
  attraversino lì i muri della mappa (`MAPLOC_SHADOW_TRUST`, prima spento).
  Con `0` ognuna si spegne.

- **Una papera trasportata si cerca senza che un lavoro lo chieda, e una
  presa in mano è creduta dopo 1 s** (maploc, default; 2026-12-04). Una
  posa non fidata veniva cercata solo mentre camminava un lavoro di
  quack-navd: guidata col pad o da un'app, o lasciata ferma, la papera non
  guardava mai. Ora la ricerca parte subito, le gambe ferme e la testa che
  scorre (`MAPLOC_UNTRUSTED_WALK_SEARCH`: `2` il default, `1` appena il
  corpo cammina, `0` come prima). Una presa in mano, in piedi o a terra, è
  creduta dopo 1 s, come fa il mapper di Pollen
  (`MAPLOC_PICKED_UP_HELD_S`, era 2). Sessioni reali di Pollen s2 + s3:
  trasporti ritrovati da 1 a 4 su 10, nessuno sbagliato. A/B sul gemello:
  dopo un trasporto o una caduta 20 su 24 contro 19, viaggi 48/48 in
  entrambi, risvegli 17 su 19 in entrambi, nessuna posa sbagliata.

- **Una papera svegliata tiene il posto che la camminata ha trovato**
  (twin, dal 2026-11-30 al 2026-12-03). Mentre cerca, un posto proposto
  dalla ricerca delle finestre a più di 1 m (più 0,1 m per metro camminato)
  da dove l'adattamento della camminata ha messo la papera viene rifiutato
  (`MAPLOC_SHADOW_FENCE_M`, 1.0; 0 lo spegne): nei log del twin 50 delle 59
  rilocalizzazioni sbagliate stavano così lontane, contro 1 su 2652 giuste.
  E una finestra che la mappa non sa giudicare non azzera più la serie di
  finestre che confermano il posto (`MAPLOC_SEED_UNJUDGED_NEUTRAL`, acceso;
  `0` lo spegne): in casa_comune si alternavano confermata e non
  giudicabile su un posto giusto per 900 s e la papera si arrendeva. La
  prova dei raggi viene prima, così un posto fuori mappa conta ancora per
  dirlo. A/B sul twin, risvegli su mappe salvate: trovati 25 → 31 → 34 su
  36, 0 sbagliati; il banco completo (ritrovarsi, risvegli, viaggi) non
  mostra perdite. Trasporti reali invariati.

- **Risposte oneste a chi comanda la papera** (trovate sul twin in
  `casa_comune`, 2026-11-28). Una chiamata con un argomento che lo
  strumento non prende viene rifiutata (`INVALID_PARAMS`, con la chiave e
  quello che lo strumento prende) invece di essere ignorata: `robot.move`
  con `walk_s` — la chiave di `robot.map_step` — camminava 0 s e
  rispondeva fatto. `robot.where_am_i` dice `known: false` finché non è
  deciso su quale mappa è la papera e la posa non è confermata lì: nei
  primi secondi dopo l'accensione dava una posa vicino a (0, 0) sulla
  mappa vuota che il ritorno a casa non aveva ancora giudicato.
  `robot.map_explore` mentre un lavoro è in corso dice `started: false` e
  perché, e una mappa nuova chiesta in quel momento viene rifiutata con il
  modo di fermare prima il lavoro: rispondeva solo `running: true`, letto
  come partito. `robot.map_load` dice `position_known: false` e cosa
  trova la posizione (stare ferma, o il prossimo `go_to` o la prossima
  esplorazione, che prima camminano e guardano): caricare non muove
  niente, e la vecchia risposta si leggeva come una papera che sapeva già
  dove si trova. Un `go_to` chiesto subito dopo un caricamento trova
  prima la posizione: la mappa in mano era ancora quella vecchia, e il
  viaggio camminava 300 s sulla sua posa mentre la mappa cercava. Una
  papera che sa dove si trova quando si carica una mappa tiene quel posto
  come prima ipotesi: dove la mappa attiva cade su quella caricata vi
  porta la sua posa, e due finestre la confermano (sul twin: 6 s invece
  di 100–237 s dalla posa salvata nel file); una papera spostata nel
  frattempo se la vede bocciare dalle finestre e cerca come prima
  (`MAPLOC_LOAD_SEED=0` la spegne).

- **Svegliata dove la sua mappa non ha niente, la papera lo dice e si
  ferma** (trovato sul twin `casa_comune`, 2026-12-02: uno studio che la
  mappa non ha mai visto, dietro una porta troppo stretta per passarci).
  La ricerca giudicava un posto da dove FINISCONO i raggi: in un punto
  ingombro della mappa ogni punto d'arrivo è vicino a qualche muro, e le
  scansioni dello studio venivano confermate a 7–14 m, in cucina, in una
  camera, vicino ai divani. Ora un posto è rifiutato quando il 60 % o più
  dei raggi che la mappa può giudicare attraverserebbe uno dei suoi muri
  sicuri lungo la strada (`MAPLOC_RAY_REFUSE`, 0 lo spegne), e tre posti
  rifiutati in una ricerca, il primo 150 s prima, nessuno accettato,
  dicono che la papera è fuori dalla sua mappa (`MAPLOC_RAY_OFF_MAP`,
  `MAPLOC_RAY_OFF_MAP_S`): la ricerca dell'avvio si ferma dicendo che non
  è su questa mappa, e gli strumenti chiedono di riportarla. Sul twin, 12
  risvegli: nello studio 3 su 3 lo dicono (dopo 244–448 s; prima, 2 pose
  sbagliate e una ricerca di 16 minuti), in 9 stanze mappate 9 su 9 si
  ritrovano giuste, nessun posto rifiutato. I trasporti reali di Pollen
  (72): invariati. Il giudizio della ricerca sui punti d'arrivo resta com'era;
  una frazione più severa rifiutava posizioni giuste reali, la cui mappa
  ha muri doppi (il 42–55 % dei loro raggi ne "attraversa" uno).

- **Quel che il ToF vede sopra 0,40 m non entra più nella mappa, e una
  papera trasportata cerca vicino alla direzione del giroscopio.** Tre
  manopole accese di default: `MAPLOC_TOF_CEILING` 0,40 m,
  `MAPLOC_TOF_FLOOR_SLOPE` 0,03, `MAPLOC_CARRY_YAW_DEG` 8° (0 spegne
  ciascuna). Sulle registrazioni reali di Pollen (72 sequestri) la papera
  si ritrova 57 volte invece di 34 (il maploc di Pollen: 50), con 3
  sbagliate oltre 20 cm (Pollen: 3).
  Sul gemello: percorsi 48/48 come prima (5 cadute invece di 3, tutte
  recuperate), si ritrova 27/36 come prima, esplora casa_ingombra al 72%
  in 30 min invece del 51–55%.

- **Persa sulla sua mappa, la papera si ritrova con un filtro su tutta la
  mappa.** Le ricerche di prima chiedevano a una vista alla volta dove
  combacia e ne filtravano la risposta; attraverso il cuneo del sensore
  una vista combacia in più posti, e dopo un trasporto la papera camminava
  2–3 minuti prima che una risposta passasse, o ne credeva una sbagliata.
  Ora una credenza su ogni cella libera della mappa e su alcune direzioni
  attorno a quella del giroscopio è portata dall'odometria e pesata da
  ogni vista da ferma e, più debolmente, da ogni secondo di cammino
  (`maploc/src/gridfilter.rs`); la papera è ritrovata quando il 90 % della
  credenza sta entro 15 cm dal suo picco e la vista delle ultime soste
  combacia lì entro 4 cm. Dopo un trasporto o una caduta decide solo il
  filtro; dopo una seduta sul posto e a una sessione ripresa le ricerche
  di prima restano al suo fianco, e lo raggiungono di nuovo dopo 20 soste
  senza verdetto (`MAPLOC_GRID_FILTER=0`, come prima;
  `MAPLOC_GRID_FILTER_ONLY` e le altre manopole nella
  [pagina delle manopole](docs/knobs.it.md)).
  A/B sul gemello contro le ricerche di prima, casa_arredata e
  casa_ingombra, 48 trasporti, 48 cadute e 48 trasporti da caduta per
  lato: giuste 104 → 115 su 144, sbagliate 4 (0,36–0,99 m) → 0, non
  accorta 3 → 0; dopo un trasporto 44 → 48 su 48 e il tempo mediano 164 →
  86 s (il peggiore 468 → 130 s). Registrazioni reali di Pollen, 72
  sequestri tagliati da due sessioni, ripassati con le manopole di mappa
  che servono alla stanza vera (non di default): giuste 2 → 53, dove il
  maploc 0.21.1 di Pollen ne trova 50 ([risultati](docs/results.it.md)). Benchmark e
  scudi a 600 semi identici.
  L'A/B rifatto sui default puri: giuste 108 → 112 su 144, sbagliate
  5 (0,55–4,91 m) → 0, non accorta 1 → 0; dopo un trasporto 45 → 47 su 48
  e il tempo mediano 162 → 81 s.
- **Il posto che il filtro indica deve spiegare anche la sosta
  precedente.** Con la mappa cancellata attorno alla papera (una stanza
  che la mappa non ha mai visto, ricavata dalle registrazioni reali) il
  filtro indicava un posto a 1,2–1,7 m in 10 casi su 72, sulla vista di
  una sola sosta che per caso combaciava. Ora anche la vista unita della
  sosta precedente, riportata indietro con l'odometria, deve combaciare lì
  entro 5 cm (`MAPLOC_GRID_FILTER_BACK`, 1 di default, 0 come prima, 2 per
  due soste): ne restano 2 su 72 nella copia di laboratorio in Python del
  filtro, nessuno con due soste. Sulla mappa intera, col mapper vero, i 72
  sequestri danno gli stessi conteggi e 3 sono trovati 74 s più tardi; con
  la mappa cancellata, col mapper vero, le pose false passano da 4 a 1 su
  36 trasporti. A/B sul gemello di questo controllo e del prossimo
  insieme contro entrambi spenti, 2 case, 4 giri: dopo una caduta giuste
  34 → 38 su 48, trasportata dopo una caduta 27 → 35, dopo un trasporto
  48 = 48 (83 → 84 s); sbagliate o non accorte 3 = 3, nessuna dal filtro.
- **"Questo non è sulla mia mappa."** Posata dove la mappa non ha niente,
  la papera camminava e guardava per tutto il suo tempo (almeno 240 s) e
  il lavoro falliva con "could not find where it is". Ora sei soste di
  fila la cui vista non combacia da nessuna parte della mappa chiudono la
  ricerca: `off_map` in `robot.map_status`, e il lavoro fallisce dicendo
  che il posto non è sulla mappa (`MAPLOC_GRID_FILTER_OFF`, 0 come prima).
  Sulle registrazioni reali con la mappa cancellata attorno alla papera
  viene detto in 12–17 trasporti su 36, 75–85 s dopo il trasporto, e mai
  sulla mappa intera (0 su 72). Sul gemello, con la mappa del filtro
  cancellata entro 1 m dai punti di trasporto, è stato detto solo in 2 su
  10 e il filtro ha indicato un posto a 0,9–4,7 m in 7: la mappa
  cancellata teneva i muri lontani che la papera vede e perdeva il
  pavimento sotto di lei, una mappa che nessuna stanza dà. Cancellata in
  modo coerente (2 m attorno al punto di ogni prova, muri e pavimento) non
  è stato detto in nessuna delle 10, e il filtro ha indicato un posto a
  4,1–6,2 m in 5 (9 su 10 col controllo spento): sul gemello una vista
  combacia da qualche parte entro 3–5 cm ovunque stia la papera. Niente
  avvia ancora una mappa della stanza nuova.
- **Da persa, il primo giro di sguardo della papera è più corto.** La
  ricerca girava sul posto finché un quarto mostrava 1,5 m di pavimento
  libero; ora si ferma a 0,8 m (`QK_SEARCH_SCAN_ENOUGH_M`, 1,5 come
  prima). A/B sul gemello, 2 case, 48 trasporti e 48 cadute per braccio:
  dopo un trasporto 48/48 in 68 s mediani contro 83 s, dopo una caduta
  giuste 32 → 41 su 48, sbagliate 1 → 0. Camminare prima di girarsi
  quando c'è spazio (`QK_SEARCH_WALK_FIRST=1`, spento) trovava i
  trasporti in 60 s ma dava 5 sbagliate (2,7–4,0 m).
- **"Nessuno di questi", provato e spento di default**
  (`MAPLOC_GRID_FILTER_NONE=1`): un'ipotesi accanto ai posti della mappa
  che la papera stia dove la mappa non ha niente. Sulle registrazioni
  reali non costa niente sulla mappa intera e con la mappa cancellata dice
  "non è sulla mia mappa" prima (28–46 s) senza pose false; sul gemello,
  fuori mappa, pose false da 3 a 7 su 10, col posto simile che segue la
  camminata vista dopo vista.
- **Viste più larghe prima di un verdetto, provate e spente di default**
  (`MAPLOC_GRID_FILTER_MIN_SPAN`): col primo sguardo tutto attorno e 240°
  chiesti, sul gemello fuori mappa pose false da 8 a 6 su 10, dentro la
  dispersione delle corse, e 18 s più lenta dopo un trasporto; i posti
  simili combaciano con viste larghe 250–260°.
- **Un'accensione a freddo senza direzione, spenta di default**
  (`MAPLOC_GRID_FILTER_COLD=1`): il filtro tiene tutte le direzioni
  finché la credenza non ne sceglie una, poi si restringe a ±14°. Accesa
  con la mappa congelata in 24 punti del gemello: giuste 20 → 24,
  sbagliate 1 → 0, mediana 137 → 69 s; registrazioni reali con la
  direzione buttata via 5 → 20 giuste, sbagliate 3 → 3. Fuori mappa lo
  dice di rado (6 su 36). La manopola di laboratorio
  `MAPLOC_DEBUG_NO_HEADING=1` tratta un trasporto come un'accensione a
  freddo.
- **casa_storta**, una casa del gemello con muri inclinati, un angolo
  smussato, un bovindo, tavoli tondi, una colonna e mobili girati ad
  angoli diversi (`scripts/twin/houses/gen.py` impara scatole ruotate e
  muri inclinati).
- **findme_bench**: `FINDME_GIVE_UP=1` chiude una prova quando il lavoro
  fallisce; `FINDME_ERASE_M` cancella la mappa del filtro attorno al punto
  di ogni prova (`MAPLOC_DEBUG_ERASE`, solo replay e laboratorio).

- **Persa, la papera crede a un posto solo quando punti distanti sono
  d'accordo.** Dopo un trasporto o una caduta la ricerca credeva a un
  posto appena alcune scansioni erano d'accordo, anche dallo stesso punto,
  e in una stanza arredata un alias è d'accordo con se stesso. Ora ogni
  conferma deve venire da un punto ad almeno 25 cm (secondo l'odometria)
  da quello prima, una scansione che non può giudicare un posto lo lascia
  com'è, e la ricerca vicina crede a un posto solo se tre sguardi distanti
  ci stanno tutti e nessun rivale ci sta (`MAPLOC_TRIANGULATE=0`, come
  prima).
- **Una papera caduta portata via a mano è un trasporto.** Sollevare una
  papera a terra, per il rilevatore di robotd, sono brevi impulsi di presa
  a 1–3 s l'uno dall'altro, ciascuno preso per un tentativo di rialzarsi
  (quelli arrivano uno ogni 15–20 s); così la ricerca restava sul punto
  della caduta e lì confermava un alias: portata a 4 m da (1.4, 1.2) in
  casa_arredata, 4 volte su 5 si è fermata a 3,6–4,3 m dal vero. Ora tre
  impulsi, ciascuno entro 3 s dal precedente, sono una mano: la posa non è
  più creduta e si cerca su tutta la mappa (`MAPLOC_DOWN_PULSES=0`, come
  prima). Le stesse 5 prove dopo: 3 giuste, 2 rimasta a terra, nessuna
  sbagliata.
  A/B sul gemello delle due insieme contro i default, casa_arredata e
  casa_ingombra, 12 trasporti e 24 trasporti dopo una caduta per parte:
  giuste 21 → 24, sbagliate 2 → 0, e di tutte le rilocalizzazioni
  confrontate con il simulatore, 3 su 38 oltre 0,5 m → 0 su 40. Le due
  registrazioni reali di Pollen con la verità a terra: invariate.

- **Una seduta senza mano vista tiene la ricerca vicina, come una caduta.**
  Una seduta rendeva la posa sospetta e la ricerca globale subito; accanto
  ad `autod` di Pollen, che si siede spesso e poi riparte, ogni seduta
  rischiava un alias confermato dall'altra parte della stanza
  (pollen_vslam, quattro colonne simmetriche: 7,5 m di errore). Ora la
  ricerca resta entro 1 m e 0,6 rad dalla posa portata finché una presa in
  mano o sei finestre che la smentiscono dicono che è stata trasportata
  (`MAPLOC_SIT_NEAR=0`, come prima). pollen_vslam con `autod`, 2 prove per
  lato: errore della nostra posa 93 e 118 cm prima, 12 e 28 cm dopo; banco
  e scudi da 600 semi identici episodio per episodio; ritrovarsi 26/36
  contro 27/36 giusti, nessuno sbagliato; percorsi 47/48 entrambi.

- **Una papera accesa seduta su una mappa nuova mappa.** Una seduta o una
  caduta rendevano la posa sospetta anche con la mappa vuota, e un sospetto
  che nessuna finestra può giudicare non si toglieva mai: sulle
  registrazioni reali di Pollen, che partono sedute, non si inchiostrava
  nemmeno una finestra. Ora seduta o caduta armano il sospetto solo quando
  la mappa contiene qualcosa. Banco e scudi identici episodio per episodio
  (sul gemello la papera parte in piedi).

- **Il daemon di Pollen dalla 0.19 cammina di nuovo con il velstand del
  set v7.** Dalla daemon-v0.19.0 Pollen fissa il set di policy v9, poi il
  v10 (0.21.0): entrambi portano il velstand del set v7 byte per byte,
  mentre quack-navd prendeva ogni daemon dalla 0.16.2 per la camminata del
  set v8 — il doppio della velocità di rotazione, e una papera su 0.21 che
  quasi non girava. La linea 0.16 ora copre dalla 0.19.0 in poi, e con
  `daemon = "auto"` quack-navd chiede a robotd quale file gira nello slot
  della camminata (`robot.policies`) e riconosce quelli dei set v7 e v8 dai
  loro byte, perché l'aggiornamento di Pollen può cambiare set senza una
  release del daemon; un file sconosciuto rimanda alla versione. Misurato
  sul gemello fianco a fianco, daemon 0.21.1 + set v10 contro 0.16.1 + set
  v7: 0,087 contro 0,085 m/s a vx 0,3, le stesse velocità di rotazione.
  A/B sul gemello su 0.21.1 + set v10, 4 giri: `main` arrivato 0/24 e
  8/24, il ramo 24/24 e 24/24; banco e scudi a 600 semi uguali a `main`
  episodio per episodio.

- **Dopo un trasporto, una papera persa si cerca vicino a dove l'ha
  messa il suo cammino.** La mappa ombra (la mappa camminata dall'avvio)
  si confronta con quella salvata ogni 30 s, e quando i confronti
  concordano semina le finestre con una posa portata lì dall'odometria
  successiva; sul gemello quell'odometria deriva, e una finestra
  respingeva la semina più e più volte mentre l'aggancio dell'ombra era
  giusto — le code lunghe della ricerca dopo un trasporto. Una semina
  respinta ora si cerca, una volta, fra i bacini della finestra che l'ha
  respinta, entro 1 m e 0,6 rad; un solo bacino (due diversi, niente) è
  la nuova semina, e due finestre devono comunque confermarla, con il
  test della valle; il test di unicità della singola finestra non vale
  per lei, garantisce l'aggancio dell'ombra (`MAPLOC_SEED_NEAR_M`, 0 =
  come prima; `MAPLOC_SEED_NEAR_UNIQUE=1` chiede anche il test della
  finestra). In replica, 56 trasporti da 10 corse sul gemello: mai
  ritrovata 9 → 4, sbagliate 0 → 0. A/B sul gemello, BAM + gioco,
  trasporto/caduta/caduta e trasporto, 4 ciascuno, due case, base con il
  parametro a 0: giuste 14 → 18 su 24, sbagliate 2 → 1, mai 5 → 2; le
  quattro rilocalizzazioni passate dalla nuova semina tutte giuste
  (0,03–0,16 m), quelle sbagliate in entrambi i bracci dal solito
  percorso delle finestre. Bench e scudi a 600 semi uguali a `main`
  episodio per episodio; in esplorazione da zero, copertura come quella
  di `main` e nessuna posa sbagliata creduta. `MAPLOC_REPLAY_EVENTS` permette al bench di
  maploc di rigiocare ciò che l'host ha detto al mapper (prese in mano,
  lavori).

- **In esplorazione, una papera in una tasca pianifica l'uscita a mezzo
  corpo.** Dopo due tentativi falliti l'esploratore sceglie le frontiere a
  mezzo corpo (0,10 m), ma pianificava la strada per arrivarci con il
  margine solito (0,12): ogni frontiera tornava "no way on the map", veniva
  rifiutata, e la corsa finiva "stuck" dopo pochi minuti — tutte le 7 prime
  sessioni chiuse presto sul gemello dall'8 novembre 2026 (lo studio di
  casa_ingombra: un cesto accanto alla porta di 0,7 m lascia 0,4 m). In una
  tasca ora anche la strada è pianificata a mezzo corpo, i dislivelli con il
  loro margine (`QK_POCKET_SQUEEZE`, 0 = come prima). A/B di esplorazione
  contro `main`, BAM, casa_ingombra e casa_arredata, prime sessioni da 30
  minuti, tre giri: `main` chiuso presto 1 volta su 6 (allo stesso modo), il
  ramo 0 su 6 (una tasca lasciata con dodici passi stretti, 58 % a fine
  tempo); bench e scudi a 600 semi uguali a `main` episodio per episodio.
  Gli script degli A/B (`explore_ab.sh`, `final_ab.sh`) ora danno a ogni
  braccio ciascun gemello a turno, casa per casa (`SLOTS=fixed`,
  `SLOT_OFFSET`), e `final_ab.sh` tiene il visualizzatore uguale nei due
  bracci.

- **Dopo una caduta o un trasporto la papera si ritrova.** Sul gemello
  (BAM + gioco meccanico, il rilevatore di presa di robotd acceso, una
  mano che porta la papera) un bench nuovo,
  `scripts/twin/houses/findme_bench.py`, porta la papera, la spinge a
  terra, o la spinge e la porta mentre è a terra, poi la manda alla meta
  dopo. `main` dopo un trasporto teneva quasi sempre una posa sbagliata,
  e dopo una caduta seguita da un trasporto si ritrovava di rado. Sei modifiche: portata via, sei finestre che smentiscono la posa portata
  allargano la ricerca a tutta la mappa invece di riprendere quella posa
  (`MAPLOC_CARRIED_AFTER`); il `picked_up` di robotd vale come un
  trasporto, quindi la posa non è più fidata e il prossimo lavoro la
  ritrova prima (`MAPLOC_PICKED_UP`); dopo una caduta la ricerca vicina ha
  quattro volte quelle finestre, e un `go_to` su una papera persa ritrova
  prima la posa invece di essere rifiutato (`QK_GO_TO_LOST`); la ricerca
  che cammina e guarda non cambia più lato a ogni sguardo in una sacca
  tra i mobili (`QK_POCKET_ESCAPE`); e a terra dopo una caduta una presa
  in mano resta in dubbio finché non dura 2 s, perché il tentativo di
  rialzarsi della policy ne sembra una per circa un secondo
  (`MAPLOC_PICKED_UP_DOWN`); anche in piedi una presa in mano è creduta
  solo se dura 2 s (`MAPLOC_PICKED_UP_HELD_S`, 0 = subito): il rilevatore
  di robotd scatta per circa un secondo mentre la papera cammina, e in
  esplorazione la papera ci si perdeva; tenuta in mano non vale più come
  seduta. Ogni manopola a 0 rimette la regola vecchia.
  A/B appaiato contro lo stesso albero con le manopole spente, due case,
  sei prove per tipo, 450 s ciascuna: cadute 4/12 → 10/12 ritrovate, pose
  sbagliate 3 → 0 (su tre A/B 21/36 → 30/36, sbagliate 3 → 0); portata
  mentre è a terra 0/12 → 4/12, sbagliate 1 → 1, non accorte 3 → 0 (su tre
  A/B 1/36 → 12/36, sbagliate 7 → 4); portata in piedi (un A/B) 1/12 →
  4/12, sbagliate 7 → 0, non accorte 4 → 0. Bench e scudi a 600 semi
  uguali a `main` episodio per episodio (non fanno girare il Mapper di
  maploc). Resta: la ricerca su tutta la
  mappa dopo un trasporto è lenta (8 trasporti su 12 non ritrovati in
  450 s); a terra, un tentativo di rialzarsi che dura più di 2 s viene
  preso per una mano (2 cadute su 12); un `go_to` chiesto mentre la papera
  è ancora a terra viene rifiutato, e il bench non lo richiede. Con tutte
  e sei (A/B 7, tre tipi): portata 6/12 → 10/12 ritrovate (sbagliate 1 → 0,
  non accorte 5 → 0), cadute 7/12 → 9/12 (sbagliate 1 → 1), portata mentre
  è a terra 2/12 → 8/12 (sbagliate 2 → 0). In esplorazione (due case, BAM,
  rilevatore acceso, sessioni di 30 minuti) nessuna presa creduta mentre
  cammina; le prime sessioni chiuse presto ('stuck') seguivano il secondo
  posto del gemello, non il ramo (posti scambiati: ramo 0 su 4, `main` 2
  su 4).

- **Dopo una caduta la papera ritrova dove si trova, e una papera persa
  tiene la sua mappa.** Su un gemello con gli attuatori realistici di
  Pollen e il gioco negli ingranaggi (BAM), una caduta è finita due volte
  in una posa falsa creduta per minuti, una volta a 5,9 m. Ora: in piedi
  senza posa, in viaggio o in esplorazione, la papera si guarda intorno
  e, dopo un giro completo, fa brevi tratti, invece di restare su una
  sola vista fino ad arrendersi; dopo una caduta maploc crede a una
  ricerca solo entro 1 m e 0,6 rad dalla posa che aveva (una seduta lo
  toglie: la papera può essere stata spostata ovunque); e una papera
  persa a fine sessione salva la mappa con l'ultima posa che conosceva,
  invece di buttare la sessione. Su una mappa congelata, una finestra
  dopo un tratto camminato dall'ultima correzione può correggere la posa
  con un residuo fino a 6 cm (prima 2 cm). Gemello, BAM + backlash,
  contro `main` congelato: viaggi 44/48 → 47/48 e 19/24 → 24/24, errore
  di posa massimo 5,91 m → 0,39 m; senza backlash pari. Esplorazione da
  zero, tre giri per braccio: pavimento noto per stanza pari, cadute 3
  contro 4 su 12 giri-casa ciascuno, nessuna durante la nuova ricerca o
  il nuovo salvataggio. Resta: una papera spostata dopo una caduta senza
  farla sedere resta persa fino a una seduta o a un riavvio; le cadute
  BAM nei giri ampi sul posto.
- **Un buco prenotato da poco segue la correzione della sua posa fatta
  dalla mappa.** Un dislivello prenotato su una posa che la mappa ha
  corretto un attimo dopo restava dove quella posa l'aveva messo —
  0,2–0,3 m fuori dal suo bordo, nel passaggio da 0,49 m del corridoio
  accanto alla tromba delle scale, dove sigillava il bagno. Ogni buco
  prenotato è ora tenuto anche nel sistema dell'odometria, e per 60 s le
  correzioni della posa fatte dalla mappa lo spostano con sé. Scudi e
  banco uguali al `main` (la posa del simulatore quasi non salta). Sul
  gemello, nelle esplorazioni di e24, e24b ed e25 contro il `main`
  congelato: un fantasma nel passaggio in 0 esplorazioni su 4 con gli
  agganci contro 1 su 5 senza (quella del main: due dischi a (2,10,
  0,18) e (1,97, 0,19), il bagno perso a 0,10), gli agganci che spostano
  79–103 punti prenotati a esplorazione, cadute pari (una a testa
  nell'e25, nello stesso punto del corridoio). Pochi eventi: la misura
  da tenere è il conteggio dei fantasmi nelle prossime esplorazioni.

- **La velocità della svolta sul posto da svolte abbastanza grandi da
  raggiungerla.** Il tempo di una svolta è 0,40 s di avvio più la sua
  ampiezza a 1,43 rad/s (255 svolte dello stick sul gemello, AB26),
  quindi la velocità sul tempo di una svolta corta è per lo più il suo
  avvio — 0,31–0,80 rad/s a un quarto di giro contro 1,05–1,27 a mezzo o
  più — e una casa di svolte corte aveva imparato 0,75 (S12, daemon
  0.18.3) dove la successiva aveva imparato 1,05. Il registro ora
  campiona la velocità da svolte di 0,6 rad o più. Scudi e banco contro
  il `main` congelato uguali al viaggio (non usano il registro).
- **Un A/B di esplorazione alla volta sui gemelli.** Entrambi i bracci
  di `scripts/twin/houses/explore_ab.sh` usano le stesse cartelle di
  stato e le stesse porte; un secondo A/B partito accanto a un primo ci
  è entrato dentro (e24: un ciclo rimasto acceso dopo uno stop ha
  esplorato una casa accanto al rilancio dell'altra, e la mappa della
  seconda è finita nella corsa della prima). Un lucchetto col pid di chi
  lo tiene ora rifiuta un secondo A/B, prende un lucchetto orfano, e si
  rilascia all'uscita.

- **Una mossa finisce dove dice.** Una mossa a tempo lasciava il suo
  ultimo comando in robotd, che lo tiene fino al suo deadman mezzo
  secondo oltre — circa 5 cm di cammino al passo del set v8, un terzo di
  angolo retto di svolta — camminati dentro la sosta dopo un passo di
  mappatura e oltre la fine di un `robot.move`. `robot.move` ora manda
  uno zero esplicito dopo il suo tempo (`"hold": true` tiene invece
  l'ultimo comando, per una mossa a cui un'altra segue subito; la
  risposta dice `held`), e `robot.map_step` ne manda uno alla fine del
  cammino quando segue una sosta, così la sosta comincia dove il cammino
  ha detto; un passo senza sosta — gli impulsi dell'esploratore — lascia
  il passo in corsa. Le svolte dell'esploratore lo facevano dal
  2026-10-27. Misurato sul gemello, quattro mosse di ogni tipo
  dall'odometria a 20 Hz fino a corpo fermo: una camminata da 2 s a
  vx 0,3 è andata avanti 1,2 cm oltre il suo tempo con lo zero (1,5 al
  più) contro 5,1 cm tenuta (5,6 al più), ed era ferma 0,9 s dopo il suo
  tempo contro 1,3; una svolta da 1,5 s a 0,8 rad/s è andata avanti 7°
  oltre il suo tempo (10 al più) contro 35° tenuta (38 al più), ferma
  0,7 s dopo contro 1,2. A/B sul gemello contro
  il `main` congelato (AB26, quattro giri di ogni casa, entrambi i
  registri vuoti): 48/48 arrivi su entrambi i bracci, 0 cadute, tempi
  uguali nel rumore (mediane accoppiate +0,0 e −0,5 s).
- **Il bordo di un buco va sui libri dov'è il bordo.** Un dislivello
  era prenotato a `range_m`, la distanza del pavimento del primo raggio
  che non lo trova: un punto dentro il buco di quanto le righe del
  sensore sono spaziate — 0,03–0,17 m sul buco davanti del simulatore a
  ogni inclinazione (`examples/drop_edge`), 12–42 cm sulle trombe delle
  scale del banco — quindi il margine della rotta era misurato da dentro
  il buco. Il bordo sta tra quel raggio e l'ultimo sotto di lui che ha
  ancora incontrato il pavimento (`edge_min_m`); `Drop::rim_m` è il
  punto medio di quello span (entro ±0,07 m dal bordo in ogni caso, dice
  l'esempio; 0,10 m prima di `range_m` quando nessun raggio sotto ha
  visto il pavimento), e i libri prendono un disco lì *accanto* a quello
  del raggio, quando i due distano 5 cm o più — non al suo posto:
  prenotato al suo posto, i raggi che non danno portata (quelli obliqui,
  i bordi degli ostacoli) perdevano l'interno del buco, e un seme degli
  scudi (l'angolo di un buco nella famiglia mixed, calibrazione v8l, il
  cervello sconsiderato dritto) ci è entrato dove il `main` andava in
  timeout; prenotato accanto, i libri sono un soprainsieme di quelli del
  main e quel seme arriva. Le guardie tengono `edge_min_m` come limite
  vicino. `QK_RIM_BOOK=0` prenota come prima. Scudi (600 semi, tre
  cervelli sconsiderati, calibrazioni v8l e v8m, 12 600 viaggi
  ciascuna) contro il `main` congelato: cadute nei buchi 0 e 0 contro 0
  e 1 del main (lo stesso seme dell'angolo, all'altra calibrazione),
  ribaltamenti uguali nel rumore (637 e 613 contro 627 e 611), rotte
  rifiutate meno (14 e 12 contro 16 e 14), il corpo più lontano dai
  bordi delle trombe delle scale (avvicinamento minimo 0,04–0,07 m
  contro 0,02–0,05); un ribaltamento del ramo dove il main arriva (seme
  300224 di mixed, il cervello sconsiderato all'indietro, 24 urti da un
  mover accanto a un buco dopo che il disco del bordo l'ha instradato
  dall'altra parte), e il banco uguale (98,6/98,6 % contro 98,6/98,8,
  l'avvicinamento minimo dello stick a un bordo 0,097 m contro 0,074).
  A/B di esplorazione sul gemello (e23, tutte e due le case da zero,
  tre sessioni, quattro giri di viaggi): 0 cadute su entrambi i bracci;
  mappe e viaggi uguali nel rumore proprio dell'esplorazione, ogni
  braccio ha perso il bagno di una casa (casa_arredata il main,
  casa_ingombra il ramo) per dischi fantasma nel passaggio da 0,49 m
  del corridoio accanto alla tromba delle scale — un errore di posa al
  momento della prenotazione, che fa anche la prenotazione vecchia (tre
  fantasmi lì sul braccio del main, uno su quello del ramo); altre due
  esplorazioni di casa_ingombra col disco del bordo hanno raggiunto il
  bagno (0,92 e 0,94 del suo pavimento, 6/6 viaggi ciascuna, 0 cadute),
  e sul gemello i dischi della prenotazione vecchia stavano già a una
  mediana di 4,5 cm dentro il bordo, quindi lì costo e guadagno del
  disco sono entrambi piccoli; il guadagno sono i bordi profondi del
  banco.
- **Il campione della correzione di deriva è una fila di passi dritti, e
  il suo anello quattro volte gli altri.** Da quando l'assestamento è
  imparato, la correzione di casa_ingombra era finita a −0,08…−0,11 in
  tre corse su quattro, quella di casa_arredata a −0,01…−0,03. Misurato
  sul gemello col flusso di stato del corpo registrato accanto alla
  traccia (2026-10-30): nessuna zona morta — la camminata risponde
  all'imbardata applicata linearmente, 1,0 rad/s per unità fino a
  ±0,05; l'imbardata propria dello stop piccola (−0,005…−0,04 rad entro
  un secondo) e gli impulsi dello stick uno dietro l'altro, quindi non
  era la sosta più corta. La causa è il rumore: l'imbardata di un passo
  dritto da 0,6 s letta dall'odometria si disperde di 0,15–0,17 rad/s
  attorno a una deriva di 0,01, e la mediana di 32 campioni così vaga di
  ±0,035 per solo rumore — i valori a −0,1 erano quel vagare con la sua
  retroazione lenta. Ora un campione della correzione è una fila di 3–8
  passi dritti consecutivi (la loro imbardata sul loro tempo: il
  dondolio del passo si media, la deriva no), chiusa da un passo in
  curva, una svolta, un passo che non conta o un vuoto di 1,5 s, e la
  correzione tiene gli ultimi 128 campioni (errore standard circa
  0,017). `robot.gait` riporta `keep` e la fila in sospeso. La camminata
  perturbata del banco (deriva 0,12 rad/s): la correzione imparata
  −0,12 (l'esatta −0,136) da campioni di fila di −0,05…−0,15, arrivi
  98,2 % contro il 97,9 del main sulla stessa camminata. A/B sul gemello
  contro il `main` congelato (AB25, quattro giri di ogni casa, entrambi
  i registri vuoti): 48/48 arrivi su entrambi i bracci, 0 cadute, tempi
  uguali nel rumore (mediane accoppiate +1,0 e +0,0 s); la correzione
  imparata −0,037 in casa_ingombra e −0,034 in casa_arredata da 29 e 77
  campioni di fila dispersi di 0,04–0,05 (passi singoli: 0,15), dove
  quella del main è finita a −0,052 — le due case ora concordano.

### Aggiunto

- **Accanto alla papera autonoma di Pollen (`autod` del daemon 0.21).**
  quack-navd si presenta a robotd, osserva `robot.autonomous` e
  `move.source`, e prima di uno strumento che muove la papera spegne
  `autod`, riaccendendolo a lavoro finito quando niente di nostro l'ha
  mossa da 30 s (`QK_AUTONOMY` = `pause` | `refuse` | `ignore`,
  `QK_AUTONOMY_RESUME_S`). Mentre `autod` gira, il ritorno a casa aspetta,
  lo sweep della testa si fa da parte e `robot.map_status` lo dice.
  duck-ipc-proto e kinematics seguono daemon-v0.21.1 (API 61, solo
  aggiunte per noi). Un robotd prima della 0.21 non riporta mai
  l'interruttore: lì non cambia niente (banco, scudi e viaggi sul gemello
  come `main`). Dal vivo sul gemello 0.21.1: messo in pausa da
  un'esplorazione, riacceso 30 s dopo, nessuna caduta.

- **I satelliti sul crate client; N4 fatto.** La corsia della
  navigazione di quacksat e il bridge di quack-control ora girano su
  `quack-nav-client` e mandano `nav.hello`, registrando la versione del
  protocollo; quack-control sente gli eventi e chiede lo stato
  nell'istante in cui ne arriva uno. Il client ha ora un timeout di
  risposta del chiamante (`connect_with`), per chiamate che si mettono in
  coda dietro un'altra. La prova dell'N4 della roadmap, sul gemello: la
  fine di un viaggio è arrivata alla pagina di controllo 0,01 s dopo che
  quack-navd l'ha detta, quattro volte su quattro, dove il polling della
  pagina impiegava 0,14–1,0 s.
- **Fare, non solo camminare: `nav.act`** (protocollo v5, l'N5 della
  roadmap). La papera esegue una delle skill di `robotd` — le policy di
  Pollen, lette da `robot.skills` a run time, mai una lista scritta qui —
  come un lavoro: prima una camminata fino a `at` quando c'è, poi
  `robot.do`, sorvegliato fino alla fine sull'etichetta della policy del
  flusso di stato (comincia quando l'etichetta lascia `walk`/`stand`,
  finisce quando ci torna). Il passo dice quanto è durata e lo stato del
  corpo dopo (`free` o `carrying`, dal registro della camminata), o
  perché no: rifiutata, mai cominciata, non finita nel suo tempo,
  caduta. Il catalogo acquista `robot.skills` e `robot.act` per gli
  agenti che conoscono solo `nav.call`, e `robot.act` può essere un
  passo di `nav.jobs` — "vai in bagno e prendilo". Il client ha `act`.
- **Una coda di lavori: `nav.jobs`** (protocollo v4). L'agente
  pianifica "vai in bagno, poi a casa"; la papera la esegue sulla
  scheda, passo per passo, ciascuno fino alla sua fine — un viaggio fino
  all'arrivo — e dice la fine di ogni passo sull'argomento `queue`. Il
  primo fallimento ferma la coda salvo che si chieda di proseguire; uno
  stop chiude il passo in corso e la coda. Una coda alla volta; muove la
  papera, quindi rispetta il prestito. L'esecutore è `quack_nav::queue`,
  puro e provato; il daemon esegue i passi sullo stesso percorso di
  `nav.call`. Il client ha `jobs`, `jobs_state` e `jobs_stop`.
- **Un proprietario alla volta: `nav.claim`** (protocollo v3). Senza
  prestito chiunque può guidare, come prima. Una connessione che chiede
  la papera tiene il suo moto fino a 300 s, rinnovato chiedendolo di
  nuovo: `robot.go_to`, `robot.map_explore`, `robot.map_step` e
  `robot.move` da chiunque altro sono rifiutati (−32010) col nome di chi
  lo tiene. Le letture passano sempre, e uno stop sempre — e chiude il
  prestito; la sicurezza non aspetta la proprietà. Il prestito finisce
  con `nav.release`, allo scadere del ttl e quando la sua connessione si
  chiude, detto sull'argomento `lease`. Il client ha `claim` e
  `release`. Il prestito è della navigazione, non dei motori: `robotd`
  resta l'unico proprietario delle giunture.
- **Un crate client: `quack-nav-client`.** Un client bloccante sui tipi
  del protocollo — connessione, hello, il catalogo, una chiamata a un
  tool, un'iscrizione come iteratore di eventi — così un satellite, una
  pagina di controllo o uno script smettono di scrivere il filo a mano.
  Un daemon di prima di `nav.hello` risponde come una v0 e i suoi tool
  funzionano ancora. L'esempio `watch` stampa gli eventi di un daemon;
  sul gemello ha sentito un viaggio dalla partenza a `arrived at (0.60,
  0.00)`.
- **Eventi, spinti: `nav.subscribe`** (protocollo v2). Una connessione
  che si iscrive sente `job` (un lavoro partito, con la sua meta,
  finito — fatto, fermato, fallito — col suo motivo), `job.progress` una
  volta al secondo, `pose` (fidata o no), `fall` e `question`, come
  notifiche tra le risposte a qualunque altra cosa chieda; `seq` senza
  buchi, così un client sa se ne ha perso uno. Gli eventi nascono da un
  osservatore che legge lo stato del lavoro e la posa della mappa cinque
  volte al secondo mentre qualcuno ascolta; niente nella navigazione
  aspetta un iscritto, e uno indietro di più di 256 eventi viene tolto.
  Interrogare `robot.map_status` resta corretto. Sul gemello un viaggio
  corto si è sentito dalla posa trovata a `arrived at (0.60, 0.00)`, col
  suo progresso ogni secondo.
- **Il protocollo ha una versione: `nav.hello`.** Il primo passo del
  servizio nello stile di `robotd` ([docs/design/service.it.md](docs/design/service.it.md),
  l'N4 della roadmap): un crate `quack-nav-proto` tiene la versione, i
  nomi dei metodi, parametri e risultati e i codici d'errore, e sia il
  daemon sia i suoi client compilano contro di lui. `nav.hello` risponde
  `{api_version, daemon_version, revision, methods, events}`; un client
  può dire chi è e contro quale versione è compilato, e una differenza
  si registra e si serve, mai si rifiuta, come fa `robotd`. I campi
  sconosciuti si rifiutano per nome. `nav.catalog` e `nav.call` sono
  invariati. Il filo e la sua storia: [docs/protocol.it.md](docs/protocol.it.md).

- **Una camminata per stato del corpo: libero, o che porta qualcosa.**
  Un carico nel becco cambia la camminata, e i suoi numeri non devono né
  sovrascrivere quelli della camminata libera né aspettare che vengano
  dimenticati. Lo stato è letto da robotd, mai indovinato: il becco è un
  servo, e un becco comandato chiuso che resta aperto oltre il suo target
  di 12° per un secondo ha qualcosa dentro (sotto i 6° per un secondo, è
  vuoto) — `joints[mouth] − targets[mouth]` sul flusso di stato. La
  chiave del registro acquista `/carrying`; la camminata che porta parte
  dai numeri della camminata libera com'è, conta i propri con metà dei
  campioni (la corsia rapida: il corpo porta di rado e per poco),
  risponde con quelli della libera dove non ne ha ancora, e la camminata
  cambia col cambiare dello stato — una papera che posa ciò che portava
  è subito sui suoi numeri liberi. Il becco del gemello in MuJoCo non si
  muove mai e sta 5° oltre il suo target chiuso, sotto la soglia
  apposta: il gemello non lascia mai la camminata libera, e cosa lo
  stato fa alla camminata aspetta una papera col becco. `robot.gait`
  riporta `state`, `mouth_gap_rad`, `walks` e `fast`
  ([docs/control-contract.it.md](docs/control-contract.it.md)). A/B sul
  gemello contro il `main` congelato (AB24, quattro giri di ogni casa,
  entrambi i registri vuoti): 48/48 arrivi su entrambi i bracci, 0
  cadute, tempi uguali nel rumore (casa_ingombra mediana accoppiata
  +0,0 s, casa_arredata −0,5), il corpo libero per tutto il tempo e una
  sola camminata nel file.
- **Il registro impara l'assestamento dopo uno stop e i guadagni di
  imbardata sinistra/destra della camminata.** L'assestamento — quanto il
  corpo continua dopo che il suo comando è sparito, i 0,6 s scritti delle
  linee velstand, che fissa la finestra di quiete del mapper e la durata
  di ogni sosta — è osservato sul flusso di stato del corpo: dallo stato
  il cui comando applicato è sparito al primo la cui odometria è ferma,
  limitato a 0–1,5 s. Il gemello ha imparato 0,12 s (campioni 0,05–0,42):
  il numero scritto era misurato dal comando a zero, il registro misura
  dalla scomparsa del comando applicato, che robotd smorza per conto
  suo, e da lì il corpo è fermo quasi subito — ogni sosta 0,48 s più
  corta. I guadagni: gli impulsi di 0,6 s dello stick non possono dare
  l'imbardata per unità come un numero solo, ma danno il rapporto dei
  due lati agli stessi comandi (|vyaw| 0,3–0,6, il clamp escluso): ogni
  lato ha il suo numero di imbardata per unità di sterzata mandata (16
  campioni prima che conti: l'imbardata di un impulso è il campione più
  rumoroso che c'è), il guadagno di ogni lato è la media dei due sul
  proprio, tra 0,75 e 1,25, messo sotto ogni comando di imbardata in
  cammino quando entrambi i lati sono imparati. La correzione di deriva
  resta fuori dal denominatore (cancella la deriva, non sterza: con
  dentro, la camminata perturbata del banco leggeva la propria deriva
  come 0,99 contro 0,55 tra i lati, dove i suoi sono 0,75 e 0,84), e una
  camminata che deriva oltre 0,06 rad/s non dà campioni di lato. I lati
  del gemello sono usciti 0,67–0,82 rad/s per unità a sinistra contro
  0,85–1,05 a destra (la destra gira di più, come diceva la
  calibrazione): guadagni circa 1,2 e 0,86, e l'imbardata per unità
  *chiesta* si è incontrata tra i lati (0,73 contro 0,83 dove quelli del
  main erano 0,71 contro 0,86). A/B sul gemello contro il `main`
  congelato (AB23, quattro giri di ogni casa, entrambi i registri vuoti):
  48/48 arrivi su entrambi i bracci, 0 cadute, il ramo 9 s a viaggio più
  veloce (casa_ingombra 107,9 s contro 117,1, mediana accoppiata
  −12,5 s; casa_arredata 91,8 contro 101,5, −8,5). A/B di esplorazione
  (e22, tutte e due le case da zero, tre sessioni, due giri di viaggi
  sulla mappa congelata): mappe piene quanto quelle del main
  (casa_ingombra 79 % contro 80, casa_arredata finita sulla parola della
  papera dopo due sessioni contro le tre del main senza), viaggi 22/24
  contro i 21/24 del main (la meta della camera è caduta in una tasca
  non mappata per entrambi i bracci ed è stata rifiutata; il main ha
  rifiutato anche l'ufficio una volta), 0 cadute, −10 s di mediana
  accoppiata in entrambe le case. Il banco uguale nel rumore
  ([docs/results.it.md](docs/results.it.md)).
- **Il budget di tempo della svolta sul posto sulla velocità misurata dal
  registro; l'imbardata per unità dagli impulsi misurata e lasciata.** I
  secondi che una svolta sul posto ha prima di essere abbandonata come
  "non gira" erano due volte il suo tempo a 0,5 rad/s, il lato più lento
  mai misurato; ora sono due volte il suo tempo alla velocità a cui le
  svolte di questa papera sono state misurate (il `turn_rate_rad_s` del
  registro, 0,87–0,95 rad/s sul gemello), il vecchio minimo finché non
  ne è imparata una — per le svolte dello stick, dell'esploratore e
  della ricerca di homecoming allo stesso modo. L'imbardata per unità
  doveva essere imparata dagli impulsi di 0,6 s dello stick, quasi tutte
  le gambe curve che ci sono; misurata sul gemello non è un numero solo:
  cala col comando (447 impulsi del main congelato in casa_ingombra:
  0,99 rad/s per unità a |vyaw| 0,3, 0,82 a 0,4, 0,76 a 0,7), e messa
  sotto il guadagno di sterzata dello stick (1 / (imbardata per unità ×
  impulso)) chiude un anello — un numero più basso, un guadagno più
  alto, comandi più grandi, un numero ancora più basso — che ha portato
  il valore al suo limite (0,82, poi 0,63) e raddoppiato gli impulsi
  curvi dello stick (912 contro 447): 48/48 arrivi e 0 cadute su
  entrambi i bracci di quell'A/B (AB21), ma 17 s a viaggio più lenta in
  casa_ingombra (mediana accoppiata +8,5 s; casa_arredata +0,0). Quindi
  gli impulsi non danno campioni, come prima, e il numero resta al prior
  che la calibrazione ha stimato su gambe di un secondo o più; una curva
  di guadagno per taglia di comando, o uno stick che chiude la rotta
  sull'odometria, è la strada ([docs/results.it.md](docs/results.it.md)).
  A/B sul gemello del solo budget contro il `main` congelato (AB22,
  quattro giri di ogni casa, entrambi i registri vuoti all'inizio):
  48/48 arrivi su entrambi i bracci, 0 cadute, tempi uguali nel rumore
  (casa_ingombra 119,2 s a viaggio contro 115,8, mediana accoppiata
  +1,5 s; casa_arredata 99,2 contro 99,5, accoppiata +0,0); la velocità
  imparata 0,82 e 0,96 rad/s.
- **Una roadmap, nella forma di quella di Pollen.** [docs/roadmap.it.md](docs/roadmap.it.md):
  dove sta quack-nav, i traguardi con la prova che dice "fatto" per
  ciascuno, l'ordine del lavoro, le decisioni che lo orientano e cosa non
  fa apposta — quack-nav come servizio un piano sopra `robotd`, per
  qualunque cosa stia sopra. README e todo ci puntano.
- **Il registro d'andatura: la papera impara il proprio cammino e lo
  tiene.** I numeri della camminata con cui la navigazione pianifica —
  velocità in avanti, l'imbardata che gira un'unità di comando, la
  correzione che tiene dritto un passo dritto, la coda e la velocità
  della svolta sul posto — erano prior nel codice per linea di daemon e
  profilo, misurati sul gemello; una papera vera, e ogni policy di
  camminata che Pollen rilascia dopo la misura, cammina a modo suo, e
  l'unico numero imparato a tempo d'esecuzione (la coda della svolta) si
  perdeva a ogni riavvio. Ogni gamba e ogni svolta sono ora una misura,
  come la taratura le legge dalle tracce: un passo libero in avanti su una
  posa di cui la mappa garantisce a tutti e due i capi dà la velocità
  (dalla posa della mappa) e, se dritto, la correzione che ne annullerebbe
  la deriva (dall'odometria); una gamba in curva di 0,8 s o più
  l'imbardata per unità (un passo subito dopo una svolta sul posto non dà
  imbardata: la coda della svolta si leggerebbe come deriva); una svolta
  sul posto la sua velocità;
  l'imbardata della mappa alla gamba dopo la coda. Il registro tiene gli
  ultimi 32 campioni di ognuno, ne posa la mediana sopra il prior quando
  ne ha 5 (la correzione 10), vincolata intorno al prior (velocità 0,5–1,6×, imbardata per
  unità 0,5–1,8×, correzione ±0,25 rad/s, coda 0–0,7 rad), e li scrive
  accanto alla mappa (`/var/lib/quack-nav/gait-ledger.json`,
  `ledger_path`) per linea di daemon e profilo, così l'avvio dopo parte da
  dove è arrivato questo e un daemon di un'altra linea parte dai suoi
  prior. `robot.gait` lo riporta (`robot.map_status` lo porta come `gait`)
  e `{"reset": true}` lo dimentica; `QK_GAIT_LEDGER=0` lascia stare i
  prior. La velocità della svolta è riportata, non ancora usata (le
  svolte si chiudono sull'odometria). Sul banco, una camminata che i prior
  sbagliano apposta (velocità +40 %, una deriva di 0,12 rad/s, imbardata
  per unità ×0,8): lo stick arriva al 98,2 % col registro contro il 98,6 %
  senza, 1,3 s a viaggio più veloce, gli stessi urti — un viaggio si chiude
  sulla posa della mappa e sull'odometria, e lì i numeri contano poco; il
  gemello con i prior della linea sbagliata (`daemon = "0.16"` su
  daemon-v0.17.6), esplorando casa_arredata per 15 minuti: la velocità
  imparata a 0,103–0,110 m/s (quella del gemello 0,107, il prior 0,115),
  241 campioni, 0 cadute. A/B sul gemello contro il `main`
  congelato (AB20, quattro giri di ogni casa dell'A/B): 48/48 arrivi su
  entrambi i bracci, 0 cadute, tempi uguali nel rumore (casa_ingombra
  111,5 s contro 112,3, casa_arredata 101,0 contro 100,5, mediane
  accoppiate +0,1 e +0,0 s); il registro ha imparato 0,103–0,109 m/s
  (prior 0,095), una correzione di +0,02…+0,01 (prior −0,03), una svolta a
  0,88–0,98 rad/s e una coda di 0,25–0,27 rad, e li ha portati da una casa
  all'altra. A/B di esplorazione (e21, tutte e due le case da zero, tre
  sessioni da 30 minuti, poi due giri di viaggi sulla mappa congelata):
  mappe piene quanto quelle del main (casa_ingombra 70 % contro 74,
  casa_arredata 74 % contro 71, le stanze entro pochi punti), 24/24
  viaggi arrivati su entrambi i bracci, 0 cadute, viaggi non più lenti
  (mediane accoppiate −5,0 e −2,5 s); il registro, vuoto all'inizio di
  ogni casa, ha imparato 0,105–0,107 m/s, una correzione di −0,02…−0,03,
  una svolta a 0,93 rad/s e una coda di 0,26–0,27 rad su 2 570–3 120
  passi. Sullo stack più nuovo di Pollen (daemon-v0.17.9, promosso il
  2026-10-26, un daemon su cui i numeri della linea 0.17 non erano mai
  stati misurati; `daemon = auto`, nulla modificato, registro vuoto):
  casa_arredata mappata da zero in due sessioni (81 %, casa dichiarata
  finita dalla papera), 12/12 viaggi, 0 cadute, lo stesso col registro
  spento sullo stesso stack (78 %, 12/12, 0 cadute, mediana accoppiata
  0,0 s) — la camminata non è cambiata tra 0.17.6 e 0.17.9, e la papera
  ci ha girato sopra così com'è. Su daemon-v0.18.3 (API v47,
  2026-10-30; la stessa camminata, il predittore di caduta armato solo
  da in piedi), la stessa prova: `daemon = auto` l'ha presa come linea
  0.17, la casa finita in due sessioni su entrambi i bracci (78 % col
  registro, 77 % senza), 12/12 viaggi ciascuno, 0 cadute, il braccio
  col registro 5 s a viaggio più veloce (mediana accoppiata), il
  registro che impara 0,099 m/s, un assestamento di 0,13 s, una svolta a
  0,75 rad/s e i lati 0,81/0,93
  ([docs/results.it.md](docs/results.it.md)). La
  deriva del simulatore agisce ora sotto ogni comando in avanti, non solo
  sotto |vyaw| < 0,1 (una correzione oltre quella soglia girava il corpo
  simulato dall'altra parte); `rl_eval --ledger` apre il registro in
  memoria per un banco che impara in ordine (`--threads 1`), e
  `examples/ledger_check` cammina una taratura sbagliata e stampa ciò che
  il registro trova accanto alla verità.

## [0.3.0-rc3] - 2026-10-27

Una quinta release candidate, validata solo sui gemelli MuJoCo e di carta.
Note di rilascio: [docs/release-notes-v0.3.0-rc3.it.md](docs/release-notes-v0.3.0-rc3.it.md).

### Aggiunto

- **Uno sguardo al pavimento prima di un passo su ciò che la mappa non
  conosce.** Il sensore non vede il pavimento più vicino di dove cade la
  sua riga più bassa — 0,4–0,6 m secondo l'inclinazione, in piedi o
  camminando allo stesso modo — e una scala contro un muro è nascosta
  anche in un secondo modo entro 0,4 m dal ciglio (il muro oltre risponde
  alla distanza a cui ci si aspettava il pavimento, e la guardia chiama il
  drop il piede di un muro). Ogni caduta spericolata sul banco era
  questo: una svolta sul posto portata 30–66° oltre il chiesto, poi passi
  dritti in una scala non prenotata che nessun fotogramma aveva visto.
  Prima di un passo in avanti la cui falcata (0,12–0,40 m davanti, larga
  un corpo) finisce su celle che la mappa non tiene né come pavimento né
  come muro, o che è il primo dopo una svolta sul posto di 0,5 rad o più
  — di quella falcata la mappa non può garantire: il mapper segna libera
  ogni cella sotto un raggio fino al muro che il raggio ha colpito, scala
  contro un muro compresa — quack-navd ora inclina la testa verso il
  pavimento a 0,30 m (`robot.look` di robotd, come richiesta: il daemon
  la scarta come notifica) per 0,45 s e la restituisce; lo sweep della
  testa del mapper si fa da parte per lo sguardo
  (`ExploreHandle::lend_head`). Le righe cadono da circa 0,15 m e ciò che
  vedono passa dalle guardie e va sui libri. Il passo sorvegliato, il
  passo dello stick e quello del pilota, una volta per posa;
  `QK_LOOK_DOWN=0` lo spegne. Il sensore del simulatore prende
  l'inclinazione della testa. Banco: arrivi 98,8 / 98,3 % (pilota /
  stick, da 98,8 / 98,6), 2,5–3,4 s a viaggio in più; cervelli
  spericolati, 600 semi per famiglia su entrambe le tarature: 0 cadute in
  un buco su 25 200 viaggi, da 13 ([docs/results.it.md](docs/results.it.md),
  2026-10-27). `rl_trace` accetta `RUST_LOG` (`quack_nav=debug`) sopra il
  suo `quack_nav=info`.
- **Le case del simulatore sono quelle del gemello** (`quack-rl`):
  `--families twin:<casa>` percorre il giro del gemello MuJoCo da
  `scripts/twin/houses/<casa>.truth.json` — ogni viaggio parte dove
  l'ultimo del gemello si è fermato, le sue cose posate dopo non mappate,
  le sue persone e animali in movimento — e `twinlike:<casa>` addestra
  nelle altre case del gemello (`--focus`). Un ribaltamento si rialza dopo
  4 s sulla linea 0.17 con la posa persa per un po', invece di chiudere il
  viaggio; una girata sul posto prosegue dopo lo stop come fa il set v8
  (`turn_coast_rad`, stimato da `rl_calib`); le righe del sensore stanno
  dove il cammino porta la testa e dove le mette l'inclinazione della
  calibrazione (`tof_pitch_rad`); i passi girano per lato e le retromarce
  come misurate; il cancello rifiuta anche più timeout, ribaltamenti o
  secondi a viaggio dello stick.
- **Persone che camminano fra le stanze, sul gemello e sul banco allo
  stesso modo.** `casa_gente` (`scripts/twin/houses/gen.py`) è
  casa_arredata con quattro persone che percorrono tragitti fra le stanze
  — per le porte della cucina e della camera, del soggiorno e dello
  studio, del bagno e il passaggio accanto alla scala, il corridoio — e il
  gatto di casa_viva. I mover del gemello (`scripts/twin/viewer/movers.py`)
  e il nuovo `MoverKind::Patrol` di quack-rl seguono la stessa regola con
  gli stessi numeri: aspettano mentre la papera è entro 0,35 m davanti a
  loro; dopo 3 s di attesa si spostano di 0,5 m di lato dove la casa lascia
  spazio; dove non ce n'è (una porta, il passaggio accanto alla scala)
  tornano al punto del tragitto da cui venivano e si fermano lì. quack-rl
  legge i `movers` di una casa dalla sua verità, così `twin:` e `twinlike:`
  casa_viva, casa_porta e casa_gente hanno le loro persone sul banco e in
  addestramento. Nella casa_gente del banco (192 viaggi) il pilota v8l-s3
  arriva l'89 % delle volte con 2,2 contatti con le persone a viaggio, lo
  stick l'84 % con 8,0: quello che si perde è la papera che urta qualcuno
  che aspetta in una porta. La casa_viva del banco corrisponde al gemello
  (lo stick circa 0,7 episodi di contatto a viaggio contro 0,9 del
  gemello). Le sette famiglie del banco sono invariate viaggio per
  viaggio. `rl_trace` registra dove stavano i mover, e
  `scripts/rl/trace_gif.py` disegna una traccia come GIF, stick e pilota
  affiancati.

- **`daemon`: una sola chiave sceglie il daemon di Pollen** (README, "Il
  daemon"). `"auto"`, il default e ciò che ha una configurazione senza la
  chiave, lo chiede a robotd all'avvio (`daemon_version` di `hello`) e
  prende la linea più nuova se robotd non risponde entro 30 s; `"0.16"`
  (fino alla daemon-v0.16.1, set di policy v7) o `"0.17"` (dalla
  daemon-v0.16.2, set v8) — o una release, `"0.17.6"` — lo dice. I numeri
  di velstand sono quelli della linea, un file per linea
  (`quack-duck/src/daemon/`); quelli di alpha sono uguali su ogni linea.
  Il gemello: `DAEMON`, auto di default.
- Un pilota dice la linea di daemon su cui è stato addestrato
  (`meta.daemon`, 0.16 se non la dice; `DAEMON=` per `calibrate.sh`); un
  pilota velstand vola solo sulla sua linea, e la cartella di
  `QK_RL_POLICY` può tenerne uno per linea (`0.17/velstand/pilot.json`).
- **Il pilota v8l-s3 rilasciato per velstand sulla linea 0.17**
  (`quack-rl/pilots/v8l-s3-velstand/`, `pilots/0.17/velstand/` del
  pacchetto d'installazione, che il caricatore prende prima di
  `velstand/` su quella linea): addestrato sulle tracce e sulle case del
  gemello con il sensore del simulatore messo a vedere come quello del
  gemello. Sul gemello, quattro giri di casa_ingombra e casa_arredata:
  48/48 contro lo stick sulla stessa build (2,2 e 4,4 s a viaggio più
  veloce), 48/48 contro lo stick del `main` congelato (4,2 e 3,9 s più
  veloce), nessuna caduta; sul banco 98,6 % di arrivi contro il 98,3 %
  dello stick, 6 ribaltamenti contro 18. Il primo pilota sulla linea 0.17
  non più lento dello stick ([docs/rl-pilot.it.md](docs/rl-pilot.it.md),
  [docs/results.it.md](docs/results.it.md)).

### Cambiato

- **Il passaggio di mano fra pilota e stick.** Lo stick prende le gambe a
  un pilota che non si avvicina alla meta di 0,15 m in 12 s e le tiene
  finché il corpo non è a 0,3 m da dove le ha prese (30 s al massimo);
  entro 0,5 m da un bordo prenotato lo stick cammina le gambe (sul gemello
  il pilota tentennava nel passaggio accanto alla scala di casa_arredata,
  +28 s verso il bagno); niente di visto davanti è prenotato entro 1,5 s
  da una girata sul posto. Pilota v8l-s3 sulla linea 0.17: 48/48 sul
  gemello, 2,2 e 4,4 s a viaggio più veloce dello stick
  (docs/results.it.md, "Secondo giro sulla linea 0.17").
- Compilato contro la daemon-v0.17.6 (API 44; le aggiunte dalla v0.16.1
  sono facoltative sul filo, quindi la stessa compilazione gira su ogni
  daemon dalla v0.14.4). velstand sulla linea 0.17 (set v8, misurato sul
  gemello): 0,095 m/s a vx 0,3, 1,1 rad/s per unità di rotazione in
  cammino, una rotazione sul posto chiesta a 1,0 (circa 65°/s), una
  correzione di -0,03 per la sua deriva a sinistra. Su quella linea
  anche le rotazioni sul posto dell'esplorazione si fermano prima della
  coda imparata (il set v8 gira più a lungo; senza, l'esplorazione girava
  avanti e indietro). A/B sul gemello contro main su daemon-v0.16.1:
  nessuna regressione in arrivi, cadute o risvegli (docs/results.it.md,
  "daemon 0.17.6 e set di policy v8").

### Corretto

- **Una svolta sul posto proseguiva un terzo d'angolo retto oltre la sua
  chiusura.** Una mossa a tempo ripete il suo comando ogni 50 ms fino
  allo scadere e finisce senza uno stop; robotd tiene l'ultimo comando
  fino al suo deadman, 500 ms, e ai 65°/s del set v8 sono 33° di svolta
  dopo che l'esploratore l'ha letta come finita — qualunque cosa la
  svolta chiedesse. Misurato sul gemello MuJoCo (2026-10-27, svolte da
  20 / 45 / 90° chiuse sull'odometria come le chiude `stick_turn`):
  36 / 45 / 47° oltre la chiusura senza mandare nulla, 3–6 / 5–15 /
  8–21° con uno stop mandato subito; il ritardo dell'odometria alla
  chiusura è 0–5°, quindi i pezzi più corti non erano la cura. La coda di
  cui le svolte successive si fermano in anticipo aveva imparato la
  tenuta come coda dell'andatura (33–40° nell'A/B del giorno); sotto i
  15° da fermo il corpo gira e torna, la svolta mai fatta. L'esploratore
  ora manda uno stop alla fine di ogni svolta sul posto (`Body::stop`;
  `QK_TURN_STOP=0` lascia il comando, come prima), e la coda impara ciò
  che l'andatura stessa prosegue. Il deadman è di robotd, sulla papera
  come sul gemello. Anche il simulatore tiene l'ultimo comando di una
  piroetta fino al deadman se non fermata, e divide di conseguenza la
  coda stimata dalle tracce (la tenuta e la coda propria in una); la
  tenuta di una gamba camminata non è modellata (la velocità stimata
  dalle tracce la copre — da misurare). Banco: arrivi 99,0 / 98,1 %
  (pilota / stick, da 98,8 / 98,3), viaggi più corti di 1,3 / 2,7 s;
  cervelli spericolati, 25 200 viaggi: 2 cadute in buco, tutte e due di
  un seme caotico noto (300570, da 0), timeout spericolati giù da un
  sesto a un terzo. A/B sul gemello contro il `main` congelato, 48 viaggi
  per braccio: 48/48 tutti e due, 0 cadute, il ramo 2,0 s più lento nella
  casa ingombra (mediana 1,5) e 5,9 s più veloce in quella arredata
  (mediana 3,1), le svolte che finiscono 12–16° oltre il chiesto invece
  di 43–44° ([docs/results.it.md](docs/results.it.md)).
- **Le cose viste venivano prenotate 7,8 cm più vicine al corpo di
  quanto fossero.** kinematics misura la distanza di un ritorno dal
  sensore, non dall'asse del tronco che la sua documentazione nomina
  (pollen-robotics/microduck#430); un ostacolo ora porta anche la sua
  distanza dal tronco, e i libri usano quella. E una cosa vista è
  prenotata dalla posa del fotogramma che l'ha vista, non da quella del
  corpo fino a un passo curvo dopo (una borsa prenotata 0,55 rad più in
  là, dentro il passaggio accanto).
- Lo stick che prende il controllo da un pilota che non si avvicina lo
  restituiva dopo 30 s anche se era ancora nel punto dove lo aveva preso. Ora
  lo restituisce solo a 0,3 m da lì (`STICK_AWAY_M`). Sul gemello il pilota
  aveva consumato il tempo di un viaggio intero davanti al cesto vicino alla
  porta dello studio di casa_ingombra, riprendendosi il controllo cinque volte;
  con la correzione è arrivato in 48 viaggi su 48.
- Il simulatore di quack-rl girava sul posto solo da |vyaw| 1,45, quanto
  chiede il set v7: sulla linea 0.17 (una girata chiede 1,0) la papera
  simulata non girava da ferma e `rl_calib` non trovava girate. Le soglie
  seguono la camminata; `rl_calib` accetta `--gait`/`--daemon` e parte dal
  prior della linea (`calibrate.sh` passa `GAIT`/`DAEMON`).
- Il sensore di quack-rl vedeva un oggetto basso solo sul lato: un raggio che
  scendeva sopra di esso proseguiva fino al pavimento. Entro 0,2 m dalla borsa
  di casa_ingombra il simulatore restituiva un terzo dei ritorni del gemello
  in cammino (4 a lettura contro 10, alle posizioni vere del gemello registrate dal nuovo
  `TOF_TRUTH_LOG` del corpo); ora incontra anche il piano superiore e
  restituisce quanto il gemello (10 contro 10). `examples/tof_vs_twin` rifà
  nel simulatore le letture di una traccia del gemello; `rl_trace` accetta
  `--reckless KIND` (il test degli scudi di finalize, un seed) e `--log DIR`.
- Visore del gemello: una mappa caricata al boot si disegnava al punto di
  partenza, girata del suo angolo; ora si colloca quando la posa è
  confermata, come una mappa scambiata (12 risvegli: entro 0,11 m e 4°
  dall'origine vera).
- Gemello: `twin.sh` con il visore spento si fermava su `TWIN_MOVERS`
  non impostata; `twin.sh down` ora ferma anche ciò che un file pid perso
  ha lasciato sui socket dello stato (un robotd rimasto teneva il socket
  e il successivo usciva).
- Banco del gemello: `explore_ab.sh` comincia ogni casa da uno stato vuoto
  (una mappa rimasta dalla casa prima costava una sessione a un lato).

## [0.3.0-rc2] - 2026-10-18

Una quarta release candidate, validata solo sui gemelli MuJoCo e di carta.
Note di rilascio: [docs/release-notes-v0.3.0-rc2.it.md](docs/release-notes-v0.3.0-rc2.it.md).

### Modificato

- **Ostacoli in movimento: quattro regole, accese di default**
  (docs/results.it.md, "Ostacoli in movimento"). Ciascuna è una manopola
  (docs/knobs.it.md); a 0 torna il comportamento di v0.3.0-rc1.
  - `QK_SEEN_AHEAD_M` 0,35 (prima 0,30): qualcosa nella corsia va a
    libro un po' prima, prima dell'urto.
  - `QK_BACK_STEP_S` 0,6: dopo un urto o un tocco, un passo indietro
    prima di girarsi, solo su pavimento che la mappa conosce.
  - `QK_FORGET_FREE`: ciò che un viaggio ha messo a libro ne esce quando
    il sensore vede il pavimento dove stava; i dislivelli non si
    dimenticano mai.
  - `QK_MOVER_AHEAD_M` 0,6: qualcosa nella corsia che si avvicina più in
    fretta di quanto cammini il corpo va a libro da questa distanza.
  - Banco: i ribaltamenti dello stick 18 → 13 (velstand) e 17 → 13
    (alpha), urti a viaggio 2,59 → 1,88 e 4,66 → 3,45, arrivi entro il
    rumore. Gemello (velstand): i viaggi di ogni casa come quelli di
    `main`, nessuna caduta esplorando (`main` una). La dimenticanza sul
    gemello non è mai scattata.

### Aggiunto

- **Lo strato (band): 2.5D all'altezza della papera** (`maploc::band`,
  README "Come si usa"). Per ogni cella di 5 cm, dieci fette di 2,5 cm da 0,05
  a 0,30 m, riempite dai ritorni del sensore di profondità e svuotate dai
  raggi che le attraversano, registrato da ferma con la posa fidata, tenuto
  per submap e salvato accanto alla mappa (`<mappa>.band`). Viaggia in
  `map.frame` come `band`, la navigazione lo legge come muro (`QK_BAND=0`:
  no), e il visore del gemello lo disegna in viola. I ritorni entro 10 cm da
  un muro della mappa 2D della propria submap sono lasciati alla mappa
  (`BandConfig::wall_snap_m`), così lo strato non ingrossa i muri. Cosa
  corregge: il piano di un tavolino, un letto, una vasca risultavano
  pavimento libero nella mappa 2D. Sul gemello contro main: 48/48 viaggi
  entrambi, nessuna caduta (docs/results.it.md). `examples/band` e `scripts/band/band_vs_truth.py` lo misurano
  su una registrazione contro la scena del gemello.
- **Una casa 3D con texture, fuori dalla papera (sperimentale)**
  (`scripts/map3d`, il suo README). `record.py` tiene i frame della camera
  della testa, la posa sulla mappa e le distanze del sensore di profondità
  accanto a una papera che esplora; `build.py` costruisce una casa 3D con
  i colori della camera su un Mac o un PC (Depth Anything V2 Small,
  Apache-2.0, portato in metri dal sensore di profondità; fuso in un TSDF)
  e scrive `house3d.bin` per la scheda 3D di quack-control; `send.sh` (o
  `build.py --send utente@host`) lo mette sulla papera. Gemello,
  casa_arredata, 15 minuti di esplorazione: muri e mobili a 2,6 cm dalla
  verità (mediana), 96 % entro 10 cm.
- Gemello: la camera della testa guarda avanti (`viewer/body_with_map.py`,
  solo finché quella del modello guarda lontano dal sensore di profondità).
- Gemello: persone e animali che si muovono (`TWIN_MOVERS`,
  `viewer/movers.py`), e due case con loro: casa_viva e casa_porta.
- `twin_ab.py --knobs ARM:K=V,...`: un braccio con le sue manopole.
- `quack-rl`: `passers`, una famiglia solo da banco (qualcuno sulla
  porta quando la papera arriva), fuori dalle estrazioni
  dell'addestramento.

### Corretto

- `evaluate` di `maploc` andava in panic su una registrazione che finisce
  a metà record; ora valuta fino a lì.

## [0.3.0-rc1] - 2026-10-09

Una terza release candidate, validata solo sui gemelli MuJoCo e di carta.
Note di rilascio: [docs/release-notes-v0.3.0-rc1.it.md](docs/release-notes-v0.3.0-rc1.it.md).

### Aggiornare

- **Dite quale camminata usa la papera.** `[gait] profile` in
  `/etc/robot/quack-nav.toml`: `"velstand"` (il default di Pollen, e di
  quack-nav quando la chiave manca) o `"alpha"` (robotd con
  `alpha_walking` + `alpha_stand`). Una papera su alpha senza sezione
  `[gait]` prima era alpha e ora è velstand: aggiungete `profile = "alpha"`.
- Il **daemon-v0.16.1** di Pollen (API 41) è quello validato.

### Aggiunto

- **Il pilota, un modello neurale di navigazione, uno per camminata**
  (facoltativo; docs/rl-pilot.it.md). Un MLP (351 ingressi, 9 mosse)
  sceglie ogni passo di un viaggio al posto delle regole dello stick, mai la
  rotta; gli scudi lo tengono lontano dai buchi e dalle retromarce alla
  cieca, e lo stick subentra quando esita. `pilot.json` (eseguito da
  quack-navd in Rust puro) e `pilot.onnx` per ogni camminata: v3-r7-mujoco
  (alpha) e v3-r7-velstand. Il pacchetto li installa in
  `/var/lib/quack-nav/pilots/<camminata>/`;
  `QK_RL_POLICY=/var/lib/quack-nav/pilots` usa quello del profilo, e un
  pilota non guida mai una camminata su cui non è stato addestrato. Banco
  (420 viaggi): 97,1 % di arrivi contro il 93,3 % dello stick (alpha),
  95,2 % contro 94,8 % (velstand); sul gemello, velstand, 12/12. Il crate
  `quack-rl` e `scripts/rl` lo addestrano, lo tarano (`calibrate.sh`,
  `GAIT=`) e lo filtrano; `QK_RL_TRACE` registra i passi di una papera per
  la taratura.
- **`[gait] profile = "velstand" | "alpha"`**: i numeri della camminata
  (velocità, rotazione per unità, svolta sul posto, l'assestamento dopo uno
  stop) per il modello di andatura dell'esploratore e i default di
  `[gait]`. Quelli di alpha sono le costanti di prima.
- **Un pacchetto d'installazione a ogni release.** La CI impacchetta
  `quack-nav-<versione>-aarch64-linux.tar.gz` (con il suo `.sha256`)
  accanto al binario nudo, e un tag `v*` li allega entrambi: il binario,
  l'unità, l'utente di servizio, la configurazione d'esempio, i piloti,
  `install-on-duck.sh` e un `README-install.it.md` passo per passo (e
  `.md`), così la papera si installa da un download, senza repository né
  compilazione. `install-on-duck.sh` gira dal pacchetto o da una copia del
  repository e accetta `--dry-run`.
- Strumenti del gemello: `final_ab.sh` ed `explore_ab.sh` (A/B contro main,
  due gemelli alla volta, stack e camminata per braccio), `gaitprobe.py`,
  `odoprobe.py`, `settleprobe.py`; `route_on_map` riporta il buco vero più
  vicino.

### Modificato

- **velstand funziona**: robotd etichetta "walk" una papera velstand
  ferma; ora decide la velocità applicata, la papera conta come ferma
  0,6 s dopo, e ogni sosta è più lunga di altrettanto. Prima il mapper non
  la vedeva mai ferma e l'homecoming rinunciava.
- **In un viaggio, lo stick**:
  - gira quando il naso incontra qualcosa entro 0,15 m per due passi, e lo
    registra (a meno che vicino ci sia un muro della mappa o un drop sul
    libro);
  - registra ciò che il sensore continua a vedere nella corsia entro
    0,30 m, dove la mappa ha pavimento libero e nessun muro o drop vicino;
  - ferma una svolta sul posto prima dello slancio che impara (35–44° sul
    gemello: oscillazioni 232 → 5, viaggi più veloci del 9–22 %).
- **Una corsia percorsa cede a un drop sul libro entro 0,20 m** (era
  0,12): la rotta resta lontana dall'angolo non registrato di un vano scala.
- **Lo sweep della testa prova i propri comandi prima di farsi da parte**:
  gli sguardi automatici di robotd 0.16.1 si fermano a qualunque comando
  di testa.
- Fissato a **daemon-v0.16.1** (API 41), prima daemon-v0.15.0.

### Corretto

- **La guardia dei buchi scambiava un buco contro un muro per il bordo di
  una scatola**: un drop con un ostacolo alla stessa direzione entro
  0,25 m, davanti o dietro, veniva scartato. Ora lo spiega solo un ostacolo
  non più lontano del drop (il test della guardia; il libro tiene il suo).
  Un cervello che sceglie a caso è caduto una volta in un vano scala sul
  banco; 0 su 7.560 viaggi dopo.
- Il banco di prova dell'esplorazione sul gemello richiede di nuovo
  l'esplorazione mentre la papera si alza.

### Misurato (gemello MuJoCo, contro main, quattro giri per casa)

Viaggi 48/48 e casa_ingombra 12/12 con entrambe le camminate (main 48/48,
11/12); esplorazione con velstand come quella di main (copertura, nessun
drop fantasma, 34/34 viaggi dopo); nessuna caduta in un buco da nessuna
parte. docs/results.it.md.

## [0.2.0-rc2] - 2026-10-03

Una seconda release candidate, ancora validata solo sui gemelli. Note di
rilascio: [docs/release-notes-v0.2.0-rc2.it.md](docs/release-notes-v0.2.0-rc2.it.md).

### Aggiunto

- **`robot.move` ha una guardia del dirupo, sempre accesa.** La
  mossa a tempo con cui guidano l'agente vocale ("vai avanti") e la scheda
  Avanzate di quack-control non aveva nessuna guardia: sul bordo di una
  scala ci cadeva. Ora, prima del primo comando e a ogni tick, si leggono
  i frame più recenti del sensore di profondità (anche quelli in cammino,
  la regola della gamba cieca: un buco vero, non il piede di un muro, due
  frame d'accordo) nella corsia della mossa (0,17 m di semilarghezza): un
  buco col bordo vicino entro 0,40 m chiude la mossa con uno zero
  esplicito, qualunque cosa dica la posa e con o senza mappa. La risposta
  lo dice: `{"done": false, "stopped": "a drop ahead (depth sensor): …",
  "walked_s": …, "cliff_guard": "on"}`; una mossa completa risponde
  `"done": true` come prima, con `cliff_guard`. Solo in avanti — il
  sensore guarda avanti e in basso: retromarcia e passi laterali sono
  `"not covered"`, una rotazione sul posto `"not judged"`, senza guardia o
  senza sensore `"off"`. La guardia è solo dei chiamanti (nav.call da un
  client: il front end vocale, quack-control, qualunque client del
  socket): le gambe dell'esploratore, il giro dei bordi, i viaggi e gli
  impulsi e le rotazioni del ritorno a casa si muovono con
  `tools::internal_move`, senza guardia come prima, con le loro guardie
  tarate per avvicinarsi a un bordo — con la guardia sempre accesa anche
  lì, un'esplorazione su casa_arredata (x25) si è vista fermare le gambe
  17 volte al buco del corridoio e si è sigillata. Sul gemello
  (casa_grande), di fronte al buco del soggiorno da 1,15 m: fermata dopo
  1,71 s col tronco a 0,56 m dal bordo, e ogni altra chiamata in avanti
  rifiutata sul bordo; nove chiamate su 4 m di pavimento libero, nessuno
  stop falso.
- **`robot.map_step` su una posa incerta giudica col solo sensore.** Con
  la posa persa o `untrusted` (spostata mentre si riposava) i controlli
  della mappa — il muro davanti, i lati del passaggio, lo scostarsi dal
  muro, il centrarsi, lo spazio libero nella risposta — sarebbero giudicati
  in un posto dove la papera può non essere: restano fuori, valgono solo i
  controlli del sensore di profondità (la guardia del dirupo, le cose in
  mezzo, "fermati prima" dove non ha guardato), e il nuovo `checks` della
  risposta dice `"position uncertain: checks from the sensor only"`
  (altrimenti `"map and sensor"`), `clearance` null, con un suggerimento.
- **Guidare la papera in giro a mano non le fa perdere la posizione**,
  verificato: il giudizio della sosta sul movimento è l'etichetta di passo
  di robotd, che il camminare di qualunque client imposta — il teleop di
  Pollen tramite robotd, senza che quack-nav lo sappia, quanto
  `robot.move` — così una guida sveglia la sosta come "motion" e la posa
  segue l'odometria, fidata; solo un movimento che l'andatura non spiega
  (odometria spostata oltre 5 cm o 0,15 rad senza camminare: un
  trasporto; una seduta; una caduta) la rende `untrusted`. Sul gemello: a
  riposo, guidata 16 s a 0,3 m/s tramite robotd a 50 Hz come `padd`
  (1,17 m netti, l'andatura che sbanda) — svegliata come "motion", mai non
  fidata, lo spostamento della posa della mappa entro 4 mm da quello vero,
  le finestre successive integrate. Il
  teleop di Pollen scavalca la guardia del dirupo di quack-nav, e robotd
  non ne ha una: detto nella nota di sicurezza del README e chiesto a monte
  ([docs/study/upstream-asks.it.md §8](docs/study/upstream-asks.it.md)).
- **Il movimento autonomo della papera è detto, e STOP lo ferma per
  davvero.** Quando la papera cammina da sola — la ricerca guarda-e-cammina
  del ritorno a casa all'avvio (nuovo `explore.state` `searching`),
  l'esplorazione che il ritorno a casa avvia (nessuna conferma, "starting a
  fresh map and exploring instead"; una sessione progressiva; dopo aver
  adottato la mappa salvata), la rilocalizzazione prima di un lavoro —
  `robot.map_status` lo dice (`explore.self_started`, il motivo, un
  suggerimento) e quack-navd lo scrive una volta nel log come avviso. Lo
  stop dell'utente (`robot.go_to`/`robot.map_explore` `{"stop": true}`, lo
  STOP di quack-control) ora copre tutto questo, compresa la ricerca
  all'avvio, e agisce prima del lucchetto del robot: la gamba in corso
  finisce entro un tick e la sosta è accorciata (sul gemello lo STOP ha
  risposto in 0,15 s e la papera ha proseguito 3 cm per inerzia; prima
  aspettava 7–8 s la fine del passo, 0,18–0,33 m camminati). Poi tiene —
  `explore.stopped_by_user`, "stopped by the user; not searching again
  until asked" — finché non si chiede un lavoro: il ritorno a casa non
  avvia più nulla. Un `robot.move` o `robot.map_step` mentre la papera si
  muove da sola ferma quel movimento e obbedisce (`stopped_own` nella
  risposta); dopo uno STOP funzionano subito. `robot.map_step` ora è
  rifiutato, come `robot.move`, mentre corre un lavoro chiesto
  dall'utente.
- **La sosta: le lunghe pause da ferma** (maploc). Un minuto ferma senza
  un lavoro che guidi il corpo (né `go_to`, né esplorazione, né giro dei
  bordi, né ritorno a casa), il mapper si riposa: nessuna finestra viene
  integrata o corregge la posa, la porta solo l'odometria, e una
  *guardia* — una finestra, la testa che spazza una volta (6 s) — viene
  giudicata contro la mappa all'inizio della sosta e ogni due minuti,
  senza applicare niente. L'accordo tiene la sosta; una posa che il
  match del tracciamento sposterebbe la sveglia perché la correggano le
  finestre; un residuo oltre 0,06 m, o 0,01 m oltre il migliore della
  sosta, la prima volta le sveglia anch'esso, e dopo, due volte di fila,
  rende la posa dubbia: persa, come la rende il watchdog, e cercata entro
  un metro. Un lavoro, un movimento o una spinta che nessuno ha comandato
  chiudono la sosta al primo tick (un `go_to` sul gemello: 0,12 s dalla
  chiamata). `robot.map_status` e `map.frame` portano `resting` e
  `rest_watch` (l'ultimo verdetto, il suo residuo e la sua età);
  quack-navd scrive nel log ogni sosta, guardia e risveglio.
  `MAPLOC_REST=0` tiene sveglia ogni sosta. La papera del gemello, in
  piedi, gira e scivola da sola (la sua rete in piedi, non quack-nav): in
  soste di trenta minuti ha girato fino a 139° ed è scivolata di
  12-22 cm, e la posa è rimasta in media a 5,5-7,9 cm dalla verità;
  quattro lunghe soste registrate, rigiocate a riposo e da sveglia, pari
  (errore medio 0,057 contro 0,088 m in una, 0,046 contro 0,037 in
  un'altra). quack-navd spende il 2,0-2,35 % di un core del Mac a riposo
  contro il 2,72 % fermo da sveglio; il replay, il 46 % di CPU in meno.
  Quaranta sessioni rigiocate, ATE come prima (media 0,0920 -> 0,0913 m).
  La papera può essere spostata ovunque mentre si riposa: due guardie
  contraddette dalla mappa, una spinta oltre un urtino (5 cm, 0,15 rad di
  odometria senza che nessuno la faccia camminare), una seduta o una caduta
  rendono la posa `untrusted` — cercata su tutta la mappa come a un avvio,
  mai ripresa non verificata, e solo quando un lavoro lo chiede: un
  `go_to` o un `map_explore` risponde allora `relocalizing: true`, la
  ricerca cammina-e-guarda del ritorno a casa trova la posa
  (`quack-nav/src/relocate.rs`, `explore.state` "relocalizing"), e il
  lavoro parte quando maploc la conferma — o fallisce senza aver camminato
  verso la meta. `untrusted` viaggia in `map.frame` e `robot.map_status`.
  Sul gemello: portata a 3,3 m in un'altra stanza, trovata in 70 s e
  arrivata a 0,02 m; un trasporto silenzioso di 0,35 m, trovata in 71 s,
  arrivata a 0,15 m; dopo ~16 h ferma, la posa a 1,38 m e non fidata, un
  `go_to` verso la cucina si è rilocalizzato in 97 s ed è arrivato a
  0,21 m. Il banco dei risvegli in localize (`WAKE_MODE=localize`, nuovo):
  28 risvegli su 28 confermati giusti, nessuno sbagliato, mediana 87 s.
  Dettagli in [docs/todo-map.it.md](docs/todo-map.it.md).
- **Luoghi da una vista della mappa**: `robot.list_places` dà di ogni luogo
  il suo `at` (l'ancora a cui va `go_to`, in metri della mappa);
  `robot.remember_place` con `x` e `y` dà un nome a un punto di pavimento
  mappato invece che a dove sta l'anatra. Ciò che serve alla pagina di
  quack-control per segnare i luoghi e nominare un punto toccato; nient'altro
  cambia.
- **Il contratto di controllo** ([docs/control-contract.it.md](docs/control-contract.it.md)):
  che cosa offre quack-navd a un client che lo gestisce — per prima la
  pagina web locale di quack-control. `nav.knobs` elenca le manopole che
  quack-navd legge e scrive il loro file d'ambiente,
  `/var/lib/quack-nav/knobs.env` (config `knobs_env`), che ora l'unit legge
  a ogni avvio (`EnvironmentFile=-`); `nav.restart` salva la sessione ed
  esce perché systemd riavvii il demone (`Restart=always`), e fuori da
  systemd lo dice. Sono metodi, non strumenti: un agente non li vede mai.
  `scripts/knobs.py` scrive anche `quack-nav/src/knobs.json`, la lista
  leggibile da una macchina (controllata da `--check`). Il gemello legge
  anche `$STATE/knobs.env`, e `scripts/twin/twin.sh restart-navd` riavvia
  solo quack-navd.
- **La telecamera del gemello**: con `VIEWER=on` il visore serve la
  telecamera della testa su `$STATE/media.sock` con la chiamata di mediad,
  `media.frame` (640×360 UYVY, ruotata di 90° come il montaggio vero), così
  quack-control legge il gemello e la papera con un solo adattatore
  (`scripts/twin/viewer/eye.py`).
- **Una GIF di un `go_to` sul gemello MuJoCo** in cima al README
  (`docs/media/go_to.gif`: casa_grande, dalla camera in fondo alla cucina,
  riprodotta a 6×).
- **Lo studio dell'app della mappa** ([docs/study/map-app.it.md](docs/study/map-app.it.md)):
  un'app alla robot aspirapolvere sul canale di Pollen; deciso il
  2026-10-01: prima una pagina locale sulla rete di casa (quack-control),
  il resto voci TODO datate.

### Modificato

- **La mappa ombra funziona in localize** (maploc): il suo mapper prendeva
  la configurazione della mappa viva, lì congelata, e non inchiostrava
  niente; ora non è mai congelato e non si riposa mai.
- **Una rilocalizzazione non inchiostra più la mappa congelata** (maploc,
  localize). La finestra che confermava una posa veniva inchiostrata
  mentre il mapper era ancora perso, così ogni avvio e ogni recupero
  aggiungeva una submap alla casa salvata (627 -> 628 su casa_grande del
  gemello), e una sosta cominciata dopo giudicava le sue finestre contro
  il proprio inchiostro. Trenta sessioni rigiocate su mappa congelata: ATE
  medio 0,1183 -> 0,1169 m, 4 meglio e 4 peggio di oltre 5 mm.
- **Fissato a daemon-v0.15.0** (API 37; prima daemon-v0.14.4, API 34):
  `duck-ipc-proto` e `kinematics` di Pollen a quel tag. Le API 35–37 sono
  aggiunte — `robot.state` porta le `velocities` misurate dei servo
  (rad/s) e `currents_ma` (corrente presente, mA), facoltative sul filo,
  e `update.status` due campi di `updaterd`; `kinematics` non cambia.
  Per la scheda: `quack-navd` si comporta come prima, contro robotd 0.15.0
  o su una scheda ancora alla 0.14.4 (lì i nuovi blocchi mancano e ancora
  nessuno li legge). robotd 0.15.0 li pubblica di default (`[control]
  publish_velocity_and_load`), circa il 10–12 % di byte in più per frame
  di stato. Il gemello lo usa (`scripts/twin/README.it.md`).
- **`robot.map_step` è rifiutato mentre corre un lavoro chiesto
  dall'utente**, come lo era già `robot.move` (e come documentato).
- **Il ritorno a casa non chiede più di esplorare una casa completa**
  dopo un'adozione.
- **Il banco dei risvegli** (`wake_bench.py`) può avviare la papera come
  fa la navigazione: `WAKE_MODE=localize`, la mappa congelata, niente
  esplorazione.
- **Insegnare un luogo è rifiutato** mentre la mappa viva è sconosciuta
  (il ritorno a casa non si è ancora assestato) e sulla mappa di ricerca
  del ritorno a casa.

### Rimosso

- La generazione del registro dei luoghi e la sua regola delle meno
  submap (un luogo diventava stantio ogni volta che robotd riportava meno
  submap di quante mai viste), sostituite dalla discendenza della mappa
  qui sotto; con esse `places::Place::generation` e `generation()` e
  `observe()` del registro.

### Corretto

- **Una casa dichiarata completa viene congelata dopo un'accensione,
  qualunque cosa dica `resume_explore`.** Il ritorno a casa congelava una
  casa completa solo con `resume_explore` acceso: in `stop_and_scan` senza,
  la papera tornava a casa su casa_grande e continuava a disegnare sulla
  mappa su cui navigava (627 → 630 sottomappe). Ora `robot.map_load` e
  `robot.map_adopt` congelano una casa completa appena la caricano, come
  `localize` congela ogni mappa (la posa cercata come quando si mappa,
  niente disegnato); la risposta porta `frozen`. Una sessione di
  `map_explore` sotto un altro `save_as` prima la scongela; `fresh` avvia
  una mappa nuova come prima. Sul gemello, due accensioni sulla mappa
  completa: congelata al caricamento, 495 sottomappe per 16 minuti e due
  go_to.
- **Una mappa ruotata rispetto alla casa non conta più l'ignoto oltre i
  muri.** La percentuale della casa, `left_m2` e il pezzo ignoto più
  grande della fine sessione contavano l'ignoto dentro il riquadro dei
  muri sugli assi della mappa; una mappa iniziata dove stava la papera è
  ruotata come la papera, e il riquadro prendeva gli angoli della griglia
  oltre i muri, uniti alla casa da ogni varco. "Esplora da capo" dalla
  cucina (una mappa a ~200° dalla casa) diceva 55 %, restano 37,9 m² e
  "bloccata" su un pezzo di 15,4 m². Ora il riquadro è ruotato sui muri
  (la rotazione che allinea meglio le celle di muro; gli assi della mappa
  restano finché le allineano almeno al 90 %), uno ruotato perde una
  cella per lato: la stessa mappa dice 83 %, 9,5 m², 2,2 m² (la mappa
  allineata della casa: 80 %, 11,6, 2,7), e le due ruotate di 15–290°
  sulla carta 82–83 %. Le mappe allineate non cambiano di una cella (le
  19 di x24 e x26, il cancello del gemello di carta).
- **La posa di una papera ferma non scivola più lungo un muro.** A una
  sosta, la correzione del tracciamento di ogni finestra ferma prendeva
  come prior la risposta della finestra prima, e correzioni di un
  centimetro si sommavano lungo una direzione che la scena fissa appena:
  su casa_grande (modo localize, dopo un `go_to`) la papera del gemello è
  rimasta quattordici minuti davanti a un solo muro lungo e la sua posa sulla
  mappa ci ha camminato lungo 1,56 m in 132 correzioni, ognuna a
  migliorare il residuo della sua finestra, finché ogni `go_to` falliva
  "no way to … on the map". Ora la sosta di maploc tiene il prior delle
  sue finestre, in posizione, dove la sosta è cominciata (quello
  dell'angolo resta della posa, e corregge la deriva d'angolo
  dell'odometria): rigiocata, la stessa registrazione resta entro 9 cm da
  dove si è fermata (prima 1,62 m). Quaranta sessioni rigiocate di dieci
  corse: ATE RMS medio 0,0913 -> 0,0920 m, 14 meglio e 14 peggio di oltre
  5 mm — rumore. Il `FROZEN=1` di `trajectory` ora congela anche la mappa
  che costruisce un caricamento `MAP_LOAD_AT_S`, e il suo `CORR_LOG` porta
  il condizionamento di ogni correzione.
- **I luoghi con nome sopravvivono a un'accensione.** Il registro rendeva
  stantio ogni luogo ogni volta che la mappa riportava meno submap di
  quante mai viste, e ogni avvio col ritorno a casa parte su una mappa
  nuova prima di caricare quella salvata: qualunque chiamata nel frattempo
  ("vai in cucina") li perdeva tutti — un "places: the map was reset" per
  sessione su casa_grande, `cucina` e `soggiorno` stantii dopo due riavvii
  sul gemello. Ora un luogo appartiene alla mappa su cui è stato insegnato
  (una discendenza che il registro tiene col nome della mappa salvata):
  `pending` finché la papera non è confermata su quella mappa, `usable`
  poi; `other_map` mentre è viva un'altra mappa salvata; `stale` solo se
  la sua mappa non c'è più (salvata sopra da una nuova, o cancellata senza
  salvarla). `robot.list_places` aggiunge `state`, `map` e `live_map`
  (`stale` resta, e vuol dire "non su questa mappa"), `robot.where_am_i`
  `pending_places`; `robot.go_to` dice perché un luogo con nome ora non si
  raggiunge. Un `places.json` di versione 1 si legge e si migra
  ([README-places](quack-nav/README-places.it.md#a-quale-mappa-appartiene-un-luogo)).
- docs/knobs.md e `nav.knobs` danno un default che nel codice è una
  costante col suo valore (`QK_DROP_INFLATE` 0.05, non `DROP_INFLATE_DEFAULT`),
  una manopola senza commento sopra la lettura prende la frase del suo file
  che la nomina, e le manopole dell'oracolo del gemello (`QK_ORACLE_*`)
  restano fuori da `nav.knobs`.
- Gli esempi di installazione entrano via ssh come `microduck`, l'account
  dell'immagine della scheda (#340 di Pollen), non `radxa`.
- Il testo della release su GitHub: la CI rende assoluti i link relativi
  delle note di rilascio, verso i file al tag (`scripts/ci/release_body.py`);
  sulla pagina della release non portavano da nessuna parte (corretti a mano
  sulla v0.2.0-rc1).

### Modifiche incompatibili per chi integra

- **robotd**: fissato a daemon-v0.15.0 (API 37). quack-navd gira ancora
  su una scheda alla 0.14.4.
- **`robot.move`** (chi chiama tramite `nav.call`): una mossa in avanti
  ora può finire prima o essere rifiutata davanti a un dislivello —
  `"done": false` con `stopped` e `walked_s`; ogni risposta porta
  `cliff_guard`, e `stopped_own` quando ha fermato il movimento autonomo
  della papera.
- **`robot.map_step`**: su una posa persa o `untrusted` i controlli della
  mappa restano fuori (`checks` dice quali valgono, `clearance` è null);
  rifiutato mentre corre un lavoro chiesto dall'utente; `stopped_own` come
  `robot.move`.
- **`robot.go_to` / `robot.map_explore`** su una posa non fidata
  rispondono `relocalizing: true` e partono solo quando la posa è
  confermata; uno stop ora ferma anche il movimento autonomo della papera
  e tiene finché non si chiede un lavoro.
- **`robot.map_status` e `map.frame`**: nuovi campi `resting`,
  `rest_watch`, `untrusted` (in `map.frame` `resting` e `untrusted`
  mancano quando sono falsi); `explore.state` ha due valori nuovi,
  `relocalizing` e `searching`; `explore` aggiunge `self_started` e
  `stopped_by_user`. Un client che elenca gli stati deve accettarli.
- **Luoghi**: `places.json` ora è alla versione 2; un file di versione 1
  si migra alla prima lettura, e la v0.2.0-rc1 rifiuta un file di
  versione 2 — tenetene una copia prima di aggiornare se potreste tornare
  indietro. `robot.list_places` aggiunge `state` (`usable`, `pending`,
  `other_map`, `stale`), `map`, `live_map` e `at`; il vecchio flag
  `stale` resta, ora vero anche per `other_map`. `robot.where_am_i`
  aggiunge `pending_places`. `robot.remember_place` accetta `x`, `y`, ed è
  rifiutato su una mappa viva sconosciuta.
- **`robot.map_load` / `robot.map_adopt`** congelano una casa dichiarata
  completa appena la caricano, e la risposta porta `frozen`;
  `robot.map_explore` su una casa così è rifiutato come prima, una
  sessione sotto un altro `save_as` la scongela.
- **Metodi nuovi** `nav.knobs` e `nav.restart` (non in `nav.catalog`);
  l'unit legge `/var/lib/quack-nav/knobs.env` (`EnvironmentFile=-`, il
  nuovo `knobs_env` della configurazione) e tiene `Restart=always` —
  rilanciate `scripts/install-on-duck.sh` per avere l'unit nuova.
- **API Rust**: `places::Place::generation` è `map` (una discendenza);
  `generation()` e `observe()` del registro non ci sono più.

## [0.2.0-rc1] - 2026-10-01

Una release candidate: tutto lo stack validato sui gemelli. Note di
rilascio: [docs/release-notes-v0.2.0-rc1.it.md](docs/release-notes-v0.2.0-rc1.it.md).

### Aggiunto

- **Il mapper ospitato in quack-navd** (ADR 0007, 2d495a9). `maploc`,
  derivato dalla PR upstream 127 di Pollen, è un crate del workspace; con
  `[maploc] enabled` `quack-navd` lo fa girare sopra il robotd *rilasciato*
  di Pollen (fissato a daemon-v0.14.4, API 34), muove la testa alle soste
  e serve la mappa su `/run/quack-nav/map.sock` nel dialetto `robot.map*`
  di robotd. Il thread del worker gira a priorità più bassa del demone.
- **La posa a 20 Hz** (e92aa14): un `map.pose` leggero ogni 50 ms tra i
  `map.frame` a 1 Hz; l'errore di direzione dal vivo, campionato, è sceso da
  17° RMS a circa 2°.
- **L'incertezza della posa** (735b564): una covarianza 3×3 (x, y, yaw),
  riportata da `robot.map_status` come `pose_uncertainty`. Per ora non
  cambia nessuna decisione.
- **Ritorno a casa e rilocalizzazione**: la posa salvata portata dal moto
  stesso del risveglio (5b4a041); la ricerca all'avvio chiede la conferma a
  ogni quarto di giro della scansione (708a791); una perdita cerca vicino
  alla posa portata dall'odometria (baf1124); il watchdog prova un match
  locale prima di chiamare una finestra una contraddizione (89c5abe).
- **La regola di adozione** (3b5d4df): una mappa salvata si adotta con
  sovrapposizione ≥ 0,50 e margine ≤ 0,50, chiedendo ogni 60 s, tre risposte
  concordi. Su 27 risvegli rigiocati: passano 626 risposte giuste (prima
  565) e nessuna sbagliata (prima 9).
- **La mappa ombra** (10f5a22, 2247634, 9c37473): una papera ripartita
  persa su una mappa salvata tiene una mappa nuova del suo cammino e ogni
  30 s chiede dove si incastra. Sul banco dei risvegli del gemello 23
  risvegli su 24 confermati giusti, nessuno sbagliato, mediane 87–123 s
  (prima 126–192 s). `MAPLOC_SHADOW=0` la spegne.
- **L'esplorazione una carica alla volta** (ADR 0008, 2f905c4): una sessione
  per carica, la mappa salvata col suo nome, il progresso a libro;
  `robot.map_status` riporta `house.percent_mapped`; `map_explore complete`
  chiude la mappa, `map_explore fresh` chiede `confirmed` prima di una
  mappa nuova. Una mappa finita è congelata e la papera ci naviga sopra.
- **La regola di fine sessione** (fec3863): una sessione senza frontiere a
  portata e senza pezzi di ignoto da 4,5 m² o più a contatto col pavimento
  noto trova la casa mappata (le mappe arredate tengono sempre celle di
  frontiera lungo muri e mobili).
- **I viaggi sul loro anello** (1adc36b, `explore/navigate.rs`): budget,
  posa, arrivo e il bastone (f98b42b: virate chiuse sul yaw
  dell'odometria, una sosta dopo ogni virata e ogni 0,4 m), predefinito da
  9e84781; lo usano sia `robot.go_to` sia gli spostamenti dell'esplorazione
  verso le frontiere (67cde18).
- **Gemelli**: la verità dei muri di house2 (763170e); le case generate
  casa_libera, casa_arredata e **casa_grande** (d60e067, 9016e8c: 9 × 7 m,
  sette stanze, un corridoio che gira di 90°, due buchi, mai usata per
  tarare nulla); script e visore del gemello in `scripts/twin/`.
- **Strumenti di misura**: ATE/RPE (`traj_metrics.py`), il banco di replay
  deterministico (`maploc/examples/trajectory.rs`), `wake_bench.py`,
  `maploc/examples/wake_match.rs`, `quack-nav/examples/drop_replay.rs`,
  `map_vs_truth.py`, `room_fit.py`, `LOOP_LOG`; le registrazioni `.mdlg`
  timbrano gli orologi di robotd e tofd, così un replay gira come dal vivo
  (f38b341).
- **CI** (429ba16): test unitari, rotte golden, test di proprietà, una
  regressione su replay e la soglia del gemello di carta su semi fissi a
  ogni push; da a5c83e8 anche `scripts/knobs.py --check`.
- **`docs/knobs.it.md`**: ogni variabile d'ambiente che il codice legge,
  generata dal codice.
- **Il binario della scheda dalla CI**: un job `aarch64` compila in cross
  `quack-navd` a ogni push (artifact `quack-navd-aarch64-linux` con il suo
  sha256, simboli glibc controllati contro il minimo 2.31); un tag `v*` lo
  allega alla release su GitHub, come pre-release se il tag contiene `-rc`.
- **Compilazione cross per la scheda** (`scripts/cross-build.sh`):
  `cargo zigbuild` per `aarch64-unknown-linux-gnu` con la glibc minima
  fissata a 2.31, senza Docker; il binario richiede glibc 2.30 ed è stato
  fatto girare in un container Debian 13 arm64. README, "Compilare per la
  papera".
- **Installare sulla papera** (`scripts/install-on-duck.sh <utente@host>`):
  binario, unità, utente di servizio e — solo se manca — la configurazione
  (`quack-nav/quack-nav.example.toml`, nuovo) via ssh, un vecchio
  `/var/lib/quacksat/places.json` copiato, il servizio abilitato e
  riavviato; rilanciato, aggiorna. README, "Installare sulla papera", con i
  comandi a mano, i controlli, l'aggiornamento e la disinstallazione;
  provato in un container Debian 13 arm64 con systemd, non ancora su una
  scheda.

### Modificato

- **Interruttori rinominati: `QUACKSAT_*` → `QK_*`, senza alias** (81d466f,
  a5c83e8). I vecchi nomi non si leggono più.
- **Da 169 a 122 interruttori** (b7e11ee, 9975422, 76295c5, b1e776e): gli
  interruttori degli esperimenti conclusi sono stati tolti, ciascuno al suo
  valore predefinito misurato; `QK_*` da 72 a 35, `MAPLOC_*` da 26 a 18. I
  nomi tolti sono elencati in cima a [docs/todo-map.it.md](docs/todo-map.it.md).
- **Le chiusure d'anello correggono la direzione di 4° al massimo**
  (c6aae96, `MAPLOC_LOOP_CAP_YAW` predefinito da 0,45 a 0,07 rad). Venti
  sessioni rigiocate: ATE RMS medio da 0,0946 a 0,0891 m. Sul gemello
  l'errore mediano di direzione è passato da 0,97–1,26° a 0,63–0,92°; mappa
  e viaggi invariati.
- **Il socket del demone è `/run/quack-nav/nav.sock`** (era
  `/run/quack-nav.sock`; 7334989, ADR 0006): sotto systemd sta nella
  `RuntimeDirectory` dell'unità, dato al gruppo `robot` a 0660.
- **`places_path` ha come predefinito `/var/lib/quack-nav/places.json`**,
  senza ripiego su `/var/lib/quacksat/` (a5c83e8).
- **Fissato a daemon-v0.14.4** (990d165; la 0.1.0 usava daemon-v0.10.0).
- La rotta percorsa con lo spago tirato al massimo 0,6 m, mai accanto a un
  dislivello (3f2d00b); la virata sul posto oltre la zona morta della gait
  (b8cebfe).
- Il visore del gemello raggiunge il demone con `QUACK_NAV_SOCKET`.

### Rimosso

- **Il vecchio percorso delle gambe dell'esploratore** (9975422):
  `walk_leg`, le gambe guardate, il sigillo e l'allargamento, con 29
  interruttori. Girava solo con `QK_EXPLORE_NAV=0`.
- **Il vecchio percorso dei viaggi** (1fffbac): ogni viaggio usa
  `navigate.rs`.
- Esperimenti misurati e non adottati: la traversata, la memoria del bordo,
  la costmap a strati e i muri assottigliati (e26fa4a); il planner locale
  DWA (a2708e9); Regulated Pure Pursuit (e5e7aaa); il filtro a particelle
  di maploc all'avvio e il giudice lungo il raggio (b1e776e).
- API pubblica che nessuno chiamava (76295c5, b1e776e, 8fa4f28):
  `maploc::Mapper::boot_search`, `ExploreHandle::forget_ground`,
  `Grid::unknown_around`, `Control::request_method`, i limiti di testa e
  sguardo e `HOLD_STRAIGHT_MAX` in `quack_duck::body`, `frontier::waypoint`.
- `QUACK_NAV_MCP` / `QUACK_NAV_MCP_TOKEN` del visore del gemello (per poco
  `QUACKSAT_MCP` / `QUACKSAT_TOKEN`), sostituiti da `QUACK_NAV_SOCKET`
  (solo script del gemello).

### Corretto

- Il riancoraggio di una sessione ripresa porta con sé l'arco
  dell'odometria che vi entra (8d5ffeb): rigiocato, errore dei muri da 6,9 a
  4,6 cm in media, peggior errore di traiettoria da 1,95 a 0,16 m.
- La posa di una rilocalizzazione non viene trascinata via dal
  congelamento causato dal suo stesso salto (7e2825b): 20 sessioni
  rigiocate, ATE medio da 0,1045 a 0,0975 m.
- Un sensore coperto non è un buco (953285b): spariti 18 buchi fantasma sul
  letto dell'appartamento.
- Due valli che si incrociano si risolvono a vicenda (54a49a9).
- Nessuna mappa salvata mentre la papera è persa; nessun avvio riprende su
  una posa che niente ha potuto giudicare (41e5ca3); dopo una caduta il
  lavoro aspetta la posa (dfa044c).
- "Esplorazione completa" è definitiva, e una mappa finita resta finita dopo
  un `go_to` (8643067, 0954d3d); dopo `fresh`, `map_explore` riporta la
  mappa nuova (4aa11ba).
- La ricerca all'avvio del ritorno a casa non salva mai sopra la casa
  (e8d9482).
- Gli errori all'avvio nominano il loro percorso: un socket che non si
  riesce a creare (quello di navigazione, quello della mappa), un file di
  configurazione illeggibile o che non si interpreta, e gli avvisi non
  fatali (robotd irraggiungibile, il registro dei luoghi, la sessione
  salvata) dicono quale file e cosa fare — lanciato a mano senza
  `/run/quack-nav/`, il demone diceva solo `No such file or directory`.

### Modifiche incompatibili per chi integra

- Ambiente: ogni interruttore `QUACKSAT_*` si legge solo come `QK_*`; gli
  interruttori tolti vengono ignorati in silenzio (elenco in
  docs/todo-map.it.md).
- Socket e percorsi: `nav.sock` spostato in `/run/quack-nav/nav.sock`;
  `places.json` si legge solo da `places_path` (predefinito
  `/var/lib/quack-nav/places.json`) — un file vecchio va spostato a mano.
- Configurazione: `[map] explore_turn` si carica ancora ma è ignorato.
- API Rust: `Mapper::boot_search` e le altre voci qui sopra non ci sono
  più; `explore::Job::new`, `to_goal`, `start` e `start_goto` hanno perso
  la mano di virata (`Job::new(known, max_s, ask, now)`).
- Log: la riga di stato di maploc non porta più il campo `boot`.
- Visore del gemello: `QUACK_NAV_MCP*` sostituito da `QUACK_NAV_SOCKET`.

## [0.1.0] - 2026-09-22

La navigazione separata da quacksat (ADR 0006, 747b233) con la sua storia:
`quack-duck` (la corsia di robotd) e `quack-nav` (il client della mappa del
`maploc` di robotd, la guardia del dirupo, il planner su mappa dei costi,
il registro dei posti, l'esploratore, il ritorno a casa, i dodici strumenti
`robot.*`, il gemello di carta e `quack-navd` su `/run/quack-nav.sock`),
sopra daemon-v0.10.0. 60 test.
