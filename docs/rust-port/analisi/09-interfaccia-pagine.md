# 09 — Interfaccia: avvio, finestra principale, pagine, area di notifica, account e aggiornamenti

Convenzioni:

- percorsi senza prefisso = relativi a `InfoPanel/` (applicazione Windows);
- `[LX]` = `.reference/InfoPanel-linux/src/InfoPanel.App/`;
- un numero tra parentesi dopo un nome di file già citato = riga di quel file; nelle parti sulle pagine `.cs` = code-behind della pagina;
- nomi brevi: `ConfigModel.cs`, `SharedModel.cs`, `Settings.cs`, `HotkeyBinding.cs` stanno in `Models/`; `FileUtil.cs`, `PawnIoHelper.cs`, `ScreenHelper.cs` in `Utils/`; `PluginMonitor.cs` in `Monitors/`; `AuthService.cs`, `UpdateChecker.cs`, `ForegroundAppMonitor.cs`, `GlobalHotkeyService.cs` in `Services/`; `MainWindow.*` in `Views/Windows/`; le pagine in `Views/Pages/`; i ViewModel in `ViewModels/`; i componenti in `Views/Components/`;
- priorità per la prima versione Rust: **I** = indispensabile, **U** = utile, **T** = trascurabile;
- analisi fatta solo leggendo il codice: niente è stato compilato né eseguito.

Rimandi: persistenza XML in `02-configurazione-persistenza.md`; sensori e PawnIO in `04-sensori.md`; pannelli BeadaPanel e Turing in `05-pannelli-beada-turing.md`. Qui c'è solo ciò che l'utente vede e tocca, più l'avvio e la chiusura.

## 1. Perimetro

### 1.1 Windows, letti per intero

