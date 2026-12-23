# 02 — Configurazione, impostazioni, stato condiviso e persistenza su disco

Convenzioni: i percorsi senza prefisso partono da `/home/step325/Projects/infopanelrust/` (Windows). `[LX]` sta per `/home/step325/Projects/infopanelrust/.reference/InfoPanel-linux/`. I riferimenti sono `file:riga`. Le deduzioni che non derivano direttamente da una riga letta sono marcate «(dedotto)» e riprese nella sezione 8.

Abbreviazioni usate nei riferimenti: `ConfigModel.cs`, `Settings.cs`, `SharedModel.cs`, `Profile.cs`, `HotkeyBinding.cs` e i `*PanelDevice.cs` stanno in `InfoPanel/Models/`; `UndoManager.cs` e `ProfilePreviewCoordinator.cs` in `InfoPanel/Services/`; `FileUtil.cs` e `Debouncer.cs` in `InfoPanel/Utils/`.

## 1. Perimetro

### Windows, letti per intero

| File | Righe |
|---|---|
| `InfoPanel/Models/ConfigModel.cs` | 1171 |
| `InfoPanel/Models/Settings.cs` | 383 |
| `InfoPanel/Models/SharedModel.cs` | 1287 |
| `InfoPanel/Models/Profile.cs` | 276 |
| `InfoPanel/Models/HotkeyBinding.cs` | 115 |
| `InfoPanel/Models/StopwatchHotkeySupport.cs` | 11 |
| `InfoPanel/Models/PluginHash.cs` | 12 |
| `InfoPanel/Models/VersionModel.cs` | 12 |
| `InfoPanel/Models/BeadaPanelDevice.cs` | 212 |
| `InfoPanel/Models/JlPanelDevice.cs` | 132 |
| `InfoPanel/Models/JonsboPanelDevice.cs` | 133 |
| `InfoPanel/Models/LianLiPanelDevice.cs` | 138 |
| `InfoPanel/Models/ThermalrightPanelDevice.cs` | 261 |
| `InfoPanel/Models/ThermaltakePanelDevice.cs` | 151 |
| `InfoPanel/Models/TuringPanelDevice.cs` | 165 |
| `InfoPanel/Models/VmaxPanelDevice.cs` | 146 |
| `InfoPanel/Services/UndoManager.cs` | 263 |
| `InfoPanel/Services/ProfilePreviewCoordinator.cs` | 236 |
| `InfoPanel/Utils/FileUtil.cs` | 178 |
| `InfoPanel/Utils/Debouncer.cs` | 51 |
| `InfoPanel/Utils/PluginStateHelper.cs` (tutto commentato) | 201 |
| `InfoPanel/Program.cs` | 97 |
| `InfoPanel/Views/Pages/ProfilesPage.xaml.cs` | 261 |
| `InfoPanel/Views/Components/ProfilePageItemView.xaml.cs` | 138 |
| `InfoPanel/Models/GroupDisplayItem.cs` | 94 |
| `InfoPanel/Models/DisplayItem.cs` | 207 |

### Windows, letti solo nelle parti che toccano questa zona

`InfoPanel/App.xaml.cs` (60-649), `InfoPanel/Views/Windows/MainWindow.xaml.cs` (50-235, 300-338), `InfoPanel/Views/DisplayWindow.xaml.cs` (600-660, 830-945, 1085-1115), `InfoPanel/Views/Components/DisplayItems.xaml.cs` (59-175, 395-470), `InfoPanel/Views/Pages/UsbPanelsPage.xaml.cs` (70-290, 380-520), `InfoPanel/Services/ForegroundAppMonitor.cs` (20-130), `InfoPanel/Services/GlobalHotkeyService.cs` (40-215), `InfoPanel/Monitors/PluginMonitor.cs` (40-110), `InfoPanel/Models/ImageDisplayItem.cs` (28-150), `InfoPanel/Models/SharedModel.SensorPanelImport.cs` (15-95, 385-425), `InfoPanel/Extensions/PathExtensions.cs`, `InfoPanel/Services/AuthService.cs` (1-45), `InfoPanel.Plugins.Host/Program.cs` (10-40), `InfoPanel.Plugins.Host/HostService.cs` (560-620), gli enum dei modelli di pannello.

### Linux

| File | Righe |
|---|---|
| `[LX]src/InfoPanel.Core/Persistence/ConfigPersistence.cs` | 299 |
| `[LX]src/InfoPanel.Core/Persistence/ProfileTransfer.cs` | 171 |
| `[LX]src/InfoPanel.Core/Persistence/SensorBindingMigration.cs` | 98 |
| `[LX]src/InfoPanel.Core/Stores/DisplayItemStore.cs` | 256 |
| `[LX]src/InfoPanel.Core/Models/Settings.cs` | 484 |
| `[LX]src/InfoPanel.Core/Models/HotkeyBinding.cs` | 71 |
| `[LX]src/InfoPanel.Core/Models/ValkyriePanelSettings.cs` | 29 |
| `[LX]src/InfoPanel.Core/Models/LCD_ROTATION.cs` | 28 |
| `[LX]src/InfoPanel.Core/Models/Profile.cs` e i `*PanelDevice.cs` | confrontati riga per riga (diff) con i file Windows |
| `[LX]src/InfoPanel.Core/Utils/FileUtil.cs` | 180 |
| `[LX]src/InfoPanel.Core/Utils/Debouncer.cs` (uguale a Windows) | 51 |
| `[LX]src/InfoPanel.Core/Utils/UiThread.cs` | 22 |
| `[LX]src/Shared/DataDirectory.cs` | 86 |
| `[LX]src/InfoPanel.App/Designer/UndoManager.cs` | 223 |
| `[LX]src/InfoPanel.App/AppHost.cs` | 402 |
| `[LX]src/InfoPanel.App/Services/HotkeyManager.cs` | 250 |
| `[LX]src/InfoPanel.Platform/{Autostart,ForegroundApp,Hotkeys,Scsi}.cs` | 11 / 24 / 37 / 46 |
| `[LX]src/InfoPanel.Platform.Linux/XdgAutostartService.cs` | 71 |
| `[LX]tests/InfoPanel.Core.Tests/GoldenFileTests.cs`, `ProfileTransferTests.cs` | 262 / 161 |
| `[LX]tests/InfoPanel.Core.Tests/DataDirectoryTests.cs` (in parte) | 332 |
| `[LX]tests/InfoPanel.Core.Tests/TestData/{settings,profiles,displayitems}.xml` | 1642 / 790 / 2279 byte |

`X11ForegroundAppService.cs`, `X11GlobalHotkeyService.cs` e `SgIoScsiTransport.cs` (in `[LX]src/InfoPanel.Platform.Linux/`) non toccano la persistenza e non sono stati letti: qui sono documentate solo le interfacce che implementano. Lo schema interno di ogni tipo di `DisplayItem` appartiene a un'altra zona: qui c'è l'involucro del file, i tipi registrati e i campi comuni.

## 2. Cosa fa

### 2.1 Dal punto di vista di chi usa il programma

