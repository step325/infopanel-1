# 03 — Motore di disegno: come ogni elemento diventa pixel

Convenzioni di questo documento:

- I percorsi Windows sono relativi a `InfoPanel/` dentro la radice del repo. Quelli Linux iniziano con `L:` e sono relativi a `.reference/InfoPanel-linux/src/InfoPanel.Rendering/`.
- Abbreviazioni usate nei riferimenti:
  - `PD` = `Drawing/PanelDraw.cs`
  - `SG` = `Drawing/SkiaGraphics.cs`
  - `GD` = `Drawing/GraphDraw.cs`
  - `LI` = `Models/LockedImage.cs`
  - `CA` = `Utils/Cache.cs`
  - `DW` = `Views/DisplayWindow.xaml.cs`
- **[lib]** segna un'affermazione che riguarda il comportamento di una libreria o di .NET e che non è scritta nel codice del repo: va controllata prima di usarla.

---

## 1. Perimetro

### Windows, file della zona

| File | Righe | Stato |
|---|---:|---|
| `Drawing/PanelDraw.cs` | 965 | usato: ciclo principale e disegno per tipo |
| `Drawing/SkiaGraphics.cs` | 875 | usato: primitive |
| `Drawing/GraphDraw.cs` | 636 | usato: grafici, barre, ciambelle |
| `Drawing/GradientType.cs` | 12 | usato: enum |
| `Drawing/AcceleratedGraphics.cs` | 436 | **tutto commentato** (Direct2D) |
| `Drawing/CompatGraphics.cs` | 270 | **tutto commentato** (GDI+) |
| `Drawing/MyGraphics.cs` | 24 | **tutto commentato** (classe base delle due sopra) |
| `Models/LockedImage.cs` | 908 | usato: immagini, animazioni, SVG, video, immagini dei plugin |
| `Models/VideoBackgroundHelper.cs` | 85 | **mai chiamato** (vedi 3.13) |
| `Utils/Cache.cs` | 367 | usato: cache globale delle immagini |
| `Utils/TypedMemoryCache.cs` | 94 | usato |
| `Utils/FontCache.cs` | 34 | usato dall'editor, non dal disegno |
| `Utils/FpsCounter.cs` | 61 | usato |
| `PerformanceSettings.xaml` / `.xaml.cs` | 58 / 27 | **non raggiungibile** (vedi 3.15) |
| `Services/PanelDrawTask.cs` | 22 | usato: disegno fuori schermo |
| `Extensions/BitmapExtensions.cs` | 248 | **tutto commentato** (GDI+) |
| `Extensions/CanvasExtensions.cs` | 34 | usato: `DrawPicture` per SVG |
| `Extensions/DictionaryExtensions.cs` | 22 | usato dall'importazione SensorPanel |
| `Extensions/DoubleExtensions.cs` | 26 | usato dall'albero dei sensori |
| `Extensions/EnumExtensions.cs` | 28 | usato dall'interfaccia |
| `Extensions/PathExtensions.cs` | 30 | usato da plugin ed esportazione |
| `Extensions/SKBitmapComparison.cs` | 239 | usato dai pannelli Turing seriali |
| `Extensions/SKBitmapExtensions.cs` | 194 | usato: adattamento al pannello, segnaposto |
| `Extensions/StringExtensions.cs` | 42 | usato |
| `Extensions/WriteableBitmapExtensions.cs` | 44 | nessun chiamante trovato con rg |
| `Effects/DeeperColor.cs` / `.fx` / `.ps` | 52 / 8 / 1 | nessun chiamante trovato con rg |
| `../InfoPanel.Views.Skia/SKElement.cs` | 127 | usato: superficie CPU in WPF |
| `../InfoPanel.Views.Skia/SKGLElement.cs` | 207 | usato: superficie OpenGL in WPF |
| `../InfoPanel.Views.Skia/WPFExtensions.cs` | 136 | conversioni WPF |
| `../InfoPanel.Views.Skia/InfoPanel.Views.Skia.csproj` | 16 | |

### Windows, file letti fuori zona perché decidono cosa si disegna

`Models/TextDisplayItem.cs` (290), `TableSensorDisplayItem.cs` (109), `SensorDisplayItem.cs` (652), `ChartDisplayItem.cs` (653), `GaugeDisplayItem.cs` (422), `ImageDisplayItem.cs` (300), `HttpImageDisplayItem.cs` (202), `SensorImageDisplayItem.cs` (185), `ShapeDisplayItem.cs` (151), `GuideDisplayItem.cs` (57), `GroupDisplayItem.cs` (94), `DisplayItem.cs` (207), `SensorReading.cs` (52), `SensorReader.cs` (55), `Profile.cs` (276, valori predefiniti), `Views/DisplayWindow.xaml.cs` (1168), `Views/SkiaDisplayWindow.xaml.cs` (108, finestra di prova senza chiamanti), `Services/ProfilePreviewCoordinator.cs` (236), `Monitors/PluginProxies/ProxyPluginImage.cs` (106). Letti in parte: `DisplayWindowManager.cs`, `Services/*PanelDeviceTask.cs` (solo il ciclo di disegno), `Services/WebServerTask.cs`, `Models/Settings.cs`, `Models/SharedModel.cs`, `Views/Components/Text/TextProperties.xaml.cs`.

### Linux, `src/InfoPanel.Rendering`

| File | Righe | | File | Righe |
|---|---:|---|---|---:|
| `Drawing/PanelDraw.cs` | 962 | | `Gpu/GpuFrameRenderer.cs` | 326 |
| `Drawing/SkiaGraphics.cs` | 1062 | | `Gpu/GpuRendering.cs` | 243 |
| `Drawing/SkiaGraphics.GlowCache.cs` | 169 | | `Gpu/GpuDeviceCatalog.cs` | 199 |
| `Drawing/GraphDraw.cs` | 582 | | `Gpu/Egl.cs` | 100 |
| `Drawing/SharedFrameCache.cs` | 208 | | `Imaging/JpegEncoder.cs` | 280 |
| `Drawing/SharedFrameConsumer.cs` | 110 | | `Models/LockedImage.cs` | 1170 |
| `Drawing/LruResourceCache.cs` | 90 | | `Models/PluginImageSource.cs` | 50 |
| `Drawing/RenderContext.cs` | 77 | | `Utils/Cache.cs` | 203 |
| `Drawing/FramePacer.cs` | 41 | | `Utils/FpsCounter.cs` | 72 |
| `Drawing/PanelRenderer.cs` | 23 | | `Video/FfmpegVideoDecoder.cs` | 721 |
| `Extensions/*` (7 file) | 597 | | `Video/VideoScaleCache.cs` | 303 |
| `InfoPanel.Rendering.csproj` | 20 | | `Video/VideoHardwareDecoder.cs` | 135 |
| `Properties/AssemblyInfo.cs` | 3 | | `Video/VideoOutputSizePolicy.cs` | 83 |

Test letti: `tests/InfoPanel.App.Tests/{RenderCacheTests,SkiaNativeTests,GpuRenderingTests,FramePacerTests}.cs` per intero; di `JpegEncoderTests`, `VideoDecoderTests`, `VideoScaleCacheTests`, `VideoHardwareDecoderTests`, `SensorBindingTests` solo l'elenco dei casi.

---

## 2. Cosa fa

### Per chi usa il programma

Un **profilo** è una tela di dimensioni fisse in pixel (600×400 se non cambiata, `Models/Profile.cs:69,84`) con un colore di fondo e un elenco ordinato di elementi. Gli elementi si disegnano nell'ordine dell'elenco: l'ultimo sta sopra. Lo stesso profilo può comparire insieme in una finestra sul desktop, su uno o più pannelli USB, nella pagina web e nelle miniature dell'elenco profili.

Tipi di elemento e aspetto:

- **Testo, orologio, calendario, valore di sensore**: una riga con font, stile, colore, allineamento, larghezza massima con puntini, rotazione, bagliore attorno alle lettere e scorrimento orizzontale («marquee»).
- **Tabella**: righe e colonne fornite da un plugin.
- **Grafico** a linea o istogramma: storia del sensore, con riempimento, sfondo, cornice e colori diversi oltre due soglie.
- **Barra** e **ciambella**: valore attuale, con animazione morbida verso il nuovo valore.
- **Indicatore (gauge)**: una sequenza di immagini; il valore sceglie quale mostrare, con passaggio graduale fra due immagini vicine.
- **Immagine**: file, URL, flusso RTSP; fissa, animata, SVG o video; ridimensionata, ruotata, con velo di colore; le immagini da URL possono essere riscaricate a intervalli.
- **Immagine da sensore**: visibile solo quando il valore è dentro un intervallo.
- **Immagine HTTP**: l'indirizzo arriva da un sensore testuale; può anche essere un'immagine prodotta dal vivo da un plugin.
- **Forma**: dodici sagome con bordo, riempimento e sei tipi di gradiente animato.
- **Guida**: riga di riferimento per allineare.
- **Gruppo**: contenitore; disegna i figli.

Durante la modifica si vedono anche griglia, rettangoli lampeggianti di selezione e un rettangolo arancione sul gruppo di destinazione.

### Per chi scrive il programma

Il motore vero è uno solo: `PanelDraw.Run` scorre gli elementi e chiama le primitive di `SkiaGraphics`, che scrive su una tela Skia. La tela può essere:

1. una bitmap in memoria (pannelli USB, web, miniature);
2. la memoria di una `WriteableBitmap` WPF (finestra normale);
3. una superficie OpenGL (finestra con `OpenGL` attivo).

`AcceleratedGraphics` (Direct2D), `CompatGraphics` (GDI+) e `MyGraphics` sono commentati dalla prima all'ultima riga: **serve solo `SkiaGraphics`**. Non c'è nulla da portare delle altre.

Ogni consumatore ridisegna da zero il profilo intero a ogni fotogramma: su Windows non c'è condivisione tra finestra e pannelli, né un controllo «è cambiato qualcosa?».

---

## 3. Dettaglio tecnico

### 3.1 Il ciclo di un fotogramma

`PanelDraw.Run(profile, g, preview=false, scale=1, cache=true, cacheHint="default", fpsCounter=null)` — PD:32.

Ordine esatto:

1. Avvia un cronometro (PD:34).
2. Se `profile.BackgroundColor` è un colore valido, `Clear` con quel colore (PD:38-41). Se non è valido la tela **non** viene pulita.
3. Per ogni elemento della copia immutabile dell'elenco (`SharedModel.GetProfileDisplayItemsCopy`, PD:43): se `Hidden` salta, altrimenti `Draw` (PD:45-46).
4. Se non è anteprima, il profilo è quello selezionato e c'è almeno un elemento selezionato (PD:50):
   - griglia, se `ShowGridLines` (PD:52-72);
   - rettangoli di selezione, colore `SelectedItemColor`, visibili 600 ms e nascosti 400 ms, spessore 2 (PD:74-95).
5. Se non è anteprima, il profilo è selezionato e `DragHoverGroup` è un gruppo: rettangolo dei suoi limiti, colore `#FFFFA500`, spessore 3 (PD:103-115).
6. `fpsCounter.Update(ms trascorsi)` (PD:117).
7. Se `profile.ShowFps` e c'è un contatore: fascia in alto (PD:119-138), vedi sotto.

**Griglia.** `n = Width / GridLinesSpacing` in virgola mobile; righe per `i` da 1 finché `i < n`, a `x = i*spacing + 0.5`, spessore 1 (PD:57-71). Predefiniti: attiva, passo 20 (float), colore `#1A808080` (`Models/Settings.cs:46,49,52`); selezione `#FF00FF00` (`Models/Settings.cs:43`). L'interfaccia impone passo ≥ 5 (`Views/Pages/SettingsPage.xaml`, NumberBox `Minimum="5"`), ma il disegno no: con passo 0 letto dal file la divisione dà infinito e il ciclo non finisce. In Rust: se il passo è ≤ 0, non disegnare.

**Fascia FPS.** Rettangolo `#84000000` da (0,0) largo quanto il profilo e alto 15. Testo `Consolas`, stile `Regular`, corpo 10, colore `#FF00FF00`. A sinistra il nome del profilo a x=5; a destra `"{motore} | FPS {n} | {ms}ms"` allineato a destra in larghezza `Width-5`. Il motore è `OpenGL` se la tela ha un contesto GPU, altrimenti `CPU` (PD:121-137). La fascia compare solo nella finestra: pannelli e web non passano un `fpsCounter` (`Services/PanelDrawTask.cs:17`).

**`RectToPath`** (PD:141-198) prepara i rettangoli di selezione:

- area utile = tela ristretta di metà spessore per lato;
- se il rettangolo non interseca l'area e la rotazione è 0 → niente;
- crea il percorso e lo ruota attorno al proprio centro;
- se i limiti sono tutti fuori → niente; se sono tutti dentro → percorso com'è;
- altrimenti intersezione booleana col rettangolo dell'area utile.

### 3.2 Regole comuni in `Draw` (PD:200-673)

