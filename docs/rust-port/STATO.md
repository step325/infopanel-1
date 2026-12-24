# Stato dei lavori

Aggiornato a mano dall'orchestratore. Serve a riprendere il filo dopo un'interruzione.

## Obiettivo in corso

Versione Windows completa (fasi 1-9 di [PIANO.md](PIANO.md)), impacchettata in uno zip e accompagnata da `COLLAUDO.md` per l'amico.

## Corsie

Ogni corsia è una copia di lavoro git con un suo ramo. Alla fine di una corsia il ramo si fonde in `rust`.

Pausa del 24/12/2026 (01:25-02:05 circa, ordine del titolare) terminata: corsie riprese una alla volta dal punto in cui erano. Gli script di ripresa con i parametri incorporati si rigenerano da `docs/rust-port/corsie/*.json` e `fase-rust.workflow.js`. Sono pronti anche i parametri delle corsie successive: `disegno-app` (fasi 2-3), `editor-interfaccia` (fase 7), `web-piattaforma-pacchetto` (fasi 8-9).

| Corsia | Copia di lavoro | Ramo | Contenuto | Stato al 24/12 |
|---|---|---|---|---|
| 1 | radice del repo | `rust` | fase 1: `ip-dotnet`, `ip-model`, `ip-store` | **chiusa**, verificata dall'orchestratore, pushata (esito in `PIANO.md`) |
| 2 | `.worktrees/pannelli` | `rust-pannelli` | fase 5: `ip-frame`, `ip-transport`, `ip-panels` | in corso (workflow `wf_a9a10747-6df`); fatti fotogrammi, trasporti, Beada, Turing USB, Lian Li, Turing seriale |
| 3 | `.worktrees/sensori` | `rust-sensori` | fasi 4 e 6: `ip-sensors`, `ip-plugins`, progetti `dotnet/` | in corso (workflow `wf_54a2ba17-b9f`); fatti HWiNFO, LibreHardwareMonitor nei due modi, protocollo dei plugin |
| 4 | radice del repo | `rust` | fasi 2 e 3: `ip-eval`, `ip-render`, `ip-platform`, `ip-overlay`, `ip-app` | in corso dal 24/12 (workflow `wf_45036b44-13e`, parametri in `corsie/disegno-app.json`) |
| 5 | `.worktrees/indipendenti` | `rust-indipendenti` | parti delle fasi 7, 8, 9 che non dipendono dal disegno: `ip-editor`, `ip-web`, `ip-video` | in corso dal 24/12 (workflow `wf_6f170e40-a31`, parametri in `corsie/logica-indipendente.json`) |

Unioni parziali: il 24/12 i rami `rust-pannelli` e `rust-sensori` sono stati uniti in `rust` allo stato in cui erano (commit `f64d934` e `04fafb3`), perché la corsia 4 ha bisogno di `ip-frame` e `ip-sensors`. Gli otto crate risultano verdi sul ramo unito. `ip-panels` e `ip-plugins` sono quindi in `rust` in forma parziale e non ancora del tutto revisionata. Alla fine delle corsie 2 e 3 i rami vanno uniti di nuovo: farlo tra un compito e l'altro della corsia 4, mai mentre un suo agente sta compilando.

Per riprendere una corsia: rilanciare il suo workflow con lo stesso script e gli stessi parametri, indicando il workflow precedente come punto di ripresa (i compiti già chiusi non vengono rifatti). Script e parametri sono salvati in `docs/rust-port/corsie/`. Nelle copie di lavoro possono esserci file non committati del compito interrotto: l'agente che riprende parte da `git status`.

Dopo la corsia 1: fase 2 (`ip-render`), poi fase 3 (`ip-overlay`, `ip-platform`, `ip-app`), fase 7 (`ip-editor`, `ip-ui`), fase 8 (`ip-web`, installatore), fase 9 (`ip-video`).

## Come lavora ogni corsia

Compiti in sequenza, ciascuno scritto da un agente (test prima del codice) e chiuso solo con `tests/run_all_tests.sh <crate>` verde. A fine gruppo un agente diverso fa la revisione contro i documenti di analisi e il C#; i rilievi gravi tornano a un agente che li corregge, fino a tre giri.

I valori attesi dei test vengono, dove possibile, da un «oracolo»: un piccolo programma .NET in `tools/oracle/` che esegue il codice C# originale o il vero `XmlSerializer`.

## Registro delle funzioni

`docs/rust-port/inventario.csv` elenca le 815 funzioni inventariate dall'analisi. Stati: `da-fare`, `fatta`, `rimandata` (con motivo), `solo-windows` (scritta, ma provabile solo sul PC Windows). Conteggi: `tools/inventario.py stato`.

## Rilievi aperti