- **Primo avvio.** Se non c'è alcun profilo, il programma crea «Profile 1», attivo, 600x400, con due scritte in corsivo Arial: «Go to Design tab to start your journey.» e «Drag this panel to reposition.» (`InfoPanel/App.xaml.cs:349-376`).
- **Le impostazioni si salvano da sole.** Ogni modifica finisce in `settings.xml` dopo mezzo secondo di quiete (`ConfigModel.cs:58`, `:551`, `:570-585`). Non c'è un pulsante «Salva impostazioni».
- **I profili e il loro contenuto si salvano a mano.** «Save» nel Design salva l'elenco dei profili e gli elementi del profilo selezionato (`DisplayItems.xaml.cs:423-429`). Finché ci sono modifiche non salvate il pulsante mostra «Save*» (`DisplayItems.xaml.cs:102-114`). Anche posizione della finestra, nome, dimensioni e colori del profilo restano in memoria finché non si salva: dalla pagina Profili (`ProfilesPage.xaml.cs:90-98`) o con l'interruttore «attivo» della scheda del profilo (`ProfilePageItemView.xaml.cs:133-136`).
- **Copia automatica (spenta di fabbrica).** Se attivata, dopo N secondi senza modifiche (3 di fabbrica, da 1 a 60) scrive una copia di riserva separata dal salvataggio vero (`Settings.cs:182-186`, `ConfigModel.cs:1084-1133`). Alla prima selezione di un profilo che ha una copia di riserva il programma chiede «Restore Unsaved Changes» con «Restore» o «Discard» (`DisplayItems.xaml.cs:116-162`).
- **Annulla/ripeti** nel Design, per profilo, con Ctrl+Z, Ctrl+Shift+Z e Ctrl+Y (`MainWindow.xaml.cs:116-135`). La storia vive solo in memoria e si azzera ricaricando il profilo (`SharedModel.cs:280`).
- **Esporta/Importa.** Un profilo si esporta in un file `.infopanel` in una cartella scelta (`ProfilePageItemView.xaml.cs:115-131`) e si reimporta con il nome preceduto da `[Import] ` (`SharedModel.cs:1121-1122`). Si importano anche `.sensorpanel` e `.rslcd` di AIDA64/RemoteSensor (`ProfilesPage.xaml.cs:67-88`; il convertitore è di un'altra zona).
- **Eliminare un profilo** chiede conferma, non è permesso sull'ultimo rimasto, e cancella dal disco anche elementi e immagini (`ProfilePageItemView.xaml.cs:83-113`, `ConfigModel.cs:925-963`).
- **Anteprime** dei profili nella pagina Profili, aggiornate a rotazione tre alla volta ogni mezzo secondo (`ProfilePreviewCoordinator.cs:26-27`).
- **Pulizia alla chiusura**: vengono cancellate le immagini copiate che nessun profilo salvato usa più (`MainWindow.xaml.cs:334`, `FileUtil.cs:88-148`).
- **Avvio automatico con Windows**, con ritardo in secondi (`ConfigModel.cs:370-409`).

### 2.2 Dal punto di vista di chi scrive il programma

Tre oggetti globali (singleton `Lazy`) tengono tutto:

1. `ConfigModel.Instance`: possiede `Settings` e l'elenco `Profiles`; carica, salva, migra, avvia e ferma i servizi quando cambia un interruttore, gestisce la copia automatica e l'avvio automatico.
2. `SharedModel.Instance`: possiede il profilo selezionato, gli elementi vivi di ogni profilo, la selezione, le operazioni di modifica, lo stato «modificato», e legge/scrive i file degli elementi e gli archivi `.infopanel`.
3. `UndoManager.Instance`: due pile per profilo di istantanee XML.

Tutto passa per `XmlSerializer` con i nomi delle proprietà C#: il formato su disco è la forma pubblica delle classi. Le liste (elementi, selezione) si modificano sul thread dell'interfaccia principale (`SharedModel.cs:264-275`); chi disegna legge copie immutabili (`ProfileDisplayItemsCopy`, `SharedModel.cs:113`).

**Attenzione ai thread.** Le finestre overlay girano su un thread proprio, `DisplayWindowThread`, con un proprio dispatcher (`InfoPanel/DisplayWindowManager.cs:29-57`). Da lì, senza passare dal thread principale, il trascinamento scrive `TargetWindow`, `WindowX`, `WindowY` del profilo (`DisplayWindow.xaml.cs:930-932`) e `X`, `Y` degli elementi (`:1092-1093`). La copia immutabile protegge quindi la **lista**, non i campi degli elementi, che chi disegna può leggere a metà modifica.

## 3. Dettaglio tecnico

### 3.1 Disposizione dei file

Base: `%LOCALAPPDATA%\InfoPanel`, ricostruita ogni volta con `Environment.GetFolderPath(LocalApplicationData)` (per esempio `ConfigModel.cs:593`). Su Windows non esiste alcun modo di spostarla.

| Percorso (sotto la base) | Contenuto | Scritto da | Riferimento |
|---|---|---|---|
| `settings.xml` | impostazioni e dispositivi | `SaveSettingsInternalAsync` | `ConfigModel.cs:596` |
| `settings.xml.tmp` | file temporaneo della scrittura | idem | `ConfigModel.cs:597` |
| `settings.xml.bak` | copia creata da `File.Replace`, cancellata subito dopo | idem | `ConfigModel.cs:598`, `:620-621` |
| `profiles.xml` | elenco dei profili | `SaveProfiles` | `ConfigModel.cs:916` |
| `profiles\{guid}.xml` | elementi grafici di un profilo | `SaveDisplayItems` | `SharedModel.cs:993-996` |
| `profiles\{guid}.xml.tmp`, `.bak` | temporanei | idem | `SharedModel.cs:997-998` |
| `assets\{guid}\*` | immagini e video del profilo, un solo livello | interfaccia, importazione | `FileUtil.cs:40-63` |
| `autosave\profiles\{guid}.xml` | copia automatica | `SaveAutosaveBackup` | `ConfigModel.cs:164-167`, `:884-903` |
| `autosave\profile_{guid senza trattini}.xml` (+`.tmp`, `.bak`) | formato vecchio, solo cancellato | — | `ConfigModel.cs:230-238` |
| `plugins.bin` | testo semplice: un percorso di plugin disattivato per riga | `PluginMonitor.SavePluginState` | `FileUtil.cs:25-28`, `PluginMonitor.cs:48-80` |
| `plugins\{id plugin}.config.json` | configurazione dei plugin, scritta dal **processo host** .NET | `InfoPanel.Plugins.Host` | `HostService.cs:580-587` |
| `auth.bin` | token dell'account, cifrato con DPAPI utente corrente | `AuthService` | `AuthService.cs:16-18`, `:32` |
| `logs\infopanel-*.log` | log giornalieri, 7 file, 100 MB l'uno | Serilog | `App.xaml.cs:102-108` |
| `logs\plugin-host-{nome}*.log` | log dell'host dei plugin, 3 file | host | `InfoPanel.Plugins.Host/Program.cs:19-27`, `InfoPanel/Program.cs:58-66` |
| `updates\InfoPanelSetup.exe` | installatore scaricato, cancellato all'avvio | aggiornamenti | `UpdatesPage.xaml.cs:263-271`, `App.xaml.cs:319-328` |

Nota sull'host dei plugin: la versione C# non lancia `InfoPanel.Plugins.Host.exe` ma **sé stessa**, con `--plugin-host --pipe "…" --plugin "…"` (`InfoPanel/Monitors/PluginHostConnection.cs:82`, `:603-606`; `InfoPanel/Program.cs:17-49`). L'eseguibile separato accetta gli stessi `--pipe` e `--plugin` (`InfoPanel.Plugins.Host/Program.cs:8-17`) e scrive lo stesso file di log.

Altre cartelle:

- `%ProgramData%\InfoPanel\plugins`: plugin aggiunti dall'utente (`FileUtil.cs:20-23`).
- `plugins` relativo alla cartella corrente: plugin inclusi (`FileUtil.cs:15-18`). Funziona perché all'avvio la cartella corrente viene spostata su quella dell'eseguibile (`App.xaml.cs:310-315`).

`{guid}` è nel formato con trattini, minuscolo, senza graffe: è `Guid.ToString()` (`SharedModel.cs:996`, dato di prova `[LX]tests/InfoPanel.Core.Tests/TestData/profiles.xml`).

L'eseguibile chiede i privilegi di amministratore (`InfoPanel/Resources/app.manifest:10`).

### 3.2 Regole del formato XML

Ricavate dal codice e dai tre file di prova del port Linux, che sono file reali della v1 **per Linux**, catturati da `~/.local/share/InfoPanel` (`[LX]tests/InfoPanel.Core.Tests/GoldenFileTests.cs:8-13`; contengono infatti `usbdev3.9` e `Hwmon`). Nessun file scritto da Windows è presente nel repo.

| Aspetto | `settings.xml` | `profiles.xml`, `profiles\*.xml` | Come si sa |
|---|---|---|---|
| Codifica | UTF-8 **senza** BOM | UTF-8 **con** BOM (`EF BB BF`) | primi byte dei file di prova; `ConfigModel.cs:604-605` serializza su stream, `ConfigModel.cs:918` e `SharedModel.cs:1000` usano `Encoding.UTF8` |
| Dichiarazione | `<?xml version="1.0" encoding="utf-8"?>` | idem | file di prova |
| Rientro | 2 spazi | 2 spazi (`Indent = true`) | file di prova |
| Fine file | nessun a capo finale | nessun a capo finale | ultimi byte dei file di prova |
| Radice | `<Settings xmlns:xsi=… xmlns:xsd=…>` | `<ArrayOfProfile …>` / `<ArrayOfDisplayItem …>` | file di prova |

Nell'archivio `.infopanel` il file `Profile.xml` contiene **un solo** profilo, serializzato come `Profile` e non come lista (`SharedModel.cs:1256-1259`): la radice è `<Profile …>` (dedotto), con BOM come gli altri file scritti con `Encoding.UTF8`.

Regole di valore:

- booleani `true`/`false`; enum col nome del membro (`TrofeoVision916`, `RotateNone`); decimali col punto (`1.33`); stringa vuota come elemento vuoto (`<FontStyle />`); lista vuota come elemento vuoto (`<TuringPanelDevices />`) — tutti visibili nei file di prova.
- proprietà di sola lettura non scritte: `DevicePort`, `ModelInfo`, `DisplayWidth` di `ThermalrightPanelDevice` (`ThermalrightPanelDevice.cs:40`, `:80`, `:120-122`) mancano nel file di prova. Le collezioni di sola lettura (`Settings.cs:65`) invece ci sono.
- riferimenti `null` omessi: `TargetWindow` e `TriggerProcessNames` (`Profile.cs:233`, `:263`) mancano nel file di prova.
- **ordine degli elementi**: prima le proprietà scritte a mano nel sorgente, poi quelle generate da `[ObservableProperty]`, ciascun gruppo nell'ordine di dichiarazione. Si vede in `settings.xml` (le liste dei dispositivi precedono `UiWidth`) e in `profiles.xml` (`IsSelected`, `ShowFps`, `OpenGL`, `FontScale` stanno in fondo, benché dichiarati prima).
- **`IsSelected` viene scritto nel profilo**, nonostante `[XmlIgnore]`: l'attributo è sul campo privato e non passa alla proprietà generata (`Profile.cs:56-58`); il file di prova contiene `<IsSelected>false</IsSelected>`. I dispositivi usano invece `[property: XmlIgnore]` e lì `Id` e `RuntimeProperties` sono davvero esclusi (`BeadaPanelDevice.cs:46-52`).
- elementi sconosciuti: ignorati in lettura da entrambe le versioni (dichiarato in `[LX]README.md`, sezione «Windows interoperability»). Al primo salvataggio però spariscono.
- valore di enum sconosciuto: manda in errore **tutto il file** (dedotto; il port Linux ha dovuto aggiungere i nomi `Libre` e `HwInfo` proprio per caricare i file Windows, `GoldenFileTests.cs:124`, `:158-191`). Nomi che solo il port Linux conosce e che quindi la versione C# per Windows non saprebbe leggere: `VmaxPanelModel` `ValkyrieV360` e `ValkyrieMc360` (`[LX]src/InfoPanel.Core/VmaxPanel/VmaxPanelModel.cs:7-8`), `ThermaltakePanelModel` `AsrockSteelLegend360LCD` (`[LX]src/InfoPanel.Core/ThermaltakePanel/ThermaltakePanelModel.cs:8`), `SensorType` `Hwmon`. `TuringPanelModel` `REV_13INCH_USB` (`[LX]src/InfoPanel.Core/TuringPanel/TuringPanelModel.cs:28`) è innocuo, perché lì il modello è una stringa.

**Ordine completo di `settings.xml`** da rispettare in scrittura (regola sopra applicata a `Settings.cs:12-192`; dedotto per gli elementi assenti dal file di prova):

1. liste: `BeadaPanelDevices`, `TuringPanelDevices`, `LianLiPanelDevices`, `ThermalrightPanelDevices`, `ThermaltakePanelDevices`, `JlPanelDevices`, `JonsboPanelDevices`, `VmaxPanelDevices`, `HotkeyBindings`;
2. `UiWidth`, `UiHeight`, `UiScale`, `AppTheme`, `IsPaneOpen`, `AutoStart`, `AutoStartDelay`, `StartMinimized`, `MinimizeToTray`, `CloseToMinimize`, `SelectedItemColor`, `ShowGridLines`, `GridLinesSpacing`, `GridLinesColor`, `LibreHardwareMonitor`, `LibreHardwareMonitorStorage`, `LibreHardwareMonitorStorageInterval`;
3. `BeadaPanelMultiDeviceMode`, `TuringPanelMultiDeviceMode`, `LianLiPanelMultiDeviceMode`, `ThermalrightPanelMultiDeviceMode`, `ThermaltakePanelMultiDeviceMode`, `JlPanelMultiDeviceMode`, `JonsboPanelMultiDeviceMode`, `VmaxPanelMultiDeviceMode`;
4. `StopwatchHotkeyStartModifiers`, `StopwatchHotkeyStartKey`, `StopwatchHotkeyStopModifiers`, `StopwatchHotkeyStopKey`, `StopwatchHotkeyResetModifiers`, `StopwatchHotkeyResetKey`;
5. `WebServer`, `WebServerListenIp`, `WebServerListenPort`, `WebServerRefreshRate`, `TargetFrameRate`, `TargetGraphUpdateRate`, `Version`, `AutosaveEnabled`, `AutosaveIdleSeconds`, `ProgramSpecificPanelsEnabled`, `HideOtherProfilesWhenProgramSpecificShown`.

### 3.3 Schema di `settings.xml`

Colonna «Righe»: `Settings.cs`. «Carica»: se `LoadSettings` ricopia il valore (`ConfigModel.cs:694-822`).

#### Interfaccia e avvio

| Elemento | Tipo | Predefinito | Riga | Carica | A cosa serve |
|---|---|---|---|---|---|
| `UiWidth` | float | 1300 | 13 | sì | larghezza della finestra; aggiornata solo in stato normale (`MainWindow.xaml.cs:150-160`) |
| `UiHeight` | float | 900 | 16 | sì | altezza |
| `UiScale` | float | 1.0 | 19 | sì | scala: 0.8, 0.9, 1.0, 1.1, 1.2 (`SettingsViewModel.cs:25-31`) |
| `AppTheme` | int | 1 | 22 | sì | 0 chiaro, 1 scuro; ogni altro valore è trattato come chiaro (`MainWindow.xaml.cs:58-62`) |
| `IsPaneOpen` | bool | true | 25 | sì | menu laterale aperto (`MainWindow.xaml:55`) |
| `AutoStart` | bool | false | 28 | sì | avvio al login |
| `AutoStartDelay` | int | 5 | 31 | sì | ritardo in secondi; minimo 0 nell'interfaccia (`SettingsPage.xaml:139`) |
| `StartMinimized` | bool | false | 34 | sì | parte ridotto a icona (`MainWindow.xaml.cs:177-180`) |
| `MinimizeToTray` | bool | true | 37 | sì | ridotto a icona = nascosto nella barra (`MainWindow.xaml.cs:100-103`) |
| `CloseToMinimize` | bool | false | 40 | sì | la X riduce invece di chiudere (`MainWindow.xaml.cs:313-318`) |

`UiWidth` e `UiHeight` si aggiornano solo se la nuova misura è almeno `MinWidth` x `MinHeight` (`MainWindow.xaml.cs:155`): 900x800 all'apertura (`MainWindow.xaml:16-17`), 900x600 dopo il primo disegno (`MainWindow.xaml.cs:206-207`). **L'altezza salvata di fatto non viene ripristinata**: il costruttore imposta `Height` all'80% dello schermo principale quando supera il minimo (`:86-91`), sopra il valore letto dal file (`MainWindow.xaml:15`), e il ridimensionamento la riscrive poi nelle impostazioni. In Rust conviene usare il valore salvato e limitarlo allo schermo.

#### Editor

| Elemento | Tipo | Predefinito | Riga | Carica | A cosa serve |
|---|---|---|---|---|---|
| `SelectedItemColor` | string `#AARRGGBB` | `#FF00FF00` | 43 | sì | colore del riquadro di selezione (`PanelDraw.cs:74`) |
| `ShowGridLines` | bool | true | 46 | sì | griglia; appare solo con elementi selezionati (`PanelDraw.cs:50-52`) |
| `GridLinesSpacing` | float | 20 | 49 | sì | passo in pixel; minimo 5 (`SettingsPage.xaml:390`) |
| `GridLinesColor` | string | `#1A808080` | 52 | sì | colore della griglia |
| `AutosaveEnabled` | bool | false | 182 | sì | copia automatica |
| `AutosaveIdleSeconds` | int | 3 | 186 | sì, limitato 1..60 (`ConfigModel.cs:721`) | attesa prima della copia |

#### Sensori

| Elemento | Tipo | Predefinito | Riga | Carica | A cosa serve |
|---|---|---|---|---|---|
| `LibreHardwareMonitor` | bool | true | 55 | sì | avvia LibreHardwareMonitor (`App.xaml.cs:382-386`) |
| `LibreHardwareMonitorStorage` | bool | true | 58 | sì | legge anche i dischi |
| `LibreHardwareMonitorStorageInterval` | int | 30 | 61 | sì | secondi fra due letture dei dischi; 1..300 (`SettingsPage.xaml:591-593`) |

#### Disegno e server web

| Elemento | Tipo | Predefinito | Riga | Carica | A cosa serve |
|---|---|---|---|---|---|
| `WebServer` | bool | false | 161 | sì | accende il server |
| `WebServerListenIp` | string | `127.0.0.1` | 164 | sì | indirizzo |
| `WebServerListenPort` | int | 80 | 167 | sì | porta; scelta fra 80, 81, 2020, 8000, 8008, 8080, 8081, 8088, 10000, 10001 (`SettingsPage.xaml.cs:54-63`) |
| `WebServerRefreshRate` | int | 66 | 170 | sì | ms fra due aggiornamenti: 16, 33, 50, 66, 100, 200, 300, 500, 1000 (`SettingsPage.xaml.cs:65-73`) |
| `TargetFrameRate` | int | 15 | 173 | sì | fotogrammi al secondo degli overlay, 1..60 (`SettingsPage.xaml:646-647`, `DisplayWindow.xaml.cs:130`) |
| `TargetGraphUpdateRate` | int | 1000 | 176 | sì | ms fra due punti dei grafici, 100..3000 (`SettingsPage.xaml:680-681`, `GraphDraw.cs:133`) |

#### Profili legati al programma in primo piano

| Elemento | Tipo | Predefinito | Riga | Carica | A cosa serve |
|---|---|---|---|---|---|
| `ProgramSpecificPanelsEnabled` | bool | false | 189 | sì | attiva `ForegroundAppMonitor` |
| `HideOtherProfilesWhenProgramSpecificShown` | bool | true | 192 | sì | nasconde gli altri profili quando ne scatta uno (`ForegroundAppMonitor.cs:106-125`) |

#### Dispositivi

| Elemento lista | Elemento figlio | Interruttore (tutti `false`) | Righe |
|---|---|---|---|
| `BeadaPanelDevices` | `BeadaPanelDevice` | `BeadaPanelMultiDeviceMode` | 65, 68 |
| `TuringPanelDevices` | `TuringPanelDevice` | `TuringPanelMultiDeviceMode` | 72, 75 |
| `LianLiPanelDevices` | `LianLiPanelDevice` | `LianLiPanelMultiDeviceMode` | 79, 82 |
| `ThermalrightPanelDevices` | `ThermalrightPanelDevice` | `ThermalrightPanelMultiDeviceMode` | 86, 92 |
| `ThermaltakePanelDevices` | `ThermaltakePanelDevice` | `ThermaltakePanelMultiDeviceMode` | 96, 102 |
| `JlPanelDevices` | `JlPanelDevice` | `JlPanelMultiDeviceMode` | 106, 112 |
| `JonsboPanelDevices` | `JonsboPanelDevice` | `JonsboPanelMultiDeviceMode` | 116, 122 |
| `VmaxPanelDevices` | `VmaxPanelDevice` | `VmaxPanelMultiDeviceMode` | 126, 132 |

Il nome dell'elemento figlio è verificato su file solo per Thermalright; per gli altri è il nome del tipo (dedotto).

#### Tasti rapidi

| Elemento | Tipo | Predefinito | Riga | Carica |
|---|---|---|---|---|
| `HotkeyBindings` → `HotkeyBinding` | lista | vuota | 136 | sì |
| `StopwatchHotkeyStartModifiers`, `StopwatchHotkeyStartKey` | `ModifierKeys`, `Key` (WPF) | `None` | 143, 146 | **no** |
| `StopwatchHotkeyStopModifiers`, `StopwatchHotkeyStopKey` | idem | `None` | 149, 152 | **no** |
| `StopwatchHotkeyResetModifiers`, `StopwatchHotkeyResetKey` | idem | `None` | 155, 158 | **no** |

**Difetto del programma attuale.** I sei campi del cronometro vengono scritti nel file ma `LoadSettings` non li ricopia mai (`ConfigModel.cs:694-822`; `rg StopwatchHotkey InfoPanel -g '*.cs'` non trova `ConfigModel.cs`). A ogni riavvio tornano a `None` e il primo salvataggio li cancella dal file. In Rust vanno caricati.

#### Versione

`Version`, int, predefinito **114** (`Settings.cs:179`); quella corrente è **131** (`ConfigModel.cs:42`). Un file nuovo nasce quindi come 114 e attraversa le migrazioni.

#### Campi di `HotkeyBinding`

| Elemento | Tipo | Predefinito | Riga in `HotkeyBinding.cs` |
|---|---|---|---|
| `ModifierKeys` | flag `None`, `Alt`, `Control`, `Shift`, `Windows` (nomi usati in `:49-52`) | `None` | 13 |
| `Key` | enum `System.Windows.Input.Key` | `None` | 16 |
| `DeviceType` | `Beada`, `Turing`, `LianLi`, `Thermalright`, `Vmax` (`:19`, `:75-103`) | vuoto | 22 |
| `DeviceId` | string | vuoto | 28 |
| `DeviceLocation` | string | vuoto | 34 |
| `ProfileGuid` | Guid | tutto zero | 40 |

`HotkeyDisplayText`, `ProfileDisplayName` e `DeviceDisplayName` non si salvano (`:42`, `:58`, `:68`). Il testo mostrato unisce con `+` nell'ordine Ctrl, Alt, Shift, Win, tasto; senza tasto è `(not set)` (`:47-54`). Il separatore dei flag nel file è il dubbio D1 della sezione 8.

`Settings` non ascolta i cambiamenti di `HotkeyBindings` (il costruttore registra solo le otto liste di dispositivi, `Settings.cs:194-204`): chi modifica i tasti rapidi chiama il salvataggio a mano (`UsbPanelsPage.xaml.cs:421`, `:493`).

Regole che l'interfaccia e il servizio applicano ai tasti rapidi:

- tasto e almeno un modificatore obbligatori, combinazioni doppie rifiutate (`UsbPanelsPage.xaml.cs:360-391`); in registrazione i legami senza modificatore letti dal file sono saltati (`GlobalHotkeyService.cs:175-182`);
- si possono scegliere solo pannelli Beada, Turing, LianLi e Thermalright: `Vmax` è gestito dal servizio (`GlobalHotkeyService.cs:310-320`) ma l'elenco non lo offre (`UsbPanelsPage.xaml.cs:291-325`); Thermaltake, Jl e Jonsbo non sono gestiti in nessuno dei due punti;
- `DeviceLocation` resta vuota per Turing e LianLi (`UsbPanelsPage.xaml.cs:309`, `:315`) e, benché salvata per gli altri, **non viene usata**: alla pressione conta solo `DeviceId`, confronto esatto, primo dispositivo trovato (`GlobalHotkeyService.cs:260-321`). Due pannelli con lo stesso id non si distinguono;
- la pressione cambia `ProfileGuid` del dispositivo, quindi il cambio finisce in `settings.xml` ed è permanente; se il profilo non esiste più, registra un avviso e non fa nulla (`:253-258`).

### 3.4 Schema dei dispositivi

Campi comuni, nell'ordine del file: `DeviceId`, `DeviceLocation`, `Model`, `Enabled`, `ProfileGuid`, `Rotation`, `Brightness`, poi quelli propri della famiglia. `Enabled` nasce `false`, `ProfileGuid` nasce a zero, `DeviceId` e `DeviceLocation` vuoti in tutti gli otto tipi.

`Rotation` è `LCD_ROTATION`: `RotateNone`=0, `Rotate90FlipNone`=1, `Rotate180FlipNone`=2, `Rotate270FlipNone`=3 (`InfoPanel/ViewModels/UsbPanelsViewModel.cs:15-25`).

| Famiglia | `Model`: tipo e predefinito | `Rotation` | `Brightness` | `TargetFrameRate` | `JpegQuality` | Altri campi | Righe nel file |
|---|---|---|---|---|---|---|---|
| Beada | string, vuota | `RotateNone` | 100 | assente | assente | — | 18, 21, 24, 34, 37, 40, 43 |
| Turing | string, vuota | `RotateNone` | 100 | 30 | 90 | — | 17, 20, 23, 50, 53, 56, 59, 62, 65 |
| LianLi | enum, `UniversalScreen88Inch` | `RotateNone` | 100 | 30 | 90 | — | 15, 18, 21, 40, 43, 46, 49, 52, 55 |
| Thermalright | enum, `WonderVision360` | `RotateNone` | 100 | 15 | 95 | `DisplayMask` (`None`, `RoundedLeft`, `RoundedAll`), `FlickerFix` bool false | 17, 20, 23, 43, 46, 49, 52, 55, 58, 61, 64 |
| Thermaltake | enum, `ToughLiquid6Inch` | `RotateNone` | 100 | 15 | 85 | — | 16, 19, 22, 39, 42, 45, 48, 51, 54 |
| Jl | enum, `ChillArc360` | `RotateNone` | 100 | 15 | 80 | — | 16, 19, 22, 32, 35, 38, 41, 44, 47 |
| Jonsbo | enum, `DS916` | **`Rotate90FlipNone`** | 100 | 15 | 80 | — | 15, 18, 21, 31, 34, 39, 42, 45, 48 |
| Vmax | enum, `Vmax46Inch` | `RotateNone` | **99**, limitata 0..99 (`:42-47`) | **1**, limitata 1..30 (`:55-60`) | 85 | `ScreenSwitch` bool true, scritto fra `Brightness` e `TargetFrameRate` | 15, 18, 21, 31, 34, 37, 40, 50, 53, 63 |

I valori della tabella sono quelli del costruttore, cioè quelli da usare quando **manca l'elemento nel file**. Alla scoperta di un pannello nuovo due famiglie ricevono invece un `TargetFrameRate` diverso, preso dal modello:

| Famiglia | `TargetFrameRate` di un pannello appena scoperto | Riferimento |
|---|---|---|
| Jl | `ChillArc360` 30, `StripDisplay` 60; 30 se il modello è ignoto | `UsbPanelsPage.xaml.cs:744`, `InfoPanel/JlPanel/JlPanelModelDatabase.cs:37`, `:48` |
| Jonsbo | `DS916` 25, `DS339` 15; 25 se il modello è ignoto | `UsbPanelsPage.xaml.cs:828`, `InfoPanel/JonsboPanel/JonsboPanelModelDatabase.cs:40`, `:55` |

Per Beada, Thermalright, Thermaltake e Vmax la scoperta non imposta il campo e resta il valore del costruttore (`UsbPanelsPage.xaml.cs:99-109`, `:514-520`, `:657-663`, `:907-913`). Per Turing e LianLi si aggiunge l'oggetto costruito dalla funzione di scoperta (`:178-179`, `:224-225`).

`BeadaPanelDevice.Model` contiene il nome dell'enum `BeadaPanelModel` (`UsbPanelsPage.xaml.cs:103`), quello Turing il nome di `TuringPanelModel` (`TuringPanelDevice.cs:29`). Un modello Turing sconosciuto non rompe il file: diventa «Unknown Model» (`:34`).

Valori degli enum salvati (nomi da conservare identici):

- `TuringPanelModel` (`InfoPanel/TuringPanel/TuringPanelModel.cs:6-23`): `TURING_3_5`, `XUANFANG_3_5`, `REV_2INCH`, `REV_5INCH`, `REV_8INCH`, `REV_88INCH_USB`, `REV_8INCH_USB`, `REV_92INCH_USB`, `REV_46INCH_USB`, `REV_5INCH_USB`, `REV_16INCH_USB`, `REV_21INCH_USB`.
- `BeadaPanelModel` (`InfoPanel/BeadaPanel/BeadaPanelModelType.cs:11-32`): `Model5`, `Model7`, `Model6`, `Model3`, `Model4`, `Model5C`, `Model5T`, `Model7C`, `Model3C`, `Model4C`, `Model6C`, `Model6S`, `Model2`, `Model2W`, `Model7S`, `Model5S`, `Model8`, `Model11`, `Model9`, `ModelY`, `ModelX`, `ModelZ`.
- `LianLiPanelModel` (`InfoPanel/LianLiPanel/LianLiPanelModel.cs:5-8`): `UniversalScreen88Inch`, `UniversalScreen92Inch`, `HydroShiftIIOledCurve`, `HydroShiftIILcd`.
- `ThermaltakePanelModel` (`InfoPanel/ThermaltakePanel/ThermaltakePanelModel.cs:5-7`): `Unknown`, `ToughLiquid6Inch`, `AsrockPhantomGaming360LCD`.
- `JlPanelModel` (`InfoPanel/JlPanel/JlPanelModel.cs:5-7`): `Unknown`, `ChillArc360`, `StripDisplay`.
- `JonsboPanelModel` (`InfoPanel/JonsboPanel/JonsboPanelModel.cs:5-7`): `Unknown`, `DS916`, `DS339`.
- `VmaxPanelModel` (`InfoPanel/VmaxPanel/VmaxPanelModel.cs:5-6`): `Unknown`, `Vmax46Inch`.
- `ThermalrightPanelModel` (`InfoPanel/ThermalrightPanel/ThermalrightPanelModel.cs:5-124`; oltre ai nomi qui sotto accetta `TrofeoVision686`, **vecchio nome** di `TrofeoVision`, riga 124: un file vecchio può contenerlo e va letto come `TrofeoVision`): `Unknown`, `PeerlessVision360`, `WonderVision360`, `WonderVision360V2`, `RainbowVision360`, `LevitaVision360`, `TLM10Vision`, `TrofeoVision`, `TrofeoVision916`, `TrofeoVision916V2`, `TrofeoVision113`, `TrofeoVision916LY1`, `FrozenWarframe`, `FrozenWarframeLM26`, `TrofeoVision320`, `TrofeoVision1600x720`, `TrofeoVision960x540`, `TrofeoVision800x480`, `AssassinSpirit120Vision`, `FrozenWarframe49`, `AS120Vision`, `AS120VisionB`, `BA120Vision`, `BA120VisionB`, `LC5`, `EliteVision1920`, `FrozenWarframePro`, `EliteVisionHid`, `ChiZhuVision320x320`, `EliteVision360`, `EliteVisionScsi`, `ThermalrightScsi`, `WinbondScsi`, `AliVision320x240`, `AliVision320x320`, `CoreVision`, `HyperVision`, `RP130Vision`, `LM16SE`, `LF10V`, `LM19SE`, `PhantomSpirit120Vision`, `GrandVisionBulk`, `MjolnirVision`, `FrozenWarframeUltra`, `FrozenVisionV2`, `StreamVision`, `MjolnirVisionPro`, `LC2JD`, `LF19`, `LD8`, `LC3`, `LF16`, `LF18`, `LD6`, `CZ2`, `LF17`, `PC1`, `LC9`, `LC7`, `LC8`, `LM24`, `LM24B`, `LM22`, `LM27`, `LM30`, `LF14`, `LD7`, `LD10`, `LD9`.

#### Come si riconosce un dispositivo già configurato

| Famiglia | Regola, in ordine | Riferimento |
|---|---|---|
| Beada | 1) `DeviceId` salvato finisce col numero di serie; 2) id+posizione+modello; 3) id+porta+modello; 4) id+porta; 5) id+posizione; 6) solo id | `BeadaPanelDevice.cs:59-108` |
| Thermalright | id+posizione+modello; id+porta+modello; id+porta; id+posizione; solo id, ma **non** se l'id inizia con `HID\` | `ThermalrightPanelDevice.cs:129-173` |
| Thermaltake | id+posizione+modello; id+porta+modello; id+porta; id+posizione | `ThermaltakePanelDevice.cs:76-94` |
| Jl, Jonsbo | id+posizione+modello; id+modello (la porta COM può cambiare) | `JlPanelDevice.cs:69-77`, `JonsboPanelDevice.cs:70-78` |
| Turing, LianLi | solo id, senza distinguere maiuscole, id non vuoto | `TuringPanelDevice.cs:81-90`, `LianLiPanelDevice.cs:70-79` |
| Vmax | id (senza maiuscole) e modello, e posizione uguale oppure posizione salvata vuota | `VmaxPanelDevice.cs:84-89` |

