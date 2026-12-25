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
| Rimandati | video con audio, video e flussi di rete (`rtsp://`, `http://`: riconosciuti e non riprodotti, si riproducono solo file locali), gestione memoria dei Turing, XuanFang 3,5", importazione AIDA64, modalità OpenGL | oggi irraggiungibili o secondari; per i flussi di rete: ffmpeg aprirebbe indirizzi scritti in un profilo scambiato tra utenti (vedi riga «Video») |
| Codice morto dell'originale (deciso il 24/12) | non si porta ciò che nel C# nessuno chiama: `Resize` di `Extensions/SKBitmapExtensions.cs` (voce 03-68; l'adattamento ai pannelli è già in `ip-render`, `fit.rs`) | l'utente non può notarne la mancanza; cercati i chiamanti in tutto `InfoPanel/`: nessuno |
| Privilegi e cartella del programma (deciso il 24/12) | il programma gira da amministratore, quindi: (1) l'attività pianificata che lo avvia con Windows senza chiedere conferma si registra SOLO se l'eseguibile, la sua cartella e tutte le cartelle sopra sono scrivibili soltanto da amministratori e sistema; altrimenti l'avvio con Windows viene rifiutato con un messaggio che dice di spostare la cartella, per esempio sotto `C:\Program Files`; (2) file, cartelle e indirizzi non si aprono mai dal processo elevato: si chiede a Esplora file, che gira con i diritti normali dell'utente, di aprirli; se non c'è, non si apre nulla e si mostra il percorso | lo zip portatile si scompatta di solito in una cartella dell'utente: un programma senza privilegi potrebbe sostituire l'eseguibile e ottenere i diritti di amministratore al prossimo accesso, oppure cambiare il programma associato a un tipo di file e farlo partire elevato. L'originale registra la stessa attività, ma si installa sotto `Program Files`. Rilievi della revisione di sicurezza automatica sul commit `0a8576b` |
| Programma elevato: ciò che esegue e ciò che avvia (deciso il 24/12, dopo la revisione di sicurezza di `2979777`) | (1) **Avvio con Windows solo da `Program Files`**: l'attività si registra solo se il programma sta sotto la cartella Programmi di Windows (chiesta al sistema, non alle variabili d'ambiente) e se l'eseguibile, ogni file e ogni sottocartella della sua cartella, e le cartelle sopra, sono scrivibili soltanto da amministratori e sistema; collegamenti e giunzioni dentro la cartella fanno rifiutare; un percorso con `%` è rifiutato. (2) **Un rifiuto toglie l'attività**: se il controllo non passa, l'attività già registrata viene cancellata, sia quando l'utente prova ad accenderla sia a ogni avvio del programma. (3) **Messaggio**: dice di COPIARE la cartella sotto `Program Files` (o di scompattare lo zip lì), non di spostarla: una cartella spostata conserva proprietario e permessi di prima. (4) **Ambiente dei processi avviati**: aiutante dei sensori, host dei plugin, aiutante SVG, `ffmpeg` e `ffprobe` partono con un ambiente ricostruito dal sistema (cartelle di Windows e dell'utente chieste al sistema, `PATH` con le sole cartelle di Windows), mai con quello ereditato; i progetti .NET spengono gli startup hook. (5) **`ffmpeg` e `ffprobe` su Windows** si cercano solo nella cartella del programma, mai nel `PATH`. (6) **Plugin aggiunti**: stanno in `%ProgramData%\infopanel-rs\plugins`, creata dal programma con permessi espliciti (scrittura solo ad amministratori e sistema) e ricontrollata, file per file, prima di avviare ogni host; un plugin che non supera il controllo non parte e l'utente lo legge nella pagina. I plugin dell'originale non si copiano da soli al primo avvio: si aggiungono di nuovo dalla pagina. (7) **Indirizzi**: si apre ogni indirizzo `https` ben formato, non un elenco fisso, perché l'apertura passa sempre da Esplora file senza privilegi. (8) **Permessi dell'attività**: quelli predefiniti del servizio, come l'originale; da osservare su Windows. (9) **Scritture nella cartella dati** (deciso il 24/12 dopo la terza revisione del compito S.2, che passando da una giunzione in `assets` ha fatto copiare al programma un file dell'utente in `Program Files` e tra i plugin protetti): su Windows il programma non scrive e non cancella mai attraverso un collegamento. Prima di creare, copiare, rinominare o cancellare, la radice dei dati e ogni cartella fino alla destinazione devono essere cartelle vere, senza reparse point, e così il file di destinazione se esiste già; altrimenti rifiuto con messaggio. Vale per impostazioni, profili, risorse, importazione, prima copia, cestino, pulizie, log e rapporti di errore. La prima copia e l'aggiornamento dei profili vecchi non seguono collegamenti nemmeno in lettura. (10) **Dove può stare la cartella dati**: senza `--data-dir` deve stare, per dove porta davvero, dentro la cartella dell'utente data dal sistema; in ogni caso non può essere, contenere o stare dentro la cartella del programma, le cartelle Programmi, la cartella di Windows e `%ProgramData%\infopanel-rs`. (11) **Che cosa entra nelle risorse di un profilo**: solo file con un'estensione di immagine o di video che il programma sa mostrare; vale per l'aggiunta dall'interfaccia, per l'aggiornamento dei profili vecchi, per l'importazione e per la prima copia. Gli altri file si saltano e si contano nel log. (12) **Giunzioni create da chi non è amministratore**: il processo chiede a Windows di non seguirle (politica «redirection trust»), dove il sistema la offre; dove non la offre resta la regola 9, con una riga nel log. (13) **Dove scrivono gli host dei plugin** (deciso il 24/12 dopo il compito 10.5, su rilievo dello stesso esecutore e della revisione automatica): su Windows gli host, che girano con i diritti del programma, tengono impostazioni e log dei plugin in `%ProgramData%\infopanel-rs\hosts`, cartella sorella di quella dei plugin, creata e ricontrollata allo stesso modo prima di ogni avvio; non nella cartella dati, dove un programma senza privilegi potrebbe cambiare le impostazioni di un plugin elevato o deviare le scritture con un collegamento messo dopo il controllo. Su Linux restano nella cartella dati, con la regola 9. L'archivio di un plugin scelto dall'utente si apre una volta sola e l'installazione rifiuta se la cartella installata non è quella giudicata. (14) **La cartella condivisa deve essere stata creata dal programma** (deciso il 24/12 sera dopo la rilettura indipendente delle correzioni, rilievo dedotto dal codice e non provato su Windows): `%ProgramData%\infopanel-rs` è fidata solo se l'ha creata questo programma, in un solo passo e già con i permessi stretti, e se il suo identificativo sul disco è quello che il programma ha annotato nel registro di sistema (`HKLM\SOFTWARE\infopanel-rs`, scrivibile solo dagli amministratori). Una cartella trovata senza questo segno viene messa da parte (`infopanel-rs.set-aside-<n>`) e ne viene creata una nuova, con un avviso all'utente; se non si riesce a metterla da parte nessun host di plugin parte. Motivo: proprietario e permessi attuali non bastano, perché un programma senza privilegi può spostare lì, prima del primo avvio, una cartella creata da un programma elevato dentro la cartella dell'utente (proprietario Administrators) dopo averla riempita e ristretta. (15) Dove la regola 12 non è attiva (Windows che non la conosce), alla chiusura il programma non cancella il file `<cartella dati>.pid`: la cancellazione, fatta con i diritti di amministratore dopo un controllo, lascerebbe la stessa corsa delle scritture, e il file rimasto non fa danno perché un numero è creduto solo se nomina una copia di questo programma partita prima del file. La cartella condivisa già segnata come nostra si riconosce senza prendere il blocco fra le copie del programma: il blocco serve solo quando va creata o messa da parte. **Limiti dichiarati**: con il controllo dell'account utente (UAC) spento Esplora file è elevato e lo è anche ciò che apre; il programma, come l'originale, gira da amministratore e scrive nella cartella dati dell'utente: sui sistemi senza la regola 12 resta una corsa (una cartella scambiata con una giunzione tra il controllo e la scrittura). Altri limiti accettati il 24/12: (a) l'aggiornamento dei profili vecchi e la prima copia leggono con i diritti di amministratore il file che un profilo nomina, e lo copiano dove l'utente legge: lo limita solo l'elenco delle estensioni (immagini e video); allo stesso modo il disegno apre con i diritti di amministratore l'immagine o il video che un profilo nomina con un percorso assoluto o raggiunge da un collegamento dentro `assets`, e lo mostra a schermo: è lo stesso modello dell'originale, e lo chiude solo il rimedio di fondo; (b) l'attività dell'avvio con Windows non passa `--data-dir`: chi ha spostato `Local AppData` fuori dalla cartella dell'utente riceve un rifiuto a ogni accesso e deve avviare a mano con `--data-dir`; (c) cartelle dati in OneDrive o su volumi con deduplicazione hanno attributi di reparse point e vengono rifiutate, con il messaggio che dice di usare un'altra cartella; (d) con la regola 12 attiva, chi ha spostato cartelle con una giunzione fatta da utente normale non le raggiunge più dal programma; (e) le estensioni `bmp` e `ico`, che il disegno saprebbe aprire, non sono ammesse tra le risorse, come nell'originale, che lascia scegliere solo `jpg`, `jpeg`, `png` e `gif`; (f) i nomi che il programma usa per riconoscere un'altra sua copia e per il blocco della cartella condivisa sono oggetti con nome di Windows, che un programma senza privilegi dello stesso utente può occupare prima: ottiene che il programma creda di essere già aperto o che al primo avvio gli host dei plugin non partano (con il messaggio «another program is holding the lock»), non diritti in più; lo stesso programma può già cancellare profili e impostazioni dell'utente; (g) le password negli indirizzi scritti nel log sono nascoste con regole sul testo, non con certezza: può restare leggibile un pezzo di una password che contiene `/` e poi uno spazio in un indirizzo scritto senza schema, di una che contiene `/` e un a capo, o di credenziali senza `:` che contengono `/` (`http://tok/en secret@cam`); il LEGGIMI dice di guardare il log prima di mandarlo; (h) i messaggi mostrati prima che la riga di comando sia accettata (un `--data-dir` rifiutato, il rifiuto dell'ambiente) compaiono con la cartella corrente ancora quella di chi ha avviato il programma, come nell'originale: la cartella del programma diventa quella corrente subito dopo; (i) della firma del pacchetto Microsoft da cui vengono le DLL di Visual C++ non si verificano l'ora della controfirma né la revoca, e la versione non è fissata: un pacchetto Microsoft più vecchio ma firmato passerebbe. Il rimedio di fondo, cioè il programma senza privilegi e il solo aiutante dei sensori da amministratore, è rimandato a dopo il collaudo | la revisione ha mostrato tre vie per avere i diritti di amministratore senza conferma: l'attività vecchia che resta dopo un rifiuto, le variabili d'ambiente dell'utente lette dal runtime .NET dell'aiutante (`DOTNET_STARTUP_HOOKS`, profiler), i plugin in una cartella scrivibile dall'utente. Limitare a `Program Files` toglie anche la corsa fra controllo e registrazione, possibile solo in cartelle create dall'utente sotto la radice del disco. L'originale ha le stesse debolezze; qui si chiudono quelle che danno privilegi senza conferma |
| Differenze dall'originale dichiarate dopo il collegamento del programma (24/12) | (1) Alla sospensione del PC si fermano solo i pannelli, come nell'originale (`InfoPanel/App.xaml.cs:400-437`): gli host dei plugin non si toccano. (2) Griglia, riquadri di selezione e gruppo evidenziato si disegnano sulla finestra overlay del profilo in modifica e sulla tela dell'editor, non sui pannelli USB né nella pagina web come fa l'originale. (3) Le frecce non muovono gli elementi bloccati; nell'originale sì. (4) Un clic sinistro sulla finestra overlay di un altro profilo toglie la selezione e basta; il primo clic fuori dalla selezione sposta sempre la finestra. (5) Una voce di pannello spenta smette di riservare il proprio dispositivo solo quando un'altra voce accesa nomina lo stesso dispositivo (lo stesso ponte salvato come DS339 e come VMAX); negli altri casi lo riserva, così un pannello acceso ma scollegato non adotta quello spento dello stesso modello. (6) Il modello di un pannello Thermalright è mostrato con le misure nella riga sotto il nome, non fra parentesi nel nome; un pannello ChiZhu appena trovato resta «Unknown» finché non viene acceso, perché le sonde dell'originale non sono portate. (7) PawnIO: il programma apre la pagina ufficiale di scaricamento e non installa nulla. (8) Il file di configurazione di un plugin aggiunto sta nella cartella protetta dei plugin: per salvarlo serve un editor aperto come amministratore, e il programma lo dice. (9) Impostazioni e log dei plugin stanno in `%ProgramData%\infopanel-rs\hosts\<SID dell'utente>`, leggibili solo da amministratori e sistema, non nella cartella dati. (10) Voce «Exit» nel menu, assente nell'originale, finché non c'è l'icona nell'area di notifica. (11) LibreHardwareMonitor letto da un programma esterno (modo B): impostazione nuova `LibreHardwareMonitorExternal`, che l'originale ignora. (12) Log: non si portano il livello Debug delle build di sviluppo, la coda in memoria delle ultime 2000 righe (nell'originale nessuno la legge) e l'uscita verso il debugger di Windows; servono solo a chi sviluppa (voci 11-22, 11-23, 11-24). (13) Un errore non previsto nel thread dell'interfaccia lascia il rapporto in un file locale e la riga nel log, poi il programma si chiude; l'originale prosegue. Proseguire con lo stato dell'interfaccia a metà rischierebbe di salvare profili rovinati; disegno e pannelli, che hanno uno stato proprio, proseguono dopo un loro errore (voce 11-28). (14) FFmpeg non è nello zip: il LEGGIMI dice dove scaricare `ffmpeg.exe` e `ffprobe.exe` e di metterli nella cartella del programma; si distribuiranno con l'installatore (voce 11-45). (15) Lo zip del collaudo si consegna a mano; la pubblicazione tra le release del fork, a cui porta la pagina Updates, si fa dopo il collaudo e con il sì del titolare. Fino ad allora il fork non ha release e il programma non annuncia nulla (verificato il 24/12: zero release). Il flusso `.github/workflows/dotnet-desktop.yml` dell'originale resta com'è e parte solo su `main`, `master` e sui tag (voce 11-51). (16) L'immagine `home.jpg` della pagina iniziale non si porta (voce 11-44). (17) Con una finestra di Windows per scegliere un file aperta, il thread dell'interfaccia è fermo: i pannelli si fermano comunque alla sospensione e alla fine della sessione, dal thread di sistema, ma ripartono dopo il risveglio solo quando la finestra è chiusa; alla fine della sessione non si scrive ciò che era ancora in attesa (le modifiche dell'ultimo mezzo secondo) e un secondo avvio riceve «non risponde». (18) Se l'avvio con Windows viene rifiutato, l'interruttore «Run on startup» si spegne e si salva spento, con il motivo a video, come quando l'attività viene tolta perché il programma non è protetto. (19) Aggiornamento disponibile: un fumetto dell'icona nell'area di notifica, il cui clic apre la pagina Updates, al posto della notifica con il pulsante «View Update»; lo dà solo il primo controllo dopo l'avvio. (20) Server web: una porta occupata o un indirizzo non valido sono detti all'utente, non solo scritti nel log; i nomi con cui il PC può essere chiamato sono il nome del computer, il nome completo e `<nome>.local`, solo se l'ascolto non è su `localhost`; la prima richiesta di un profilo che nessuno stava disegnando aspetta fino a 2 secondi, e dopo 5 secondi senza richieste quel profilo non si disegna più per il web. (21) Alla fine della sessione di Windows i file orfani non vengono spostati nel cestino del programma e le attese sono più brevi (pannelli 1,5 s, disegno 1 s), per rispondere a Windows entro 4,5 secondi. (22) Il tasto globale che cambia il profilo di un pannello vale anche per Thermaltake, JL e Jonsbo; l'originale ne cambia cinque tipi e per gli altri il tasto non fa nulla. (23) Con «Run on startup» spento l'attività dell'avvio con Windows viene tolta a ogni avvio, come nell'originale: chi avvia una volta con un altro `--data-dir` in cui l'interruttore è spento toglie l'attività, che torna da sola al successivo avvio normale (le impostazioni solite hanno ancora l'interruttore acceso); con un `settings.xml` rovinato l'interruttore va riacceso. (24) Un solo Job Object sul processo del programma, al posto di uno per ogni aiutante: quando il programma finisce Windows chiude con lui ffmpeg, ffprobe, il lettore degli SVG, gli host dei plugin e l'aiutante dei sensori; ciò che si apre tramite Esplora file non ne fa parte. (25) Senza `ffmpeg.exe` nella cartella del programma un elemento video resta un riquadro vuoto e la pagina Design lo dice sotto la riga dell'elemento, con un solo avviso e una sola riga nel log; la scritta resta fino al riavvio anche se ffmpeg viene copiato a programma aperto. Per i video di una lista `.m3u` il messaggio d'errore non riporta il motivo dato da ffmpeg. (26) Nella pagina dei plugin la data di una versione è il solo giorno (UTC), senza ora e senza «Today» e «Yesterday». (27) Nelle anteprime dei profili restano in memoria fra un giro e l'altro le immagini, non i video (al massimo 8 lettori aperti). (28) Il numero del processo scritto accanto alla cartella dati è creduto se il processo è partito non oltre un secondo dopo la data del file: l'ora del file e quella di avvio non vengono dallo stesso orologio. (29) La finestra della console: a un avvio con doppio clic, da collegamento o dall'attività dell'avvio con Windows il programma stacca la propria console, che può comparire per un attimo; avviato da un terminale già aperto come amministratore la tiene e ci scrive il registro (da un terminale normale Windows, per la conferma da amministratore, apre una console nuova, che viene staccata allo stesso modo). L'originale non ha console. (30) Nel catalogo dei plugin non si scarica né si mostra l'icona di ogni plugin: è lavoro di aspetto, come le altre icone rimandate, e toglie un'immagine presa dalla rete e aperta da un programma elevato (voce P08-52). | emerse dai resoconti dei compiti 10.2-10.5 e dal ripasso del registro; vanno nel LEGGIMI in parole semplici e, dove serve, tra i passi di `COLLAUDO.md` |
| Cattura dei tasti globali (deciso il 24/12) | la combinazione che l'utente preme nella casella dei tasti globali viene letta dal sistema, non da egui: alla pressione il programma riceve il codice virtuale di Windows e i modificatori veri (Ctrl, Alt, Maiusc, tasto Windows), attraverso un gancio dei messaggi che `ip-app` installa e `ip-platform` interpreta; egui serve solo dove il sistema non dà nulla (prove su Linux). Nel file si scrive il nome di `XmlSerializer`, a video quello di `Key.ToString()` | egui confonde o perde diversi tasti (tastierino, AltGr sulle tastiere italiane, tedesche e francesi, tasti copia e taglia), e una scorciatoia globale salvata diversa da quella premuta non dà nessun avviso. Terzo giro di revisione del cancello 7.5-7.6 |
| Interfaccia: ciò che non si porta (deciso con la corsia 7) | (1) le funzioni che la guida utente promette ma che nel codice originale non esistono (Ctrl+D, frecce da 1 px, trascinamento dei sensori sulla tela, annulla illimitato) sono rimandate; (2) pagina Account, accesso e API di infopanel.net, voti e conteggi del catalogo non si portano (vedi riga «Account e catalogo plugin»); (3) collegamenti dell'autore originale a negozio, donazioni, recensioni, Discord e Reddit non si riportano: restano la guida, il repository originale e quello del fork; (4) effetto Mica di Windows 11 e tema preso da Windows rimandati: vale il tema salvato; (5) la finestra Turing per i video non si porta (riguarda la memoria dei Turing, già tra i rimandati); (6) aggiornamenti: solo avviso con collegamento alle release del fork, nulla viene scaricato ed eseguito | il fork non ha i servizi dell'autore originale; egui non ha Mica; un programma elevato non deve eseguire ciò che scarica |
| PawnIO | il driver PawnIO non si ridistribuisce e non si installa dal programma: se manca, il programma lo dice e propone di aprire il sito ufficiale | è un driver del kernel di terzi: lo installa l'utente dalla fonte ufficiale |
| Memoria a finestra ridotta | non si porta la chiamata che, a finestra ridotta, forza la raccolta della memoria e svuota il working set (`MainWindow.xaml.cs`, `SetProcessWorkingSetSize`; voce UI-22) | serve a un programma .NET con memoria gestita; in Rust non c'è nulla da raccogliere e svuotare il working set rallenta solo il ritorno della finestra |
| Icone dell'interfaccia (deciso il 24/12) | rimandate: menu, elenco degli elementi e alberi dei sensori mostrano parole al posto delle icone di tipo e di sorgente (voci 10-48 e 04-35) | i font di egui non hanno quei simboli e portare un set di icone è lavoro di aspetto, non di funzione |
| Font all'apertura del pannello (deciso il 24/12) | non si copia la conversione che l'originale fa su font e grassetto/corsivo appena si seleziona un elemento di testo (voce 10-82): il file resta com'è finché l'utente non cambia il campo | è tra i difetti dell'analisi 10 §3.18: modifica il profilo senza che l'utente abbia fatto nulla |
| Prima consegna | zip portatile, con `--dump-sensors` e `--render-once` | l'installatore viene dopo |
| SVG (deciso il 24/12, rivisto lo stesso giorno) | gli SVG si leggono E SI DISEGNANO in un processo aiutante separato (`infopanel-svg`, crate `ip-svg`, in Rust puro con `usvg` e `resvg`, senza Skia), con tetto di memoria e di tempo; il programma riceve solo i pixel, alla misura a cui l'elemento li mostra, e li tratta come un'immagine qualunque. Nel programma non resta nessun lettore né disegno di SVG | primo tentativo: l'aiutante risolveva il documento e Skia lo disegnava nel programma a ogni fotogramma, con un controllo di costo e profondità. La revisione indipendente ha mostrato che non regge: 180 byte con un tratteggio minuscolo tengono il disegno 127 s a fotogramma, 2 KB di gruppi annidati con opacità, maschera e filtro portano il programma a 5,9 GB, un PNG incorporato di 146 KB si espande in 900 MB. Ogni peso aggiunto lasciava un altro caso scoperto. Disegnando nell'aiutante il costo è limitato per costruzione: se sfora, muore l'aiutante e si perde solo l'immagine. Prezzo: un SVG ruotato è un'immagine ruotata (bordi appena diversi dall'originale), e la resa è quella di `resvg` e non di Skia |
| Percorsi (deciso il 24/12) | percorsi di rete e di dispositivo di Windows (`\\server\…`, `\\?\`, `\\.\`, nomi come `COM3`) rifiutati per immagini e video; regola unica nel crate `ip-paths` | aprirli fa partire un'autenticazione verso il server, e i profili si scambiano tra utenti. Deviazione dall'originale; un disco di rete con lettera di unità resta ammesso |
| Video (deciso il 24/12) | ffmpeg apre solo MP4/MOV, MKV/WebM e AVI (`-format_whitelist`); le liste HLS `.m3u8` non si riproducono, di un `.m3u` si legge la prima voce | un file che ffmpeg riconosce come lista (HLS, DASH, concat) gli fa aprire altri file, anche di rete: provato con ffmpeg 9.1 |

## Struttura

Un workspace Cargo con crate piccoli, perché ognuno si compili e si provi da solo con poca RAM.

```
crates/
  ip-dotnet/     numeri, date e arrotondamenti come .NET
  ip-eval/       dal valore del sensore a testo, colore e numero da disegnare (senza Skia)
  ip-model/      elementi, profili, impostazioni, XML
  ip-store/      file, copie, migrazioni, import/export
  ip-frame/      fotogramma in memoria, RGB565, trait del codificatore JPEG
  ip-sensors/    HWiNFO, protocollo dell'aiutante, storico; poi Linux
  ip-plugins/    pipe, JSON-RPC, processi, memoria condivisa
  ip-paths/      giudizio sul testo di un percorso: rete, dispositivo, nome semplice
  ip-svg/        lettura e disegno degli SVG con resvg, nel processo aiutante infopanel-svg
  ip-render/     disegno con Skia, immagini; degli SVG riceve solo i pixel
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
- **Misura dei video ruotati** (`ip-video`). L'originale riporta la misura memorizzata nel file (`LockedImage.cs:202-203`); noi quella mostrata, con la rotazione di 90° applicata. Un elemento immagine con misura automatica su un video girato in verticale cambia proporzioni rispetto al C#: chi scrive `ip-render` lo tenga presente.
- **Voci relative di un `.m3u`** (`ip-video`): sono cercate nella cartella dell'elenco.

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
| 2 | `ip-eval`, `ip-frame`, `ip-render` | un profilo disegnato in un PNG | confronto con i PNG dell'originale |
| 3 | `ip-platform` (monitor), `ip-overlay`, `ip-app` minimo | **prima consegna**: un profilo dell'amico sul suo desktop | amico, con S2 e S3 |
| 4 | `ip-sensors` e aiutante .NET | valori veri di HWiNFO e LibreHardwareMonitor | qui sui byte, amico dal vivo |
| 5 | `ip-transport`, `ip-panels` | pannelli USB, partendo da quello dell'amico | test sui byte; amico se ha il pannello |
| 6 | `ip-plugins` e host | plugin funzionanti | qui sul protocollo, amico dal vivo |
| 7 | `ip-editor`, `ip-ui` | editor e pagine: il programma è usabile da solo | qui con test dell'interfaccia, amico |
| 8 | `ip-web`, resto di `ip-platform`, aggiornamenti, installatore | pagina web, icona di notifica, tasti globali, avvio con Windows | amico |
| 9 | `ip-video` | video di sfondo | qui e amico |
| 10 | Linux: overlay X11 e Wayland, sensori hwmon, udev | la versione Linux | qui |

Le fasi 4, 5 e 6 non dipendono tra loro e possono andare in parallelo. Fino alla fase 7 i profili si disegnano con il programma originale: il formato resta lo stesso.

## Esiti delle fasi

Per ogni fase, gli agenti che hanno scritto il codice e quelli, diversi, che lo hanno rivisto sono elencati con il loro identificativo in [REVISIONI.md](REVISIONI.md). I controlli finali di tutte le fasi sono in fondo a questa sezione.

### Fase 1 — chiusa il 24/12/2026

Crate `ip-dotnet`, `ip-model`, `ip-store`: otto compiti, tutti chiusi con i controlli verdi.

**Criterio della fase**: i file di prova `displayitems.xml`, `profiles.xml` e `settings.xml` (scritti da .NET, presi dal port Linux e mai modificati: verificato con `cmp` contro gli originali) vengono letti e riscritti identici byte per byte. Test: `the_linux_sample_is_kept_byte_for_byte`, `profile_files_are_kept_byte_for_byte`, `settings_files_are_kept_byte_for_byte`. Il primo confrontava due testi dopo una conversione tollerante da UTF-8: l'orchestratore lo ha stretto al confronto sui byte grezzi (`f70a043`) e passa.

**Controlli rieseguiti dall'orchestratore** sul ramo `rust` dopo l'unione delle corsie (`tests/run_all_tests.sh`, uscita 0, «TUTTO VERDE»): `cargo fmt --check`, `cargo clippy -D warnings`, `cargo audit` su 76 dipendenze senza segnalazioni, nessun file oltre 200 righe; test passati `ip-dotnet` 32, `ip-model` 104, `ip-store` 79 (1 ignorato: chiede una cartella dati di esempio, cioè quella dell'amico).

**Revisione** (agente Opus diverso da chi ha scritto il codice, con correzioni affidate a un terzo agente):

| Crate | Giri | Rilievi gravi corretti | Esito finale |
|---|---|---|---|
| `ip-dotnet` | 3 | 3 (più 7 minori) | nessun rilievo grave, 2 minori aperti |
| `ip-model` | 2 | 2 (più 7 minori) | nessun rilievo grave, 5 minori aperti |
| `ip-store` | 2 | 3 (più 7 minori) | nessun rilievo grave, 8 minori aperti |

Il revisore di `ip-model` ha confrontato il Rust con le classi C# vere su circa 61.500 documenti generati; quello di `ip-dotnet` ha confrontato date e numeri con .NET su 60.000 valori e su tutte le lingue.

**Osservato e dedotto.** I valori attesi vengono da un oracolo: .NET 8 su Linux che esegue il vero `XmlSerializer` sui file modello C# di Windows. Non è stato osservato nessun file scritto da .NET su Windows: fine riga, lingua di sistema e separatori di Windows restano da confermare con la cartella dati dell'amico.

**Rilievi minori aperti**, da chiudere in un giro di pulizia prima del pacchetto finale. I due che contano di più:

- `ip-store`, pulizia dei file temporanei (`upkeep.rs`): cancella in modo definitivo i file degli asset il cui nome finisce in `.<cifre>-<cifre>.tmp` e segue le cartelle di asset che sono collegamenti. Va limitata ai file creati dal programma e non deve seguire i collegamenti.
- `ip-store` e `ip-sensors` pubblicano due tipi diversi con lo stesso nome `HwInfoKey`: va unificato prima di collegare i sensori in `ip-app`.

**Vincoli per chi usa questi crate**, emersi dal lavoro:

- chi carica un profilo per disegnarlo o modificarlo deve chiamare `normalize` (per esempio la ciambella che impone larghezza e altezza);
- i colori restano il testo letto dal file: il `#` mancante non viene aggiunto, chi disegna deve tollerarlo;
- `first_run` va chiamato prima di `Store::new` e prima di scrivere qualsiasi cosa, log compresi: è l'unico controllo che impedisce di usare come cartella dati quella del programma C#;
- `import` restituisce il profilo ma non lo aggiunge alla lista: chi chiama deve aggiungerlo e salvare prima di lanciare la pulizia, altrimenti i file appena importati finiscono nel cestino.

### Fase 2 — chiusa il 24/12/2026

Crate `ip-eval`, `ip-frame` (scritto nella corsia dei pannelli), `ip-render`, più `ip-svg` e `ip-paths` nati dalle revisioni.

**Criterio della fase**: un profilo disegnato in un PNG e confrontato con l'originale. L'oracolo (`tools/oracle/render`, `profile`, `images`, `eval`) esegue il C# vero con SkiaSharp 3.119.2 e RichTextKit su .NET 8; le scene coincidono salvo i bordi dei glifi e delle curve, con i margini scritti nei test (`every_scene_of_the_profile_looks_like_the_oracle_observed`).

**Controlli rieseguiti dall'orchestratore**: `tests/run_all_tests.sh ip-paths ip-svg ip-render` su `2806522`, «TUTTO VERDE», 204 test, 0 falliti, 0 ignorati (fmt, clippy senza avvisi, audit su 232 dipendenze senza segnalazioni, nessun file oltre 200 righe). `ip-eval` e `ip-frame` verdi nel giro completo sul ramo unito del 24/12 mattina.

**Revisione** (agenti Opus diversi dagli autori): `ip-eval` superata al primo giro; `ip-render` 2.2-2.3 al terzo; `ip-render` 2.4-2.5 NON superata per gli SVG (un file di pochi byte bloccava o chiudeva il programma), da cui la decisione di disegnarli in un processo aiutante (`ip-svg`), superata al terzo giro con i sei minori poi chiusi.

**Mai provato**: resa dei font con DirectWrite su Windows vero; `ip-render` e `ip-svg` sotto Wine sono eseguiti solo attraverso le prove di `ip-app`.

### Fase 3 — chiusa il 24/12/2026 (programma minimo)

Crate `ip-platform` (monitor, cartelle, istanza singola), `ip-overlay`, `ip-app` con l'eseguibile `infopanel-rs` e il primo `packaging/windows/build.sh`.

**Criterio della fase**: l'eseguibile compilato con `cargo-xwin` parte sotto Wine e `--render-once` disegna il profilo dimostrativo con il suo SVG (`the_demo_profile_is_drawn_with_its_svg`, verde su Linux e sotto Wine). La consegna all'amico non è ancora avvenuta: arriva con il pacchetto completo.

**Controlli rieseguiti dall'orchestratore**: `ip-platform ip-overlay` «TUTTO VERDE», 212 test, 0 falliti, 3 ignorati (2 prove con finestre vere, mai lanciate); `ip-app` su `6f9f63e` «TUTTO VERDE», 181 test, 0 falliti, 1 ignorato; prove Windows eseguite solo sotto Wine.

**Revisione**: `ip-platform` superata al secondo giro; `ip-overlay` e `ip-app` fermi dopo tre giri e chiusi con un agente dedicato più una revisione Opus indipendente ciascuno (vedi `STATO.md`, cancelli accettati).

**Mai provato**: finestre vere, più monitor, DPI misti, Windows vero.

### Fase 4 — chiusa il 24/12/2026 (libreria e aiutante)

Crate `ip-sensors`, aiutante .NET per LibreHardwareMonitor in `dotnet/`. HWiNFO dalla memoria condivisa, LibreHardwareMonitor nei modi A (aiutante con la libreria vera) e B (istanza esterna già aperta).

**Controlli rieseguiti dall'orchestratore** con la fase 6: 318 test Rust, 0 falliti, 6 ignorati. **Revisione**: tre giri, cancello 4.3-4.4 chiuso con un agente dedicato. **Mai provato**: sensori veri; il collegamento alle pagine e al programma è nei compiti 10.2 e 10.5.

### Fase 5 — chiusa il 24/12/2026 (driver)

Crate `ip-frame`, `ip-transport`, `ip-panels`: le famiglie Beada, Turing seriale e USB, Thermalright, Thermaltake, Jonsbo, Lian Li, JL e VMAX.

**Controlli rieseguiti dall'orchestratore**: `ip-transport ip-panels` su `c545e63`, «TUTTO VERDE», 579 test, 0 falliti, compresi clippy per Windows e prove sotto Wine. **Revisione**: tre cancelli fermi e chiusi con decisioni scritte (codificatore JPEG, Turing seriale, ponti MS9132). **Mai provato**: nessun pannello vero è mai stato collegato; l'avvio dal programma è nel compito 10.4.

### Fase 6 — chiusa il 24/12/2026 (libreria e host)

Crate `ip-plugins` e host dei plugin compilato dagli stessi sorgenti .NET. **Controlli**: vedi fase 4; `ip-plugins` rieseguito sul ramo unito, 174 test, 0 falliti, 4 ignorati, con l'host C# vero avviato sotto Wine. **Mai provato**: plugin su Windows vero; la pagina e l'avvio dal programma sono nel compito 10.5.

### Fase 7 — chiusa il 25/12/2026 (editor e pagine)

Crate `ip-editor` (7.1, 7.2) e `ip-ui` (7.3-7.6), collegati al programma dai compiti 10.2-10.5: pagine, editor sulla tela e sull'overlay, campi numerici, cattura dei tasti. Il programma si usa da solo.

**Controlli rieseguiti dall'orchestratore** su `21673ad` (`tests/run_all_tests.sh`, un crate alla volta, uscita 0, «TUTTO VERDE»: `cargo fmt --all -- --check` senza differenze, `cargo clippy --all-targets -- -D warnings` senza avvisi, `cargo test`, `cargo audit` su 446 dipendenze senza segnalazioni, nessun file oltre 200 righe): `ip-editor` 115 passati, 0 falliti, 0 ignorati; `ip-ui` 346 passati, 0 falliti, 0 ignorati.

**Revisione** (agenti Opus diversi dagli autori): `ip-editor` superata alla quarta revisione (0 differenze dal C# durante il gesto su 5105 sequenze casuali); `ip-ui` 7.3-7.4 con due revisioni indipendenti e prove di mutazione, 7.5-7.6 con una rilettura finale; collegamento 10.2-10.5 con cinque revisioni nella corsia 8 e due riletture delle correzioni (la seconda superata). Dettaglio in [STATO.md](STATO.md), cancelli accettati e riga 8.

**Commit e push**: tutto sul ramo `rust` del fork, pubblicato il 25/12. **Mai provato**: finestra vera con eframe e OpenGL, ordine reale degli eventi di mouse e tastiera, su Windows.

### Fase 8 — chiusa il 25/12/2026 (pagina web, sistema, pacchetto)

Crate `ip-web` (8.1), resto di `ip-platform` (8.2: istanza singola, avvio con Windows, icona, tasti globali, protezioni del programma elevato), collegamento finale in `ip-app` (8.3a, 8.3c, 8.3d) e pacchetto con `COLLAUDO.md` (8.3b). Aggiornamenti: solo avviso con collegamento alle release del fork; installatore rimandato a dopo il collaudo (riga «Prima consegna»).

**Controlli rieseguiti dall'orchestratore** su `21673ad` (stessi passi, più clippy e test per Windows sotto Wine per `ip-platform` e `ip-app`): `ip-web` 47 passati, 0 falliti, 2 ignorati; `ip-platform` 413 passati, 0 falliti, 7 ignorati; `ip-app` 582 passati, 0 falliti, 3 ignorati.

**Revisione** (agenti Opus diversi dagli autori): `ip-web` superata alla quarta revisione; avvio con Windows e programma elevato con revisioni di sicurezza indipendenti nelle corsie S e due riletture (la seconda superata, 17 mutazioni su 17 viste); 8.3a-8.3d con due giri (due importanti corretti in `cede7d8`); 8.3b con due giri (tre punti di `COLLAUDO.md` corretti in `a683d41`); i quattro giri di chiusura con tre riletture indipendenti, tutte superate, l'ultima sui commit `0db6040`-`62141bd`. I minori rimasti sono in `STATO.md`.

**Pacchetto**: `dist/infopanel-rs-windows-x64.zip` (fuori da git), sha256 `1aec4a966265102e823fd41f15b0fe311460f5adc3b89ccc65664d70a8e2ece5`, versione `0.1.0 (commit 62141bd)`: `infopanel-rs.exe` compilato con cargo-xwin, `infopanel-svg.exe`, aiutante .NET dei sensori, host dei plugin con i due plugin inclusi, DLL di Visual C++ dal pacchetto Microsoft con firma verificata, LEGGIMI, licenze. Provato dall'orchestratore sotto Wine senza schermo dall'eseguibile estratto: `--version` uscita 0; `--render-once Demo --demo-sensors` uscita 0, PNG 640x360 guardato, con tutti i 15 tipi di elemento; risorse `ICON`, `GROUP_ICON`, `MANIFEST`.

**Commit e push**: tutto sul ramo `rust` del fork, pubblicato il 25/12. **Mai provato**: nulla su Windows vero: icona nell'area di notifica, tasti globali, attività pianificata, sospensione e fine sessione, permessi reali di `%ProgramData%\infopanel-rs` e di `HKLM\SOFTWARE\infopanel-rs`, giunzioni e «redirection trust», distacco della console, pagina web da un altro dispositivo.

### Fase 9 — chiusa il 25/12/2026 (video)

Crate `ip-video` (9.1) e video nel disegno (10.1, in `ip-render` e `ip-app`), con `ffmpeg.exe` e `ffprobe.exe` messi dall'utente nella cartella del programma; senza audio; niente video dalla rete.

**Controlli rieseguiti dall'orchestratore** su `21673ad` (stessi passi): `ip-video` 86 passati, 0 falliti, 0 ignorati; `ip-render` 197 passati, 0 falliti, 0 ignorati.

**Revisione**: `ip-video` con una revisione Opus indipendente superata con prove di mutazione (cancello 9.1 in `STATO.md`); il video nel disegno rivisto nella corsia del disegno e nel collegamento finale (8.3c).

**Commit e push**: tutto sul ramo `rust` del fork, pubblicato il 25/12. **Mai provato**: video veri con l'ffmpeg per Windows; qui le prove usano ffmpeg per Linux.

### Controlli finali di tutte le fasi — 25/12/2026

Giro dell'orchestratore su `21673ad`, un crate alla volta e mai due compilazioni insieme: 19 crate, ognuno con uscita 0 e «TUTTO VERDE». In tutto **3255 test passati, 0 falliti, 21 ignorati**. Per ogni crate: `cargo fmt --all -- --check` senza differenze, `cargo clippy --all-targets -- -D warnings` senza avvisi, `cargo test`, `cargo audit` su 446 dipendenze senza segnalazioni, nessun file oltre 200 righe; per i crate con una parte Windows anche clippy e test compilati con cargo-xwin ed eseguiti sotto Wine. Saltate: due prove di `ip-overlay` che aprono finestre vere. I log sono in `.session-logs/corsia-9/runner-logs/` (fuori da git).

Il 25/12, sul commit `750b670`, l'orchestratore ha rieseguito a mano fase per fase `cargo fmt --all -- --check`, `cargo clippy -p <crate> --all-targets -j 4 -- -D warnings`, `cargo test -p <crate> -j 4` e `cargo audit`, un crate alla volta: uscita 0 per ogni comando di ogni fase, nessuna riga `test result` diversa da `ok`.

| Fase | Crate (passati/falliti/ignorati) | fmt, clippy, audit, righe |
|---|---|---|
| 1 | `ip-dotnet` 34/0/0, `ip-model` 107/0/0, `ip-store` 148/0/1 | verdi |
| 2 | `ip-eval` 23/0/0, `ip-frame` 45/0/0, `ip-paths` 3/0/0, `ip-svg` 36/0/0, `ip-render` 197/0/0 | verdi |
| 3 | `ip-platform` 413/0/7, `ip-overlay` 166/0/2, `ip-app` 582/0/3 | verdi |
| 4 | `ip-sensors` 145/0/2 | verdi |
| 5 | `ip-transport` 227/0/0, `ip-panels` 357/0/0 | verdi |
| 6 | `ip-plugins` 178/0/4 | verdi |
| 7 | `ip-editor` 115/0/0, `ip-ui` 346/0/0 | verdi |
| 8 | `ip-web` 47/0/2, `ip-platform` 413/0/7, `ip-app` 582/0/3 | verdi |
| 9 | `ip-video` 86/0/0 | verdi |

`ip-platform` e `ip-app` contano per le fasi 3 e 8.

**Registro delle funzioni**: 815 voci, 598 fatte, 84 rimandate con il motivo, 133 da provare solo su Windows, nessuna da fare; ogni voce «solo Windows» ha un passo in `COLLAUDO.md`.

## Da ricordare per `ip-dotnet`

Cose che mancano, da aggiungere al crate quando servono:

- **Testo dei sensori** (`ip-eval`): il separatore delle migliaia rilegge il valore con `double.TryParse(testo, NumberStyles.Any, InvariantCulture)` (`Models/SensorDisplayItem.cs:516`), che accetta migliaia, parentesi, segno in coda e valuta. `xml::parse_f64` vale solo per l'XML.
- **Barra del video** (fase 9): il formato `hh\:mm\:ss\.fff` di `TimeSpan` (`Drawing/PanelDraw.cs:804`), con ore modulo 24 e millisecondi troncati; valore atteso da un oracolo.

Come si usa: per `Uppercase` e per l'unità in minuscolo si chiamano `to_upper` e `to_lower` con il nome della lingua di sistema, non `str::to_uppercase`.

Scostamenti noti da .NET:

- Sotto un calendario non gregoriano il formato `U` dà la data gregoriana, ma con nomi ed era del calendario della lingua.
- Il calendario persiano copre 1800-2300; fuori resta la data gregoriana.
- Il calendario Um al-Qura copre dal 30/04/1900 al 16/11/2077; fuori resta la data gregoriana, dove .NET dà errore.
- I calendari che un utente può scegliere in Windows (Hijri, giapponese, ebraico) non sono riprodotti.
- Nomi, modelli e anche il calendario di una lingua cambiano con la versione di ICU: ar-SA conta in Um al-Qura con l'ICU 72.1 di Microsoft e in gregoriano con ICU 78. Le tabelle delle date sono fatte con la prima (`tools/oracle/dates`), quelle di maiuscole e minuscole con l'ICU 78 di questo PC (`tools/oracle/casing`), che converte lettere nuove sconosciute alla 72. Sul sistema dell'utente la lingua va letta campo per campo, calendario compreso.
- La forma `{0x...,{...}}` di un Guid, mai scritta da .NET, è rifiutata.

## Da collegare per `ip-store`

Funzioni pronte nel crate che qualcuno deve chiamare:

| Funzione | Quando | Chi (fase) |
|---|---|---|
| `Store::remove_leftovers` | all'avvio, dopo il blocco di istanza singola e prima di ogni scrittura | `ip-app` (3) |
| `Store::empty_trash` | all'avvio; proposta: 7 giorni | `ip-app` (3) |
| `rebind_hwinfo`, poi `save_items` | sui profili importati, alla prima lettura di HWiNFO; finché non è fatto, un profilo di un altro PC può avere sensori senza valore | `ip-app` (4) |
| `Store::dismiss_damaged_list` | quando l'utente ha visto l'avviso di `PruneSkip::DamagedListKept` | `ip-ui` (7) |

Resta da fare: l'equivalente di `dismiss_damaged_list` per gli elementi di un profilo. Finché c'è la loro copia rovinata, le immagini di quel profilo non vengono mai ripulite.

## Da collegare in `ip-app`

Lacune emerse abbinando l'inventario al codice della fase 1 (24/12/2026). I crate dei dati le rendono possibili, ma finché `ip-app` non le chiama non hanno effetto:

- **Profilo iniziale**: all'avvio va scelto il primo profilo attivo, o il primo dell'elenco (inventario 01-29, CFG-22).
- **Secondo avvio** (`ip-platform::claim`): con `Answer::Shown` si esce; con `Silent` si avvisa l'utente e, come l'originale (`App.xaml.cs:270-306`), si propone di chiudere il processo indicato, dopo aver controllato che quel numero sia davvero di questo programma, poi si richiama `claim`; con `Unreachable` (l'altro gira con più diritti) si avvisa e si esce. `on_show` va chiamata il prima possibile (chi parte dopo aspetta 5 secondi). Nell'interfaccia il menu dei monitor usa `current_entry` e `pick`; `assign` resta per «ripristina posizione».
- **Primo avvio senza dati da copiare**: `first_run` copia la cartella del programma C# se esiste, ma non crea il profilo iniziale «Profile 1» con le sue due scritte; va creato qui (01-33, CFG-25).
- **Salvataggio alla chiusura** delle impostazioni (CFG-05) e **pulizia dei file orfani alla chiusura**, che in Rust non parte da sola dal salvataggio dei profili e sposta nel cestino (01-37, CFG-53).
- **Riaggancio dei sensori HWiNFO** dopo un'importazione: `rebind_hwinfo` va chiamato quando arrivano le letture (01-40, CFG-50).
- **Salvataggio ritardato delle impostazioni**: 500 ms dopo l'ultima modifica, come nell'originale (CFG-03, CFG-56). Assegnato a `ip-app`.
- **Copia condivisa e immutabile degli elementi** per chi disegna: `ip-app` la pubblica al caricamento (fase 3), `ip-editor` ne pubblica una nuova a ogni modifica (fase 7) (01-56, CFG-35).

Emerse dalla corsia della logica indipendente (`ip-editor`, 24/12/2026):

- **Nomi dei gruppi di HWiNFO**: l'albero dei sensori dell'editor (`hwinfo_rows`) lavora su `hwinfo::Layout`, ma `SensorStore` e `HwInfoService` di `ip-sensors` pubblicano solo le letture. Prima di collegare l'editor va esteso `ip-sensors` perché pubblichi anche i nomi dei gruppi.
- **Una `EditSession` per profilo**, tenuta viva dall'applicazione: altrimenti si perdono la storia di annulla e ripeti per profilo e la domanda di ripristino fatta una sola volta per esecuzione.
- **Copia automatica**: `EditSession::tick` scrive sul thread che la chiama, con sincronizzazione su disco; l'interfaccia la deve chiamare fuori dal thread che disegna.
- **Misure per il ridimensionamento**: la misura passata dall'interfaccia parte dalla X e Y dell'elemento e, per i testi, comprende il bagliore come `EvaluateBounds`; `ip-render` deve fornirla così.
- **Tasti del mouse sulle due superfici** (scelta da confermare quando c'è l'interfaccia): sulla tela interna seleziona il sinistro e il centrale non fa nulla; sull'overlay vale il centrale come nell'originale.
- **Duplicazione degli elementi** (revisione di `ip-render`): `ItemBase.id` lega un grafico alla sua animazione e alla sua scala, e `clone` lo conserva; `DisplayItem::duplicate` di `ip-model` dà identità nuove, figli dei gruppi compresi. `Node::copy` di `ip-editor` (ramo `rust-indipendenti`) oggi clona e basta: al momento dell'unione deve diventare `Self::new(self.to_item().duplicate(), ids)`, altrimenti la copia e l'originale di un grafico si disturbano. I due tipi `ItemId` hanno lo stesso nome ma sono diversi: quello di `ip-editor` nomina una riga della sessione, quello di `ip-model` l'elemento per chi disegna. L'incolla passa dall'XML e dà già identità nuove.

Emerse abbinando al codice le zone 04 (sensori) e 08 (plugin) del registro, a corsia 3 chiusa (24/12/2026). Le librerie sono pronte e provate, ma oggi nessun eseguibile le chiama:

- **Fonti dei sensori**: avviare `HwInfoService` e `LibreService` secondo le impostazioni, fermarli e riavviarli quando le impostazioni cambiano, passare allo storico l'intervallo `TargetGraphUpdateRate`.
- **Plugin all'avvio**, in quest'ordine: `recover_installs`, `install_pending_zips`, ricerca delle cartelle, lettura di `plugins.bin`, avvio dei soli plugin attivi con `HostManager`; gli `HostEvent` vanno passati a `SensorBridge::apply` e `PluginImages::apply`, e gli `ImageFailure` e gli errori dei plugin vanno nel log e mostrati all'utente.
- **Plugin alla chiusura**: fermata degli host entro 2 secondi. Prima di installare, aggiornare o disinstallare un plugin: fermare il suo host e aspettare l'uscita del processo; mai due installazioni insieme; dopo una disinstallazione togliere la riga da `DisabledPlugins`.
- **Cartelle**: `HostProgram::beside`, `PluginFolders::beside` e `HelperCommand::beside` con la cartella dell'eseguibile. **Scelta dell'orchestratore, cambiata il 24/12 dopo la revisione di sicurezza**: i plugin aggiunti dall'utente stanno in `%ProgramData%\infopanel-rs\plugins`, cartella creata dal programma con permessi protetti e ricontrollata prima di ogni avvio di un host (riga «Programma elevato: ciò che esegue e ciò che avvia»); su Linux restano nella cartella dati. I plugin dell'originale (`%ProgramData%\InfoPanel\plugins`) non si copiano da soli: l'utente li aggiunge di nuovo dalla pagina.
- **Immagini dei plugin**: manca in `ip-render` l'elemento immagine `plugin-image://` e lo svuotamento della sua cache quando l'host si ferma.
- **Disegno di gauge, immagine da sensore e immagine HTTP**: le regole sono in `ip-eval`, il disegno in `ip-render` va completato.
- **PawnIO**: rilevamento, testi e indirizzo del sito esistono; mancano la proposta all'avvio, il pulsante nelle impostazioni e il riavvio dell'aiutante.
- **Riaggancio dei sensori HWiNFO** dopo un'importazione: la regola esiste due volte (`ip-store` e `ip-sensors`, due tipi `HwInfoKey`); va tenuta una sola e chiamata quando arrivano le letture.
- **Nomi commerciali dei monitor** (04-41): nessun codice, va in `ip-platform`.
- **Campione di diagnosi di HWiNFO**: `save_sample` esiste ma nessun comando lo offre; serve un'opzione dell'eseguibile perché l'amico possa mandarlo (mostrando prima all'utente i testi non ripuliti).

- **Aiutante degli SVG**: `infopanel-svg.exe` va nello zip accanto all'eseguibile; `ip-app` passa il suo percorso al disegno (`Renderer::set_svg_reader`). Senza, gli SVG non si vedono e l'errore finisce nel log.
- **Aiutante degli SVG che cade**: un SVG costruito apposta fa abortire l'aiutante, ed è l'esito voluto. Su Windows il programma deve chiamare all'avvio `SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX)` (in `ip-platform`; i processi figli lo ereditano), così la caduta non apre nessuna finestra di errore. Da provare sul PC Windows con uno dei file di `crates/ip-svg/tests/hostile.rs`: l'immagine non appare, il programma resta aperto, nessuna finestra.
- **Percorsi rifiutati**: quando un'immagine o un video viene rifiutato perché è un percorso di rete o di dispositivo (`ip-paths`), l'interfaccia deve dirlo accanto all'elemento, non solo nel log.

## Da provare sul PC Windows per `ip-render`

Comportamenti del testo che qui sono dedotti o dipendono dalla macchina; vanno confrontati con il programma originale sullo stesso PC.

- **Font variabili in grassetto o leggero** (per esempio `Bahnschrift` o `Segoe UI Variable`): l'elemento si deve vedere, con la stessa larghezza dell'originale. Su Linux fontconfig scrive l'istanza nell'indice del font e le larghezze seguono lo stile (osservato con l'oracolo). DirectWrite non dovrebbe scriverla (dedotto): allora originale e Rust disegnano i segni dello stile con le larghezze di quello predefinito.
- **A capo dopo un carattere di riserva**: confrontare l'altezza della prima riga di «👍\n45», e di «ב\n45» in un font senza l'ebraico. L'originale può assegnare l'a capo a un altro font, che entra nell'altezza della riga; il Rust lo lascia al font dell'elemento, per scelta. Con l'oracolo su Linux (font bitmap `Misc Fixed`) «ב\n» in DejaVu Sans Mono dà righe di 30,13 px contro le nostre 32,68.

## Da provare sul PC Windows per `ip-app`

- **Trascinamento sull'overlay con la finestra principale ridotta a icona (limite noto, accettato)**: mouse e tasti degli overlay passano dal giro dell'interfaccia di `eframe`, che per una finestra ridotta a icona o nascosta concede un giro ogni 100 ms (`eframe` 0.38.1, `src/native/run.rs:27` e 378-384). L'elemento trascinato si muove quindi a circa 10 posizioni al secondo, e selezione e area di presa si aggiornano con lo stesso ritardo; gli spostamenti non si perdono, al giro successivo si applicano tutti. L'originale tratta ogni `MouseMove` subito. Toglierlo chiede di portare la sessione di modifica fuori dal thread dell'interfaccia (o di ripetere l'aggancio al passo nel disegno). Dedotto dal sorgente, non osservato su Windows: provare il trascinamento con la finestra aperta e ridotta a icona, e se gli scatti danno fastidio aprire un compito.
- **Avvio con Windows**: accendere e spegnere subito «Run on startup», e cambiare più volte il ritardo: l'attività pianificata deve restare come l'ultima scelta.
- **Caratteri letti da due thread**: sotto Wine due `FontLibrary` usate insieme nello stesso processo (una che legge l'elenco, una che disegna testo) fanno cadere il processo dentro DirectWrite (osservato nelle prove: 12 volte su 12 in parallelo, mai in fila; per questo le prove di `crates/ip-app/tests/damaged.rs` girano una alla volta). Il programma vero lo fa quando una pagina chiede l'elenco dei caratteri mentre il disegno lavora: su Windows DirectWrite dovrebbe reggerlo (dedotto), da provare aprendo l'elenco dei caratteri con un overlay di testo acceso.
- **LibreHardwareMonitor**: cambiare più volte l'intervallo dei dischi: in Gestione attività c'è sempre un solo aiutante, e i valori tornano.
- **Sospensione con una finestra di scelta aperta**: con un pannello USB acceso, aprire una finestra per scegliere un file (per esempio «Import» nella pagina dei profili), sospendere il PC: il pannello si spegne. Al risveglio, chiusa la finestra, il pannello riparte.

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