- `x = floor(X*scale)`, `y = floor(Y*scale)`, interi (PD:202-203). I negativi arrotondano verso il basso.
- Il tipo si sceglie con un `switch` in quest'ordine: gruppo, testo (e derivati), immagine (e derivate), gauge, grafico (e derivati), forma, guida (PD:205-667).
- **Gruppo**: disegna i figli non nascosti con le **loro** coordinate assolute. Il gruppo non ha una trasformazione propria: posizione e rotazione del gruppo sono ignorate (PD:207-215).
- Dopo il disegno, se non è anteprima, l'elemento è selezionato e non è un gruppo, si aggiunge `EvaluateBounds()` con la rotazione all'elenco delle selezioni (PD:669-672).
- Un'immagine con dimensione calcolata ≤ 0 esce con `return` invece di `break` (PD:260-263): in quel caso manca anche il rettangolo di selezione.
- **Nessun `try` per elemento su Windows**: un'eccezione in un elemento annulla il resto del fotogramma. Nella finestra viene catturata in `DW:483-486`; nei pannelli esce da `RenderSK`. Linux cattura per elemento, ma solo nel ciclo esterno di `Run` (`L:Drawing/PanelDraw.cs:42-56`): un'eccezione in un figlio fa saltare il resto del **suo gruppo**. In Rust conviene il comportamento Linux, esteso ai singoli figli.

Eccezioni raggiungibili con dati normali o quasi (da gestire senza panico):

| Causa | Dove |
|---|---|
| Colore del testo non valido: il setter aggiunge solo `#`, non controlla | `Models/TextDisplayItem.cs:88-105`, SG:278 |
| Colore di soglia del testo non valido (`Threshold1Color`, `Threshold2Color`): stesso setter senza controllo | `Models/SensorDisplayItem.cs:109-157`, SG:278 |
| `GlowColor` non valido e non vuoto: nessun controllo, nemmeno `#` aggiunto | `Models/TextDisplayItem.cs:155-156`, SG:219, SG:278 |
| `GridLinesColor` non valido nelle impostazioni (solo col profilo selezionato) | `Models/Settings.cs:52`, SG:125 |
| Immagine troncata o fotogramma che `SKCodec` non decodifica con `Success` (vale anche `IncompleteInput`): `GetSKBitmapFromSK` restituisce `null` e `SKImage.FromBitmap(null)` lancia [lib], **a ogni fotogramma**. Linux salta solo quell'immagine (`L:Models/LockedImage.cs:437-446`) | LI:461-465, LI:727-750 |
| Ciambella con `Width` < 2: raggio −1, `Math.Clamp(thickness, 0, -1)` lancia | GD:545, SG:441 |
| Istogramma con `maxValue` < 0: `Math.Clamp(v, 0, maxValue)` lancia | GD:394 |
| Colonna negativa in `TableFormat` (`-1:50`) | PD:853-860 |
| Immagine espulsa dalla cache mentre un altro thread la usa: `ObjectDisposedException` | LI:535-538, LI:641 |

Non possono invece lanciare i colori di grafici, barre e ciambelle (`Color`, `FillColor`, `FrameColor`, `BackgroundColor`, `ThresholdColor`, `Threshold2Color`) né `LayerColor`: il setter prova `SKColor.Parse` e, se fallisce, **tiene il valore precedente** (`Models/ChartDisplayItem.cs:181-338, 457-481, 527-551`; `Models/ImageDisplayItem.cs:198-222`). Le forme e la guida usano `TryParse` al momento del disegno: colore non valido = parte non disegnata (PD:622, 637, 654); se è non valido solo un colore del gradiente, si disegna in tinta unita (PD:624-631, 639-646).

#### Rettangolo di selezione per tipo (`EvaluateBounds`)

È il rettangolo che lampeggia e quello usato per i clic; non coincide sempre con i pixel disegnati:

| Tipo | Limiti | Riferimento |
|---|---|---|
| Testo e derivati | vedi 3.3 | `Models/TextDisplayItem.cs:192-202` |
| Tabella valida | larghezza = somma di `larghezza + 10`; altezza = altezza di «A» × (`MaxRows` + intestazione), **anche se le righe sono meno**; il bagliore non è contato | `Models/TableSensorDisplayItem.cs:55-106` |
| Grafico, barra, ciambella | `X, Y, Width, Height` | `Models/ChartDisplayItem.cs:391-399` |
| Gauge | con `Width` **e** `Height` diversi da 0 restituisce quelli **senza applicare `Scale`**, mentre il disegno la applica (PD:372-373); se uno dei due è 0 usa la misura dell'immagine corrente per `Scale` e ignora l'altro | `Models/GaugeDisplayItem.cs:353-374` |
| Immagine | misura calcolata, con `Scale`, senza troncamento | `Models/ImageDisplayItem.cs:287-291` |
| Forma | `X, Y, Width, Height`; la metà esterna del bordo resta fuori | `Models/ShapeDisplayItem.cs:126-129` |
| Guida | `Length` × 10, centrato in `(X, Y)` | `Models/GuideDisplayItem.cs:9, 32-35` |
| Gruppo | vuoto; per il rettangolo arancione si unisce `EvaluateBounds()` dei figli visibili, **senza la loro rotazione**; un gruppo annidato conta come `(0,0,0,0)` e può quindi estendere l'unione fino all'origine [lib] | `Models/GroupDisplayItem.cs:59-62`, `Models/SharedModel.cs:671-683` |

### 3.3 Testo

#### Dati (`Models/TextDisplayItem.cs`)

| Campo | Predefinito | Riga |
|---|---|---:|
| `Font` | prima famiglia installata | 12 |
| `FontStyle` | `""` | 26 |
| `FontSize` | 20 (≤ 0 ignorato) | 28-41 |
| `Bold`, `Italic`, `Underline`, `Strikeout` | false | 43-76 |
| `Color` | `#000000` | 87 |
| `RightAlign`, `CenterAlign` | false | 108, 111 |
| `Uppercase` | false (usato solo da orologio e calendario, righe 238 e 275) | 113 |
| `Wrap` | **true** | 125 |
| `Ellipsis` | **true** | 128 |
| `Width`, `Height` | 0 = automatico | 131, 134 |
| `Marquee`, `MarqueeSpeed`, `MarqueeSpacing` | false, 50, 40 | 137-143 |
| `GlowEnabled` | false | 146 |
| `GlowRadius` | 8, limitato a 2..20 | 148-153 |
| `GlowColor` | `#000000` | 156 |
| `GlowBlendMode` | `SrcOver` | 160 |

`Profile.FontScale` vale 1.33 se non cambiato (`Models/Profile.cs:145`) e moltiplica ogni corpo (SG:274).

#### Corpo e misure in pixel (`DrawNormalText`, PD:947-962)

- `fontSize = floor(FontSize * scale)`, intero; il corpo effettivo è `fontSize * FontScale` in virgola mobile.
- `drawWidth = (int)(Width*scale)`, `drawHeight = (int)(Height*scale)` (troncati).
- `Height` **non limita** il testo e non lo taglia: entra solo nel centro di rotazione (SG:192-202).

#### Composizione (`DrawStringCore`, SG:254-292)

Il testo passa per `Topten.RichTextKit.TextBlock` (versione 0.4.167, `InfoPanel.csproj:265`):

```
EllipsisEnabled = Ellipsis
MaxLines        = Wrap ? 1 : nessun limite     <- vedi trappola
MaxWidth        = width > 0 ? width : nessuna
Alignment       = Right se RightAlign; poi Center se CenterAlign e width > 0
```

- **Trappola `Wrap`**: `Wrap = true` produce **una riga sola**, `Wrap = false` lascia andare a capo (SG:259). È il contrario di ciò che dice il suggerimento dell'interfaccia, «Wrap Text (fixed width required)» (`Views/Components/Text/TextProperties.xaml:41-42`). Linux ha mantenuto la stessa regola. I profili esistenti dipendono da questo: va replicato.
- Il centro vince sulla destra quando sono attivi entrambi e `width > 0` (SG:263-267). **Su Linux è il contrario**: vince la destra (`L:Drawing/SkiaGraphics.cs`, `CreateTextBlockKey`). Vale Windows: Linux ha cambiato l'ordine riscrivendo la funzione per la cache, senza un commento che lo dichiari voluto.
- Posizione orizzontale (SG:285-289):
  - `width == 0` e `RightAlign` → `x - MeasuredWidth`: il testo finisce a X;
  - in ogni altro caso → `x`; con `width > 0` l'allineamento avviene dentro la scatola larga `width`.
- `CenterAlign` con `width == 0` non ha effetto.
- `y` è il bordo **superiore** del blocco, non la linea di base (SG:291).
- Lo stile passato al motore contiene famiglia, corpo, peso, corsivo, larghezza del carattere, colore, sottolineato e barrato (SG:271-281). Famiglia, peso, corsivo e larghezza sono quelli del font **trovato**, non di quello chiesto. L'oggetto `SKTypeface` trovato **non** viene passato: RichTextKit riceve solo questi attributi e cerca di nuovo il font per conto suo (mappatura interna alla libreria [lib]).

`MeasureString` (SG:848-873) usa la stessa composizione e restituisce `(width == 0 ? MeasuredWidth : width, MeasuredHeight)`. I suoi predefiniti sono `wrap=false`, `ellipsis=true`.

#### Scelta del font (`CreateTypeface`, SG:296-332)

Cache per chiave `"{font}-{stile}-{bold}-{italic}"`, senza scadenza.