«Porta» è la parte di `DeviceLocation` prima del primo punto (`BeadaPanelDevice.cs:31`).

Trappola nella regola Beada: il confronto 2 e 3 scrive `Model.Equals(panelInfo.Model)`, cioè una stringa contro un enum: in C# è sempre falso (dedotto dai tipi: `Model` è `string` in `BeadaPanelDevice.cs:24`, l’altro è `BeadaPanelModel` in `InfoPanel/BeadaPanel/BeadaPanelInfo.cs:20`). In pratica valgono solo le regole 1, 4, 5 e 6.

**La priorità vale dentro un singolo dispositivo, non fra dispositivi.** Chi cerca usa `FirstOrDefault(d => d.IsMatching(…))` (`UsbPanelsPage.xaml.cs:90`, `:174`, `:220`, `:509`, `:652`, `:733`, `:817`, `:902`): vince il primo dell'elenco che soddisfa **una qualunque** regola, anche la più debole, pur se un altro più avanti coincide per posizione. Per esempio due Beada con lo stesso id e senza numero di serie finiscono entrambi sul primo salvato. Le regole ordinate servono solo a scegliere il testo del log. In Rust conviene cercare prima la regola forte su tutto l'elenco, poi la successiva, segnando i dispositivi già abbinati. Tutti i confronti distinguono le maiuscole, salvo Turing, LianLi e Vmax.

Un dispositivo scoperto per la prima volta riceve il GUID del **primo** profilo dell'elenco (`UsbPanelsPage.xaml.cs:104`, `:178`, `:224`, `:519`, `:662`, `:743`, `:827`, `:912`) e nasce spento. Se è già noto si aggiorna la posizione (`:94`, `:185`, `:230`, `:533`, `:675`, `:759`, `:843`, `:925`); solo per LianLi si aggiorna anche `Model` (`:231`).

**Il driver Thermalright riscrive `Model` da solo** quando il pannello si identifica (`InfoPanel/Services/ThermalrightPanelDeviceTask.cs:781`, `:796`, `:811`, `:1076`, `:1097`, `:1526`, `:1533`, `:1681`), e il nuovo valore finisce in `settings.xml`. Per questo il modello salvato può differire da quello dedotto da VID/PID alla scoperta, e servono le regole senza modello.