- **Campione di diagnosi di HWiNFO (`ip-sensors`)**: i tre punti deboli trovati dalla revisione di sicurezza del 24/12 sono corretti nel commit `160313a` del ramo `rust-sensori` (nomi cercati anche nella code page del campione e senza distinguere le maiuscole, testo tra parentesi mascherato nei gruppi dei dischi, memoria non pulibile tagliata alla sola intestazione). Controlli rieseguiti dall'orchestratore: 143 test passati, compilazione per Windows senza errori. Restano due limiti da chiudere prima di chiedere un campione all'amico: su Windows l'unico nome privato cercato è quello del computer (non il nome utente né il nome di rete lungo), e nessun eseguibile offre ancora la funzione.
- **Catalogo dei plugin (`ip-plugins`), CHIUSO il 24/12**: il rilievo di sicurezza sull'identità dei plugin (due voci del catalogo con lo stesso nome di repository e proprietari diversi) è corretto. La sovrascrittura è impedita da `guard_others` (commit `d661afc`: un `.hub` che nomina un altro plugin ferma l'installazione, salvo consenso esplicito), lo stato sbagliato da `installed_package` (commit `f9e1b35`, test `a_folder_marked_for_another_plugin_is_not_taken_for_its_namesake`). Resta noto: un `.hub` nel formato vecchio con il solo nome del repository vale per entrambe le voci omonime.
- **Logica dell'editor (`ip-editor`), minori lasciati aperti dalla quarta revisione (24/12), da chiudere quando si scrive `ip-ui`**:
  1. `autosave.rs` `tick` con `persist.rs` `reload`: se il file del profilo è rovinato, la domanda di ripristino non ha avuto risposta (o è fallita per un errore del disco) e l'utente modifica lo stesso, `tick` scrive sopra la copia e la successiva «Ricarica» cancella anche il `.bak` che conteneva la versione utile. Serve una regola sola, da decidere insieme al contratto con l'interfaccia: finché la domanda è aperta la copia vecchia non si sovrascrive, oppure la si mette da parte prima.
  2. `canvas/regroup.rs`, `pointer.rs`: dopo una modifica dai pannelli durante un trascinamento, il gruppo ricordato non si aggiorna più e al rilascio l'elemento può entrare in un gruppo lontano.
  3. `arrows.rs`: un gesto rimasto aperto perché il rilascio è andato a un'altra sessione assorbe le frecce successive in un solo passo di annulla (accade solo se l'interfaccia cambia profilo senza rilasciare).
  4. `ip-store/src/aside.rs`: i residui `.corrupt-<secondi>-2` (due danni nello stesso secondo) non vengono tolti; l'intestazione del modulo dice ancora che i file messi da parte vanno solo nel cestino, mentre quelli della copia automatica ora vengono cancellati con essa.
  5. Nel repo nessun test fissa frecce insieme a Maiusc, guide ed evidenziazione; il revisore le ha confrontate con l'oracolo su 5105 sequenze casuali senza differenze durante il gesto, ma quel confronto non è nei test.
