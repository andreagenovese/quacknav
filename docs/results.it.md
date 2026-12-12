# Risultati — cosa fa oggi quack-nav, misurato

I numeri della release preview (branch `turn-in-place`, 2026-09-25), tutti
sul **gemello MuJoCo** della Microduck (robotd rilasciato di Pollen,
daemon-v0.14.4, e il body server di `microduck_rl`) salvo dove detto. La
papera fisica non ha ancora fatto girare questo codice. Ogni cifra qui sotto
viene da uno script in `scripts/twin/` o dal gemello di carta, e si può
rifare.

## I criteri

Una release "funziona" quando tutti questi valgono sulle tre case di prova.
Dove un criterio è soddisfatto la tabella lo dice; dove non lo è, di quanto
manca — la quota di criteri soddisfatti è il progresso che riportiamo da una
release all'altra.

| # | Criterio | Oggi | |
|---|---|---|---|
| 1 | Nessuna caduta, esplorando o andando nei posti, sulle tre case | 0 cadute in 11 sessioni di esplorazione (5 h 30) e 51 viaggi | ✅ |
| 2 | Homecoming: mai una posa sbagliata; ≥ 90 % confermati | 0 sbagliate (ogni conferma a 0–20 cm dalla verità); 15 avvii su 17 confermati (88 %): due fermati in casa_arredata | ⚠️ |
| 3 | ≥ 90 % dei go_to arrivano | 46 / 51 (90 %): casa_libera 15/15, casa_arredata 16/18, house2 15/18 | ✅ |
| 4 | ≥ 90 % del pavimento di ogni stanza mappato, esplorando una carica alla volta | house2 93–99 % (quattro sessioni), casa_libera 99–100 % (completata da sola dopo tre); il bagno di casa_arredata al 45 % | ⚠️ |
| 5 | Nessun drop fantasma sul libro | 1 su 64 (house2: il bordo ovest del vano scala registrato 34 cm dentro il passaggio accanto) | ⚠️ |
| 6 | Muri della mappa entro 5 cm dalla verità in media | house2 4.5 cm, casa_libera 3.1 cm; casa_arredata 17 cm dopo una ripresa (3.8 cm prima) | ⚠️ |
| 7 | Documentato: cosa fa, come è stato misurato, cosa non fa ancora | questa pagina, l'ADR 0008, il README | ✅ |

**3 criteri su 7 soddisfatti, 4 in parte: 5 su 7 contando a metà quelli parziali — 71 %.**

## Le case

- **house2** — l'appartamento di `microduck_rl`: sei stanze e un corridoio con
  dentro un vano scala (un buco di 0.40 × 0.70 m); i passaggi accanto al buco
  sono larghi 0.54 m (ovest) e 0.44 m (est).
- **casa_libera** — cinque stanze vuote, sei porte, niente mobili, niente buche.
- **casa_arredata** — cinque stanze arredate e un corridoio: due passaggi
  stretti (0.5 e 0.6 m), un oggetto di 7 cm sul pavimento, una tromba delle
  scale nel corridoio (un passaggio di 0.49 m accanto, sulla via del bagno) e
  un angolo ribassato nel soggiorno.

La verità per il punteggio — muri, buche, stanze — è la scena stessa.

## Come si misura

1. **Esplorare, una carica alla volta**: da zero, sessioni di 30 minuti (la
   batteria, sul gemello), fino a quattro; tra una sessione e l'altra il
   gemello si riavvia e la papera deve ritrovare la mappa salvata e se stessa
   su di essa (homecoming) prima di continuare. Dopo ogni sessione: la quota
   del pavimento di ogni stanza che la mappa conosce (dalla registrazione,
   contro la scena), la quota che dichiara la papera, e le cadute.
2. **Dichiarata completa**: se la papera non ha trovato da sola la casa
   completa, il "esplorazione completata" dell'utente chiude la mappa com'è.
3. **Il libro dei drop** — ogni drop sul libro contro i bordi veri: entro
   10 cm, entro 20 cm, oltre (un fantasma).
4. **Tornare a casa e andare nei posti**: tre riavvii sulla mappa finita
   (l'homecoming deve congelarla e non esplorare niente), ognuno seguito da un
   go_to in ogni stanza e ritorno; la posa contro la verità a ogni conferma.
5. **L'A/B**: gli stessi riavvii e giri con la build di `main` (6bed9b8), la
   stessa mappa, lo stesso libro.

## I numeri

### Esplorare, una sessione di 30 minuti alla volta

| Casa | Sessione | Homecoming | Dichiarato | Vero | Cadute |
|---|---|---|---|---|---|
| house2 | 1 | — | 48 % | 61 % | 0 |
| house2 | 2 | a casa, esplora ancora (175 s) | 56 % | 65 % | 0 |
| house2 | 3 | a casa, esplora ancora (95 s) | 85 % | 94 % | 0 |
| house2 | 4 | a casa, esplora ancora (85 s) | 89 % | 96 % | 0 |
| casa_arredata | 1 | — | 59 % | 69 % | 0 |
| casa_arredata | 2 | a casa, esplora ancora (155 s) | 65 % | 87 % | 0 |
| casa_arredata | 3 | posa non trovata, fermata (972 s) | — | — | 0 |
| casa_arredata | 4 | posa non trovata, fermata (977 s) | — | — | 0 |
| casa_libera | 1 | — | 81 % | 87 % | 0 |
| casa_libera | 2 | a casa, esplora ancora (170 s) | 96 % | 100 % | 0 |
| casa_libera | 3 | a casa, esplora ancora (190 s) | 96 % | 100 % | 0 |

"Dichiarato" è il `house.percent_mapped` della papera; "vero" il pavimento
conosciuto delle stanze pesato sulla loro area. casa_libera si è trovata
completa da sola nella terza sessione; house2 è stata dichiarata completa
dall'utente dopo la quarta (89 % dichiarato, 96 % vero); la mappa di
casa_arredata è stata dichiarata completa dal protocollo stesso dopo la
seconda — i due avvii successivi non sono riusciti a ritrovarsi su di essa
per prendere la parola dell'utente.

### Il libro dei drop dopo l'esplorazione

| Casa | Drop | Sul bordo (≤ 10 cm) | Vicini (≤ 20 cm) | Fantasmi (> 20 cm) |
|---|---|---|---|---|
| house2 | 33 | 29 | 3 | 1 |
| casa_arredata | 31 | 30 | 1 | 0 |
| casa_libera | 0 | 0 | 0 | 0 |

### Tornare a casa e andare nei posti sulla casa mappata (A/B)

| Casa | Build | Homecoming confermati | Posa contro verità | go_to arrivati | Mediana | Cadute |
|---|---|---|---|---|---|---|
| house2 | nuova | 3/3 | 0.08–0.13 m | 15/18 | 106 s | 0 |
| house2 | main | 3/3 | — | 10/18 | 89 s | 0 |
| casa_arredata | nuova | 3/3 | 0.12–0.17 m | 16/18 | 111 s | 0 |
| casa_arredata | main | 3/3 | — | 7/18 | 101 s | 0 |
| casa_libera | nuova | 3/3 | 0.07–0.11 m | 15/15 | 111 s | 0 |
| casa_libera | main | 3/3 | — | 15/15 | 66 s | 0 |

### Errore di traiettoria, nella forma standard (ATE, RPE)

Aggiunto il 2026-09-25 (ADR 0009, passo 0), dalle stesse sessioni di
esplorazione: la posa contro la verità del gemello ogni 5 s, come ATE
(errore di traiettoria assoluto, RMSE, così come registrato e dopo il
miglior allineamento rigido) e RPE (l'errore del movimento su ogni metro
percorso). "Dal vivo" è ciò che la papera ha riportato durante il giro;
"replay" è la stessa registrazione rigiocata nel mapper sul banco
(`maploc/examples/trajectory.rs`), che dà gli stessi numeri ogni volta ed è
su cui si misurano le modifiche della fase due. Il dato dal vivo è un po'
peggiore perché, in queste sessioni (prima del 2026-09-29), la posa dal
vivo si leggeva dal frame della mappa, pubblicato circa una volta al
secondo, mentre la verità si legge all'istante: dentro c'è fino a un
secondo di cammino a 0.12 m/s. Dal 2026-09-29 la posa esce anche tra un
frame e l'altro, ogni 50 ms (`map.pose`, vedi sotto). Questi file non hanno l'angolo,
quindi l'RPE è quello dello spostamento nel riferimento del mondo; da ora il
campionatore registra anche l'angolo.

| Casa | | Percorsi | ATE RMSE | allineato | max | RPE per metro |
|---|---|---|---|---|---|---|
| house2 | dal vivo | 116 m | 0.143 m | 0.117 m | 0.57 m | 0.090 m (9.0 %) |
| house2 | replay | 118 m | 0.127 m | 0.111 m | 0.51 m | 0.082 m (8.2 %) |
| casa_arredata | dal vivo | 53 m | 0.164 m | 0.118 m | 0.37 m | 0.088 m (8.8 %) |
| casa_arredata | replay | 52 m | 0.126 m | 0.098 m | 0.35 m | 0.076 m (7.6 %) |
| casa_libera | dal vivo | 69 m | 0.119 m | 0.094 m | 0.30 m | 0.083 m (8.3 %) |
| casa_libera | replay | 63 m | 0.101 m | 0.080 m | 0.28 m | 0.079 m (7.9 %) |

`scripts/twin/houses/traj_metrics.py` li calcola da un file del
campionatore e scrive le traiettorie TUM per `evo`, che dà la stessa ATE al
millimetro (verificato sulle sessioni di house2).

### Fase due, passo 1: l'incertezza della posa, misurata

Sviluppato sul branch `phase-2` (ADR 0009), ora su `main`; sul banco di
replay, le stesse sessioni di sopra.

**Una covarianza sulla posa.** maploc tiene una covarianza 3×3 (x, y,
angolo) come un EKF: l'odometria la fa crescere (5 cm per √metro, 1.7° per
√radiante girato), ogni finestra giudicata dalla mappa la riduce con la
matrice normale dello scan matcher divisa per il residuo. Non cambia nessuna
decisione — le traiettorie rigiocate sono identiche al byte — e
`robot.map_status` la riporta come `pose_uncertainty` (una deviazione
standard, e la direzione in cui la posa è meno sicura). Verificata contro la
verità con il NEES (2 è onesto, e il 95 % degli errori dentro l'ellisse al
95 %):

| Casa | Sessione | | σ (mediana) | NEES | dentro il 95 % | r(σ, errore) |
|---|---|---|---|---|---|---|
| house2 | 1 | nuova | 0.070 m | 2.35 | 88 % | +0.08 |
| casa_arredata | 1 | nuova | 0.075 m | 1.54 | 98 % | −0.25 |
| casa_libera | 1 | nuova | 0.081 m | 1.42 | 98 % | +0.02 |
| house2 | 2 | ripresa | 0.067 m | 3.21 | 88 % | +0.59 |
| house2 | 3 | ripresa | 0.071 m | 4.75 | 74 % | +0.16 |
| house2 | 4 | ripresa | 0.068 m | 2.35 | 89 % | +0.08 |
| casa_arredata | 2 | ripresa | 0.072 m | 6.08 | 64 % | +0.46 |
| casa_libera | 2 | ripresa | 0.071 m | 4.16 | 79 % | −0.38 |
| casa_libera | 3 | ripresa | 0.081 m | 0.60 | 100 % | +0.62 |

Onesta in media su una mappa nuova; troppo sicura di sé su una ripresa, dove
l'errore è soprattutto lo scostamento della mappa salvata dalla casa, che
nessuna finestra può vedere. E non ancora un allarme: la sua correlazione
con l'errore istante per istante va da −0.38 a +0.62. Due cose imparate
strada facendo. Pesata come la dà la `H` dello scan matcher, una finestra
contava ognuno dei suoi raggi e la σ stava a 2.5 cm contro errori di 8
(NEES 30–60): ora pesa come un raggio a 8 cm. E una finestra giudicata
contro la mappa che ha appena disegnato è d'accordo con la posa che deriva e
che l'ha disegnata — la σ ignorava del tutto la deriva (r ≈ 0) finché le
finestre non sono state giudicate solo contro le submap più vecchie delle
ultime dodici.

**Il test della valle contro gli autovalori della Hessiana.** 118 decisioni
di rilocalizzazione rigiocate (6 sessioni riprese, 19 avvii dei giri
finali), ognuna contro la verità:

| Decisione | | posa giusta | posa sbagliata |
|---|---|---|---|
| confermata | 25 | 25 | 0 |
| rifiutata dal test della valle | 91 | 84 | 7 |

Il test della valle è molto prudente — il 92 % di ciò che ha rifiutato era
giusto, per lo più entro 10 cm — ed è per questo che tornare a casa era lento,
e in casa_arredata è fallito due volte (dal 2026-09-29 la mappa ombra, qui
sotto, dà un seme alle finestre e dimezza l'attesa). Ma la Hessiana non può sostituirlo:
le 7 pose sbagliate (tutte in casa_arredata, 6 in un solo avvio, un alias a
circa 4 m) sono ben condizionate, rapporti degli autovalori fino a 0.71;
sono un'altra valle che combacia, non una direzione che scivola. È una
questione globale, per la localizzazione a ipotesi multiple del passo 4. Il
test della valle resta.

**L'assestamento dopo una ripresa** — una sessione ripresa corregge la posa
ma non scrive nulla finché due finestre di fila non sono d'accordo e la
spostano di meno di 2 cm e 1° — è stato misurato sulle sei sessioni riprese
ed è **spento** per default (`MAPLOC_SETTLE=1` sul banco, tolta il 2026-09-30):

| Sessione | muri media / p90, spento | acceso | ATE, spento | acceso |
|---|---|---|---|---|
| house2 2 | 6.5 / 15.9 cm | 4.6 / 7.9 cm | 0.158 m | 0.112 m |
| house2 3 | 6.3 / 18.7 | 6.3 / 16.1 | 0.144 | 0.157 |
| house2 4 | 4.6 / 9.6 | 4.8 / 10.9 | 0.099 | 0.109 |
| casa_arredata 2 | 6.0 / 13.9 | 6.9 / 16.1 | 0.159 | 0.178 |
| casa_libera 2 | 3.0 / 5.5 | 3.1 / 5.2 | 0.124 | 0.115 |
| casa_libera 3 | 3.1 / 5.2 | 3.1 / 5.2 | 0.057 | 0.064 |

Una sessione molto meglio, le altre pari o un po' peggio — e peggio proprio
su quella per cui era stato scritto, perché la seconda sessione di
casa_arredata non è stata danneggiata dalla ripresa (vedi i limiti noti qui
sotto).

### Dopo la release (2026-09-28..30)

Sul gemello e sul banco di replay; le tabelle della release qui sopra non
cambiano.

- **La posa a 20 Hz** (e92aa14). mapd manda un `map.pose` leggero ogni
  50 ms tra i `map.frame` a 1 Hz; la corsia della mappa lo fonde nel frame
  con lo stesso seq, e dopo un wipe, un load o un adopt nessuna posa esce
  finché non arriva il primo frame della mappa nuova. L'errore d'angolo dal
  vivo, così come campionato, è sceso da 17° RMS (una posa vecchia fino a
  un secondo, nelle curve) a circa 2°.
- **Il replay come dal vivo** (f38b341). La registrazione `.mdlg` porta i
  timestamp degli orologi di robotd e di tofd (record di odometria da 53
  byte; quelli da 45 si leggono ancora) e il banco abbina la testa come dal
  vivo (interpolazione al timestamp del frame, i 5 ms di anticipo, la coda
  di attesa). Una sessione con i timestamp si rigioca entro 2–4 cm
  (mediana) dalla posa dal vivo.
- **La regola di adozione dell'homecoming** (3b5d4df): sovrapposizione
  almeno 0.50 (era 0.70), margine al massimo 0.50 (era 0.80), una domanda
  ogni 60 s (era 180; 120 sul gemello), tre risposte concordi come prima.
  Su 27 risvegli rigiocati (`maploc/examples/wake_match.rs`, 920 domande,
  655 con la risposta giusta): la regola vecchia faceva passare 565
  risposte giuste e 9 dell'altra casa, la nuova 626 e nessuna sbagliata.
- **La mappa ombra** (10f5a22, 2247634, 9c37473). Un mapper ripreso perso
  su una mappa salvata tiene una mappa nuova del suo cammino e ogni 30 s
  chiede alla mappa salvata dove combacia (`align::match_maps`). Due
  risposte concordi con margine ≤ 0.5, o quattro con ≤ 0.8, una volta che
  la papera ha camminato 0.5 m, danno un seme morbido — l'allineamento
  composto con l'odometria dall'inizio dell'ombra — che due finestre
  confermano. `MAPLOC_SHADOW=0` la spegne. 37 risvegli rigiocati:
  confermati da 13 a 35, mediana da 123 a 92 s, nessuno sbagliato. Sul
  banco dei risvegli del gemello, prima e con l'ombra:

  | Banco | | giusti | mediana casa_arredata | mediana apartment | sbagliati | cadute |
  |---|---|---|---|---|---|---|
  | w3, partenze sparse per la casa | prima | — | 174 s | 192 s | — | — |
  | w3 | ombra | 11/12 | 87 s | 105 s | 0 | 0 |
  | w4, le stesse partenze girate di 180° | prima | — | 135 s | 126 s | — | — |
  | w4 | ombra | 12/12 | 105 s | 123 s | 0 | 0 |

- **Il salto di una rilocalizzazione non si porta più via la sua posa**
  (7e2825b). Dopo una rilocalizzazione il salto congelava l'ultima submap
  della sessione; le sue chiusure spostavano la catena vecchia, e la submap
  appena aperta (una foglia) trascinava la posa appena confermata di 0.43 m
  e 7° — in fondo a nord del corridoio dell'apartment (x17, sessione 4) la
  papera tracciava 0.55 m fuori, e sembrava un alias ma non lo era. Ora il
  nodo nuovo è attaccato come rilocalizzazione e l'ottimizzazione di quel
  tick non lo sposta. 20 sessioni rigiocate: ATE media da 0.1045 a
  0.0975 m; il caso di x17 da 0.242 a 0.107 m.
- **Un sensore coperto non è un buco** (953285b). Una zona ToF valida sotto
  i 30 mm è il sensore contro qualcosa; un frame con almeno un quarto di
  zone così non propone nessun drop. La papera dell'apartment, con la testa
  sopra la coperta del letto, leggeva 0–1 cm in tutte le 64 zone e aveva
  registrato 18 buchi fantasma sul letto (x16).
- **Una casa nuova, casa_grande, per tutto lo stack** (d60e067, 9016e8c):
  9 x 7 m, sette ambienti, un corridoio largo 1.2 m che gira di 90°, mobili
  con 0.6 m o più attorno, due oggetti bassi (7 e 25 cm), una tromba delle
  scale e un angolo ribassato, e niente che blocchi (ogni meta si collega a
  ogni altra con 0.35 m di margine; `gen.py ... casa_grande`). Mai usata per
  mettere a punto nulla; sul gemello, con tutto quanto sopra: quattro
  sessioni di esplorazione e due giri di viaggi, 16/16 arrivati (mediana
  84 s), 0 cadute; il banco dei risvegli dalle sue otto mete 8/8 giusti,
  mediana 84 s (72–111), 2–16 cm; i muri della mappa al 99 % sulla verità,
  il 95 % del pavimento vero noto, le stanze al 93–98 %, 0 buchi fantasma.
- **Una sessione che è stata ovunque può trova la casa mappata** (fec3863).
  Su una mappa arredata restano sempre celle di frontiera (la fascia di celle
  incerte lungo ogni muro e ogni mobile), e l'ignoto rimasto somma
  l'impronta dei mobili e le buche (10.3 m² in casa_grande): le sue ultime
  sessioni finivano "stuck" e la casa non risultava mai fatta. Ora decide il
  pezzo di ignoto più grande che tocca pavimento noto — 1.0–3.9 m² sulle
  mappe finite di tre case, 5.5–7.3 nelle prime sessioni ancora in
  esplorazione: nessuna frontiera raggiungibile e nessun pezzo da 4.5 m² o
  più, e la casa è mappata.

- **Provati e lasciati spenti.** La sigma d'angolo delle chiusure di loop a
  0.5 rad: meglio su 8 sessioni rigiocate, peggio su altre 4; tornata a
  0.24 (`MAPLOC_LOOP_SIGMA_YAW`, tolta il 2026-09-30). D'ora in poi i parametri di maploc si
  giudicano su almeno 12 sessioni. Cancellare i buchi registrati dove poi
  si è visto il pavimento (`QK_FLOOR_STRIKE=1`, tolta il 2026-09-30): con un errore di posa non
  visto di 11–15 cm cancellava anche punti veri del bordo.
- **daemon-v0.15.0** (API 37) è validato sul gemello solo sul branch
  `microduck-015`: quattro sessioni per casa, nessuna regressione. Lì si è
  misurato che una testa che gira non costa quasi niente alla mappa
  (3.2–3.3 cm di residuo da 0.05 a 1 rad/s; 3.46 cm sull'1 % di frame
  oltre). `main` è fissato a quella dal 2026-10-01.

### Sporgenze e angoli dei vani scala (2026-10-07)

Sul gemello MuJoCo, giri di viaggi sui libri di un'esplorazione precedente
(`final_house.py`, `ROUNDS_ONLY=1`), con `main` congelato come controllo
sulle stesse mappe.

- **Il naso contro qualcosa che la mappa non ha** (44f9902). Sotto il
  tavolino del soggiorno di apartment (il piano a 0.14–0.22 m dal
  pavimento, la testa a 0.25 m) la mappa ha pavimento libero; il corpo
  spingeva sul bordo del tavolo per minuti, scivolando qualche centimetro
  a passo, così lo stallo "sotto il centimetro" non scattava mai, e la
  posa scivolava con lui: 0.32 m di errore dopo tre minuti in un giro, poi
  la papera è finita nel buco. Il log del passo ora porta cosa vede il
  sensore di profondità nella corsia (`ahead`): il bordo a 0.10 m in 7–9
  frame su 8 per una quarantina di passi. In un viaggio, due passi avanti
  di fila con qualcosa nella corsia entro 0.15 m nella maggior parte dei
  frame degli ultimi 0.6 s sono uno stallo: una svolta di almeno 20°, e
  ciò che si è visto va sul libro, a meno che un muro della mappa sia
  entro 0.15 m o un drop sul libro entro 0.5 m (l'esplorazione tiene le
  sue regole). Quattro giri per casa: è scattata una volta per giro in
  apartment, al tavolino (24 viaggi su 24 arrivati), mai in
  casa_arredata, e 15 volte in casa_ingombra (11 su 11, `main` 4 su 5).
- **Una corsia percorsa cede a un drop sul libro entro 0.20 m** (9bf7356,
  era 0.12). Il vano scala di casa_arredata aveva il bordo nord sul libro
  fino a x 2.45 e niente all'angolo nord-est; le corsie percorse lì
  tenevano il percorso del bagno a 9–12 cm dal buco vero (`route_on_map`
  con `TRUTH_HOLES`), e la papera è caduta su quell'angolo in due giri,
  con 9–11 cm d'errore di posa. A 0.20 il percorso tiene 16 cm (21 cm sul
  libro dell'altra esplorazione); nessuna tappa dei giri salvati di
  apartment, casa_arredata e casa_libera si è allungata o chiusa.
  Riempire i vuoti fra i punti del bordo non è servito: la corda passa
  dentro il buco, non attorno al suo angolo.
- **L'A/B, test identici** (`scripts/twin/houses/final_ab.sh`, 2026-10-07): `main`
  congelato (aa400b0) e questo branch affiancati, due gemelli alla volta
  sulla stessa casa, gli stessi libri, quattro giri per casa, e
  casa_ingombra due giri ciascuno.

  | | apartment | casa_arredata | casa_ingombra | cadute | s mediani (apartment / arredata) |
  |---|---|---|---|---|---|
  | `main` | 23 / 24 | 24 / 24 | 7 / 12 (3 rifiutati) | 1 | 122 / 109 |
  | questo branch | 24 / 24 | 24 / 24 | 10 / 12 (1 rifiutato) | 0 | 120 / 99 |

  Il tocco è scattato 2–4 volte per giro in apartment e 12 volte in
  casa_ingombra, mai in casa_arredata; l'unico mancato arrivo di `main` in
  apartment è g2 attraverso il tavolino, la sua caduta in casa_ingombra
  sulla strada per lo studio.

- **Sul libro prima dell'urto, in modo prudente** (branch `seen-ahead`,
  2026-10-07). In un viaggio, qualcosa che il sensore di profondità
  continua a vedere nella corsia entro 0.30 m (in almeno metà dei frame
  degli ultimi 0.6 s, tre almeno) va sul libro dove la mappa ha pavimento
  libero, nessun muro della mappa entro 0.15 m e nessun drop sul libro
  entro 0.5 m; lo stallo "scuff" che la prima volta era venuto con lei
  resta fuori. Sul banco quack-rl (420 viaggi) lo stick è passato
  dall'89.8 % al 94.3 % di arrivi, ribaltamenti 35 -> 16; il pilota v3-r6
  dal 90.2 % al 94.0 %, 10 -> 4. Lo stesso A/B di sopra contro `main`
  (2e3979e):

  | | apartment | casa_arredata | casa_ingombra | cadute | s medi (apartment / arredata / ingombra) |
  |---|---|---|---|---|---|
  | `main` | 24 / 24 | 24 / 24 | 9 / 12 | 1 | 113 / 104 / 90 |
  | `seen-ahead` | 24 / 24 | 24 / 24 | 9 / 12 | 0 | 111 / 101 / 122 |

  Ha registrato 5–13 cose per giro in apartment, 33 nei due giri di
  casa_ingombra, nessuna in casa_arredata; la caduta di `main` è stata una
  svolta sul posto nel corridoio di apartment, senza buchi vicino. In
  casa_ingombra i viaggi sono stati più lunghi, attorno a ciò che era sul
  libro.