#### Stato vivo, non salvato

Ogni dispositivo ha `Id` (GUID nuovo a ogni avvio) e `RuntimeProperties`: `IsRunning`, `FrameRate`, `FrameTime`, `ErrorMessage`, più `Name` in sei famiglie su otto. Turing e LianLi **non** hanno `RuntimeProperties.Name` (`TuringPanelDevice.cs:151-164`, `LianLiPanelDevice.cs:123-136`): il loro `Name` sta sul dispositivo ed è calcolato dal modello (`TuringPanelDevice.cs:25-35`, `LianLiPanelDevice.cs:31`). Beada ha anche `PanelInfo`, da cui calcola `Name` («Device not detected» finché manca, `BeadaPanelDevice.cs:179-190`), Thermalright anche `SerialNumber`, `DeviceFlags`, `DeviceInfo` (`BeadaPanelDevice.cs:174-211`, `ThermalrightPanelDevice.cs:234-259`). `UpdateRuntimeProperties` applica subito i cambi di stato e gli errori, e limita fotogrammi e tempi a una volta al secondo (`BeadaPanelDevice.cs:111-133`); l'aggiornamento avviene sul thread dell'interfaccia.

### 3.5 Schema di `profiles.xml` (e di `Profile.xml` nell'archivio)

Ordine degli elementi come nel file di prova; `TargetWindow` e `TriggerProcessNames`, assenti lì, vanno collocati nella posizione della loro dichiarazione (dedotto).

| Elemento | Tipo | Predefinito | Riga in `Profile.cs` | A cosa serve |
|---|---|---|---|---|
| `Guid` | Guid | nuovo | 41 | identità; dà il nome ai file |
| `Name` | string | `Profile` | 51 | nome |
| `Width` | int | 600 | 69 | larghezza in pixel; valori ≤ 0 ignorati (`:76-79`) |
| `Height` | int | 400 | 84 | altezza; idem (`:90-93`) |
| `Drag` | bool | true | 101 | la finestra si può trascinare (`DisplayWindow.xaml.cs:904`) |
| `BackgroundColor` | string | `#FFFFFFFF` | 111 | sfondo; `null` ignorato, `#` aggiunto se manca (`:117-125`) |
| `Active` | bool | true | 131 | overlay visibile |
| `Topmost` | bool | false | 147 | sempre in primo piano |
| `Font` | string | **primo carattere installato nel sistema** | 155 | carattere dei nuovi elementi |
| `FontSize` | int | 26 | 169 | dimensione; ≤ 0 ignorato |
| `Color` | string | `#FF000000` | 183 | colore dei nuovi elementi; stesse regole di `BackgroundColor` |
| `WindowX` | int | 0 | 212 | scostamento dal bordo sinistro dello schermo scelto |
| `WindowY` | int | 0 | 222 | scostamento dall'alto |
| `TargetWindow` | oggetto o assente | assente | 233 | schermo su cui stare |
| `Resize` | bool | true | 244 | la finestra si può ridimensionare |
| `StrictWindowMatching` | bool | false | 254 | se lo schermo giusto manca, la finestra si nasconde |
| `TriggerProcessNames` | string o assente | assente | 263 | nomi di processi separati da virgola |
| `IsSelected` | bool | false | 58 | rumore dell'interfaccia, finisce nel file per errore; va scritto e ignorato |
| `ShowFps` | bool | false | 99 | mostra i fotogrammi al secondo |
| `OpenGL` | bool | false | 142 | finestra accelerata |
| `FontScale` | float | 1.33 | 145 | fattore sulle dimensioni dei caratteri |

`TargetWindow` contiene `X`, `Y`, `Width`, `Height` (int) e `DeviceName` (string, assente se null) (`Profile.cs:10-25`); `Name` è calcolato e non si salva (`:17-23`).

Scelta dello schermo (`DisplayWindow.xaml.cs:838-872`): 1) stesso `DeviceName`, larghezza e altezza; se non `StrictWindowMatching`: 2) stesso `DeviceName`; 3) stesse dimensioni; 4) primo schermo. La posizione finale è l'angolo dello schermo più `WindowX`/`WindowY`, in pixel fisici. Con abbinamento stretto e schermo assente la finestra si nasconde. Casi particolari:

- `StrictWindowMatching` acceso con `TargetWindow` assente nasconde **sempre** la finestra: nessuno schermo può corrispondere (`:843-871`);
- `X` e `Y` di `TargetWindow` non entrano nella scelta: due schermi uguali si distinguono solo per `DeviceName`;
- il calcolo si ripete quando cambiano gli schermi (`DisplayWindow.xaml.cs:583-594`), ma quel ramo sposta la finestra senza chiamare `Show`: se era stata nascosta, resta nascosta anche quando lo schermo ritorna (dedotto da `:859-871`; `rg` non trova `Show()` in `DisplayWindow.xaml.cs`). In Rust va fatta ricomparire.

Nomi dei processi (`ForegroundAppMonitor.cs:74-96`): separati da virgola, spazi tolti, `.exe` finale tolto, confronto senza maiuscole.

### 3.6 File degli elementi `profiles\{guid}.xml`

- Radice `ArrayOfDisplayItem`, figli `<DisplayItem xsi:type="…">`.
- Tipi registrati, 15 (`SharedModel.cs:999`, ripetuti in `:1063` e `UndoManager.cs:28-34`): `GroupDisplayItem`, `BarDisplayItem`, `GraphDisplayItem`, `DonutDisplayItem`, `TableSensorDisplayItem`, `SensorDisplayItem`, `ClockDisplayItem`, `CalendarDisplayItem`, `TextDisplayItem`, `SensorImageDisplayItem`, `ImageDisplayItem`, `HttpImageDisplayItem`, `GaugeDisplayItem`, `ShapeDisplayItem`, `GuideDisplayItem`.
- Campi comuni, nell'ordine del file di prova: `Name`, `Hidden`, `X`, `Y`, `IsLocked`, `Rotation` (`DisplayItem.cs:23-142`). Predefiniti: `Name` «DisplayItem» (`:113`), `Hidden` false (`:98`), `X` e `Y` 100 (`:122`, `:131`), `IsLocked` false (`:23`), `Rotation` 0 (`:142`). Esclusi `Guid`, `Profile`, `ProfileGuid`, `Selected`, `MouseOffset` (`:13-44`).
- `GroupDisplayItem`: `DisplayItems` (lista annidata), `DisplayItemsCount`, `IsExpanded` predefinito true (`GroupDisplayItem.cs:13-26`).
- Dopo la lettura ogni elemento riceve il profilo con `SetProfile` (`SharedModel.cs:1069-1070`); i gruppi lo passano ai figli (`GroupDisplayItem.cs:84-92`), gli indicatori alle proprie immagini (`GaugeDisplayItem.cs:391-400`). Senza questo passo i percorsi relativi delle risorse non si risolvono.
- `SensorType` su Windows ha solo `HwInfo`, `Libre`, `Plugin` (`InfoPanel/Enums/SensorType.cs:5-7`); Linux aggiunge `Hwmon`=3 (`[LX]src/InfoPanel.Core/Enums/SensorType.cs:13`).

### 3.7 Caricamento delle impostazioni e migrazioni

Sequenza del costruttore di `ConfigModel` (`:246-271`):

1. `Settings` nuovo con i predefiniti (versione 114).
2. `LoadSettings()` (`:652-839`): prova `settings.xml`; se non si legge prova `settings.xml.bak` e, se buono, lo ricopia sul principale (`:662-681`). Poi rilegge il file scelto e copia i valori **campo per campo** nell'oggetto vivo (`:694-822`). Se la lettura riesce, lancia in sottofondo `ValidateStartupAsync` (`:826`).
3. Durante la copia: i dispositivi Turing il cui id contiene VID/PID di un pannello Lian Li diventano `LianLiPanelDevice` (`:739-760`). Riconoscimento con l'espressione `VID_([0-9A-Fa-f]{4})&PID_([0-9A-Fa-f]{4})` (`LianLiPanelModelDatabase.cs:79`); VID 0x1CBE, PID 0xA088, 0xA092, 0xA068, 0xA034 (`:9`, `:20`, `:29`, `:38`, `:47`). I `LianLiPanelDevices` già presenti si aggiungono solo se l'id non c'è già (`ConfigModel.cs:764-770`). Due lacune della migrazione Windows: `LianLiPanelMultiDeviceMode` resta quello del file (`:762`), quindi il pannello spostato **resta spento** finché l'utente non accende la famiglia; i tasti rapidi con `DeviceType` `Turing` non diventano `LianLi` e smettono di trovare il pannello. Il port Linux fa entrambe le cose (`[LX]src/InfoPanel.App/AppHost.cs:66-76`), ma non copia `JpegQuality` (`:53-63`), che Windows invece copia (`ConfigModel.cs:754`). In Rust: unire i due comportamenti.
4. Migrazioni:
   - versione **114** → `Upgrade_File_Structure_From_1_1_4` (`:1030-1082`): per ogni file in `profiles\` copia in `assets\{guid}\` le immagini con percorso assoluto, mette `FilePath` = nome del file e `RelativePath` = true, riscrive il file; poi versione 115 e salvataggio immediato.
   - versione **< 131** → `Upgrade_File_Structure_For_1_3_1` (`:1015-1029`): nei Turing con `Model` `REV_8INCH_USB` e id che inizia con `USB\VID_1CBE&PID_0088\` il modello diventa `REV_88INCH_USB`; il secondo ramo riassegna `REV_46INCH_USB` a sé stesso e non cambia nulla. Poi versione 131 e salvataggio immediato.
   - una versione **maggiore di 131** non viene toccata né segnalata (`:251-267`).
5. Solo dopo si agganciano i gestori degli eventi (`:269-270`): caricare non provoca salvataggi né avvii di servizi.

`Initialize()` (`:273-282`), chiamato in `App.xaml.cs:346`: carica i profili, ricorda il profilo per lo stato della copia automatica, avvia il timer se la copia è attiva, avvia `ForegroundAppMonitor` se richiesto.

`LoadProfiles()` (`:983-996`): legge `profiles.xml`, riempie l'elenco (ogni profilo aggiunto e attivo apre la sua finestra, `:302-323`), seleziona il primo attivo oppure il primo dell'elenco.

**Punti fragili da non ripetere in Rust**

| Difetto | Conseguenza | Riferimento |
|---|---|---|
| `profiles.xml` illeggibile viene scambiato per «nessun profilo» | `App` crea «Profile 1» e chiama `SaveProfiles`, che **cancella tutti i file di `profiles\` e tutte le cartelle di `assets\`** non legati al nuovo elenco | `ConfigModel.cs:1005-1012`, `App.xaml.cs:349-359`, `ConfigModel.cs:925-963` |
| `profiles.xml` si scrive direttamente sul file, senza temporaneo | un'interruzione a metà produce proprio il caso sopra | `ConfigModel.cs:919-923` |
| file degli elementi illeggibile → elenco vuoto, senza avviso | alla chiusura `CleanupAssets` cancella tutte le immagini del profilo; un salvataggio scrive un file vuoto | `SharedModel.cs:1074-1078`, `FileUtil.cs:113-131` |
| `settings.xml` mancante o rotto con profili moderni | la versione resta 114, parte la migrazione 1.1.4 che registra solo 8 tipi e non ha `try`: un `GroupDisplayItem` fa fallire il costruttore di `ConfigModel` (dedotto) | `ConfigModel.cs:1039-1046` |
| `<ArrayOfProfile />` vuoto | `Profiles[0]` è valutato comunque e solleva un'eccezione | `ConfigModel.cs:994` |
| i `.bak` sono cancellati dopo ogni scrittura riuscita | il ripiego su `.bak` quasi non ha mai nulla da leggere | `ConfigModel.cs:621`, `SharedModel.cs:1006` |

### 3.8 Salvataggi: quando, come, con quali blocchi

| Cosa | Quando | Tecnica |
|---|---|---|
| `settings.xml` | 500 ms dopo l'ultima modifica a una proprietà o a un dispositivo (`ConfigModel.cs:58`, `:551`, `:579-584`); subito dopo una migrazione (`:257`, `:264`); alla chiusura, attesa massima 5 s (`:1143-1169`, chiamato da `App.xaml.cs:253`) | serializza in memoria, scrive `.tmp`, `File.Replace` con `.bak`, cancella `.bak`; la prima volta `File.Move` (`:600-627`) |
| `profiles.xml` | «Save» nel Design, «Save» in Profili, aggiunta, eliminazione, importazione (anche SensorPanel, `SharedModel.SensorPanelImport.cs:405`), interruttore attivo | scrittura diretta, poi pulizia degli orfani (`:905-965`) |
| `profiles\{guid}.xml` | «Save» nel Design e in Profili, profilo nuovo, importazione | `.tmp`, `File.Replace`, cancella `.bak` (`SharedModel.cs:991-1010`) |
| `autosave\profiles\{guid}.xml` | N secondi dopo l'ultima modifica | stessa funzione, altra base (`ConfigModel.cs:884-903`) |

Pulizia degli orfani in `SaveProfiles` (`ConfigModel.cs:925-963`): in `profiles\` cancella ogni file il cui percorso non è `{guid}.xml` di un profilo in elenco (quindi anche `.tmp` e `.bak`); in `assets\` cancella ricorsivamente ogni cartella senza profilo. La cartella `autosave\` non viene ripulita.

`SaveProfiles` scrive **tutti** i profili, quindi rende definitive anche le modifiche non salvate degli altri. Probabilmente parte già aprendo la pagina Profili: la scheda ha `Checked="ToggleSwitch_Checked"` accanto a `IsChecked="{Binding Active}"` (`ProfilePageItemView.xaml:51-55`), e l'evento scatta anche quando è il collegamento ai dati a portare l'interruttore su acceso (dedotto dal comportamento di WPF, vedi D12). In Rust va salvato solo al gesto dell'utente.

Blocchi:

- `_saveLock`: un solo salvataggio delle impostazioni alla volta (`ConfigModel.cs:56`, `:589`).
- `_settingsLock`: protegge serializzazione e caricamento, ma **non** le modifiche fatte dall'interfaccia (`:602`, `:692`).
- `_profilesLock`: elenco dei profili; `SaveProfiles` lo tiene e poi chiama `GetProfilesCopy`, che lo riprende (`:907`, `:915`, `:556`). In C# il blocco è rientrante, in Rust `std::sync::Mutex` no.
- `_validateStartupSemaphore`: un solo aggiornamento dell'avvio automatico alla volta (`:57`, `:372`).

Errore in salvataggio: registra, prova a ripristinare da `.bak`, poi rilancia (`:629-649`). La chiamata ritardata è un delegato asincrono dentro un `Timer` (`:580-581`): l'errore rilanciato lì può chiudere il programma (dedotto; il gestore globale registra soltanto, `App.xaml.cs:214-225`, mentre gli errori sul thread dell'interfaccia vengono assorbiti, `:202-212`). In Rust va solo registrato e riprovato.

### 3.9 Cosa succede quando cambia un'impostazione

`Settings_PropertyChanged` (`ConfigModel.cs:411-552`), poi sempre salvataggio ritardato:

| Proprietà | Azione |
|---|---|
| `AutoStart`, `AutoStartDelay` | aggiorna l'attività pianificata |
| `LibreHardwareMonitor` | ferma sempre; riavvia se attivo |
| `LibreHardwareMonitorStorage`, `…StorageInterval` | se LHM è attivo, riavvio completo |
| `{Turing, LianLi, Beada, Thermalright, Thermaltake, Jl, Jonsbo, Vmax}PanelMultiDeviceMode` | avvia o ferma il servizio della famiglia |
| `WebServer` | avvia o ferma il server |
| `AutosaveEnabled`, `AutosaveIdleSeconds` | ricrea il timer |
| `ProgramSpecificPanelsEnabled` | avvia il controllo del primo piano; se spento, lo ferma e riallinea le finestre ai soli profili attivi |

Il salvataggio (`:551`) arriva **dopo** l'attesa dell'azione e non c'è `try`: se per esempio l'Utilità di pianificazione dà errore, l'eccezione salta il salvataggio di quella modifica, che entrerà nel file solo col successivo. In Rust le due cose vanno separate: prima il salvataggio, poi l'azione.

Le modifiche dentro un dispositivo risalgono come cambio della lista intera, tranne `RuntimeProperties` (`Settings.cs:236-246` e simili): causano un salvataggio, non un riavvio. `TargetFrameRate` è ascoltato direttamente dalle finestre (`DisplayWindow.xaml.cs:611-617`), i tasti del cronometro da `GlobalHotkeyService` (`GlobalHotkeyService.cs:72-80`).

Cambi nei profili (`ConfigModel.cs:302-368`): profilo aggiunto e attivo → apre la finestra; rimosso → la chiude; `Active` o `OpenGL` cambiati → apre o chiude. Se i profili per programma sono accesi e il profilo ha `TriggerProcessNames`, decide solo `ForegroundAppMonitor`.

### 3.10 Avvio automatico (Windows)

`ValidateStartupAsync` (`ConfigModel.cs:370-409`), eseguito a ogni caricamento e a ogni modifica:

1. cancella il vecchio valore `InfoPanel` in `HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Run` (`:43`, `:376-377`);
2. se spento cancella l'attività `InfoPanel` nella radice dell'Utilità di pianificazione (`:385`);
3. se acceso crea o aggiorna l'attività `InfoPanel`: descrizione «Runs InfoPanel on startup.», autore «Habib Rehman», scatto al login con ritardo `AutoStartDelay` secondi, esecuzione dell'eseguibile corrente, privilegi massimi, permessa a batteria e non fermata a batteria, avvio a richiesta e chiusura forzata permessi, nessun limite di durata, utente corrente con token interattivo (`:389-402`).

Un eseguibile Rust con lo stesso nome di attività **sostituisce** l'avvio automatico della versione C#.

### 3.11 Copia automatica: macchina a stati

Stati: `None`, `Pending`, `AutoSaved` (`ConfigModel.cs:32-37`). Lo stato mostrato, l'ora dell'ultimo salvataggio e se era automatico sono tenuti per profilo (`:94-96`) e scambiati al cambio di profilo (`:103-118`).

```
modifica (DirtyChanged)      → LastSaveAt = nulla, Pending, riavvia il timer          :1118-1125
timer scaduto e modificato   → SaveAutosaveBackup, AutoSaved                          :1108-1116
«Save» dell'utente           → ferma timer, None, LastSaveAt = ora, cancella la copia :136-144
cambio profilo               → ferma timer, carica lo stato del nuovo profilo;
                               se Pending: riparte se modificato, altrimenti None     :147-162