- **Deviazioni volute di `ip-editor` dal C#, da elencare nel collaudo**: un clic senza movimento (o freccia e freccia inversa) non toglie un elemento dal suo gruppo, mentre il C# lo fa; trascinando tutto ciò che un gruppo mostra vale la posizione iniziale del gruppo. Nel confronto casuale sono le sole differenze al rilascio (309 casi su 5105, tutti senza gruppo evidenziato).
- **Server web (`ip-web`), CHIUSO il 24/12**: il controllo dell'intestazione `Host` contro il DNS rebinding è fatto (commit `71731fd` e `d39fa1e` su `rust-indipendenti`, `src/host.rs`): accettati solo indirizzi IP letterali, `localhost` e i nomi di `ServerOptions::allowed_hosts`; un altro nome riceve 403 senza chiamare la sorgente dei fotogrammi; un bersaglio in forma assoluta deve ripetere `Host`. Il revisore non è riuscito ad aggirarlo. **Resta da collegare**: `allowed_hosts` non è ancora impostabile dall'utente (né file delle impostazioni né interfaccia), quindi chi apre la pagina con il nome del computer riceve 403; va esposto quando si scrive l'interfaccia. Non provato: Windows vero, un browser vero, un secondo dispositivo.
- **Immagini e SVG (`ip-render`), DA CORREGGERE appena la corsia 4 chiude il cancello dei compiti 2.4-2.5**: tre rilievi della revisione di sicurezza automatica sul commit `8461aec`, letti sul codice. I profili si scambiano tra utenti, quindi percorsi e file SVG di un profilo importato non sono fidati.
  1. `image/found.rs` (`origin`): un'immagine «relativa» viene unita alla cartella degli asset senza controllare il nome (`..`, percorso assoluto), e un'immagine non relativa accetta qualunque percorso, anche di rete (`\\server\condivisione`), che su Windows fa partire un'autenticazione verso quel server. Correzione: per le relative solo un nome di file semplice (stessa regola `is_safe` di `ip-store`); per le altre rifiutare percorsi di rete e di dispositivo; `ImageType::Url` solo con un vero indirizzo http/https.
  2. SVG, stato dopo il commit `8f33ea4` della corsia 4: gli SVG passano ora da `usvg` (`image/svg/normalize.rs`) prima di arrivare a Skia; percorsi e indirizzi esterni non vengono più aperti (solo i dati incorporati nel documento), c'è un limite di profondità (256) e uno sulla dimensione del documento espanso. La seconda revisione di sicurezza automatica segnala tre punti ancora aperti, letti sul codice: (a) riferimenti ricorsivi o molto profondi tra maschere, ritagli, filtri, motivi e marcatori possono esaurire lo stack dentro `usvg` (un esaurimento dello stack termina il programma: il `join` del thread ferma solo i panic); (b) il controllo di profondità `shallow` guarda solo i gruppi e non entra in maschere, ritagli e motivi; (c) il limite di dimensione si controlla dopo che l'albero espanso e la stringa sono già in memoria, quindi un file piccolo con `use` annidati può occupare molta memoria prima del rifiuto. Correzione prevista: limiti calcolati sul documento sorgente prima di `Tree::from_str` (byte, numero di elementi, grafo dei riferimenti senza cicli e con profondità ed espansione limitate, con aritmetica saturante), e scrittura che si ferma al limite.
  3. SVG, stato dopo il commit `1f0ea16` della corsia 4: i limiti si calcolano ora sul sorgente prima di `usvg` (`image/svg/expansion.rs`: al massimo un milione di elementi dopo l'espansione, 1024 livelli, cicli rifiutati). La terza revisione di sicurezza automatica segnala tre punti in cui il controllo e `usvg` possono leggere il documento in modo diverso, letti sul codice il 24/12: (a) `expansion.rs` `check`: con due elementi dallo stesso `id` la mappa tiene l'ultimo, mentre `usvg` può seguire l'altro, quindi si pesa un elemento leggero e se ne espande uno pesante; correzione: per un `id` ripetuto pesare tutti gli elementi che lo portano e tenere il caso peggiore; (b) `normalize.rs` `options`: il lettore dei dati incorporati di `usvg` apre anche un SVG annidato in un `data:`, che non passa da nessun controllo; correzione: accettare dai `data:` solo immagini raster (PNG, JPEG, GIF, WebP); (c) `normalize.rs` `prepared` con `ignored.rs`: il controllo gira sul testo originale, poi le proprietà ignorate vengono rinominate con una ricerca di sottostringhe nei fogli di stile, che può cambiare anche un selettore e quindi quali regole valgono; correzione: eseguire `expansion::check` sul testo finale dato a `usvg` e rinominare solo nomi di dichiarazione. Sono difese contro file costruiti apposta (tempo e memoria), non errori di disegno; si correggono insieme al punto 1 quando il cancello 2.4-2.5 chiude.
- **Ponti MS9132 (`ip-panels`), da ricordare**: (1) l'elenco vero dei dispositivi (compito 5.9) deve riportare per ogni interfaccia, HID comprese, la stessa posizione fisica e l'identificativo del dispositivo padre: senza posizione due ponti uguali non si distinguono, e un pannello solo con due collezioni HID può essere rifiutato come ambiguo; (2) la pagina dei pannelli deve confrontare i dispositivi trovati con quelli salvati usando `Ms9132Found::is`, e quando un nome salvato vale per più ponti (nome comune importato dal C# con due gemelli) deve mostrarli tutti e far scegliere; (3) non si sa se un DS339 vero risponde alla lettura dell'EDID prima dell'accensione: il codice si apre comunque, come il C#, ma va provato; (4) due pannelli uguali con nomi salvati che non coincidono vanno scelti di nuovo dall'elenco (errori `Ambiguous`, `Busy`, `OtherFamily` da mostrare con una frase chiara).
- **Liste video (`ip-video`), DA CORREGGERE quando la corsia 5 chiude**: rilievo della revisione di sicurezza automatica sul commit `989ad03`, confermato leggendo `crates/ip-video/src/playlist.rs`: le voci di rete di una lista m3u sono rifiutate guardando solo lo schema (`http://…`), ma un percorso di rete di Windows (`\\server\condivisione\a.mp4`) passa come file locale, e il test `tests/location.rs` lo fissa come locale. È lo stesso problema delle immagini in `ip-render`: una sola regola per entrambi (percorsi di rete e di dispositivo rifiutati prima di toccare il disco), in una funzione comune.

## Cancelli di revisione accettati dall'orchestratore

| Cancello | Rilievo rimasto al terzo giro | Decisione |
|---|---|---|
| `ip-frame` (5.1) | il codificatore JPEG in Rust puro scrive un'intestazione diversa dall'originale e file più grandi | i pannelli usano il codificatore di Skia; quello in Rust resta per test e ripiego |
| `ip-sensors` (4.3, 4.4) | lettura di un'istanza esterna: pagina senza identificativi data per «connessa» con zero sensori | corretto con un agente dedicato (`160313a`) e verificato a mano |
| `ip-panels` (5.3, 5.4, 5.5) | Turing seriale: il registro dei byte «dovuti» mandava zeri di riempimento a un pannello ricollegato | meccanismo tolto per decisione dell'orchestratore (in `PIANO.md`): un messaggio tagliato chiude la sessione, nessun riallineamento tra sessioni, tetto di 30 s allo stop. Commit `4844547`, `a22bb99`, `bdc2cec`, `6af7dc8` su `rust-pannelli`; revisione Opus in due passate, superata; runner rieseguito a mano (149 test, 0 falliti) |
| `ip-editor` (7.1, 7.2) | una freccia premuta durante un trascinamento dava gruppo e posizione finali diversi dal C# | deciso di copiare il C# osservato con l'oracolo (commit `e95a92a` su `rust-indipendenti`): le frecce non interrompono il gesto, vale il gruppo dell'ultimo movimento del puntatore. Quarta revisione Opus superata (0 differenze durante il gesto su 5105 sequenze casuali), runner rieseguito a mano (181 test, 0 falliti); cinque minori tra i rilievi aperti |
| `ip-web` (8.1) | spento con la rete staccata, il server lasciava la porta occupata e non ripartiva | ascolto non bloccante che ricontrolla il segnale di stop, senza connessione di risveglio (commit `71731fd`, `d39fa1e`, `724edb1` su `rust-indipendenti`). Quarta revisione Opus superata (100 arresti sotto carico, il peggiore 12,3 ms); runner rieseguito a mano (47 test, 0 falliti, 2 ignorati eseguiti a parte: indirizzo sparito in uno spazio di rete separato e tempo di una connessione nuova) |
| `ip-panels` (5.6, 5.7, 5.8) | ponti MS9132 (Jonsbo DS339 e VMAX, stesso VID:PID): in più configurazioni con due ponti il driver apriva il pannello di un altro, o un pannello salvato dal C# non veniva riconosciuto | regola unica decisa dall'orchestratore e scritta in `PIANO.md` della corsia (otto punti: nomi di un ponte, famiglie dall'EDID per misura, si apre solo un ponte col nome salvato, tra omonimi prevale la sicurezza, un solo ripiego quando è collegato un solo ponte, mai il ponte di un altro). Scelta riscritta su una tabella di decisione (commit da `24a52dc` a `00f6faf` su `rust-pannelli`). Sette passate dello stesso revisore Opus, l'ultima superata: 6.864 casi di pannello unico e circa 55 mirati senza differenze dalla regola. Runner rieseguito a mano sull'ultimo commit (354 test, 0 falliti). Niente provato su hardware |

## Kit di prova per l'amico

`dist/kit-prova-amico.zip` (fuori da git; si ricrea con `spikes/pacchetto.sh` dopo aver compilato le quattro prove). Verificato sotto Wine il 24/12: i quattro programmi partono ed escono con 0. Non verificato: tutto ciò che riguarda un Windows vero.

## In attesa dell'amico

- Modello del pannello USB, se ne ha uno, con VID:PID e driver.
- Fonte dei sensori (HWiNFO o integrati) e plugin usati.
- Copia di `%LOCALAPPDATA%\InfoPanel` senza `auth.bin` e `logs`.
- PNG dei suoi profili dal server web del programma originale.

Nessuna di queste blocca le fasi in corso.

## DLL di Visual C++ nel pacchetto

Verificato il 24/12/2026: il runtime C non si può collegare staticamente. `skia-bindings` 0.159.0 con `+crt-static` cerca un pacchetto di binari «static» che per `x86_64-pc-windows-msvc` non è pubblicato (404; l'elenco delle release di `rust-skia/skia-binaries` non ne contiene nessuno per Windows), e compilare Skia è escluso. Le DLL che l'eseguibile importa vanno quindi nello zip, prese solo dal pacchetto ufficiale Microsoft Visual C++ Redistributable; in alternativa l'amico installa quel pacchetto. La scelta per una release pubblica (DLL accanto all'eseguibile o solo il rimando a Microsoft) resta al titolare.