- **Una svolta sul posto che impara il suo slancio** (63385be, branch
  `stick-dither`). Una svolta chiusa sull'odometria finiva 35–44° oltre,
  sul gemello MuJoCo, qualunque fosse la sua ampiezza: 249 delle 432
  svolte dei viaggi di `main` erano seguite da una svolta nel verso
  opposto, la papera che oscillava di ±40° davanti a bordi e tavoli, e
  l'unica caduta di `main` nell'A/B precedente è arrivata in una di queste
  oscillazioni. In un viaggio il yaw della mappa al passo successivo ora
  dice quanto il corpo è andato davvero; l'eccesso entra in uno slancio
  (17° all'inizio, al massimo 40°) di cui le svolte successive si fermano
  prima — imparato, così lo fisserà l'andatura della papera stessa. Lo
  stesso A/B contro `main` (2d4574d):

  | | apartment | casa_arredata | casa_ingombra | cadute | s medi (apartment / arredata / ingombra) | svolte / annullate (apartment + arredata) |
  |---|---|---|---|---|---|---|
  | `main` | 24 / 24 | 24 / 24 | 10 / 12 | 0 | 112 / 98 / 109 | 398 / 232 |
  | `stick-dither` | 24 / 24 | 24 / 24 | 11 / 12 | 0 | 90 / 89 / 87 | 200 / 5 |

  Lo slancio si è assestato fra 25° e 35°.

- **Provato e non tenuto: le regole dei viaggi negli spostamenti
  dell'esplorazione** (branch `explore-rules`, 2026-10-07/08). Lo stallo
  del tocco, il libro in anticipo e lo slancio delle svolte anche nei passi
  dell'esplorazione, contro `main` che esplora ogni casa da zero
  (`scripts/twin/houses/explore_ab.sh`: sessioni di 30 min, al più
  quattro, poi due giri di viaggi sui propri libri). Nessuna caduta e
  nessun drop fantasma da nessuna parte, la copertura delle stanze entro
  un punto o due; casa_arredata finita da sola in tre sessioni (`main` non
  finita in quattro), casa_libera in due (`main` in una); ogni viaggio
  dopo arrivato in entrambi. Pari, quindi l'esplorazione tiene le regole
  di `main`; un'esplorazione per parte è troppo poco per decidere un punto
  in un senso o nell'altro.

- **Provato e non tenuto: il go_to registra ciò che incontra** (branch
  `journey-books`). Registrare ciò che il sensore vede davanti prima
  dell'urto, uno stallo "scuff" (un passo che ha fatto meno del 40 % di un
  passo), guardare di fronte un buco prima di registrarlo e un ultimo piano
  ai margini più stretti: contro i 47 viaggi su 48 di `main` e nessuna
  caduta in quattro giri per casa, 18 su 24 con 3 cadute, poi 23 su 24 con
  1, poi 20 su 24 con 1. Registrare l'immagine spostata di un muro della
  mappa spingeva il percorso verso un vano scala; lo scuff contava come
  urto un passo su pavimento libero.
- **Rumore del gemello.** Due cadute della stessa verifica sono arrivate a
  0.1 s l'una dall'altra in due gemelli separati, entrambi i simulatori
  rallentati da 49 a 27–29 tick d'odometria al secondo nei cinque secondi
  prima: il computer, non la papera. Da ora le verifiche girano due
  gemelli alla volta.

### daemon 0.16.1 e velstand (2026-10-08)

Sul gemello MuJoCo con daemon-v0.16.1 di Pollen, `microduck_rl` al
`develop` upstream e il set di policy v7; lo stesso protocollo di sopra
(quattro giri per casa sugli stessi libri, casa_ingombra due).

- **alpha, daemon 0.15.0 contro 0.16.1**: 24/24 + 24/24 entrambi;
  casa_ingombra 10/12 contro 11/12; nessuna caduta da nessuna parte.
- **velstand misurato** in un'arena vuota (`scripts/twin/gaitprobe.py`):
  0,115 m/s a vx 0,3 (alpha 0,119), 6° di deriva in 10 s dritto (alpha
  25°; il set v7 ha tolto la deriva in addestramento), 0,62 rad/s per
  unità di yaw camminando, una svolta sul posto a ±1,5 di 44–51°/s, la
  stessa zona morta di alpha. L'odometria di robotd è entro l'1–2 % della
  verità per entrambe, dritto, sul tappeto di apartment e a passi e soste
  (`odoprobe.py`).
- **Perché velstand all'inizio falliva**: una papera velstand ferma è
  etichettata "walk" (nessuna rete per stare in piedi), quindi il mapper non
  la vedeva mai ferma e, dalla 0.16.1, gli sguardi automatici di robotd si
  prendevano la testa: 0/24, l'homecoming rinunciava dopo 16 min. Poi,
  considerata ferma appena finiva la velocità, le sue finestre iniziavano
  col corpo ancora in moto (0,1–0,55 s, `settleprobe.py`; alpha 0–0,3) e le
  soste da 2 s lasciavano 1,4 s di immobilità: 9 correzioni di posa per
  giro (alpha 30), la posa a 0,3–0,5 m nei viaggi lunghi, una volta 1,3 m.
  Con l'assestamento (0,6 s) e soste più lunghe di altrettanto: tre giri,
  18/18, la posa a 6 cm di mediana, 34–41 correzioni per giro.
- **alpha contro velstand, stesso codice e stesso stack**:

  | | apartment | casa_arredata | casa_ingombra | cadute | posa (mediana / p90) | s medi (apartment / arredata) |
  |---|---|---|---|---|---|---|
  | alpha | 24 / 24 | 23 / 24 | 11 / 12 | 1 | 8 / 16, 7 / 11 cm | 92 / 90 |
  | velstand | 24 / 24 | 24 / 24 | 10 / 12 | 0 | 7 / 16, 6 / 10 cm | 103 / 98 |

  L'unico mancato di velstand, la camera di casa_ingombra, ha finito il
  tempo; la caduta di alpha è stata in casa_arredata.

### v0.3.0-rc1: le verifiche contro main (2026-10-09)

Sul gemello MuJoCo con daemon-v0.16.1, `main` (707db6f) contro la release
candidate, due gemelli alla volta, gli stessi libri.

| prova | main | v0.3.0-rc1 |
|---|---|---|
| viaggi, velstand (apartment + casa_arredata, quattro giri; casa_ingombra due) | 48/48 + 11/12, nessuna caduta | 48/48 + 12/12, nessuna caduta |
| viaggi, alpha | 48/48 + 11/12, nessuna caduta | 48/48 + 12/12, nessuna caduta |
| esplorazione da zero, velstand (tre case, poi due giri di viaggi) | copertura 61–100 % per stanza, 107 drop sul libro, nessuno fantasma, 34/34, nessuna caduta | stessa copertura, 93 drop, nessuno fantasma, 34/34, nessuna caduta |
| il pilota contro lo stick, velstand, casa_ingombra due giri | lo stick: 4 su 5, poi ribaltato contro un oggetto vicino alla partenza (nessun buco) | il pilota v3-r7-velstand: 12/12, nessuna caduta |

- **alpha contro velstand, esplorando** (stesso codice, 2026-10-08):
  nessuna caduta e nessun drop fantasma da nessuna parte, la stessa
  copertura finale; velstand più lento nella prima sessione (casa_libera
  finita in due sessioni contro una; la camera di casa_arredata all'11 %
  dopo una contro il 63 %), perché le sue soste durano 0,6 s in più. I suoi
  homecoming sono più precisi: 21/21 confermati, errore mediano 3 cm
  (alpha 20/20, 8 cm), mediana 110 s (alpha 85).
- **La guardia davanti a un buco contro un muro** (cliff.rs): un drop con
  un ostacolo alla stessa direzione entro 0,25 m, davanti o dietro, veniva
  letto come il bordo di una scatola; sul banco tarato su velstand un
  cervello che sceglie a caso è entrato in un vano scala contro un muro
  (stairwell 300038). Ora un ostacolo spiega un drop solo se non è più
  lontano del drop + 5 cm, nel solo test della guardia (registrare sul
  libro con quella regola aveva messo drop fantasma accanto al giocattolo
  di casa_ingombra il 2026-10-06). Cervelli spericolati: 0 buchi su 3.780
  viaggi con ciascuna delle tarature velstand e MuJoCo; il banco invariato
  (lo stick 93,3 %), il pilota v3-r7 dal 96,7 al 97,1 %; gemello di carta
  53,0 % / 30/30.

### Ostacoli in movimento: quattro regole (2026-10-12/13)

Persone e animali sono cose che la mappa non ha mai: una papera che ne
incontra una la mette a libro, e una persona a libro restava a libro anche
dopo essersene andata. Quattro regole, ciascuna una manopola
(docs/knobs.it.md), ora accese di default:

1. **Visto davanti da 0,35 m** (`QK_SEEN_AHEAD_M`, prima 0,30): qualcosa
   nella corsia va a libro un po' prima, prima dell'urto.
2. **Un passo indietro dopo un urto o un tocco** (`QK_BACK_STEP_S`,
   0,6 s; 0 spento): prima di girarsi, solo su pavimento che la mappa
   conosce.
3. **Le cose a libro dimenticate sul pavimento visto** (`QK_FORGET_FREE`,
   0 spento): ciò che un viaggio ha messo a libro ne esce quando il
   sensore vede il pavimento dove stava, tre frame entro un secondo. I
   dislivelli non si dimenticano mai.
4. **Chi si avvicina va a libro da 0,6 m** (`QK_MOVER_AHEAD_M`; 0
   spento): qualcosa nella corsia che si avvicina più in fretta di quanto
   cammini il corpo.

**Banco** (`quack-rl`, 420 viaggi per camminata; lo stick, main → le
quattro regole): velstand 94,8 → 94,0 % arrivati, ribaltamenti 18 → 13,
urti a viaggio 2,59 → 1,88; alpha (calibrazione MuJoCo) 93,1 → 94,3 %,
ribaltamenti 17 → 13, urti 4,66 → 3,45; nessun buco in nessun caso. Il
pilota resta uguale entro il rumore (95,2 → 96,0 %, 96,0 → 96,0 %).
`passers`, una famiglia solo da banco (qualcuno sulla porta quando la
papera arriva, che se ne va 2-12 s dopo): con la sola regola 3 il tempo
medio del pilota passa da 71,7 a 67,0 s (velstand) e da 72,3 a 69,3 s
(alpha).

**Gemello** (velstand, `main` 4c5a2fa contro il candidato, due gemelli
alla volta, il braccio main con le quattro manopole spente):