elementi letti da disco      → LastSaveAt = data del file, None                       :121-133, SharedModel.cs:301-303
ripristino dalla copia       → sostituisce gli elementi, segna modificato, AutoSaved  :198-212
```

Dettagli:

- `SaveAutosaveBackup` lavora solo se la copia è attiva, ci sono modifiche e c'è un profilo selezionato (`:886`).
- Il ripristino non cancella la copia: resta finché l'utente salva o scarta. Una copia con zero elementi conta come «niente da ripristinare» (`:203-204`).
- Testo mostrato: `Auto-saved {ora}` o `Saved {ora}`, formato `d MMM h:mm:ss tt` in ora locale (`:88-89`).
- La domanda compare una volta per profilo per esecuzione e non se il profilo ha già modifiche in memoria (`DisplayItems.xaml.cs:122-136`).
- La copia viene cancellata anche dal pulsante di ricarica del Design (`DisplayItems.xaml.cs:414-421`). «Save» della pagina Profili invece **non** chiama `NotifyUserSaved` (`ProfilesPage.xaml.cs:90-98`): la copia resta e all'avvio successivo compare la domanda di ripristino, con dati ormai superati se si è continuato a lavorare.
- Allo scadere del timer lo stato diventa `AutoSaved` anche se la scrittura è fallita: `SaveAutosaveBackup` ingoia l'errore (`ConfigModel.cs:899-902`, `:1113-1114`). In Rust deve restituire l'esito.
- `ResetAutosaveState` è chiamato solo dalla vista degli elementi del Design, mentre è caricata (`DisplayItems.xaml.cs:46`, `:60`, `:92`, `:417`): un cambio di profilo fatto altrove non scambia lo stato. In Rust va legato al cambio di profilo.
- **Difetto**: alla chiusura `CleanupAssets` tiene solo le immagini citate nel file **salvato** (`FileUtil.cs:115-121`). Un'immagine aggiunta e non salvata viene cancellata anche se la copia automatica la usa: dopo il ripristino manca il file.

### 3.12 Annulla e ripeti

Struttura: due pile di stringhe XML per GUID, protette da un blocco (`UndoManager.cs:24-26`); profondità 50 (`:19`). La potatura avviene **prima** dell'inserimento e solo oltre 50, quindi la pila arriva a 51 (`:67-68`, `:112-121`). L'istantanea è l'XML degli elementi senza dichiarazione e senza BOM (`:226-231`); un elenco vuoto dà stringa vuota, che **non viene mai messa in pila** (`:220-221`, `:58`, `:85`). Conseguenza: aggiungere il primo elemento a un profilo vuoto non si può annullare.

Due strade portano un'istantanea in pila:

1. **Operazioni strutturali** (aggiungi, togli, sposta, duplica, raggruppa): `PushUndoSnapshot` salva lo stato prima, segna modificato; alla fine `UpdateLastStateSnapshot` allinea la memoria dell'ultimo stato (`SharedModel.cs:538-545`, `:237-250`).
2. **Modifiche di proprietà**: qualunque `PropertyChanged` di un elemento, figli dei gruppi compresi, avvia un'attesa di 400 ms; poi si serializza tutto e, se diverso dall'ultimo stato, si mette in pila lo stato **precedente** e si segna modificato (`:193-225`). Le proprietà non salvate (selezione) scatenano il confronto ma non cambiano l'XML, quindi non creano passi.

Annulla (`:306-340`): ricorda gli indici degli elementi selezionati nell'elenco appiattito, serializza lo stato attuale, legge la cima della pila, sostituisce la collezione, ripristina la selezione per indice, segna modificato. Lo stato attuale va nella pila del ripeti (`UndoManager.cs:156-164`). Ripeti (`:342-378`): toglie dalla pila del ripeti e mette lo stato attuale in quella dell'annulla senza svuotare il ripeti (`:349-350`). Ogni nuova modifica svuota il ripeti (`UndoManager.cs:69-70`, `:99-100`), tranne quando lo stato precedente è l'elenco vuoto: lì si esce prima (`:58`, `:85`) e il ripeti resta com'era. `_isUndoRedoInProgress` evita che il ripristino generi altri passi (`SharedModel.cs:195`, `:313`).

Altri comportamenti da conoscere:

- la storia copre solo gli elementi, non le proprietà del profilo (dimensioni, sfondo, posizione);
- `IsExpanded` dei gruppi è salvato (`GroupDisplayItem.cs:26`): aprire o chiudere un gruppo crea un passo e segna il profilo come modificato. In Rust meglio escluderlo dal confronto;
- annullare la cancellazione dell'ultimo elemento rimasto funziona, ma poi non si può ripetere: lo stato attuale è l'elenco vuoto e la stringa vuota non entra nemmeno nella pila del ripeti (`UndoManager.cs:156`);
- una modifica di proprietà seguita entro 400 ms da «Save» o da un'operazione strutturale **perde il proprio passo**: `UpdateLastStateSnapshot` allinea prima l'ultimo stato (`SharedModel.cs:1018`, `:237-250`) e il confronto ritardato non trova differenze (`:206`);
- lo spostamento dentro o fuori da un gruppo con `PushDisplayItemBy` esce senza `UpdateLastStateSnapshot` (`:796`, `:806`, `:820`): la modifica di proprietà successiva rimette in pila lo stato già salvato prima dello spostamento, saltando quello intermedio;
- annulla e ripeti serializzano lo stato attuale dalla copia immutabile (`:310`, `:346`), che può essere indietro di 100 ms;
- se la lettura dell'istantanea fallisce, l'annulla la lascia in pila (`UndoManager.cs:149-154`), il ripeti l'ha già tolta (`:188-189`).

La storia si azzera quando gli elementi vengono ricaricati o ripristinati (`:280`, `:387`). `UndoManager.RemoveProfile` (`:209`) non è chiamato da nessuno.

### 3.13 Elementi vivi di un profilo

- `ProfileDisplayItems`: GUID → collezione osservabile, creata al primo accesso (`SharedModel.cs:111`, `:124-150`). La creazione restituisce subito una collezione **vuota** e avvia in sottofondo la lettura del file (`:147`).
- `ProfileDisplayItemsCopy`: GUID → copia immutabile, aggiornata 100 ms dopo l'ultimo cambio della collezione (`:133-134`, `Debouncer.cs:26`) e creata al volo se manca (`:968-979`). La usano disegno, sensori, anteprime e salvataggio.
- I gruppi tengono una propria copia immutabile, aggiornata subito (`GroupDisplayItem.cs:38-42`).
- `AccessDisplayItems` esegue l'azione sul thread dell'interfaccia, aspettando se chiamato da altri (`:264-275`).
- `ReloadDisplayItems` (`:277-304`): legge su un altro thread, azzera la storia, riempie la collezione, memorizza l'istantanea iniziale, azzera «modificato», registra la data del file.
- «Modificato» è per profilo (`:42`), ma `MarkDirty` e `ClearDirty` agiscono sempre sul profilo **selezionato** (`:51-67`). Quindi il caricamento di un profilo diverso, o `SaveDisplayItems(profilo)` dalla pagina Profili (`:1012-1021`), azzera il segno del profilo selezionato.
- Un salvataggio chiesto prima che il caricamento sia finito trova la copia vuota e può scrivere un file vuoto (dedotto da `:147`, `:968-979`, `:1012-1017`). In Rust il caricamento dev'essere completo prima di rendere disponibile l'elenco.
- Stesso rischio in piccolo a regime: «Save» scrive la **copia** (`:1016`), aggiornata 100 ms dopo i cambi della lista di primo livello. Un elemento aggiunto o tolto e salvato entro 100 ms non entra nel file, e il profilo risulta comunque «non modificato» (`:1019`). In Rust si salva lo stato vivo.
- Anche «Nuovo profilo» passa da `SaveDisplayItems(profilo)` (`ProfilesPage.xaml.cs:62`) e quindi azzera il segno «modificato» del profilo selezionato in quel momento.

`Debouncer` (`Debouncer.cs:26-43`): ogni chiamata elimina il timer precedente e ne crea uno nuovo; l'azione gira nel contesto in cui il `Debouncer` è stato creato (interfaccia, thread degli overlay o pool). Le eccezioni sono ingoiate **solo** senza contesto di sincronizzazione; se c'è, l'azione viene accodata con `Post` e gira fuori dal `try` (`:30-41`), quindi l'eccezione arriva al gestore globale di quel thread.

### 3.14 Operazioni di modifica in `SharedModel`

Regole da riprodurre nell'editor:

| Operazione | Regola | Riferimento |
|---|---|---|
| Aggiungi | se è selezionato un gruppo non bloccato, o un elemento dentro un gruppo non bloccato, il nuovo entra lì; i gruppi vanno sempre alla radice; il nuovo diventa l'unico selezionato | `:547-576` |
| Togli uno | seleziona il vicino con lo stesso indice; se il gruppo resta vuoto seleziona il gruppo | `:578-609` |
| Togli selezionati | un gruppo selezionato conta come un'unità; un solo passo di annullamento | `:502-523`, `:617-636` |
| Sposta in gruppo | toglie dal vecchio contenitore, aggiunge in fondo, espande il gruppo; nullo = radice | `:690-718` |
| Sposta i selezionati di ±1 | ognuno nel proprio contenitore; salta se il vicino è selezionato o è al bordo; avanti si procede dall'ultimo | `:726-774` |
| Sposta uno di N | esce dal gruppo superando i bordi (prima o dopo il gruppo); alla radice entra nel gruppo adiacente non bloccato, in testa se va avanti e in coda se va indietro. Un gruppo non entra mai in un altro gruppo: lo scavalca. In un gruppo bloccato l'elemento si muove solo dentro | `:776-832` |
| Duplica | copia subito dopo l'originale, spostata di (10,10); restano selezionate solo le copie. Per un **gruppo** lo spostamento tocca solo `X` e `Y` del gruppo, non i figli, che si sovrappongono agli originali; la copia del gruppo conserva solo nome e figli, non blocco, visibilità, rotazione ed espansione (`GroupDisplayItem.cs:44-57`) | `:839-883` |
| Sposta dopo un altro | solo nello stesso contenitore, indice destinazione + 1. L'indice è calcolato prima della rimozione: è giusto solo se l'elemento parte **dopo** la destinazione, che è l'unico uso attuale (gruppo nuovo, `InfoPanel/Views/Components/Sensors/CommonActions.xaml.cs:93`); nel verso opposto finisce un posto troppo avanti o fuori dall'elenco | `:885-901` |
| In cima / in fondo | un elemento in un gruppo non bloccato esce alla radice; in un gruppo bloccato si muove dentro | `:903-959` |
| Limiti di un gruppo | unione dei riquadri dei figli visibili non esclusi; nullo se non ce ne sono | `:671-683` |

La profondità è di un solo livello: la ricerca del contenitore guarda la radice e i gruppi della radice (`:650-664`).

### 3.15 Esportazione e importazione

Archivio ZIP con estensione `.infopanel`.

**Esportazione** (`SharedModel.cs:1231-1284`):

- nome: nome del profilo con i caratteri non validi sostituiti da `_` (`InfoPanel/Extensions/PathExtensions.cs:21-28`), spazi → `_`, poi `-{secondi Unix}.infopanel` (`:1236`);
- `Profile.xml`: un profilo **nuovo** con solo `Name`, `Width`, `Height`, `ShowFps`, `BackgroundColor`, `Font`, `FontSize`, `Color`, `OpenGL`, `FontScale` (`:1242-1251`). Tutto il resto è ai valori predefiniti: GUID casuale, `Active` true, nessuna posizione, nessun `TriggerProcessNames`;
- `DisplayItems.xml`: copia del file **su disco**, se esiste (`:1262-1264`). Le modifiche non salvate non entrano; se il file manca, l'archivio non è reimportabile;
- risorse: ogni file di `assets\{guid}`, senza sottocartelle, con nome `assets` + separatore di sistema + nome (`:1269-1273`): su Windows è una **barra rovesciata**.

**Importazione** (`:1085-1225`):

1. nomi confrontati senza maiuscole; risorse con prefisso `assets/` o `assets\` (`:1097-1102`);
2. senza `Profile.xml` o `DisplayItems.xml` esce registrando un avviso (`:1105-1109`). La pagina mostra comunque «Profile Imported» (`ProfilesPage.xaml.cs:79-80`): errore da correggere;
3. GUID nuovo e nome con `[Import] ` davanti (`:1121-1122`);
4. `DisplayItems.xml` copiato in `profiles\{guid}.xml` e riletto;
5. **riaggancio dei sensori HWiNFO** (`:1131-1203`): per ogni elemento `SensorType.HwInfo` la cui chiave (`HwInfoRemoteIndex`, `Id`, `Instance`, `EntryId`) non esiste su questo PC, cerca nello stesso indice remoto un sensore il cui `NameDefault` è uguale a `SensorName` (il primo, confronto esatto) e ne prende gli identificativi: `Id` = `ParentID`, `Instance` = `ParentInstance`, `EntryId` = `SensorID` (`:1137-1142`). Riguarda `SensorDisplayItem`, `ChartDisplayItem`, `GaugeDisplayItem`, `SensorImageDisplayItem`, `HttpImageDisplayItem`, ma solo alla radice: gli elementi dentro i gruppi non vengono toccati;
6. elementi riscritti, risorse estratte col solo nome del file (`:1210-1214`), sovrascrivendo;
7. profilo aggiunto, elenco salvato, profilo selezionato (`:1216-1218`). Essendo `Active` true, si apre subito una finestra.

In caso di eccezione la rilancia (`:1220-1224`) e i file già scritti restano. L'errore arriva al gestore globale, che lo registra e basta (`App.xaml.cs:202-212`): l'utente non vede nulla. Lo stesso per un'esportazione fallita, che restituisce `null` senza messaggio (`ProfilePageItemView.xaml.cs:124-128`).

Altri due casi: la pagina riconosce l'estensione distinguendo le maiuscole (`ProfilesPage.xaml.cs:77`, `:82`), quindi `X.INFOPANEL` non fa nulla in silenzio; una voce di **cartella** `assets/` nell'archivio ha nome vuoto ma viene estratta lo stesso (`SharedModel.cs:1101-1102`, `:1212-1213`) e fa fallire l'importazione (dedotto). Il port Linux la scarta (`ProfileTransfer.cs:122`).

### 3.16 Risorse (immagini e video)

- Scelta di un'immagine: copia in `assets\{guid}\{nome}`, sovrascrivendo un file omonimo; l'elemento prende `RelativePath` true, `FilePath` = nome e anche `Name` = nome del file (`InfoPanel/Views/Components/Image/ImageProperties.xaml.cs:41-59`). Due file diversi con lo stesso nome si sovrascrivono.
- Indicatori a immagini: fino a 101 file (`InfoPanel/Views/Components/Custom/CustomProperties.xaml.cs:78-82`, `:90-107`).
- Percorso effettivo: RTSP → `RtspUrl`; URL → `HttpUrl`; relativo → `assets\{guid}\{FilePath}`; altrimenti `FilePath` (`ImageDisplayItem.cs:107-136`).
- `CleanupAssets` alla chiusura (`FileUtil.cs:88-148`): parte dai file salvati, per ogni profilo cancella i file non citati da `ImageDisplayItem` (e derivati), `GaugeDisplayItem.Images`, anche dentro i gruppi (`:150-176`), e le cartelle senza profilo. Il confronto fra percorsi è esatto, maiuscole comprese (`assetFiles.Remove`, `:163`).
- `SaveAsset` scrive byte in una risorsa e restituisce falso in caso di errore (`:65-86`); la usa l'importatore di SensorPanel.

### 3.17 Anteprime dei profili

`ProfilePreviewCoordinator`:

- registro GUID → (profilo, elemento grafico, contenitore a scorrimento) (`:29`, `:36-40`); timer unico da 500 ms avviato alla prima registrazione, fermato all'ultima (`:42-51`, `:64-71`);
- a ogni scatto disegna 3 profili a rotazione (`:88-94`), ma rinnova la validità delle immagini in memoria per **tutti** i profili registrati (`:97-99`, `:107-137`);
- salta gli elementi non visibili nell'area a scorrimento (`:143`, `:209-225`);
- scala: solo in riduzione, il minimo fra altezza e larghezza disponibili (`:156-166`); dimensioni troncate a intero (`:168-169`);
- riusa la bitmap se le dimensioni non cambiano (`:173-179`); disegna in un altro thread con `PanelDraw.Run(profile, g, preview: true, scale, cache: false, "PREVIEW-{guid}")` (`:181-185`);
- attende che la bitmap sia stata mostrata prima di proseguire (`:187-189`, `:198-207`). Il primo disegno in `Register` usa un oggetto diverso da quello registrato (`:40`, `:55`), quindi quell'attesa non termina mai; è innocua ma va evitata.

### 3.18 `SharedModel` e cosa serve fuori da WPF

| Parte | Serve a un programma non WPF? | Dove finisce in Rust |
|---|---|---|
| Elementi per profilo e copie immutabili (`:111-113`, `:968-979`) | sì, è il cuore: disegno, pannelli, web, sensori | magazzino dei profili |
| Lettura e scrittura degli elementi (`:981-1079`) | sì | persistenza |
| Importa ed esporta (`:1085-1284`) | sì | trasferimento |
| «Modificato», annulla/ripeti (`:42-67`, `:193-378`) | sì, per l'editor | sessione di modifica |
| Operazioni strutturali (`:547-959`) | sì, per l'editor | sessione di modifica, funzioni pure sulla lista |
| `SelectedProfile`, `SelectedItem(s)` (`:96-109`, `:446-523`) | sì, ma è stato dell'interfaccia: `PanelDraw` lo legge per griglia e riquadri (`PanelDraw.cs:50-103`) | passare al disegno un parametro «decorazioni» |
| `MoveValue` = 5 (`:526`), `DragHoverGroup` (`:534`) | solo interfaccia; `MoveValue` è anche il passo della griglia a cui si aggancia il trascinamento (`DisplayWindow.xaml.cs:1047`, `:1085-1086`) | stato dell'editor |
| `HwInfoAvailable` (`:69-73`) | sì, arriva da HWiNFO (`HWHash.cs:126-133`) | stato dei sensori |
| `WebserverFrameRate`, `WebserverFrameTime` (`:75-87`), `PlacementControlExpanded` (`:89-94`) | no: nessun uso trovato in `InfoPanel` fuori da `SharedModel.cs` | da eliminare |
| `CommandManager`, `RelayCommand`, `Dispatcher` | no | sostituiti da messaggi |

### 3.19 Thread e tempi

| Lavoro | Thread | Tempo |
|---|---|---|
| Modifiche a impostazioni e liste | interfaccia principale | — |
| Finestre overlay; trascinamento di finestra ed elementi (scrive su `Profile` e `DisplayItem`) | `DisplayWindowThread`, diverso dal principale (`DisplayWindowManager.cs:29-57`) | — |
| Copia immutabile degli elementi | interfaccia o pool, dopo l'attesa | 100 ms (`Debouncer.cs:26`) |
| Istantanea per annulla | idem | 400 ms (`SharedModel.cs:224`) |
| Salvataggio impostazioni | pool | 500 ms (`ConfigModel.cs:58`) |
| Copia automatica | interfaccia, priorità `Background` | 1..60 s, predefinito 3 (`ConfigModel.cs:1103-1107`) |
| Lettura degli elementi | pool, poi interfaccia | al primo accesso (`SharedModel.cs:1040-1043`) |
| Anteprime | timer sull'interfaccia, disegno nel pool | 500 ms, 3 per volta |
| Controllo del programma in primo piano | attività di sottofondo | 800 ms (`ForegroundAppMonitor.cs:20`) |
| Stato vivo dei dispositivi | interfaccia | al massimo 1 al secondo |
| Pulizia risorse | pool, alla chiusura | — |

Ordine di avvio (`App.xaml.cs:258-398`): controllo di altre istanze (se ce ne sono, propone di chiuderle), cartella corrente = cartella dell'eseguibile, cancellazione del vecchio installatore, finestra principale, `ConfigModel.Initialize`, profilo iniziale se serve, HWiNFO, LibreHardwareMonitor, plugin, pannelli e server web, tasti rapidi, account, controllo aggiornamenti. Alla chiusura: pulizia risorse, tasti rapidi, finestre, pannelli, LibreHardwareMonitor, plugin (`MainWindow.xaml.cs:334-335`, `App.xaml.cs:600-613`), poi `Cleanup` delle impostazioni (`:250-256`).

### 3.20 Modelli minori

- `PluginHash`: `PluginFolder`, `Bundled`, `Activated`, `Hash` (`PluginHash.cs:5-11`). Usato solo da `PluginStateHelper.cs`, interamente commentato: codice morto.
- `VersionModel`: `Version`, `DownloadUrl`, `Changelog`, `ChangelogItems` (`VersionModel.cs:5-11`), per gli aggiornamenti; non finisce su disco in questa zona.
- `StopwatchHotkeySupport`: id del plugin `infopanel-stopwatch`, nome del pacchetto `InfoPanel.StopWatch` (`StopwatchHotkeySupport.cs:6-9`).
- `ReloadProfile` (`ConfigModel.cs:967-981`): rilegge `profiles.xml` e copia le proprietà del profilo salvato su quello vivo con AutoMapper; annulla le modifiche non salvate alle proprietà del profilo.

## 4. Inventario delle funzioni

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| CFG-01 | Risoluzione della cartella dati | no | `ConfigModel.cs:593`, `FileUtil.cs:15-63` | sì: cartelle speciali di Windows |
| CFG-02 | Lettura di `settings.xml` con ripiego su `.bak` | no | `ConfigModel.cs:652-857` | no |
| CFG-03 | Scrittura ritardata di `settings.xml` (500 ms) | no | `ConfigModel.cs:570-585` | no |
| CFG-04 | Scrittura sicura con sostituzione del file | no | `ConfigModel.cs:587-650` | in parte: `File.Replace` |
| CFG-05 | Salvataggio finale alla chiusura | no | `ConfigModel.cs:1143-1169` | sì: ciclo di vita WPF |
| CFG-06 | Migrazione 114 → 115 (immagini nelle risorse) | no | `ConfigModel.cs:1030-1082` | no |
| CFG-07 | Migrazione < 131 (nome del modello Turing 8.8") | no | `ConfigModel.cs:1015-1029` | no (id USB in formato Windows) |
| CFG-08 | Spostamento dei Lian Li dalla lista Turing | no | `ConfigModel.cs:737-770` | no (id USB in formato Windows) |
| CFG-09 | Reazione ai cambi di impostazione, avvio e arresto servizi | sì | `ConfigModel.cs:411-552` | sì: eventi MVVM |
| CFG-10 | Avvio automatico al login con ritardo | sì | `ConfigModel.cs:370-409` | sì: Task Scheduler, registro |
| CFG-11 | Preferenze della finestra (dimensioni, scala, tema, menu) | sì | `Settings.cs:12-25`, `MainWindow.xaml.cs:58-64`, `:150-160` | sì: WPF |
| CFG-12 | Avvio ridotto, riduzione nella barra, chiusura = riduzione | sì | `Settings.cs:33-40`, `MainWindow.xaml.cs:100-103`, `:177-180`, `:313-318` | sì: WPF, area di notifica |
| CFG-13 | Preferenze dell'editor (griglia, colore selezione) | sì | `Settings.cs:42-52` | no |
| CFG-14 | Preferenze di disegno e server web | sì | `Settings.cs:160-176` | no |
| CFG-15 | Configurazione salvata di otto famiglie di pannelli | sì | `Settings.cs:63-132`, `*PanelDevice.cs` | no |
| CFG-16 | Riconoscimento di un pannello già configurato | no | vedi 3.4 | in parte: id e posizioni PnP |
| CFG-17 | Stato vivo dei pannelli limitato a 1 aggiornamento al secondo | sì | `BeadaPanelDevice.cs:110-167` e simili | sì: `Dispatcher` |
| CFG-18 | Maschera del foro e correzione sfarfallio Thermalright | sì | `ThermalrightPanelDevice.cs:61-64`, `:85-122` | no |
| CFG-19 | Tasti rapidi pannello → profilo salvati | sì | `HotkeyBinding.cs:10-40`, `Settings.cs:134-139` | sì: enum `Key` e `ModifierKeys` di WPF |
| CFG-20 | Tasti rapidi del cronometro salvati (oggi non ricaricati) | sì | `Settings.cs:141-158` | sì: idem |
| CFG-21 | Testo leggibile dei tasti e nomi di profilo e pannello | sì | `HotkeyBinding.cs:42-107` | sì: nomi di `Key` |
| CFG-22 | Lettura di `profiles.xml` e scelta del profilo iniziale | no | `ConfigModel.cs:983-1013` | no |
| CFG-23 | Scrittura di `profiles.xml` | sì | `ConfigModel.cs:905-923` | no |
| CFG-24 | Pulizia di elementi e risorse orfani | no | `ConfigModel.cs:925-963` | no |
| CFG-25 | Creazione del profilo iniziale con due scritte | sì | `App.xaml.cs:349-376` | no |
| CFG-26 | Nuovo profilo «Profile N» | sì | `ProfilesPage.xaml.cs:54-65` | no |
| CFG-27 | Eliminazione con conferma, almeno uno resta | sì | `ProfilePageItemView.xaml.cs:83-113`, `ConfigModel.cs:867-879` | no |
| CFG-28 | Ricarica delle proprietà del profilo da disco | sì | `ConfigModel.cs:967-981` | no (AutoMapper) |
| CFG-29 | Apertura e chiusura finestre al cambio dei profili | sì | `ConfigModel.cs:302-368` | sì: finestre WPF |
| CFG-30 | Schermo e posizione dell'overlay salvati nel profilo | sì | `Profile.cs:10-37`, `:212-260`, `DisplayWindow.xaml.cs:838-872` | sì: nomi dei monitor |
| CFG-31 | Profili legati al programma in primo piano (dati) | sì | `Profile.cs:262-269`, `Settings.cs:188-192` | sì: finestra in primo piano |
| CFG-32 | Lettura degli elementi di un profilo | no | `SharedModel.cs:1040-1079` | no |
| CFG-33 | Scrittura sicura degli elementi | sì | `SharedModel.cs:981-1027` | in parte: `File.Replace` |
| CFG-34 | Ricarica degli elementi dal disco | sì | `SharedModel.cs:252-304`, `DisplayItems.xaml.cs:414-421` | sì: `Dispatcher` |
| CFG-35 | Copie immutabili per chi disegna | no | `SharedModel.cs:113`, `:129-135`, `:961-979` | sì: `Dispatcher` |
| CFG-36 | Segno «modificato» per profilo | sì | `SharedModel.cs:42-67` | no |
| CFG-37 | Copia automatica dopo inattività | sì | `ConfigModel.cs:884-903`, `:1084-1138` | sì: `DispatcherTimer` |
| CFG-38 | Ripristino o scarto della copia automatica | sì | `ConfigModel.cs:172-244`, `DisplayItems.xaml.cs:116-162` | no |
| CFG-39 | Indicatore e ora dell'ultimo salvataggio per profilo | sì | `ConfigModel.cs:60-162` | no |
| CFG-40 | Annulla e ripeti per profilo, 50 passi | sì | `UndoManager.cs:16-263`, `SharedModel.cs:306-378` | no |
| CFG-41 | Raggruppamento delle modifiche di proprietà (400 ms) | no | `SharedModel.cs:152-225` | sì: `Dispatcher` |
| CFG-42 | Selezione singola e multipla, elementi visibili e spostabili | sì | `SharedModel.cs:410-523` | no |
| CFG-43 | Aggiunta di un elemento con regola del gruppo | sì | `SharedModel.cs:547-576` | no |
| CFG-44 | Rimozione singola e multipla | sì | `SharedModel.cs:578-636` | no |
| CFG-45 | Spostamento fra gruppi | sì | `SharedModel.cs:671-718` | no |
| CFG-46 | Riordino di uno o più elementi | sì | `SharedModel.cs:726-832`, `:885-959` | no |
| CFG-47 | Duplicazione dei selezionati | sì | `SharedModel.cs:839-883` | no |
| CFG-48 | Esportazione `.infopanel` | sì | `SharedModel.cs:1231-1284` | in parte: separatore nell'archivio |
| CFG-49 | Importazione `.infopanel` | sì | `SharedModel.cs:1085-1225` | no |
| CFG-50 | Riaggancio dei sensori HWiNFO all'importazione | sì | `SharedModel.cs:1131-1203` | sì: HWiNFO |
| CFG-51 | Scelta fra i formati importabili | sì | `ProfilesPage.xaml.cs:67-88` | sì: finestra di dialogo |
| CFG-52 | Copia di immagini e video nelle risorse | sì | `ImageProperties.xaml.cs:25-69`, `CustomProperties.xaml.cs:66-118` | sì: finestra di dialogo |
| CFG-53 | Pulizia delle risorse non usate alla chiusura | no | `FileUtil.cs:88-176` | no |
| CFG-54 | Anteprime dei profili a rotazione | sì | `ProfilePreviewCoordinator.cs:19-235` | sì: WPF, SkiaSharp |
| CFG-55 | Elenco dei plugin disattivati | sì | `PluginMonitor.cs:48-80` | no |
| CFG-56 | Attesa unificata (`Debouncer`) | no | `Debouncer.cs:10-50` | no |

Totale: 56 righe.

## 5. Cosa cambia nel port Linux

| Tema | Windows | Linux |
|---|---|---|
| Cartella dati | fissa | funzione unica: `INFOPANEL_DATA_DIR`, poi `XDG_DATA_HOME` se assoluta, poi `~/.local/share`, più `InfoPanel` (`[LX]src/Shared/DataDirectory.cs:17-85`) |
| Codice di persistenza | dentro `ConfigModel` e `SharedModel` | separato e senza interfaccia: `ConfigPersistence`, `ProfileTransfer`, `DisplayItemStore` |
| Caricamento impostazioni | copia campo per campo | sostituisce l'oggetto (`[LX]src/InfoPanel.App/AppHost.cs:102`): il difetto dei tasti del cronometro sparisce |
| `settings.xml.bak` | cancellato dopo ogni scrittura | conservato (`ConfigPersistence.cs:79-82`): il ripiego funziona davvero |
| Scrittura degli elementi | temporaneo più sostituzione | **scrittura diretta** (`ConfigPersistence.cs:224-229`): un passo indietro |
| `profiles.xml` | scrittura diretta | uguale (`:157-161`), con pulizia degli orfani facoltativa (`:152`) |
| Salvataggio degli elementi | manuale, copia automatica facoltativa a parte | automatico sul file vero 2 s dopo l'ultima modifica (`DisplayItemStore.cs:149-154`) |
| `autosave\profiles\{guid}.xml` | modifiche non salvate | **layout come trovato a inizio sessione**, copiato prima della prima scrittura (`ConfigPersistence.cs:241-257`, `DisplayItemStore.cs:213-225`). Stesso percorso, significato opposto |
| Ripristino | sostituisce e segna modificato | scambia le due versioni, quindi è reversibile (`DisplayItemStore.cs:176-204`) |
| Annulla/ripeti | istantanee XML, 50 passi | comandi con fusione di modifiche ripetute alla stessa proprietà, 200 passi (`[LX]src/InfoPanel.App/Designer/UndoManager.cs:21`, `:36-55`, `:166-176`) |
| Lettura degli elementi | in ritardo, collezione vuota nel frattempo | completa prima di restituire (`DisplayItemStore.cs:47-75`) |
| Copie per chi disegna | dopo 100 ms | subito a ogni cambio (`:102`, `:143-146`) |
| Esportazione | file su disco, `assets\` | stato vivo, `assets/` (`ProfileTransfer.cs:19-73`, `DashboardPage.axaml.cs:200-201`) |
| Importazione | profilo attivo, riaggancio HWiNFO, nomi delle voci senza distinguere le maiuscole (`SharedModel.cs:1097-1101`) | profilo **non** attivo (`ProfileTransfer.cs:149`), accetta entrambi i separatori (`:113`), nomi delle voci **esatti** (`:114-122`), nessun riaggancio all'importazione. Più tollerante: Windows |
| Nome del file esportato | caratteri vietati e spazi → `_` | tutto ciò che non è lettera, cifra, `-` o `_` → `_` (`ProfileTransfer.cs:26`) |
| Plugin | esterni in `%ProgramData%`, stato per pacchetto | esterni in `plugins` della cartella dati, più `plugin-modules.bin` con gli id dei moduli disattivati (`[LX]src/InfoPanel.Core/Utils/FileUtil.cs:18-32`) |
| Tasti | enum WPF | stringhe con gli stessi nomi (`[LX]src/InfoPanel.Core/Models/HotkeyBinding.cs:12-26`) |
| Avvio automatico | attività pianificata | `~/.config/autostart/infopanel.desktop`, ritardo con `sh -c "sleep N; exec '…'"` (`XdgAutostartService.cs:10-69`) |
| Thread dell'interfaccia | `Dispatcher` ovunque | `UiThread.Post`, che senza interfaccia esegue subito (`[LX]src/InfoPanel.Core/Utils/UiThread.cs:8-21`) |
| Istanza unica | controllo dei processi | file `.lock` nella cartella dati; `.show-request` per riportare in vista la finestra (`[LX]src/InfoPanel.App/App.axaml.cs:131-188`) |
| Profilo iniziale | «Profile 1» con due scritte | non trovato: il nome `Profile N` compare solo nel comando «nuovo profilo», 800x480 (`DashboardPage.axaml.cs:107-122`) |
| Pulizia risorse alla chiusura | sì | funzione presente ma senza chiamanti trovati (`[LX]src/InfoPanel.Core/Utils/FileUtil.cs:90`) |

**Differenze di schema**

- Solo Windows: `AppTheme`, `CloseToMinimize`, `LibreHardwareMonitor`, `LibreHardwareMonitorStorage`, `LibreHardwareMonitorStorageInterval`, `AutosaveEnabled`, `AutosaveIdleSeconds`.
- Solo Linux: `UpdateCheckEnabled`, `ValkyriePanelDevices`, `ValkyriePanelMultiDeviceMode`, `RenderDevice`, `HardwareVideoDecode`, `IntelGpuFdinfoEngines` (`[LX]src/InfoPanel.Core/Models/Settings.cs:32`, `:115-119`, `:194-204`), `BeadaPanelDevice.TargetFrameRate`=15, `SensorType.Hwmon`, `HardwareSensorIdentity` sugli elementi.
- Predefinito diverso: Turing `TargetFrameRate` 15 invece di 30; Lian Li limitato a 1..60; carattere del profilo `Inter`.
- `DeviceType` dei tasti: Linux conosce anche `Thermaltake`, `Jl`, `Jonsbo`, `Valkyrie` (`HotkeyManager.cs:219-231`).

**Migrazioni Linux**: Turing `LIANLI_88INCH_USB` → famiglia Lian Li, tasti compresi (`AppHost.cs:40-80`); Vmax di marca Valkyrie → lista propria (`ValkyriePanelSettings.cs:13-28`); identificativi hwmon stabili (`SensorBindingMigration.cs`), che lavora in memoria, non cancella mai un legame e distingue migrati, irrisolti, rinviati, arricchiti. La funzione non salva, ma chi la chiama sì: `AppHost` chiede il salvataggio ritardato dei profili con elementi **migrati** (`AppHost.cs:281-305`), mentre quelli solo arricchiti aspettano il primo salvataggio normale.

**Astrazioni di piattaforma** già pronte da ricalcare come trait: `IAutostartService` (`IsEnabled`, `Apply(enabled, delaySeconds)`), `IForegroundAppService`, `IGlobalHotkeyService`, `IScsiTransportProvider`, raccolte in `PlatformServices` (`[LX]src/InfoPanel.Platform/`).

## 6. Indicazioni per il Rust

### 6.1 Moduli e tipi proposti

```
config/
  paths.rs        DataDir { base }: settings(), profiles_list(), items(guid), assets(guid), autosave(guid), plugins_state()
  xml/node.rs     albero XML minimo che conserva elementi sconosciuti e ordine
  xml/value.rs    conversioni bool, numeri, guid, enum, flag secondo XmlSerializer
  settings.rs     Settings + valori predefiniti + tabella dei campi
  devices.rs      DeviceCommon + una struct per famiglia; regole di riconoscimento
  hotkey.rs       HotkeyBinding { modifiers, key: String, … }
  profile.rs      Profile, TargetWindow
  migrate.rs      migrazioni pure: (Settings, &dyn AssetStore) -> Settings
  atomic.rs       scrivi_atomico(percorso, byte)
