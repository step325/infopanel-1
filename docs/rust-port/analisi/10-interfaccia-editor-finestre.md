# 10 — Interfaccia: editor dei profili e finestre di visualizzazione

Convenzioni di questo documento:

- I percorsi Windows sono relativi a `InfoPanel/` dentro la radice del repo. Quelli Linux iniziano con `L:` e sono relativi a `.reference/InfoPanel-linux/src/InfoPanel.App/`.
- Abbreviazioni usate nei riferimenti:
  - `DW` = `Views/DisplayWindow.xaml.cs`, `DWX` = `Views/DisplayWindow.xaml`
  - `DM` = `DisplayWindowManager.cs`
  - `SM` = `Models/SharedModel.cs`
  - `PD` = `Drawing/PanelDraw.cs`
  - `VC/` = `Views/Components/`
  - `DI` = `VC/DisplayItems.xaml.cs`, `DIX` = `VC/DisplayItems.xaml`
  - `DP` = `Views/Pages/DesignPage.xaml`
  - `HK` = `Services/GlobalHotkeyService.cs`, `FM` = `Services/ForegroundAppMonitor.cs`
- **[lib]** segna un'affermazione che riguarda il comportamento di WPF, Win32 o di una libreria e che non è scritta nel codice del repo: va controllata prima di usarla.
- «Tela» = superficie del profilo, in pixel del profilo. «Overlay» = la finestra sul desktop che mostra un profilo.

Questo documento non ripete ciò che è già in:

- `01-modello-elementi.md`: campi, effetti dei setter, gruppi e selezione (§3.10), tempi (§3.11);
- `02-configurazione-persistenza.md`: copia automatica (§3.11), annulla/ripeti (§3.12), operazioni di `SharedModel` (§3.14), import/export (§3.15);
- `03-disegno.md`: guide (§3.14), chi chiama il disegno e con quali pixel (§3.15).

Nessuna build e nessun test sono stati eseguiti: tutto viene dalla lettura del codice.

---

## 1. Perimetro

### Windows, file della zona

| File | Righe `.xaml` / `.cs` | Stato |
|---|---:|---|
| `Views/DisplayWindow` | 51 / 1168 | usato: finestra overlay **e tela di modifica** |
| `DisplayWindowManager.cs` | 178 | usato: thread e dizionario delle finestre |
| `DisplayWindowThread.cs` | 72 | **mai usato** (rg trova solo la definizione) |
| `Utils/ScreenHelper.cs` | 150 | usato: elenco monitor, spostamento in pixel |
| `Utils/ForegroundWindowHelper.cs` | 119 | usato: programma in primo piano |
| `Services/ForegroundAppMonitor.cs` | 180 | usato: profili legati a un programma |
| `Services/GlobalHotkeyService.cs` | 336 | usato: scorciatoie globali |
| `Services/UndoManager.cs` | 263 | usato: dettagli nel doc 02 |
| `VC/DisplayItems` | 486 / 946 | usato: elenco ad albero, trascinamento, salva/annulla |
| `VC/DisplayItemView` | 143 / 29 | usato: riga dell'elenco |
| `VC/CommonProperties` | 135 / 135 | usato: frecce, passo, X/Y |
| `VC/Text/TextProperties` | 318 / 285 | usato |
| `VC/Text/SensorProperties` | 349 / 257 | usato |
| `VC/Text/TableSensorProperties` | 92 / 30 | usato |
| `VC/Text/DateTimeProperties` | 282 / 170 | usato |
| `VC/Text/Masking.cs` | 249 | solo un riferimento commentato |
| `VC/Chart/BarProperties` | 373 / 38 | usato |
| `VC/Chart/DonutProperties` | 276 / 38 | usato |
| `VC/Chart/GraphProperties` | 393 / 31 | usato |
| `VC/Custom/CustomProperties` + `GaugePropertiesVM.cs` | 357 / 184 + 27 | usato: gauge a immagini |
| `VC/Image/ImageProperties` | 532 / 82 | usato |
| `VC/Shape/ShapeProperties` | 318 / 32 | usato |
| `VC/Group/GroupProperties` | 42 / 37 | usato |
| `VC/Guide/GuideProperties` | 82 / 15 | usato |
| `VC/Sensors/CommonActions` | 64 / 111 | usato: aggiunta elementi semplici |
| `VC/Sensors/SensorActions` | 87 / 501 | usato: aggiunta elementi da sensore, sostituzione |
| `VC/Sensors/HwInfoSensors` | 155 / 197 | usato |
| `VC/Sensors/LibreSensors` | 120 / 149 | usato |
| `VC/Sensors/PluginSensors` | 155 / 171 | usato |
| `ViewModels/Components/` (4 file) | 50+35+35+225 | usato: nodi degli alberi sensori |
| `VC/ProcessPickerControl` | 57 / 96 | usato: scelta del programma |
| `VC/ProfilePageItemView` | 84 / 138 | usato: scheda del profilo |
| `VC/PanelItemTemplateSelector.cs` | 22 | usato |
| `VC/PluginBrowserControl`, `PluginDetailControl`, `PluginInstalledControl`, `PluginProperties`, `StarRatingDisplay` | 269/80, 320/75, 22/12, 458/157, 14/75 | usati: zona plugin, qui solo citati |
| `VC/Menu`, `VC/WebServer/WebServerSettings`, `VC/Profile/GlobalSettings` | 46/62, 79/46, 30/28 | rg non trova usi fuori dai propri file |
| `docs/USER_GUIDE.md` (radice del repo) | 710 | guida utente, con voci che il codice non realizza (§3.17) |

Letti anche perché necessari, ma di altre zone: `Models/SharedModel.cs` (1287), `Views/Pages/DesignPage.xaml(.cs)` (525/54), `Views/Pages/ProfilesPage.xaml(.cs)`, `Models/Profile.cs` (276), `Models/DisplayItem.cs`, `GroupDisplayItem.cs`, `GuideDisplayItem.cs`, `Models/HotkeyBinding.cs`, `Utils/Debouncer.cs`, `Utils/FpsCounter.cs`, `Utils/DisplayNameHelper.cs`, `ViewModels/ProfilesViewModel.cs`, `Resources/app.manifest`, `Program.cs`, `../InfoPanel.Views.Skia/SKElement.cs` e `SKGLElement.cs`, parti di `App.xaml.cs`, `Models/ConfigModel.cs`, `Models/Settings.cs`, `Views/Windows/MainWindow.xaml.cs`, `Views/Pages/UsbPanelsPage.xaml.cs`, `Drawing/PanelDraw.cs`.

Gli XAML dei pannelli proprietà sono stati letti saltando gli attributi di sola impaginazione (margini, colonne).

### Linux, file della zona

| File (`L:`) | Righe | Contenuto |
|---|---:|---|
| `Designer/DesignCanvas.cs` | 629 | tela interna con zoom, maniglie, rettangolo di selezione |
| `Designer/DesignerSession.cs` | 351 | selezione, gesti, copia/incolla, ordine |
| `Designer/InspectorPanel.cs` | 1300 | pannello proprietà costruito da codice |
| `Designer/UndoManager.cs` | 223 | annulla a comandi |
| `Designer/DesignerSensorBinding.cs` | 39 | dal nodo sensore al legame dell'elemento |
| `Views/Pages/DesignerPage.axaml(.cs)` | 173 / 660 | pagina dell'editor |
| `Views/Controls/SkiaCanvas.cs` | 52 | controllo Skia |
| `Views/DisplayWindow.axaml(.cs)` | 16 / 450 | overlay |
| `DisplayWindowManager.cs` | 106 | apertura e chiusura overlay |
| `Utils/ScreenHelper.cs` | 205 | monitor, connettori DRM |
| `Utils/SessionManager.cs` | 42 | distacco dal gestore di sessione X |
| `Services/HotkeyManager.cs` | 250 | scorciatoie |
| `Services/ForegroundAppMonitor.cs` | 183 | profili per programma |
| `ViewModels/SensorTreeViewModel.cs` | 190 | albero sensori unico |
| `../InfoPanel.Platform/Hotkeys.cs`, `ForegroundApp.cs` | 37, 24 | interfacce di piattaforma |
| `../InfoPanel.Platform.Linux/X11GlobalHotkeyService.cs`, `X11ForegroundAppService.cs` | 271, 267 | realizzazioni X11 |
| `../../tests/InfoPanel.App.Tests/DesignerSessionTests.cs` | 271 | test del modello dell'editor |

---

## 2. Cosa fa

### 2.1 Per l'utente

**Editor.** L'utente sceglie un profilo e vede tre zone: in alto le schede dei sensori (HWiNFO, LibreHardwareMonitor, plugin) coi pulsanti per aggiungere elementi, a destra l'elenco degli elementi del profilo, in basso le proprietà dell'elemento selezionato.

**La particolarità più importante: nella versione Windows non c'è una tela dentro l'editor.** Il profilo si modifica direttamente sull'overlay, cioè sulla finestra vera che sta sul desktop. Lì si seleziona col tasto centrale, si trascina col sinistro, si sposta con le frecce e si cancella con Canc. Se il profilo non è attivo la finestra non esiste e si può lavorare solo coi numeri.

**Overlay.** Ogni profilo attivo ha una finestra senza bordi, che può essere trasparente, stare sopra le altre, essere trascinata e ridimensionata, ricordare il monitor e la posizione. Più profili possono stare aperti insieme. Un profilo può comparire solo quando un certo programma è in primo piano.