| prova | main | le quattro regole |
|---|---|---|
| viaggi, apartment, quattro giri | 24/24, mediana 114 s | 24/24, mediana 124 s |
| viaggi, casa_arredata, quattro giri | 24/24, mediana 99 s | 24/24, mediana 99 s |
| viaggi, casa_ingombra, due giri | 12/12, media 105 s | 12/12, media 104 s |
| esplorazione da zero, tre case | copertura 92 / 79 / 97 %, una caduta (apartment, sessione 3), 3 dislivelli fantasma | 92 / 81 / 95 %, nessuna caduta, 4 dislivelli fantasma |
| casa_viva (tre cose che si muovono), quattro giri | 24/24, media 97 s, 22 episodi d'urto | 24/24, media 97 s, 18 |
| casa_porta (qualcuno nell'unica porta dello studio), quattro giri | 24/24, media 82 s, 6 episodi d'urto | 24/24, media 83 s, 7 |

- casa_viva è casa_arredata con qualcuno sulla porta della cucina,
  qualcuno che percorre il corridoio e un gatto; casa_porta ha una
  persona ferma nella porta dello studio, larga 0,7 m, che si sposta
  10-20 s dopo che la papera le arriva entro 0,5 m
  (`scripts/twin/houses/gen.py`, `TWIN_MOVERS` del gemello). Un episodio
  d'urto è il corpo che tocca una cosa che si muove, contando una volta
  i tocchi a meno di 2 s l'uno dall'altro.
- Dopo l'esplorazione, i viaggi sulla casa così costruita: 12/12 per
  casa da entrambe le parti, ma in casa_libera l'homecoming di `main` ha
  rinunciato due volte (dopo circa 975 s), quindi lì i suoi viaggi non
  sono stati fatti; quelli del candidato 10/10.
- I dislivelli fantasma dell'apartment stanno sulla stessa striscia
  accanto alla tromba delle scale di quelli di main (0-2 lì nelle prove
  precedenti).
- **La regola 3 non è mai scattata sul gemello.** Una persona messa a
  libro come pochi punti da 5 cm non chiude mai una porta da 0,7 m: il
  pianificatore non trova strada con i margini soliti, poi passa con i
  più stretti che il corpo consente appena la persona si sposta, e ciò
  che era a libro finisce dietro la papera, dove il sensore non lo vede
  più. Tenuta accesa per il guadagno al banco; il suo beneficio sul
  gemello finora non si è visto.
- Verdetto: nessuna regressione, meno ribaltamenti e urti al banco, gli
  arrivi entro il rumore. Unito con le quattro regole accese.
- Un ultimo record troncato (una registrazione fermata a metà scrittura)
  faceva andare in panic `evaluate` di `maploc` e usciva una copertura
  vuota; ora valuta fino a lì.

### Lo strato: 2.5D all'altezza della papera (2026-10-14/16)

Lo strato (README "Come si usa", `maploc::band`) è letto dalla
navigazione come muro. Tre prove sul gemello, velstand, due gemelli alla
volta, quattro sessioni di 30 minuti di esplorazione da zero poi quattro
giri di viaggi sulla casa fatta, appartamento e casa_arredata:

| prova | braccio | viaggi appartamento | "al limite" per giro | viaggi casa_arredata | esplorazione dichiarata finita |
|---|---|---|---|---|---|
| 1 | main e24c6ef | 24/24, mediana 109 s | 0-1 | 24/24, mediana 104 s | nessuna delle due case in 4 sessioni |
| 1 | lo strato come prima costruito | 24/24, mediana 99 s | 16-23 (giri 2-4) | 24/24, mediana 94 s | appartamento sessione 2, casa_arredata 4 |
| 2 | wary: accanto a un muro 2D, lo strato vuole prove sature | 24/24 | 0-17 | 24/24 | casa_arredata 3; l'appartamento "bloccata" due volte |
| 2 | snap: i ritorni vicino al muro 2D della propria submap lasciati a lui | 24/24, mediana 109 s | 0 | 17/24 (bagno 0/4) | appartamento 3 |
| 3 | main e24c6ef | 24/24, mediana 114 s | 0 | 24/24, mediana 89 s | casa_arredata 4 |
| 3 | **snap (unito)** | **24/24, mediana 114 s** | **0** | **24/24, mediana 94 s** | **appartamento 3, casa_arredata 3** |

Nessuna caduta in nessun braccio. "Al limite" conta il pianificatore che
passa "al limite che il corpo permette" in mancanza di una strada ai
margini soliti.

- **Perché il primo strato rallentava l'appartamento.** Ingrossava i muri
  di una o due celle dal lato libero: ripassato, il 67 % delle celle
  bloccate solo dallo strato toccava un muro della mappa 2D, e le loro
  prove erano sature, non rumore. Due passaggi si stringevano (il
  corridoio lungo il muro del bagno, uno sgabello della cucina vicino al
  muro), e g4 richiedeva 220-231 s invece di circa 110 in due giri.
- **Wary non è servito:** quasi tutte quelle celle erano sature, così una
  soglia più severa accanto ai muri le lasciava, i viaggi lenti restavano
  e la papera si è detta chiusa dentro in pavimento libero due volte.
- **Snap** le toglie dove conta: nessun passaggio al limite in nessun
  giro. Nella prova 2 i suoi viaggi in casa_arredata fallivano il bagno
  4/4 con "nessuna strada sulla mappa"; la mappa congelata ridisegnata
  (`examples/band` sulla sessione salvata) aveva il bagno raggiungibile
  con lo strato a 15 cm di margine, e la differenza era il libro dei
  dislivelli: il buco del corridoio prima della porta del bagno segnato
  in 3 punti del bordo contro 9. La prova 3, di conferma, aveva il bagno
  al 94 % dalla prima sessione e 24/24 viaggi.
- Copertura vera per stanza alla fine, prova 3: appartamento main
  92-100 %, snap 94-100 %; casa_arredata main 62-100 %, snap 60-99 % (la
  camera, 62 / 60 %, è altrettanto bassa in ogni braccio delle tre prove).
- Il sensore di profondità del gemello lancia un raggio per centro di
  zona (microduck_rl `sim/tof.py`); la zona del sensore vero è larga
  circa 5,6°. Come una zona larga che sfiora un muro finisce nello strato
  resta da misurare sull'hardware.
- Verdetto: nessuna regressione in portata, cadute o tempi dei viaggi, e
  l'esplorazione finisce prima. Lo strato esce con snap acceso.

### daemon 0.17.6 e set di policy v8 (2026-10-19)

La daemon-v0.16.2 di Pollen (#393) ha portato il minimo delle policy al
set v8, il cui velstand "segue i comandi di rotazione"; le papere si
aggiornano da sole, quindi a dicembre una papera userà la 0.17.x. Ramo
`daemon-0.17`: compilato contro la daemon-v0.17.6 (API 44), i numeri di
velstand per linea di daemon (`quack-duck/src/daemon/`), `daemon =
"auto"` che sceglie la linea dall'`hello` di robotd. `main` congelato
(7844b26) su daemon-v0.16.1 + set v7 contro il ramo su daemon-v0.17.6 +
set v8, velstand per entrambi, due gemelli alla volta.

- **Il set v8 misurato** (`gaitprobe.py`, l'arena, tre prove, accanto al
  v7 con lo stesso carico): 0,095 m/s a vx 0,3 (v7 0,115); 11–24° di
  deriva a sinistra in 10 s dritto; 1,1 rad/s per unità di rotazione in
  cammino (v7 0,62); una rotazione sul posto a ±1,0 di 63–68°/s, dove il
  v7 quasi non si muoveva, a ±1,5 di 89–108°/s; 12–23° di coda dopo una
  rotazione. Fermo entro 0,4 s dalla fine del comando, come il v7. La
  linea 0.17 chiede 1,0 per girare e corregge di -0,03.
- **All'inizio l'esplorazione sul v8 oscillava.** Chiudeva le rotazioni
  sul posto sull'odometria senza coda, e quelle del v8 vanno più in là
  (viaggi: chiuse a 30°, 77° sulla mappa; v7 64°): la papera superava la
  sua soglia e tornava indietro, 256 rotazioni contro 112 del v7 in una
  prima sessione, l'appartamento mappato al 58 % contro l'83 %. Sulla
  linea 0.17 ora anche l'esplorazione impara la coda, come i viaggi
  (`coast_while_exploring`; spento sulla 0.16 e per alpha). I numeri qui
  sotto sono con questo.

| prova | main, 0.16.1 + v7 | ramo, 0.17.6 + v8 |
|---|---|---|
| viaggi, appartamento, quattro giri | 24/24, mediana 114 s | 24/24, mediana 124 s |
| viaggi, casa_arredata, quattro giri | 24/24, mediana 94 s | 24/24, mediana 104 s |
| viaggi, casa_ingombra, due giri | 12/12, media 116 s | 12/12, media 119 s |
| casa_viva (tre in movimento), quattro giri | 24/24, media 95 s, 19 episodi d'urto | 24/24, media 108 s, 29 |
| casa_porta (una persona in una porta), quattro giri | 24/24, media 83 s, 7 episodi d'urto | 24/24, media 89 s, 10 |
| esplorazione da zero: appartamento | 92 %, finita alla sessione 3 | 80 %, bloccata alla sessione 3 (un pezzo di 4,7 m² mai raggiunto) |
| esplorazione da zero: casa_arredata | 65 %, bloccata | 75 %, bloccata |
| esplorazione da zero: casa_libera | 99 %, finita alla sessione 1 | 98 %, finita alla sessione 1 |
| viaggi sulla casa che ha fatto (appartamento / arredata / libera) | 12/12, 10/12, 10/10 | 12/12, 12/12, 10/10 |
| risvegli, appartamento / casa_arredata (localize) | 6/6, 6/6; mediana 117 / 111 s | 6/6, 6/6; mediana 144 / 108 s |

Nessuna caduta in nessuna prova, da nessuna delle due parti.

- **Più lento per la camminata**: il v8 va il 17 % più piano in avanti, e
  i viaggi hanno impiegato 6–15 s in più.
- **Più urti con chi si muove** (29 contro 19 in casa_viva, 10 contro 7 in
  casa_porta), tutti con la persona che percorre il corridoio; al minuto
  0,67 contro 0,50. Prove precedenti dello stesso test davano 18–22 da una
  parte sola, quindi è al limite del rumore; è il numero da tenere
  d'occhio.
- **Esplorazione**: il pavimento noto per stanza secondo la verità è pari
  (l'appartamento 93–100 % contro 92–100 % dopo la sessione 2); l'80 %
  dell'appartamento è la stima della papera, frenata da un pezzo ignoto
  che non ha trovato modo di raggiungere; in casa_arredata il ramo ha
  mappato di più e ha raggiunto il bagno, che la mappa di main non
  raggiungeva.
- **La stessa compilazione sulla daemon-v0.16.1** (`daemon = "auto"` ha
  preso la 0.16 da robotd): due giri di viaggi nell'appartamento, 12/12,
  mediana 119 s, nessuna caduta.
- Correzioni al banco trovate per strada: `twin.sh down` ora ferma ciò che
  un file pid perso ha lasciato (un robotd rimasto teneva il socket, e il
  successivo usciva); `explore_ab.sh` comincia ogni casa da uno stato
  vuoto.
- Verdetto: nessuna regressione in arrivi, cadute o risvegli sulla daemon
  0.17.6; più lento per la camminata; gli urti con chi si muove da
  tenere d'occhio. Il pilota è addestrato sul v7 e non vola sulla linea
  0.17 finché non lo si riaddestra lì (`DAEMON=0.17 GAIT=velstand
  calibrate.sh`); guida lo stick.

#### Riaddestrare il pilota sulla linea 0.17 (2026-10-20)

Le tracce dello stick sulla daemon-v0.17.6 + set v8 (casa_ingombra e
casa_arredata, tre giri ciascuna, 34/36) sono passate da `DAEMON=0.17
GAIT=velstand calibrate.sh`. Prima sono emersi due difetti del simulatore:

- **Girava sul posto solo da |vyaw| 1,45** (quanto chiede il set v7):
  sulla linea 0.17 una girata chiede 1,0, quindi la papera simulata non
  girava da ferma, e `rl_calib` non trovava girate nelle tracce. Le soglie
  ora seguono il `turn_in_place_rad_s` della camminata (alpha e set v7
  invariati), `rl_calib` accetta `--gait`/`--daemon` e il suo prior su
  velstand 0.17 è quello della sonda di camminata (0,095 m/s, 1,1 rad/s per
  unità, 65°/s).
- **Le tracce dello stick sottostimano i passi in curva del pilota**: la
  stima su di esse dava 0,66 rad/s per unità di yaw su un passo breve,
  mentre i passi del pilota (±0,35, ±0,7) sul gemello girano 0,88. Il
  secondo giro è stato calibrato sulle tracce del primo pilota.

| braccio (gemello, daemon-v0.17.6 + set v8) | casa_ingombra | casa_arredata |
|---|---|---|
| stick | 24/24, mediana 110 s (un passaggio precedente 22/24) | 24/24, 97 s |
| primo pilota (tracce dello stick) | 19/24, media 134 s | — |
| secondo pilota (tracce proprie) | 22/24, 114 s | 24/24, 105 s |

Nessuna caduta. Sul banco (il simulatore calibrato) entrambi hanno
passato il cancello (94,3 % e 94,5 % contro il 92,9 % e il 91,2 % dello
stick), sul gemello nessuno ha battuto lo stick: il primo oscillava nei due
passaggi stretti (girate a sinistra e a destra, attese, retromarce), il
secondo ha mancato due viaggi per tempo. Non rilasciati: sulla linea 0.17
guida lo stick, come nell'A/B sopra. I piloti restano in
`rl-runs/calib-v8{,b}`.

#### Secondo giro sulla linea 0.17: perché il pilota perdeva, e il simulatore messo a vedere come il gemello (2026-10-21..26)

Ramo `pilot-why`. La domanda lasciata il 2026-10-20 — perché i piloti che
passano il banco perdono contro lo stick sul gemello — è stata smontata
una differenza alla volta, ognuna misurata sul gemello: lo stick contro
il pilota dello stesso build, quattro giri di casa_ingombra e
casa_arredata, daemon-v0.17.6 + set v8, due gemelli alla volta
(`rl-runs/twin-work/P8/`).

- **Prenotazioni 7,8 cm troppo vicine** (`9d59dfb`): kinematics misura la
  distanza di un ritorno dal sensore, non dall'asse del tronco che la sua
  documentazione nomina (pollen-robotics/microduck#430), così ciò che i
  libri tenevano stava più vicino al corpo di quanto fosse. Contro il main
  congelato, stick contro stick (AB7): 24/24 da entrambe le parti in
  entrambe le case; casa_ingombra media 112 → 119 s, casa_arredata
  101 → 102 — dentro il rumore.
- **Prenotazioni dalla posa del fotogramma, lo stick accanto a un bordo**
  (`fd38eb0`): un fotogramma porta la posa odometrica a cui è stato
  giudicato, e una cosa vista è prenotata da lì, non dal corpo fino a un
  passo curvo dopo (una borsa era stata prenotata 0,55 rad più in là,
  dentro il passaggio accanto); entro 0,5 m da un bordo prenotato lo
  stick cammina le gambe, dove il pilota tentennava accanto alla scala di
  casa_arredata (+28 s verso il bagno, +33 s verso casa). AB8: 24/24 in
  entrambi i bracci; pilota 115 s contro 114 dello stick in casa_ingombra,
  100 contro 100 in casa_arredata.
- **Il passaggio di mano** (`52ac48a`, `95c66c9`, `e34bedd`): lo stick
  prende le gambe a un pilota che non si avvicina alla meta di 0,15 m in
  12 s, e le tiene finché il corpo non è a 0,3 m da dove le ha prese (30 s
  al massimo) — prima il pilota se le riprendeva sul posto ogni 30 s contro
  il cesto di casa_ingombra e spendeva il tempo del bagno; e niente di
  visto davanti è prenotato entro 1,5 s da una girata sul posto.
- **Il simulatore** (`1f0d284`, `5f8120b`, `3324b0c`, `9546216`,
  `19a8a6e`): una girata sul posto prosegue dopo lo stop come fa il set v8
  (23° chiesti, circa 56° percorsi; `rl_calib` stima la deriva); un
  ribaltamento si rialza dopo 4 s con la posa persa per un po', invece di
  chiudere il viaggio; le righe del sensore stanno dove il cammino porta
  la testa; i passi girano per lato e le retromarce come misurate; il
  rumore di fotogramma del sensore è al massimo 0,02 m. Le case del
  gemello sono sul banco (`--families twin:<casa>`: il giro del gemello,
  ogni viaggio che parte dove l'ultimo del gemello si è fermato, le cose
  posate dopo non mappate) e le sue altre case in addestramento
  (`twinlike:<casa>`); il cancello rifiuta anche più timeout, ribaltamenti
  o secondi a viaggio dello stick.
- **Pilota v8l-s3** (`rl-runs/calib-v8l`: la ricetta di v8j da v8d, semi
  2–4, il migliore del banco): AB13 23/24 e 24/24; con la presa (AB14)
  48/48 arrivati, nessuna caduta, casa_ingombra media 110 s contro 112
  dello stick, casa_arredata 96 contro 101 — appaiati per viaggio 2,2 e
  4,4 s più veloce. Banco (420 viaggi, semi da 200000): pilota 98,6 % di
  arrivi, 6 ribaltamenti, 1,47 urti a viaggio; lo stick 98,3 %, 18 e 3,08.
  Il primo pilota sulla linea 0.17 non più lento dello stick.
- **Una regola che vinceva sul gemello e perdeva sul banco** (`6433012`,
  ritirata in `fca0e14`): lo stick che prende le gambe entro 0,5 m da una
  cosa prenotata nel viaggio, dove il pilota girava, arretrava e aspettava
  circa dieci volte a viaggio davanti alla borsa e al cesto di
  casa_ingombra. AB15: 48/48, il pilota 5,2 e 6,2 s a viaggio più veloce
  dello stick, il tempo davanti alla borsa 23 → 12 s. Sul banco (1400
  viaggi, semi da 500000) 19 viaggi peggiorati contro 9 migliorati, arrivi
  98,2 → 97,5 %, ribaltamenti 40 → 60, urti 2,80 → 3,69: lo stick restava
  accanto a una scatola troppo bassa per il sensore in cammino e la
  spingeva fino al timeout (seme 500140, 147 urti). Un rilascio quando lo
  stick non si avvicinava riportava gli arrivi (98,0 %) ma non i
  ribaltamenti (55). Ritirata: niente parte con una regressione sul banco,
  e i tre secondi del gemello li deve vincere l'addestramento.
- **Il sensore contro la verità del gemello** (`TOF_TRUTH_LOG` nel body
  server del gemello, `examples/tof_vs_twin`, `3b32539`): il sensore del
  gemello cammina inclinato a −8,5° e sta fermo a −11°, a 0,233–0,238 m di
  altezza. I raggi del simulatore che scendevano sopra una cosa bassa
  proseguivano fino al pavimento: camminando entro 0,2 m dalla borsa di
  casa_ingombra restituiva 4 ritorni a fotogramma contro i 10 del gemello
  alle pose vere del gemello; ora incontrano la cima, 10 contro 10.
  L'inclinazione della calibrazione è −6° (`calib-v8m`): le zone a
  pavimento coincidono con il gemello in cammino a −3/−6° e da fermo a −9°.
- **Riaddestrare sul simulatore corretto**: v8m (200 aggiornamenti da s3,
  semi 2–4) non ha superato s3 in nessuna delle case del gemello sul banco
  (casa_ingombra s3 104 s contro 107 dello stick; casa_arredata 83 contro
  88). v8n (600
  aggiornamenti, seme 2): 98,3 % sul banco del cancello contro 99,0 % di
  s3 sulla stessa calibrazione, 5 ribaltamenti contro 12 — non meglio; i
  semi 3 e 4 non sono stati corsi, perché il test delle scudature di
  finalize fallisce su quella calibrazione (sotto).
- **Una falla che il sensore corretto fa vedere** (`rl-runs/calib-v8n`):
  ai −6° della calibrazione il cervello sconsiderato "sempre indietro"
  cade nella scala del seme 300002 (a −3° no; su 600 semi entrambe danno
  6–7 cadute in 12.600 cammini). La traccia: la papera si gira dal bordo,
  lo stick prende le gambe a 0,34 m da esso e cammina la rotta lungo il
  fianco del buco; i dirupi sui libri stanno 12–42 cm dentro il buco,
  perché un dirupo è prenotato a `range_m`, dove ci si aspettava il
  pavimento, e non al bordo, che sta fra l'ultimo pavimento visto dalla
  colonna (`edge_min_m`) e quello — una riga del sensore più vicino. La
  rotta tiene 0,20 m da un dirupo prenotato, così il bordo del corpo può
  sporgere oltre il ciglio. `main` prenota allo stesso modo (il ramo non
  l'ha toccato); negli A/B del gemello i bordi vengono dall'oracolo, così
  l'A/B non la vede, l'esplorazione da zero sì. Da correggere in un giro a
  parte: prenotare il ciglio fra `edge_min_m` e `range_m`, poi la
  famiglia delle scale del banco, 600 semi sconsiderati su entrambe le
  calibrazioni, e l'esplorazione da zero sul gemello.
- **Il test delle scudature su 600 semi** (`rl_eval --reckless`, 12.600
  cammini): 7 cadute in un buco dopo il ritiro, 6 prima, tre semi in
  comune — lo stick che taglia lo spigolo di un bordo che nessuno aveva
  prenotato, un limite noto (la rotta tiene 0,20 m da un dirupo prenotato,
  non da uno non prenotato). I 60 semi di finalize passano.
- **Persone che camminano fra le stanze**: `casa_gente` e i mover che si
  spostano di lato o indietro (vedi il changelog, 2026-10-26). Sul banco
  il pilota v8l-s3 arriva l'89 % delle volte con 2,2 contatti con le
  persone a viaggio, lo stick l'84 % con 8,0; le perdite sono la papera che
  urta qualcuno che aspetta in una porta — il comportamento che il
  prossimo giro addestra. Il gemello
  (AB16, lo stick contro il pilota v8l-s3 sullo stesso build, quattro
  giri): lo stick 23/24, media 110 s, 41 episodi di contatto con le persone
  (i contatti a meno di 2 s contati una volta); il pilota 23/24, media
  119 s, 33 episodi; nessuna caduta. Ognuno ha mancato un viaggio per il
  tempo scaduto — lo stick il bagno, 741 contatti nel passaggio accanto
  alla scala, dove la persona che lo aspettava non aveva spazio per
  spostarsi; il pilota la cucina, sballottato da due persone in fondo al
  corridoio. Dove le persone attraversano la strada (cucina, camera) il
  pilota è 30–50 s più lento dello stick, oltre la scala 54 s più veloce:
  incontra le persone con più attese e retromarce, lo stick con più
  spinte. Il banco aveva detto 89 % contro 84 % e 2,2 contro 8,0 contatti a
  viaggio: il gemello concorda sull'ordine e sulle spinte dello stick, ed
  è più generoso sugli arrivi.
- **Contro il main congelato** (`dcafd35`, AB17: lo stick di main su un
  gemello, il pilota v8l-s3 del ramo sull'altro, quattro giri di ogni casa
  dell'A/B, gli stessi libri): nessuna caduta da nessuna parte, 24/24
  arrivi ovunque. Il pilota in media 113 s contro i 117 dello stick di
  main su casa_ingombra, 96 contro 100 su casa_arredata; appaiato per
  viaggio 4,2 e 3,9 s più veloce, più veloce in 14 e 18 viaggi su 24; la
  posa all'arrivo a 0,17 m dalla verità da entrambe le parti. Per meta il
  pilota cede un poco dove la strada è libera (casa: 102 contro 90 s su
  casa_ingombra) e guadagna dove non lo è (studio 91 contro 108, camera
  129 contro 140). È il numero chiesto dall'utente — un pilota addestrato
  su uno stick che non fa peggio dello stick — e ciò che ha fatto
  rilasciare v8l-s3 come pilota velstand della linea 0.17
  (`quack-rl/pilots/v8l-s3-velstand/`).
- **La zona cieca del sensore, e uno sguardo al pavimento prima di un
  passo su ciò che la mappa non conosce** (2026-10-27, ramo `look-down`).
  Il ciglio prenotato una riga dentro il buco (sotto) è stato provato come
  causa delle cadute spericolate e non lo era: prenotato al centro
  dell'intervallo in cui il sensore pone il bordo, le cadute sono rimaste
  (7 → 9 a −3°, 6 → 5 a −6°, 600 semi per famiglia) e il corpo si è
  avvicinato ai cigli (il minimo dello stick 5,7 cm contro 8,4), quindi
  non è stato tenuto. Le tracce delle cadute dicono cos'è: il sensore non
  vede il pavimento più vicino di dove cade la sua riga più bassa — 0,60 m
  a −3°, 0,52 a −6°, 0,42 ai −11° del gemello da fermo
  (`examples/hole_walk`) — in piedi o camminando allo stesso modo, e una
  scala contro un muro è nascosta anche in un secondo modo: entro 0,4 m
  dal ciglio il muro oltre risponde alla distanza a cui ci si aspettava il
  pavimento e la regola della guardia "il piede di un muro, non un buco"
  scarta il drop (`examples/guard_probe`, seme 300291). Ogni caduta era
  una svolta sul posto che l'andatura ha portato 30–66° oltre il chiesto,
  poi passi dritti in una scala non prenotata a 0,3–0,6 m che nessun
  fotogramma aveva mai visto. La risposta è uno sguardo: prima di un passo
  in avanti la cui falcata (0,12–0,40 m davanti, larga un corpo) finisce
  su celle che la mappa non tiene né come pavimento né come muro, o che è
  il primo dopo una svolta sul posto di 0,5 rad o più, la testa viene
  inclinata verso il pavimento a 0,30 m (`robot.look` di robotd) per
  0,45 s e poi restituita; le righe cadono allora da circa 0,15 m, e ciò
  che vedono passa dalle guardie e va sui libri come i fotogrammi di
  qualunque sosta (`look_first`; `QK_LOOK_DOWN=0` spegne). La svolta è
  una parola a sé perché quella della mappa non basta fuori dal banco: il
  simulatore tiene sconosciute le celle di un buco, ma il mapper segna
  libera ogni cella sotto un raggio fino al muro che il raggio ha colpito,
  quindi una scala contro un muro è pavimento libero sul gemello e sulla
  papera allo stesso modo — 400 s di esplorazione dell'appartamento da
  zero con la sola parola della mappa hanno fatto 0 sguardi. (Si è provata
  come parola quella dei raggi del sensore che hanno incontrato il
  pavimento, la falcata vista come pavimento da una posa qualunque nella
  memoria del giudice: il pavimento dei fotogrammi in cammino è rado, e la
  falcata risultava non vista ogni due–quattro passi dritti, 29 sguardi
  in 118 passi su un viaggio corners.) Altre due cose insegnate dal
  gemello, 2026-10-27: robotd scarta senza una parola un `robot.look`
  mandato come notifica (per quella via passano solo move, head, pose e
  mouth), quindi ora è una richiesta; e lo sweep della testa del mapper,
  che scrive la testa a 20 Hz e riconosce una posa altrui solo dopo 2,5 s
  di comandi propri, si sarebbe ripreso la testa entro un tick —
  l'esploratore gliela presta per lo sguardo (`ExploreHandle::lend_head`)
  e lo sweep si fa da parte subito. Banco, 420 viaggi: arrivi 98,8 /
  98,3 % (pilota / stick, da 98,8 / 98,6), 2,5–3,4 s a viaggio in più
  (3–13 sguardi a viaggio, dalle svolte; la sola parola della mappa
  costava 0,1–2,5 s e teneva gli arrivi, e una svolta di 0,3 rad costava
  97,9 / 97,1 %). Cervelli spericolati, 600 semi per famiglia su entrambe
  le tarature: **0 cadute in un buco su 25 200 viaggi**, da 7 e 6; i loro
  timeout in aumento (1266 → 1505 a −3°: svoltano a ogni passo). Sul
  gemello contro il `main` congelato (AB18b, quattro giri di ogni casa
  dell'A/B, 48 viaggi per braccio): 48 / 48 arrivati con entrambi, 0
  cadute, errori d'arrivo 0,17 / 0,18 m come prima; il ramo ha guardato
  105 volte in casa_ingombra e 82 in casa_arredata (4,4 e 3,4 a viaggio,
  tutte meno sette da una svolta — lì le mappe sono complete), nessuno
  sguardo limitato da robotd, nessuno ripreso dallo sweep; gli sguardi
  costano 6,2 s a viaggio in casa_ingombra (mediana 9,0) e 2,7 s in
  casa_arredata (mediana 3,1), 0,8–1,4 s a sguardo. I viaggi distanti
  20–30 s sono sequenze di svolte dal buco al bordo vicino a casa, su
  entrambi i bracci. Esplorando le due case da zero contro `main` (e18:
  fino a tre sessioni da 30 min, poi due giri di viaggi sui propri
  libri): il ramo ha guardato 32–60 volte a sessione e 20–31 a giro,
  nessuno sguardo limitato, nessuno ripreso dallo sweep, 0 cadute e 0
  dislivelli fantasma su entrambi i bracci; le sue mappe sono uscite più
  piene — casa_ingombra 76 % contro 63 % (il bagno 93 % contro 10 %:
  `main` non c'è mai entrato, e due dei suoi dodici viaggi lì sono
  falliti per mancanza di una via sulla mappa), casa_arredata finita
  dopo due sessioni al 78 % contro `main` bloccato al 69 % dopo tre — i
  bordi coperti 0,97 contro 0,72 e 0,95 contro 0,97, viaggi 12 / 12 e
  12 / 12 contro 10 / 12 e 12 / 12, mediane 124 e 106 s contro 112 e
  102. Le mappe più piene sono una corsa ciascuna, e l'esplorazione da
  zero cambia da una corsa all'altra; quello che la corsa dice di sicuro
  è che lo sguardo non costa nulla alla mappa, ai bordi e agli arrivi.
- **L'eccesso della svolta sul posto era un comando lasciato in robotd**
  (ramo `turn-stop`, 2026-10-27). La voce successiva del todo era la
  svolta che l'andatura porta 30–66° oltre il chiesto, da chiudere a
  pezzi più corti. Una sonda sul gemello prima (`scripts/twin/turnburst.py`: svolte da
  10–90° chiuse sull'odometria di robotd come le chiude `stick_turn`, la
  verità letta dal ponte del simulatore) ha detto altro: l'odometria
  ritarda sulla verità di 0–5° alla chiusura, e il corpo prosegue di
  36 / 45 / 47° dopo una svolta da 20 / 45 / 90° solo quando dopo la
  chiusura non si manda nulla — 3–6 / 5–15 / 8–21° se si manda subito uno
  stop. Una mossa a tempo (`run_timed`) ripete il suo comando ogni 50 ms
  fino alla fine e non manda uno stop, e nemmeno la sosta dopo manda
  nulla; robotd tiene l'ultimo comando fino al suo deadman, 500 ms — un
  terzo d'angolo retto ai 65°/s del set v8. La coda di cui le svolte si
  fermano in anticipo (`learn_coast`) aveva imparato quella tenuta come
  coda dell'andatura: 33–40° alla fine dei giri di AB18b, dove 162 svolte
  finivano +15° oltre il chiesto fra 30 e 60° e +35° fra 60 e 120°, con
  una dispersione di ±40°. Altre due cose dalla sonda: una camminata di
  un secondo prima della svolta non cambia nulla, e sotto i 15° da fermo
  il corpo gira e torna (angolo finale 0°). La cura è uno stop alla fine
  di ogni svolta sul posto (`Body::stop`, un `robot.move` a zero;
  `QK_TURN_STOP=0` per la via vecchia); la coda poi impara ciò che
  l'andatura stessa prosegue. Il simulatore tiene l'ultimo comando di una
  piroetta fino al deadman se non fermata e divide in due la coda
  stimata da `rl_calib` (l'imbardata oltre lo stop della svolta per
  odometria fino all'evento successivo: tenuta e coda propria in una); la
  tenuta di una gamba camminata resta nella velocità stimata, da
  misurare. Banco, 420 viaggi: arrivi 99,0 / 98,1 % (pilota / stick, da
  98,8 / 98,3), viaggi 74,3 / 76,8 s (da 75,6 / 79,5); cervelli
  spericolati, 25 200 viaggi (600 semi × 7 famiglie × 3 cervelli × 2
  calibrazioni): 2 cadute in buco, tutte e due il seme 300570 della
  famiglia mista col cervello dritto, una per calibrazione — il punto
  caotico noto della posa persa (0,9 m camminati in 203 s, 8 urti, 60
  sguardi, il buco da cui si gira e rigira finché un passo ci entra); il
  build base lì aveva 0 per fortuna di dinamica, e il simulatore nuovo
  senza lo stop ci cade lo stesso, col cervello all'indietro. Non è opera
  dello stop, lasciato com'è. I timeout dei cervelli spericolati sono
  scesi con le svolte esatte (indietro 637 → 528, a caso 654 → 442,
  arrivi 84 → 87–89 %). A/B sul gemello contro il `main` congelato (AB19,
  quattro giri di ogni casa dell'A/B, 24 viaggi per braccio e casa):
  48/48 tutti e due i bracci, 0 cadute; casa ingombra `main` 114,9 s
  media / 113,2 mediana, il ramo 117,0 / 111,7 (appaiato +2,0, mediana
  +1,5); casa arredata `main` 105,6 / 99,7, il ramo 99,7 / 92,0 (appaiato
  −5,9, mediana −3,1). La chiusura delle svolte: `main` finiva una
  mediana di 43–44° oltre il chiesto (quartili 34–50°) con una coda
  imparata a 29–31°; il ramo 12–16° (quartili 3–19°) con una coda di
  13–17° — quella propria dell'andatura, sparita la tenuta. Sguardi 107 /
  73 sul ramo contro 110 / 102, gambe del ramo 80 / 72 contro 77 / 70,
  errore d'arrivo 0,17–0,18 m per tutti e due.

- **La papera impara il proprio cammino: il registro d'andatura** (ramo
  `gait-ledger`, 2026-10-27). I numeri della camminata con cui la
  navigazione pianifica erano prior nel codice per linea di daemon e
  profilo, misurati sul gemello; l'unico imparato a tempo d'esecuzione,
  la coda della svolta, si perdeva a ogni riavvio. Il registro prende
  ogni gamba e ogni svolta come misura — la velocità dalla posa della
  mappa su un passo libero, la correzione che annullerebbe la deriva di
  un passo dritto dall'odometria, l'imbardata per unità su una gamba in
  curva di 0,8 s o più, la velocità di una svolta sul posto, e la coda
  come prima — tiene gli ultimi 32 campioni di ognuno accanto alla mappa
  per linea di daemon e profilo, e ne posa la mediana sopra il prior
  quando ne ha 5 (la correzione 10), vincolata intorno al prior. Misurato
  in tre modi. Sul banco, una camminata che i prior sbagliano apposta (la
  taratura stimata del gemello con la velocità +25 %, una deriva di 0,12
  rad/s, l'imbardata per unità ×0,8; 280 viaggi, lo stick, un solo thread
  così il registro impara in ordine): 98,6 % arrivati senza registro,
  98,2 % con, 69,4 contro 68,1 s a viaggio, 2,37 contro 2,44 urti — un
  viaggio chiude ogni passo sulla posa della mappa e ogni svolta
  sull'odometria, e lì i numeri contano poco; il registro ha trovato la
  velocità (0,138 contro 0,133 vera) e la correzione (da −0,07 a −0,13
  contro −0,136), mai l'imbardata per unità (nessuna gamba in curva di
  0,8 s in un viaggio: i passi dello stick sono di 0,6 s) e la coda a 0,57
  rad, quel che la media per viaggio trovava prima (la scala
  dell'odometria del simulatore letta come coda). La deriva del
  simulatore agiva solo sotto |vyaw| < 0,1, così una correzione oltre
  quella soglia girava il corpo simulato dall'altra parte e il registro
  oscillava; ora agisce sotto ogni comando in avanti (il banco si sposta
  dentro il suo rumore: pilota 98,6 / 74,1 s da 99,0 / 74,3, stick 98,8 /
  78,2 da 98,1 / 76,8; cervelli spericolati su 25 200 viaggi: 1 caduta in
  buco, di nuovo il seme 300570). Sul gemello con i prior della linea
  sbagliata apposta (daemon-v0.17.6, set v8, a quack-navd detto `daemon =
  "0.16"`: 0,115 m/s, 0,62 rad/s per unità, svolta chiesta a 1,5),
  esplorando casa_arredata da zero per 15 minuti: la velocità imparata a
  0,103–0,110 m/s dal 27º campione in poi (la stimata del gemello 0,107;
  il prior della linea 0.17 0,095), la velocità della svolta 1,32–1,38
  rad/s, 241 campioni, 57 % della casa, 0 cadute. La prima prova ha
  messo la correzione al suo limite (−0,25) dopo sei passi dritti: un
  passo subito dopo una svolta sul posto aveva dentro la coda della
  svolta, letta come deriva — quei passi ora non danno imbardata, e nella
  seconda prova la correzione è passata da 0,12 a 0,04 su 14 campioni,
  da cui i suoi 10. Nemmeno l'imbardata per unità ha avuto campioni sul
  gemello (le gambe dell'esplorazione sono dritte o svolte sul posto) e
  la coda nessuno con le regole della linea 0.16 (la sua esplorazione non
  la impara): lì restano ai loro prior, che è il disegno. A/B sul gemello
  contro il `main` congelato (AB20, quattro giri di ogni casa dell'A/B,
  il registro del ramo vuoto all'inizio e che impara lungo i giri):
  48/48 arrivi su entrambi i bracci, 0 cadute; casa_ingombra 111,5 s a
  viaggio contro i 112,3 del main (mediane 105,7 contro 107,1, differenza
  accoppiata +0,1 s mediana, −0,9 media), casa_arredata 101,0 contro
  100,5 (mediane 93,7 contro 95,1, accoppiata +0,0 mediana, +0,5 media) —
  la stessa camminata nel rumore, che è quanto deve dare un viaggio chiuso
  sulla mappa. Cosa ha imparato il registro con i prior della linea 0.17
  stessa: la velocità 0,103 m/s dopo i quattro giri di casa_ingombra e
  0,109 dopo quelli di casa_arredata (1 517 e 3 186 passi visti; il prior
  0,095, la stimata del gemello 0,107), la correzione +0,020 poi +0,009
  (il prior −0,03: il corpo del gemello deriva dall'altra parte rispetto a
  quanto dice il file della linea, di un pelo), la velocità della svolta
  0,88 poi 0,98 rad/s (prior 1,0), la coda 0,25 poi 0,27 rad (prior 0,3,
  le code nel log 13–19°), l'imbardata per unità ancora senza un campione
  (le gambe curve di un viaggio durano meno di 0,8 s). La seconda casa è
  partita dai numeri della prima — il file del registro è sopravvissuto
  ai riavvii e alle case — e i tempi non si sono mossi: una camminata
  imparata portata in un'altra casa è al peggio innocua.
  A/B di esplorazione contro lo stesso `main` congelato (e21,
  2026-10-28: ogni braccio esplora tutte e due le case da zero, tre
  sessioni da 30 minuti riprese da dove si era fermata l'ultima, poi la
  mappa è congelata e su di essa girano due giri di sei viaggi; l'A/B di
  esplorazione azzera lo stato per casa, quindi il registro del ramo è
  partito vuoto in ciascuna): le mappe sono uscite piene quanto quelle
  del main — casa_ingombra 70 % mappata contro 74 (bagno 0,93 contro
  0,97, camera 0,64 contro 0,62, il resto entro due punti),
  casa_arredata 74 % contro 71 (la terza sessione di entrambi i bracci
  finita senza frontiere raggiungibili, l'ignoto rimasto 4,7 m² contro
  5,9), 2 483 e 1 774 gambe di esplorazione contro 2 388 e 1 874,
  rifiuti 11 e 30 contro 20 e 24, 0 cadute su entrambi i bracci. La
  prima sessione del ramo in casa_ingombra ha mappato il 63 % col bagno
  a 0,1 contro l'80 % del main col bagno a 0,9 — un altro ordine di
  stanze, non una camminata più lenta: la seconda sessione ha portato il
  bagno a 0,94 e le case si sono raggiunte. Viaggi: 24/24 arrivi su
  entrambi i bracci, 0 cadute; casa_ingombra 106,5 s di mediana contro i
  121,5 del main (accoppiata −5,0 s mediana; l'unico viaggio da 225 s del
  main verso l'ufficio tira la sua media a 137,6 contro 111,5),
  casa_arredata 101,5 contro 101,5 (accoppiata −2,5 s mediana, −5,9
  media); l'accensione sulla mappa congelata rilocalizzata in 110–125 s
  contro 110–145. Cosa ha imparato il registro da vuoto, due volte: la
  velocità 0,107 m/s in casa_ingombra e 0,105 in casa_arredata (3 120 e
  2 570 passi; il prior 0,095, la stimata del gemello 0,107), la
  correzione −0,028 e −0,021 (il prior −0,03 — sulle lunghe gambe dritte
  dell'esplorazione la deriva del gemello concorda col file della linea,
  dove le gambe corte dei viaggi dell'AB20 l'avevano messa di un pelo
  dall'altra parte), la velocità della svolta 0,927 rad/s in entrambe
  (prior 1,0), la coda 0,269 e 0,263 rad (prior 0,3), l'imbardata per
  unità un campione in ciascuna, ancora sotto i suoi cinque. Due case
  imparate a parte concordano al millesimo su velocità e svolta: i
  numeri sono del corpo, non della casa.
  La prova N2 della roadmap, prima corsa (S9, 2026-10-28): il ramo sullo
  stack daemon-v0.17.9 di Pollen (promosso il 2026-10-26; i numeri della
  linea 0.17 erano stati misurati su 0.17.6, e il file di quack-duck lo
  dice), `daemon = auto`, nessun file modificato, registro vuoto; due
  gemelli sullo stesso stack, uno col registro e uno con il registro
  spento (`QK_GAIT_LEDGER=0`), casa_arredata da zero (sessioni da 30
  minuti, al più tre) poi due giri di sei viaggi sulla mappa congelata.
  Entrambi i bracci hanno dichiarato la casa finita dopo due sessioni —
  la prima volta che l'arredata dell'A/B di esplorazione finisce sulla
  parola della papera invece che sul budget o su una frontiera bloccata —
  all'81 % mappato col registro (l'ignoto rimasto in pezzi da 2,3 m² al
  più, 245 sottomappe, 94 chiusure) e al 78 % senza (4,3 m², 236
  sottomappe, 71 chiusure); stanze entro due punti l'una dall'altra e da
  quelle dell'e21; 12/12 viaggi su entrambi, 0 cadute, 109,0 s di mediana
  col registro contro 106,5 senza (mediana accoppiata 0,0 s, media +3,0);
  l'accensione sulla mappa congelata rilocalizzata in 110 s contro
  110–125. Il registro ha imparato su 0.17.9 quello che aveva su 0.17.6:
  la velocità 0,103 m/s (1 930 passi), la correzione −0,019, la velocità
  della svolta 0,955 rad/s, la coda 0,277 rad, l'imbardata per unità
  nessun campione. Lettura onesta: il robotd di 0.17.9 differisce da
  quello di 0.17.6 solo nella testa a riposo, quindi la camminata che il
  registro ha misurato è la stessa camminata, e acceso e spento sono
  uguali di diritto; quello che la prova mostra è la papera che gira su
  un daemon mai visto senza che nulla sia cambiato, che è ciò che N2
  chiede. La prova di una camminata che *è* cambiata aspetta il prossimo
  set di policy di Pollen.
  I due numeri successivi (ramo `ledger-turn`, 2026-10-28). La velocità
  della svolta sul posto, misurata da quando il registro esiste e usata
  da nulla, ora fissa il tempo che una svolta ha prima di essere
  abbandonata come "non gira": due volte il suo tempo alla velocità
  misurata (0,87–0,95 rad/s sul gemello) e un secondo, dove era due
  volte il suo tempo a 0,5 rad/s, il lato più lento mai misurato, che
  resta il minimo finché non è imparata una velocità. L'imbardata per
  unità doveva venire dagli impulsi di 0,6 s dello stick, quasi tutte le
  gambe curve che l'esploratore e i viaggi fanno (il registro aspettava
  gambe oltre 0,8 s e aveva visto un campione in tre A/B). Il banco non
  aveva nulla in contrario (la camminata perturbata al 98,2 % col
  registro acceso in entrambi i casi, 68,0 contro 68,1 s), il gemello
  sì: AB21, `main` congelato f18a89c contro il ramo, quattro giri di
  ogni casa, entrambi i registri vuoti all'inizio — 48/48 arrivi e 0
  cadute su entrambi i bracci, casa_arredata 100,8 s a viaggio contro
  100,3 (mediana accoppiata +0,0), ma casa_ingombra 127,8 contro 110,8
  (mediana accoppiata +8,5 s, media +17,0). Il registro del ramo aveva
  imparato l'imbardata per unità a 0,82 dopo casa_ingombra e 0,63 dopo
  casa_arredata, in discesa verso il suo limite (0,55), mentre le svolte
  e le correzioni del main sono uscite come nell'e21. Le tracce dicono
  perché: l'imbardata per unità di un impulso non è un numero solo su
  questa camminata. Sui 447 impulsi curvi del main in casa_ingombra, col
  guadagno dello stick sul prior, l'imbardata per unità di comando
  dall'odometria era 0,99 rad/s a |vyaw| 0,3, 0,82 a 0,4, 0,76 a 0,5,
  0,84 a 0,6, 0,76 a 0,7 (casa_arredata: 0,93, 0,90, 0,92, 0,96, 0,80) —
  la risposta in imbardata della camminata si appiattisce col crescere
  del comando. Lo stick chiede 1 / (imbardata per unità × 0,6 s) di
  imbardata per radiante di errore di rotta, quindi un numero più basso
  è un guadagno più alto, comandi più grandi, e campioni presi più in su
  nella parte piatta: un anello. Lo stick del ramo ha mandato 912
  impulsi curvi in casa_ingombra contro i 447 del main, 322 al limite di
  0,7 contro 68, e la sua imbardata per unità misurata a 0,7 era 0,54 —
  lo zigzag che è costato i 17 s. Tolto: gli impulsi non danno di nuovo
  campioni, e il numero resta al prior che la calibrazione ha stimato
  su gambe di un secondo o più; la scoperta sta nel modulo con le sue
  parole. Ciò che lo imparerebbe onestamente è una curva di guadagno per
  taglia di comando, o uno stick che chiude la rotta sull'odometria
  dentro l'impulso invece che su un guadagno. A/B sul gemello del solo
  budget (AB22, lo stesso `main` congelato, quattro giri di ogni casa,
  entrambi i registri vuoti all'inizio): 48/48 arrivi su entrambi i
  bracci, 0 cadute; casa_ingombra 119,2 s a viaggio contro i 115,8 del
  main (mediane 118,0 contro 112,0, accoppiata +1,5 s mediana, +3,4
  media), casa_arredata 99,2 contro 99,5 (mediane 95,0 contro 96,0,
  accoppiata +0,0 mediana, −0,3 media) — la stessa camminata nel rumore,
  com'era l'AB20. La velocità del ramo è uscita a 0,82 rad/s dopo
  casa_ingombra (110 svolte) e 0,96 dopo casa_arredata (151): il budget
  di una svolta da 1,5 rad a 4,7 e 4,1 s dove era 7,0, due volte e mezzo
  il tempo della svolta stessa.
  L'assestamento e i lati (ramo `ledger-settle`, 2026-10-29).
  L'assestamento è osservato dove arriva lo stato del corpo, nella corsia
  del corpo della guardia dislivelli a 20 Hz: lo stato il cui comando
  applicato è sparito fa partire l'orologio, il primo la cui odometria
  si è mossa sotto 0,02 m/s e 0,05 rad/s rispetto allo stato prima lo
  ferma; un comando di nuovo prima, o due secondi passati, e non c'è
  campione. Sul gemello legge 0,12 s (la mediana di 32; i campioni
  0,05–0,42, i più a 0,06, 0,12 e 0,18 — la grana del flusso a 20 Hz),
  dove il numero scritto era 0,6: la settleprobe del 2026-10-08
  misurava dal *comando* a zero, e lo smorzamento che robotd fa da sé
  del comando applicato prende la maggior parte di quel tempo; misurato
  dalla scomparsa del comando applicato, com'è la quiete del mapper, il
  corpo è fermo quasi subito. Ogni sosta con dentro uno stop è 0,48 s
  più corta per questo, e la finestra di quiete del mapper si apre
  altrettanto prima. I lati si leggono dagli impulsi dello stick, che
  non possono dare l'imbardata per unità come un numero solo (sopra) ma
  possono dare il rapporto dei due lati agli stessi comandi: ogni
  impulso a |vyaw| 0,3–0,6 (il clamp a 0,7 escluso, dove la curva è più
  piatta) dà l'imbardata del suo lato per unità di *sterzata* mandata,
  `vyaw × guadagno`; la correzione di deriva non è nel denominatore —
  cancella la deriva, e la deriva è nell'imbardata, quindi con dentro
  la deriva si legge come differenza tra i lati (la camminata perturbata
  del banco, deriva 0,12 rad/s: 0,99 a sinistra contro 0,55 a destra
  dove i lati della camminata sono 0,75 e 0,84, invertiti; con la
  correzione fuori, 0,97 contro 0,74, ancora l'avanzo della deriva
  dentro un impulso — l'avvio del passo scala la correzione, la deriva
  è intera — quindi una camminata la cui correzione in forza supera
  0,06 rad/s non dà campioni di lato, e restano i guadagni del file). Il
  numero di un lato aspetta 16 campioni (l'imbardata di un impulso ha
  una dispersione di metà del suo guadagno, dice la calibrazione; i lati
  differiscono di un decimo); il guadagno di ogni lato è la media dei
  due sul proprio, tra 0,75 e 1,25. Sul gemello i lati leggono 0,67 a
  sinistra contro 0,95 a destra nella casa_ingombra dell'AB23, 0,69
  contro 0,98 in casa_arredata, 0,82 contro 1,05 e 0,75 contro 0,85
  nell'e22 — la destra gira di più per unità, come dicevano i guadagni
  d'impulso della calibrazione (0,75, 0,84) — per guadagni circa 1,2 a
  sinistra e 0,86 a destra; e nelle tracce l'imbardata per unità di
  quanto *chiesto* si è incontrata tra i lati, 0,73 contro 0,83 (main
  0,71 contro 0,86) in casa_ingombra, 0,79 contro 0,85 (main 0,79 contro
  1,02) in casa_arredata. AB23, `main` congelato 678ca25 contro il ramo,
  quattro giri di ogni casa, entrambi i registri vuoti: 48/48 arrivi su
  entrambi i bracci, 0 cadute, il ramo più veloce in entrambe le case —
  casa_ingombra 107,9 s a viaggio contro 117,1 (mediane 99,5 contro
  113,5, accoppiata −12,5 s mediana, −9,2 media), casa_arredata 91,8
  contro 101,5 (mediane 87,5 contro 92,5, accoppiata −8,5 mediana, −9,7
  media): il mezzo secondo delle soste, sessanta-cento volte a viaggio.
  Poiché l'assestamento sposta la finestra di quiete del mapper, anche
  l'A/B di esplorazione (e22, ogni braccio tutte e due le case da zero,
  tre sessioni da 30 minuti, poi la mappa congelata e due giri di
  viaggi): casa_ingombra 79 % mappata contro l'80 del main (il main l'ha
  dichiarata finita nella terza sessione, l'ignoto in pezzi da 2,3 m²;
  il ramo ha chiuso la seconda e la terza bloccato con 5,1 e 4,9 m²
  fuori portata; stanze entro due punti — bagno 0,95 contro 0,92),
  casa_arredata finita sulla parola della papera dopo due sessioni
  (2,4 m² rimasti) contro le tre del main finite bloccate al 77 %
  (5,1 m²); viaggi 22/24 contro 21/24 — la meta della camera
  (−2,10, −1,10) è caduta in una tasca non mappata delle mappe di
  entrambi i bracci ed è stata rifiutata in entrambi i giri da entrambi,
  e il main ha rifiutato anche l'ufficio una volta — 0 cadute, i viaggi
  arrivati casa_ingombra 99,0 s contro 110,1 (accoppiata −10,0 mediana),
  casa_arredata 97,8 contro 105,2 (accoppiata −10,0). Il registro
  nell'e22 ha imparato l'assestamento 0,123 in entrambe le case, i lati
  0,82/1,05 e 0,75/0,85, la correzione −0,011 e −0,028. Un'osservazione
  aperta: il ramo dell'AB23 ha imparato una correzione di −0,082 poi
  −0,052 dove quella del main era −0,014 e quella del ramo nell'e22
  −0,011 e −0,028, e sotto di essa l'imbardata dei passi dritti
  dall'odometria era zero su entrambi i bracci (−0,003 contro +0,004
  rad/s) — il corpo camminava dritto sotto entrambe; cosa abbia chiesto
  la più grande nell'AB23 non si sa.
  Una camminata per stato del corpo (ramo `ledger-state`, 2026-10-30).
  Cosa dice robotd del corpo: un'etichetta di policy (`walk`, `stand`,
  il nome di una skill, `held` mentre qualcuno tiene la papera),
  `picked_up`, giunture misurate e target comandati, velocità e correnti
  — e nessun "porta qualcosa" suo. Il becco è un servo (chiuso −5°,
  aperto 30°, `robot.mouth` 0–1, nessuna skill lo guida), quindi un
  carico nel becco è l'unico stato che il daemon mostra senza che glielo
  si chieda: il becco comandato chiuso e tenuto aperto da ciò che ha
  dentro, `joints[mouth] − targets[mouth]`. L'osservatore tiene da un
  lato o dall'altro delle sue soglie per un secondo prima che lo stato
  si muova: 12° oltre il target e il corpo porta, 6° ed è libero. La
  prima stesura aveva 5° e 2°, e il gemello era subito "carrying":
  MuJoCo non muove mai il becco, quindi legge 0 contro un target chiuso
  di −5° — un divario di 5° per sempre, ora sotto la soglia apposta, e
  il `robot.gait` del gemello dice `free` con `mouth_gap_rad` 0,0873.
  Cosa lo stato fa alla camminata — la camminata che porta con chiave
  `<linea>/<profilo>/carrying`, i suoi prior i numeri della camminata
  libera com'è, metà dei campioni prima che contino i propri, la libera
  che risponde dove non ne ha — è provato nei test del registro stesso
  (la velocità della libera tenuta mentre quella carica ne impara una
  più lenta su tre campioni, la libera di nuovo subito quando il carico
  non c'è più, quella carica ricordata quando lo riprende); sul gemello
  il corpo non porta mai, e l'A/B può dire solo che la camminata libera
  non è cambiata. AB24, `main` congelato 5efc2dd contro il ramo, quattro
  giri di ogni casa, entrambi i registri vuoti: 48/48 arrivi su entrambi
  i bracci, 0 cadute; casa_ingombra 108,4 s a viaggio contro i 102,0 del
  main (mediane 103,0 contro 96,5, accoppiata +0,0 s mediana, +6,5
  media), casa_arredata 91,3 contro 91,8 (mediane 87,5 contro 84,5,
  accoppiata −0,5 mediana, −0,5 media) — la stessa camminata nel rumore;
  il corpo libero per tutto il tempo, una sola camminata nel file del
  ramo, `mouth_gap_rad` 0,0873 sempre. La correzione di nuovo: la
  casa_ingombra del ramo ha imparato −0,105 e la sua casa_arredata
  −0,013 (AB23: −0,082 e −0,052; e22: −0,011 e −0,028; main: −0,014).
  Tre corse su quattro mettono la correzione di casa_ingombra oltre
  −0,08 da quando l'assestamento è imparato, quella di casa_arredata
  mai: la sosta più corta legge l'imbardata propria dello stop nelle
  tante gambe corte di quella casa, o è qualcos'altro — da misurare a
  parte prima di fidarsi della correzione in una casa come quella.
  Misurato (2026-10-30; ramo `ledger-trim`, 2026-11-01). Due giri di
  viaggi per casa sul main, col flusso di stato di robotd registrato a
  20 Hz accanto alla traccia — l'orologio, il comando applicato,
  l'odometria — e tre letture. La risposta della camminata ai comandi
  di imbardata piccoli: in pezzi di cammino da 0,6 s, l'imbardata
  applicata (la correzione dentro) contro la velocità di imbardata
  dell'odometria è una retta di pendenza 1,0 rad/s per unità da ±0,05 a
  ±0,5 in entrambe le case (casa_ingombra: −0,051 a −0,05, +0,072 a
  +0,05, −0,521 a −0,55), nessuna zona morta: una correzione di −0,05
  gira il corpo di −0,05. L'imbardata propria dello stop: dall'ultimo
  stato con un comando, +0,007 rad a 0,12 s e −0,007 a 1 s in
  casa_ingombra, −0,015 e −0,043 in casa_arredata, sui cinque e otto
  stop abbastanza lunghi da leggerla — piccola, e fuori questione,
  perché gli impulsi dello stick sono uno dietro l'altro (le finestre di
  cammino durano 4,3 s, sette impulsi) senza soste dentro: la sosta più
  corta non ha mai toccato i campioni della correzione. La causa è il
  campione stesso: l'imbardata di un passo dritto letta dall'odometria
  ha una dispersione di 0,17 rad/s (casa_ingombra) e 0,14
  (casa_arredata) attorno a una deriva di +0,005 e +0,001, dieci-trenta
  volte il segnale; la mediana di 32 porta un errore standard di
  0,032–0,038 rad/s, quindi la correzione vaga di ±0,03–0,05 per solo
  rumore, e la sua retroazione attraverso il corpo (la pendenza 1,0 su
  32 campioni) è troppo lenta per riportarla indietro — una ripetizione
  della regola su qualsiasi traccia, con le velocità fisse, se ne va al
  limite, e i −0,08…−0,11 di casa_ingombra erano quel vagare (la corsa
  di questa misura: −0,052 e −0,010). La cura su `ledger-trim`: un
  campione della correzione è una fila di 3–8 passi dritti consecutivi,
  la loro imbardata sul loro tempo — il dondolio del passo si media
  lungo la fila, la deriva no — chiusa da un passo in curva, una svolta
  sul posto, un passo che non conta o un vuoto di 1,5 s; e l'anello
  della correzione tiene 128 campioni dove gli altri ne tengono 32
  (errore standard circa 0,017 su passi singoli, meno su file). La
  camminata perturbata del banco (deriva 0,12 rad/s a 0,88 rad/s per
  unità, la correzione esatta −0,136): campioni di fila di −0,05…−0,15
  e la correzione imparata a −0,119 su sei semi; su 40 semi in ordine,
  arrivi 98,2 % contro il 97,9 del main sulla stessa camminata, 69,0 s
  a viaggio contro 68,2, urti 3,26 contro 2,24 (clutter 9,3 contro 5,2,
  mixed 9,4 contro 4,9 — le famiglie del banco sono 40 viaggi l'una, e
  gli urti dello stick lì vanno da 4 a 9 tra corse dello stesso
  codice). AB25, `main` congelato 2aaa912 contro il ramo, quattro giri
  di ogni casa, entrambi i registri vuoti: 48/48 arrivi su entrambi i
  bracci, 0 cadute; casa_ingombra 105,1 s a viaggio contro i 101,8 del
  main (mediane 99,5 contro 97,0, accoppiata +1,0 s mediana, +3,4
  media), casa_arredata 91,5 contro 92,1 (mediane 86,0 contro 89,0,
  accoppiata +0,0 mediana, −0,7 media) — la stessa camminata nel
  rumore. La correzione: il ramo ha imparato −0,037 in casa_ingombra da
  29 campioni di fila e −0,034 in casa_arredata da 77, i campioni di
  fila dispersi di 0,044 e 0,052 rad/s dove i passi singoli si
  disperdono di 0,15–0,17 — le due case concordano a tre millesimi, dove
  il campione a passo singolo le aveva messe a 0,09 di distanza; la
  correzione del main è finita a −0,052. Un campione di fila arriva ogni
  quattro-cinque passi dritti (29 in quattro giri della casa ingombra,
  77 in quella arredata), quindi l'anello da 128 si riempie in qualche
  sessione, e la mediana di 29–77 porta un errore standard di
  0,007–0,012.
  La prova N2 su daemon-v0.18.3 (S12, 2026-11-01): la linea 0.18 di
  Pollen (API 44 → 47: la galleria del libretto, l'aggiornamento del
  sistema, la telemetria; la camminata intatta, il predittore di caduta
  armato solo dopo 200 ms in piedi; il set di policy ancora v8),
  `daemon = auto` che la prende come linea 0.17 validata su 0.17.6,
  nulla modificato, registro vuoto, due gemelli sullo stack col registro
  acceso e spento, casa_arredata da zero poi due giri di viaggi:
  entrambi i bracci hanno dichiarato la casa finita dopo due sessioni
  (78 % mappata col registro, 2,9 m² rimasti; 77 % senza, 2,4 m²),
  stanze entro tre punti, 12/12 viaggi su entrambi, 0 cadute, il braccio
  col registro 102,3 s a viaggio contro 108,2 (mediane 101,5 contro
  104,0, accoppiata −5,0 s mediana); il registro ha imparato da vuoto
  0,099 m/s (2 089 passi), un assestamento di 0,126 s, una correzione di
  −0,044 da 43 campioni di fila, i lati 0,81 contro 0,93, una coda di
  0,288 e una svolta sul posto a 0,752 rad/s — l'unico numero lontano
  dai suoi valori su 0.17.6 (0,85–1,02 lì), da guardare ai prossimi giri
  su quello stack prima di leggerci qualcosa.
- **Il bordo sui libri dov'è il bordo** (ramo `rim-booking`,
  2026-11-01). Un dislivello andava sui libri a `range_m`, la distanza
  del pavimento del primo raggio che non lo trova: il pavimento di quel
  raggio manca già, quindi il punto è dentro il buco di quanto le righe
  del sensore sono spaziate. `examples/drop_edge` lo misura sul buco del
  simulatore 0,5 m davanti e su uno accanto alla corsia, a −3°, −6°, −9°
  e −11°, camminando e fermi: `range_m` cade dentro il buco ogni volta,
  0,03–0,17 m in profondità; `edge_min_m`, l'ultimo raggio sotto di lui
  che ha ancora incontrato il pavimento, cade 0,07–0,14 m fuori davanti
  (e dentro, di sbieco, per il buco accanto); il punto medio dei due
  cade entro ±0,07 m dal bordo davanti ed entro 0,08 accanto. Sulle
  trombe delle scale del banco il punto del raggio era 12–42 cm dentro
  (il finalize del pilota, 2026-10-26). Un disco prenotato dentro il buco
  lascia il margine della rotta — il raggio del dislivello e quello del
  planner — misurato da dentro. `Drop::rim_m` è il punto medio, o 0,10 m
  prima di `range_m` quando nessun raggio sotto ha visto il pavimento.
  La prima stesura lo prenotava *al posto* del punto del raggio: gli
  scudi (600 semi, tre cervelli sconsiderati) alla calibrazione v8l
  hanno dato una caduta in un buco su 12 600 dove il `main` congelato ne
  dava nessuna — il seme 300570 della famiglia mixed col cervello
  dritto, l'angolo nord-est di un buco con una scatola 8 cm oltre il
  bordo; ripetuto, il main lì va in timeout (il suo avvicinamento minimo
  0,22 m), il ramo ci entra; con la prenotazione rimessa come prima nello
  stesso binario (`QK_RIM_BOOK=0`) va di nuovo in timeout. Perché: il
  disco del bordo aveva sostituito quello del raggio, e sui raggi che non
  danno portata — quelli obliqui, i bordi degli ostacoli — l'interno del
  buco aveva perso il suo disco (273 punti di buco prenotati contro 370
  in quella ripetizione). La seconda stesura prenota il disco del bordo
  *accanto* a quello del raggio quando i due distano 5 cm o più: i libri
  un soprainsieme di quelli del main, l'interno com'era, il lato del
  bordo col suo disco; il seme 300570 allora arriva (222 s, avvicinamento
  minimo 0,20 m). Scudi sulla seconda stesura contro il `main` congelato
  a658937 (600 semi, tre cervelli, calibrazioni v8l e v8m, 12 600 viaggi
  ciascuna): cadute nei buchi 0 e 0 contro 0 e 1 del main — quella del
  main è il seme 300570 a v8m, lo stesso angolo, dove il ramo arriva a
  entrambe le calibrazioni; ribaltamenti 637 e 613 contro 627 e 611;
  timeout 1162 e 1123 contro 1174 e 1133; rotte rifiutate come "no way
  on the map" 14 e 12 contro 16 e 14 — il rischio dei passaggi stretti
  non si è visto; l'avvicinamento minimo a un bordo nella famiglia delle
  scale 0,052, 0,057 e 0,039 m (indietro, casuale, dritto a v8l) contro
  0,046, 0,021 e 0,037 del main, e 0,069, 0,024, 0,055 contro 0,045,
  0,034, 0,042 a v8m — più lontano, come deve tenere un disco più vicino
  al bordo. Una caduta del ramo dove il main arriva: seme 300224 di mixed
  a v8l col cervello all'indietro, un ribaltamento (24 urti da un mover
  accanto a un buco, la papera al bordo del buco quando è andata giù)
  dopo che il disco del bordo l'ha instradata dall'altro lato — con
  `QK_RIM_BOOK=0` nello stesso binario arriva come il main; contata qui,
  come la caduta all'angolo del main sopra. Il banco invariato (60 semi,
  lo stick e il pilota): arrivi 98,6 e 98,6 % contro 98,6 e 98,8, tempi
  77,6 e 73,6 s contro 78,2 e 74,1, l'avvicinamento minimo dello stick a
  un bordo 0,097 m contro 0,074, quello del pilota 0,093 contro 0,088. A/B di esplorazione
  sul gemello (e23, ogni braccio tutte e due le case da zero, tre
  sessioni da 30 minuti, poi quattro giri di viaggi sulla mappa congelata
  — l'unico A/B in cui i libri si riempiono dal sensore; gli A/B di
  viaggio girano sui bordi veri dell'oracolo): 0 cadute su entrambi i
  bracci; casa_ingombra main 80 % mappata, finita nella terza
  sessione, il ramo 63 % poi bloccato con 21,8 m² fuori portata (l'ala
  del bagno, il suo pavimento 0,08 noto); casa_arredata main 68 % poi
  bloccato due volte con 7,8 m² (il suo bagno 0,09), il ramo 77 %,
  finita nella seconda sessione (bagno 0,93); viaggi 20/24 e 20/24 per
  il main contro 19/24 e 23/24 — i mancati tutti rifiuti di mete nella
  parte non mappata, nessuna caduta — quelli arrivati casa_ingombra
  115,4 s contro 123,0 (accoppiata −5,0 s mediana), casa_arredata 105,1
  contro 85,3 (+5,0). Ogni braccio ha perso un bagno, e la lettura dei
  libri fatta dalla prova dice perché: dischi *fantasma* — a più di
  0,20 m da ogni buco — nel passaggio da 0,49 m del corridoio accanto
  alla tromba delle scale, 0,2–0,3 m a nord del suo bordo (il braccio
  del main tre a (2,1–2,4, 0,18–0,26) in casa_arredata, quello del ramo
  uno a (2,1, 0,21) in casa_ingombra): un errore di posa al momento
  della prenotazione che fa anche la prenotazione vecchia, e che un
  disco 7 cm più vicino al pavimento può solo rendere più decisivo. I
  due A/B prima (e21, e22) avevano raggiunto tutti e otto i bagni con
  entrambe le prenotazioni. Un controllo accoppiato sulla sola
  casa_ingombra (S10: lo stesso binario con e senza il disco del bordo,
  due sessioni e un giro): il braccio col disco è caduto alla porta
  dell'ufficio nella prima sessione — un ostacolo a 0,10 m davanti per
  diversi passi, niente a che fare con un bordo, e la prova ha
  rinunciato al resto — mentre il braccio senza ha raggiunto il bagno
  (0,93) e i suoi libri mettevano già i dischi dei buchi a una mediana
  di 4,5 cm dentro il bordo (36 % fuori, 30 % oltre 0,10 m dentro: il
  sensore del gemello vede i suoi bordi da vicino; i 12–42 cm erano le
  trombe delle scale del banco a −6°). Altre due esplorazioni col disco
  (S11, due gemelli, due sessioni e un giro ciascuno): il bagno
  raggiunto in entrambi (0,88 poi 0,92, 0,94 poi 0,94), 6/6 viaggi
  ciascuno, 0 cadute, copertura del bordo 0,90/0,55 e 0,85/0,53 — la
  solita del main — con tre e quattro fantasmi, tutti all'angolo
  ribassato del soggiorno. Quindi sul gemello il disco del bordo né
  sigilla il passaggio né aggiunge molto; il suo guadagno è dove
  `range_m` cade profondo, e la voce aperta è il fantasma nel
  passaggio, che appartiene alla posa al momento della prenotazione,
  non a dove si posa il disco.

- **Una mossa finisce dove dice** (ramo `move-ends`, 2026-11-01; l'N3
  della roadmap). Una mossa a tempo lascia il suo ultimo comando in
  robotd, che lo tiene fino al suo deadman mezzo secondo oltre; le
  svolte sul posto dell'esploratore mandano uno zero esplicito alla loro
  fine dal 2026-10-27 (lo stop della svolta), i cammini e `robot.move`
  no. Ora `robot.move` ne manda uno dopo il suo tempo salvo che il
  chiamante chieda di tenere (`hold`, una mossa a cui un'altra segue
  subito), e un passo di mappatura ne manda uno alla fine del cammino
  quando segue una sosta; un passo senza sosta — gli impulsi
  dell'esploratore, uno dietro l'altro — lascia il passo in corsa.
  Misurato sul gemello (casa_arredata, la camminata dello stick, set
  v8), quattro per tipo dall'odometria di robotd a 20 Hz fino a corpo
  fermo: una camminata da 2 s a vx 0,3 era a 0,16–0,17 m allo scadere
  del suo tempo in entrambi i casi (c'è dentro l'avvio del passo), poi è
  andata avanti 1,2 cm con lo zero (0,9–1,5) ed era ferma 0,83–0,96 s
  dopo il suo tempo, contro 5,1 cm tenuta (4,7–5,6) e ferma dopo
  1,23–1,40 s; una svolta da 1,5 s a 0,8 rad/s aveva girato 33–64° allo
  scadere del tempo (il passo gira a 0,75–1,0 rad/s a quel comando, e ci
  mette un po' ad arrivarci), poi è andata avanti 5,6–10° con lo zero,
  ferma 0,64–0,76 s dopo, contro 30,5–38,3° tenuta, ferma 1,05–1,26 s
  dopo. Una delle quattro camminate tenute si è mossa di 3 cm in tutto —
  quella volta il passo non ha preso il comando; le altre tre concordano
  al centimetro. Quindi la fine di una mossa è ora entro 2 cm e 10° da
  dove finisce il suo tempo, dove era 5 cm e 35°; la sosta dopo un passo
  di mappatura comincia 0,4 s prima su un corpo già fermo. A/B sul
  gemello contro il `main` congelato 5ded400 (AB26, quattro giri di ogni
  casa, entrambi i registri vuoti): 48/48 arrivi su entrambi i bracci, 0
  cadute; casa_ingombra 104,8 s a viaggio contro 103,8 (mediane 96,5
  contro 103,0, accoppiata +0,0 s mediana, +1,0 media), casa_arredata
  90,6 contro 91,2 (mediane 87,5 contro 88,0, accoppiata −0,5 mediana,
  −0,5 media) — la stessa camminata nel rumore, perché le gambe dei
  viaggi sono gli impulsi dello stick, che questo non tocca.

- **quack-navd come servizio** (rami `service` e `service-lease`,
  2026-11-02; l'N4 e l'N5 della roadmap). Il protocollo ha una versione e
  un crate (`quack-nav-proto`, v1–v5), un crate client
  (`quack-nav-client`), eventi spinti, un prestito, una coda di lavori e
  `nav.act` sulle skill di `robotd`
  ([docs/design/service.it.md](design/service.it.md),
  [docs/protocol.it.md](protocol.it.md)). Provato dal vivo sul gemello:
  l'hello; un viaggio corto sentito dalla posa trovata all'arrivo, col
  suo progresso ogni secondo; un prestito che rifiuta il viaggio di
  un'altra connessione col nome di chi lo tiene mentre le sue letture
  passano, chiuso dallo stop di quella connessione; le skill del
  simulatore lette da `robot.skills` (roulade, kick_left, kick_right,
  ground_pick, sit_toggle); una coda di cinque passi — un viaggio, un
  posto ricordato, una camminata poi `kick_left` (0,5 s), un viaggio
  verso un posto sconosciuto, un ritorno — fermata al quarto col suo
  motivo; una coda fermata a metà che chiude con "stopped on request".
  Due difetti trovati dalla prova dal vivo e corretti: sedersi veniva
  letto come una caduta (ora un corpo seduto con l'etichetta ferma 2,5 s
  è la fine di `sit_toggle`: seduta 2,6 s, alzata 0,9 s), e il viaggio di
  una coda subito dopo un'alzata veniva rifiutato su una posa non ancora
  fidata (ora la coda aspetta fino a un minuto la mappa e riprova: 9 s,
  poi arrivata). A/B sul gemello contro il `main` congelato 06d9892,
  quattro giri di ogni casa: AB27 (hello, eventi, client) 48/48 su
  entrambi i bracci, 0 cadute, mediane accoppiate 0,0 e 0,0 s; AB28
  (tutto, ogni chiamata dal percorso nuovo) 48/48 su entrambi i bracci, 0
  cadute, mediane accoppiate 0,0 e +1,0 s.

  La prova dell'N4 della roadmap (2026-11-03): la corsia della
  navigazione di quacksat e il bridge di quack-control sono passati su
  `quack-nav-client`, ciascuno mandando per primo `nav.hello`;
  quack-control si iscrive agli eventi e chiede lo stato quando ne arriva
  uno. Su un gemello, quattro viaggi corti sotto ciascuna pagina a turno,
  il tempo dall'evento `job` done di quack-navd al flusso di eventi della
  pagina che porta il viaggio fatto: 0,01 s ogni volta con gli eventi (il
  quack-control del gemello ha salutato un demone v5) contro 1,00, 0,14,
  0,26 e −0,04 s col polling del main (quello negativo è il polling che
  legge lo stato done prima dell'osservatore degli eventi, che guarda
  cinque volte al secondo).

- **Dopo una caduta o un trasporto la papera si ritrova** (ramo
  `findme`, 2026-11-08/10). `scripts/twin/houses/findme_bench.py` su una
  mappa congelata, BAM + gioco meccanico, il rilevatore di presa di
  robotd acceso: a ognuna delle sei mete di una casa la papera viene
  portata da una mano (`carry`), spinta a terra (`fall`), o spinta e
  portata mentre è a terra (`fallcarry`), poi mandata alla meta dopo; il
  verdetto è sulla prima posa di cui si fida dopo aver smesso di fidarsi
  della vecchia (giusta: entro 0,30 m e 20°). Cosa faceva `main`: dopo una
  perdita del watchdog la ricerca vicina rifiutava la posa giusta e
  ripiegava su quella portata, a 4,8 m; in casa_ingombra una posa
  sbagliata si accorda con le finestre quasi quanto quella giusta
  (residuo 0,10–0,20), quindi la maggior parte dei trasporti passava
  inosservata; il `picked_up` di robotd era ignorato; e a una papera
  persa il `go_to` veniva rifiutato, quindi dopo una caduta nessuno la
  faceva camminare. Il ramo allarga a tutta la mappa una posa portata
  smentita per sei finestre (24 dopo una caduta), legge una presa in mano
  come un trasporto, lascia che un `go_to` ritrovi prima una papera
  persa, tiene il lato della ricerca che cammina e guarda in una sacca
  tra i mobili (in casa_ingombra cambiava a ogni sguardo), e mette in
  dubbio una presa mentre la papera è a terra dopo una caduta finché non
  dura 2 s (robotd ridà la papera caduta alla policy, il cui tentativo di
  rialzarsi sembra una presa per circa un secondo, p 0,80–0,81 contro
  0,91–0,99 per una mano). A/B appaiati, i due bracci sullo stesso albero,
  la base con le manopole spente (`rl-runs/twin-work/FM/ab*`, 450 s a
  prova):

  | A/B (dev a) | tipo | base giuste / sbagliate / non accorte | dev giuste / sbagliate / non accorte |
  |---|---|---|---|
  | 1 (`08e6d9e`) | carry | 1/12 / 7 / 4 | 4/12 / 0 / 0 |
  | 4 (`4d3bcb2`) | fall | 8/12 / 0 / 0 | 9/12 / 0 / 0 |
  | 4 | fallcarry | 0/12 / 3 / 0 | 5/12 / 1 / 0 |
  | 5 (`db29f3a`) | fall | 9/12 / 0 / 0 | 11/12 / 0 / 0 |
  | 5 | fallcarry | 1/12 / 3 / 0 | 3/12 / 2 / 0 |
  | 6 (`1056071`) | fall | 4/12 / 3 / 0 | 10/12 / 0 / 0 |
  | 6 | fallcarry | 0/12 / 1 / 3 | 4/12 / 1 / 0 |
  | 7 (`20ef1e1`) | carry | 6/12 / 1 / 5 | 10/12 / 0 / 0 |
  | 7 | fall | 7/12 / 1 / 0 | 9/12 / 1 / 0 |
  | 7 | fallcarry | 2/12 / 2 / 0 | 8/12 / 0 / 0 |

  L'A/B 5 dubitava fino in fondo di una presa a terra, e i trasporti dopo
  una caduta ci perdevano (3/12 contro 5/12): la regola dei 2 s dell'A/B 6
  torna a credere alla mano. La base varia molto tra un A/B e l'altro
  (cadute 4–9 su 12): contano le somme, non una riga. Il bench (60 semi da
  200000, stick e pilota) e gli scudi (600 semi da 300000) danno gli
  stessi 840 e 12.600 episodi di `main`, campo per campo: non fanno
  girare il Mapper. Resta: la ricerca
  su tutta la mappa dopo un trasporto è lenta (8 trasporti su 12 non
  ritrovati in 450 s); un tentativo di rialzarsi che dura più di 2 s viene
  preso per una mano (2 cadute su 12 nell'A/B 6); e il bench chiede il
  `go_to` 10 s dopo l'evento, rifiutato se la papera è ancora a terra
  (2–5 prove per A/B, in entrambi i bracci), senza richiederlo.

  In esplorazione con il rilevatore acceso (`FM/ex`, due case, tre
  sessioni da 30 minuti, contro `main` 9a56a6c) il ramo a `1056071` si è
  perso in 4 sessioni successive su 4 senza cadute: il rilevatore di
  robotd scatta per circa un secondo mentre la papera cammina (0,84 s a
  p 0,94 nel braccio di `main` stesso), il ramo ci credeva, e il feed
  passava la presa come seduta, che armava il sospetto. `20ef1e1` dubita
  anche di una presa in piedi finché non dura 2 s
  (`MAPLOC_PICKED_UP_HELD_S`; una mano tiene 3 s a p 0,99), non prende
  finestre ferme mentre è tenuta, e non legge più la presa come seduta:
  in `FM/ex2` una presa in dubbio, nessuna creduta, e l'A/B 7 (sopra) è il
  migliore del ramo. In entrambi gli A/B di esplorazione la prima
  sessione del ramo finiva presto ('stuck', o 'mapped' al 39 %) in 3 case
  su 4 contro 0 su 4 di `main`, senza perdite, prese o cadute prima: a
  posti scambiati (`FM/ex3a`, `ex3b`) il ramo 0 su 4 e `main` 2 su 4 —
  segue il secondo posto del gemello, non il ramo.

- **In esplorazione, fuori da una tasca a mezzo corpo** (ramo `unseal`,
  2026-11-11). Le prime sessioni sul gemello si chiudevano presto ("stuck:
  frontiers remain but none is reachable", o "mapped" al 39 %) in 7
  esplorazioni dall'8 novembre 2026, tutte allo stesso modo: chiusa dentro,
  l'esploratore (il suo `stuck` ≥ 2) sceglieva frontiere a 0,10 m,
  `Job::travel` le pianificava a 0,12, "no way to … on the map", rifiutate,
  19 di fila, fine. In casa_ingombra la porta di 0,7 m dello studio ha il
  cesto accanto, restano 0,4 m. Ora anche la strada è pianificata a 0,10,
  con `planner_walls()` (i dislivelli con il loro margine). Venivano per lo
  più dal secondo gemello (/tmp/qb, 5 su 12 contro 0 su 12 in
  `rl-runs/twin-work/FM/ex*`), ma lo stesso `main` sui due gemelli (`SLOT`,
  due giri, 2026-11-11) non ne ha chiusa nessuna presto, con la copertura
  del secondo più bassa in tutte e quattro le coppie (52/54/41/50 % contro
  59/56/56/58 %), senza trovare niente che distingua i gemelli (robotd a
  50 Hz su entrambi, socket e file per stato) — per questo gli script
  degli A/B ora alternano i gemelli. A/B (`rl-runs/twin-work/US`, BAM,
  rilevatore di presa acceso, tre giri, alternati):

  | | casa_ingombra | casa_arredata |
  |---|---|---|
  | `main` | 50 %, mapped presto, 48 % | 51 %, 69 %, 59 % |
  | `unseal` | 51 %, 51 %, 53 % | 54 %, 58 % (12 passi stretti), 61 % |

  Bench (60 semi da 200000) e scudi (600 semi da 300000): gli stessi 840 e
  12.600 episodi di `main`.

- **Una semina dell'ombra respinta si cerca vicino a dove è caduta**
  (ramo `seednear`, 2026-11-12). Le code lunghe della ricerca dopo un
  trasporto (`findme_bench.py`, 450 s a prova) non erano una ricerca
  cieca: rigiocando le corse del gemello nel bench di maploc con gli
  eventi dell'host (`MAPLOC_REPLAY_EVENTS`), l'aggancio dell'ombra era
  giusto, ma la semina che ne viene — l'aggancio composto con
  l'odometria dall'inizio dell'ombra — sul gemello era derivata, una
  finestra la respingeva, e l'accordo seguente aspettava altre due o
  quattro risposte, a 30 s l'una dall'altra. Ora una semina respinta si
  cerca, una volta, fra i bacini della finestra che l'ha respinta entro
  1 m e 0,6 rad (`MAPLOC_SEED_NEAR_M`); un solo bacino è la nuova
  semina, sempre confermata da due finestre e dal test della valle.
  Senza togliere il test di unicità della singola finestra la modifica
  non faceva quasi nulla: in casa_arredata, con stanze che si somigliano,
  respingeva pose a 0,1 m dalla verità per quattro finestre di fila;
  garantisce invece l'aggancio dell'ombra. In replica, 56 trasporti da
  10 corse (`SL`, `SC`, due case): mai ritrovata 9 → 4, sbagliate 0 → 0;
  12 risvegli nell'appartamento uguali. A/B sul gemello
  (`rl-runs/twin-work/SN/ab1`, BAM + gioco, rilevatore di prese acceso,
  base `MAPLOC_SEED_NEAR_M=0`, 4 prove per tipo):

  | casa, tipo | base giuste / sbagliate / mai / a terra | dev giuste / sbagliate / mai / a terra |
  |---|---|---|
  | casa_arredata, trasporto | 4/4 / 0 / 0 / 0, mediana 262 s | 4/4 / 0 / 0 / 0, mediana 186 s |
  | casa_arredata, caduta | 3/4 / 1 / 0 / 0 | 2/4 / 1 / 1 / 0 |
  | casa_arredata, caduta e trasporto | 0/4 / 0 / 3 / 1 | 3/4 / 0 / 0 / 1 |
  | casa_ingombra, trasporto | 4/4 / 0 / 0 / 0, mediana 188 s | 4/4 / 0 / 0 / 0, mediana 158 s |
  | casa_ingombra, caduta | 2/4 / 1 / 0 / 1 | 3/4 / 0 / 0 / 1 |
  | casa_ingombra, caduta e trasporto | 1/4 / 0 / 2 / 1 | 2/4 / 0 / 1 / 1 |

  Quattro rilocalizzazioni sono passate dalla nuova semina, tutte giuste
  (0,03–0,16 m dalla verità); tutte quelle sbagliate in entrambi i
  bracci (0,5–1,1 m) sono venute dal solito percorso delle finestre lungo
  un corridoio o da una posa ripresa senza verifica. Bench (60 semi da
  200000) e scudi (600 semi da 300000): gli stessi 840 e 12.600 episodi
  di `main`, campo per campo. Provate lungo la strada e non tenute (ramo
  `fastfind`): gambe fino a 5 s dove uno sguardo vedeva spazio (nessun
  guadagno), una camminata diritta verso lo spazio libero (peggio in
  replica), il primo panorama in terzi (circa 10 s, dentro il rumore).

  Esplorazione da zero (`SN/ex`, BAM + gioco, rilevatore di prese
  acceso, tre sessioni da 30 minuti, contro `main` 9960a29): copertura
  casa_arredata 59/61/63 % (`main`) contro 59/61/62 %, casa_ingombra
  52/66/67 % contro 60/61/63 %; nessuna sessione chiusa presto; la nuova
  semina non è mai scattata (nessun trasporto) e il ramo non si è fidato
  di nessuna posa a più di 0,3 m dalla verità (`main` di una, ripresa
  senza verifica, a 2,2 m); una caduta nell'ultima sessione del ramo in
  casa_ingombra, nessuna in quelle di `main`.

- **Accanto alla papera autonoma di Pollen** (ramo `autod-coexist`,
  2026-11-13). Il daemon 0.21 di Pollen porta `autod`, che gira per casa
  da solo quando `robot.autonomous` è acceso e cede solo al gamepad.
  quack-navd ora si presenta a robotd (`hello {client: "quack-navd"}`),
  legge l'interruttore e chi guida dallo stream di stato, e prima di uno
  strumento che muove spegne `autod` (`QK_AUTONOMY=pause`, il default;
  anche `refuse` e `ignore`), riaccendendolo 30 s dopo il lavoro
  (`QK_AUTONOMY_RESUME_S`) se a spegnerlo eravamo stati noi. Dal vivo sul
  gemello con daemon 0.21.1 e set di policy v10, `autod` acceso e in
  giro: `robot.map_explore` l'ha fermato, robotd segnava `move.source` =
  `quack-navd`, e 30 s dopo l'esplorazione `autod` era di nuovo acceso e
  in giro; nessuna caduta. Non provati dal vivo: il modo refuse, il
  ritorno a casa che aspetta mentre `autod` gira, lo sweep della testa
  che si fa da parte.

  Sullo stack di sempre (daemon 0.17.6, set v8, BAM + gioco, rilevatore
  di prese acceso), dove robotd non riporta mai l'interruttore, contro
  `main` 3a3e5f2 (`rl-runs/twin-work/AC`): banco (60 semi da 200000) e
  scudi (600 semi da 300000) gli stessi 840 e 12.600 episodi, campo per
  campo; viaggi sul gemello, 4 giri per casa:

  | casa | `main` arrivati, cadute (a terra), s medi | ramo arrivati, cadute (a terra), s medi |
  |---|---|---|
  | casa_ingombra | 23/24, 2 (1), 114 | 24/24, 3 (0), 113 |
  | casa_arredata | 24/24, 0, 94 | 24/24, 1 (0), 94 |

  Lì i percorsi del codice sono gli stessi (nessuna riga di autonomia nei
  log del ramo), quindi le cadute sono il rumore del gemello; ogni caduta
  del ramo è stata recuperata e il viaggio è arrivato.

### daemon 0.21 e set di policy v10: la camminata è quella del set v7 (2026-11-13/14)

La daemon-v0.19.0 di Pollen fissa il set di policy v9 e la v0.21.0 il set
v10; entrambi portano il `velstand.onnx` del set v7 byte per byte (sha256
`ce894d30b334…`; quello del set v8 è `2fc7f8ee6acd…`). quack-navd mandava
ogni daemon dalla 0.16.2 alla linea 0.17, la camminata del set v8.

- **Gaitprobe, lo stesso gemello (BAM), due gemelli fianco a fianco, 3
  ripetizioni:**

  | | 0.21.1 + set v10 | 0.16.1 + set v7 |
  |---|---|---|
  | velocità a vx 0,3 | 0,087–0,088 m/s | 0,085–0,086 m/s |
  | rotazione per unità, camminando | 0,46–0,73 | 0,50–0,69 |
  | rotazione sul posto a ±1,0 | 2–6 °/s | 2–6 °/s |
  | rotazione sul posto a ±1,5 | 29–36 / 42–43 °/s | 25–31 / 44–46 °/s |
  | deriva in 10 s dritti | −29…+1,5° | −12…−14° |

- **La correzione:** dalla 0.19.0 è di nuovo la linea 0.16; con `"auto"` il
  file dello slot della camminata (`robot.policies`) dice la linea dai suoi
  byte (FNV-1a), prima della versione. Dal vivo: 0.21.1 + set v10 → 0.16,
  0.17.6 + set v8 → 0.17.
- **A/B su daemon 0.21.1 + set v10**, BAM, stick, 4 giri per casa, `main`
  7104b7f contro il ramo: banco (840 viaggi) e scudi a 600 semi (12.600)
  identici episodio per episodio. Viaggi sul gemello:

  | casa | `main` arrivati, cadute (a terra), s medi | ramo arrivati, cadute (a terra), s medi |
  |---|---|---|
  | casa_ingombra | 0/24, 0, — | 24/24, 5 (0), 116 |
  | casa_arredata | 8/24, 0 (0), 172 | 24/24, 0, 93 |

  `main` su 0.21 girava di 4–9° dove ne chiedeva molti di più (la velocità
  di rotazione della linea 0.17 sulla camminata del set v7) e finiva i suoi
  300 s senza percorrere un tratto. I numeri del ramo sono quelli della
  linea 0.16 su 0.16.1 (24/24, 113 s e 24/24, 94 s); le sue cinque cadute
  sono state tutte recuperate e i viaggi sono arrivati.

### Una seduta tiene la ricerca vicina; accesa seduta (2026-11-14/15)

- **Sit-near**, A/B sul gemello, un solo eseguibile, base `MAPLOC_SIT_NEAR=0`:
  banco (840) e scudi da 600 semi (12.600) identici episodio per episodio.

  | | base | sit-near |
  |---|---|---|
  | ritrovarsi giusto (trasporto, caduta, caduta+trasporto; 2 case × 6) | 26/36, 0 sbagliati | 27/36, 0 sbagliati |
  | percorsi, casa_ingombra / casa_arredata | 23/24, 24/24 | 23/24, 24/24 |
  | pollen_vslam con `autod`, nostro ATE allineato (2 prove) | 93, 118 cm | 12, 28 cm |
  | lo stesso, momento peggiore | 2,7, 5,3 m | 0,36, 1,19 m |

  `autod` si è seduto una decina di volte a prova; ogni seduta rendeva la
  ricerca globale mentre lui ripartiva, e nella stanza a quattro colonne
  simmetriche veniva confermato un bacino sbagliato. Il mapd di Pollen,
  accanto nelle stesse prove: 46, 3, 146 e 12 cm.
- **Accesa seduta**: banco e scudi identici episodio per episodio. Misurato
  sulle sessioni reali di Pollen (salone_jj s2, s3, valutate con il loro
  `mtruth`): prima nessuna finestra inchiostrata; dopo, le soste cadono a
  2,8 e 9,9 cm di mediana (il maploc di Pollen 2,8 e 5,5 cm).

### Ritrovarsi dopo un trasporto: triangolazione e raffica di impulsi (2026-11-17/18)

- **Lo sbaglio ricorrente**, casa_arredata, una caduta poi un trasporto a
  mano di 4 m fino a (1.4, 1.2), la stessa prova 5 volte su un gemello:

  | | giusta | sbagliata | rimasta a terra | mai |
  |---|---|---|---|---|
  | prima | 0/5 | 4/5 (3,6, 3,7, 4,3, 0,97 m) | 0 | 1 |
  | `MAPLOC_DOWN_PULSES=3` | 3/5 | 0/5 | 2 | 0 |

  Ogni posa sbagliata era vicino al punto della caduta: il trasporto si
  leggeva come 4–6 impulsi di presa a 1–3 s l'uno dall'altro, ciascuno preso
  per un tentativo di rialzarsi, e la ricerca vicina continuava.
- **A/B sul gemello**, un solo binario, base = entrambe spente, 2 case, per
  parte 12 trasporti e 24 trasporti dopo una caduta:

  | | base | entrambe accese |
  |---|---|---|
  | giuste / sbagliate / mai / rimasta a terra | 21 / 2 / 5 / 8 | 24 / 0 / 3 / 9 |
  | trasporti dopo una caduta, papera in piedi: giuste, sbagliate | 10/16, 2 | 13/15, 0 |
  | rilocalizzazioni oltre 0,5 m dalla verità del simulatore | 3 su 38 (1,0–1,25 m) | 0 su 40 |

  Trasporti in piedi 11/12 in entrambe. "Rimasta a terra": la papera non si
  è rialzata da sola entro la prova (robotd non rialza una papera caduta),
  uguale nelle due parti.
- **Le registrazioni reali di Pollen** (salone_jj s2, s3): fermate,
  trasporti e punteggi della mappa invariati — dopo i loro trasporti il
  limite è la nostra mappa, non la ricerca (Limiti noti).
- Bench (840) e scudi a 600 semi (12.600): identici episodio per episodio (`rl_eval` non usa il mapper).
- **Viaggi** (A/B sul gemello contro main 2b5c84c, 4 giri per casa, due gemelli):
  tutti i viaggi arrivati in entrambi i bracci. casa_arredata: 0 cadute in entrambi,
  94 contro 93 s. casa_ingombra: 3 contro 9 cadute, poi 5 contro 3 a gemelli
  scambiati (8 contro 12 su 48, ogni caduta recuperata e la meta raggiunta); 118
  contro 118 s, poi 125 contro 112 s.

### Ritrovarsi con un filtro su tutta la mappa (2026-11-20/23)

Cosa è cambiato: persa su una mappa che ha, la papera tiene una credenza su
ogni cella libera e su 15 direzioni (±14° attorno a quella del giroscopio,
che un trasporto non rompe), spostata dall'odometria e pesata da ogni vista
da ferma e da ogni secondo di cammino; il verdetto chiede il 90 % della
credenza entro 15 cm dal picco, due soste a 15 cm l'una dall'altra, e la
vista unita delle ultime soste che combacia lì entro 4 cm
(`maploc/src/gridfilter.rs`).

- **Registrazioni reali di Pollen** (salone_jj s2 e s3 con la loro verità
  a terra). 72 sequestri tagliati dalle due sessioni: la mappa com'è a un
  certo istante, la papera rimessa nella registrazione a uno successivo,
  metà dichiarati al mapper come trasporto e metà come seduta. Giusta =
  entro 15 cm dalla verità della telecamera. Le nostre righe sono ripassi
  con le manopole di mappa che servono alla stanza vera e non al gemello,
  nessuna di default (`MAPLOC_CELL=0.025`, `MAPLOC_TOF_CEILING=0.40`,
  `MAPLOC_TOF_FLOOR_SLOPE=0.03`, `MAPLOC_TRACK_MAX_AFTER=0.08`,
  `MAPLOC_TRACK_MIN_GAIN=0.9`, `MIN_WINDOW_BEAMS=25`,
  `MAPLOC_CARRY_YAW_DEG=8`): con i soli default il limite è la mappa della
  stanza vera (Limiti noti), e qui non è rimisurato.

  | | giuste | 15–17 cm | sbagliate | mai |
  |---|---|---|---|---|
  | le ricerche di prima (`MAPLOC_GRID_FILTER=0`) | 2 | 0 | 3 (22, 91, 91 cm) | 67 |
  | il default | 53 | 4 | 3 (22, 91, 91 cm) | 12 |
  | il filtro da solo anche dopo una seduta (`MAPLOC_GRID_FILTER_ONLY=heading`) | 55 | 4 | 0 | 13 |
  | il maploc 0.21.1 di Pollen | 50 | 0 | 3 (35, 35, 61 cm) | 19 |

  Le tre sbagliate sono sequestri dichiarati come seduta, a cui risponde
  la ricerca che dopo una seduta resta vicina; il default tiene quella
  ricerca perché una vera seduta sul posto la conferma in una finestra,
  dove il filtro chiederebbe una camminata. La finestra di direzione: ±8°
  46 giuste, ±10° 52, ±14° 55, ±18° 55 (la direzione del giroscopio sbaglia
  di 9–13° verso la fine di s3). Per sceglierla si sono guardati entrambi
  i gruppi di casi, e sono tagli di due sole registrazioni: vale per
  questi 72, non oltre.
- **Tre di quelle manopole ora sono default** (2026-11-27): il soffitto
  del ToF (`MAPLOC_TOF_CEILING`, 0,40 m: i ritorni più alti si scartano,
  come fa il maploc di Pollen), la pendenza del pavimento
  (`MAPLOC_TOF_FLOOR_SLOPE`, 0,03) e la finestra di direzione portata delle
  ricerche di prima (`MAPLOC_CARRY_YAW_DEG`, 8°); 0 spegne ciascuna. Gli
  stessi 72 casi coi soli default, più il `MIN_WINDOW_BEAMS=25` del ripasso
  (una papera guidata dal pad si ferma con meno raggi di quelli che dà il
  giro di testa di quack-navd):

  | | giuste | 15–17 cm | sbagliate | mai | tempo mediano |
  |---|---|---|---|---|---|
  | i default di prima | 34 | 0 | 6 (22–37 cm) | 32 | 19–64 s |
  | le tre accese (i default ora) | **57** | 4 | 3 (24, 37, 89 cm) | 8 | 19–21 s |
  | senza il soffitto | 36 | 2 | 6 | 28 | 18–21 s |
  | senza la pendenza del pavimento | 52 | 1 | 3 | 16 | 21 s |
  | senza la finestra di direzione | 57 | 4 | 4 (+97 cm) | 7 | 19–21 s |
  | il gruppo di laboratorio di prima (+ celle da 2,5 cm e soglie di tracciamento più larghe) | 53 | 4 | 3 | 12 | 62–64 s |
  | il maploc 0.21.1 di Pollen | 50 | 0 | 3 (35, 35, 61 cm) | 19 | |

  Il grosso lo fa il soffitto. Il perché non è misurato; l'ipotesi è che
  i ritorni da sopra la testa della papera (il piano di un tavolo, una
  mensola) cadano dove una mappa 2-D non può tenerli uguali da ogni lato. Le celle da 2,5 cm (4 volte la griglia
  sulla papera) e le soglie di tracciamento non servono e restano spente.
  Il bench di quack-rl (60 seed) e gli scudi su 600 seed sono identici
  episodio per episodio prima e dopo (non passano dalla proiezione del
  mapper).

  Questi 72 casi segnano la papera come impegnata e partono da una mappa
  già disegnata: misurano la ricerca, non una sessione intera. Le stesse
  due sessioni ripassate per intero ritrovano 1 trasporto reale su 10
  contro i 5 di Pollen (2026-12-04, sotto e Limiti noti).

  Sul gemello (2026-11-27, viewer acceso, demone 0.17.6 + set v8, BAM,
  rilevatore di sollevamento acceso), i default di ora contro quelli di
  prima:

  | | prima | ora |
  |---|---|---|
  | percorsi, 2 case × 4 tornate (contro il main locale) | 48/48, 3 cadute | 48/48, 5 cadute |
  | si ritrova, mappe P9, 36 per lato (trasporto, caduta, trasporto da caduta) | 27 giuste, 0 sbagliate, 6 a terra | 27 giuste, 2 sbagliate o non accorte, 6 a terra |
  | esplora da zero, 30 min, casa_ingombra | 51–55% mappato, 0 cadute | 72% mappato, 1 caduta |
  | esplora da zero, 30 min, casa_storta | 68% mappato | 66% mappato |

  I percorsi arrivano tutti, come prima; le due cadute in più sono in
  casa_ingombra, tutte recuperate, e il perché non è stato guardato (4
  tornate; può essere rumore). I trasporti sono 12/12 da entrambi i lati;
  le 2 sbagliate sono dopo una caduta in casa_arredata. In casa_ingombra
  la camera passa dal 21% al 61% di pavimento noto e il bagno dal 9%
  all'82%; una sessione per casa, un indizio, non una misura. Il guadagno
  sta sulle registrazioni reali; il ToF del gemello non ha piani di tavolo
  sopra la testa della papera, quindi lì il soffitto ha poco da scartare.

- **A/B sul gemello**, un solo binario, 2 case, 4 tornate, per lato 48
  trasporti, 48 cadute e 48 trasporti da caduta; il braccio col filtro
  girava con `MAPLOC_GRID_FILTER_ONLY=heading`, che dopo un trasporto o
  una caduta è quello che fa il default:

  | | le ricerche di prima | il filtro |
  |---|---|---|
  | giuste / sbagliate / non accorta | 104 / 4 (0,36–0,99 m) / 3 | 115 / 0 / 0 |
  | dopo un trasporto: giuste, tempo mediano e peggiore | 44/48, 164 s, 468 s | 48/48, 86 s, 130 s |
  | dopo una caduta: giuste, mai, rimasta a terra | 33/48, 5, 5 | 37/48, 8, 3 |
  | trasportata da caduta: giuste, mai, rimasta a terra | 27/48, 6, 14 | 30/48, 2, 16 |

  Ogni verdetto del filtro è arrivato entro 15 soste (114 verdetti,
  mediana 7); dopo 20 le ricerche di prima lo raggiungono di nuovo. Un A/B
  precedente con le ricerche di prima sempre al suo fianco (finestra ±8°):
  120 giuste su 144 e una sbagliata, 1,09 m dopo una caduta, data dalla
  ricerca vicina.
- **Lo stesso A/B rifatto sui default puri** (2026-11-23/24, il braccio
  col filtro senza nessuna manopola, l'altro con `MAPLOC_GRID_FILTER=0`;
  un crash del Mac ha interrotto la tornata 2, la cui coppia incompiuta è
  stata rifatta):

  | | le ricerche di prima | il default |
  |---|---|---|
  | giuste / sbagliate / non accorta | 108 / 5 (0,55–4,91 m) / 1 | 112 / 0 / 0 |
  | dopo un trasporto: giuste, tempo mediano e peggiore | 45/48, 162 s, 429 s | 47/48, 81 s, 114 s |
  | dopo una caduta: giuste, mai, rimasta a terra | 34/48, 6, 6 | 38/48, 6, 4 |
  | trasportata da caduta: giuste, mai, rimasta a terra | 29/48, 2, 15 | 27/48, 2, 19 |

  Dopo la sola caduta il filtro è più lento dove ha ragione (mediana 92 s
  contro 57 s): chiede una camminata, la ricerca vicina no. 109 verdetti,
  mediana 7 soste, 14 al massimo.
- **Dove la mappa non ha niente** (2026-11-23,
  `scripts/reloc-lab/offmap.py` e `offmap2.py`, una copia in Python del
  filtro che concorda con quello in Rust sulla maggior parte dei casi, non
  su tutti). Nessuna registrazione finisce in una stanza non mappata,
  quindi i 72 casi sono stati rigiocati con la mappa cancellata entro
  0,5 m da dove la papera cammina: il filtro ha dato un verdetto, falso
  per costruzione, in 10 su 72 (a 1,2–1,7 m). Sono un posto sosia che due
  soste confermano, oppure una credenza raccolta mentre niente combaciava
  e che passa sull'unica sosta che combacia. Chiedere al posto di spiegare
  anche la sosta precedente (la sua vista unita, riportata indietro con
  l'odometria, combacia lì entro 5 cm) ne lascia 2; chiederlo delle due
  soste precedenti, nessuno. Con la mappa cancellata entro 0,8 m, nessuno
  in ogni caso. Il controllo su una sosta è ora il default
  (`MAPLOC_GRID_FILTER_BACK=1`). Sulla mappa intera, rigiocata col mapper
  vero: le stesse 53 giuste, 4 a 15–17 cm, 3 sbagliate e 12 mai di prima,
  e 3 dei 72 trovati 74 s più tardi; su due soste gli stessi conteggi e 21
  trovati più tardi (9–74 s). L'A/B sul gemello qui sopra girava senza il
  controllo.
- **"Questo non è sulla mia mappa"** (2026-11-24). Persa, il mapper ora
  conta le soste di fila la cui vista unita non combacia da nessuna parte
  della mappa entro 5 cm; a sei lo dice (`off_map` in `robot.map_status`),
  la ricerca della posa finisce e il lavoro che la chiedeva fallisce con
  quel motivo, dove prima camminava e guardava per tutto il suo tempo
  (almeno 240 s). La ricerca dentro il mapper continua, e una posa trovata
  dopo lo ritira. Misurato col mapper vero
  (`scripts/reloc-lab/offmap_rs.py`, i 36 trasporti dei 72 casi, il filtro
  da solo, la mappa cancellata attorno al percorso della papera con
  `MAPLOC_DEBUG_ERASE`):

  | mappa | posa falsa, controllo spento | posa falsa, controllo acceso (default) | "non è sulla mia mappa" detto |
  |---|---|---|---|
  | intera (72 casi) | — | — | 0 su 72 |
  | cancellata entro 0,5 m | 4 su 36 | 1 su 36 | 12 su 36 |
  | cancellata entro 0,8 m | 0 su 36 | 0 su 36 | 17 su 36 |

  Viene detto 75–85 s dopo il trasporto (mediana), sempre prima di
  qualunque posa falsa. La maggior parte dei trasporti in cui non viene
  detto è seguita nella registrazione da un altro trasporto entro tre
  soste, che fa ripartire il conto; negli altri i muri lontani ancora in
  mappa combaciano ogni tanto entro 4 cm. Non ancora provato sul gemello,
  e niente avvia ancora una mappa della stanza nuova.
- **I due controlli sul gemello** (GF4, 2026-11-24, un solo binario,
  2 case, 4 giri; il braccio vecchio `MAPLOC_GRID_FILTER_BACK=0
  MAPLOC_GRID_FILTER_OFF=0`, l'altro i default):

  | | entrambi spenti | i default |
  |---|---|---|
  | dopo un trasporto: giuste, tempo mediano | 48/48, 83 s | 48/48, 84 s |
  | dopo una caduta: giuste, mai, a terra | 34/48, 8, 4 | 38/48, 4, 4 |
  | trasportata dopo una caduta: giuste, mai, a terra | 27/48, 2, 18 | 35/48, 2, 10 |
  | sbagliate o non accorte | 3 (0,34, 0,62, 4,73 m) | 3 (0,30, 0,30, 0,77 m) |

  Nessuna delle sei viene dal filtro: ognuna è una posa tenuta dopo una
  caduta (due a 30 cm). "Non è sulla mia mappa" non è mai stato detto
  sulla mappa intera.
- **"Non è sulla mia mappa" sul gemello, primo tentativo** (GF5,
  2026-11-24, 5 trasporti per casa, la mappa del filtro cancellata entro
  1 m da tutti e cinque i punti di trasporto): col controllo acceso, una
  posa in 8 su 10 (7 a 0,9–4,7 m, una nel punto vero) e "non è sulla mia
  mappa" detto in 2 (95 e 105 s); spento, una posa in 9 (8 a 1,0–5,9 m).
  La traccia, sosta per sosta, spiega perché: la papera sta dentro il
  disco cancellato e vede i muri in mappa oltre il disco, che combaciano
  da qualche parte entro 3–5 cm e fanno ripartire il conto, mentre il
  pavimento sotto di lei non è più libero, così la credenza si raccoglie
  su un posto simile che passa le soglie per un soffio (4 cm, 5 cm). Una
  mappa così non esiste: i muri visti da lontano vengono col pavimento
  davanti. Anche la prova coerente (GF6, 2026-11-25: il punto di ogni
  prova cancellato entro 2 m, muri e pavimento, 5 trasporti per casa)
  fallisce: col controllo acceso, una posa falsa in 5 su 10 (a 4,1–6,2 m),
  3 trovate una volta uscita dal disco cancellato (216–220 s), 2 mai, e
  "non è sulla mia mappa" mai detto; spento, una posa falsa in 9 su 10
  (2,5–6,1 m). Sul gemello una vista combacia da qualche parte entro
  3–5 cm ovunque stia la papera: in queste soste il miglior combaciare
  altrove ha mediana 4,4 cm fuori mappa e 3,5 cm sulla mappa intera, così
  sei soste di fila oltre 5 cm quasi non capitano. E nessuna soglia sulle
  misure del verdetto (il suo combaciare, la sosta prima, le soste che ha
  preso, la massa della rivale) separa i 34 verdetti falsi di GF5 e GF6
  dai 246 giusti; alcuni falsi combaciano sotto 1 cm. Il controllo
  funziona sulle registrazioni reali e non nelle stanze squadrate del
  gemello, e quello che manca in entrambi è lo stesso: il filtro non ha
  posto per "nessuno di questi".
- **"Nessuno di questi", provato** (2026-11-25,
  `MAPLOC_GRID_FILTER_NONE=1`, spento di default). Un'ipotesi accanto ai
  posti della mappa che la papera non stia in nessun posto che l'odometria
  possa seguire sulla mappa, che valuta ogni vista come farebbe una
  credenza sparsa da capo su tutto il pavimento; anche lei conta nel 90 %
  di un verdetto, e oltre `MAPLOC_GRID_FILTER_NONE_MASS` (qui 0,5) la
  papera è fuori dalla sua mappa. Sui 72 casi reali: la mappa intera
  identica (53 giuste; non è mai salita oltre 0,28), con la mappa
  cancellata pose false da 1 a 0 su 36 e "non è sulla mia mappa" detto in
  18–20 su 36, dopo 28–46 s mediani a 0,5 m. Sul gemello (GF7, bracci
  appaiati, i default accanto): fuori mappa come in GF6, pose false
  3 → 7 su 10; sulla mappa intera trasporti 24/24 entrambi (70 → 71 s),
  cadute 17 → 19 su 24, una non accorta a 0,33 m. Sul gemello fallisce
  perché lì il posto simile segue la camminata: "nessuno di questi" scende
  sotto 0,01 in tre soste, e il posto su cui sta la credenza combacia con
  ogni vista entro 1–4 cm mentre la papera cammina. Una vista dello
  spicchio stretto del sensore, lunga un metro, nelle stanze squadrate del
  gemello, non basta a distinguerli. Lasciato spento.
- **Viste più larghe prima di un verdetto, provate** (2026-11-26,
  `MAPLOC_GRID_FILTER_MIN_SPAN=<gradi>`, spento di default). Il verdetto
  chiede che la vista unita delle ultime tre soste veda tanta parte del
  cerchio attorno alla papera. Sulle registrazioni reali, dove la papera
  non gira mai su sé stessa, costa soltanto: 180° dà 52 giuste e 5
  sbagliate (da 53 e 7), 240° 21 giuste. Sul gemello (GF8, bracci
  appaiati, i default accanto) col primo sguardo della ricerca che gira
  tutti e quattro i quarti (`QK_SEARCH_FULL_SCAN=1`) e 240°: fuori mappa
  come in GF6, pose false 8 → 6 su 10 (i default ne davano 3 in GF7,
  quindi dentro la dispersione delle corse), con viste da 250–260° nei
  verdetti sbagliati che combaciano ancora entro 3–4 cm; sulla mappa
  intera trasporti 24/24 entrambi, 78 → 96 s mediani, cadute 20 → 21 su
  24, niente di sbagliato in nessuno dei due. Nelle stanze squadrate del
  gemello un posto simile combacia con una vista di tre quarti di giro
  quanto con una stretta. Lasciato spento.
- **Un'accensione a freddo senza direzione** (2026-11-26,
  `MAPLOC_GRID_FILTER_COLD=1`, spento di default). Accesa senza una
  direzione portata dal giroscopio, il filtro tiene tutte le direzioni (a
  passi di 4°), salta i secondi di camminata e si restringe ai soliti ±14°
  (passi di 2°) appena 0,95 della credenza sta in una finestra; un filtro
  nato a freddo chiede 0,95 della credenza per un verdetto, non 0,9. Costo
  sul Mac: 60–250 ms a sosta (23–25 ms con la direzione), memoria di picco
  114 → 318 MB a passi di 2° prima dei passi più larghi, entrambi con le
  celle da 2,5 cm del gruppo di laboratorio. Con le celle da 5 cm dei
  default (2026-11-28, 6 trasporti reali, la direzione buttata via, tutto
  il processo di ripasso): una sosta 3,7–6,2 ms in media e 33–76 ms al
  peggio (le prime soste, con ancora tutte le direzioni), contro 2,8–3,8 e
  4–7 ms senza; memoria di picco 76–128 MB contro 18–42 MB. Non ancora
  misurato sulla papera (la papera arriva a dicembre o gennaio). Sulle registrazioni reali con la direzione buttata via
  (`MAPLOC_DEBUG_NO_HEADING=1`, 72 trasporti): le ricerche vecchie da sole
  5 giuste, 3 sbagliate; il filtro a freddo 20 giuste, 3 sbagliate, le
  stesse tre che sbaglia ogni ricerca (a 0,9 della credenza: 22 giuste, 8
  sbagliate). Con la mappa cancellata per 0,5 m attorno alla papera (36
  trasporti): 2 pose false a circa 0,6 m, e "non è sulla mia mappa" solo 6
  volte, dopo circa 230 s — sul giro intero qualche direzione combacia
  quasi sempre entro 5 cm. Sul gemello (GF9, bracci appaiati, la papera
  accesa con la mappa congelata nelle sei mete di casa_arredata e
  casa_ingombra, due giri con le direzioni a 45° l'una dall'altra, 300 s
  ciascuna):

  | | i default | filtro a freddo |
  |---|---|---|
  | giuste | 20/24 | 24/24 |
  | sbagliate | 1 (0,59 m) | 0 |
  | mai | 3 | 0 |
  | tempo mediano alla giusta (peggiore) | 137 s (261) | 69 s (123) |

  In casa_storta (GF11, la stessa prova sulla mappa che la papera ci ha
  esplorato in GF10, tre sessioni, 0 cadute, 77–84% del pavimento di ogni
  stanza noto): i default 11/12 giuste, 1 sbagliata; il filtro a freddo
  11/12 giuste, 1 sbagliata; mediana 108 → 57 s (peggiore 202 → 84 s).
  Entrambe le sbagliate sono a 0,32 m contro la soglia di 0,30 m del
  banco, non un posto simile altrove: lì ogni posa sta a 0,1–0,3 m dalla
  verità (0,04–0,15 m nelle case squadrate), come la posa della papera
  stessa mentre esplorava (0,11–0,13 m).

  Lì il verdetto "fuori mappa" è debole (GF12, i default di prima del
  2026-11-27, 2 m di mappa cancellati attorno al posto dove la papera è
  portata, 5 trasporti su ciascuna delle due mappe di casa_storta): ha
  detto "non è sulla mia mappa" 2 volte su 10, si è ritrovata comunque 2
  volte, e ha creduto a un posto altrove 6 volte, a 2,1–6,3 m. Una casa
  storta ha angoli che si somigliano, non solo una quadrata. Su tutta la
  mappa (niente cancellato) le stesse mappe hanno dato 17/18 e 14/18
  giuste; le mancate sono una papera rimasta a terra o a 0,36–0,37 m.

  Spento di default finché il costo non è misurato sulla CPU della papera
  e il conteggio fuori mappa senza direzione non migliora.
- **Come comincia la ricerca, da persa** (GF5, 2026-11-24/25, un solo
  binario, tre bracci appaiati a turno, 2 case, 4 corse per braccio per
  casa, 48 trasporti e 48 cadute per braccio). Prima di camminare la
  ricerca gira sul posto per guardarsi attorno; `QK_SEARCH_WALK_FIRST=1`
  salta il giro quando davanti c'è spazio per camminare,
  `QK_SEARCH_SCAN_ENOUGH_M=0.8` lo chiude al primo quarto con 0,8 m di
  pavimento libero (1,5 m di default):

  | | il default | prima cammina | giro più corto (0,8 m) |
  |---|---|---|---|
  | dopo un trasporto: giuste, tempo mediano | 48/48, 83 s | 45/48, 60 s | 48/48, 68 s |
  | dopo una caduta: giuste, mai, a terra | 32/48, 9, 6 | 36/48, 8, 2 | 41/48, 4, 3 |
  | sbagliate o non accorte | 1 (0,31 m) | 5 (2,7–4,0 m) | 0 |

  Camminare subito è più veloce ma porta su posti simili prima che il
  filtro abbia visto abbastanza: 5 sbagliate, tutte del filtro. Il giro
  più corto è 15 s più veloce dopo un trasporto, ne trova 9 in più dopo
  una caduta e non sbaglia niente, in entrambe le case (trasporti
  84 → 68 s e 82 → 70 s; cadute 15 → 21 e 17 → 20 su 24). Da allora è il
  default (`SCAN_ENOUGH_M` 0,8); gli A/B sopra giravano a 1,5.
- **Costo** di un aggiornamento in navd sul Mac che fa girare il gemello:
  16–18 ms mediani, 87 ms al peggio (126 ms nel secondo A/B), circa uno al secondo mentre è persa e
  nessuno mentre segue la posizione. Non misurato sulla papera.
- **Camminare in una direzione scelta mentre è persa** è stato provato
  sulle mappe dei 72 casi con viste simulate (`scripts/reloc-lab/sim.py`):
  sempre dritto, a caso, verso una direzione fissa di bussola, o dove le
  ipotesi ancora vive prevedono le viste più diverse. Nessuna differenza:
  tutte decidono in circa due tratti da 45 cm, e la direzione fissa è la
  peggiore appena costeggia un muro. Quello che i mancati reali hanno in
  comune è una papera ferma dove la mappa non arriva ancora (mappe di un
  minuto).
- Benchmark (560) e scudi a 600 semi (12.600): identici (`rl_eval` non fa
  girare il mapper). Test: 287 passano.

### Svegliata dove la mappa non ha niente: raggi attraverso i muri (2026-12-02)

Lo studio di casa_comune (4,2 × 3,2 m, vuoto) è dietro una porta che la
papera non attraversa, quindi la mappa non l'ha mai visto. Cinque
risvegli sulla mappa congelata (3 nello studio, 2 di controllo in punti
mappati), filtro senza direzione spento e acceso: nello studio 2 pose
sbagliate e una ricerca di 16 minuti con il filtro spento, 3 sbagliate con
il filtro acceso (a 7–14 m), mai "fuori mappa"; i controlli giusti.

- **Non stanze uguali.** Le distanze dello studio, tracciate nella
  geometria della scena su tutto il giro entro 3 m, coincidono con quelle
  del posto creduto nel 10–22 % delle direzioni. I posti sbagliati sono
  tutti ingombri (l'armadio della camera 3, l'isola della cucina, i
  divani).
- **Il giudizio legge solo i punti d'arrivo.** Nella posa creduta il
  45–73 % dei punti d'arrivo dei raggi dello studio sta entro 5 cm da un
  muro della mappa; il 76–84 % dei raggi (12–20 % nei due casi a filtro
  spento) attraversa un muro della mappa prima di arrivare, contro il
  10–17 % nelle pose giuste. Le finestre dopo una conferma sbagliata
  davano poi 0,000 contro la mappa.
- **Il controllo sui raggi** (`maploc::relocalize::rays_through_walls`)
  rifiuta ogni rilocalizzazione la cui finestra ha `MAPLOC_RAY_REFUSE` o
  più dei raggi giudicati che attraversano un muro sicuro (due celle di
  tolleranza al punto d'arrivo). A settembre era stato spento (una
  posizione giusta reale rifiutata per i muri doppi): qui, offline, a 0,35
  due posizioni giuste reali arrivavano circa 74 s dopo (i loro raggi
  attraversavano il 42–55 %); a 0,6 i 72 trasporti reali e i 25 risvegli
  mappati riprodotti del twin sono identici a spento, e 2 dei 3 errori
  nello studio col filtro senza direzione sono fermati.
- **Fuori mappa.** Tre posti rifiutati in una ricerca, nessuno accettato,
  accendono `off_map`. Sul twin la prima versione lo diceva nella camera 1
  dopo 89 s (tre posti simili rifiutati in 20 s prima che arrivasse quello
  giusto); per questo il primo rifiuto deve avere almeno 150 s.

| twin, casa_comune, filtro senza direzione spento, controllo sui raggi acceso | risvegli | giusti | sbagliati | fuori mappa |
|---|---|---|---|---|
| studio (non mappato) | 3 | — | 0 | 3 (244–448 s) |
| stanze mappate (9 punti) | 9 | 9 (78–168 s) | 0 | 0 |

Con il filtro senza direzione acceso un risveglio nello studio prende
ancora una posa sbagliata (i suoi raggi attraversavano il 44 %). Test:
maploc 112, quack-nav 134 passano.

### Una papera svegliata tiene il posto che la camminata ha trovato (dal 2026-11-30 al 2026-12-03)

Svegliata su una mappa salvata, la papera cammina e adatta la camminata
alla mappa (l'ombra); in casa_comune quell'adattamento era giusto in 73
risvegli su 73 (entro 0,35 m), eppure le finestre lo smentivano o la
ricerca confermava posti a metri di distanza.

- **La finestra neutra.** Una finestra che la mappa non sa giudicare
  (troppo pochi raggi su muri mappati) azzerava la serie di finestre
  concordi; in casa_comune si alternavano confermata / non giudicabile su un
  posto giusto per 900 s. `MAPLOC_SEED_UNJUDGED_NEUTRAL` lascia la serie
  com'era. A/B sul twin, 36 risvegli per braccio: trovati 25 → 31.
- **Il recinto.** 50 delle 59 rilocalizzazioni sbagliate nei log del twin
  stavano a più di 1 m dalla posa dell'ombra, contro 1 su 2652 giuste. Un
  posto della ricerca più lontano di `MAPLOC_SHADOW_FENCE_M` (1.0) più 0,1 m
  per metro camminato viene rifiutato. A/B sopra la finestra neutra: 31 → 34
  su 36, 0 sbagliati in entrambi; i 78 posti rifiutati erano tutti sbagliati
  (da 1,1 a 12,4 m).
- **Con la prova dei raggi.** Il recinto prendeva un posto dello studio prima
  che i raggi lo contassero e un risveglio fuori mappa perdeva il suo "fuori
  mappa"; ora la prova dei raggi viene prima. Offline i casi dello studio sono
  identici alla sola prova dei raggi, tre risvegli mappati migliorano e i 72
  trasporti reali non cambiano.
- **Non tenuti:** rifare del posto del recinto il seme quando rifiuta (34 su
  36 in entrambi i bracci, più un errore di 0,9 m) e una sovrapposizione più
  bassa per l'adattamento dell'ombra (nessun guadagno nei replay). Né, per il
  filtro a freddo nello studio non mappato, una soglia dei raggi più severa
  per un posto riproposto: il filtro ha preso un altro sosia, con 0 raggi su
  423 attraverso un muro.

| twin, entrambi accesi vs spenti (un solo programma) | spenti | accesi |
|---|---|---|
| ritrovarsi, 24 prove (trasporto, caduta, caduta + trasporto) | 18 giuste, 1 sbagliata | 19 giuste, 0 sbagliate, 1 trasporto non notato |
| risvegli su mappe salvate, 9 | 7 trovati, 0 sbagliati | 7 trovati, 0 sbagliati |
| viaggi, 48 | 48 arrivati, 1 caduta | 48 arrivati, 2 cadute |

Il recinto è scattato in un solo risveglio, 67 volte, ogni posto a 6–7 m
dalla verità mentre l'ombra ne stava a 0,05 m; quel risveglio si è comunque
arreso, in entrambi i bracci. Recinto e prova dei raggi non sono mai scattati
nelle prove di ritrovarsi e nei viaggi, quindi lì le differenze sono rumore
del twin. Test: maploc 112, quack-nav 134 passano.

### Le registrazioni reali di Pollen, di nuovo a sessioni intere (2026-12-04)

`main` (af20009), salone_jj s2 e s3 ripassate per intero con `truth_export`
con gli eventi di sollevamento di Pollen e `MIN_WINDOW_BEAMS=25`, valutate
dal `mtruth` di Pollen contro la verità a terra della loro telecamera;
giusta = entro 15 cm.

| sessioni intere, s2 + s3 | quack-nav `main` | il maploc 0.21.1 di Pollen |
|---|---|---|
| trasporti reali ritrovati | 1/10 (s2 1/5, s3 0/5), 0 sbagliati | 5/10 (s2 2/5, s3 3/5), 0 sbagliati |
| soste, errore mediano, s2 / s3 | 3,6 / 8,3 cm | 2,8 / 5,5 cm |
| muri della mappa entro 5 cm (precisione), s2 / s3 | 0,61 / 0,48 | 0,80 / 0,71 |

Con i soli default (senza `MIN_WINDOW_BEAMS`) i trasporti sono gli stessi,
1/10, e le soste 3,5 / 8,4 cm. Anche i ripassi del 17 e del 19 novembre
davano 0–1 su 10: non è una regressione, il distacco non si è mai chiuso.
I 72 sequestri qui sopra (57 contro 50) e queste sessioni intere non
concordano per due ragioni:

- **Nessuna ricerca senza un lavoro.** Dopo un trasporto a cui crede, il
  nostro mapper cerca solo mentre un lavoro di quack-navd guida il corpo
  (`Mapper::set_engaged`). È voluto: la papera non vaga da sola, ed è il
  ritorno a casa dell'host a farla camminare mentre cerca. Le sessioni di
  Pollen sono guidate da una persona col pad, senza alcun lavoro: dopo il
  primo trasporto non parte più nessuna ricerca, e ogni trasporto
  successivo conta come già persa. I casi di sequestro segnano la papera
  come impegnata, quindi lì cerca.
- **Un trasporto breve è solo un dubbio.** Un sollevamento è creduto dopo
  2 s di presa (`MAPLOC_PICKED_UP_HELD_S`; Pollen ci crede dopo 1 s). In s3
  a 309 s la papera è tenuta 1,5 s e portata 1,25 m: un dubbio, non un
  trasporto creduto. Le finestre dopo non concordano con la mappa di 0,37 e
  0,23 m in media e ci vengono comunque scritte: lì la mappa è disegnata
  1,1 m più in là.

Offline, le due cose cambiate da sole e insieme (una ricerca dopo un
trasporto creduto senza lavoro; un sollevamento creduto dopo 1 s di presa):

| | trasporti reali ritrovati, s2 + s3 | soste s3, mediana |
|---|---|---|
| `main` | 1/10 (1 + 0), 0 sbagliati | 8,3 cm |
| la ricerca senza lavoro, da sola | 1/10 (1 + 0), 2 posti sbagliati in s3 | 28,5 cm |
| il sollevamento dopo 1 s, da solo | 1/10 (1 + 0), 0 sbagliati | 8,3 cm |
| entrambe | 4/10 (1 + 3), 0 sbagliati | 8,0 cm |
| il maploc 0.21.1 di Pollen | 5/10 (2 + 3), 0 sbagliati | 5,5 cm |

Solo due sessioni: una diagnosi, non una taratura. Entrambe sono di
default dal 2026-12-04 (`MAPLOC_UNTRUSTED_WALK_SEARCH=2`,
`MAPLOC_PICKED_UP_HELD_S=1.0`), dopo un A/B sul gemello che non ha perso
niente (demone 0.17.6 + set v8, BAM + gioco, il rilevatore di prese
acceso, viewer acceso, due gemelli alla volta, `main` af20009 contro lo
stesso binario con entrambe accese):

| | spente (`main`) | accese |
|---|---|---|
| ritrovarsi dopo un trasporto, una caduta o entrambi, 24 prove | 19 giuste, 0 sbagliate, 1 trasporto non notato (1,9 m) | 20 giuste, 0 sbagliate |
| viaggi, 48 (casa_ingombra, casa_arredata) | 48/48, 1 caduta | 48/48, 0 cadute |
| risvegli da casa su una mappa salvata, 19 (casa_comune, casa_ingombra) | 17 ritrovati, 0 sbagliati, 2 rinunce | 17 ritrovati, 0 sbagliati, 2 rinunce (una dicendo fuori mappa, lì mappato) |

Sul gemello la ricerca partiva già col lavoro del banco di prova, quindi
lì il guadagno non si vede; le due rinunce per braccio sono di `main`
(circa un risveglio da casa su sei in casa_comune, in tutti e due i
bracci). Un cambiamento visibile: una papera non fidata e senza lavoro
ora muove la testa dove sta mentre cerca; le gambe restano ferme.

### La navigazione cede il passo: le prove e l'A/B contro main (dal 2026-12-05 al 2026-12-07)

Branch `suspend` (2c2f4e3) sul gemello MuJoCo, robotd 0.17.6, BAM +
gioco, velstand. Prima le interruzioni stesse, in casa_arredata: viaggi
sulla mappa salvata congelata interrotti dopo 12 s, poi esplorazioni da
zero (240 s ciascuna) interrotte a 45 s e a 130 s. Le interruzioni erano un
pad senza nome che guida robotd direttamente (circa un metro e una
svolta), un sit o un calcio chiesti a robotd direttamente, e un sit chiesto
con `nav.act`.

- **Viaggi, 6:** 6 arrivati; 4 cessioni, ognuna quando attesa, nessuna
  falsa (`legs` per il pad, `skill` per il sit e il calcio di robotd;
  `nav.act` sospende da sé). Errore di posa 5 s dopo il rilascio da 2 a
  16 cm, alla fine da 7 a 12 cm; il viaggio senza interruzioni è finito a
  35 cm.
- **Esplorazioni, due giri:** ognuna ha corso i suoi 240 s fino in fondo,
  nessuna caduta, chi teneva il corpo esattamente quello atteso; errore di
  posa dopo il rilascio da 1 a 20 cm; pavimento mappato da 7,1 a 12,9 m²
  contro gli 8,0 m² di quella senza interruzioni. Il primo giro ha trovato
  un difetto: ripreso a metà passo, l'esploratore restava seduto per 33 s,
  con le svolte che giravano di 0° e i panorami rifiutati. Ora la fine di
  ogni sospensione deve al corpo un'alzata, pagata alla tappa successiva;
  nel secondo giro tutti e 4 i sit si sono rialzati entro circa 1 s.

Poi l'A/B senza nessuna interruzione, contro `main` (f47671d): due gemelli
alla volta, gli slot che si scambiano i bracci a ogni casa, gli stessi
banchi di prima.

| | `main` | `suspend` |
|---|---|---|
| ritrovarsi dopo un trasporto, una caduta o entrambi, 24 prove | 19 giuste, 0 sbagliate, 1 mai, 4 finite a terra | 20 giuste, 0 sbagliate, 1 mai, 3 finite a terra |
| viaggi, 48 (casa_ingombra, casa_arredata) | 47/48, 2 cadute | 48/48, 0 cadute |
| risvegli da casa su una mappa salvata, 20 (casa_comune, casa_ingombra) | 10 ritrovati, 0 sbagliati | 9 ritrovati, 1 sbagliato (10,2 m) |

Nessun log di nessuno dei due bracci ha una cessione o un avviso su un
altro client: sul gemello non c'era niente di estraneo, e niente è stato
preso per tale. Il risveglio sbagliato non è del branch. È in casa_comune,
confermato dopo 591 s a 10,2 m dalla verità; l'unico cambiamento del
branch a maploc agisce dopo un sit chiesto da quack-navd stesso, e non ce
n'è stato nessuno. Lo stesso risveglio, stessa mappa salvata e stessa
partenza, era già andato storto allo stesso modo una volta su un binario
senza il branch (10,25 m dopo 561 s). È una falsa rilocalizzazione che
`main` ha già, rara: 2 dei 1146 risvegli registrati finora sul gemello sono
finiti oltre 1 m in casa_comune, entrambi questo. Resta aperta.

### Anche la ricerca di sé cede il passo: le prove e l'A/B contro main (2026-12-08)

Branch `suspend-search` (24a2708) sul gemello MuJoCo, robotd 0.17.6, BAM +
gioco, velstand. Prima le interruzioni: risvegli da casa in casa_comune su
una mappa salvata, la ricerca del ritorno a casa interrotta dopo 20 s. Le
interruzioni erano: nessuna, un pad senza nome che guida robotd
direttamente, un sit o un calcio chiesti direttamente a robotd, una
trattenuta con `nav.suspend`, un sit con `nav.act`, e una mossa a mano
(`robot.move`) dentro una trattenuta. Due giri per ciascuna, gli slot che
scambiano i bracci, contro lo stesso codice senza il branch (`main`
9a93caf).

| | `main` | `suspend-search` |
|---|---|---|
| risvegli ritrovati, 14 | 9 | 11 |
| sbagliati, cadute | 0, 0 | 0, 0 |
| una mossa a mano dentro una trattenuta, 2 | 2 mai ritrovati (la mossa ha fermato la ricerca; 1200 s) | 2 ritrovati, 80 e 300 s |
| un sit con `nav.act`, 2 | 2 rinunce (passi rifiutati da seduta) | 2 rialzate in circa 1 s, la ricerca è andata avanti |
| una trattenuta con `nav.suspend`, 2 | rifiutata (nessun job); 1 ritrovato, 1 rinuncia | 2 trattenute, ritrovati in 140 e 115 s |

Sul branch ogni interruzione è stata tenuta dall'holder atteso (`legs` per
il pad, `skill` per il sit e il calcio di robotd, `trial` per la trattenuta
e la mano, `nav.act` per il sit) e lo stato è passato searching →
suspended → searching; nessuna cessione falsa. I tre risvegli del branch
finiti in rinuncia (nessuna interruzione al giro 2, i due sit di `nav.act`
dopo la rialzata) hanno corso tutto il loro tempo senza niente trattenuto;
tutti e tre portano la firma nota di casa_comune, una candidata di
rilocalizzazione scartata come non giudicabile, che `main` mostra su
risvegli suoi.

Lungo la strada si sono trovati e corretti due difetti: svegliata seduta,
l'etichetta `sit` del corpo stesso all'inizio della ricerca veniva presa per
la skill di un altro client (ora un'etichetta già presente prima che
qualcosa di nostro giri è del corpo); e la ricerca all'inizio aspettava una
trattenuta col robot condiviso bloccato, così lo stato non diceva mai
`suspended` e una mossa a mano avrebbe aspettato (ora i tratti della
ricerca tornano subito e lei aspetta senza bloccarlo).

Poi l'A/B senza alcuna interruzione, contro `main` (9a93caf): due gemelli
alla volta, gli slot che scambiano i bracci per casa, gli stessi banchi di
prima.

| | `main` | `suspend-search` |
|---|---|---|
| ritrovarsi dopo un trasporto, una caduta o entrambi, 24 prove | 18 giuste, 0 sbagliate, 2 mai, 4 finite a terra | 20 giuste, 0 sbagliate, 0 mai, 4 finite a terra |
| viaggi, 48 (casa_ingombra, casa_arredata) | 48/48, 1 caduta | 48/48, 4 cadute, nessuna finita a terra |
| risvegli da casa su una mappa salvata, 20 (casa_comune, casa_ingombra) | 8 ritrovati, 0 sbagliati, 2 rinunce | 7 ritrovati, 0 sbagliati, 3 rinunce |

Nessun log dei due bracci ha una cessione, una sospensione o un avviso su
un altro client. Ogni rinuncia, in entrambi i bracci, è di casa_comune e ha
corso tutta la ricerca (da 977 a 982 s) senza niente trattenuto;
casa_ingombra si è ritrovata 4 su 4 in entrambi. Le cadute sono dei viaggi
di casa_ingombra (camera due volte, cucina due volte), ciascuna si è
rialzata ed è arrivata; il percorso dei viaggi non cambia quando niente
trattiene la papera, e l'A/B precedente sulla stessa casa le aveva al
contrario (`main` 2, `suspend` 0). Né le rinunce né le cadute si leggono
come del branch; le rinunce di casa_comune restano aperte.

### Anche la testa cede il passo: le prove e l'A/B contro main (2026-12-09)

Branch `head-watch` (ffcdc49) sul gemello MuJoCo, robotd 0.17.6, BAM +
backlash, velstand. Prima le prove: un viaggio in casa_arredata, tre giri
senza nessun altro alla testa e tre con un altro client che guida la testa
(pitch e yaw) per 25 s da 3 s dopo la partenza, contro `main` (085cc21)
nell'altro slot.

| | `main` | `head-watch` |
|---|---|---|
| nessuno alla testa, 3 | 3 arrivati | 3 arrivati, 0 trattenute |
| la testa guidata per 25 s, 3 | 3 arrivati; ogni sguardo al pavimento ripreso subito dall'altro client | 3 arrivati; trattenuto sotto `head` prima di un passo in 2 (24,7 e 21,1 s), lo sguardo fatto subito dopo la fine della guida; nel terzo nessun passo ha voluto uno sguardo mentre era guidata |
| tempo del viaggio con la guida, s | 111, 100, 69 | 141, 120, 72 |

I viaggi più lunghi sono le trattenute: il job aspetta la testa invece di
fare il passo alla cieca. Lo sguardo spontaneo di robotd, che muove tutti e
quattro gli assi della testa dopo 2 s senza comandi, non è mai stato preso
per un altro client.

Poi l'A/B senza nessuno alla testa, contro `main` (085cc21): due gemelli
alla volta, gli slot che si scambiano i bracci per casa, gli stessi banchi
di prima.

| | `main` | `head-watch` |
|---|---|---|
| ritrovarsi dopo un trasporto, una caduta o entrambi, 24 prove | 18 giuste, 0 sbagliate, 1 mai, 5 finite a terra | 21 giuste, 0 sbagliate, 1 mai, 2 finite a terra |
| viaggi, 48 (casa_ingombra, casa_arredata) | 48/48, 2 cadute | 48/48, 1 caduta |
| risvegli da casa su una mappa salvata, 20 (casa_comune, casa_ingombra) | 9 ritrovati, 0 sbagliati, 1 rinuncia | 7 ritrovati, 0 sbagliati, 3 rinunce |

Nessun log dei due bracci ha una trattenuta, una cessione o un avviso sulla
testa. Ogni rinuncia è di casa_comune; casa_ingombra si è ritrovata 4 su 4
in entrambi. Due sul branch hanno corso tutta la ricerca (976 e 972 s), come
quella di `main` (982 s); la terza è finita a 631 s sul segnale fuori mappa
("the duck stands where the map has nothing") con la posa a 3 cm dal vero,
un falso fuori mappa già visto nell'A/B di `suspend-search`. La ricerca del
ritorno a casa non guarda il pavimento attraverso il job e il branch non la
tocca, quindi le rinunce non si leggono come del branch; le rinunce di
casa_comune restano aperte (l'A/B precedente: 8 contro 7 ritrovati).

Limite noto: robotd pubblica la posa della testa senza chi l'ha mandata e
tiene l'ultima posa di un client dopo che ha smesso di mandarla. Una posa
che un altro client ha messo una volta e poi lasciato viene ripresa dal
prossimo sguardo al pavimento, come la riprenderebbe lo sguardo spontaneo di
robotd.

### Una mappa disegnata in parte: le rinunce di casa_comune (2026-12-09)

Circa un risveglio da casa su quattro in casa_comune finiva in una rinuncia
(22 su 84 in sette A/B), sempre dopo che la papera era uscita dal corridoio.
La mappa salvata di quei risvegli è casa_comune dopo una sessione: 35 % della
casa, il corridoio al 47 %, cinque stanze per niente.

Prima una mappa nuova. Due esplorazioni da zero di casa_comune, 4 × 30 min
ciascuna, nessuna caduta: 50 % e 49 % della casa, il corridoio al 98 % e al
99 %; studio, camera3 e bagno2 sotto un terzo in entrambe. Sulla mappa al
50 % `main` (8b00415) così com'era si è ritrovata 16 volte su 16 da casa, a
3–15 cm, in 115–210 s. Le rinunce erano della mappa scarsa.

Anche le mappe degli utenti saranno scarse, quindi poi la causa, letta nel
log di 16 risvegli sulla mappa al 35 % con una riga per ogni giudizio di
una finestra sulla posizione proposta. La mappa del cammino viene
confrontata con quella salvata ogni 30 s; l'allineamento era giusto entro
un minuto (punteggio 0,013–0,034) e poi si perdeva in tre modi:

- meno di metà dei suoi muri cadeva dove la mappa salvata ha un'opinione
  (0,45 che scende a 0,32 man mano che la papera vede muri che la mappa non
  ha), e la risposta veniva scartata;
- i bacini della ricerca perdevano il posto giusto: ricalcolato più tardi
  valeva ancora 0,02, ma le risposte indicavano l'immagine speculare del
  corridoio (girata di 180°, 0,05), che una volta ha dato una posizione
  sbagliata di 6,5 m;
- una posizione proposta giusta non veniva mai giudicata: la papera era
  entrata in una stanza che la mappa non ha, e lì ogni finestra era non
  giudicabile.

La modifica (`comune-standdown` 36a401e, predefinita): il cammino ricorda
fino a otto posti in cui ha combaciato e li ricalcola a ogni domanda accanto
ai bacini della ricerca, e un bacino vicino a uno di essi gli cede il posto
se vale meno; 60 celle di muro giudicate bastano quanto la metà; la regola
larga (quattro risposte con margine 0,8) non dà una posizione finché un
posto ricordato altrove resta in gara; e la posizione del cammino è creduta
salvo che i raggi della finestra attraversino lì i muri della mappa.

Offline, i risvegli registrati rigiocati sulla mappa al 35 %:

| | `main` | `comune-standdown` |
|---|---|---|
| casa_comune, 116 risvegli: giusti / sbagliati / mai | 73 / 0 / 43 | 97 / 0 / 19 |
| tempo mediano dei 73 trovati da entrambi | 103 s | 90 s (51 più veloci, 3 più lenti) |
| casa_ingombra, 50 risvegli: giusti / sbagliati | 32 / 0 | 34 / 0 |
| trasporti reali di Pollen, KID k2 e k3 | 23 giusti 6 sbagliati; 31 giusti 1 sbagliato | uguali |

Poi l'A/B sul gemello MuJoCo contro `main` (8b00415), BAM + gioco, velstand,
due gemelli alla volta, gli slot che scambiano i bracci a ogni casa:

| | `main` | `comune-standdown` |
|---|---|---|
| risvegli in casa_comune sulla mappa al 35 %, 8 | 5 ritrovati, 3 rinunce (366–982 s) | 8 ritrovati, a 1–7 cm, 75–180 s |
| risvegli in casa_ingombra, 4 | 4 ritrovati | 4 ritrovati |
| ritrovarsi dopo un trasporto, una caduta o entrambi, 24 | 17 giusti, 1 sbagliato, 4 rimasti a terra, 2 cadute non accorte | 19 giusti, 0 sbagliati, 4 rimasti a terra, 1 mai |
| percorsi, 48 (casa_ingombra, casa_arredata) | 48/48, 2 cadute | 48/48, 4 cadute |

Tutte le cadute nei percorsi sono di casa_ingombra, nei suoi soliti punti, e
la papera si è rialzata; la ricerca del cammino parte solo con la papera
persa e non è mai partita.

### La risposta del cammino contro la mappa salvata: false rilocalizzazioni (2026-12-11)

I risvegli su sei mappe salvate di casa_comune disegnate in parte (due
esplorazioni per giro, tre giri; 22–25 % della casa ciascuna, cucina,
soggiorno, dispensa e studio quasi vuoti) a volte confermavano un posto
sbagliato: un risveglio da casa ruotato di 90° scivolava di 3 m lungo il
corridoio, un altro scambiava un angolo somigliante per la cucina, a 8 m.
Entrambi avevano un buon punteggio, perché il punteggio si giudica solo dove
entrambe le mappe hanno un'opinione, e su una mappa così scarna è poco.

Le distingue quello che ciascuna mappa dice dove l'altra è sicura: i muri
del cammino sul pavimento della mappa salvata, e i muri salvati sul
pavimento del cammino, contati solo ad almeno 0,15 m da ogni muro
dell'altra mappa. Su tutte le domande dei risvegli registrati la maggiore
delle due quote valeva in mediana 0,01 per le posizioni giuste e 0,38 per
quelle sbagliate.

La modifica (`shadow-contra` c31966a, predefinita): una risposta del cammino
conta per la regola stretta (due risposte con margine 0,5) solo con quella
quota al più 0,35, e per la regola larga (quattro con margine 0,8, quella
che gli scivolamenti superano) al più 0,2. `MAPLOC_SHADOW_MAX_CONTRA=0` la
spegne.

Offline, ogni risveglio registrato rigiocato sulle sei mappe:

| | `main` | `shadow-contra` |
|---|---|---|
| cinque mappe sane: giusti / sbagliati | 637 / 11 | 637 / 4 |
| la mappa disegnata con 0,55 m di deriva: giusti / sbagliati | 73 / 5 | 60 / 5 |
| sbagliati entro i primi 240 s | 7 | 1 |

I quattro rimasti sulle mappe sane: una vera somiglianza (9 m, niente la
contraddice), risposte tardive nel risveglio, quando il giro dal vivo
avrebbe già cancellato la sua mappa, e casi al limite a 0,52–0,58 m dalla
storta della mappa stessa.

Poi il gemello MuJoCo contro `main` (4734bea), BAM + gioco, velstand, due
gemelli alla volta, gli slot che si scambiano i bracci a ogni coppia. Prima
12 risvegli in casa_comune su quelle mappe, con l'adozione della mappa del
ritorno a casa attiva, 900 s ciascuno:

| | `main` | `shadow-contra` |
|---|---|---|
| giusti | 2 | 4 |
| sbagliati dal cammino | 3 (8,8, 2,8, 0,44 m) | 1 (0,40 m, lo stesso risveglio) |
| sbagliati dall'adozione del ritorno a casa | 0 | 1 (3,2 m, la mappa con deriva) |
| mai | 7 | 6 |

L'adozione non è toccata dalla modifica; lì è partita perché il cammino non
aveva confermato entro 240 s, e `main` in quel risveglio non ha trovato
niente. Poi il banco solito:

| | `main` | `shadow-contra` |
|---|---|---|
| ritrovarsi dopo un trasporto, una caduta o entrambi, 24 | 20 giusti, 0 sbagliati, 3 rimasti a terra, 1 mai | 21 giusti, 0 sbagliati, 3 rimasti a terra |
| risvegli, 12 (casa_comune 8, casa_ingombra 4) | 12 trovati, 0–17 cm | 12 trovati, 1–17 cm |
| percorsi, 48 (casa_ingombra, casa_arredata) | 48/48, 2 cadute | 48/48, 1 caduta |

Due risvegli in casa_ingombra sono stati più lenti con il controllo (346 e
250 s contro 130 e 100 s); gli altri alla pari.

## Limiti noti

- **Sulle registrazioni reali di Pollen ci ritroviamo dopo 1 trasporto su
  10, Pollen dopo 5** (rimisurato il 2026-12-04, salone_jj s2 e s3
  ripassate per intero, `main` af20009, valutate dal `mtruth` di Pollen):
  nessuna posa sbagliata da nessuna delle due parti; soste a 3,6 / 8,3 cm
  di mediana contro i 2,8 / 5,5 di Pollen; muri della mappa entro 5 cm
  0,61 / 0,48 contro 0,80 / 0,71. I 72 sequestri tagliati dalle stesse
  sessioni (57 ritrovati contro 50, sopra) segnano la papera come impegnata
  e partono da una mappa già disegnata: misurano la ricerca, non una
  sessione intera. Due cause trovate il 2026-12-04 (sopra): senza un lavoro
  di quack-navd che guida il corpo, come nelle sessioni di Pollen guidate
  col pad, dopo un trasporto creduto non parte nessuna ricerca; e un
  trasporto tenuto meno di 2 s è solo un dubbio, così le finestre dopo
  finiscono nella mappa 1,1 m più in là. Cambiate tutte e due insieme,
  offline si ritrovano 4 su 10, su due sessioni, e sono di default dal
  2026-12-04 (sopra); ancora un trasporto dietro Pollen. Visto la prima volta il 2026-11-15 (0 su 10,
  attribuito allora alla nostra mappa: muri doppi a circa 25 cm); i ripassi
  del 17 e del 19 novembre davano 0–1 su 10. Il gemello non lo mostra.

- **Il sensore non vede il pavimento più vicino di 0,4–0,6 m**
  (2026-10-27): la sua riga più bassa cade a 0,60 m a −3°, 0,52 a −6°,
  0,42 ai −11° del gemello da fermo, in piedi o camminando allo stesso
  modo, quindi un buco più stretto di quel vuoto proprio davanti non lo
  vede nessuno finché la testa non guarda in basso (`look_first`, sopra).
  Lo sguardo si fa solo prima di un passo su celle che la mappa non tiene
  come pavimento, o del primo dopo una svolta sul posto di 0,5 rad: un
  buco in cui si entra su una curva dolce, o dove la mappa dice per
  sbaglio pavimento senza una svolta prima (una posa 0,3 m fuori accanto a
  una scala), non viene ancora guardato — lo tengono i dirupi sui libri e
  la legge del passaggio, come prima.
- **Un dirupo è prenotato dove ci si aspettava il pavimento, non al
  ciglio** (2026-10-26, misurato 2026-10-27). Il sensore delimita il
  bordo di un buco fra l'ultimo pavimento visto da una colonna
  (`edge_min_m`) e dove si aspettava il successivo (`range_m`), e i libri
  prendono il secondo: una riga del sensore dentro il buco, 10–17 cm a
  seconda dell'inclinazione (`examples/drop_edge`). Innocuo così com'è — i
  0,20 m che la rotta tiene dai dirupi prenotati lo assorbono — e
  prenotare il centro dell'intervallo non ha tolto cadute e ha avvicinato
  il corpo ai cigli; lasciato com'è.
- **Un bordo registrato dove lo metteva la posa.** Circa un drop su 50 finisce
  20–35 cm fuori dal bordo vero (l'errore della posa quando è stato visto).
  All'aperto non costa niente; in un passaggio accanto a un buco lo restringe
  per il pianificatore, e la meta di house2 oltre il vano scala (g4) è stata
  mancata in tutti e tre i giri — anche dalla build di `main`, con lo stesso
  libro. Un passaggio che la papera ha percorso resta aperto (le corsie), ma
  non uno che ha solo guardato. Ricontato il 2026-10-18, sulle quattro
  esplorazioni della prova di conferma dello strato: un libro (main,
  l'apartment) ha 6 punti di bordo 13–28 cm dentro il passaggio a est del
  vano scala, gli altri tre nessuno oltre 16 cm, e ogni viaggio è arrivato.
  Non corretto: spostare un bordo registrato con avvistamenti successivi
  lascerebbe allo stesso errore di posa togliere dal libro un buco vero.
- **Corretto dopo la release (2026-09-25): una sessione ripresa poteva
  rompere la mappa.** La seconda sessione di casa_arredata ha portato i suoi
  muri da 3.8 a 17 cm dalla verità. La causa non era la posa con cui era
  tornata a casa ma un bug di maploc: quando un avvio ritrova la papera
  altrove, l'ultima submap (vuota) della mappa salvata viene ri-ancorata lì,
  e il vincolo di odometria che vi entra restava a dire dov'era — 3.7 m più
  in là in un caso rigiocato — finché la prima chiusura di loop non lasciava
  che l'ottimizzatore lo soddisfacesse, e la posa saltava di 1.7 m. In
  replay, undici sessioni registrate delle tre case: errore dei muri da 6.9 a
  4.6 cm in media, il peggior errore di traiettoria da 1.95 a 0.16 m;
  rimappata sul gemello con la correzione, le quattro sessioni di
  casa_arredata hanno migliorato la mappa una dopo l'altra (3.5 cm di errore
  dei muri, dopo la sovrapposizione rigida) e ogni viaggio partito è
  arrivato, bagno compreso. Le tabelle qui sopra sono quelle della release,
  misurate prima della correzione.
- **Tornare a casa in una casa regolare può essere lungo, o fallire.** Il test
  della valle rifiuta una posa che un muro lungo e liscio non riesce a fissare:
  nessuna posa sbagliata è stata creduta, ma in casa_arredata (una casa
  generata, molto regolare, con il bagno mappato a metà) due avvii su
  diciassette si sono fermati dopo 16 minuti. Dal 2026-09-29 la mappa ombra
  dà un seme alle finestre: 23 risvegli su 24 al banco del gemello
  confermati giusti, nessuno sbagliato, mediane di 87–123 s contro 126–192 s
  di prima. La papera dell'apartment svegliata a est del vano scala, un
  tempo lenta (le finestre rifiutavano per minuti un seme giusto),
  rimisurata il 2026-10-18 (velstand, la mappa della prova di conferma
  dello strato, quattro punti per tre direzioni): 12 su 12 giusti, nessuno
  sbagliato, mediana 108 s, 78–144 s tranne uno: 289 s nell'ufficio
  girata a nord, chiusa cinque volte prima che una finestra rifiutasse un
  primo accordo.
- **Alcune chiusure di loop misurano male l'angolo** — di qualche grado, e
  la posa dal vivo deriva con loro: i buchi fantasma a nord del vano scala
  di casa_arredata (x13) venivano da una posa 35 cm fuori dopo una chiusura
  sbagliata di 5°, e la covarianza di maploc non lo segnalava (σ 0.08 m a
  0.35 m di errore). Il perché resta ignoto — nulla di ciò che una
  chiusura porta ne tradisce una sbagliata — ma dal 2026-10-01 una
  chiusura gira l'angolo di 4° al massimo (erano 26°): sul gemello
  l'errore mediano dell'angolo è sceso da 0.97–1.26° a 0.63–0.92°, mappa
  e viaggi invariati. Nei viaggi della prova di conferma dello strato
  (2026-10-18, entrambi i bracci, entrambe le case) l'errore d'angolo è 0,9–1,8°
  (mediana), 3,3–4,5° (95° percentile).
- **Più lenta di `main`.** La mediana di un viaggio è 106–111 s contro i 66–101 s
  di `main`; su pavimento libero (casa_libera) 1.7 volte tanto. È il prezzo del
  seguire la rotta pianificata (il filo teso al massimo 0.6 m, mai accanto a un
  drop) — e `main` è arrivata nel 63 % dei viaggi contro il 90 %, ed è caduta
  due volte in casa_arredata il giorno prima.
- **"A che punto sei" sbaglia per difetto**: 7–22 punti sotto la verità dopo
  una sessione, e per eccesso nei primi minuti di una mappa nuova, quando i
  muri che conosce sono quelli di una stanza. Alla fine della prova di conferma
  dello strato (2026-10-18) le case si sono dichiarate fatte al 78–92 %;
  l'ignoto che resta è soprattutto sotto i mobili, e lo strato ne copre solo
  0,7–0,8 m², quindi contarlo aggiungerebbe circa due punti: lasciato
  com'è.
- **L'esplorazione si attarda nei corridoi** (metà di ogni sessione in house2),
  ripassando pavimento conosciuto per chiudere i loop.
- **Gli A/B dei viaggi contavano solo le cadute che chiudevano un viaggio a
  terra.** Fino al 2026-11-04 `twin_ab.py` vedeva una caduta solo con il tronco
  ancora sotto i 7 cm, o con la parola del viaggio stesso, alla fine del
  viaggio; una papera caduta e rialzata contava zero. Ricontate dai log di
  quack-navd, da AB18 ad AB28 (12 A/B, 1152 viaggi, tutti arrivati) ci sono 10
  cadute dove questa pagina non ne riporta: AB18 1, AB21 1, AB23 1, AB24 5, AB27 1,
  AB28 1; ramo 6, `main` congelato 4; tutte in casa_ingombra, nessuna in
  casa_arredata. Arrivi e tempi restano validi. Ora `twin_ab.py` riporta
  `falls` accanto a `ended down`. Il log ne perde qualcuna: il messaggio di
  caduta di robotd è 32 contro i 30 di quack-navd sugli stessi log.
- **Su una mappa congelata la correzione del tracking aveva un limite pensato per l'inchiostro.**
  Un confronto veniva rifiutato oltre 2 cm di residuo dopo la correzione, così
  correzioni nella direzione giusta andavano perse e la posa si allontanava, fino
  a 0,54 m con il tracking ancora vero. Dal 2026-11-06 una mappa congelata accetta
  6 cm una volta che il corpo ha camminato 10 cm dall'ultima correzione
  (`MAPLOC_FROZEN_RESIDUAL_BAR`); da fermo, e su una mappa ancora in disegno,
  restano 2 cm. A/B sul gemello contro il commit precedente, senza backlash, stessa
  mappa per casa, 12 giri: errore oltre 0,2 m dal 4,2 % allo 0,0 % del tempo e
  massimo da 0,42 a 0,16 m in casa_ingombra, dall'1,0 % allo 0,0 % e da 0,22 a
  0,18 m in casa_arredata. Arrivi e cadute non si sono mossi: 46/48 con 1 caduta
  per braccio, 24/24 con nessuna. Rigioco di quelle 24 registrazioni, 2 cm contro
  6 cm: dal 9,6 % al 7,0 %, meglio in 16 sessioni, peggio in 5, pari in 3. Il
  rigioco legge più alto dei giri dal vivo. Lo stesso A/B con BAM + backlash, su mappe disegnate senza
  backlash: arrivi da 28/48 a 42/48 e da 21/24 a 24/24, cadute da 5 a 2 e da 1 a
  0, errore oltre 0,2 m dal 48 % al 22 % e dal 39 % al 30 %. Il costo, visto una
  volta: dopo una caduta il braccio nuovo si è rilocalizzato a 2,8 m, girato di
  circa 180°, e ha seguito quella posa per 7 minuti fino alla fine del giro,
  perdendo 2 viaggi. La rilocalizzazione non passa da questo limite, ma
  rigiocando da quel momento il limite di 2 cm dichiara la perdita dopo 370 s e
  quello di 6 cm non nei 431 s rimasti. Da qui due cambi. Un viaggio
  che perde la posa per una caduta ora la cerca guardandosi intorno: gira e,
  dopo un giro completo, fa un breve tratto, invece di aspettare. E dopo una
  caduta maploc crede a una ricerca solo entro 1 m e 0,6 rad dalla posa che
  aveva, ripiegando sul bacino più vicino che la ricerca ha trovato lì. Una
  seduta toglie la regola: una papera fatta sedere e rimessa giù può essere
  ovunque. Rigiocato su 21 cadute registrate: 13 rilocalizzate, tutte vere,
  0 false, mediana 50 s. Senza la regola, su 18 di esse: 5 rilocalizzate, 2 delle quali false.
  Sul gemello, BAM + backlash, contro 6e15068: arrivi da 44/48 a 47/48 e da
  19/24 a 24/24, cadute da 1 a 2 e da 2 a 0, errore di posa massimo da 5,91 m a
  0,39 m e da 0,43 m a 0,38 m. Entrambe le cadute del braccio nuovo si sono
  rilocalizzate sul vero, in 16 s e 75 s. Senza backlash entrambi i bracci
  48/48 e 24/24 senza cadute. Il limite: una papera spostata dopo una caduta
  senza farla sedere resta persa fino a una seduta o a un riavvio. L'odometria
  non distingue quello spostamento dall'oscillazione della stessa papera in
  piedi, che ha dato 3 falsi sblocchi su 21 cadute. Esplorazione da zero contro main (5f3870b), due giri per
  braccio, BAM + backlash e senza: pavimento noto per stanza pari entro pochi
  punti. Ha trovato lo stesso difetto in esplorazione: una caduta che i frame
  non mostrano mai come seduta lasciava l'esploratore fermo su una sola vista
  per 3 minuti, poi la sessione falliva, in entrambi i bracci. Ora un
  esploratore in piedi senza posa si guarda intorno e cammina, come un
  viaggio; con BAM ha perso la posa per deriva 4 volte e l'ha ritrovata ogni
  volta in 30–70 s. Resta da quei giri, in entrambi i bracci: una caduta o una
  perdita verso la fine di una sessione butta via la mappa di tutta la
  sessione (3 giri-casa su 16), perché una papera persa non salvava. Mentre è persa nulla inchiostra,
  quindi la mappa è intera e solo la posa è un'ipotesi: una papera persa ora
  salva la mappa con l'ultima posa che conosceva in piedi, e rifiuta solo se
  non ne ha conosciuta nessuna da quando la mappa è stata caricata. Un terzo
  giro di entrambi i bracci contro main: è scattato una volta, dopo una
  caduta 21 s dopo l'ultima posa nota; quella sessione è contata, e la
  successiva si è svegliata a 0,00 m e ha finito la casa. Cadute nei tre
  giri: main 3, ramo 4 su 12 giri-casa ciascuno, nessuna durante la nuova
  ricerca o il nuovo salvataggio (passi, giri, un passo indietro). Resta: nell'A/B su mappa congelata di
  casa_ingombra senza backlash entrambi i viaggi falliti sono una caduta da cui la papera non
  si è rilocalizzata in tempo; la caduta del braccio nuovo è in una buca, con la
  posa sbagliata di 4 cm; la causa non è stata trovata.
- **Solo gemello.** Niente di tutto questo ha ancora girato su una papera
  fisica; il passo, il sensore di profondità e il pavimento sono quelli di
  MuJoCo. Con un assistente che gestisce anche la domotica di una casa
  (Arkimede), "esplora la casa" finiva sulle luci di casa finché la papera non
  veniva nominata nella frase.