| Gruppo | File (righe) |
|---|---|
| Avvio | `Program.cs` (97), `App.xaml` (84), `App.xaml.cs` (649), `Services/ApplicationHostService.cs` (59), `WpfSingleInstance.cs` (80, codice morto), `Startup.cs` (31, tutto commentato), `Resources/app.manifest` |
| Finestre | `Views/Windows/MainWindow.xaml` (266) e `.cs` (338), `LoadingWindow.xaml` (45) e `.cs` (21), `TuringDeviceWindow.xaml` (307) e `.cs` (20), `D2DWindow.cs` (108, tutto commentato), `Views/DisplayWindow.xaml` (51), `Views/SkiaDisplayWindow.xaml` (16) e `.cs` (108, orfana) |
| Pagine (XAML / code-behind) | `HomePage` (316/30), `ProfilesPage` (600/261), `UsbPanelsPage` (2506/962), `PluginsPage` (126/105), `SettingsPage` (874/160), `UpdatesPage` (168/352), `AccountPage` (225/118), `LogsPage` (60/32), `AboutPage` (218/35) |
| ViewModel | About (416), Account (215), Design (62), Home (67), Logs (88), PluginBrowserItem (67), PluginBrowser (193), PluginDetail (300), Plugins (723), Profiles (117), Settings (91), TuringDeviceWindow (534), Updates (69), UsbPanels (69) |
| Componenti dentro le pagine | `PluginProperties` (.cs 157), `PluginBrowserControl` (.cs 80), `PluginDetailControl` (.cs 75), `PluginInstalledControl.xaml`, `ProcessPickerControl` (.cs 96), `ProfilePageItemView` (84/138), `StarRatingDisplay.xaml.cs` (75), `Views/Controls/MyImage.cs` (153) |
| Convertitori | i 24 file di `Views/Converters/` (22-48 righe l'uno) |
| Servizi | `Services/AuthService.cs` (160), `InfoPanelApiService.cs` (50), `UpdateChecker.cs` (164), `GlobalHotkeyService.cs` (336), `ForegroundAppMonitor.cs` (180) |
| API | `ApiClient/openapi.json` (18.914 byte), `ApiClient/nswag.json` (36) |
| Utilità e modelli | `Utils/PawnIoHelper.cs` (184), `Utils/FileUtil.cs` (178), `Utils/ScreenHelper.cs` (150), `Utils/DisplayNameHelper.cs`, `Utils/VersionHelper.cs`, `Models/HotkeyBinding.cs` (115), `Models/VersionModel.cs`, `Logging/InMemoryLogSink.cs` |
| Fuori da `InfoPanel/` | `InnoSetup/setup.iss` (118), `.github/workflows/dotnet-desktop.yml`, `README.md`, `PLUGIN-REGISTRY.md` |

### 1.2 Windows, letti solo in parte

- `Views/Pages/DesignPage.xaml` (525) e `.cs` (54): solo la struttura, è la zona dell'editor.
- `Views/DisplayWindow.xaml.cs` (1168): solo i gestori di menu.
- `ConfigModel.cs`: righe 1-760. `Models/Settings.cs`: i campi. `Monitors/PluginMonitor.cs`: righe 40-350. `InfoPanel.csproj`: parti.
- `ApiClient/InfoPanelApiClient.cs` (3427): **non letto**, è generato da `openapi.json`.

### 1.3 Linux (`[LX]`)

`Program.cs` (77), `App.axaml` (31) e `.cs` (272), `AppHost.cs` (402), `DisplayWindowManager.cs` (106), `HeadlessRunner.cs` (118); `Services/`: ForegroundAppMonitor (183), HotkeyManager (250), PanelDiscoveryReconciler (98), SleepMonitor (211), UpdateChecker (138); `Utils/`: ScreenHelper (205), SessionManager (42), UiHelpers (68), UiLogSink (54); `ViewModels/`: Plugins (486), ProfileCard (185), SensorTree (190); `Views/MainWindow` (85/207); pagine About (186/176), Dashboard (273/232), Devices (24/1100), Plugins (155/18), Sensors (32/115), Settings (90/133). In più `src/InfoPanel.Platform.Linux/XdgAutostartService.cs` (71). Di `Views/DisplayWindow.axaml.cs` (450) solo le firme.

## 2. Cosa fa

### 2.1 Per chi usa il programma

1. **Si avvia** chiedendo i privilegi di amministratore. Se un'altra copia è aperta, chiede se chiuderla a forza e continuare.
2. **Mostra una finestra** con menu a sinistra (Home, Profiles, Design e, in basso, Updates, Plugins, USB Panels, Account, Settings, Logs, About) e **un'icona accanto all'orologio**.
3. **Alla prima esecuzione** crea «Profile 1» con due scritte di benvenuto e lo mostra sul desktop.
4. **Profiles**: crea, importa, esporta, elimina, accende e spegne i profili; ne imposta dimensioni, schermo, posizione, sfondo, carattere e programma che li fa comparire.
5. **USB Panels**: per ciascuna delle 8 famiglie si accende l'interruttore, si preme «Discover Devices», si sceglie il profilo per ogni dispositivo e lo si abilita. In fondo ci sono i tasti globali per cambiare profilo.
6. **Plugins**: elenco dei plugin inclusi e aggiunti con consumo, interruttore e impostazioni; installazione da ZIP; catalogo online solo dopo l'accesso.
7. **Settings**: aspetto, avvio con Windows, riduzione nell'area di notifica, griglia dell'editor, comparsa per programma, sensori, prestazioni, server web.
8. **Updates**: confronta la versione con quella pubblicata, mostra le novità, scarica e lancia l'installatore. All'avvio, se c'è una versione nuova, manda una notifica di Windows.
9. **Account**: accesso con Discord. Serve **solo** al catalogo dei plugin.
10. **Logs** e **About**: registro della sessione corrente; versione, collegamenti, persone, licenze.

L'interfaccia è solo in inglese: testi scritti direttamente negli XAML, `SatelliteResourceLanguages=en` (`InfoPanel.csproj:11`).

### 2.2 Per chi scrive il codice

- Host .NET generico con iniezione delle dipendenze; pagine e ViewModel presi dal contenitore (`App.xaml.cs:86-162`). In parallelo esistono singleton globali (`ConfigModel.Instance`, `SharedModel.Instance`, `PluginMonitor.Instance`, `UpdateChecker.Instance`…): le pagine leggono e scrivono direttamente lì.
- Quasi ogni controllo di Settings è legato in due versi a `ConfigModel.Instance.Settings`; gli effetti (riavvio di un servizio, scrittura su disco) partono dal gestore di `PropertyChanged` (`ConfigModel.cs:411-552`). **La logica applicativa sta quindi nel modello, non nelle pagine**: in Rust va riprodotta come tabella «campo cambiato → effetto» (§3.6.8).
- La pagina USB è lunga perché ripete 8 volte lo stesso blocco: in Rust basta un componente solo, guidato da una descrizione della famiglia.

## 3. Dettaglio tecnico

### 3.1 Punto d'ingresso

`Program.cs:14-32`, `[STAThread] Main`:

1. `args[0] == "--plugin-host"` → modalità host plugin interna (34-95): argomenti `--pipe <nome> --plugin <percorso>`, uscita 1 se mancano, registro proprio `plugin-host-<nome>.log` (3 file), connessione alla pipe entro 30 s. Il Rust usa l'eseguibile separato `InfoPanel.Plugins.Host.exe`, quindi questo ramo non serve.
2. Altrimenti `GLFWProvider.CheckForMainThread = false` e `new App().Run()`.

Manifesto: `requireAdministrator` (`Resources/app.manifest:10`), `dpiAware=true` e `PerMonitorV2` (16-17). Base: `net8.0-windows10.0.19041.0` (`InfoPanel.csproj:5`), icona `favicon.ico` (9). Versione visualizzata: `InformationalVersion` senza la parte `+hash` (`Utils/VersionHelper.cs`).

### 3.2 Registro e gestione degli errori

- File `%LOCALAPPDATA%\InfoPanel\logs\infopanel-.log`, uno al giorno, 7 conservati, 104857600 byte massimi con rotazione alla dimensione (`App.xaml.cs:102-109`). Livello Information in release.
- Formato di riga (102-109): `{Timestamp:yyyy-MM-dd HH:mm:ss.fff zzz} [{Level:u3}] [{ThreadId}] [{ThreadName}] - [{SourceContext}] {Message:lj}{NewLine}{Exception}`. La pagina Logs dipende dai primi 29 caratteri (§3.6.9).
- `InMemoryLogSink` tiene 2000 righe, ma non ha lettori.
- Errori non gestiti (178-248): thread UI → registrati e **ignorati**, il programma continua (211); dominio → registrati, attesa di 5 s per l'invio a Sentry (224); task non osservati → segnati come visti (247).
- **Sentry** attivo, indirizzo in `App.xaml.cs:190`, con `SendDefaultPii = true` (195). Appartiene all'autore originale: **il fork non deve usarlo**.

### 3.3 Sequenza di avvio

`App.OnStartup`, `App.xaml.cs:258-398`, sul thread UI:

| # | Passo | Righe |
|---|---|---|
| 1 | Altri processi con lo stesso nome, esclusi gli host plugin (riconosciuti via WMI `Win32_Process` con `--plugin-host` nella riga di comando) | 263-268, 576-598 |
| 1b | Se ce ne sono: finestra «InfoPanel Already Running» Yes/No con i PID. Yes → `Kill()` e attesa di 5000 ms ciascuno; No → uscita 0 | 270-306 |
| 2 | `ShutdownMode = OnMainWindowClose`; cartella di lavoro = cartella dell'eseguibile | 308-315 |
| 3 | Cancella `%LOCALAPPDATA%\InfoPanel\updates\InfoPanelSetup.exe` se c'è | 319-328 |
| 4 | Avvio host → `ApplicationHostService` crea e **mostra la MainWindow**; il costruttore di `ConfigModel` legge già le impostazioni | 330; `ApplicationHostService.cs:47-58`; `ConfigModel.cs:246-271` |
| 5 | Motore video Flyleaf, in un task atteso | 333-343 |
| 6 | `ConfigModel.Initialize()`: profili, temporizzatore di autosalvataggio, monitor del programma in primo piano | 346; `ConfigModel.cs:273-282` |
| 7 | Zero profili → «Profile 1» attivo con due testi Arial corsivi: «Go to Design tab to start your journey.» (50,100) e «Drag this panel to reposition.» (50,150); salvataggio di profili ed elementi | 349-376 |
| 8 | HWiNFO: `SetDelay(500)` e `Launch()` | 378-379 |
| 9 | Se `LibreHardwareMonitor`: controllo PawnIO (può aprire finestre di dialogo che bloccano), poi avvio | 382-386, 511-574 |
| 10 | Avvio plugin | 388 |
| 11 | Iscrizione a sospensione/ripresa | 389 |
| 12 | `StartPanels`: Beada, Turing, LianLi, Thermalright, Thermaltake, Jl, Jonsbo, Vmax, WebServer; ciascuno solo se il suo interruttore è acceso | 392, 442-489 |
| 13 | Tasti globali | 393 |
| 14 | Ripristino della sessione account, in sottofondo | 395 |
| 15 | Controllo aggiornamenti con notifica, in sottofondo | 397 |

Da sapere:

- La finestra compare **prima** che i profili siano caricati: ogni pagina deve reggere lo stato «ancora vuoto».
- La cartella di lavoro conta perché i plugin inclusi sono cercati nel percorso relativo `plugins` (`FileUtil.cs:15-18`) e confrontati con un elenco chiuso di percorsi relativi (`PluginMonitor.cs:302-306`). In Rust usare percorsi assoluti dalla cartella dell'eseguibile.
- Il controllo dell'istanza guarda il nome del processo: due eseguibili con nomi diversi non si vedono. L'originale e il Rust potrebbero quindi scrivere insieme gli stessi file (§6.4).

### 3.4 Chiusura, sospensione, fine sessione

- **Uscita normale**, `MainWindow_Closing` (`MainWindow.xaml.cs:311-336`):
  1. se non arriva da «Exit» e `CloseToMinimize` è acceso → annulla e riduce a icona;
  2. altrimenti annulla la chiusura, mostra `LoadingWindow` con «Cleaning up..» se non ridotta;
  3. `FileUtil.CleanupAssets()`;
  4. `App.CleanShutDown()` (`App.xaml.cs:600-613`): tasti globali, chiusura overlay, pannelli, LibreMonitor, PluginMonitor, `Shutdown`.
  5. `OnExit` (250-256): `ConfigModel.Cleanup()` e flush del registro.
- **Fine sessione di Windows** (400-413) e **sospensione** (426-437): `StopAsync(true)` su tutti i pannelli.
  In entrambi i casi l'arresto parte in un task **non atteso**: Windows può sospendere o chiudere prima che i pannelli siano fermi. In Rust attendere, con un limite di tempo.
- **Ripresa** (419-424): attesa di 1000 ms e poi `StartPanels`.

**Trappola grave: la pulizia può cancellare immagini buone.** `CleanupAssets` (`FileUtil.cs:88-148`) elimina da `assets/{guid}` ogni file non citato dagli elementi letti dal disco, e ogni cartella senza profilo. Ma la lettura degli elementi, in caso di errore, restituisce una lista vuota (`SharedModel.cs:1060-1079`), e lo stesso succede se il file manca: **un XML illeggibile o assente fa cancellare tutte le immagini di quel profilo alla chiusura**. Se invece non si legge `profiles.xml`, la pulizia non parte (`FileUtil.cs:93`, `ConfigModel.cs:998-1013`). In Rust la lettura deve distinguere errore, file assente e vuoto, e nei primi due casi la pulizia deve saltare il profilo.

### 3.5 Finestra principale e area di notifica

**Dimensioni e aspetto** (`MainWindow.xaml`): larghezza/altezza legate a `UiWidth`/`UiHeight` in un solo verso (14-15); minimo 900×800 (16-17), abbassato a 900×600 dopo il primo disegno (`.cs:206-207`); sfondo Mica (26); centrata (28); scala dell'interfaccia con trasformazione `UiScale` (31-33); menu a sinistra di 150 px con stato aperto/chiuso salvato in `IsPaneOpen` (50-60); percorso in alto (62); spazio per messaggi (156) e dialoghi (161). Titolo `InfoPanel - v{versione}` (`.cs:80`).

- All'apertura l'altezza è forzata all'80% dello schermo principale, se supera il minimo (`.cs:86-91`): l'altezza salvata non viene quindi davvero ripristinata.
- `SizeChanged` salva le misure solo in stato normale e sopra il minimo (150-160).
- Tema: `AppTheme` 1 = Dark, ogni altro valore = Light (58-64). Subito dopo `SystemThemeWatcher.Watch` (175) segue il tema di Windows (vedi §8).

**Menu** (`MainWindow.xaml:70-152`): Home, Profiles, Design; in basso Updates, Plugins, USB Panels, Account, Settings, Logs, About. All'avvio si apre Home (`.cs:209`).

**Icona nell'area di notifica** (`MainWindow.xaml:166-262`, `.cs:218-278`): clic sinistro → ripristina la finestra. Clic destro → Open | Profiles, Design | Updates, Plugins, USB Panels, Settings, Logs, About | Exit. Manca Account. «Exit» imposta `_isExiting` e chiude davvero anche con `CloseToMinimize` acceso.

- `RestoreWindow` (280-286) esce subito se la finestra è già visibile: **non la porta in primo piano** se è coperta. In Rust portarla sempre davanti.
- Riavvio di Esplora risorse: registra il messaggio `TaskbarCreated`, lo ammette con `ChangeWindowMessageFilterEx(MSGFLT_ALLOW)` perché il processo è elevato, e quando arriva registra di nuovo l'icona (162-202).

**Riduzione a icona** (94-108): azzera l'elemento selezionato; se `MinimizeToTray` nasconde la finestra; restituisce memoria con `SetProcessWorkingSetSize(-1,-1)`. Con `StartMinimized` parte ridotta (177-180) e, se anche `MinimizeToTray`, nascosta (211-214).

**Tasti della finestra** (110-148), ignorati se il fuoco è in una casella di testo: Ctrl+Z annulla, Ctrl+Shift+Z e Ctrl+Y ripetono, Canc elimina gli elementi selezionati. Valgono da **qualsiasi pagina**: Canc in Settings elimina l'elemento rimasto selezionato nell'editor. In Rust limitarli all'editor.

### 3.6 Pagine

#### 3.6.1 Home

Immagine con «Welcome to InfoPanel.» e «Level up your desktop.» (`HomePage.xaml:18-46`). Schede: Profiles (58), Design (74), Updates (91), Plugins (108), Settings (125), About (142), User Guide (159, apre `https://github.com/emaspa/infopanel-guide`, `HomeViewModel.cs:59`). Collegamenti: recensione nel Microsoft Store (211), donazione (242), Discord (274), Reddit (306). Sono dell'autore originale: il fork deve decidere quali tenere.

#### 3.6.2 Profiles

**Pulsanti**

- «Import Profile»: filtro `*.infopanel;*.sensorpanel;*.rslcd` (`ProfilesPage.xaml.cs:67-88`). Mostra «Profile Imported» **anche se l'importazione fallisce**.
- «New Profile»: nome `Profile N+1` (54-65).

**Schede dei profili** (`ProfilePageItemView`): larghe 260 px, anteprima di 150 px, nome, «App: {programmi}», interruttore Active (salva subito l'elenco). Sulla scheda selezionata: Export (chiede una cartella) ed elimina, con dialogo «Confirm Deletion»; l'ultimo profilo non si può eliminare.

**Riquadro del profilo selezionato** (`ProfilesPage.xaml`). Senza selezione compare una guida (148-195) che parla ancora di «Direct 2D», motore non più usato: testo da riscrivere.

| Scheda | Controllo | Campo | Regole | Righe |
|---|---|---|---|---|
| General | Name | `Name` | massimo 25 caratteri | 230 |
| | Display | `TargetWindow` | etichetta `NOME  WxH @ X,Y  (primary)  [DISPLAYn]` (`ProfilesViewModel.cs:32-41`); la scelta azzera `WindowX/Y` (`.cs:160-181`); abbinamento per nome e poi per geometria (95-104) | 248-263 |
| | Strict window matching | `StrictWindowMatching` | | 271 |
| | Topmost / Drag / Resize | `Topmost`, `Drag`, `Resize` | | 274, 280, 286 |
| | Trigger app(s) | `TriggerProcessNames` | testo separato da virgole; «Select from list...» apre l'elenco filtrabile dei processi e aggiunge con `", "` (`.cs:224-259`) | 295-318 |
| | Width / Height | `Width`, `Height` | 0-10000 | 336-365 |
| | Fill screen | dimensioni dello schermo | pulsante | 368 |
| | X / Y | `WindowX`, `WindowY` | | 388-412 |
| | Reset position | schermo principale, 0,0 | `.cs:183-192` | 415 |
| Appearance | sfondo, colore testo | `BackgroundColor`, `Color` | | 447, 460 |
| | carattere, dimensione | `Font`, `FontSize` | | 477, 501 |
| | Font scale | `FontScale` | 0,1-10, passo 0,01 | 515-528 |
| Rendering | Use OpenGL (GPU) rendering | `OpenGL` | | 555 |
| | Show Panel Overlay | `ShowFps` | | 567 |
| (tutte) | Save | | messaggio «Profile Saved» | 582 |
| | Revert | | `ReloadProfile` | 586 |

Schermi: `EnumDisplayMonitors` e `GetMonitorInfo` (`ScreenHelper.cs:108-135`); nomi commerciali con `QueryDisplayConfig` (`DisplayNameHelper.cs`, dettaglio nel doc 04 §3.10).

**Comparsa per programma** (`ForegroundAppMonitor.cs`): controllo ogni 800 ms (20). I nomi in `TriggerProcessNames` si dividono sulla virgola; il confronto ignora maiuscole e l'estensione `.exe` finale (60-96). Un profilo si vede secondo questa tabella (98-125, 151-178); deve comunque essere `Active`:

| Situazione | Profili visibili |
|---|---|
| funzione spenta | tutti quelli Active, anche se hanno un programma indicato |
| funzione accesa, nessun profilo abbinato | solo quelli senza programma |
| abbinato, «Hide other profiles» acceso | solo gli abbinati |
| abbinato, «Hide other profiles» spento | abbinati + quelli senza programma |

Il monitor gira solo a funzione accesa (`ConfigModel.cs:280-281,483-494`). Quando la si spegne, il monitor si ferma e `ReconcileVisibilityToActiveOnly` riapre tutti i profili Active (`ForegroundAppMonitor.cs:151-178`). Il ramo a funzione spenta dentro il ciclo (34-39) applica una regola diversa, ma vale al più per un giro: **non prenderlo come riferimento**. Anche `ConfigModel.cs:302-368` apre e chiude finestre quando si aggiunge un profilo o cambia `Active` o `OpenGL`: in Rust un solo punto deve decidere che cosa è visibile.

#### 3.6.3 Design

Zona dell'editor, non trattata qui. Struttura: sensori a schede (HWiNFO, Libre, Plugins), elenco Items richiudibile, proprietà dell'elemento. Quando si lascia la pagina la selezione si azzera (`DesignPage.xaml.cs:26-29`).

#### 3.6.4 USB Panels

**Blocco comune a tutte le famiglie** (`UsbPanelsPage.xaml`):

- interruttore della famiglia (`*MultiDeviceMode`, spento all'inizio);
- «Discover Devices», visibile solo a interruttore acceso;
- per ogni dispositivo: nome, `DeviceId - DeviceLocation`, dimensioni, stato «Panel is running: N FPS @ Nms» oppure «Display is not running…» con `ErrorMessage`;
- profilo (`ProfileGuid`), rotazione (`LCD_ROTATION` 0-3: «No rotation», «Rotate 90°», «180°», «270°», `UsbPanelsViewModel.cs:15-25`), interruttore Enabled, elimina **senza conferma**;
- riquadro «Advanced» con i valori della tabella; si chiude con la rotella del mouse (`.cs:571-587`).

| Famiglia | XAML | Advanced | Scoperta (`.cs`) |
|---|---|---|---|
| BeadaPanel | 21-262 | Brightness 0-100, versione firmware, collegamento a BeadaTools (67) | 58-127: VID 0x4E58, PID 0x1001; salta chi non risponde a StatusLink |
| Turing («Turzx Displays») | 266-564 | Brightness; solo per i modelli USB: `TargetFrameRate` 1-60, `JpegQuality` 50-100 passo 5 | 161-190 |
| Lian Li | 569-859 | come Turing USB | 212-236 |
| Thermalright | 861-1202 | FPS 1-30 (1055); JPEG se `IsJpegQualityConfigurable` (1079); Flicker Fix (1106-1118); Mask (1122-1139) | 499-559 |
| Thermaltake / ASRock | 1204-1500 | FPS 1-30 | 642 e seguenti |
| Jungle Leopard / Hongtai | 1502-1793 | FPS 1-60 | 723 e seguenti; FPS iniziale del modello o 30 |
| Jonsbo | 1795-2086 | FPS 1-60 | 807 e seguenti; FPS del modello o 25 |
| VMAX | 2088-2355 | Brightness, `ScreenSwitch` (2252), FPS 1-30, JPEG | 892 e seguenti |

- Maschera Thermalright: None, Rounded Left, Rounded All (`ThermalrightPanel/ThermalrightPanelModelInfo.cs:3-11`).
- Un dispositivo nuovo prende il primo profilo dell'elenco.
- Thermalright senza il driver giusto: avviso «Wrong USB Driver» che consiglia Zadig, per 10 s (546-556). Quella scansione gira **sul thread UI** e può bloccare la finestra: in Rust sempre in sottofondo.

**Tasti globali** (`UsbPanelsPage.xaml:2357-2504`, `.cs:291-495`): elenco «Switch {pannello} to profile {profilo}» con modifica e rimozione; modulo con cattura della combinazione, pannello, profilo, Add/Save/Cancel. Regole: almeno un modificatore, niente doppioni, errore se la registrazione fallisce (combinazione già usata). Chiave interna `Tipo|DeviceId|DeviceLocation`.

Servizio (`GlobalHotkeyService.cs`): finestra di soli messaggi e `RegisterHotKey` con `MOD_NOREPEAT`; `WM_HOTKEY` 0x0312 (22-59). A ogni modifica dell'elenco o di un campo `StopwatchHotkey*` cancella tutto e registra da capo, ripartendo dall'identificatore 1 (68-80, 118-132, 208-226). Alla pressione cambia `ProfileGuid` del dispositivo con lo stesso `DeviceId` (248-324): **ignora `DeviceLocation`**, quindi con due dispositivi con lo stesso identificativo cambia il primo.

Limiti da non copiare: la tendina propone solo Beada, Turing, LianLi e Thermalright (`.cs:295-322`); il servizio gestisce anche `Vmax` ma non Thermaltake, Jl e Jonsbo (260-321). Testo della combinazione: ordine Ctrl, Alt, Shift, Win, tasto; vuoto = «(not set)» (`HotkeyBinding.cs:43-56`).

**Finestra di configurazione Turing** (`TuringDeviceWindow`, gestione dei video sul dispositivo): **non raggiungibile**. Il pulsante «Manage Storage» è commentato con la nota «disabled — no longer supported» (`UsbPanelsPage.xaml:408-417`). Da non portare. Altre finestre di configurazione dei pannelli non esistono: è tutto nel riquadro Advanced.

#### 3.6.5 Plugins

**Intestazione**: avviso che i plugin girano con i privilegi del programma (`PluginsPage.xaml:32-48`), «Import Plugin» (54-58), «Open Plugins Folder» (59-64) → `%ProgramData%\InfoPanel\plugins` (`FileUtil.cs:20-23`). Sezioni «Bundled Plugins» (73) e «User Plugins» (88), quest'ultima con Installed e Discover. Elenco e metriche si aggiornano ogni secondo **solo a pagina aperta** (`PluginsViewModel.cs:40-60`).

**Scheda di un plugin** (`PluginProperties.xaml`):

- nome, autore, versione, descrizione, sito, CPU %, memoria in MB o GB con un decimale (`PluginsViewModel.cs:583-590`);
- interruttore (592-616), con salvataggio dell'elenco dei plugin spenti;
- cestino, solo se esterno e spento (553), con dialogo «Uninstall Plugin» (619-650);
- «Plugin not loaded.» se spento (285);
- per ogni modulo: nome, descrizione, pulsanti delle azioni (317-329), «Open Config File» (340) e «Reload» (347) se esiste un file di configurazione;
- proprietà di configurazione (16-119): String (applicata quando si esce dalla casella), Integer, Double, Boolean, Choice (`InfoPanel.Plugins/PluginConfigProperty.cs:3-10`), con minimo, massimo e passo (predefinito 1 per Integer, 0,1 per Double).

**Regole dei valori** (`PluginsViewModel.cs`):

- tipo sconosciuto → trattato come String (374);
- Integer: arrotondato, poi limitato fra `ceil(min)` e `floor(max)` (325-335, 392-401). `Math.Round` arrotonda i mezzi al pari: in Rust `round_ties_even`, non `round`;
- Double: limitato fra minimo e massimo, testo sempre col punto decimale (408-451);
- valore non leggibile: solo un avviso nel registro, niente invio (404, 438);
- invio con `ApplyConfigAsync(Key, valore)`; la risposta riporta tutte le proprietà e aggiorna le altre senza rispedirle (458-478).

**Plugin Cronometro** (pacchetto `InfoPanel.StopWatch`, identificativo `infopanel-stopwatch`, `Models/StopwatchHotkeySupport.cs:6,9`): tre campi in più per i tasti globali Start, Stop, Reset (`PluginProperties.xaml:367-450`), con «Clear». Il tasto invia l'azione al plugin (`GlobalHotkeyService.cs:238-243`).

**Installazione da ZIP** (`PluginsViewModel.cs:124-161`, `PluginMonitor.cs:106-217`):

1. filtro `InfoPanel.*.zip`;
2. la **prima voce** dell'archivio deve contenere `InfoPanel.<lettere o cifre>/`; altrimenti vale il nome del file, se è `InfoPanel.<lettere o cifre>`, e si estrae in una cartella con quel nome (112-130);
3. ZIP non valido → **nessun messaggio** all'utente;
4. si ferma il plugin già in esecuzione, si estrae sovrascrivendo, si cancella lo ZIP, si avvia e si salva lo stato (164-217).

Gli ZIP `InfoPanel.*.zip` lasciati a mano nella cartella vengono installati all'avvio (82-99, 309). Il nome della cartella dà il nome della DLL (334). Il file `.hub` nella cartella conserva l'identificativo del catalogo (337-349). `PLUGIN-REGISTRY.md` ammette nomi come `InfoPanel.MyPlugin-v1.0.0.zip`: funzionano solo se l'archivio contiene la cartella.

**Catalogo online** («Discover», `PluginBrowserViewModel.cs`): senza accesso mostra «Sign in to browse and install plugins.» e «Go to Account». Con l'accesso: ricerca con ritardo di 300 ms (68), categoria, ordinamento, pagine da 20 (140), «Load More», «Retry». Un plugin risulta installato se l'identificativo o il nome del repository coincide ignorando le maiuscole; «aggiornamento» se la versione pubblicata è maggiore (`PluginBrowserItemViewModel.cs:50-64`).

Dettaglio in un dialogo (`PluginDetailViewModel.cs`): Install, Update, Uninstall, GitHub, voto a stelle, download, descrizione, «What's New», «Previous Releases». Scaricamento (156-206): richiesta autenticata → indirizzo → file in memoria → `{Slug}.zip` → installazione → scrittura di `.hub`. **Nessun controllo di integrità.**

#### 3.6.6 Account e API infopanel.net

Base `https://api.infopanel.net` (`InfoPanelApiService.cs:14`), autenticazione Bearer (36-49). Lo User-Agent è `InfoPanel/{versione} ({nome del PC})` (32): **manda il nome del computer**, da togliere.

**Accesso con Discord** (`AuthService.cs:87-159`):

1. ascolto locale sulla prima porta libera fra 49636, 49637, 49638, percorso `/auth/discord/callback/` (20-25);
2. `GET /v1/auth/discord?redirect_uri=` con l'indirizzo **senza barra finale** (120-121), poi apertura del browser;
3. attesa di una sola richiesta, massimo 5 minuti (126-129);
4. risposta HTML «Sign-in successful!», inviata anche se mancano `code` o `state` (136-147);
5. `GET /v1/auth/discord/callback?code&state` → token e utente (149-152).

Token in `%LOCALAPPDATA%\InfoPanel\auth.bin`, UTF-8 cifrato con DPAPI per l'utente corrente, senza entropia aggiuntiva (16-36). Il Rust può rileggerlo con `CryptUnprotectData`.

**Pagina** (`AccountPage.xaml`): «Signing in...», «Sign in with Discord» (51-72); poi immagine, nome, «Sign Out» con scelta This PC / Everywhere / Cancel (`.cs:51-80`); «Active Sessions» con IP, programma, ultimo uso, Revoke e Refresh (147-215).

Difetto: all'avvio **qualsiasi** errore di `GET /v1/auth/me`, anche la rete assente, cancella il token (`AccountViewModel.cs:177-187`). In Rust cancellarlo solo con risposta 401.

**Chiamate** (`ApiClient/openapi.json`):

| Chiamata | Accesso | Usata dal programma |
|---|---|---|
| `GET /v1/versions` | no | sì, aggiornamenti |
| `GET /v1/versions/latest`, `GET /v1/health` | no | no |
| `GET /v1/auth/discord`, `/callback` | no | sì |
| `GET /v1/auth/me`; `POST /v1/auth/logout?all=`; `GET /v1/auth/sessions`; `DELETE /v1/auth/sessions/{id}` | sì | sì |
| `GET /v1/plugins` (`page`, `pageSize` 1-100, `search`, `category`, `sort`) | **no** | sì |
| `GET /v1/plugins/{slug}` | facoltativo | sì |
| `GET /v1/plugins/{slug}/versions` | no | no |
| `POST /v1/plugins/{slug}/download`, `POST …/rate` (1-5) | sì | sì |
| `/v1/themes…` | misto | **mai**: funzione prevista e non realizzata |

Categorie: `media`, `monitoring`, `utilities`, `other`. Ordinamenti: `downloads`, `rating`, `name`, `newest`. Errori: `{success:false, error, code}`.

**Cosa si perde senza account e senza API**: ricerca, installazione con un clic, avviso di aggiornamento e voto dei plugin del catalogo. **Non si perde altro**: profili, sensori, pannelli, plugin inclusi e installazione da ZIP non usano l'API.

**Alternativa senza account**: il catalogo nasce dal file pubblico `plugins.json` nella radice del repository, che l'API arricchisce con i dati delle release di GitHub (`PLUGIN-REGISTRY.md:3`). Il Rust può leggere quel file, elencare `repo`, `name`, `description`, `category` e aprire la pagina delle release, o scaricare lo ZIP `InfoPanel.*.zip`. Si perdono solo voti e conteggi.

#### 3.6.7 Updates

**Controllo** (`UpdateChecker.cs:46-100`): `GET /v1/versions`; la prima voce è l'ultima versione (66). Confronto (136-155): si toglie la `v`, si separa la parte dopo `-`, si confronta la base; a parità una stabile supera una di prova; fra due di prova con la stessa base non c'è mai aggiornamento.

**Notifica di Windows** (102-122): «InfoPanel Update Available», «Version {v} is ready to download.», pulsante «View Update» → apre la finestra sulla pagina Updates (30-44).

**Pagina** (`UpdatesPage.xaml`): versione in uso (34), esito (40, 44), Update (53-60), Check for updates (61-67), avanzamento (72-87), novità in schede espandibili. Mini-formattazione delle note (`.cs:110-243`): riassunto fra `## Summary` e `---`, titoli `## ` in grassetto, elenchi `- ` e `* `, grassetto `**`.

**Installazione** (245-324): scarica tutto in memoria, scrive `%LOCALAPPDATA%\InfoPanel\updates\InfoPanelSetup.exe`, lo avvia ed esce con `Environment.Exit(0)`: **nessun controllo di firma o impronta e nessuna chiusura ordinata dei pannelli**.

Difetti da non copiare:

- controllo d'avvio già fallito → il pulsante resta spento (`.cs:44-59` con `UpdateChecker.cs:94-99`);
- in caso di errore la pagina dice comunque che non ci sono aggiornamenti;
- scaricamento fallito → resta «in corso» (259);
- senza `Content-Length` la percentuale non è valida (300, 349).

**Rischio principale**: l'API elenca le versioni dell'**originale**. Usandola, il programma Rust proporrebbe di installarsi sopra la versione .NET. Serve una fonte propria: le release GitHub del fork, come fa il port Linux.

#### 3.6.8 Settings

Valori predefiniti in `Models/Settings.cs` (riga nella colonna «Pred.»); righe dei controlli in `SettingsPage.xaml`.

| Sezione | Controllo | Campo | Pred. | Limiti | Righe | Effetto immediato |
|---|---|---|---|---|---|---|
| Application | App theme | `AppTheme` | 1 = Dark (22) | Light, Dark | 41-55 | cambia tema |
| | UI Scale | `UiScale` | 1,0 (19) | 0,8 / 0,9 / 1,0 / 1,1 / 1,2 (`SettingsViewModel.cs:25-31`) | 73-90 | scala la finestra |
| | Run on startup | `AutoStart` | no (28) | | 110-145 | §3.7 |
| | Startup delay | `AutoStartDelay` | 5 s (31) | minimo 0 | 110-145 | §3.7 |
| | Autosave | `AutosaveEnabled` | no (182) | | 163-197 | temporizzatore |
| | dopo inattività | `AutosaveIdleSeconds` | 3 (186) | 1-60 | 163-197 | temporizzatore |
| | Minimize to tray | `MinimizeToTray` | sì (37) | | 214-224 | |
| | Start minimised | `StartMinimized` | no (34) | | 240-250 | |
| | Close to minimize | `CloseToMinimize` | no (40) | | 266-276 | |
| Panel | Selected item color | `SelectedItemColor` | `#FF00FF00` (43) | | 302-318 | |
| | Show grid lines | `ShowGridLines` | sì (46) | | 335-345 | |
| | Grid colore, spaziatura | `GridLinesColor`, `GridLinesSpacing` | `#1A808080` (52), 20 (49) | minimo 5 | 348-398 | |
| Automation | Enable program-specific panels | `ProgramSpecificPanelsEnabled` | no (189) | | 427-439 | §3.6.2 |
| | Hide other profiles | `HideOtherProfilesWhenProgramSpecificShown` | sì (192) | | 455-466 | §3.6.2 |
| Libre | Enable LibreHardwareMonitor | `LibreHardwareMonitor` | sì (55) | | 491-501 | avvia o ferma |
| | PawnIO Driver | | | «Check Status» | 518-541 | installa, poi riavvia Libre (`.cs:82-158`) |
| | Storage Monitoring | `LibreHardwareMonitorStorage` | sì (58) | | 557-565 | riavvia Libre |
| | Storage Polling Interval | `LibreHardwareMonitorStorageInterval` | 30 s (61) | 1-300 | 579-596 | riavvia Libre |
| Performance | Target Frame Rate | `TargetFrameRate` | 15 (173) | 1-60 | 622-666 | |
| | Graph update rate | `TargetGraphUpdateRate` | 1000 ms (176) | 100-3000, passo 100 | 676-700 | |
| Remote Sensor | Enable webserver | `WebServer` | no (161) | | 733-743 | avvia o ferma |
| | Listen IP | `WebServerListenIp` | 127.0.0.1 (164) | 127.0.0.1 e gli IPv4 di schede Ethernet/WiFi, esclusi 169.254 (`.cs:31-52`) | 759-772 | |
| | Listen Port | `WebServerListenPort` | 80 (167) | 80, 81, 2020, 8000, 8008, 8080, 8081, 8088, 10000, 10001 (`.cs:54-63`) | 788-801 | |
| | Refresh Rate | `WebServerRefreshRate` | 66 ms (170) | 16, 33, 50, 66, 100, 200, 300, 500, 1000 (`.cs:65-73`) | 817-830 | |
| Misc | Application Data | | | «Open Folder» (`.cs:76-80`) | 855-869 | apre la cartella |

IP, porta e frequenza sono bloccati a server acceso.

Campi salvati senza controllo proprio: `UiWidth` 1300 (13), `UiHeight` 900 (16), `IsPaneOpen` sì (25), `Version` 114 (179), portata a 131 dagli aggiornamenti di formato (`ConfigModel.cs:251-267`).

**Effetti dei cambi** (`ConfigModel.cs:411-552`): avvio con Windows, riavvio di Libre, avvio o arresto di ogni famiglia di pannelli, server web, autosalvataggio, comparsa per programma. Salvataggio: 500 ms dopo l'ultima modifica (58, 570-585), su file temporaneo e poi sostituzione (587-650).

**PawnIO** (`PawnIoHelper.cs`): versione installata da `HKLM\…\Uninstall\PawnIO`, valore `DisplayVersion` (64, 74); minimo 2.0.0.0 (17); installatore incorporato, estratto in `%TEMP%`, avviato con `-install` e richiesta di privilegi (94-182). Tutto il resto nel doc 04 §3.4.

#### 3.6.9 Logs

`LogsViewModel.cs:33-77`: apre l'ultimo `infopanel-*.log`, mostra le righe dall'avvio del processo in poi (data dai primi 29 caratteri), sola lettura, scorre in fondo. Pulsanti Refresh e Copy to Clipboard. Per i test sul PC dell'amico è **la pagina più utile dopo quelle dei pannelli**: aggiungere «Open folder», come nel port Linux.

#### 3.6.10 About

Versione, «GPL v3» e «Copyright © 2024 Habib Rehman» (`AboutPage.xaml:31-49`); collegamenti (`AboutViewModel.cs:57-109`); persone (351-391); licenze di terzi (112-348). Nel Rust: elenco delle licenze rifatto sulle dipendenze reali; **licenza GPLv3 e crediti agli autori originali restano**, con l'indicazione che si tratta di un fork.

### 3.7 Avvio con Windows

`ConfigModel.cs:370-409`, a ogni cambio di `AutoStart` o `AutoStartDelay` (411-416):

1. cancella il vecchio valore `InfoPanel` in `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run`;
2. se acceso, registra nell'Utilità di pianificazione l'attività `InfoPanel`: all'accesso, con ritardo di `AutoStartDelay` secondi, privilegi massimi, permessa a batteria, senza limite di durata, utente corrente con token interattivo;
3. se spento, cancella l'attività.

L'attività pianificata serve perché un programma che richiede i privilegi di amministratore non può partire dalla chiave `Run` senza la richiesta di conferma. L'attività ha **lo stesso nome** dell'originale: se convivono, si sovrascrivono.

### 3.8 Notifiche e dialoghi

| Mezzo | Uso |
|---|---|
| Notifica di Windows | solo nuova versione |
| Messaggio nella finestra (2-10 s) | profilo salvato o importato, errori dei tasti globali, driver USB sbagliato |
| Dialogo nella finestra | eliminazione profilo, disinstallazione plugin, uscita dall'account, dettaglio plugin |
| Finestra nativa | altra istanza aperta, PawnIO |
| `LoadingWindow` | «Cleaning up..» alla chiusura |

### 3.9 Convertitori con regole da riprodurre

- `UtcToLocalTimeConverter.cs:10-28`: «Today at», «Yesterday at», altrimenti `MMM d at h:mm tt`.
- `DownloadCountConverter`: migliaia K, milioni M.
- `StarRatingDisplay.xaml.cs:38-71`: soglie 0,875 / 0,625 / 0,375 / 0,125 per la frazione di stella.

Gli altri adattano solo tipi alla UI e in Rust spariscono.

### 3.10 Installatore

`InnoSetup/setup.iss`: `AppId` fisso (14), cartella `{autopf}`, chiusura forzata dei programmi aperti, avvio finale. Il Rust deve usare un `AppId` diverso, salvo voler sostituire l'originale. La pulizia dei plugin confronta `ExtractFileExt` con `.dll.ini` (77), valore che la funzione non restituisce mai: non copiare.

### 3.11 Codice da non portare

`WpfSingleInstance.cs` (nessun chiamante), `Startup.cs` e `D2DWindow.cs` (commentati), `SkiaDisplayWindow`, `PerformanceSettings`, `WebServerSettings`, `GlobalSettings`, `Menu.xaml` (nessun uso), `TuringDeviceWindow` (irraggiungibile), `InMemoryLogSink` (nessun lettore). I gestori di menu dell'overlay (`DisplayWindow.xaml.cs:1103-1120`) non hanno un menu che li chiami: una ricerca di `ContextMenu` nel progetto lo trova solo nell'icona di notifica e nell'elenco degli elementi.

## 4. Inventario delle funzioni

Colonna «Win» = dipendenza da Windows. «Pri» = priorità per la prima versione: I, U, T.

| ID | Funzione | Visibile | Sorgente | Win | Pri |
|---|---|---|---|---|---|
| UI-01 | Istanza singola con richiesta di chiudere l'altra | sì | `App.xaml.cs:263-306` | sì: processi, WMI | I |
| UI-02 | Privilegi di amministratore all'avvio | sì | `Resources/app.manifest:10` | sì: UAC | I |
| UI-03 | Nitidezza su schermi con scala diversa | sì | `Resources/app.manifest:16-17` | sì: DPI | I |
| UI-04 | Registro su file con rotazione | no | `App.xaml.cs:102-109` | no | I |
| UI-05 | Cattura degli errori non gestiti | no | `App.xaml.cs:178-248` | no | I |
| UI-06 | Invio errori a Sentry | no | `App.xaml.cs:190-200` | no | T |
| UI-07 | Sequenza di avvio dei servizi | no | `App.xaml.cs:330-398` | in parte | I |
| UI-08 | Profilo di benvenuto al primo avvio | sì | `App.xaml.cs:349-376` | no | I |
| UI-09 | Controllo di PawnIO all'avvio | sì | `App.xaml.cs:511-574` | sì: driver, registro | U |
| UI-10 | Arresto e ripresa pannelli con la sospensione | sì | `App.xaml.cs:415-440` | sì: `PowerModeChanged` | I |
| UI-11 | Arresto pannelli a fine sessione | sì | `App.xaml.cs:400-413` | sì: `SessionEnding` | I |
| UI-12 | Chiusura ordinata | sì | `App.xaml.cs:600-613` | no | I |
| UI-13 | Schermata «Cleaning up..» | sì | `MainWindow.xaml.cs:324-332` | no | T |
| UI-14 | Pulizia immagini orfane alla chiusura | no | `FileUtil.cs:88-148` | no | U |
| UI-15 | Avvio con Windows | sì | `ConfigModel.cs:370-409` | sì: Utilità di pianificazione | I |
| UI-16 | Ritardo di avvio | sì | `SettingsPage.xaml:110-145` | sì: come sopra | U |
| UI-17 | Finestra con menu laterale | sì | `MainWindow.xaml:50-152` | no | I |
| UI-18 | Menu richiudibile, stato salvato | sì | `MainWindow.xaml:50-60` | no | T |
| UI-19 | Memoria delle dimensioni della finestra | sì | `MainWindow.xaml.cs:86-91,150-160` | no | U |
| UI-20 | Sfondo Mica | sì | `MainWindow.xaml:26` | sì: Windows 11 | T |
| UI-21 | Riduzione a icona o nell'area di notifica | sì | `MainWindow.xaml.cs:94-108` | in parte | I |
| UI-22 | Restituzione della memoria a finestra ridotta | no | `MainWindow.xaml.cs:106` | sì: `SetProcessWorkingSetSize` | T |
| UI-23 | Avvio ridotto | sì | `MainWindow.xaml.cs:177-180,211-214` | no | I |
| UI-24 | Chiudi = riduci | sì | `MainWindow.xaml.cs:313-318` | no | U |
| UI-25 | Icona di notifica con clic sinistro | sì | `MainWindow.xaml.cs:275-286` | sì: area di notifica | I |
| UI-26 | Menu dell'icona con Open ed Exit | sì | `MainWindow.xaml:174-262` | sì: area di notifica | I |
| UI-27 | Voci del menu per le singole pagine | sì | `MainWindow.xaml.cs:230-261` | sì: area di notifica | U |
| UI-28 | Icona ripristinata dopo il riavvio di Esplora risorse | sì | `MainWindow.xaml.cs:162-202` | sì: `TaskbarCreated` | U |
| UI-29 | Annulla, ripeti, Canc da tastiera | sì | `MainWindow.xaml.cs:110-148` | no | I |
| UI-30 | Messaggi temporanei nella finestra | sì | `MainWindow.xaml:156` | no | I |
| UI-31 | Dialoghi di conferma nella finestra | sì | `MainWindow.xaml:161` | no | I |
| UI-32 | Tema chiaro e scuro | sì | `MainWindow.xaml.cs:58-69` | no | U |
| UI-33 | Seguire il tema di Windows | sì | `MainWindow.xaml.cs:175` | sì | T |
| UI-34 | Scala dell'interfaccia | sì | `SettingsPage.xaml:73-90` | no | U |
| UI-35 | Pagina Home con schede | sì | `HomePage.xaml:18-159` | no | T |
| UI-36 | Collegamenti a guida, Discord, Reddit, Store, donazione | sì | `HomePage.xaml:159-306` | Store sì | T |
| UI-37 | Elenco profili con schede | sì | `ProfilesPage.xaml`; `ProfilePageItemView.xaml` | no | I |
| UI-38 | Anteprima del profilo nella scheda | sì | `ProfilePageItemView.xaml.cs` | no | U |
| UI-39 | Nuovo profilo | sì | `ProfilesPage.xaml.cs:54-65` | no | I |
| UI-40 | Importa `.infopanel` | sì | `ProfilesPage.xaml.cs:67-88` | no | I |
| UI-41 | Importa `.sensorpanel` e `.rslcd` | sì | `ProfilesPage.xaml.cs:67-88` | no | U |
| UI-42 | Esporta profilo | sì | `ProfilePageItemView.xaml.cs` | no | I |
| UI-43 | Elimina profilo con conferma | sì | `ProfilePageItemView.xaml.cs` | no | I |
| UI-44 | Accendi e spegni il profilo | sì | `ProfilePageItemView.xaml` | no | I |
| UI-45 | Nome del profilo | sì | `ProfilesPage.xaml:230` | no | I |
| UI-46 | Scelta dello schermo | sì | `ProfilesPage.xaml:248-263` | sì: API monitor | I |
| UI-47 | Nomi commerciali degli schermi | sì | `Utils/DisplayNameHelper.cs` | sì: `QueryDisplayConfig` | U |
| UI-48 | Abbinamento stretto dello schermo | sì | `ProfilesPage.xaml:271` | sì: API monitor | U |
| UI-49 | Sempre in primo piano | sì | `ProfilesPage.xaml:274` | sì: finestra | I |
| UI-50 | Trascinabile, ridimensionabile | sì | `ProfilesPage.xaml:280,286` | sì: finestra | I |
| UI-51 | Programmi che fanno comparire il profilo | sì | `ProfilesPage.xaml:295-318` | sì: processi | U |
| UI-52 | Scelta da elenco dei processi | sì | `ProcessPickerControl.xaml.cs` | sì: processi | U |
| UI-53 | Larghezza e altezza | sì | `ProfilesPage.xaml:336-365` | no | I |
| UI-54 | Riempi lo schermo | sì | `ProfilesPage.xaml:368` | sì: API monitor | U |
| UI-55 | Posizione X, Y e ripristino | sì | `ProfilesPage.xaml:388-415` | sì: API monitor | I |
| UI-56 | Sfondo e colore del testo | sì | `ProfilesPage.xaml:447,460` | no | I |
| UI-57 | Carattere, dimensione, scala | sì | `ProfilesPage.xaml:477-528` | sì: elenco caratteri | I |
| UI-58 | Disegno con OpenGL | sì | `ProfilesPage.xaml:555` | in parte | U |
| UI-59 | Mostra FPS sul pannello | sì | `ProfilesPage.xaml:567` | no | U |
| UI-60 | Salva e annulla modifiche del profilo | sì | `ProfilesPage.xaml:582,586` | no | I |
| UI-61 | Guida nella pagina profili | sì | `ProfilesPage.xaml:148-195` | no | T |
| UI-62 | Comparsa in base al programma in primo piano | sì | `ForegroundAppMonitor.cs:24-149` | sì: finestra attiva | U |
| UI-63 | Interruttore per famiglia di pannelli | sì | `UsbPanelsPage.xaml:21-2355` | no | I |
| UI-64 | Ricerca dei dispositivi | sì | `UsbPanelsPage.xaml.cs:58-892` | sì: USB, seriali | I |
| UI-65 | Elenco con stato, FPS ed errore | sì | `UsbPanelsPage.xaml` | no | I |
| UI-66 | Profilo per dispositivo | sì | `UsbPanelsPage.xaml` | no | I |
| UI-67 | Rotazione per dispositivo | sì | `UsbPanelsViewModel.cs:15-25` | no | I |
| UI-68 | Abilita dispositivo | sì | `UsbPanelsPage.xaml` | no | I |
| UI-69 | Elimina dispositivo | sì | `UsbPanelsPage.xaml` | no | I |
| UI-70 | Luminosità | sì | Beada, Turing, Lian Li, VMAX | no | I |
| UI-71 | FPS per dispositivo | sì | tutte tranne Beada | no | U |
| UI-72 | Qualità JPEG | sì | Turing, Lian Li, Thermalright, VMAX | no | U |
| UI-73 | Flicker Fix Thermalright | sì | `UsbPanelsPage.xaml:1106-1118` | no | U |
| UI-74 | Maschera Thermalright | sì | `UsbPanelsPage.xaml:1122-1139` | no | U |
| UI-75 | Accensione schermo VMAX | sì | `UsbPanelsPage.xaml:2252` | no | U |
| UI-76 | Avviso driver sbagliato (Zadig) | sì | `UsbPanelsPage.xaml.cs:546-556` | sì: driver USB | I |
| UI-77 | Collegamento a BeadaTools | sì | `UsbPanelsPage.xaml:67` | no | T |
| UI-78 | Tasti globali per cambiare profilo | sì | `UsbPanelsPage.xaml:2357-2504` | sì: `RegisterHotKey` | U |
| UI-79 | Cattura della combinazione di tasti | sì | `UsbPanelsPage.xaml.cs:291-495` | sì: codici tasto | U |
| UI-80 | Gestione video del pannello Turing | no (irraggiungibile) | `TuringDeviceWindowViewModel.cs` | sì: USB | T |
| UI-81 | Elenco plugin inclusi ed esterni | sì | `PluginsPage.xaml:73-88` | no | I |
| UI-82 | Accendi e spegni un plugin | sì | `PluginsViewModel.cs:592-616` | no | I |
| UI-83 | CPU e memoria di ogni plugin | sì | `PluginsViewModel.cs:583-590` | sì: contatori processo | T |
| UI-84 | Pulsanti delle azioni del plugin | sì | `PluginProperties.xaml:317-329` | no | U |
| UI-85 | Impostazioni del plugin | sì | `PluginsViewModel.cs:290-530` | no | I |
| UI-86 | Apri file di configurazione, Reload | sì | `PluginProperties.xaml:340-347` | no | U |
| UI-87 | Installa plugin da ZIP | sì | `PluginsViewModel.cs:124-161` | no | I |
| UI-88 | Installazione degli ZIP lasciati nella cartella | no | `PluginMonitor.cs:82-99` | no | U |
| UI-89 | Disinstalla plugin | sì | `PluginsViewModel.cs:619-650` | no | U |
| UI-90 | Apri la cartella dei plugin | sì | `PluginsPage.xaml:59-64` | no | U |
| UI-91 | Tasti globali del cronometro | sì | `PluginProperties.xaml:367-450` | sì: `RegisterHotKey` | T |
| UI-92 | Catalogo online: elenco, ricerca, filtri | sì | `PluginBrowserViewModel.cs` | no | U |
| UI-93 | Catalogo: dettaglio, installa, aggiorna | sì | `PluginDetailViewModel.cs:156-206` | no | U |
| UI-94 | Catalogo: voto a stelle | sì | `PluginDetailViewModel.cs` | no | T |
| UI-95 | Accesso con Discord | sì | `AuthService.cs:87-159` | no | T |
| UI-96 | Token cifrato su disco | no | `AuthService.cs:27-85` | sì: DPAPI | T |
| UI-97 | Uscita da questo PC o da tutti | sì | `AccountPage.xaml.cs:51-80` | no | T |
| UI-98 | Elenco e revoca delle sessioni | sì | `AccountPage.xaml:147-215` | no | T |
| UI-99 | Controllo nuova versione | sì | `UpdateChecker.cs:46-155` | no | U |
| UI-100 | Notifica di nuova versione | sì | `UpdateChecker.cs:102-134` | sì: notifiche | T |
| UI-101 | Scarica e avvia l'installatore | sì | `UpdatesPage.xaml.cs:245-324` | sì: installatore | T |
| UI-102 | Novità delle versioni | sì | `UpdatesPage.xaml.cs:110-243` | no | T |
| UI-103 | Autosalvataggio | sì | `SettingsPage.xaml:163-197` | no | U |
| UI-104 | Colore selezione e griglia dell'editor | sì | `SettingsPage.xaml:302-398` | no | U |
| UI-105 | Accendi LibreHardwareMonitor | sì | `SettingsPage.xaml:491-501` | sì: aiutante | I |
| UI-106 | Stato e installazione di PawnIO | sì | `SettingsPage.xaml:518-541` | sì: driver | U |
| UI-107 | Sensori dei dischi e intervallo | sì | `SettingsPage.xaml:557-596` | sì: aiutante | U |
| UI-108 | Frequenza dei fotogrammi | sì | `SettingsPage.xaml:622-666` | no | I |
| UI-109 | Frequenza dei grafici | sì | `SettingsPage.xaml:676-700` | no | U |
| UI-110 | Server web: accensione, IP, porta, frequenza | sì | `SettingsPage.xaml:733-830` | no | U |
| UI-111 | Apri la cartella dei dati | sì | `SettingsPage.xaml:855-869` | no | U |
| UI-112 | Registro della sessione, copia | sì | `LogsViewModel.cs:33-77` | no | I |
| UI-113 | Informazioni, versione, crediti, licenze | sì | `AboutPage.xaml`; `AboutViewModel.cs` | no | I |
| UI-114 | Lingua: solo inglese | sì | `InfoPanel.csproj:11` | no | T (altre lingue) |

Totale 114: 51 I, 41 U, 22 T.

## 5. Cosa cambia nel port Linux

**Avvio e sessione**

- Istanza singola con file `.lock` esclusivo e file `.show-request`: il secondo avvio fa comparire la finestra del primo, senza uccidere nulla (`[LX]App.axaml.cs:32-47,131-188`). **Da adottare anche su Windows.**
- `SIGTERM` → chiusura ordinata entro 12 s (59-90), arresto dispositivi entro 8 s (249-269).
- Niente privilegi di amministratore, PawnIO, Sentry, account e catalogo online.
- Avvio automatico con `~/.config/autostart/infopanel.desktop` e `sh -c "sleep N; exec '…'"`, riscritto a ogni avvio (`XdgAutostartService.cs:17-69`; `[LX]AppHost.cs:129-134`).
- Sospensione da logind con inibitore (`[LX]Services/SleepMonitor.cs`).
- Avvio ridotto: la finestra non viene nemmeno creata (`[LX]App.axaml.cs:111-119`).
- Modi senza finestra `--headless`, `--render-once [cartella]`, `--dump-sensors`, `--verbose` (`[LX]HeadlessRunner.cs`) e variabile `INFOPANEL_START_PAGE` (`[LX]Views/MainWindow.axaml.cs:73`).

**Finestra e pagine**

- Voci: Dashboard, Designer, Devices, Sensors, Plugins, About, Logs, Settings; barra di stato «N devices · N sensors».
- Dashboard unisce Home e Profili, con Duplicate in più e anteprime ogni 2 s, una alla volta.
- Devices: **un solo «Scan for devices»** per tutte le famiglie, che accende da solo la famiglia trovata (`[LX]Views/Pages/DevicesPage.axaml.cs:1060-1079`), pulsante «Create matching WxH profile» (716-750), stato «running · assign a profile to start streaming» (54-57), tasti globali per tutte le famiglie (361-369).
- Registro come cassetto in basso, 500 righe, con Copy, Clear, Open folder.
- Settings con IP, porta e frequenza liberi; opzione per spegnere il controllo aggiornamenti. Mancano tema, scala, autosalvataggio, colore di selezione.
- Una sola opzione di riduzione al posto di «Minimize to tray» e «Close to minimize» (`[LX]Views/MainWindow.axaml.cs:37-59,92-107`).
- Aggiornamenti dalle release di GitHub, 10 s dopo l'avvio, limite di 15 s: solo avviso e apertura della pagina (`[LX]Services/UpdateChecker.cs:21-136`).

Perde rispetto a Windows: installazione di plugin a caldo (serve un riavvio) e catalogo.

## 6. Indicazioni per il Rust

### 6.1 Moduli e stima

| Modulo | Contenuto | Righe |
|---|---|---|
| `app/avvio`, `app/chiusura` | sequenza, arresto, sospensione | 400 |
| `piattaforma/istanza` | istanza singola e «mostra finestra» | 150 |
| `piattaforma/avvio_automatico` | trait, Utilità di pianificazione, XDG | 250 |
| `piattaforma/monitor`, `processi`, `primo_piano` | schermi, elenco processi, finestra attiva | 450 |
| `piattaforma/scorciatoie` | tasti globali e conversione dei nomi | 350 |
| `piattaforma/icona_notifica` | icona e menu | 200 |
| `ui/finestra`, `ui/comuni` | menu, tema, messaggi, dialoghi, campi | 700 |
| `ui/profili` | elenco, riquadro, import/export | 800 |
| `ui/pannelli` | componente unico + descrizione delle 8 famiglie | 900 |
| `ui/plugin` | elenco, impostazioni, ZIP | 700 |
| `ui/impostazioni` | tutte le sezioni | 550 |
| `ui/registri`, `ui/informazioni`, `ui/home` | | 350 |
| `aggiornamenti` | release GitHub, confronto versioni, pagina | 300 |
| `catalogo` | elenco plugin senza account | 350 |
| **Totale proposto** | senza test | **6.450** |
| `account` (facoltativo) | accesso, sessioni, DPAPI, voti | +700 |

Solo l'indispensabile: circa 3.800 righe. Stima a occhio, per confronto con il C#: può sbagliare del 30%.

### 6.2 Tipi

- `enum Pagina`, `enum Comando` (dalla UI ai servizi), `enum Evento` (dai servizi alla UI).
- `struct FamigliaPannello { nome, limiti_fps, ha_luminosita, ha_jpeg, opzioni_speciali }`: una costante per famiglia, un solo componente.
- `fn effetti(prima: &Settings, dopo: &Settings) -> Vec<Effetto>`: funzione pura al posto di `PropertyChanged`, provabile senza Windows.
- `fn visibili(profili, primo_piano, opzioni) -> HashSet<Guid>`: la tabella del §3.6.2, pura.

### 6.3 Crate candidati

**Tutti da verificare**: nome, stato e licenza (compatibile con GPLv3) non sono stati controllati.

| Bisogno | Candidati |
|---|---|
| Interfaccia | `egui`/`eframe`, `slint`, `iced` |
| Icona di notifica | `tray-icon` |
| Tasti globali | `global-hotkey`, oppure `windows` |
| API di Windows | `windows` |
| Scelta file | `rfd` |
| Rete | `ureq` o `reqwest` |
| Registro | `tracing`, `tracing-appender` |
| ZIP | `zip` |
| Versioni | `semver` |
| Processi | `sysinfo` |
| Appunti, apertura collegamenti | `arboard`, `open` |
| Manifesto e icona | `embed-manifest`, `winresource` |

Criteri per l'interfaccia: finestre trasparenti senza bordo per gli overlay (o gestite a parte), selettore di colori, elenchi lunghi di sensori, trascinamento nell'editor, Windows e Linux con lo stesso codice, poca memoria a finestra nascosta. La scelta va fatta **insieme alla zona dell'editor**, che è più esigente di questa.

### 6.4 Trappole

1. **Due programmi sugli stessi file.** Originale e Rust condividono la cartella dei dati: aperti insieme si sovrascrivono. Al primo avvio rilevare il processo `InfoPanel` originale e avvisare; fare una copia di sicurezza degli XML prima della prima scrittura.
2. **Pulizia delle immagini** (§3.4): mai cancellare se la lettura è fallita.
3. **Aggiornamenti dell'originale** (§3.6.7): non usare `/v1/versions`.
4. **Thread**: l'interfaccia resta su un thread; USB, rete, dischi e processi altrove, con canali. L'icona di notifica e `RegisterHotKey` vogliono un thread con ciclo dei messaggi: decidere presto quale.
5. **Dialoghi durante l'avvio**: il controllo PawnIO blocca i pannelli finché l'utente non risponde. Meglio un avviso nella finestra.
6. **Amministratore**: la voce del §3.7 dipende da questa scelta. Se il programma principale non è elevato bastano la chiave `Run` e un aiutante elevato, ma i plugin ereditano i privilegi del programma che li lancia e qualcuno potrebbe smettere di funzionare.
7. **Nomi dei tasti**: nell'XML sono quelli dell'enumerazione `Key` di WPF; serve la tabella nome → codice virtuale (al posto di `KeyInterop.VirtualKeyFromKey`, `GlobalHotkeyService.cs:151,186`). Un nome sconosciuto va conservato, non perso.
8. **Arrotondamento** al pari per i valori Integer dei plugin.
9. **ZIP dei plugin**: verificare che nessuna voce esca dalla cartella di destinazione e mettere un limite alla dimensione estratta.
10. **Dati personali**: niente nome del PC nello User-Agent, niente Sentry dell'autore.
11. **Primo piano**: una finestra coperta va portata davanti anche se è già visibile.
12. **Errori zitti**: ZIP non valido, importazione fallita e controllo versione fallito devono dire che cosa è andato storto. L'amico che prova il programma ha solo questi messaggi e il registro.

### 6.5 Ordine di lavoro proposto

1. Avvio, registro, istanza singola, finestra vuota, icona, chiusura.
2. Impostazioni e profili (campi, salvataggio, import/export).
3. Pannelli USB con dispositivi finti, poi veri.
4. Plugin inclusi ed esterni.
5. Avvio automatico, comparsa per programma, tasti globali.
6. Aggiornamenti e catalogo senza account.

## 7. Come provarlo senza hardware

**Test automatici su Linux**

| Cosa | Dati |
|---|---|
| Lettura e riscrittura di impostazioni e profili | `tests/InfoPanel.Core.Tests/TestData/{settings,profiles,displayitems}.xml` del port Linux; stessa idea di `GoldenFileTests` |
| `effetti(prima, dopo)` | un caso per ogni riga del §3.6.8 |
| Profili visibili | la tabella del §3.6.2, compresa la funzione spenta; `.exe` sì/no, maiuscole, virgole e spazi |
| Confronto versioni | `v1.4.0` e `1.4.0`; stabile contro prova; due prove uguali; testo non valido |
| Impostazioni dei plugin | arrotondamento 2,5 e 3,5; min/max decimali per Integer; testo non numerico |
| ZIP | cartella dentro, file sciolti, nome con versione, archivio vuoto, voce `../` |
| Pulizia immagini | XML rotto o assente → zero file cancellati |
| Attività pianificata | confronto del testo XML generato; per Linux i 4 casi di `AutostartExecTests` |
| Tasti | ogni nome di `Key` usato ↔ codice, andata e ritorno |
| API e release | server HTTP finto con risposte ricavate da `openapi.json`: 200, 401, 500, rete assente |

**Interfaccia su Linux**: dispositivi finti con ogni stato (attivo, fermo, errore) e avvio diretto su una pagina, come `INFOPANEL_START_PAGE`. Copiare anche `--render-once` e `--dump-sensors`: servono all'amico per mandare dati utili.

**Sul PC Windows dell'amico** (non provabile da Linux):

1. avvio con conferma dei privilegi; secondo avvio con la finestra già aperta;
2. icona: clic sinistro, menu, Exit; riavvio di Esplora risorse;
3. avvio con Windows e ritardo, dopo un riavvio vero;
4. sospensione e ripresa con un pannello acceso;
5. due schermi con scala diversa: scelta, posizione, riempimento;
6. tasto globale mentre un gioco è a schermo intero;
7. profili dell'originale aperti, salvati e riaperti nell'originale, **su una copia della cartella dei dati**.

**Casi limite**: zero profili; profilo assegnato a un pannello e poi eliminato; schermo scollegato; porta del server occupata; cartella dei dati non scrivibile; plugin senza DLL.

## 8. Dubbi e punti non chiari

1. **Tema**: `SystemThemeWatcher.Watch` parte dopo il tema salvato; potrebbe sostituirlo con quello di Windows. Serve una prova sull'originale.
2. **`StringToVisibilityConverter`** è usato in `UsbPanelsPage.xaml:999,1339,1633,1926` ma non è definito in `InfoPanel/`: forse viene da una libreria.
3. **Attività pianificata**: il trigger di accesso non indica un utente; potrebbe scattare per chiunque acceda al PC.
4. **Fine sessione**: l'arresto dei pannelli non è atteso; non si sa quanto spesso Windows chiuda prima che finisca e che cosa resti sullo schermo del pannello.
5. **Uso dell'API infopanel.net da parte di un fork**: nessuna condizione d'uso trovata nel repository. Va chiesto a chi la gestisce.
6. **`plugins.json`** del repository locale può differire da quello letto dall'API: controllare qual è quello ufficiale.
7. **Privilegi**: non è noto quali plugin richiedano davvero un processo elevato.
8. **Numeri di riga del §4** per i componenti dei profili (`ProfilePageItemView`) indicati a livello di file, non di riga.
