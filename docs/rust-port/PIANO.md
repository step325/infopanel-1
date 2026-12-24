# InfoPanel in Rust — piano

Data: 24/12/2026. Si basa su [ANALISI.md](ANALISI.md) e sui documenti di `analisi/`.

## Obiettivo

Lo stesso programma, riscritto in Rust: prima per Windows 10/11 x64 (lo prova un amico sul suo PC), poi per Linux sullo stesso codice. Si sviluppa su Linux, senza pannelli USB.

## Decisioni del titolare

- Windows prima, Linux dopo.
- LibreHardwareMonitor in due modi: aiutante .NET con la libreria vera (nessun sensore perso) e lettura di un'istanza esterna già aperta.
- Plugin .NET conservati.
- Profili e impostazioni XML compatibili con il programma C# nei due sensi.

## Scelte dell'orchestratore

Sono le mie proposte, prese per non fermare il lavoro. Il titolare può ribaltarle.

| Tema | Scelta | Motivo |
|---|---|---|
| Nome | eseguibile `infopanel-rs`, attività pianificata e cartella dati con nome proprio | convivenza con il programma originale sul PC dell'amico |
| Dati | cartella propria; al primo avvio **copia** quella dell'originale, che non viene mai scritta né ripulita | il C# cancella i profili se trova un file che non legge |
| Disegno | `skia-safe` con binari già compilati | stesso motore del C#, risultato uguale; da confermare con S1 |
| Interfaccia | `egui`/`eframe` | la più rapida per editor e pannelli fitti; da confermare con S4 |
| Overlay | finestra Win32 propria con `UpdateLayeredWindow` | trasparenza per pixel e clic che passa dove è vuoto |
| USB | `nusb`, `hidapi`, `serialport`, SCSI diretto | da confermare con S5 |
| XML | `quick-xml` a eventi, scritto a mano | `serde` non regge `xsi:type` e l'ordine di .NET |
| Privilegi | amministratore per tutto il programma, come oggi | più semplice per le prove; si restringe dopo |
| Host dei plugin | compilato da noi dagli stessi sorgenti, con il profilo Windows completo | l'host separato così com'è non carica i plugin che usano WPF |
| Telemetria | nessuna; rapporto degli errori in un file locale | il Sentry nel codice è dell'autore originale |
| Aggiornamenti | avviso con collegamento alle release del fork | niente eseguibili scaricati senza verifica |
| Account e catalogo plugin | niente account; catalogo dal file pubblico `plugins.json` | l'API serve solo a voti e conteggi |
| Difetti del C# | corretti quelli che perdono dati o bloccano; lasciati uguali quelli che cambierebbero l'aspetto dei profili esistenti | un profilo deve apparire come prima |
| Rimandati | video con audio, gestione memoria dei Turing, XuanFang 3,5", importazione AIDA64, modalità OpenGL | oggi irraggiungibili o secondari |
| Prima consegna | zip portatile, con `--dump-sensors` e `--render-once` | l'installatore viene dopo |

## Struttura

Un workspace Cargo con crate piccoli, perché ognuno si compili e si provi da solo con poca RAM.

```
crates/
  ip-dotnet/     numeri, date e arrotondamenti come .NET
  ip-model/      elementi, profili, impostazioni, XML
  ip-store/      file, copie, migrazioni, import/export
  ip-frame/      fotogramma in memoria, RGB565, trait del codificatore JPEG
  ip-sensors/    HWiNFO, protocollo dell'aiutante, storico; poi Linux
  ip-plugins/    pipe, JSON-RPC, processi, memoria condivisa
  ip-render/     disegno con Skia, immagini, SVG
  ip-video/      processo ffmpeg
  ip-transport/  bulk, HID, seriale, SCSI, versioni finte per i test
  ip-panels/     protocolli e driver, una feature per famiglia
  ip-platform/   monitor, tasti, avvio, notifiche, istanza singola
  ip-overlay/    finestre overlay
  ip-editor/     logica dell'editor senza interfaccia
  ip-web/        server HTTP
  ip-ui/         pagine egui
  ip-app/        eseguibile infopanel-rs
dotnet/
  InfoPanel.Sensors.Libre/   aiutante LibreHardwareMonitor (C#)
  host dei plugin            stessi sorgenti dell'originale, profilo Windows completo
packaging/windows/           zip, poi installatore
spikes/                      prove usa e getta, fuori dal workspace
```

Confine tra disegno e pannelli:

- `ip-render` disegna il profilo e poi lo adatta alla misura di resa del pannello, rotazione compresa (`EnsureBitmapSize`; `analisi/05` §3.12 e `analisi/06` §3.12 passo 2: scala uniforme, centratura, filtro lineare, fasce nere), con Skia come l'originale. Consegna un fotogramma di quella misura, con il tipo di alfa che il C# chiede a `RenderSK`: opaco per Thermalright, Thermaltake, Jonsbo, JL, VMAX e Beada; `Bgra8888` premoltiplicato per Turing seriale, Turing USB e Lian Li (i valori predefiniti, `PanelDrawTask.cs:12`). Con uno sfondo semitrasparente la differenza arriva al pannello seriale, che riceve i colori divisi per l'alfa (`AlphaType::Premultiplied`, `Frame::convert`); sui due percorsi JPEG il file è lo stesso.
- I driver di `ip-panels` applicano con `ip-frame` luminosità, maschera, ritaglio e codifica. Non scalano: un fotogramma della misura sbagliata è un errore (`Frame::require_size`).

Decisione dell'orchestratore (24/12/2026) su quale ponte MS9132 apre un driver (Jonsbo DS339 e VMAX, stesso VID:PID 345F:9132). Regola unica, niente ripieghi per tentativi:

1. **Nomi di un ponte.** Un ponte porta tutti i nomi con cui può essere stato salvato: quello dal seriale di ogni sua interfaccia HID (il nome del C#), quello dal seriale video, gli identificativi di ogni interfaccia e, se nessuna interfaccia HID ha un seriale, anche `USB\VID_345F&PID_9132\` (il nome che il C# salva in quel caso: guarda solo l'HID). Un campo vuoto vale come assente.
2. **Famiglia dall'EDID.** Tre esiti per un driver: «della mia famiglia», «di un'altra famiglia», «sconosciuto». Per il driver DS339 sono di un'altra famiglia solo 320x960 (VMAX) e 320x240 (Valkyrie V360); per il driver VMAX solo 376x960 (DS339) e 320x240. Ogni altra misura letta, un EDID illeggibile e una sonda che non risponde sono «sconosciuto»: lo stesso ponte è venduto dietro pannelli di più misure. Un ponte «di un'altra famiglia» non si apre mai, nemmeno con il nome salvato, e l'errore lo dice (è dell'altra famiglia: va scelto dall'elenco), non `NotFound`. L'apertura non dipende dal riuscire a leggere l'EDID prima dell'accensione: la sessione fa poi ciò che fa il C# (lettura all'avvio, misura predefinita se manca).
3. **Si apre solo un ponte che porta il nome salvato.** I candidati sono i ponti che portano quel nome; da questi si tolgono, in quest'ordine: prima quelli senza interfaccia video (nessuno può pilotarli) e quelli «di un'altra famiglia» (l'EDID si legge dall'HID anche senza aprire il video); poi, SOLO SE ne restano più d'uno, quelli che un altro driver ha salvato con un nome più preciso (l'identificativo di un'interfaccia). Se resta un solo candidato si apre quello, qualunque sia l'esito tra «mia famiglia» e «sconosciuto». Se ne restano più d'uno **devono essere tutti liberi e apribili per poter scegliere**: se uno è occupato la risposta è `Busy`, se uno non si apre si riporta il suo errore, e non si prende mai l'altro; se sono tutti valutabili, uno solo «della mia famiglia» → quello; nessuno «della mia famiglia» e uno solo «sconosciuto» → quello; altrimenti `Ambiguous`. La sicurezza prevale: tra due omonimi non si prende quello rimasto solo perché l'altro in quel momento non risponde. Caso accettato: l'omonimo salvato da un altro driver con il proprio identificativo si toglie anche se quello rimasto ha la sonda muta o una misura terza, e si apre quello rimasto. Anche quando resta un solo candidato, se un altro driver dello stesso tipo lo ha salvato con il suo identificativo la risposta è `Busy`: un pannello scollegato non deve far prendere il gemello; con due voci per lo stesso pannello lo apre quella più precisa.
4. **Un ponte incerto non si apre mai**: se le interfacce del ponte con il nome salvato non si possono abbinare con certezza (HID senza seriale né posizione accanto ad altri), la risposta è `Ambiguous`.
5. **Un solo ripiego, e solo senza scelta**: se nessun ponte porta il nome salvato e al computer è collegato un solo ponte MS9132 in tutto (contando quelli tenuti, quelli riservati e gli HID non assegnati che dichiarano un altro apparecchio), libero, lo si apre se l'EDID è «della mia famiglia» o «sconosciuto». Serve per le impostazioni copiate dal programma originale quando i nomi non coincidono. Con due o più ponti collegati non si ripiega mai: `NotFound`.
6. **Mai il ponte di un altro**: né con l'EDID di un'altra famiglia, né riservato dal nome salvato di un altro driver, né un altro ponte quando il proprio è occupato o non si apre.
7. L'elenco per l'utente propone l'identificativo dell'interfaccia quando un nome è ripetuto, così due pannelli uguali si possono scegliere; la presa di un ponte aperto copre tutte le sue interfacce.
8. **Requisiti per l'elenco vero dei dispositivi** (`ip-transport`, compito 5.9): ogni interfaccia, HID comprese, riporta la posizione fisica del dispositivo a cui appartiene (senza, due ponti uguali non si distinguono e i comandi possono andare a quello sbagliato) e l'identificativo del dispositivo padre, che è il nome salvato dal C# per il VMAX.

Motivo: quattro giri di correzioni sull'abbinamento hanno lasciato ogni volta un caso in cui il driver apriva il pannello sbagliato; l'origine era sempre il ripiego su «un altro ponte non riservato». Rischio accettato: con due pannelli e nomi salvati che non coincidono l'utente deve sceglierli di nuovo dall'elenco, come nel programma originale.

Decisione dell'orchestratore (24/12/2026) sui trasferimenti interrotti, valida per TUTTI i driver di `ip-panels`:

- **Allo stop si finisce il messaggio in corso**, come fa il C#, e solo dopo si manda la sequenza di uscita e si chiude. Si continua a scrivere finché ogni scrittura avanza entro la propria scadenza; non si stimano velocità e non si calcolano limiti sulla velocità di linea.
- **Se una scrittura fallisce o scade a metà di un messaggio, la sessione finisce lì**: non si scrive più nulla su quella connessione (nemmeno lo spegnimento, che cadrebbe dentro i dati attesi dal pannello), si chiude e si riporta l'errore `Unfinished`, così l'interfaccia può dire che il pannello potrebbe dover essere ricollegato. Lo stesso se, pur avanzando, il messaggio non finisce entro un tetto fisso e generoso (costante dichiarata nel codice come scelta nostra, non osservata).
- **Nessun riallineamento tra una sessione e l'altra.** Niente registro dei byte «dovuti» al pannello e niente zeri di riempimento alla riapertura: una sessione nuova comincia sempre con la normale sequenza di apertura, come nel C#. Il riempimento è stato provato e tolto: può sfasare per sempre un pannello sano appena ricollegato, il conteggio dei byte non è affidabile attraverso i buffer del sistema, e il suo beneficio non si può verificare senza hardware.
- Rischio residuo accettato, uguale a quello del programma originale: dopo un trasferimento interrotto un pannello può restare in attesa di dati finché non viene ricollegato. Il programma lo segnala invece di continuare in silenzio.

Decisione dell'orchestratore (24/12/2026) sul JPEG dei pannelli:

- Nel programma i pannelli che ricevono JPEG usano il **codificatore di Skia**, lo stesso del C#, realizzato in `ip-render` dietro il trait `JpegEncoder` di `ip-frame`. Così intestazione (componenti numerati 1, 2, 3, tabelle prima di SOF0), tabelle di Huffman ottimizzate e dimensione dei file sono quelle dell'originale.
- `RustJpegEncoder` resta per i test e come ripiego. Le sue differenze note (componenti numerati 0, 1, 2, SOF0 prima delle tabelle, file più grandi) sono accettate perché non arrivano all'hardware.
- I driver di `ip-panels` non creano il codificatore: lo ricevono da chi li avvia, come `&dyn JpegEncoder`.

Deviazioni dal C#:

- **JPEG più grandi.** `RustJpegEncoder` usa le tabelle di Huffman standard, Skia quelle ottimizzate sull'immagine: a parità di qualità il nostro file è più grande (85.020 byte contro 70.175, il 21% in più, sull'immagine 1920×462 di prova a qualità 95). Vicino al limite di byte di un pannello `encode_within` abbassa quindi la qualità dove il C# la terrebbe: di 5 punti per volta sui Thermalright, di 15 su Jonsbo e JL. In `jpeg-encoder` 0.7.1 le tabelle ottimizzate spezzano l'immagine in tre scansioni, per questo restano spente. Se serve la stessa soglia del C#, si passa ai driver, tramite il trait `JpegEncoder`, un codificatore che le ottimizzi in una sola scansione (Skia da `ip-render`, o libjpeg-turbo).

Regole per la RAM:

1. Skia sta in un crate solo (`ip-render`), `egui` in un altro (`ip-ui`). I driver dei pannelli ricevono un fotogramma, non tipi di Skia.
2. Si lavora con `cargo test -p <crate>`, mai su tutto il workspace per abitudine.
3. `skia-safe` sempre con la feature `no-compile`: se manca il binario pronto la compilazione si ferma, invece di compilare Skia da sorgente.
4. Una compilazione alla volta; `free -h` prima di ogni compilazione pesante.

## Prove preliminari

Programmi da 50-150 righe, usa e getta, per chiudere i dubbi che possono cambiare le scelte.