**Scorciatoie globali.** Combinazioni che funzionano da qualunque programma: cambiano il profilo mostrato da un pannello USB o comandano il plugin cronometro. Non agiscono sugli overlay.

### 2.2 Per il programmatore

```
thread interfaccia (WPF)                      thread "DisplayWindowThread" (uno per tutte)
├─ MainWindow / DesignPage                    ├─ DisplayWindow profilo A
│   ├─ alberi sensori (timer 1 s)             ├─ DisplayWindow profilo B
│   ├─ elenco elementi                        │    timer 1000/fps-1 ms → InvalidateVisual
│   └─ pannelli proprietà ──┐                 │    PaintSurface → PanelDraw.Run
├─ SharedModel (stato vivo) ◄┴── mouse/tasti ─┘
├─ GlobalHotkeyService (finestra messaggi)
└─ ConfigModel → Active/OpenGL → DisplayWindowManager
ForegroundAppMonitor (pool, ogni 800 ms) → apre/chiude finestre
```

- Lo stato condiviso è `SharedModel`: profilo scelto, elementi, selezione, passo di spostamento, gruppo sotto il trascinamento. I pannelli proprietà scrivono **direttamente** nelle proprietà degli elementi; ogni scrittura fa partire l'attesa di 400 ms che crea il passo di annullamento (SM:193-225).
- Il disegno legge copie immutabili dell'elenco, ma gli elementi dentro sono gli stessi oggetti vivi: una modifica si vede al fotogramma successivo.
- L'overlay modifica `X`, `Y` dal **proprio** thread e la selezione dal thread dell'interfaccia (DW:894, 1015-1031). È fonte di corse (§3.5).

---

## 3. Dettaglio tecnico

### 3.1 Creazione dell'overlay

Proprietà della finestra:

| Proprietà | Valore | Riferimento |
|---|---|---|
| Bordo | `WindowStyle="None"` | DWX:24 |
| Sfondo | `Transparent` | DWX:15 |
| Barra delle applicazioni | `ShowInTaskbar="False"` | DWX:22 |
| Sempre in primo piano | legata a `Profile.Topmost` | DWX:23 |
| Larghezza, altezza | legate a `Profile`, sola andata | DWX:11-12 |
| Massimo | 10000 × 10000 | DWX:13-14 |
| Cornice | altezza titolo 0, angoli 0, vetro 0, **bordo di ridimensionamento 10** | DWX:26-32 |
| Ridimensionabile | `CanResize` se `Profile.Resize`, altrimenti `NoResize` | DW:65-102 |

Al caricamento (DW:104-126):

1. aggiunge `WS_EX_TOOLWINDOW` (0x80) e toglie `WS_EX_APPWINDOW` (0x40000): la finestra non compare in Alt+Tab (DW:109, 1165);
2. toglie `WS_MAXIMIZEBOX` (0x10000), così Windows non la aggancia ai bordi dello schermo (DW:112, 1164);
3. aggancia la procedura di finestra per `WM_GETMINMAXINFO` (0x0024) e porta la misura massima trascinabile a 10000 × 10000 (DW:1121-1139);
4. la posiziona, avvia il timer e chiama `Activate()`: **ruba il fuoco** al programma attivo.

**Valori predefiniti del profilo** (`Models/Profile.cs:69-268`): 600×400, `Drag` e `Resize` accesi, `Topmost` spento, `OpenGL` spento, `Active` acceso, sfondo `#FFFFFFFF`, `FontScale` 1.33, `FontSize` 26, colore testo `#FF000000`, `WindowX`/`WindowY` 0, `StrictWindowMatching` spento, `TriggerProcessNames` nullo.

**Privilegi**: il manifesto chiede `requireAdministrator` e dichiara `PerMonitorV2` (`Resources/app.manifest`). Conseguenze [lib]: le scorciatoie arrivano anche sopra finestre elevate; non si possono trascinare file da Esplora risorse, che gira senza privilegi, dentro la finestra.

### 3.2 Trasparenza, OpenGL, clic passante

`InjectSkiaElement` (DW:241-288) sceglie il controllo una volta sola, all'apertura:

| `Profile.OpenGL` | `AllowsTransparency` | Controllo | Trasparenza |
|---|---|---|---|
| spento | `true` | `SKElement` (CPU, `WriteableBitmap`) | sì, per pixel |
| acceso | `false` | `SKGLElement` (OpenGL 2.1) | **no** |

Se la creazione OpenGL fallisce il codice mette `Profile.OpenGL = false` (DW:266-270). Questo cambia il profilo in memoria e, tramite `ConfigModel.cs:339-368`, fa ricreare la finestra. La versione di GL è 2.1 e il ridisegno è a richiesta (`../InfoPanel.Views.Skia/SKGLElement.cs:40`). `Program.cs:23-26` toglie a OpenTK il controllo sul thread principale perché le finestre nascono su un thread secondario.

**Clic passante**: non esiste come funzione. rg su `WS_EX_TRANSPARENT`, `WS_EX_LAYERED` e `IsHitTestVisible` non trova nulla nel codice dell'app. In modalità CPU i pixel con alfa zero lasciano comunque passare il clic alla finestra sotto [lib]: un overlay con sfondo trasparente è quindi cliccabile solo dove c'è disegno. Chi riscrive deve riprodurre questo effetto o decidere altro (§6.5).

### 3.3 Ciclo di disegno

- Intervallo `(1000 / TargetFrameRate) - 1` ms (DW:128-146); `TargetFrameRate` vale 15 (`Models/Settings.cs:173`) ed è riletto quando cambia (DW:611-617).
- Alla scadenza, se un ridisegno è già in attesa si salta; altrimenti si accoda a priorità **Background**, sotto l'input. Il commento spiega il motivo: con fotogrammi pesanti la finestra diventava impossibile da trascinare (DW:430-457).
- Il disegno pulisce la tela e chiama `PanelDraw.Run(Profile, g, cacheHint: "DISPLAY-{Guid}", fpsCounter)` con `SkiaGraphics(canvas, Profile.FontScale)` (DW:469-487).
- Riquadro prestazioni: se `ShowFps`, fascia alta 15 px `#84000000`, testo Consolas 10 `#FF00FF00`, forma `{CPU|OpenGL} | FPS n | n ms` (PD:119-138). `FpsCounter` aggiorna ogni 0.5 s (`Utils/FpsCounter.cs`).

### 3.4 Pixel e DPI

`Profile.Width/Height` e `WindowX/Y` sono **pixel fisici**. WPF ragiona in unità da 1/96 di pollice, quindi il codice converte di continuo:

- `MaintainPixelSize`: `Width = pixel / M11`, `Height = pixel / M22` (DW:343-363). Chiamata a ogni cambio di DPI e a **ogni spostamento** (DW:303-327).
- Punto del mouse nel profilo = posizione WPF × DPI (DW:382-393).
- Ridimensionamento dell'utente: 300 ms dopo l'ultimo cambio scrive `Profile.Width/Height = round(ActualWidth × DPI)` (DW:97-101, 290-301, 329-380). Bandierine per non scambiare le proprie correzioni per gesti dell'utente: `_isDpiChanging`, `_isProgrammaticSizeChange`, `_isLoaded` (DW:293).

In Rust, con una finestra Win32 e DPI per monitor v2, coordinate e misure sono già fisiche: tutta questa parte sparisce.

### 3.5 Mouse sull'overlay

**Tasto sinistro premuto** (DW:874-954), se non c'è già un trascinamento:

1. se il punto cade in un elemento selezionato e visibile → trascinamento elementi;
2. altrimenti deseleziona tutti;
3. se non resta selezione e `Profile.Drag` è acceso → `DragMove()`, cioè sposta la finestra; alla fine salva `TargetWindow` (rettangolo e nome del monitor) e `WindowX/Y` relativi a quel monitor (DW:916-937);
4. se c'è selezione, memorizza per ogni elemento lo scarto `MouseOffset = punto − (X, Y)` e parte il trascinamento (DW:943-952).

**Il clic sinistro non seleziona mai.** Chi viene da altri editor si aspetta il contrario.

*Corsa da non copiare*: la deselezione del passo 2 è accodata sul thread dell'interfaccia (DW:894-897), ma il conteggio al passo 3 è letto subito (DW:902). Se la deselezione non è ancora avvenuta, il primo clic fuori dalla selezione avvia un trascinamento degli elementi invece dello spostamento della finestra. Il trascinamento si annulla al primo movimento con selezione vuota (DW:1041-1045), quindi all'utente sembra che «il primo clic non funzioni».

**Tasto centrale premuto** (DW:955-1033), solo se il profilo è quello scelto nell'editor:

- cerca dall'alto verso il basso (ordine inverso dell'elenco), dentro i gruppi, saltando elementi e gruppi nascosti;
- `ContainsPoint` ruota il punto all'indietro attorno al centro dell'elemento (`Models/DisplayItem.cs:175-197`);
- senza Ctrl o Maiusc **sinistri** la selezione diventa solo quell'elemento; con uno dei due si aggiunge. Non c'è il «togli dalla selezione» e i tasti destri non contano (DW:1013);
- clic sul vuoto → nessuna selezione.

**Rettangolo di selezione**: non esiste su Windows.

**Movimento** (DW:1036-1101), algoritmo completo:

```
passo  = SharedModel.MoveValue
p      = punto in pixel del profilo (f64)
se Maiusc (sinistro o destro) premuto:
    se blocco == Nessuno:
        dx, dy = p − origine
        se |dx| >= 4 oppure |dy| >= 4:
            blocco = Orizzontale se |dx| >= |dy|, altrimenti Verticale
    Orizzontale → p.y = origine.y ;  Verticale → p.x = origine.x
altrimenti: blocco = Nessuno
per ogni elemento selezionato, visibile e non bloccato:
    x = tronca(p.x − scarto.x)                 // verso zero
    x = arrotonda_pari(x / passo) * passo      // Math.Round
    (stesso per y)
    (x, y) = aggancio_guide(x, y, elemento)
    X, Y = arrotonda_pari(x), arrotonda_pari(y)
aggiorna gruppo sotto il trascinamento
```

La soglia 4.0 è `AxisLockThreshold` (DW:54). Ogni elemento si aggancia per conto proprio, quindi in una selezione multipla le distanze reciproche possono cambiare.

**Aggancio alle guide** (DW:401-428), soglia 5.0 (`GuideSnapThreshold`, DW:63):

```
per ogni guida di primo livello, visibile, diversa dall'elemento:
    a = Rotation · π / 180 ;  n = (−sin a, cos a)
    d = (x − guida.X)·n.x + (y − guida.Y)·n.y
    se |d| <= 5: correzione += −d · n
```

Tre conseguenze: si aggancia l'**origine** dell'elemento, non i bordi o il centro; la guida è trattata come retta infinita, `Length` non conta; le guide dentro un gruppo sono ignorate.

**Rilascio** (DW:703-713): applica il gruppo bersaglio e azzera lo stato. Il codice non cattura il mouse: se si rilascia fuori dalla finestra il rilascio va perso e il trascinamento resta attivo. In Rust usare la cattura.

**Un trascinamento = un passo di annullamento** solo grazie all'attesa di 400 ms: se l'utente si ferma più di 400 ms senza rilasciare, i passi diventano due.

### 3.6 Entrare e uscire dai gruppi trascinando

Regole complete (DW:720-824):

1. *Elementi trascinati*: selezionati, visibili, non gruppi, non bloccati, il cui gruppo non è a sua volta selezionato.
2. *Bersaglio*: rettangolo unione dei trascinati contro il rettangolo di ogni gruppo di primo livello visibile e non bloccato, calcolato **senza** i trascinati. Vince l'**ultimo** in elenco, cioè quello disegnato più in alto. È evidenziato in arancione, `#FFFFA500`, spessore 3 (PD:103-115).
3. *Al rilascio*, per ogni trascinato: gruppo di partenza bloccato → resta; c'è un bersaglio → entra lì; tocca ancora il proprio gruppo → resta; altrimenti → primo livello.
4. Lo spostamento mette in fondo al nuovo contenitore ed espande il gruppo (SM:690-718).

I rettangoli dei gruppi ignorano la rotazione dei figli (SM:671-683). Un gruppo vuoto non ha rettangolo e si può riempire solo dall'elenco. Se si trascina **tutto** il contenuto di un gruppo, il rettangolo senza i trascinati è nullo: gli elementi escono dal gruppo anche per uno spostamento minimo (segue da DW:805-807).

### 3.7 Tastiera

| Dove | Tasti | Effetto | Riferimento |
|---|---|---|---|
| overlay | Canc | cancella (uno o molti) | DW:665-701 |
| overlay | frecce | spostano di `MoveValue` tutti i selezionati visibili, **anche bloccati**; solo al rilascio, quindi senza ripetizione | DW:680-699 |
| finestra principale | Ctrl+Z | annulla | `Views/Windows/MainWindow.xaml.cs:110-148` |
| finestra principale | Ctrl+Y, Ctrl+Maiusc+Z | ripete | come sopra |
| finestra principale | Canc | cancella | come sopra |

Nella finestra principale i tasti non agiscono se il fuoco è in una casella di testo. Ridurre a icona la finestra o lasciare la pagina dell'editor toglie la selezione (`MainWindow.xaml.cs:98`, `Views/Pages/DesignPage.xaml.cs:26-29`).

### 3.8 Passo, griglia, evidenziazioni

- **Passo**: `MoveValue` vale 5 (SM:525-526); il pulsante lo cicla 1 → 5 → 10 → 20 → 1 (`VC/CommonProperties.xaml.cs:85-105`). Non è salvato.
- **Griglia**: `ShowGridLines` acceso, `GridLinesSpacing` 20, colore `#1A808080` (`Models/Settings.cs:46-52`); minimo 5 nella pagina impostazioni (`Views/Pages/SettingsPage.xaml:390`). Linee a `i × spazio + 0.5` (PD:50-72). **È indipendente dal passo**: gli elementi si agganciano a multipli di `MoveValue`, non alle linee che si vedono.
- **Selezione**: rettangolo `#FF00FF00`, spessore 2, acceso 600 ms e spento 400 (`Settings.cs:43`, PD:74-95), ruotato come l'elemento e ritagliato alla tela (PD:141-198).
- Griglia, selezione e bersaglio si disegnano solo se il profilo è quello scelto, c'è una selezione e non è un'anteprima. Vengono disegnati da `PanelDraw` stesso, quindi compaiono in ogni consumatore che non passa `preview`; per l'elenco dei consumatori vedi doc 03 §3.15. In Rust è meglio disegnarli in un livello separato, solo nell'editor e nell'overlay.

### 3.9 Elenco degli elementi

**Struttura**: una riga per elemento; i gruppi si espandono e contengono un elenco annidato. In cima all'elenco = disegnato per primo = **sotto**. Il port Linux ha invertito l'ordine mostrato.

**Riga** (`VC/DisplayItemView.xaml`): icona del tipo, nome, icona della sorgente, `X, Y`, lucchetto, casella visibile (contrario di `Hidden`). **Riga di gruppo** (DIX:29-136): in più il numero di elementi e il menu «Delete Group and Children».

**Ricerca** (DI:164-217): il testo si divide sugli spazi; ogni termine deve comparire, senza distinzione di maiuscole, nel nome o nel tipo (`Kind`). Un gruppo resta visibile se corrisponde il nome o almeno un figlio; in quel caso si espande, ma i figli non sono filtrati.

**Selezione** (DI:509-651): semplice, Ctrl per aggiungere o togliere, Maiusc per l'intervallo. Selezionare un gruppo seleziona tutti i figli. Senza Ctrl o Maiusc gli altri si deselezionano.

**Trascinamento nell'elenco** (DI:742-944):

| Caso | Esito |
|---|---|
| su sé stesso | vietato |
| da un gruppo bloccato verso fuori | vietato; riordino interno permesso |
| dentro un gruppo bloccato | vietato |
| un gruppo dentro un gruppo | vietato |
| gruppi ed elementi mescolati verso un gruppo | vietato |
| elementi sopra la riga di un gruppo | entrano in fondo, il gruppo si espande |
| altrove | inserimento nella posizione indicata |

**Pulsanti** (DIX:298-352): in cima, su, giù, in fondo, duplica, elimina. In cima e in fondo sono attivi solo con un elemento. Le regole delle operazioni sono nel doc 02 §3.14.

**Interruttori del profilo** (DIX:176-216), attivi solo se il profilo è `Active`: OpenGL, riquadro prestazioni, corrispondenza stretta del monitor, sempre in primo piano, trascinabile, ridimensionabile.

**Salvataggio** (DI:402-429): Salva scrive profili **ed** elementi, poi azzera «modificato»; Annulla; Ripeti; Ricarica torna al file e svuota la cronologia. Il pulsante diventa «Save*» quando ci sono modifiche (DI:102-114). La domanda «Restore Unsaved Changes» compare una volta per profilo per esecuzione (DI:116-162).

### 3.10 Aggiunta di elementi

Regola comune (SM:547-576): il nuovo elemento entra nel gruppo selezionato, o nel gruppo dell'elemento selezionato, se non è bloccato; altrimenti va in fondo al primo livello. Poi diventa l'unico selezionato. Posizione iniziale 100, 100 (`Models/DisplayItem.cs:122,131`).

| Pulsante | Tipo creato e valori | Riferimento |
|---|---|---|
| Testo | `TextDisplayItem` «Custom Text», font, misura e colore del profilo | `VC/Sensors/CommonActions.xaml.cs:17-29` |
| Immagine | `ImageDisplayItem` «Image» | 31-38 |
| Orologio | `ClockDisplayItem` «Clock», font del profilo, maiuscolo | 40-54 |
| Calendario | `CalendarDisplayItem` «Calendar», idem | 56-69 |
| Forma | `ShapeDisplayItem` «Shape» | 71-78 |
| Gruppo | `GroupDisplayItem` «New Group», spostato subito dopo l'elemento selezionato: sono **due passi** di annullamento | 80-95 |
| Guida | `GuideDisplayItem` «Guide», X = W/2, Y = H/2, `Length` = min(W, H) | 97-109 |
| Sensore come testo | `SensorDisplayItem`, font del profilo, unità del sensore | `VC/Sensors/SensorActions.xaml.cs:37-101` |
| Nodo hardware Libre come testo | `TextDisplayItem` col nome dell'hardware | 73-82 |
| Grafico | `GraphDisplayItem` tipo `LINE` | 283-324 |
| Barra | `BarDisplayItem` | 326-366 |
| Ciambella | `DonutDisplayItem` | 368-408 |
| Gauge | `GaugeDisplayItem` | 410-450 |
| Immagine legata a sensore | `SensorImageDisplayItem` 100×100 | 452-499 |
| Immagine web da plugin | `HttpImageDisplayItem` 100×100 | `VC/Sensors/PluginSensors.xaml.cs:144-157` |
| Tabella da plugin | `TableSensorDisplayItem`, `TableFormat` del sensore | 159-169 |