1. **`FontStyle` non vuoto** (caso normale: l'editor lo imposta da solo quando si apre l'elemento, `TextProperties.xaml.cs:119-166`: tiene lo stile salvato se la famiglia lo ha; altrimenti prova `Bold`, `Italic` o `Bold Italic` secondo i vecchi interruttori; altrimenti prende il **primo** stile dell'elenco): cerca tra gli stili della famiglia quello col nome identico (`Equals`, maiuscole comprese) e lo usa. `Bold` e `Italic` sono **ignorati**. Se il nome non esiste → font predefinito di Skia (SG:315-328).
2. **`FontStyle` vuoto** (vecchi profili, importazione SensorPanel): `LoadTypeface` (SG:334-370):
   - peso 700 o 400, inclinazione da `Italic`;
   - larghezza dal nome: contiene «Ultra Compressed»/«Ultra Condensed» → UltraCondensed; contiene «Compressed»/«Condensed» → Condensed; altrimenti Normal;
   - prova il nome; se fallisce, prova il nome ripulito dai descrittori (`ExtractBaseFamilyName`, SG:389-407);
   - se fallisce, `FindSimilarFont` (SG:409-437): prima famiglia installata che contiene **una qualunque** delle parole del nome, saltando quelle che contengono Webdings, Wingdings, Symbol, Marlett;
   - infine `Arial`.
   - Un font è accettato solo se nome chiesto e nome ottenuto si contengono a vicenda e il nome ottenuto **non è `Segoe UI`** (SG:377-380): serve a riconoscere il ripiego di Windows. Effetto collaterale: chiedere davvero `Segoe UI` con stile vuoto finisce in `FindSimilarFont`, che può restituire un'altra famiglia con «Segoe» o «UI» nel nome.

Descrittori tolti da `ExtractBaseFamilyName`, in quest'ordine: Ultra Compressed, Ultra Condensed, Compressed, Condensed, Extended, Narrow, Wide, Black, Bold, Semibold, Light, Thin, Heavy, Medium, Regular, Italic, Oblique, BT; ognuno sostituito con uno spazio, senza badare alle maiuscole, poi `Trim` (SG:392-406). La sostituzione avviene anche dentro le parole (la regex non ha limiti di parola).

#### Rotazione (SG:188-204)

Centro intero: se `width > 0` e `height > 0`, `(x + width/2, y + height/2)`; altrimenti si usa la misura del testo per la dimensione mancante. Con `RightAlign` e `width == 0` il centro è calcolato a destra di X mentre il testo sta a sinistra: il testo ruota attorno a un punto esterno. È il comportamento attuale.

#### Bagliore (SG:206-228)

Attivo se `glowRadius > 0`. Colore: `GlowColor`; se vuoto, il colore del testo con alfa `(byte)(255*0.6)` = 153 (SG:208, 245-252). Sequenza:

1. `SaveLayer` esterno con il modo di fusione scelto;
2. `SaveLayer` interno con filtro sfocatura gaussiana `sigma = GlowRadius` sui due assi;
3. testo nel colore del bagliore; `Restore`;
4. testo nitido sopra; `Restore`.

I due strati non hanno limiti, quindi sono grandi quanto la tela. Linux li restringe a testo + `raggio*3 + corpo*0.5 + 2` (`L:Drawing/SkiaGraphics.cs`, `DrawString`) senza cambiare il risultato.

Il modo di fusione è il nome dell'enum `SKBlendMode` senza badare alle maiuscole; vuoto = `SrcOver` (SG:235-243). L'editor offre `SrcOver, Screen, Plus, Overlay, SoftLight, HardLight` (`TextProperties.xaml.cs:44-52`). Un nome sconosciuto lascia il valore 0 dell'enum, che in SkiaSharp è `Clear` [lib]: il testo sparisce. In Rust usare `SrcOver`.

#### Testo scorrevole (`DrawMarqueeText`, PD:890-945)

Attivo con `Marquee` e `Width > 0` (PD:230).

```
speed    = max(MarqueeSpeed, 1)                 // pixel al secondo
padding  = (int)(MarqueeSpacing * scale)
(tw, th) = misura(testo, wrap=false, ellipsis=false, width=0)
se tw <= drawWidth: disegno normale
total    = tw + padding
duration = total / speed * 1000                 // ms
offset   = (int)(((utc_ms % duration) / duration) * total)
clip     = (x, y, x+drawWidth, y + (Height>0 ? (int)(Height*scale) : (int)th))
disegna a  x - offset   e a   x - offset + (int)tw + padding
```

Allineamento, puntini e **rotazione** non si applicano. La fase dipende dall'ora UTC: tutti i consumatori sono sincronizzati.

#### Orologio e calendario

`DateTime.Now.ToString(Format)` e `DateTime.Today.ToString(Format)`, con `ToUpper()` se `Uppercase` (`Models/TextDisplayItem.cs:236-246, 273-283`). Predefiniti `hh:mm:ss tt` (214) e `dd/MM/yyyy` (256). Un formato non valido viene ignorato dal setter dell'orologio (218-226), ma quello del calendario non ha `try` (260-264): l'eccezione esce dal setter, quindi anche dalla lettura dell'XML. In Rust ignorarlo in entrambi i casi. Il formato è quello di .NET e usa la lingua del sistema: nel codice non c'è alcuna impostazione di cultura (rg su `DefaultThreadCurrentCulture` non trova nulla).

#### Limiti dell'elemento (selezione e clic)

`EvaluateBounds`: larghezza e altezza misurate; se `Width == 0` e `RightAlign`, la x sinistra è `X - larghezza`; col bagliore il rettangolo cresce di `GlowRadius` per lato (`Models/TextDisplayItem.cs:192-202`). `ContainsPoint` applica la rotazione inversa attorno al centro dei limiti (`Models/DisplayItem.cs:175-197`).

### 3.4 Dal valore del sensore al testo (`Models/SensorDisplayItem.cs`)

`SensorReading` contiene min, max, media, attuale, unità e, per i plugin, testo o tabella (`Models/SensorReading.cs:43-50`). Lettura: `HwInfo`, `Libre`, `Plugin` (`Models/SensorReader.cs:13-53`); per `Libre` la media è sempre 0 (31).

**Sensore assente** → testo `"-"` nel colore base (319-329).

**Testo** (`EvaluateText`, 408-538):

1. `displayUnit = OverrideUnit ? Unit : unità del sensore`.
2. Se il sensore ha un testo, quello è il valore: niente calcoli (passi 3-7 saltati). I passi 8, 9 e 10 valgono anche per il testo: un testo numerico viene riscritto con le migliaia.
3. Altrimenti si sceglie min/max/media/attuale con `ValueType` (422-436).
4. Modificatori: con `DivisionToggle` `v / Moltiplicatore + Addizione` (se il moltiplicatore è 0, solo `v + Addizione`); senza, `v * Moltiplicatore + Addizione` (438-452).
5. `AbsoluteAddition` (predefinito **true**, riga 259) → valore assoluto **finale** (454-457).
6. `AutoScale` → 3.4.1.
7. Decimali:
   - con `OverridePrecision`: 1, 2, 3 → quel numero di decimali; ogni altro valore → `floor` senza decimali (465-482);
   - con scala automatica riuscita: < 10 → 2 decimali, < 100 → 1, altrimenti 0 (483-492);
   - altrimenti dall'unità **del sensore** in minuscolo: `gb` → 1; `kb/s`, `mb/s`, `mbar/min`, `mbar` → 2; `v` → 3; altro → 0 (495-512).
8. `ShowThousandsSeparator`: il testo appena formattato si rilegge in cultura invariante e si riscrive con le virgole delle migliaia (516-524). **Difetto su Windows in italiano**: il passo 7 scrive la virgola decimale (`12,3`), la rilettura invariante la prende per separatore di migliaia e il risultato è `123`. Da non replicare.
9. `ShowUnit` (predefinito true) aggiunge l'unità, con uno spazio se `SeparateUnitWithSpace` (526-529). Lo spazio si aggiunge anche se l'unità è vuota: conta per la larghezza misurata.
10. `ShowName` antepone `Name + " "` (531-534).

**Colore** (`EvaluateColor`, 343-394): solo se `Threshold1 > 0` o `Threshold2 > 0`. Il valore subisce gli stessi modificatori e il valore assoluto, **non** la scala automatica. `Threshold2 > 0 && v >= Threshold2` → `Threshold2Color`; altrimenti `Threshold1 > 0 && v >= Threshold1` → `Threshold1Color`; altrimenti `Color`.

#### 3.4.1 Scala automatica (540-650)

- Prefissi: `m` 1e-3, nessuno 1, `K` 1e3, `M` 1e6, `G` 1e9, `T` 1e12, `P` 1e15.
- Unità base, in quest'ordine: `B/s, Hz, Pa, B, W, V, A`.
- Riconoscimento: prima l'unità nuda senza badare alle maiuscole (così `Pa` è pascal), poi prefisso + unità; il prefisso rispetta le maiuscole tranne `K`/`k`.
- `base = valore * fattore`; se è 0, NaN o infinito, nessuna scala.
- Si divide per 1000 finché ≥ 1000 (fino a `P`); si moltiplica finché < 1 (fino a `m`, ma per le unità che iniziano con `B` ci si ferma al nudo).
- Unità finale = prefisso + unità base canonica.

### 3.5 Tabelle (`DrawTableSensorDisplay`, PD:831-888)

Condizioni: l'elemento è `TableSensorDisplayItem`, il sensore esiste e ha una `DataTable` (PD:221-223). Altrimenti si disegna il testo `"Invalid sensor"` (`Models/TableSensorDisplayItem.cs:89-92` del file).

- `TableFormat` = `"colonna:larghezza|colonna:larghezza|…"`, predefinito `0:10|1:10|2:10|3:10|4:10|5:10`; `MaxRows` 10; `ShowHeader` true.
- Altezza di riga = altezza misurata di `"A"` (PD:844).
- Per ogni pezzo valido (due parti, due interi, colonna esistente):
  - intestazione: nome della colonna a `(x + tw, y)`;
  - celle: `min(righe, MaxRows)`; solo se la cella è `IPluginData`, col suo `ToString()`, a `y = (int)(y + altezza * (j + (ShowHeader ? 1 : 0)))`;
  - larghezza della scatola = `larghezza`, altezza 0;
  - `RightAlign` non vale per la **prima** colonna (`i != 0 && RightAlign`);
  - poi `tw += larghezza + 10`.
- Le larghezze di colonna **non** sono moltiplicate per `scale` (PD:866, 885): nelle miniature le colonne restano larghe mentre il testo rimpicciolisce.
- La rotazione è ignorata.

Testo delle celle: `ProxyPluginText` → il valore; `ProxyPluginSensor` → `"100%"` o `"0%"` se l'unità è `%` e il valore arrotondato a un decimale è 100 o 0, altrimenti un decimale + unità senza spazio (`Monitors/PluginProxies/ProxyPluginSensor.cs:19-27`).

### 3.6 Grafici, barre e ciambelle: base comune

#### Passaggio per una bitmap propria (PD:389-410)

Ogni grafico si disegna in una bitmap nuova `Width × Height` **non scalata**, poi la bitmap si copia sulla tela a `(x, y)` con dimensioni `floor(Width*scale) × floor(Height*scale)`, eventuale ribaltamento orizzontale e rotazione attorno al centro. Quindi:

- tutto ciò che esce dal rettangolo è tagliato;
- a rotazione 0 e scala 1 la copia è 1:1;
- la rotazione passa da un campionamento bilineare.

#### Storia dei valori (GD:25-27, 84-194)

- Tre dizionari globali di code: HWiNFO con chiave `(indice remoto, id, istanza, voce)`, Libre con l'identificatore, plugin con l'identificatore.
- La coda nasce la **prima volta che un grafico la chiede** e non viene mai tolta.
- Campionamento: dentro `Run` di un qualsiasi grafico, se sono passati **più di** `TargetGraphUpdateRate` ms (1000 predefinito, `Models/Settings.cs:176`; interfaccia 100..3000 a passi di 100) si aggiunge un valore a **tutte** le code. Se nessun grafico viene disegnato, non si campiona.
- Lunghezza massima 4096 (GD:146, 164, 183).
- Sensore mancante: HWiNFO e Libre aggiungono **0** (GD:140-144, 159-162); i plugin non aggiungono nulla (GD:177).
- Si salva sempre il valore attuale: `ValueType` è ignorato da grafici, barre, ciambelle e gauge.
- Il cronometro è condiviso fra thread senza blocco: due consumatori possono campionare insieme. In Rust va spostato in un campionatore unico.

Prima di disegnare la bitmap è pulita con trasparente (GD:197). Se la coda è vuota e l'elemento **non** è una barra, non si disegna nulla, nemmeno sfondo e cornice (GD:216-219).

#### Minimo e massimo (`ResolveAutoRange`, GD:37-77)

Senza `AutoValue` o senza campioni: `MinValue`/`MaxValue` dell'utente (interi, `Models/ChartDisplayItem.cs:101,111`). Con `AutoValue`:

- si calcolano minimo e massimo dei campioni considerati: la finestra visibile per linea e istogramma, **tutta la coda** per barra e ciambella (GD:264, 377, 427, 531);
- stato per `Guid` dell'elemento, conservato 30 s;
- un nuovo estremo allarga subito; il restringimento avanza del 5% della distanza **a ogni disegno** (`AutoRangeContract = 0.05`), quindi più consumatori lo accelerano;
- intervallo < 1e-6 → 1 unità centrata sul valore;
- primo fotogramma con campioni piatti → intervallo dell'utente, salvato come punto di partenza.

#### Soglie (GD:581-609)

`Threshold2` presente e `v >= Threshold2` → livello 2; altrimenti `Threshold` presente e `v >= Threshold` → livello 1; altrimenti 0. Sono opzionali (`double?`, `Models/ChartDisplayItem.cs:269,305`) e confrontano il valore **grezzo**. Colori: `Color` (`#808080`), `ThresholdColor` (`#DD8800`), `Threshold2Color` (`#FF0000`) (righe 243, 279, 315).

Altri predefiniti comuni: `Width` 400, `Height` 50, `FlipX` false, `Frame` true, `FrameColor` `#000000`, `Background` true, `BackgroundColor` `#FFFFFF` (righe 131-217). `Width`, `Height`, `Thickness` e `Step` ≤ 0 sono ignorati dai setter e resta il valore precedente (131-157, 419-445, 587-599). `FlipX` di grafico, barra e ciambella agisce sulla copia della bitmap (PD:400-407).

**La ciambella creata dal programma ha altri valori** (622-644): `Width` e `Height` 100, `Frame` **false**, `BackgroundColor` `#FFDCDCDC`, `Rotation` 90. Il costruttore senza parametri, quello usato dalla lettura dell'XML, imposta solo `Rotation = 90` (616-620): un elemento `Rotation` mancante nel file vale 90 per la ciambella e 0 per tutti gli altri (`Models/DisplayItem.cs:142`).

#### Animazione (GD:619-634)

`InterpolateWithCycles(A, B, n)` con `n = TargetFrameRate * 3`:

```
se n <= 0 oppure |B-A| <= 0.001: B
t = clamp(1 - (0.001/|B-A|)^(1/n), 0, 1)
A + (B-A)*t
```

Il valore precedente sta in una cache per `Guid` con scadenza 5 s dall'ultima scrittura; se manca vale 0, quindi una barra appena mostrata cresce da zero (GD:444-446). Nelle anteprime si usa subito `B`, che viene comunque **scritto** nella stessa cache: una miniatura visibile fa saltare l'animazione della finestra. Anche la velocità dipende da quanti consumatori disegnano lo stesso elemento.

### 3.7 Grafico a linea (GD:242-357)

Campi: `Type` LINE, `Thickness` 2, `Step` 4, `Fill` true, `FillColor` `#3C888DFF` (`Models/ChartDisplayItem.cs:409,419,433,447,457`).

1. Sfondo: rettangolo pieno se `Background` (GD:235-238).
2. Numero di punti: `n = W / max(Step, 1)` (intero, GD:244); se `n*Step != W` → `n += 2`, altrimenti `n += 1`; poi `min(n, campioni)` (GD:244-255).
3. Si prendono gli **ultimi** `n` campioni; `values[0]` è il più vecchio della finestra.
4. Punto `i`:

```
v = min(max(values[i] - min, 0), max)          // si confronta con max, non con max-min
v = (max-min <= 0) ? 0 : v / (max-min)
v = round_half_away(v * (H - Thickness))
X = W - i*Step
Y = (int)(H - (v + Thickness/2.0))
```

**Il più vecchio sta a destra e il più nuovo a sinistra**: il grafico scorre verso destra. `FlipX` lo ribalta.

**Difetto nel limite superiore** (GD:279): il taglio usa `maxValue` e non `maxValue - minValue`. Con minimo negativo la curva si schiaccia (min −50, max 50: ogni valore sopra 0 resta a metà altezza); con minimo positivo può superare il bordo alto, dove la bitmap la taglia.

5. **Senza soglie** (GD:306-316): un solo percorso che parte da `(W + T, H + T)`, passa per i punti e finisce a `(ultimaX - T, H + T)`. Prima il riempimento con `FillColor`, poi il **contorno dello stesso percorso** con `Color` e spessore `T`. Il contorno comprende quindi la discesa finale: quando la storia non riempie ancora la larghezza si vede una linea quasi verticale a sinistra dell'ultimo punto. Il percorso non è chiuso.
6. **Con almeno una soglia** (GD:318-354): i punti consecutivi con lo stesso livello formano tratti; il tratto `i → i+1` prende il livello di `values[i]`. Per ogni tratto: riempimento chiuso fino alla base `H + T`, colore `FillColor` per il livello 0 e colore della soglia per 1 e 2 (con l'alfa del colore della soglia, non quella del riempimento, GD:570-578); poi linea col colore del livello. Con un solo punto non si disegna nulla.
7. Cornice, se attiva: rettangolo a `0.5 .. W-0.5`, spessore 1 (GD:554-561).

### 3.8 Istogramma (GD:358-421)

```
pen = 1
passo = Thickness + max(Step,1) + 2
n = W / passo ; se n*Step != W: n += 1 ; n = min(n, campioni)
maxH = max(H - 3, 1)
colonna i:
  h  = round_half_away(clamp(values[i]-min, 0, max) / (max-min) * maxH)   // 0 se max-min <= 0
  sinistra = W - Thickness - 2 - i*passo ,  destra = sinistra + Thickness
  alto = H - h - 1 ,  basso = H - 1
```

Riempimento con `FillColor` se `Fill`, poi contorno di 1 px nel colore della soglia di **quel** valore (GD:405-410). Il contorno è a coordinate intere, quindi con l'antialias occupa due file di pixel a metà intensità. Il riempimento non cambia con le soglie. Stessi difetti sul limite `max` della linea. Cornice come sopra.

### 3.9 Barra (GD:425-528)

Campi propri: `CornerRadius` 0, `Gradient` true, `GradientColor` `#3B3B3B` (`Models/ChartDisplayItem.cs:515,517,527`).

1. Valore = lettura **attuale** del sensore, 0 se manca (GD:430-436).
2. `v = clamp((v-min)/(max-min), 0, 1)` (0 se l'intervallo è ≤ 0); `v = round_half_away(v * max(W,H))`; animazione.
3. Con `Frame` l'interno si restringe di 1 px per lato e il raggio di 1, senza scendere sotto zero (GD:450-464).
4. `H > W` → barra **verticale**, riempita dal basso; altrimenti orizzontale da sinistra (GD:468-489). Lunghezza = `min(v, interno)`.
5. Sfondo: rettangolo arrotondato interno (GD:492-497).
6. Se `v > 0`: colore dalla soglia (GD:500). Con `Gradient`, gradiente lineare a tre colori `[colore, colore, GradientColor]` ad angolo 90: è **orizzontale** anche nelle barre verticali ed è calcolato sulla **parte riempita**, non sulla barra intera (GD:504). Gli estremi del gradiente stanno a metà diagonale dal centro (3.14, Linear), quindi fuori dal riempimento: nella barra non si raggiunge mai il `GradientColor` pieno, e meno ancora quando il riempimento è quasi quadrato.
7. Cornice: rettangolo arrotondato a 0.5 px dal bordo, raggio `max(0, CornerRadius - 0.5)`, spessore 1 (GD:512-525).

Con valori bassi e raggio grande gli angoli del riempimento escono dallo sfondo arrotondato. Linux corregge intersecando il riempimento con il contenitore (`L:Drawing/GraphDraw.cs`, `containerPath`).

### 3.10 Ciambella (GD:529-551, SG:439-604)

Campi: `Thickness` 10, `Span` 360 (1..360), `Radius` scrive `Width` e `Height` (`Models/ChartDisplayItem.cs:577-612`). Rotazione predefinita 90 (619).

1. Valore = **ultimo campione della coda** (non la lettura attuale), normalizzato, × 100, animato (GD:534-542).
2. `FillDonut(1, 1, raggio = W/2 - 1, Thickness, rotazione 0, (int)valore, Span, …)`: la percentuale è **troncata a intero**, quindi l'arco avanza a scatti dell'1%. `Height` non conta. La rotazione dell'elemento agisce dopo, sulla bitmap; l'angolo 0 è a destra e cresce in senso orario, quindi col predefinito 90 si parte dal basso.
3. `thickness` limitato a `0..raggio`, `inner = raggio - thickness`, centro `(1 + raggio, 1 + raggio)`.
4. Fondo: con `Span == 360` anello formato da due cerchi in verso opposto; altrimenti settore. Colore `BackgroundColor`, oppure trasparente se `Background` è spento.
5. Valore: anello pieno se `Span == 360` e 100%, altrimenti settore di ampiezza `percentuale * Span / 100`.
6. Settore (`FillPie`, SG:525-555): arco esterno in un verso, arco interno al contrario, chiusura.
7. Bordo, 1 px se `Frame` (GD:548):
   - `Span == 360`: due anelli **pieni** larghi 1 px, all'esterno e all'interno (SG:496-517);
   - altrimenti due archi a `raggio - 0.5` e `inner + 0.5` più i due lati radiali, come linee (SG:557-604).

Le soglie **non** valgono per la ciambella: usa sempre `Color` (GD:546).

### 3.11 Gauge (`Models/GaugeDisplayItem.cs:264-335`, PD:357-388)

1. Nessuna immagine → niente. Una sola immagine, o sensore assente → la prima.
2. `passo = 100/(n-1)`; `v% = (v - Min)/(Max - Min)*100`; `obiettivo = clamp(round(v%/passo), 0, n-1)`. L'arrotondamento è **al pari** (`Math.Round` senza parametri, riga 289).
3. `AnimationSpeed` in indici al secondo, 0 = immediato (147). Se > 0: ogni valutazione sposta l'indice corrente verso l'obiettivo di al massimo `velocità * secondi trascorsi`; alla prima valutazione si usa 1/60 s (292-315).
4. Immagine A = indice arrotondato in basso, B = in alto, `blend` = parte frazionaria (321-334).
5. Dimensione: `Width`/`Height` dell'elemento, o quelle naturali di A se 0; poi `floor(dim * Scale/100 * scale)` (PD:366-373).
6. A si disegna **piena**, poi B sopra con opacità `blend` (PD:375-383). Con immagini che hanno zone trasparenti non è una vera dissolvenza: A resta visibile sotto.
7. `FlipX` e `Rotation` valgono per entrambe.
8. Finché A non è caricata non si disegna nulla: il gauge **non** ha segnaposto (PD:363-364). Se manca solo B si vede A piena (PD:379-380). La cache dei fotogrammi segue il parametro generale: `ImageDisplayItem.Cache` delle singole immagini è ignorato (PD:375, 382).
9. `Max == Min`: la divisione dà NaN o infinito e la conversione a `int` non è definita; su .NET 8 x64 dà il minimo intero [lib], quindi dopo il `Clamp` si vede la **prima** immagine. In Rust `as i32` porterebbe +∞ all'ultima: trattare il caso a parte e restituire l'indice 0.

L'indice corrente è stato interno dell'elemento, modificato da ogni consumatore e anche da `TouchProfileImages` (`Services/ProfilePreviewCoordinator.cs:132`); essendo basato sul tempo reale il risultato resta corretto. Le immagini dei gauge hanno `PersistentCache = true` (398) e non scadono.

### 3.12 Immagini

#### Dimensione e disegno (PD:241-356)

- `SensorImageDisplayItem`: si disegna solo se il sensore esiste e `Threshold1 <= v <= Threshold2` (predefiniti 0 e 100; valore scelto con `ValueType`) (`Models/SensorImageDisplayItem.cs:99,109,153-183`).
- `EvaluateSize`: `Width`/`Height`, o quelle dell'immagine caricata se 0, per `Scale/100` (`Models/ImageDisplayItem.cs:253-285`); poi troncamento a intero, poi `floor(* scale)` (PD:253-258).
- Immagine non ancora disponibile ma dimensioni note: **segnaposto** grigio (PD:346-354). Se `Width`/`Height` sono 0 la dimensione è 0 e non si vede nulla.
- Immagine **fallita** (`Loaded = false`) ma dimensioni scritte nell'elemento: l'oggetto in cache esiste, quindi **niente segnaposto** e niente immagine; il velo `Layer`, se attivo, si disegna lo stesso (PD:265-272, LI:540, LI:643). Il segnaposto si vede solo durante il primo caricamento, con percorso vuoto e con `HttpImageDisplayItem` senza un testo valido.
- Un `SensorImageDisplayItem` fuori intervallo non viene nemmeno chiesto alla cache (PD:243-251): dopo 10 s l'immagine scade e al ritorno del valore si ricarica, con il segnaposto per qualche fotogramma.
- `Layer`: rettangolo pieno di `LayerColor` (predefinito `#77FFFFFF`) sopra l'immagine, stessa rotazione (PD:269-272).
- `ShowPanel` con un video: barra di controllo (3.13).

`DrawImage` (SG:50-88): campionamento lineare con mipmap `Nearest`, antialias; opacità tramite uno strato con alfa `(byte)(255*opacità)`; centri interi `x + width/2`. Ordine delle trasformazioni: prima ribaltamento, poi rotazione. Con entrambi, la rotazione visibile è in senso **antiorario**.

**SVG** (SG:92-107, `Extensions/CanvasExtensions.cs:12-32`): non passa dalla cache dei fotogrammi, si ridisegna in vettoriale ogni volta, scalato su `CullRect`. Opacità ignorata. **Difetto**: il centro verticale di rotazione è `y + width/2` invece di `y + height/2` (riga 20); un SVG non quadrato ruotato si sposta.

**Segnaposto** (`CreateMaterialNoImageBitmap`, `Extensions/SKBitmapExtensions.cs:131-192`): fondo (250,250,250), bordo 1 px (158,158,158), cerchio (224,224,224) di raggio 15% del lato minore, icona larga il 60% del raggio con cornice di 2 px, linea dei monti nei punti (0.2,0.8) (0.4,0.5) (0.6,0.7) (0.8,0.4) e sole a (0.75,0.25) con raggio 0.08.

#### Origine

`CalculatedPath` (`Models/ImageDisplayItem.cs:107-137`): `RtspUrl` per RTSP, `HttpUrl` per URL; per i file, `FilePath` o, se `RelativePath`, `%LOCALAPPDATA%\InfoPanel\assets\{Guid profilo}\{FilePath}`.

`HttpImageDisplayItem`: il testo del sensore è `plugin-image://{plugin}/{immagine}` oppure un URL http/https; altro è ignorato (CA:46-62).

#### Riconoscimento del tipo (LI:144-342)

1. Percorso senza query che inizia con `rtsp://`/`rtsps://` o finisce con `.mp4 .mkv .webm .avi .mov .m3u .m3u8` → **video** (LI:150-160). Un file locale deve esistere.
2. URL http/https → scaricato per intero in memoria, con uno `User-Agent` da browser (LI:230-248).
3. File esistente → letto per intero in memoria con condivisione lettura/scrittura (LI:249-265).
4. Contenuto SVG: almeno **512 byte** e, nei primi 512, `<svg` oppure `<?xml` insieme a `svg` (LI:401-416). Un SVG più corto di 512 byte non è riconosciuto e fallisce.
5. Altrimenti `SKCodec`: i formati sono quelli di Skia.

L'orientamento EXIF non è letto da nessuna parte (rg su `EncodedOrigin` non trova nulla).

Il costruttore **non lancia mai**: registra l'errore e resta con `Loaded = false` (LI:338-341). L'oggetto fallito entra comunque in cache, dimensioni 0; finché l'elemento lo richiede la scadenza si rinnova, quindi non viene ritentato. Unica eccezione: un URL con `RefreshInterval > 0` viene riprovato a ogni intervallo (CA:105-114).

#### Animazioni (LI:301-328, 418-531)

- Durata di ogni fotogramma dal file; 0 diventa 100 ms. Si tiene la somma progressiva.
- Fotogramma corrente: `t = trascorso_ms % totale`; ricerca binaria del primo indice con somma ≥ `t`. Il cronometro riparte ogni 24 ore. Il numero di ripetizioni scritto nel file è ignorato: si ripete sempre.
- Composizione su una bitmap persistente: per arrivare al fotogramma `k` si decodificano tutti quelli intermedi dall'ultimo disegnato; andando indietro si riparte da zero.
- Smaltimento: il metodo del fotogramma `i` è applicato **prima** di disegnare `i` stesso: `RestoreBackgroundColor` azzera la tela; `RestorePrevious` ne salva una copia (LI:438-451). La copia si ripristina **una volta sola, dopo aver consegnato il fotogramma richiesto** (LI:476-482), non dopo ogni fotogramma intermedio: se nel giro ce n'è più d'uno resta solo l'ultima copia. È un uso particolare rispetto alla regola dei formati, dove il metodo vale dopo il fotogramma.
- **Difetto conseguente**: dopo il ripristino `_lastRenderedFrame` indica già il fotogramma `k`; se un secondo consumatore (altra `cacheHint`), o lo stesso elemento con `Cache = false`, chiede di nuovo `k`, il ciclo non riparte (LI:427) e riceve la tela **precedente**, senza quel fotogramma. Linux ha lo stesso codice (`L:Models/LockedImage.cs:352-422`). In Rust comporre secondo la regola del formato e conservare a parte il fotogramma composto.
- A `t` uguale a una somma progressiva la ricerca restituisce il fotogramma appena finito, non il successivo: 1 ms di ritardo (LI:516).

#### Ridimensionamento e cache dei fotogrammi (LI:639-773)

- Il fotogramma si ridimensiona **alla misura richiesta** col filtro bicubico Mitchell (LI:729), poi si disegna 1:1.
- Cache per `cacheHint` (uno per consumatore: `DISPLAY-{guid}`, `PREVIEW-{guid}`), un posto per fotogramma, scadenza scorrevole 5 s; per OpenGL una cache separata di texture senza scadenza, con un solo fotogramma tenuto per le animazioni (LI:35-40, 576-578, 731-747).
- Su CPU le animazioni tengono in memoria **tutti** i fotogrammi alla misura finale. Linux ne tiene uno solo sopra gli 8 fotogrammi (`L:Models/LockedImage.cs:993-1002`).
- `Cache = false` sull'elemento → si ricalcola e si scarta a ogni disegno. Il controllo della misura però vale solo con la cache attiva (LI:713): se un altro elemento con lo stesso file ha già riempito il posto, si usa **quella** immagine alla sua misura e la si adatta al disegno.
- La misura non fa parte della chiave: due elementi dello stesso profilo con lo stesso file a misure diverse si annullano la cache a vicenda a ogni fotogramma (LI:713-716). In Rust la chiave deve comprendere la misura.
- Blocco per immagine con attesa massima **50 ms** (LI:120, 545, 651): se scade, l'immagine manca da quel fotogramma.

#### Cache globale (CA)

- Chiave = percorso o URL. Prima richiesta: restituisce `null` e avvia il caricamento in un altro thread; un solo caricamento per chiave (CA:93-149).
- Scadenza scorrevole **10 s**, tranne `PersistentCache` e immagini dei plugin (CA:178-182, 341). La persistenza la decide chi carica per primo.
- `NO_IMAGE` o percorso vuoto → nessuna immagine (CA:95).
- Cambiare `RtspUrl`/`HttpUrl` o sostituire il file invalida la voce (`Models/ImageDisplayItem.cs:76-80,99-103`; `Views/Components/Image/ImageProperties.xaml.cs:61`).
- **Aggiornamento da URL** (CA:105-114, 193-250): se `RefreshInterval > 0` (secondi, nome XML `RefreshInterval`), l'immagine non è un video e sono passati almeno quei secondi sia dal caricamento sia dall'ultimo tentativo, si riscarica in secondo piano mentre la vecchia resta visibile.
  - **Difetto**: poiché il costruttore non lancia, un download fallito **sostituisce** l'immagine buona con una vuota; il ramo «keeping cached copy» (CA:245-249) non viene mai raggiunto per errori di rete. L'immagine torna al primo tentativo riuscito, dopo un altro intervallo. Linux tiene la vecchia e riprova dopo l'intervallo, ma non prima di 10 s (`L:Models/LockedImage.cs:586, 698-704`). In Rust seguire Linux.
  - Su Windows l'intervallo è quello dell'elemento che sta disegnando; su Linux il più piccolo fra gli elementi che usano l'immagine (`L:Models/LockedImage.cs:553-565`). A ogni sostituzione un'animazione riparte dal primo fotogramma.

#### Immagini dei plugin (`Monitors/PluginProxies/ProxyPluginImage.cs`)

Memoria condivisa con nome, sola lettura. Intestazione di 16 byte: `int32` buffer attivo, `int32` larghezza, `int32` altezza, 4 byte liberi; poi due buffer `W*H*4`, RGBA8888 premoltiplicato, righe senza riempimento (righe 30, 73-80; scrittore in `InfoPanel.Plugins.Graphics/PluginImageWriter.cs:127-151,174-177`). A ogni disegno si copia il buffer attivo. Misura uguale a quella richiesta → uso diretto; altrimenti Mitchell (LI:658-690). L'inizio del buffer si calcola con la misura annunciata dal processo dei plugin, non con quella dell'intestazione (`ProxyPluginImage.cs:39, 78`); larghezza o altezza 0 nell'intestazione → nessuna immagine (76). Lo scambio del buffer attivo è atomico, ma nessun blocco impedisce allo scrittore di riusare il buffer mentre lo si copia: un fotogramma misto è possibile. Se la memoria non si apre, l'errore finisce nel registro e l'immagine non compare mai (56-60). Non c'è un contatore di versione nell'intestazione: Rust non può sapere se il fotogramma è cambiato senza confrontare i byte.

### 3.13 Video

Su Windows il lettore è FlyleafLib, in una compilazione modificata inclusa come `Lib/FlyleafLib.dll` (`InfoPanel.csproj:231-234`), con FFmpeg nella cartella `FFmpeg` (`App.xaml.cs:333-343`).

- Riproduzione automatica in ciclo, volume iniziale 0, latenza massima 100 ms per RTSP (LI:177-198).
- Dopo l'apertura attende 50 ms e legge larghezza, altezza, fotogrammi e durata (LI:200-211).
- **A ogni disegno** chiede uno scatto del fotogramma corrente già alla misura finale e lo copia in un'immagine BGRA premoltiplicata (LI:692-705, 622-637).
- Volume (LI:387-399): il massimo dei `Volume` (0-100) tra gli elementi che usano quel video, contando solo profili attivi ed elementi visibili; ricalcolato quando cambiano `Volume`, `Hidden` o `Profile.Active`. Il valore 0..1 si moltiplica per `VolumeMax` del lettore e si arrotonda (LI:97-105). **L'audio esiste solo su Windows.**
- Se il lettore non parte, l'immagine resta fallita come per le altre (LI:225-228, 338-341). Se la larghezza o l'altezza sono ancora 0 dopo i 50 ms, si rileggono a ogni richiesta (LI:45-69).

**«Video di sfondo»**: non è una funzione a parte. È un normale elemento immagine con un video, messo per primo nell'elenco. `VideoBackgroundHelper` (conversioni con `ffmpeg.exe` in WebP, MP4, GIF) non ha chiamanti e i suoi comandi non servono al Rust.

**Barra di controllo del video** (PD:274-343, 675-829), solo con `ShowPanel`, mai in anteprima:

- bitmap alta 40 px, larga quanto il lato che sta in basso; quadrante = `round(rotazione/90)*90` con arrotondamento al pari (PD:289-292);
- posizione: in basso per 0 e ±90; per ±180 il codice usa `-altezza/2` (PD:321) e, poiché le due rotazioni si annullano, la barra finisce **in alto** (probabile difetto);
- gradiente verticale nero, alfa 0, `#40` al 60%, `#90` in fondo;
- barra di avanzamento a y = 12, alta 3, margini 12, angoli 1.5, fondo `#4DFFFFFF`, avanzamento `#FF0000` con cerchio di raggio 5 e bordo bianco 1.5 (solo se l'avanzamento è > 0, PD:706, e il cerchio solo se ≤ 1, PD:759);
- diretta (durata zero) in riproduzione: barra piena, senza cerchio, con gradiente ripetuto a 9 colori equidistanti `#CC0000 #FF0000 #FF3333 #FF6600 #FF9900 #FF6600 #FF3333 #FF0000 #CC0000`, largo `g = 2 × barra`, che parte da `12 - g + t*g*2` con `t` = ora locale in ms modulo 3000, diviso 3000 (PD:714-747); se non è in riproduzione la barra è rossa piena. Testo `LIVE` o `CONNECTING..` in `Segoe UI Symbol` 12 grassetto rosso `#FF0000`;
- tutti i testi hanno la linea di base a y = 32; il volume sta 10 px a destra del testo di sinistra;
- file: `hh:mm:ss.fff / hh:mm:ss.fff` in `Segoe UI` 12, `#CCFFFFFF`;
- icona del volume in `Segoe UI Emoji` 14: 0 → muto, < 33, < 66, oltre; gialla in diretta, bianca altrimenti;
- a destra `"{fps:F0} FPS"` in `Segoe UI Symbol` 11, `#CCFFFFFF`, allineato alla fine della barra (PD:820-826).
- L'interfaccia limita la rotazione a −180..180. Con un valore diverso letto dal file (per esempio 270) il quadrante cade nel ramo generico, che usa la larghezza dell'immagine non ruotata: barra fuori posto (PD:289-324).
- La variabile `pulse` (PD:719) è calcolata e mai usata.

### 3.14 Forme, gradienti, guide

#### Forme (PD:412-651)

Predefiniti (`Models/ShapeDisplayItem.cs:35-78`): `Rectangle`, 100×100, `CornerRadius` 25, bordo attivo spesso 5 `#FFFF0000`, riempimento attivo `#FFFF0000`, gradiente attivo `#FF00FF00` / `#FF0000FF`, tipo `Linear`, angolo 0, velocità 300 gradi al secondo (il commento nel codice dice «milliseconds», ma la formula usa gradi/s, riga 97-101).

`cx = x + w/2`, `cy = y + h/2` con divisione **intera**. Anche i semiassi `sx = w/2`, `sy = h/2` sono interi.

| Tipo | Costruzione |
|---|---|
| Rectangle | rettangolo |
| Capsule | rettangolo arrotondato, raggio `CornerRadius` (non scalato nelle anteprime) |
| Ellipse | ovale nel rettangolo |
| Triangle | (cx, y), (x, y+h), (x+w, y+h) |
| Star | 10 punti, angolo `i*36-90`, raggio 1 pari e 0.382 dispari, per `sx`/`sy` |
| Pentagon / Hexagon / Octagon | 5/6/8 punti, angolo `i*72-90` / `i*60-90` / `i*45-90` |
| Plus | spessore `min(w,h)/3` intero, 12 vertici (PD:529-550) |
| Arrow | punta in alto; testa 40% dell'altezza; asta tra 25% e 75% della larghezza |
| Trapezoid | lato superiore rientrato del 20% per parte |
| Parallelogram | inclinazione 25% della larghezza |

La rotazione trasforma il **percorso** attorno al centro intero (PD:614-618), prima del gradiente. Ordine: riempimento, poi bordo con spessore `FrameThickness*scale` centrato sul contorno (metà fuori). Se `ShowGradient`, lo stesso gradiente vale anche per il bordo e i colori sono `[FillColor o FrameColor, GradientColor, GradientColor2]`.

Angolo animato (`GetGradientAnimationOffset`, 92-117): velocità 0 → `GradientAngle`. Altrimenti `(int)(secondi * velocità) % 360`, col segno negativo se `GradientAngle < 0`, riportato a 0..359. **Con l'animazione attiva il valore di `GradientAngle` non conta, conta solo il segno.** Il tempo parte dalla creazione dell'elemento; l'angolo è intero.

#### Gradienti (`CreateGradient`, SG:606-776)

Si usano i limiti del percorso **già ruotato** (`path.Bounds`): `c` = centro, `d` = metà diagonale, `a` = angolo.

| Tipo | Definizione |
|---|---|
| Linear | direzione `90° - a`; da `c - dir*d` a `c + dir*d`; colori 1,2,3 a 0, 0.5, 1; bordo esteso |
| Sweep | conico su `c`, ruotato di `a - 90°`; 1,2,3,1 a 0, 0.33, 0.67, 1 |
| Radial | raggio `max(w,h) * (0.8 + 0.5*p)` con `p = (sin a + 1)/2`; colori 1,2,3,3 a 0, `min(0.36p,1)`, `min(0.66p,1)`, 1 |
| Diamond | due lineari perpendicolari ad angoli `a` e `a+90°`, colori 3,2,1,2,3 a 0, .25, .5, .75, 1, combinati con `Multiply` |
| Reflected | lineare ad angolo `a`, colori 1,2,3,2,1 |
| Spiral | conico con 10 fermate `i/9`, colori 1,2,3 a rotazione, ruotato di `a` |

La direzione di Linear (`90 - a`) è diversa da Reflected e Diamond (`a`). Con `a = 0`, Linear va dall'alto in basso, Reflected da sinistra a destra.

#### Guide (PD:652-666)

Linea centrata in `(X*scale, Y*scale)` **non arrotondati**, lunga `Length*scale`, spessore 1, colore `Color`. Predefiniti: 200, `#FF00FFFF` (`Models/GuideDisplayItem.cs:12,15`). **Su Windows le guide finiscono anche sui pannelli USB e nel web**; Linux le mostra solo in anteprima e nell'editor.

Allo stesso modo, su Windows griglia e selezione compaiono anche sui pannelli quando mostrano il profilo selezionato, perché `RenderSK` passa `preview=false`.

### 3.15 Chi chiama il disegno, quando, con quali pixel

| Consumatore | Frequenza | Formato | Thread | Riferimento |
|---|---|---|---|---|
| Finestra, CPU | timer `1000/fps - 1` ms, `TargetFrameRate` globale (15; 1..60) | colore di piattaforma, premoltiplicato, scritto nella `WriteableBitmap` | un solo thread `DisplayWindowThread` per tutte le finestre | DW:128-146, 430-487; `SKElement.cs:43-87`; `DisplayWindowManager.cs:29-57` |
| Finestra, OpenGL | come sopra | RGBA8888, origine in basso a sinistra, GL 2.1 | lo stesso | `SKGLElement.cs:18-40, 103-169` |
| Miniature | ogni 500 ms, 3 profili per volta | bitmap predefinita, `scale` < 1, `cache=false` | thread del pool, poi interfaccia | `Services/ProfilePreviewCoordinator.cs:26-27, 139-190` |
| Web `/{id}/image` | a richiesta | BGRA premoltiplicato → PNG 100 | richiesta HTTP | `Services/WebServerTask.cs:293-305` |
| BeadaPanel | globale; almeno il 90% del tempo di invio | **RGB565** opaco | ciclo proprio | `Services/BeadaPanelDeviceTask.cs:40, 218-232` |
| Turing seriale | globale | BGRA premoltiplicato, invio a settori cambiati | ciclo proprio | `Services/TuringPanelSerialTask.cs:85, 150, 175` |
| Turing USB | per dispositivo, 30 | BGRA premoltiplicato → JPEG (`JpegQuality`) | ciclo proprio | `Services/TuringPanelUsbDeviceTask.cs:47-52, 182` |
| Lian Li | per dispositivo, 30 | BGRA → JPEG | ciclo proprio | `Services/LianLiPanelDeviceTask.cs:53-56, 250` |
| Vmax | per dispositivo, 1, massimo 30 | RGBA opaco | ciclo proprio | `Services/VmaxPanelDeviceTask.cs:143, 181-183` |
| JL, Jonsbo, Thermalright, Thermaltake | per dispositivo, 15 | RGBA opaco | ciclo proprio | `*PanelDeviceTask.cs`, `RenderSK` |

I valori predefiniti per dispositivo sono nei `Models/*PanelDevice.cs` (campo `_targetFrameRate`).

`PanelDrawTask.RenderSK` (`Services/PanelDrawTask.cs:12-20`) crea **una bitmap nuova a ogni fotogramma**, disegna alla misura del profilo con `cacheHint = "DISPLAY-{Guid}"`, la stessa della finestra, e la restituisce.

**Finestra, CPU** (DW:430-487): il timer scatta su un thread del pool; se c'è già un ridisegno in attesa salta; altrimenti lo accoda a priorità *Background*, sotto l'input, perché fotogrammi lenti bloccavano il mouse. Poi `Clear()` trasparente e `PanelDraw.Run`. Lo sfondo con alfa rende la finestra trasparente solo in modalità CPU: con OpenGL `AllowsTransparency` è false (DW:250, 274).

**Pixel e DPI**: 1 pixel del profilo = 1 pixel fisico. La finestra misura `Width/dpi` (DW:343-363). `SKElement` invece moltiplica la larghezza legata al profilo per il DPI (`SKElement.cs:102-119`), quindi sopra il 100% la superficie è più grande del visibile e in parte sprecata. In Rust: finestra e superficie grandi esattamente `Width × Height` fisici.

**Errori OpenGL**: se la creazione fallisce, `Profile.OpenGL = false` (DW:266-270); al cambio dei monitor si ricrea la superficie, con nuovi tentativi ogni secondo per gli errori GLFW (DW:489-581).

**Miniature**: `scale = min(1, h_vista/h, w_vista/w)`; bitmap `(int)(W*scale) × (int)(H*scale)`; ogni giro «tocca» le immagini di tutti i profili registrati per non farle scadere (97-116).

**`FpsCounter`** (`Utils/FpsCounter.cs`): FPS = fotogrammi/secondi ogni 0.5 s, limitato a `1..max`; tempo medio degli ultimi `max` fotogrammi. Non è protetto fra thread su Windows; Linux ha aggiunto un blocco.

**`PerformanceSettings`**: si apre dal menu `Views/Components/Menu.xaml.cs:26-28`, ma quel controllo non è usato da alcuna vista e le proprietà a cui è legato (`CurrentFrameRate`, `CurrentFrameTime`, `PerformanceRating`) non esistono in `SharedModel` (rg le trova solo nello XAML). La frequenza si regola nella pagina Impostazioni.

### 3.16 Dal profilo al pannello

**`EnsureBitmapSize(bitmap, w, h, rotazione)`** (`Extensions/SKBitmapExtensions.cs:9-65`): se non c'è rotazione e la misura coincide restituisce **lo stesso oggetto** (attenzione a chi lo libera). Altrimenti: dimensioni dopo la rotazione; scala minima che mantiene le proporzioni; centrato, bande trasparenti (nere se opaco); trasformazioni `traslazione al centro → rotazione → scala → traslazione`; campionamento lineare senza mipmap; stesso formato di pixel dell'origine. `LCD_ROTATION`: 0, 90, 180, 270 (`ViewModels/UsbPanelsViewModel.cs:15-25`).

**`SKBitmapComparison.GetChangedSectors`** (`Extensions/SKBitmapComparison.cs:9-72`): stessa misura e formato, griglia di settori confrontati byte per byte in parallelo. Se il settore è più piccolo del massimo, i rettangoli si ordinano per alto e sinistra e si uniscono quando si toccano (anche solo in uno spigolo) o si sovrappongono e l'unione sta nel massimo (`CombineRectangles`, 168-228). L'unione può coprire zone non cambiate: è voluto. Misure o formati diversi lanciano un'eccezione (14-23); senza unione l'ordine dei settori è casuale, perché vengono da un contenitore concorrente (45-69). Codice identico su Linux.

**Rotazione di 180° a misura uguale**: Windows passa dal campionamento lineare; Linux inverte l'ordine dei pixel, copia esatta (`L:Extensions/SKBitmapExtensions.cs`, `EnsureBitmapSize`). In Rust conviene la seconda: stesso risultato atteso, senza ricampionare.

**Colori**: `SKColor.Parse/TryParse` accetta `#RGB`, `#ARGB`, `#RRGGBB`, `#AARRGGBB`, con o senza `#` [lib]. L'alfa è **davanti**.

---

## 4. Inventario delle funzioni

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| 03-01 | Ciclo del fotogramma: sfondo, elementi in ordine, nascosti | sì | PD:32-47 | no |
| 03-02 | Griglia dell'editor | sì | PD:52-72 | no |
| 03-03 | Rettangoli di selezione lampeggianti | sì | PD:74-95, 141-198 | no |
| 03-04 | Evidenza del gruppo di destinazione | sì | PD:103-115 | no |
| 03-05 | Fascia FPS | sì | PD:119-138 | font Consolas |
| 03-06 | Gruppi e figli | sì | PD:207-215 | no |
| 03-07 | Raccolta dei limiti dell'elemento selezionato | no | PD:669-672 | no |
| 03-08 | Testo semplice con allineamento e larghezza | sì | PD:947-962, SG:254-292 | no (RichTextKit) |
| 03-09 | A capo e puntini | sì | SG:256-261 | no (RichTextKit) |
| 03-10 | Sottolineato e barrato | sì | SG:279-280 | no |
| 03-11 | Rotazione del testo | sì | SG:188-204 | no |
| 03-12 | Bagliore con modi di fusione | sì | SG:206-243 | no |
| 03-13 | Testo scorrevole | sì | PD:890-945 | no |
| 03-14 | Misura del testo | no | SG:848-873 | no |
| 03-15 | Scelta del font per nome di stile | sì | SG:296-332 | DirectWrite tramite Skia |
| 03-16 | Ricerca di font simili e ripieghi | sì | SG:334-437 | nome `Segoe UI`, `Arial` |
| 03-17 | Orologio | sì | Models/TextDisplayItem.cs:212-251 | cultura .NET |
| 03-18 | Calendario | sì | Models/TextDisplayItem.cs:254-288 | cultura .NET |
| 03-19 | Testo del sensore: modificatori e decimali | sì | Models/SensorDisplayItem.cs:408-514 | cultura .NET |
| 03-20 | Separatore delle migliaia, unità, nome | sì | Models/SensorDisplayItem.cs:516-536 | no |
| 03-21 | Scala automatica dell'unità | sì | Models/SensorDisplayItem.cs:540-650 | no |
| 03-22 | Colore del testo per soglia | sì | Models/SensorDisplayItem.cs:343-394 | no |
| 03-23 | Tabella di un plugin | sì | PD:831-888 | no |
| 03-24 | Limiti e prova di clic sugli elementi | sì | Models/DisplayItem.cs:175-197 | `System.Windows.Point` |
| 03-25 | Storia dei valori e campionamento | no | GD:84-194 | no |
| 03-26 | Minimo e massimo automatici | sì | GD:37-77 | no |
| 03-27 | Grafico a linea | sì | GD:242-316 | no |
| 03-28 | Linea con soglie a tratti colorati | sì | GD:318-354 | no |
| 03-29 | Istogramma | sì | GD:358-421 | no |
| 03-30 | Barra orizzontale e verticale | sì | GD:425-528 | no |
| 03-31 | Ciambella completa o parziale | sì | GD:529-551, SG:439-604 | no |
| 03-32 | Animazione dei valori | sì | GD:611-634 | no |
| 03-33 | Colori per soglia dei grafici | sì | GD:565-609 | no |
| 03-34 | Cornice e sfondo dei grafici | sì | GD:235-238, 554-561 | no |
| 03-35 | Copia del grafico con ribaltamento e rotazione | sì | PD:389-410 | no |
| 03-36 | Gauge: scelta e animazione dell'immagine | sì | Models/GaugeDisplayItem.cs:264-335 | no |
| 03-37 | Gauge: sovrapposizione di due immagini | sì | PD:357-388 | no |
| 03-38 | Forme (12 sagome) | sì | PD:412-618 | no |
| 03-39 | Bordo e riempimento delle forme | sì | PD:620-648 | no |
| 03-40 | Gradienti (6 tipi) | sì | SG:606-776 | no |
| 03-41 | Animazione dell'angolo del gradiente | sì | Models/ShapeDisplayItem.cs:92-117 | no |
| 03-42 | Guide | sì | PD:652-666 | no |
| 03-43 | Immagine: misura, rotazione, ribaltamento, opacità | sì | PD:241-267, SG:50-119 | no |
| 03-44 | Velo di colore sull'immagine | sì | PD:269-272 | no |
| 03-45 | Segnaposto «nessuna immagine» | sì | Extensions/SKBitmapExtensions.cs:131-192 | no |
| 03-46 | Immagine visibile per intervallo di valori | sì | Models/SensorImageDisplayItem.cs:153-183 | no |
| 03-47 | SVG vettoriale | sì | SG:92-107, LI:273-286 | no (Svg.Skia) |
| 03-48 | Decodifica di immagini fisse | sì | LI:287-329 | no (SKCodec) |
| 03-49 | Animazioni GIF/WebP | sì | LI:418-531 | no (SKCodec) |
| 03-50 | Ridimensionamento e cache dei fotogrammi | no | LI:563-773 | no |
| 03-51 | Cache su texture GPU | no | LI:602-620, 731-747 | Dispatcher WPF |
| 03-52 | Cache globale con caricamento in secondo piano | no | CA:93-187 | no |
| 03-53 | Aggiornamento periodico da URL | sì | CA:105-114, 193-250 | no |
| 03-54 | Invalidazione e mantenimento in vita | no | CA:252-298 | no |
| 03-55 | Immagini dal vivo dei plugin | sì | CA:80-91, 305-365; ProxyPluginImage.cs | memoria condivisa con nome |
| 03-56 | Video da file, URL, RTSP | sì | LI:162-229, 692-705 | FlyleafLib, Direct3D 11, FFmpeg |
| 03-57 | Volume del video | sì | LI:87-106, 344-399 | FlyleafLib/XAudio2 |
| 03-58 | Barra di controllo del video | sì | PD:274-343, 675-829 | font Segoe UI |
| 03-59 | Disegno fuori schermo in bitmap | no | Services/PanelDrawTask.cs:12-20 | no |
| 03-60 | Superficie della finestra su CPU | sì | InfoPanel.Views.Skia/SKElement.cs | WPF |
| 03-61 | Superficie della finestra su OpenGL | sì | InfoPanel.Views.Skia/SKGLElement.cs | WPF, OpenTK, GLWpfControl |
| 03-62 | Ritmo dei fotogrammi della finestra | no | DW:128-146, 430-457 | Dispatcher WPF |
| 03-63 | Ripristino di OpenGL | no | DW:489-594 | WPF, SystemEvents |
| 03-64 | Miniature dei profili | sì | Services/ProfilePreviewCoordinator.cs | WPF |
| 03-65 | Contatore FPS | sì | Utils/FpsCounter.cs | no |
| 03-66 | Adattamento e rotazione per il pannello | sì | Extensions/SKBitmapExtensions.cs:9-85 | no |
| 03-67 | Confronto a settori tra fotogrammi | no | Extensions/SKBitmapComparison.cs | no |
| 03-68 | Ridimensionamento su sfondo (`Resize`) | no | Extensions/SKBitmapExtensions.cs:87-129 | no; nessun chiamante trovato |
| 03-69 | Elenco dei font installati | sì | Utils/FontCache.cs | no |
| 03-70 | Testo compatto dei numeri nell'albero sensori | sì | Extensions/DoubleExtensions.cs | cultura .NET |
| 03-71 | Nomi di file ripuliti, sottocartelle, URL validi | no | Extensions/PathExtensions.cs, StringExtensions.cs | no |
| 03-72 | Lettura di valori da dizionario (import SensorPanel) | no | Extensions/DictionaryExtensions.cs | no |
| 03-73 | Descrizione degli enum | sì | Extensions/EnumExtensions.cs | no |

**Da non portare**: `AcceleratedGraphics`, `CompatGraphics`, `MyGraphics`, `BitmapExtensions`, `VideoBackgroundHelper`, `DeeperColorEffect`, `PerformanceSettings`, `WriteableBitmapExtensions`, `SkiaDisplayWindow`.

---

## 5. Cosa cambia nel port Linux

| Tema | Windows | Linux |
|---|---|---|
| Motore | `SkiaGraphics` | lo stesso, stesse formule per forme, gradienti, ciambella e scala dei grafici; diverso per l'allineamento del testo (3.3) e per il punto in cui si copiano le immagini (sotto) |
| Stato dell'app | singleton `ConfigModel`, `SharedModel` | `RenderContext` configurato all'avvio (`L:Drawing/RenderContext.cs`): il disegno non conosce l'interfaccia |
| Errori | annullano il fotogramma | catturati per elemento di primo livello (un gruppo conta come uno) |
| Fotogrammi | ognuno ridisegna | `SharedFrameCache`: un disegno per profilo e misura, con numero di versione che cresce solo se i pixel cambiano |
| Consumatori | sempre codifica e invio | `SharedFrameConsumer`: salta se la versione è la stessa; rinnovo almeno ogni 1000 ms |
| Riposo | nessuno | dopo 5 disegni identici l'età ammessa raddoppia fino a 100 ms |
| Ritmo | pausa dopo il lavoro | `FramePacer`: calendario assoluto, senza recuperi a raffica |
| Formato | BGRA o per dispositivo | RGBA8888 ovunque; immagini opache marcate come tali |
| Testo | composto a ogni disegno | cache LRU di 1024 blocchi, blocco globale: i font condivisi fra thread mandavano in crash Skia su FreeType |
| Font | mappatura di RichTextKit | mappatura con memoria (`CachedFontMapper`) |
| Bagliore | strati a tutta tela | strati limitati al testo e cache di 256 voci / 64 MiB (`L:Drawing/SkiaGraphics.GlowCache.cs`) |
| Video | FlyleafLib | processo `ffmpeg` che scrive RGBA su una pipe; `ffprobe` per i dati |
| GPU | OpenGL nella finestra | contesto EGL senza schermo su un thread dedicato, con ritorno alla CPU dopo errori o blocchi |
| JPEG | codificatore di Skia | libturbojpeg, con ripiego su Skia |
| Immagini dei plugin | memoria condivisa | scrittore nello stesso processo, con contatore di fotogrammi: si ricalcola solo se cambia |
| Ridimensionamento | Mitchell per immagini e plugin | Mitchell per le immagini, **bilineare** per plugin e video (`L:Models/LockedImage.cs:841-843, 904-906`) |
| Misura richiesta per le immagini | quella del profilo | quella in pixel del dispositivo, anche con la tela scalata; se combacia, copia 1:1 allineata al pixel intero, con spostamento massimo di mezzo pixel (`L:Drawing/SkiaGraphics.cs`, `DrawImage`, `TryDrawPixelAligned`) |
| Strato per l'opacità | grande quanto la tela | limitato al rettangolo dell'immagine se la rotazione è 0 |
| Chiave della cache dei fotogrammi | `DISPLAY-{Guid}` | `DISPLAY-{Guid}-{w}x{h}` (`L:Drawing/SharedFrameCache.cs:177`) |
| SVG | Svg.Skia 4.3.0 | Svg.Skia 3.2.1: possibili differenze di resa |
| Video più grandi del pannello | nessuna copia | copia ricodificata alla misura disegnata, vedi sotto |

**Funzioni presenti su Windows e assenti in Linux**: soglie e tratti colorati nei grafici, colore a soglia della barra, evidenza del gruppo di destinazione, audio dei video, barra di controllo del video (su Linux `CurrentTime` è sempre `null`, `L:Models/LockedImage.cs:54`). Per queste la sola fonte è Windows.

**Differenze volute in Linux**: guide solo in anteprima; riempimento della barra tagliato sul contenitore; con sensore hardware assente la barra non disegna un falso zero e la ciambella mostra solo sfondo e cornice; code dei grafici eliminate dopo 5 minuti senza uso. Inoltre (`L:Drawing/GraphDraw.cs`, `Run`): un sensore hardware che non risponde **non aggiunge** campioni, mentre Windows aggiunge 0; un grafico hardware ancora senza campioni mostra sfondo e cornice, mentre Windows non disegna nulla; cambiare sensore azzera animazione e intervallo automatico; il campionamento è protetto da un blocco. Linux è la versione più recente e corregge difetti: per il Rust si propone Linux, sapendo che un grafico con sensore assente apparirà diverso dal Windows attuale (niente discesa a zero).

**Nome XML diverso**: Linux salva `RefreshIntervalSeconds`, Windows `RefreshInterval`. Il Rust deve scrivere `RefreshInterval` e può accettare entrambi in lettura.

Dettagli utili del decodificatore Linux (`L:Video/FfmpegVideoDecoder.cs`):

- argomenti in `BuildArguments` (184-250), nell'ordine: `-hide_banner -loglevel error -nostdin`, eventuale `-hwaccel …`, `-stream_loop -1` per i file oppure `-rtsp_transport tcp` per le dirette, `-threads 4 -i {origine} -an -sn -filter_threads 1`, eventuale `-vf scale=W:H:flags=bilinear`, `-f rawvideo -pix_fmt rgba pipe:1`. Le dirette ignorano la scala;
- dati con `ffprobe` (252-307): larghezza, altezza, `avg_frame_rate` (30 se manca), durata; attesa massima 10 s;
- la decodifica hardware è spenta per impostazione; se `ffmpeg` esce da solo mentre è attiva, quel file passa al software per il resto della sessione (505-511);
- lettura (528-578): un fotogramma è `W*H*4` byte; si dorme se si è in anticipo di più di 2 ms; oltre 2 fotogrammi di ritardo si azzera il riferimento;
- niente `-re`: con il ciclo si blocca a ogni ripartenza; il ritmo lo tiene chi legge;
- due bitmap scambiate, numero di versione per fotogramma;
- guardiano, ogni secondo: nessun fotogramma per 5 s, o per 3 intervalli di fotogramma se sono di più (136-138); 15 s alla prima connessione dal vivo → processo terminato e riavviato dopo 2 s; se era in uso la decodifica hardware, quel video passa al software;
- la misura d'uscita cresce soltanto, dopo 1 s di richieste più grandi, e mai oltre l'originale (`VideoOutputSizePolicy`). Ogni crescita riavvia `ffmpeg`, quindi il video riparte dall'inizio.

**Copia ricodificata dei video** (`L:Video/VideoScaleCache.cs`), solo decodifica software e file locali: si fa se l'originale ha almeno 1.5 volte i pixel dell'uscita, le misure d'uscita sono pari e la durata è nota e ≤ 10 minuti (76-87). Una ricodifica alla volta, a priorità minima, H.264 `veryfast` `crf 16` (168-180). Nome del file = primi 16 byte dello SHA-256 di `1|percorso|lunghezza|data|WxH` (90-94); limite 2 GiB, si eliminano le meno usate (272-301). Non esiste su Windows; per il Rust è un'ottimizzazione da rimandare.

**Disegno su GPU** (`L:Gpu/GpuRendering.cs:23-30`): attesa massima 2 s per fotogramma, 15 s per i primi 5; dopo 3 errori di fila si torna alla CPU e si riprova ogni 5 s, al massimo 5 volte; dopo un blocco non si riprova più. Predefinito: CPU.

**JPEG** (`L:Imaging/JpegEncoder.cs`): 4:2:0, qualità limitata a 1..100, alfa ignorato (come Skia).

---

## 6. Indicazioni per il Rust

### 6.1 Moduli proposti

| Modulo | Contenuto | Righe stimate |
|---|---|---:|
| `render::context` | `RenderContext` passato per riferimento: profilo, elementi, valori dei sensori, ora, impostazioni, consumatore | 150 |
| `render::panel` | ciclo del fotogramma, selezione, griglia, fascia FPS, smistamento | 450 |
| `render::canvas` | primitive su tela (immagine, percorso, rettangolo, linea) | 350 |
| `render::text` | font, composizione, misura, bagliore, scorrimento, cache | 850 |
| `render::format` | valori, unità, scala automatica, date .NET | 500 |
| `render::chart` | storia, intervallo automatico, linea, istogramma, barra, ciambella | 650 |
| `render::shape` | sagome, gradienti, guide | 400 |
| `render::gauge` | scelta e animazione | 120 |
| `image::cache` | cache globale, caricamento, aggiornamento, scadenze | 450 |
| `image::decode` | immagini fisse, animazioni, SVG, segnaposto | 450 |
| `image::plugin` | memoria condivisa | 100 |
| `video` | decodifica, ritmo, volume, barra di controllo | 850 |
| `frame` | fotogramma condiviso, ritmo, contatore, adattamento, settori | 480 |
| **Totale** | senza i test | **circa 5.800** |

I test aggiungono circa 1.500-2.000 righe. La finestra vera e propria e la creazione della superficie appartengono alla zona delle finestre.

### 6.2 Tipi

- `RenderContext<'a> { now_utc, now_local, monotonic, profile, items, sensors: &SensorSnapshot, settings, consumer: ConsumerId, preview, scale }`. L'orologio passato come dato rende riproducibili marquee, gradienti, gauge e orologio.
- `enum Item { Text(..), Clock(..), … }` con una struct comune, invece dell'ereditarietà. L'ordine dello `switch` C# non serve più, ma le derivazioni sì: sensore, tabella, orologio e calendario sono testo.
- Stato di animazione **fuori** dal modello: `HashMap<(ConsumerId, ItemGuid), AnimState>` per valore animato, intervallo automatico, indice del gauge. Elimina l'interferenza fra consumatori descritta in 3.6. L'aspetto cambia solo dove oggi più consumatori accelerano l'animazione.
- `SensorHistory` con un campionatore proprio e `VecDeque<f64>` fino a 4096, invece del campionamento dentro il disegno.
- `Color` con lettura `#AARRGGBB`, che restituisce `Option` e non va mai in panico.

### 6.3 Crate candidati (tutti da verificare)

| Uso | Candidato | Perché / dubbio |
|---|---|---|
| Disegno 2D | `skia-safe` | stesso motore del C#: antialias, gradienti, sfocatura, modi di fusione e operazioni sui percorsi coincidono. Da verificare: binari pronti per Windows MSVC, versione di Skia vicina a SkiaSharp 3.119.2, dimensione dell'eseguibile |
| Alternativa pura Rust | `tiny-skia` | mancano composizione del testo e filtri: il risultato non sarebbe uguale |
| Testo | composizione propria su font Skia, oppure il modulo paragrafi di Skia, oppure `rustybuzz` | vedi 6.5 |
| SVG | modulo SVG di Skia oppure `resvg`/`usvg` | il C# usa Svg.Skia 4.3.0, diverso da entrambi |
| Animazioni | codec di Skia, oppure `image` / `gif` | col codec di Skia si replica la stessa sequenza |
| Video | processo `ffmpeg` come in Linux, oppure `ffmpeg-next`, oppure Media Foundation | vedi decisioni |
| JPEG | `turbojpeg` o codificatore di Skia | stesso 4:2:0 |
| Blocchi e cache | `parking_lot`, `moka` o cache propria | la scadenza scorrevole è semplice da scrivere |
| Memoria condivisa | `windows` (`OpenFileMappingW`) | sola lettura |

### 6.4 Trappole di traduzione

1. **Arrotondamenti.** `(int)` tronca verso zero, `Math.Floor` no. `Math.Round(x)` è al pari (`f64::round_ties_even`): gauge e quadrante del video. `MidpointRounding.AwayFromZero` è `f64::round`: grafici.
2. **Divisione intera** nei centri (`x + width/2`) e nei semiassi delle forme: con dimensioni dispari cambia mezzo pixel. Non passare a virgola mobile.
3. **`Math.Clamp` lancia** se min > max, `f64::clamp` va in panico. Usare `max(min).min(max)`.
4. **Conversione di NaN e infinito a intero**: in Rust satura (NaN → 0), in .NET 8 il risultato non è definito [lib]. Gauge con `Max == Min`.
5. **Formati numerici**: `{0:0.00}` di .NET arrotonda la mezza unità in su partendo dalla forma decimale; `format!("{:.2}")` parte dal valore binario esatto [lib]. Serve una funzione propria con test su 0.125, 2.675, −0.4. Attenzione: vale per i formati **personalizzati** (`{0:0.00}`, testo dei sensori); i formati standard `F` e `N` (tabelle dei plugin, migliaia, albero dei sensori) in .NET 8 partono dal valore binario esatto, come `format!` [lib].
6. **Virgola o punto**: il C# usa la lingua di Windows. Va letta dal sistema e passata alla formattazione.
7. **Date**: serve un piccolo interprete dei formati .NET (`d dd ddd dddd M MM MMM MMMM yy yyyy h hh H HH m mm s ss f… t tt`, testo tra apici, `\`, `/` e `:` secondo la lingua, formati a una lettera).
8. **`Wrap` rovesciato** (3.3) e **nomi XML** dei campi: non correggerli.
9. **Limiti del percorso**: `path.Bounds` di Skia è il rettangolo dei punti di controllo, non quello stretto [lib]. I gradienti dipendono da questo: usare la funzione equivalente.
10. **Ordine ribaltamento/rotazione** (3.12).
11. **Font condivisi fra thread**: Linux ha avuto crash (`L:Drawing/SkiaGraphics.cs`, commento a `_textLock`). In `skia-safe` molti tipi non sono `Send`: conviene un thread di disegno per profilo, con cache dei font per thread.
12. **Alfa**: tela premoltiplicata; colori degli elementi non premoltiplicati.
13. **RGB565**: su BeadaPanel il disegno avviene direttamente in 565, senza passare da 8888. Il dithering può differire se si converte dopo.
14. **Mai `return` dal ciclo** per un elemento non disegnabile: solo saltarlo.

### 6.5 Il punto più delicato: il testo

Altezza di riga, posizione della linea di base, larghezza con crenatura, scelta del font di riserva e punto dei puntini sono decisi da RichTextKit 0.4.167, che nel repo è solo un pacchetto. Per avere lo stesso risultato bisogna:

1. leggere i sorgenti di RichTextKit 0.4.167 e portare solo la parte usata: un paragrafo, uno stile, a capo, puntini, tre allineamenti, sottolineato e barrato;
2. usare le stesse metriche del font di Skia;
3. confrontare con immagini prodotte dal programma originale (sezione 7).

Il modulo paragrafi di Skia è la via più veloce, ma ha regole proprie sull'altezza di riga: va provato prima di sceglierlo.

### 6.6 Ordine di lavoro consigliato

1. Tela, colori, sfondo, forme e gradienti: nessuna dipendenza dai sensori.
2. Testo, con confronto alle immagini di riferimento.
3. Formattazione dei valori: funzioni pure.
4. Grafici, barre, ciambelle, gauge.
5. Immagini fisse, animazioni, SVG, cache.
6. Fotogramma condiviso e consumatori.
7. Video per ultimo.

---

## 7. Come provarlo senza hardware

### Immagini di riferimento

- **Dal programma Windows originale**: col server web attivo, `http://…/{id}/image` restituisce il profilo in PNG senza perdita (`Services/WebServerTask.cs:293-305`). L'amico può salvarne una per ogni profilo di prova; il Rust disegna lo stesso XML e si confrontano i pixel. È la prova migliore: stesso Windows, stessi font.
- **Dal port Linux**: `--render-once [cartella]` salva un PNG per profilo (`.reference/InfoPanel-linux/src/InfoPanel.App/HeadlessRunner.cs:51-86`). Utile per forme, grafici e immagini; non per le funzioni che Linux non ha.
- **Profili di prova** da preparare, senza elementi che dipendono dall'ora: un file per famiglia (testi, forme × gradienti con velocità 0, immagini, tabelle). Per i caratteri usare font presenti su ogni Windows (Arial, Consolas, Segoe UI).
- **Tolleranza**: geometria senza testo, differenza massima di 1-2 livelli per canale; testo, scostamento di posizione entro 1 px e differenza media bassa. Il test GPU di Linux usa una media < 3 livelli (`tests/InfoPanel.App.Tests/GpuRenderingTests.cs:80`).

### Test su funzioni pure

| Funzione | Casi |
|---|---|
| Formattazione | ogni unità del passo 7; precisione 0-3; negativi con e senza valore assoluto; divisione per 0; lingua italiana con migliaia |
| Scala automatica | `1500 MB/s → 1.50 GB/s`; `Pa`; `kHz`; `0.5 B`; 0; NaN; unità ignota |
| Intervallo automatico | primo fotogramma piatto; nuovo massimo; restringimento del 5% |
| Animazione | cicli 0; differenza < 0.001; convergenza |
| Linea e istogramma | 0, 1, 2 campioni; larghezza multipla e non multipla del passo; minimo negativo; `Max <= Min` |
| Tratti con soglie | cambio a ogni punto; solo la seconda soglia |
| Gauge | 0, 1, 2, 11 immagini; `Max == Min`; velocità con orologio finto |
| Angolo del gradiente | velocità 0, segno negativo, passaggio per 360 |
| Animazioni | durata 0 → 100 ms; istante uguale alla somma; ultimo fotogramma |
| Marquee | testo che entra; offset a tempo fisso |
| Settori | nessun cambio, un pixel, bordo parziale, unione al limite massimo |
| Adattamento | quattro rotazioni, proporzioni diverse, stessa misura |
| Ritmo e fotogramma condiviso | riportare `FramePacerTests.cs` di Linux, casi già pronti |

### Dati già presenti

- `.reference/InfoPanel-linux/tests/InfoPanel.Core.Tests/TestData/`: `displayitems.xml` (due testi e un gauge vuoto), `profiles.xml`, `settings.xml`. Troppo pochi per il disegno.
- Test Linux da tradurre: `RenderCacheTests` (cache LRU, opacità, bagliore), `VideoDecoderTests` (argomenti di ffmpeg, crescita della misura), `VideoScaleCacheTests`, `JpegEncoderTests`.
- `Images/beadapanel-demo-1.gif`: GIF animata per la decodifica.
- `InfoPanel/Resources/Overlays/*.png`: maschere con trasparenza.

### Casi limite da non dimenticare

PNG, JPEG e GIF troncati; gauge con `Max == Min`; GIF con `RestorePrevious` letta da due consumatori; destra e centro attivi insieme; gauge con `Width`/`Height` e `Scale` diverso da 100 (rettangolo di selezione); colore non valido; font inesistente; testo vuoto; `Width` 1 nella ciambella; passo griglia 0; SVG sotto i 512 byte; URL irraggiungibile al primo caricamento e durante l'aggiornamento; file sostituito mentre è in uso; stesso file a due misure; immagine di plugin che cambia dimensione; profilo con sfondo trasparente.

---

## 8. Dubbi e punti non chiari

1. **RichTextKit**: altezza di riga, linea di base, tipo di antialias, font di riserva e comportamento di `Alignment = Right` senza `MaxWidth` non sono ricavabili dal repo.
2. **`Wrap` rovesciato**: difetto o scelta? Il suggerimento dell'interfaccia dice il contrario del codice. Si propone di mantenere l'effetto.
3. **Difetti da correggere o replicare**: limite `maxValue` nei grafici (3.7); centro di rotazione degli SVG (3.12); barra del video in alto a 180° (3.13); immagine persa se l'aggiornamento fallisce (3.12); migliaia con la virgola italiana (3.4); colonne delle tabelle non scalate nelle miniature (3.5). I primi cambiano l'aspetto di profili esistenti.
4. **Guide, griglia e selezione sui pannelli USB**: su Windows ci finiscono. Voluto?
5. **Smaltimento dei fotogrammi GIF** (3.12): il metodo è applicato al fotogramma sbagliato rispetto alla regola del formato, ma anche `SKCodec` interviene in base al fotogramma precedente dichiarato [lib]. Il risultato finale su GIF particolari va osservato, non dedotto.
6. **Spazio colore**: la bitmap di composizione usa le informazioni del codec, compreso un eventuale profilo ICC; non è chiaro se il ridimensionamento lo converta o lo ignori.
7. **Mipmap `Nearest` su immagini senza mipmap**: con le miniature molto ridotte il risultato dipende da come Skia le genera.
8. **Contenuto iniziale di `new SKBitmap`** quando il colore di sfondo non è valido e quindi non si pulisce: azzerato o casuale? In Rust pulire sempre con trasparente.
9. **Ritmo reale della finestra**: `System.Timers.Timer` su Windows ha una risoluzione di circa 15 ms [lib], quindi i fotogrammi effettivi possono essere meno di quelli chiesti. Non verificabile da qui.
10. **Decodifica hardware e scatti di FlyleafLib**: la libreria è solo in forma compilata e modificata; filtro di ridimensionamento e gestione dei colori (HDR, gamma limitata) non sono noti.
11. **Stessa `cacheHint` per finestra e pannelli** (`DISPLAY-{Guid}`): con OpenGL le cache sono separate, su CPU sono condivise. A parità di misura è un vantaggio; il blocco di 50 ms può però far sparire un'immagine per un fotogramma. Non è chiaro se succeda nell'uso reale.

---

## 9. Verifica

Rilettura avversa del 24/12/2026: riletti i sorgenti Windows della zona, i modelli e le finestre citati e il progetto Linux `InfoPanel.Rendering`. Metodo: sola lettura e ricerche; nulla è stato compilato o eseguito.

- **Riferimenti ricontrollati**: 264 rimandi file:riga nelle sezioni 1-5 (contati con rg prima delle correzioni), più le affermazioni senza rimando delle stesse sezioni, non contate una a una.
- **Sbagliate o imprecise**: 10, corrette nel testo.
- **Non controllate**: le affermazioni **[lib]**, perché i sorgenti delle librerie non sono nel repo; le stime di righe e i crate delle sezioni 6.1 e 6.3.

### Correzioni

1. Turing USB (3.15): il fotogramma non parte in BGRA, viene codificato in JPEG con `JpegQuality`.
2. Port Linux (5): «stesse formule» non era vero per l'allineamento. Con destra e centro attivi insieme Windows centra, Linux allinea a destra.
3. Aggiornamento da URL su Linux (3.12): riprova dopo l'intervallo e non prima di 10 s, non «dopo 10 s».
4. Immagine fallita (3.12): «mai ritentata» non vale per gli URL con `RefreshInterval > 0`.
5. Errori su Linux (3.2, 5): la cattura è per elemento di primo livello, non per i figli dei gruppi.
6. Animazioni con `RestorePrevious` (3.12): la copia si ripristina una volta alla fine, non dopo ogni fotogramma.
7. Guardiano video Linux (5): 5 s oppure 3 intervalli di fotogramma, il maggiore.
8. Grafico a linea (3.7): il divisore è `max(Step, 1)`.
9. Rimando di `VideoBackgroundHelper` (1): sezione 3.13, non 3.12.
10. Rimando di `PerformanceSettings` (1): sezione 3.15, non 3.14.

### Lacune colmate

- Altre cause di eccezione: colori di soglia del testo, `GlowColor`, `GridLinesColor`, immagini troncate. Elenco dei colori che invece non possono essere non validi.
- Rettangolo di selezione per tipo, con le differenze dai pixel disegnati (gauge senza `Scale`, tabella sempre alta `MaxRows`).
- Valori della ciambella appena creata e `Rotation` 90 quando manca nel file; setter che ignorano valori ≤ 0.
- Gauge: nessun segnaposto, `Cache` delle immagini ignorato, `Max == Min`.
- Immagine fallita senza segnaposto; ricarica dell'immagine da sensore che torna visibile; `Cache = false` con posto già pieno.
- Difetto delle GIF con `RestorePrevious` lette da due consumatori.
- Memoria condivisa dei plugin: calcolo dell'inizio del buffer, fotogrammi misti, errore di apertura.
- Barra del video: colori e movimento della diretta, posizioni dei testi, rotazione oltre ±180.
- Volume del video in proporzione a `VolumeMax`; dimensioni rilette se ancora 0.
- Formato del calendario non valido che fa fallire la lettura del file; passi 8-10 applicati anche al testo dei sensori.
- Estremi del gradiente della barra fuori dal riempimento.
- Linux: campioni mancanti nei grafici, copie ricodificate dei video, argomenti completi di `ffmpeg`, limiti del disegno su GPU, misura in pixel del dispositivo, bilineare per plugin e video, rotazione di 180° esatta.
- Formati .NET standard e personalizzati arrotondano in modo diverso.

### Dubbi che il codice non scioglie

- Tutto ciò che decide RichTextKit (dubbio 1), compreso il font che ritrova da famiglia, peso, corsivo e larghezza: può non essere quello trovato da `CreateTypeface`.
- Se destra e centro insieme compaiano in profili veri: decide quanto pesa la correzione 2.
- Se su Windows un'immagine troncata blocchi davvero il fotogramma: dipende da `SKImage.FromBitmap(null)` [lib]. Prova semplice per l'amico: un PNG tagliato a metà in un profilo.
- Quale indice mostri un gauge con `Max == Min` su .NET 8 [lib].
- Valore di `VolumeMax` nella FlyleafLib modificata: serve per sapere a quanto corrisponde il volume 100.
- Restano aperti i dubbi 2-11 della sezione 8.