| # | Prova | Dove | Se fallisce |
|---|---|---|---|
| S1 | `skia-safe` compilata con `cargo-xwin` scrive un PNG con testo, eseguita con Wine | qui | altra combinazione di feature; poi CI su Windows |
| S2 | Lo stesso eseguibile parte con un doppio clic | amico | aggiungere le DLL di Visual C++ |
| S3 | Overlay trasparente: il clic nel vuoto passa, resta sopra | amico | DirectComposition |
| S4 | `eframe`: pagina di proprietà, albero da 2.000 voci, tela a 30 FPS | qui e amico | renderer `wgpu`; poi Slint |
| S5 | Elenco dei dispositivi USB e HID con il loro driver | amico | `rusb` |
| S6 | Registrazione dei byte tra app e host dei plugin | qui | correggere il documento 08 |
| S7 | Tempo di codifica JPEG 1920×480: Skia contro `jpeg-encoder` | qui | scelta del codificatore |

### Esiti

**S1 — riuscita (24/12/2026).** Programma in `spikes/s1-skia-xwin/`.

- Compilata con `cargo xwin build --release --target x86_64-pc-windows-msvc`, Rust 1.99.1, `skia-safe` 0.159.0 con le feature della combinazione piena più `no-compile`: 17,5 secondi, Skia non è stata compilata da sorgente.
- Eseguibile di 7,4 MB; cartella di compilazione 342 MB.
- Eseguita con Wine 11.23 in un prefisso dedicato: uscita 0, PNG 640×200 corretto, con cerchio sfumato ai bordi e testo con `°` e `—`. Skia ha visto 331 famiglie di font attraverso DirectWrite.
- DLL richieste oltre a quelle di Windows: `MSVCP140.dll` e `VCRUNTIME140.dll`. Sul PC dell'amico vanno messe accanto all'eseguibile, o va installato il pacchetto Visual C++ (prova S2).
- Non misurato: il picco di RAM della compilazione (troppo leggera per comparire nel registro di `freno`).

Conseguenza: il motore di disegno è `skia-safe`, e le compilazioni per Windows si fanno su questo PC.

## Fasi

Ogni fase finisce con qualcosa di provato: test verdi qui, e dove serve una consegna all'amico.

| Fase | Contenuto | Si vede | Prova |
|---|---|---|---|
| 0 | Prove S1, S6, S7 | scelte confermate o cambiate | qui |
| 1 | `ip-dotnet`, `ip-model`, `ip-store` | un profilo vero letto e riscritto uguale | test con i dati del port Linux e con la cartella dell'amico |
| 2 | `ip-frame`, `ip-render` | un profilo disegnato in un PNG | confronto con i PNG dell'originale |
| 3 | `ip-platform` (monitor), `ip-overlay`, `ip-app` minimo | **prima consegna**: un profilo dell'amico sul suo desktop | amico, con S2 e S3 |
| 4 | `ip-sensors` e aiutante .NET | valori veri di HWiNFO e LibreHardwareMonitor | qui sui byte, amico dal vivo |
| 5 | `ip-transport`, `ip-panels` | pannelli USB, partendo da quello dell'amico | test sui byte; amico se ha il pannello |
| 6 | `ip-plugins` e host | plugin funzionanti | qui sul protocollo, amico dal vivo |
| 7 | `ip-editor`, `ip-ui` | editor e pagine: il programma è usabile da solo | qui con test dell'interfaccia, amico |
| 8 | `ip-web`, resto di `ip-platform`, aggiornamenti, installatore | pagina web, icona di notifica, tasti globali, avvio con Windows | amico |
| 9 | `ip-video` | video di sfondo | qui e amico |
| 10 | Linux: overlay X11 e Wayland, sensori hwmon, udev | la versione Linux | qui |

Le fasi 4, 5 e 6 non dipendono tra loro e possono andare in parallelo. Fino alla fase 7 i profili si disegnano con il programma originale: il formato resta lo stesso.

## Come si verifica senza hardware

- **XML**: ogni file letto e riscritto deve tornare identico; i file scritti dal Rust vanno riaperti dal C# su una copia della cartella, mai sull'originale.
- **Disegno**: confronto pixel per pixel con i PNG prodotti dal programma originale.
- **Protocolli USB**: test sui byte attesi, presi dai documenti 05-07; dove possibile una cattura USB dal programma originale.
- **Sensori**: un campione vero della memoria condivisa di HWiNFO salvato dal PC dell'amico, riletto qui.
- **Plugin**: protocollo provato con flussi finti e con la registrazione di S6.

## Aperto, da decidere con il titolare

1. Lingua dell'interfaccia: solo inglese come l'originale, o anche italiano.
2. Nome definitivo del programma.
3. Dove fare le compilazioni di rilascio: su questo PC o in CI su Windows.
4. Tutto ciò che dipende dalle risposte dell'amico (vedi la fine di [ANALISI.md](ANALISI.md)).