**Sostituisci sensore** (`SensorActions.xaml.cs:103-281`): sull'elemento selezionato imposta nome, `SensorName`, tipo di sorgente, identificativi e unità, lasciando l'aspetto. È attivo per gli elementi legati a un sensore. `TableSensorDisplayItem` deriva da `TextDisplayItem`, quindi la sostituzione di una tabella è trattata a parte, solo da plugin.

**Manca il trascinamento di un sensore sulla tela**, che la guida invece descrive (§3.17).

### 3.11 Alberi dei sensori

Tre schede, stesso schema. Un timer da 1 s rilegge l'elenco ma ricostruisce l'albero **solo se cambia il numero** di sensori (`HwInfoSensors.xaml.cs:20-21, 113-114`; `LibreSensors.xaml.cs:93-94`; `PluginSensors.xaml.cs:92-93`). I nodi spariti non vengono tolti; uno scambio a numero pari non si vede.

| Scheda | Livelli | Identificativo della foglia |
|---|---|---|
| HWiNFO | sensore padre (`ParentUniqueID`) → tipo di lettura (saltato per `Other` e `None`) → lettura | `UniqueID`, `ParentID`, `ParentInstance`, `SensorID`, `RemoteIndex` |
| Libre | hardware (il padre, se c'è) → tipo → sensore | `Identifier` |
| Plugin | plugin → contenitore → voce | `Id` |

- HWiNFO ha un menu delle connessioni: locale (−1) e remote per `RemoteIndex`; per le remote toglie dal nome il prefisso `[..] ` (`HwInfoSensors.xaml.cs:61-170`).
- Sotto l'albero: nome, valore e unità, identificativi esadecimali; aggiornati ogni secondo.
- Se HWiNFO o Libre non sono disponibili compare una pagina di aiuto (DP:50-148).
- Icone per tipo: `ViewModels/Components/TreeItem.cs:50-146`.
- Non c'è ricerca.

### 3.12 Pannelli delle proprietà

Il pannello dipende dal tipo del **primo** elemento selezionato, anche in selezione multipla (DP:429-515). Le modifiche valgono solo per quello. A destra c'è sempre `CommonProperties`: le frecce muovono **tutti** i selezionati di `MoveValue`, le caselle X e Y solo il primo. Senza selezione compare una guida rapida.

**Composizione per tipo** (DP:429-515):

| Tipo | Pannelli |
|---|---|
| `GroupDisplayItem` | gruppo |
| `GaugeDisplayItem` | gauge |
| `SensorDisplayItem` | testo + sensore |
| `TableSensorDisplayItem` | testo + tabella |
| `ClockDisplayItem`, `CalendarDisplayItem` | testo + data e ora |
| `TextDisplayItem` | testo |
| `ImageDisplayItem` e derivati | immagine |
| `GraphDisplayItem`, `BarDisplayItem`, `DonutDisplayItem` | il proprio |
| `ShapeDisplayItem`, `GuideDisplayItem` | il proprio |

**Campi.** La colonna limiti riporta quelli **dell'interfaccia**; il modello di solito non li impone, quindi un file può contenere valori fuori limite e vanno accettati. «—» = nessun limite nello XAML.

*Testo* (`VC/Text/TextProperties.xaml`):

| Campo | Limiti | Riga |
|---|---|---|
| `Name` (è il testo) | — | 17 |
| `Underline`, `Strikeout`, `RightAlign`, `Uppercase`, `Wrap`, `Ellipsis`, `CenterAlign`, `Marquee`, `GlowEnabled` | sì/no | 29-53 |
| `Font`, `FontStyle` | famiglie e stili installati | 66-89 |
| `Width` («Fixed Width», 0 = libera) | ≥ 0 | 113-116 |
| `MarqueeSpacing` | ≥ 0, visibile con `Marquee` | 129-132 |
| `MarqueeSpeed` | 1–1000 | 146-148 |
| `Color` | selettore con alfa | 183 |
| `FontSize` | — ; il modello rifiuta ≤ 0 (`Models/TextDisplayItem.cs:28-41`) | 195-198 |
| `GlowColor` | selettore | 220 |
| `GlowBlendMode` | `SrcOver`, `Screen`, `Plus`, `Overlay`, `SoftLight`, `HardLight` (`TextProperties.xaml.cs:44-52`) | 230-231 |
| `GlowRadius` | 2–20, imposto anche dal modello (`TextDisplayItem.cs:149-153`) | 260-262 |
| `Rotation` | −180–180 | 290-292 |

Attenzione: aprire il pannello può **modificare** l'elemento. Se il font non è installato il codice prova a ricavare la famiglia di base, e converte i vecchi `Bold`/`Italic` in `FontStyle` (`TextProperties.xaml.cs:93-215`). Un avviso sulle prestazioni del bagliore compare una volta per esecuzione (243-283).

*Sensore* (`VC/Text/SensorProperties.xaml`):

| Campo | Limiti | Riga |
|---|---|---|
| `SensorName` e identificativi | sola lettura | 29, 112-118 |
| `AbsoluteAddition`, `ShowName`, `ShowUnit`, `ShowThousandsSeparator`, `AutoScale`, `SeparateUnitWithSpace` | sì/no | 49-89 |
| `ValueType` | enum | 96 |
| `MultiplicationModifier` + `DivisionToggle` | ≥ 1 | 140-148 |
| `AdditionModifier` | — | 171-175 |
| `Precision` + `OverridePrecision` | 0–3 | 207-218 |
| `Unit` + `OverrideUnit` | testo | 241-246 |
| `Threshold1`, `Threshold2` | ≥ 0 | 277-282, 317-322 |
| `Threshold1Color`, `Threshold2Color` | selettore | 300, 340 |

*Tabella* (`TableSensorProperties.xaml`): `SensorName` (27), `ShowHeader` (47), `MaxRows` (58-61), `TableFormat` testo libero (71).

*Data e ora* (`DateTimeProperties.xaml`): `Format` a ogni tasto (37). Modelli pronti più «Custom» (`DateTimeProperties.xaml.cs:92-109`), pulsanti che inseriscono i segnaposto .NET e i separatori, anteprima ogni secondo, scritta «Invalid format». Per il rischio sul calendario con formato non valido vedi doc 01 §3.6.

*Barra* (`VC/Chart/BarProperties.xaml`):

| Campo | Limiti | Riga |
|---|---|---|
| `Width`, `Height`, `CornerRadius` | — | 50-84 |
| `Color`; `Frame`+`FrameColor`; `Background`+`BackgroundColor`; `Gradient`+`GradientColor` | — | 101-165 |
| `FlipX` | sì/no | 195 |
| `MinValue`, `MaxValue`, `AutoValue` | min e max disattivi con `AutoValue` | 230-259 |
| `Threshold`+`ThresholdColor`, `Threshold2`+`Threshold2Color` | — | 280-331 |
| `Rotation` | −180–180 | 346-348 |

*Ciambella* (`DonutProperties.xaml`): `Radius` (43-45), `Thickness` (59-61), colori e interruttori (80-123), `Span` 1–360 (136-138), `Rotation` −180–180 (164-166), `MinValue`/`MaxValue`/`AutoValue` (235-264).

*Grafico* (`GraphProperties.xaml`): `Width`, `Height` (46-63), `FlipX` (78), `Color`, `Fill`, `Frame`, `Background` con colori (89-153), `Type` (193), `Step` (213-215), `Thickness` (228-230), minimo/massimo/automatico (252-280), due soglie con colore (301-352), `Rotation` (367-369).

*Immagine* (`VC/Image/ImageProperties.xaml`):

| Campo | Limiti | Riga |
|---|---|---|
| percorso | sola lettura, pulsante di scelta file | 58 |
| `RtspUrl` | — | 92 |
| `HttpUrl`, `RefreshInterval` | ≥ 0, anche nel modello (`Models/ImageDisplayItem.cs:157`) | 115, 130-133 |
| `Width`, `Height` (0 = misura propria) | ≥ 0 | 165-184 |
| `Scale` | 1–200 | 205-207 |
| `Rotation` | −180–180 | 232-234 |
| `Volume` | 0–100 | 261-263 |
| `Layer`+`LayerColor` | — | 297-304 |
| `Name`, `Type`, `Cache`, `ShowPanel` | — | 327, 341, 367, 378 |
| immagine da sensore: `ValueType`, `Threshold1` («mostra da»), `Threshold2` («nascondi oltre») | ≥ 0 | 441-512 |

La scelta del file **copia** l'originale in `%LOCALAPPDATA%\InfoPanel\assets\{Guid profilo}\`, sovrascrivendo un omonimo, e imposta il percorso relativo; estensioni jpg, jpeg, png, svg, gif, webp, mp4, mkv, webm, avi, mov (`ImageProperties.xaml.cs:21-70`).

*Gauge* (`VC/Custom/CustomProperties.xaml`): `MinValue`, `MaxValue` (30-45), `Width`, `Height` (58-75), `Rotation` −180–180 (85-87), `Scale` 5–200 (114-116), `AnimationSpeed` ≥ 0 (142-145), `FlipX` (157), elenco immagini (218-227). Aggiungere immagini **sostituisce** tutto l'elenco, fino a 101 file jpg, jpeg, png, gif (`CustomProperties.xaml.cs:64-107`); poi si possono spostare ed eliminare (120-184).

*Forma* (`VC/Shape/ShapeProperties.xaml`): `Name` (25), `Width`, `Height` ≥ 1 (45-64), `CornerRadius` (88-90), `ShowFrame`+`FrameColor`+`FrameThickness` ≥ 1 (110-129), `ShowFill`+`FillColor` (152-160), `Type` (174), `Rotation` −180–180 (185-187), `ShowGradient`, `GradientType` (219-221), `GradientAngle` −180–180 (240-242), `GradientAnimationSpeed` 0–3600 (267-269), `GradientColor`, `GradientColor2` (304-313).

*Guida* (`VC/Guide/GuideProperties.xaml`): `Name` (21), `Length` ≥ 1 (33-36), `Color` (51), `Rotation` −180–180 (58-60). *Gruppo* (`VC/Group/GroupProperties.xaml`): `Name` fino a 20 caratteri (22-24), `IsLocked` (32).

**Numeri scritti a mano**: vari pannelli leggono il testo con `double.TryParse` nella lingua del sistema, quindi in italiano la virgola è il separatore decimale. In Rust accettare sia virgola sia punto.

### 3.13 Monitor e posizione

- Elenco: `EnumDisplayMonitors` + `GetMonitorInfo` → nome `\\.\DISPLAYn`, rettangolo, area di lavoro, primario (`Utils/ScreenHelper.cs:108-135`).
- Nome leggibile: `QueryDisplayConfig` (`Utils/DisplayNameHelper.cs`). Etichetta: `nome  LxA @ X,Y  (primary)  [DISPLAYn]`, primario in testa (`ViewModels/ProfilesViewModel.cs:32-41`).
- Si salva `TargetWindow` {X, Y, Width, Height, DeviceName} (`Models/Profile.cs:10-37`) e `WindowX/Y` relativi all'angolo del monitor.

Scelta del monitor all'apertura (DW:838-872):

```
1. nome uguale E larghezza×altezza uguali
2. se non StrictWindowMatching: nome uguale
3. se non Strict: larghezza×altezza uguali
4. se non Strict: primo monitor dell'elenco
trovato → sposta a (Left + WindowX, Top + WindowY)
niente  → nascondi la finestra
```

- Riposiziona quando cambiano `TargetWindow`, `WindowX`, `WindowY`, `StrictWindowMatching` (DW:619-662) e quando cambia la configurazione degli schermi (DW:583-594).
- **Difetto**: una finestra nascosta al passo finale non viene più mostrata quando il monitor torna: il ramo «trovato» la sposta ma non chiama `Show()` (DW:859-867). L'unico `Show()` successivo è nella ricreazione della superficie OpenGL (DW:489-563). In Rust: se trovato, mostrare sempre.
- Pagina profili: cambio monitor → `WindowX/Y = 0` (`Views/Pages/ProfilesPage.xaml.cs:160-181`); ripristina posizione sul primario (183-192); riempi schermo → posizione 0 e misure del monitor (194-200, DW:596-609). I limiti di larghezza e altezza sono 0–10000 (`Views/Pages/ProfilesPage.xaml:340-360`).

### 3.14 Gestore delle finestre

- Un singleton con **un solo thread STA, non di sottofondo, per tutte** le finestre (DM:29-57) e un dizionario GUID → finestra.
- Mostra: se c'è già ma con `OpenGL` diverso chiude e ricrea; altrimenti `Show` + `Activate` (DM:59-90).
- Un'eccezione non gestita viene registrata e ignorata (DM:36-40).
- Chiusura totale: chiude tutte, ferma il thread, aspetta al massimo 5 s (DM:150-169).
- `ConfigModel` apre e chiude quando si aggiunge o toglie un profilo e quando cambiano `Active` o `OpenGL` (`Models/ConfigModel.cs:302-368`).
- Poiché il thread è uno solo, un profilo lento rallenta tutti gli overlay.

### 3.15 Profili legati a un programma

- `ProgramSpecificPanelsEnabled` spento, `HideOtherProfilesWhenProgramSpecificShown` acceso (`Models/Settings.cs:189,192`).
- Controllo ogni 800 ms (FM:20). Nome del processo: `GetForegroundWindow` → PID → `QueryFullProcessImageNameW`, senza estensione (`Utils/ForegroundWindowHelper.cs`).
- `TriggerProcessNames`: nomi separati da virgola; `.exe` facoltativo; senza distinzione di maiuscole (FM:60-96).

Visibilità (FM:98-149); `Active` è sempre necessario:

| Situazione | Si vedono |
|---|---|
| un profilo corrisponde, «nascondi gli altri» acceso | solo i corrispondenti |
| un profilo corrisponde, «nascondi gli altri» spento | corrispondenti + profili senza programma |
| nessuno corrisponde | solo profili senza programma |
| funzione spenta | tutti gli `Active` (FM:152-178) |

- Il monitoraggio parte solo se la funzione è accesa (`ConfigModel.cs:280, 483-493`). Se però il ciclo gira ancora mentre la funzione è spenta, il ramo FM:34-39 chiude anche i profili con programma, in contrasto con `ReconcileVisibilityToActiveOnly`. È una finestra breve; in Rust usare una sola funzione pura.
- `Profile_PropertyChanged` **ignora** `Active` e `OpenGL` per i profili con programma quando la funzione è accesa (`ConfigModel.cs:347-351`): se ne occupa il ciclo, entro 800 ms, ma il ciclo confronta solo «aperta o no» e quindi un cambio di `OpenGL` non ricrea la finestra già aperta.
- **Giochi a schermo intero**: nessuna gestione dedicata. Un overlay `Topmost` sta sopra i giochi in finestra senza bordi ma non sopra lo schermo intero esclusivo [lib]. In più ogni apertura chiama `Activate()` (DW:104-126) e può togliere il fuoco al gioco proprio quando il profilo compare.

Il selettore dei programmi elenca i processi con nomi unici e ordinati, filtro e doppio clic (`VC/ProcessPickerControl.xaml.cs`).

### 3.16 Scorciatoie globali

- Finestra solo messaggi `InfoPanel_HotkeyWindow` (HK:52-58); `RegisterHotKey` con `MOD_NOREPEAT` 0x4000; Alt 1, Ctrl 2, Maiusc 4, Win 8 (HK:30-34); messaggio `WM_HOTKEY` 0x0312 (HK:22).
- Almeno un modificatore obbligatorio (HK:177-182).
- A ogni modifica toglie e registra di nuovo tutto (HK:72-79, 118-132). Le registrazioni fallite sono segnate e scritte nel log (HK:194-200).
- Azione (HK:248-324): cerca il pannello per `DeviceType` e `DeviceId`, poi cambia il suo `ProfileGuid`. `DeviceLocation` è salvata ma non usata. Il cambio non viene salvato esplicitamente. Tipi gestiti: `Beada`, `Turing`, `LianLi`, `Thermalright`, `Vmax`; nell'interfaccia `Vmax` non si può scegliere (`Views/Pages/UsbPanelsPage.xaml.cs:291-325`).
- Cronometro: avvio, stop, azzera → azione del plugin `infopanel-stopwatch` (`Models/StopwatchHotkeySupport.cs:6`), configurate dal pannello del plugin (`VC/PluginProperties.xaml.cs:45-155`).
- Cattura (`UsbPanelsPage.xaml.cs:289-495`): ignora i soli modificatori; con Alt il tasto vero è in `SystemKey` [lib]; rifiuta combinazioni vuote, senza modificatore o doppie.
- **Formato salvato** (`Models/HotkeyBinding.cs:12-40`, `Models/Settings.cs:141-158`): `ModifierKeys` e `Key` sono enumerazioni WPF, scritte come testo, per esempio `Control Alt` e `F5`. Rust ha bisogno di una tabella nome WPF → codice virtuale. Il file Linux `../InfoPanel.Platform.Linux/X11GlobalHotkeyService.cs:207-256` contiene l'elenco dei nomi già gestito là, utile come base. Sul separatore dei modificatori vedi §8.

### 3.17 Guida utente contro codice

`docs/USER_GUIDE.md` descrive funzioni che **non esistono** nel codice Windows letto (righe 96-98, 125, 130-144, 193-197, 373): Ctrl+D per duplicare, Ctrl+clic sulla tela per la selezione multipla, frecce da 1 px, trascinare un sensore sulla tela, annullamento illimitato. Nel codice: duplica solo da pulsante, tasto centrale per selezionare, frecce di `MoveValue`, 50 passi circa.

Chi collauda leggendo la guida segnalerà queste differenze come errori: vanno decise prima (§6.8).

### 3.18 Difetti da non copiare

| Difetto | Dove |
|---|---|
| deselezione asincrona, primo clic a vuoto | DW:890-902 |
| finestra nascosta che non torna quando il monitor ricompare | DW:859-871 |
| nessuna cattura del mouse durante il trascinamento | DW:703-713 |
| le frecce spostano gli elementi bloccati | DW:680-699 |
| trascinare tutto il contenuto di un gruppo lo svuota | DW:805-807 |
| nuovo gruppo in due passi di annullamento | `CommonActions.xaml.cs:80-95` |
| selezionare un testo può modificarlo | `TextProperties.xaml.cs:93-215` |
| albero sensori aggiornato solo se cambia il numero | `HwInfoSensors.xaml.cs:113` |
| copie dei figli di un gruppo esattamente sopra gli originali; il gruppo copiato perde blocco e visibilità | SM:839-883, `GroupDisplayItem.cs:44-57` |
| timer dell'anteprima data e ora mai fermato | `DateTimeProperties.xaml.cs` |
| un errore OpenGL modifica il profilo dell'utente | DW:266-270 |

---

## 4. Inventario delle funzioni

Priorità per la prima versione Rust: **I** indispensabile, **U** utile, **T** trascurabile.

| ID | Funzione | Visibile | Sorgente | Legata a Windows | Priorità |
|---|---|---|---|---|---|
| 10-01 | Finestra overlay senza bordi | sì | DWX:11-32 | sì, finestra Win32/WPF | I |
| 10-02 | Trasparenza per pixel (modalità CPU) | sì | DW:241-288 | sì, finestra a livelli | I |
| 10-03 | Disegno con OpenGL, senza trasparenza | sì | DW:241-288 | sì, GLFW/WPF | T |
| 10-04 | Ripiego da OpenGL a CPU in caso di errore | sì | DW:266-270 | sì | T |
| 10-05 | Ricreazione superficie al cambio schermi | no | DW:489-594 | sì, `SystemEvents` | U |
| 10-06 | Sempre in primo piano | sì | DWX:23 | sì, `Topmost` | I |
| 10-07 | Fuori da Alt+Tab e barra applicazioni | sì | DW:109; DWX:22 | sì, stili estesi | I |
| 10-08 | Aggancio ai bordi di Windows disattivato | sì | DW:112 | sì, `WS_MAXIMIZEBOX` | U |
| 10-09 | Finestra fino a 10000 px oltre lo schermo | sì | DW:1121-1139 | sì, `WM_GETMINMAXINFO` | U |
| 10-10 | Trascinare la finestra col tasto sinistro | sì | DW:902-940 | sì, `DragMove` | I |
| 10-11 | Ridimensionare dal bordo di 10 px | sì | DWX:26-32; DW:290-380 | sì | U |
| 10-12 | Interruttori trascinabile e ridimensionabile | sì | DIX:176-216 | no | I |
| 10-13 | Pixel fisici a ogni DPI | sì | DW:303-393 | sì, DPI | I |
| 10-14 | Ciclo di disegno alla frequenza scelta | sì | DW:128-146, 430-487 | in parte | I |
| 10-15 | Riquadro FPS e tempo di disegno | sì | PD:119-138 | no | U |
| 10-16 | Elenco dei monitor con nome leggibile | sì | `ScreenHelper.cs:108-135`; `DisplayNameHelper.cs` | sì, API schermi | I |
| 10-17 | Assegnazione del profilo a un monitor | sì | `ProfilesPage.xaml.cs:160-181` | no | I |
| 10-18 | Ricerca del monitor salvato, anche stretta | sì | DW:838-872 | in parte, nomi `\\.\DISPLAYn` | I |
| 10-19 | Nascondi se il monitor manca | sì | DW:868-871 | no | U |
| 10-20 | Ripristina posizione | sì | `ProfilesPage.xaml.cs:183-192` | no | I |
| 10-21 | Riempi schermo | sì | DW:596-609 | no | U |
| 10-22 | Più overlay insieme | sì | DM:59-98 | no | I |
| 10-23 | Thread dedicato alle finestre | no | DM:29-57 | sì, STA | I |
| 10-24 | Apertura e chiusura da `Active` | sì | `ConfigModel.cs:302-368` | no | I |
| 10-25 | Chiusura ordinata all'uscita | no | DM:150-169 | no | I |
| 10-26 | Nome del programma in primo piano | no | `ForegroundWindowHelper.cs` | sì, user32/kernel32 | U |
| 10-27 | Profili legati a un programma | sì | FM:24-149 | no, regole pure | U |
| 10-28 | «Nascondi gli altri profili» | sì | FM:111-120 | no | U |
| 10-29 | Selettore dei processi in esecuzione | sì | `ProcessPickerControl.xaml.cs` | in parte | T |
| 10-30 | Scorciatoie globali per profilo del pannello | sì | HK:173-324 | sì, `RegisterHotKey` | U |
| 10-31 | Scorciatoie globali per il cronometro | sì | HK:248-324 | sì | T |
| 10-32 | Cattura e controllo della combinazione | sì | `UsbPanelsPage.xaml.cs:289-495` | in parte, nomi tasti WPF | U |
| 10-33 | Avviso di combinazione non registrata | sì | HK:194-206 | sì | U |
| 10-34 | Selezione sull'overlay col tasto centrale | sì | DW:955-1033 | no | I |
| 10-35 | Ricerca dell'elemento sotto il puntatore, con rotazione | no | DW:962-1008; `DisplayItem.cs:175-197` | no | I |
| 10-36 | Selezione aggiuntiva con Ctrl o Maiusc | sì | DW:1013 | no | I |
| 10-37 | Trascinamento degli elementi | sì | DW:941-1101 | no | I |
| 10-38 | Aggancio al passo | sì | DW:1082-1086 | no | I |
| 10-39 | Blocco asse con Maiusc | sì | DW:1051-1076 | no | U |
| 10-40 | Aggancio alle guide | sì | DW:401-428 | no | U |
| 10-41 | Entrare e uscire dai gruppi trascinando | sì | DW:720-824 | no | U |
| 10-42 | Evidenza del gruppo bersaglio | sì | PD:103-115 | no | U |
| 10-43 | Spostamento con le frecce | sì | DW:680-699 | no | I |
| 10-44 | Cancellazione con Canc | sì | DW:665-679; `MainWindow.xaml.cs:110-148` | no | I |
| 10-45 | Rettangolo lampeggiante di selezione | sì | PD:74-95 | no | I |
| 10-46 | Griglia visibile | sì | PD:50-72 | no | U |
| 10-47 | Elenco elementi con gruppi espandibili | sì | DIX:29-136 | no | I |
| 10-48 | Riga con icona, nome, posizione, sorgente | sì | `DisplayItemView.xaml` | no | I |
| 10-49 | Ricerca nell'elenco | sì | DI:164-217 | no | U |
| 10-50 | Mostra e nascondi elemento | sì | `DisplayItemView.xaml:141` | no | I |
| 10-51 | Blocca e sblocca elemento o gruppo | sì | DIX:29-136 | no | U |
| 10-52 | Selezione multipla e a intervallo nell'elenco | sì | DI:509-651 | no | I |
| 10-53 | Riordino per trascinamento nell'elenco | sì | DI:742-944 | no | U |
| 10-54 | Su e giù | sì | SM:726-832 | no | I |
| 10-55 | In cima e in fondo | sì | SM:903-959 | no | U |
| 10-56 | Duplica | sì | SM:839-883 | no | I |
| 10-57 | Elimina uno o molti | sì | SM:578-636 | no | I |
| 10-58 | Elimina gruppo e contenuto | sì | DIX:29-136 | no | U |
| 10-59 | Annulla e ripeti | sì | SM:306-378 | no | I |
| 10-60 | Salva, ricarica, segno «modificato» | sì | DI:102-114, 402-429 | no | I |
| 10-61 | Proposta di ripristino della copia automatica | sì | DI:116-162 | no | U |
| 10-62 | Stato della copia automatica | sì | DIX:371-450 | no | T |
| 10-63 | Aggiungi testo | sì | `CommonActions.xaml.cs:17-29` | no | I |
| 10-64 | Aggiungi immagine | sì | 31-38 | no | I |
| 10-65 | Aggiungi orologio e calendario | sì | 40-69 | no | I |
| 10-66 | Aggiungi forma | sì | 71-78 | no | I |
| 10-67 | Aggiungi gruppo | sì | 80-95 | no | U |
| 10-68 | Aggiungi guida | sì | 97-109 | no | U |
| 10-69 | Aggiungi sensore come testo | sì | `SensorActions.xaml.cs:37-101` | no | I |
| 10-70 | Aggiungi grafico, barra, ciambella | sì | 283-408 | no | I |
| 10-71 | Aggiungi gauge | sì | 410-450 | no | U |
| 10-72 | Aggiungi immagine legata a sensore | sì | 452-499 | no | U |
| 10-73 | Aggiungi immagine web e tabella da plugin | sì | `PluginSensors.xaml.cs:144-169` | no | U |
| 10-74 | Sostituisci sensore | sì | `SensorActions.xaml.cs:103-281` | no | I |
| 10-75 | Albero HWiNFO con connessioni remote | sì | `HwInfoSensors.xaml.cs:61-170` | la sorgente sì | I |
| 10-76 | Albero LibreHardwareMonitor | sì | `LibreSensors.xaml.cs:59-140` | la sorgente sì | I |
| 10-77 | Albero dei plugin | sì | `PluginSensors.xaml.cs:58-140` | no | I |
| 10-78 | Valore e identificativi del sensore scelto | sì | `HwInfoSensors.xaml.cs:186-190` | no | U |
| 10-79 | Aiuto se la sorgente non è disponibile | sì | DP:50-148 | no | U |
| 10-80 | Frecce, passo e X/Y nel pannello comune | sì | `CommonProperties.xaml.cs` | no | I |
| 10-81 | Proprietà del testo | sì | `TextProperties.xaml` | elenco font | I |
| 10-82 | Migrazione di font e grassetto/corsivo | no | `TextProperties.xaml.cs:93-215` | elenco font | U |
| 10-83 | Bagliore del testo e avviso | sì | `TextProperties.xaml:220-277` | no | U |
| 10-84 | Testo scorrevole | sì | `TextProperties.xaml:129-166` | no | U |
| 10-85 | Proprietà del sensore | sì | `SensorProperties.xaml` | no | I |
| 10-86 | Proprietà della tabella | sì | `TableSensorProperties.xaml` | no | U |
| 10-87 | Proprietà di data e ora con modelli e anteprima | sì | `DateTimeProperties.xaml(.cs)` | formati .NET | I |
| 10-88 | Proprietà della barra | sì | `BarProperties.xaml` | no | I |
| 10-89 | Proprietà della ciambella | sì | `DonutProperties.xaml` | no | I |
| 10-90 | Proprietà del grafico | sì | `GraphProperties.xaml` | no | I |
| 10-91 | Proprietà dell'immagine e scelta del file | sì | `ImageProperties.xaml(.cs)` | finestra di dialogo | I |
| 10-92 | Volume, RTSP, video | sì | `ImageProperties.xaml:92, 261-281` | no | T |
| 10-93 | Proprietà del gauge ed elenco immagini | sì | `CustomProperties.xaml(.cs)` | finestra di dialogo | U |
| 10-94 | Proprietà della forma e gradienti | sì | `ShapeProperties.xaml` | no | I |
| 10-95 | Proprietà di guida e gruppo | sì | `GuideProperties.xaml`, `GroupProperties.xaml` | no | U |
| 10-96 | Selettore colore con alfa | sì | MahApps nei pannelli proprietà | sì, controllo WPF | I |
| 10-97 | Scheda profilo: anteprima, attivo, esporta, elimina | sì | `ProfilePageItemView.xaml.cs` | no | I |
| 10-98 | Navigazione, dettaglio e valutazione dei plugin | sì | `PluginBrowserControl`, `PluginDetailControl`, `StarRatingDisplay` | no | T |
| 10-99 | Opzioni dei plugin installati | sì | `PluginProperties.xaml(.cs)` | no | U |

---

## 5. Cosa cambia nel port Linux

**Aggiunte**

- Tela interna: zoom 0.1–8 (`L:Designer/DesignCanvas.cs:45-46`), rotella con Ctrl ×1.15 (472), adatta alla finestra, spostamento con Spazio, maniglie di 8 px (47), rettangolo di selezione, clic sinistro che seleziona.
- Scorciatoie (526-562): frecce 1 px, 10 con Maiusc; Canc; Ctrl+A, C, V, D, Z, Y, S; PagSu e PagGiù per l'ordine, con Ctrl fino in fondo; Ctrl+0 e Ctrl+1; Alt sospende l'aggancio (393).
- Aggancio alla griglia **visibile** (`GridLinesSpacing`) invece che a `MoveValue`: il primo elemento si aggancia e gli altri seguono con lo stesso spostamento, quindi le distanze restano (`L:Designer/DesignerSession.cs:202-218`). È il comportamento da preferire.
- Annulla a comandi, fino a 200, con unione delle modifiche alla stessa proprietà (`L:Designer/UndoManager.cs:13, 21, 38, 166`). Un gesto intero è un solo passo.
- Copia e incolla in XML; albero dei sensori unico con ricerca (`L:Views/Pages/DesignerPage.axaml.cs:324-329`), aggiornato ogni 2 s (69).
- Riconosce più famiglie di pannelli nelle scorciatoie (`L:Services/HotkeyManager.cs:219`).

**Mancanti rispetto a Windows**: guide, ingresso nei gruppi per trascinamento, blocco asse, cancellazione e duplicazione dentro i gruppi, OpenGL per finestra.

**Differenze nei limiti**, da non copiare senza decisione: `Scale` 1–500 contro 1–200 e 5–200 (`L:Designer/InspectorPanel.cs:671, 1028`); modi del bagliore `SrcOver, Screen, Plus, Lighten, Multiply` contro i sei di Windows (485). Un file Windows con `Overlay` aperto nell'ispettore Linux mostra un altro valore.

**Overlay Linux**

- Tutto sul thread dell'interfaccia; un timer prepara il fotogramma condiviso e il disegno lo copia soltanto (`L:Views/DisplayWindow.axaml.cs:87, 114`).
- X11, anche sotto Wayland tramite XWayland; `WindowDecorations="None"`, sfondo trasparente (`L:Views/DisplayWindow.axaml:6-9`).
- Controlla che il monitor esista **prima** di creare la finestra (`L:Views/DisplayWindow.axaml.cs:347-357`).
- Lo spostamento usa `BeginMoveDrag`, che non blocca; la posizione si salva dall'evento di spostamento (208, 387).
- Monitor identificati dal nome del connettore (`DP-5`), quindi il `TargetWindow` di un file Windows non corrisponde per nome e ricade sulle dimensioni.

**Limiti di Wayland**: le scorciatoie arrivano solo quando ha il fuoco una finestra X11 (`../InfoPanel.Platform.Linux/X11GlobalHotkeyService.cs:75-79`); il programma in primo piano si vede solo se gira in X11 o XWayland (`X11ForegroundAppService.cs:100-103`). Il nome del processo viene dal primo argomento di `/proc/{pid}/cmdline`, così i giochi Proton mostrano il nome `.exe` (235-265).

**Struttura da riprendere**: le interfacce `IGlobalHotkeyService` e `IForegroundAppService`, con `IsAvailable` e un testo `Limitation` da mostrare all'utente (`../InfoPanel.Platform/Hotkeys.cs:20-36`, `ForegroundApp.cs`), si traducono bene in trait Rust.

---

## 6. Indicazioni per il Rust

### 6.1 Moduli

```
editor_core/     nessuna dipendenza da interfaccia o piattaforma, tutto collaudabile su Linux
  session.rs     profilo aperto, selezione, modificato
  commands.rs    Command { apply, revert, merge } e storia
  gesture.rs     inizio/movimento/fine/annulla del trascinamento
  snap.rs        passo, guide, blocco asse
  grouping.rs    bersaglio e cambio di contenitore
  order.rs       su, giù, cima, fondo, duplica
  hit.rs         elemento sotto il punto, rotazione
  viewport.rs    zoom e conversione vista ↔ profilo
editor_ui/       elenco, alberi sensori, pannelli proprietà
overlay/
  window.rs      trait OverlayWindow
  win32.rs       finestra propria
  x11.rs         dopo
  policy.rs      quali profili mostrare (pura)
  placement.rs   scelta del monitor (pura)
platform/        trait Monitors, GlobalHotkeys, ForegroundApp + win32, linux
```

### 6.2 Tipi

- `Selection`: insieme ordinato di GUID **fuori** dagli elementi. In C# `Selected` sta nell'elemento e obbliga a girare tutto l'elenco.
- `Command::{SetField, Move, Insert, Remove, Reorder, Reparent, Batch}`, ognuno col proprio inverso. Preferibile alle fotografie XML: elimina l'attesa di 400 ms, il caso del primo elemento non annullabile e la perdita della selezione.
- Pannelli proprietà **descritti da tabelle**: `Field { chiave, etichetta, tipo: Numero{min,max,passo} | Colore | Sì/No | Scelta | Testo | Font | File, visibile_se }`. I dati di §3.12 diventano righe di tabella e la stessa descrizione serve alla selezione multipla e ai test.
- `OverlayWindow { show, hide, set_rect, set_topmost, set_interactive, present(&[u8] BGRA premoltiplicato) }`.

### 6.3 Crate candidati (tutti da verificare)

| Uso | Candidato | Perché / dubbio |
|---|---|---|
| Interfaccia dell'editor | `egui`/`eframe`, `slint`, `iced` | servono alberi, elenchi lunghi, selettore colore con alfa, campi numerici, testo in più scritture. `egui` è il più rapido per pannelli fitti; aspetto lontano da Windows 11 |
| Finestra e input | `winit` | comodo per la finestra principale; la trasparenza per pixel dell'overlay va provata |
| Win32 | `windows` | overlay, monitor, scorciatoie, programma in primo piano |
| Scorciatoie | `global-hotkey` oppure Win32 diretto | sono poche righe: diretto è sufficiente su Windows |
| Finestre di dialogo | `rfd` | |
| Appunti | `arboard` | solo se si aggiunge copia/incolla |
| Area di notifica | `tray-icon` | zona della finestra principale |

### 6.4 Editor: proposta

Una tela interna come su Linux, **mantenendo** la modifica sull'overlay per chi è abituato. Motivi: funziona anche coi profili non attivi, permette lo zoom, si può collaudare senza Windows, evita di mescolare i gesti dell'editor con lo spostamento della finestra. Tutta la logica sta in `editor_core`, quindi la seconda superficie costa solo la traduzione degli eventi.

### 6.5 Overlay su Windows: proposta

Finestra Win32 propria su un thread dedicato, col ciclo dei messaggi separato dal disegno:

1. DPI per monitor v2 dal manifesto: tutte le misure diventano fisiche e §3.4 sparisce.
2. Trasparenza: `UpdateLayeredWindow` con bitmap BGRA premoltiplicata. I pixel con alfa zero lasciano passare il clic, come oggi [lib]. Costo: una copia dell'intera superficie per fotogramma, accettabile a 15 FPS; da misurare con profili grandi. Alternativa: DirectComposition.
3. `WM_NCHITTEST`: bordo di 10 px per il ridimensionamento se `Resize`; il resto area client, così l'editor riceve i clic.
4. Stili: `WS_POPUP`, `WS_EX_LAYERED`, `WS_EX_TOOLWINDOW`, `WS_EX_TOPMOST` se `Topmost`. Consigliato `SW_SHOWNOACTIVATE` all'apertura, per non rubare il fuoco. Attenzione: la finestra deve comunque ricevere la tastiera quando la si clicca per modificare.
5. `SetCapture` durante i trascinamenti.
6. `WM_DISPLAYCHANGE` e `WM_DPICHANGED`: riposizionare; **ignorare** il rettangolo suggerito dal cambio di DPI, perché le misure sono in pixel fisici.
7. Clic passante totale: `WS_EX_TRANSPARENT`. Funzione nuova; servirebbe un campo in più nel profilo, da scrivere in modo che il programma C# lo ignori.

`WS_EX_LAYERED` con `UpdateLayeredWindow` non riceve `WM_PAINT`: il fotogramma si presenta quando è pronto, che è proprio il modello del fotogramma condiviso del doc 03.

### 6.6 Trappole di traduzione

1. `Math.Round` è al pari: `f64::round_ties_even`. Con passo 10 e valore 25 il risultato è 20, non 30.
2. `(int)` tronca verso zero: per posizioni negative è diverso da `floor`.
3. `X`, `Y` sono interi e possono essere negativi o fuori dalla tela.
4. `MoveValue` e griglia sono due cose diverse. Se si unificano, dichiararlo.
5. L'ordine dell'elenco è dal fondo verso l'alto. Se l'interfaccia lo inverte, invertire anche «su» e «giù».
6. Nomi dei tasti WPF nel file: `D1` è la cifra 1, `Prior` è un sinonimo di `PageUp`, `Oem3` di `OemTilde`. Un nome sconosciuto va **conservato** alla riscrittura, non sostituito con `None`.
7. `\\.\DISPLAYn` cambia dopo aggiornamenti dei driver o cambi di cavo [lib]: tenere la ricaduta sulle dimensioni.
8. I limiti dell'interfaccia non sono limiti del modello: non correggere i valori alla lettura.
9. Le regole di visibilità girano su un thread e la configurazione su un altro: un solo proprietario dello stato e messaggi, niente blocchi condivisi fra finestre e interfaccia.
10. Aprire un pannello proprietà non deve scrivere nel modello (§3.12). La migrazione dei font va fatta al caricamento o al disegno.

### 6.7 Stima

| Parte | Righe Rust |
|---|---:|
| `editor_core` | 2000 |
| elenco, alberi, tela, barra strumenti | 2200 |
| pannelli proprietà a tabelle, colore, font, gauge | 2300 |
| overlay Win32, gestore, regole | 1300 |
| monitor, scorciatoie, programma in primo piano | 700 |
| test | 1500 |
| **Totale** | **10000** |

È una stima a occhio, con incertezza di circa il 25%. Esclude il disegno (doc 03), la persistenza (doc 02), le pagine dei plugin e il ramo X11, che richiederebbe altre 700 righe circa.

### 6.8 Ordine di lavoro consigliato

1. `placement.rs`, `policy.rs` e la finestra Win32 che mostra un profilo caricato da file: è la prima cosa che l'amico può provare.
2. Trascinamento e ridimensionamento della finestra, più profili, monitor.
3. `editor_core` con i test.
4. Elenco, aggiunta, pannelli di testo, sensore, barra, grafico, immagine.
5. Tela interna.
6. Gruppi, guide, gauge, tabelle.
7. Scorciatoie e profili per programma.

Decisioni aperte:

1. **Libreria per l'interfaccia**: condiziona tutto; conviene una prova di uno o due pannelli con `egui` e `slint`.
2. **Dove si modifica**: solo overlay, solo tela interna, o entrambi (proposto: entrambi).
3. **Clic sinistro**: seleziona, come negli altri editor e su Linux, o resta il tasto centrale.
4. **Fuoco all'apertura**: proposto non rubarlo.
5. **Clic passante** come opzione nuova del profilo.
6. **OpenGL**: proposto solo CPU nella prima versione, conservando il campo nel file.
7. **Annulla**: proposto a comandi.
8. **Frecce**: `MoveValue` come oggi, oppure 1 px e 10 con Maiusc come su Linux.
9. **Privilegi**: il C# chiede sempre l'amministratore. Con LibreHardwareMonitor in un processo a parte, forse basta che sia elevato quello.
10. **Scorciatoie sugli overlay** (mostra, nascondi, cambia profilo): oggi non esistono.

---

## 7. Come provarlo senza hardware

**Su Linux, senza finestre** (la parte più grande)

- Aggancio: tabelle di casi per passo 1, 5, 10, 20 con metà esatte e valori negativi; guide a 0, 90 e 45 gradi; due guide insieme; distanza 5.0 e 5.01.
- Blocco asse: 3.9 px non blocca, 4 blocca; parità orizzontale; rilascio di Maiusc.
- Gruppi: bersaglio con due gruppi sovrapposti, gruppo vuoto, bloccato, nascosto; uscita; trascinamento dell'intero contenuto.
- Ricerca dell'elemento: ordine, rotazione, figli di gruppo, nascosti.
- Comandi: per sequenze casuali, `annulla tutto` riporta l'XML di partenza e `ripeti tutto` quello finale. È il test col miglior rapporto fra costo e difetti trovati.
- I casi di `DesignerSessionTests.cs` del port Linux, da tradurre: elemento più in alto, selezione, rettangolo, gesto come passo unico, annullamento del gesto, cancellazione con indice originale, duplica, appunti, ordine, elementi bloccati.
- Scelta del monitor: elenco finto di monitor e le quattro regole, stretta e non; monitor che sparisce e torna.
- Visibilità per programma: tabella di §3.15.
- Nomi dei tasti: andata e ritorno di tutti i nomi, più uno sconosciuto.
- Descrizione dei pannelli: ogni campo salvato di ogni tipo ha una riga di tabella oppure sta in un elenco di esclusioni motivate. Intercetta i campi dimenticati.

**Su Linux, con finestra**: la pagina dell'editor gira anche qui se la libreria è multipiattaforma; l'overlay si può sostituire con una finestra normale.

**Wine**: può dire se la finestra si apre, ma trasparenza, DPI e scorciatoie possono comportarsi diversamente [lib]. Non vale come collaudo.

**Dall'amico, su Windows.** Lista breve, ognuna con esito sì/no e una schermata:

1. l'overlay appare nel monitor e nel punto giusti, senza Alt+Tab;
2. sfondo trasparente: si vede il desktop e il clic passa dove è vuoto;
3. sempre in primo piano sopra il browser e sopra un gioco in finestra senza bordi;
4. trascina, ridimensiona, chiudi, riapri: posizione conservata;
5. schermo al 125% o 150%: misure uguali alla versione C#;
6. due monitor con scale diverse; stacca e riattacca il secondo;
7. due profili insieme;
8. il fuoco resta al gioco quando compare un profilo legato al programma;
9. scorciatoia globale, anche con una combinazione già occupata;
10. lo stesso profilo aperto poi nel C# è intatto.

Un comando di diagnosi che scrive monitor, DPI, stili della finestra e scorciatoie registrate evita molte domande.

---

## 8. Dubbi e punti non chiari

1. **Clic sui pixel trasparenti**: il comportamento attuale viene da WPF e non è scritto nel codice. Da confermare sul C#, anche per i pixel quasi trasparenti.
2. **Superficie sopra il 100% di DPI**: `SKElement` moltiplica per il DPI una misura legata al profilo (`../InfoPanel.Views.Skia/SKElement.cs:102-119`); il doc 03 §3.15 ne deduce una superficie più grande del visibile. Da verificare con una schermata al 150%.
3. **Formato di `ModifierKeys` nel file**: il C# usa l'enum con più valori, e il serializzatore XML di .NET separa i flag con uno spazio [lib]; il port Linux documenta la forma con virgola, `Control, Alt` (`.reference/InfoPanel-linux/docs/PORTING-NOTES.md`, sezione Hotkeys). Leggere entrambe; per la scrittura serve un `settings.xml` vero.
4. **Immagini del gauge**: non è chiaro se spostare o togliere un'immagine generi sempre un passo di annullamento, perché la collezione non passa dal cambio di proprietà.
5. **Finestra nascosta che non torna** (§3.13): dedotto dal codice, non provato.
6. **Primo clic a vuoto** (§3.5): dedotto dall'ordine delle chiamate; la frequenza reale dipende dai tempi.
7. **Perché l'amministratore**: il manifesto lo impone per tutta l'app; il motivo probabile è LibreHardwareMonitor, ma non è scritto.
8. **`Menu`, `WebServerSettings`, `GlobalSettings`**: rg non trova usi; considerati morti.
9. **Voci della guida non realizzate** (§3.17): non si sa se siano funzioni tolte o mai fatte. Chiedere all'amico quali usa davvero.
10. **Uso reale di OpenGL**: senza trasparenza e con un solo thread, il vantaggio è dubbio. Se l'amico non lo usa, si può rimandare.
11. **Tasti con l'overlay appena aperto**: se non si ruba il fuoco, frecce e Canc funzionano solo dopo un clic sull'overlay. Da provare.