store/
  profiles.rs     ProfileStore: elenco, profilo selezionato
  items.rs        ItemStore: Guid -> ArcSwap<Vec<Arc<DisplayItem>>>
  saver.rs        attività di salvataggio con attesa unificata
  autosave.rs     stati None, Pending, AutoSaved per profilo
  assets.rs       copia, pulizia
editor/
  undo.rs         pila di istantanee
  ops.rs          operazioni della sezione 3.14 come funzioni pure
transfer.rs       esporta, importa
platform/         trait Autostart, ForegroundApp, Hotkeys, Monitors
```

### 6.2 Scelte consigliate

1. **Lettura tollerante, scrittura nella forma C#.** Leggere un albero, estrarre i campi noti, conservare quelli sconosciuti e riscriverli. Così un file passato da Linux a Windows non perde `RenderDevice`, e viceversa `AppTheme`.
2. **Enum come «noto oppure testo».** `enum Known<T> { Value(T), Raw(String) }`: un modello sconosciuto disattiva quel dispositivo, non butta via il file. In scrittura si restituisce il testo originale.
3. **Un solo proprietario dello stato.** Un'attività riceve comandi e pubblica copie immutabili (`Arc`); chi disegna legge senza blocchi. Elimina `Dispatcher`, i blocchi parziali e la collezione vuota durante il caricamento.
4. **Istantanee per l'annulla** come `Arc<Vec<Arc<DisplayItem>>>` invece che XML: stessa semantica, poca memoria, elenco vuoto ammesso. Conservare la fusione a 400 ms.
5. **Una sola funzione di scrittura sicura per tutti i file**, compreso `profiles.xml`: temporaneo nella stessa cartella, scaricamento su disco, sostituzione, `.bak` **conservato**.
6. **Mai cancellare orfani dopo una lettura fallita.** Tre esiti distinti: assente, letto, illeggibile. Se illeggibile: rinominare in `*.corrotto-{data}`, provare `.bak`, avvisare, niente pulizia. Meglio spostare gli orfani in una cartella cestino per qualche giorno.
7. **Pulizia delle risorse**: unione dei riferimenti dai file salvati, dalle copie automatiche e dallo stato vivo; su Windows confronto senza maiuscole.
8. **Cartella dati spostabile** con `INFOPANEL_DATA_DIR`, come su Linux: indispensabile per le prove sul PC dell'amico. Attenzione: l'host .NET dei plugin usa sempre `%LOCALAPPDATA%\InfoPanel\plugins` (`HostService.cs:580-586`) e non seguirebbe la variabile.

### 6.3 Crate candidati (tutti da verificare: versioni, manutenzione, audit)

| Bisogno | Candidato |
|---|---|
| Lettura e scrittura XML | `quick-xml` (solo eventi; la derivazione serde non copre bene `xsi:type` e i campi sconosciuti) |
| GUID | `uuid` |
| Archivi | `zip` |
| Copie immutabili | `arc-swap` |
| Errori | `thiserror` |
| Cartelle di sistema | `windows` (`SHGetKnownFolderPath`) oppure `dirs` |
| Attività pianificata | `windows` (COM Task Scheduler) oppure `schtasks.exe` con XML |
| Sostituzione del file | `std::fs::rename`, oppure `ReplaceFileW` da `windows` |
| Tempo | `chrono` o `time` |

### 6.4 Trappole di traduzione

- **BOM**: `settings.xml` senza, gli altri con. In lettura accettare entrambi; in scrittura rispettare la tabella 3.2.
- **Posizione degli elementi**: scrivere nell'ordine C# (proprietà esplicite prima) mantiene confrontabili i file; in lettura non dipendere dall'ordine.
- **`IsSelected`**: va scritto come `false`, altrimenti i file differiscono; in lettura si scarta.
- **Setter con regole**: in C# il deserializzatore passa dai setter, quindi `Width` 0 lascia 600, un colore senza `#` lo riceve, la luminosità Vmax viene limitata. In Rust le regole vanno applicate dopo la lettura, in un punto solo.
- **Valori predefiniti = elemento assente**: ogni campo mancante prende il predefinito del costruttore, non lo zero del tipo. `Version` assente vuol dire 114.
- **`Font` predefinito** dipende dal sistema: decidere una regola esplicita.
- **Numeri**: `1.33` è un `f32`; se si passa da `f64` si rischia `1.3300000429`. Usare `f32` da capo a fondo.
- **Booleani**: accettare anche `1` e `0` in lettura (dedotto dalle regole XML Schema).
- **Blocchi non rientranti**: `SaveProfiles` → `GetProfilesCopy` andrebbe in stallo con `Mutex`.
- **ZIP**: accettare `assets/` e `assets\`; prendere solo l'ultimo segmento **dopo entrambi i separatori**, rifiutare `..`, nomi vuoti, nomi riservati di Windows; mettere un limite alla dimensione estratta. In scrittura usare `/`: l'importatore C# lo accetta (`SharedModel.cs:1101`).
- **`NameDefault`** per il riaggancio HWiNFO: all'importazione i sensori possono non essere ancora letti. Eseguirlo quando arriva la prima lettura e scendere anche nei gruppi.
- **Nomi dei file esportati**: l'elenco dei caratteri vietati dipende dal sistema; usare sempre quello di Windows.
- **Ora locale**: `d MMM h:mm:ss tt` segue la lingua del sistema.

### 6.5 Stima

Circa 3.900 righe di Rust senza test, esclusi lo schema dei singoli `DisplayItem`, l'importatore SensorPanel e l'interfaccia: XML e conversioni 600, impostazioni e dispositivi 700, profili e percorsi 300, persistenza e migrazioni 550, magazzini e salvataggi 500, editor e annulla 650, trasferimento e risorse 400, avvio automatico 200. Test: altre 1.500 circa.

## 7. Come provarlo senza hardware

### 7.1 Dati già presenti

- `[LX]tests/InfoPanel.Core.Tests/TestData/settings.xml`: un Thermalright `TrofeoVision916`, versione 131, senza le sezioni più recenti (buono per i predefiniti dei campi mancanti).
- `…/profiles.xml`: un profilo, con `IsSelected`, senza `TargetWindow`.
- `…/displayitems.xml`: due testi e un indicatore con sensore `Hwmon`.
- `[LX]tests/InfoPanel.Core.Tests/GoldenFileTests.cs:219-260`: algoritmo «nessun elemento perso» da portare in Rust. Altri casi pronti: file Windows con `Libre` e `HwInfo` (`:158-191`), `DisplayMask` e `FlickerFix` (`:194-211`), secondo salvataggio identico al primo (`:107-122`).
- `ProfileTransferTests.cs`: andata e ritorno con risorse (`:28-60`), modifiche non salvate nell'esportazione e file sorgente intatto (`:65-98`).
- `DataDirectoryTests.cs`: regole della cartella dati.
- `[LX]tests/InfoPanel.App.Tests/AutostartExecTests.cs`: riga `Exec` dell'avvio automatico Linux.

Nel ramo Windows non ci sono progetti di test (`CLAUDE.md:192`, «No unit test projects currently exist») né file `.infopanel` di esempio.

### 7.2 Da chiedere all'amico

Una copia zippata di `%LOCALAPPDATA%\InfoPanel` **senza `auth.bin`** e senza `logs`, con almeno: un tasto rapido con due modificatori, un profilo con gruppo, uno trascinato su un secondo schermo, un `.infopanel` esportato. Risolve i dubbi D1, D2, D3, D4.

### 7.3 Test da scrivere

1. Andata e ritorno su ogni file di prova: nessun elemento perso, secondo salvataggio identico byte per byte.
2. Predefiniti: `<Settings/>` vuoto deve dare tutti i valori delle tabelle 3.3 e 3.4.
3. Elementi sconosciuti conservati; modello sconosciuto che non impedisce il caricamento degli altri dispositivi.
4. Tasti del cronometro ancora presenti dopo lettura, modifica di altro e scrittura.
5. Migrazioni: 114 con immagine assoluta; Turing 8.8" con id `USB\VID_1CBE&PID_0088\…`; Turing con PID `A088` che diventa Lian Li; Lian Li già presente non duplicato.
6. Guasti: `settings.xml` troncato con `.bak` buono; `profiles.xml` troncato (elementi e risorse devono restare); file degli elementi rotto (risorse intatte); disco pieno durante la scrittura.
7. Attesa unificata con orologio finto: dieci modifiche in 400 ms producono una sola scrittura.
8. Operazioni dell'editor: una tabella di casi per riga della sezione 3.14, compresi gruppo bloccato, bordi, blocco contiguo di selezionati.
9. Annulla/ripeti: 51+ passi, ritorno all'elenco vuoto, ripeti svuotato da una nuova modifica, selezione ripristinata.
10. Importazione: archivio con `assets\x.png`, con `assets/x.png`, con `assets/../../x`, senza `DisplayItems.xml`, con nomi in maiuscolo.
11. Riconoscimento dei dispositivi: tabella di id e posizioni per ogni regola, compreso il divieto di ripiego per `HID\`.
12. Scelta dello schermo con elenchi finti di monitor.

## 8. Dubbi e punti non chiari

- **D1 — Separatore dei modificatori nei tasti rapidi. Rischio alto.** `ModifierKeys` è un enum a flag scritto da `XmlSerializer`. Il port Linux assume `Control, Alt` con la virgola (`[LX]src/InfoPanel.Core/Models/HotkeyBinding.cs:12-16`, `HotkeyManager.cs:150`, `DevicesPage.axaml.cs:537`). Per quanto so del runtime .NET, `XmlSerializer` separa invece i flag con uno **spazio** (`Alt Control`) e non accetta la virgola: in tal caso il port Linux legge male i file Windows e un file scritto con la virgola renderebbe illeggibile l'intero `settings.xml` alla versione C#. Non verificato nel repo. In lettura accettare entrambi; per la scrittura serve un file vero.
- **D2 — Nomi doppi dell'enum `Key`** (per esempio `Return`/`Enter`, `Prior`/`PageUp`): non so quale nome scrive il serializzatore. Accettarli tutti in lettura e conservare il testo originale in scrittura.
- **D3 — A capo.** I file di prova hanno LF perché scritti su Linux; su Windows mi aspetto CRLF. Irrilevante per la lettura.
- **D4 — Ordine e nomi non coperti dai file di prova**: posizione di `TargetWindow` e `TriggerProcessNames`, contenuto di `HotkeyBindings`, elementi figli delle famiglie diverse da Thermalright, forma di `assets\` negli archivi prodotti su Windows.
- **D5 — Enum sconosciuto che annulla il file**: comportamento dedotto. Finché vale, un file scritto da Rust non deve contenere nomi che la versione C# non conosce, se si vuole poter tornare indietro. Vale anche per `SensorType.Hwmon` scritto da Linux.
- **D6 — Salvataggio alla chiusura.** `Cleanup` aspetta in modo bloccante, sul thread dell'interfaccia, un'operazione asincrona che potrebbe aver bisogno dello stesso thread (`ConfigModel.cs:1160`, `:612`). Possibile attesa di 5 s e perdita delle modifiche dell'ultimo mezzo secondo. Non verificabile senza eseguirlo.
- **D7 — Primo avvio.** Il caricamento in sottofondo del profilo appena creato (`SharedModel.cs:147`) può finire dopo l'aggiunta delle due scritte e svuotare la collezione (`:286`). Il file sarebbe corretto (`App.xaml.cs:375` salva subito), ma il pannello apparirebbe vuoto fino al riavvio, e un salvataggio nel frattempo perderebbe le scritte. Da osservare su Windows.
- **D8 — Dispositivi legati a un profilo eliminato**: nessun codice azzera `ProfileGuid` quando il profilo sparisce; il comportamento del pannello va cercato nella zona USB.
- **D9 — Migrazione da 1.1.4**: non so se esistano ancora utenti con quei file. Si può implementare senza riscrivere i file e senza bloccare l'avvio.
- **D10 — Convivenza delle due versioni.** La versione C# e quella Rust userebbero la stessa cartella e la stessa attività pianificata `InfoPanel`. Aperte insieme si sovrascriverebbero `settings.xml` a vicenda; il controllo di altre istanze confronta solo il nome del processo (`App.xaml.cs:265-268`).
- **D11 — Gestori senza menu.** `MenuItemSavePosition_Click` e `MenuItemConfig_Click` esistono (`DisplayWindow.xaml.cs:1103-1115`) ma nessun file XAML li richiama: la voce «salva posizione» sull'overlay oggi non risulta raggiungibile. Decidere se reintrodurla.
- **D12 — Salvataggio all'apertura della pagina Profili.** Che l'evento `Checked` scatti durante il collegamento ai dati è conoscenza di WPF, non letta nel repo. Si verifica guardando se la data di `profiles.xml` cambia aprendo la pagina.

## 9. Verifica

Seconda lettura del 2026-12-24, sui soli sorgenti (nessuna compilazione né esecuzione).

**Quanto è stato ricontrollato.** Il documento conteneva 468 citazioni con numero di riga. I file del perimetro Windows e il loro corrispettivo Linux in `Persistence` e `Stores` sono stati riletti per intero, i modelli dei dispositivi Linux per differenza; gli altri file nelle righe citate. In tutto circa 450 affermazioni puntuali riscontrate sul sorgente (stima, non un conteggio uno per uno). Tabelle dei valori predefiniti, numeri di riga dei campi, nomi degli enum, VID/PID Lian Li, tempi e soglie sono risultati esatti, salvo quanto segue.

**Non ricontrollati**: il contenuto di `DataDirectoryTests.cs`; le affermazioni segnate «(dedotto)» sul comportamento di .NET e WPF; i crate della sezione 6.3; la stima della sezione 6.5.

**Affermazioni sbagliate o fuorvianti, corrette: 10**

1. 3.4: mancava il nome `TrofeoVision686` di `ThermalrightPanelModel`; un file vecchio che lo contiene sarebbe stato rifiutato.
2. 3.4: `RuntimeProperties.Name` era attribuito a tutte le famiglie; Turing e LianLi non ce l'hanno.
3. 3.4: «se è già noto si aggiorna la posizione» ometteva che per LianLi si aggiorna anche `Model`.
4. 2.2 e 3.19: le modifiche a profili ed elementi non avvengono tutte sul thread dell'interfaccia; il trascinamento scrive dal thread degli overlay.
5. 3.13: le eccezioni del `Debouncer` non sono sempre ingoiate.
6. 3.12: «ogni nuova modifica svuota il ripeti» non vale partendo dall'elenco vuoto.
7. 3.14: la duplicazione di un gruppo non sposta i figli e non conserva tutte le proprietà.
8. 3.14: la regola «indice destinazione + 1» vale in un solo verso.
9. 3.2: i file di prova vengono dalla v1 per Linux, non da Windows.
10. 5: la migrazione dei sensori Linux finisce su disco, tramite `AppHost`.

**Lacune colmate**

- ordine completo degli elementi di `settings.xml`; radice di `Profile.xml`; nomi di enum noti solo a Linux (3.2);
- `TargetFrameRate` dei pannelli Jl e Jonsbo appena scoperti; la priorità di riconoscimento non vale fra dispositivi; il driver Thermalright riscrive `Model` (3.4);
- regole dei tasti rapidi, posizione salvata ma non usata, `Vmax` non selezionabile (3.3);
- altezza della finestra non ripristinata (3.3); casi dell'abbinamento stretto dello schermo (3.5);
- limiti della migrazione Lian Li su Windows rispetto a Linux; versioni oltre 131 (3.7);
- modifica non salvata se l'azione collegata fallisce (3.9); `SaveProfiles` scrive tutti i profili (3.8);
- copia automatica: esito falso, copia che sopravvive al «Save» della pagina Profili, stato non scambiato fuori dal Design (3.11);
- casi in cui un passo di annullamento si perde o si duplica (3.12); «Save» entro 100 ms (3.13);
- importazione ed esportazione che falliscono in silenzio, estensione in maiuscolo, voci di cartella (3.15);
- l'host dei plugin della versione C# è `InfoPanel.exe` stesso (3.1); differenze Linux su nomi delle voci, nome del file esportato, stato dei moduli (5).

**Windows contro Linux.** Dove divergono sul formato, la fonte da seguire è Windows, perché i file da leggere sono i suoi. Linux è la scelta migliore per `.bak` conservato, lettura completa prima dell'uso e migrazione Lian Li con tasti rapidi; Windows per scrittura sicura degli elementi e copia di `JpegQuality`. Quale dei due sorgenti sia più recente non si ricava dai file.

**Dubbi che il codice non scioglie**: D1 e D2 (testo dei tasti nel file, il più rischioso), D3 e D4 (serve un file scritto su Windows), D5, D6, D7, D12 (serve un'esecuzione su Windows), D9 (serve sapere quali versioni usano gli utenti).
