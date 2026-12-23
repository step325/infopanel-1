# 01 — Modello degli elementi di un profilo (DisplayItem) e formato XML dei profili

Convenzioni usate nel documento:

- I percorsi `Models/…`, `Views/…`, `Utils/…`, `Drawing/…`, `Services/…`, `Enums/…` sono relativi a `/home/step325/Projects/infopanelrust/InfoPanel/`.
- `LNX:` è `/home/step325/Projects/infopanelrust/.reference/InfoPanel-linux/`.
- **[.NET]** segna un comportamento della libreria .NET (o SkiaSharp) che non sta scritto nel codice del repo: è conoscenza generale, non verificata eseguendo il programma. Va confermato con un file vero scritto da Windows (vedi §7 e §8).

## Le quattro cose da sapere subito

1. **Un file che il C# non riesce a leggere fa perdere dati al C#.**
   - `profiles.xml` illeggibile → `LoadProfilesFromFile` ingoia l'errore e restituisce `null` (`Models/ConfigModel.cs:1005-1012`) → la lista resta vuota → all'avvio viene creato «Profile 1» e chiamato `SaveProfiles()` (`App.xaml.cs:349-359`) → `SaveProfiles` cancella ogni file di `profiles/` e ogni cartella di `assets/` che non appartiene a un profilo in lista (`Models/ConfigModel.cs:925-963`). Risultato: **tutti i profili e le immagini dell'utente cancellati**. Lo stesso percorso scatta se `profiles.xml` **manca** (`Models/ConfigModel.cs:1001-1012` restituisce `null`) mentre `profiles/` e `assets/` esistono.
   - `profiles.xml` valido ma **senza nessun `<Profile>`** → `Profiles[0]` viene valutato comunque e solleva un'eccezione dentro `LoadProfiles` (`Models/ConfigModel.cs:994`), chiamato da `Initialize` (`App.xaml.cs:346`): il resto di `OnStartup` salta, e il gestore globale nasconde l'errore (`App.xaml.cs:202-212`). Il Rust non deve mai scrivere una lista di profili vuota; l'interfaccia C# impedisce di cancellare l'ultimo (`Models/ConfigModel.cs:867-879`).
   - `profiles/{guid}.xml` illeggibile → lista vuota, solo un avviso nel log (`Models/SharedModel.cs:1065-1078`) → alla chiusura `CleanupAssets` vede zero elementi e cancella tutte le immagini del profilo (`Views/Windows/MainWindow.xaml.cs:334`, `Utils/FileUtil.cs:111-132`).
   - Quindi il Rust deve scrivere solo valori che il C# accetta, e in lettura non deve mai comportarsi così.
2. **Il file contiene cose «strane» che vanno riprodotte**: l'elemento `_valueType` (campo pubblico per errore), `DisplayItemsCount` nei gruppi, `IsSelected` nei profili, `ReadOnly` nelle immagini (§3.4).
3. **L'ordine degli elementi non è quello del codice sorgente letto dall'alto in basso**: base prima della derivata; poi campi pubblici; poi proprietà scritte a mano; poi proprietà generate da `[ObservableProperty]` (§3.3).
4. **Alcuni setter cambiano il valore letto** (`Radius` del Donut sovrascrive larghezza e altezza; il formato del calendario non valido fa fallire l'intero file) (§3.6).

---

## 1. Perimetro

Letti per intero, salvo dove è indicato un intervallo.

### Windows (`InfoPanel/`)

| File | Righe |
|---|---|
| `Models/DisplayItem.cs` | 207 |
| `Models/TextDisplayItem.cs` (contiene anche `ClockDisplayItem`, `CalendarDisplayItem`) | 290 |
| `Models/SensorDisplayItem.cs` | 652 |
| `Models/TableSensorDisplayItem.cs` | 109 |
| `Models/ChartDisplayItem.cs` (contiene anche `GraphDisplayItem`, `BarDisplayItem`, `DonutDisplayItem`) | 653 |
| `Models/GaugeDisplayItem.cs` | 422 |
| `Models/ImageDisplayItem.cs` | 300 |
| `Models/SensorImageDisplayItem.cs` | 185 |
| `Models/HttpImageDisplayItem.cs` | 202 |
| `Models/ShapeDisplayItem.cs` | 151 |
| `Models/GuideDisplayItem.cs` | 57 |
| `Models/GroupDisplayItem.cs` | 94 |
| `Models/ISensorItem.cs` | 45 |
| `Models/SensorReader.cs` | 55 |
| `Models/SensorReading.cs` | 52 |
| `Models/Profile.cs` (contiene anche `TargetWindow`) | 276 |
| `Models/SharedModel.cs` | 1287 |
| `Models/SharedModel.SensorPanelImport.cs` | 441 |
| `Models/ConfigModel.cs` (letto 1-720 e 835-1171; 721-834 copia le altre impostazioni, fuori zona) | 1171 |
| `Enums/Rotation.cs`, `Enums/SensorType.cs` | 16, 9 |
| `Drawing/GradientType.cs` | 12 |
| `Services/UndoManager.cs` | 263 |
| `Utils/SensorMapping.cs`, `Utils/Debouncer.cs`, `Utils/FileUtil.cs` | 137, 51, 178 |
| `Extensions/DictionaryExtensions.cs`, `Extensions/PathExtensions.cs` (solo `SanitizeFileName`) | 22, 30 |
| Lettura parziale per gruppi/selezione/blocco: `Views/DisplayWindow.xaml.cs` (340-470, 640-1115), `Views/Components/DisplayItems.xaml.cs` (60-946), `Drawing/PanelDraw.cs` (25-250, 655-673), `App.xaml.cs` (290-375), `Views/Components/Sensors/CommonActions.xaml.cs` (60-111), `Views/Components/Sensors/SensorActions.xaml.cs` (35-125, 290-335, 455-502), `Views/Components/Sensors/PluginSensors.xaml.cs` (140-171), `Views/Windows/MainWindow.xaml.cs` (108-148, 315-338), `Views/Pages/ProfilesPage.xaml.cs` (30-130), `Views/Components/ProfilePageItemView.xaml.cs` (85-138), `Views/Components/Text/DateTimeProperties.xaml.cs` (93-108) | — |

### Linux (`LNX:`)

| File | Righe |
|---|---|
| `src/InfoPanel.Core/Models/*DisplayItem.cs`, `Profile.cs`, `SensorReading.cs`, enum: confrontati con `diff` contro quelli Windows | (vedi §5) |
| `src/InfoPanel.Core/Models/HardwareSensorIdentity.cs`, `SensorBinding.cs`, `ImageCacheHook.cs`, `ISensorItem.cs`, `SensorReader.cs` | 21, 38, 19, 36, 62 |
| `src/InfoPanel.Core/Persistence/ConfigPersistence.cs`, `ProfileTransfer.cs`, `SensorBindingMigration.cs` | 299, 171, 98 |
| `src/InfoPanel.Core/Stores/DisplayItemStore.cs` | 256 |
| `src/InfoPanel.Core/Utils/SensorMapping.cs` | 12 |
| `src/Shared/DataDirectory.cs` (1-80) | — |
| `src/InfoPanel.App/Designer/DesignerSession.cs` (285-351, appunti in XML) | — |
| `src/InfoPanel.Core/Models/SensorDemand.cs`, `LCD_ROTATION.cs` (aggiunti dalla verifica) | 205, 28 |
| `tests/InfoPanel.Core.Tests/GoldenFileTests.cs`, `ProfileTransferTests.cs`, `SensorBindingTests.cs`, `SensorBindingMigrationTests.cs`, `TestCollections.cs` | 262, 161, 148, 237, 55 |
| `tests/InfoPanel.Core.Tests/TestData/displayitems.xml`, `profiles.xml`, `settings.xml` | 77, 23, 39 |
| `tests/InfoPanel.Core.Tests/` `SensorDemandTests.cs`, `SensorIdTests.cs`, `SensorIdResolverTests.cs`, `DataDirectoryTests.cs`, `PluginLoaderSmokeTests.cs`: solo l'elenco dei casi; riguardano id `hwmon`, cartella dati e plugin, non il formato XML | 135, 82, 271, 332, 36 |

Fuori zona (altri documenti): disegno, cache immagini, impostazioni `settings.xml`, lettura HWiNFO/LHM/plugin, pannelli USB.

---

## 2. Cosa fa

### Dal punto di vista di chi usa il programma

- Un **profilo** è una tela di dimensioni fisse (predefinito 600×400, `Models/Profile.cs:69,84`) con un nome, uno sfondo, un font predefinito e una posizione su un monitor. Ogni profilo contiene un elenco ordinato di **elementi**: testo, orologio, calendario, valore di sensore, tabella, grafico, barra, ciambella, indicatore a immagini, immagine, immagine legata a un sensore, immagine da indirizzo web, forma, guida, gruppo.
- L'ordine dell'elenco è l'ordine di disegno: il primo sta sotto, l'ultimo sopra (`Drawing/PanelDraw.cs:43-47`).
- Un elemento può essere **nascosto** (non si disegna), **bloccato** (non si trascina col mouse), **selezionato** (rettangolo lampeggiante). Un **gruppo** raccoglie elementi, si può comprimere nella lista, nascondere tutto insieme e bloccare (nessuno entra o esce).
- Si può annullare e ripetere (Ctrl+Z, Ctrl+Y o Ctrl+Shift+Z, `Views/Windows/MainWindow.xaml.cs:116-135`), duplicare, spostare in su/giù, portare in cima/in fondo, cancellare con Canc.
- Le modifiche si salvano col pulsante **Save** (diventa «Save*» se ci sono modifiche, `Views/Components/DisplayItems.xaml.cs:102-114`). Se l'autosalvataggio è attivo, dopo qualche secondo di inattività viene scritta una copia di sicurezza a parte; quando si seleziona un profilo che ha una copia, il programma chiede una volta per sessione «Restore Unsaved Changes» (`Views/Components/DisplayItems.xaml.cs:116-162`).
- Un profilo si **esporta** in un file `.infopanel` (uno zip) e si **importa** da `.infopanel`, `.sensorpanel` (AIDA64 SensorPanel) e `.rslcd` (AIDA64 RemoteSensor LCD) (`Views/Pages/ProfilesPage.xaml.cs:72-86`).

### Dal punto di vista di chi lo scrive

- `DisplayItem` è una classe astratta; ogni tipo ne deriva e aggiunge proprietà osservabili. L'intero elenco viene serializzato con `XmlSerializer` di .NET come `List<DisplayItem>` con 15 tipi aggiuntivi dichiarati (`Models/SharedModel.cs:999`).
- Gli elementi sanno anche calcolare testo, colore, dimensione e rettangolo (`EvaluateText`, `EvaluateColor`, `EvaluateTextAndColor`, `EvaluateSize`, `EvaluateBounds`, `Models/DisplayItem.cs:149-157`), leggendo il valore del sensore da mappe globali (`Models/SensorReader.cs:13-53`).
- `SharedModel` (singleton) tiene per ogni profilo la collezione viva (usata dal thread dell'interfaccia) e una copia immutabile (usata da chi disegna); contiene tutte le operazioni su elenco, gruppi e selezione.
- Annulla/ripeti funziona per **istantanee XML complete** dell'elenco, non per singole azioni (`Services/UndoManager.cs:13-16`).

---

## 3. Dettaglio tecnico

### 3.1 Gerarchia dei tipi

```
DisplayItem (astratta)                       Models/DisplayItem.cs:11
├─ TextDisplayItem                           Models/TextDisplayItem.cs:10
│  ├─ ClockDisplayItem                       Models/TextDisplayItem.cs:212
│  ├─ CalendarDisplayItem                    Models/TextDisplayItem.cs:254
│  ├─ SensorDisplayItem        [ISensorItem] Models/SensorDisplayItem.cs:7
│  └─ TableSensorDisplayItem   [solo plugin] Models/TableSensorDisplayItem.cs:10
├─ ChartDisplayItem (astratta) [ISensorItem] Models/ChartDisplayItem.cs:9
│  ├─ GraphDisplayItem                       Models/ChartDisplayItem.cs:402
│  ├─ BarDisplayItem                         Models/ChartDisplayItem.cs:511
│  └─ DonutDisplayItem                       Models/ChartDisplayItem.cs:575
├─ GaugeDisplayItem            [ISensorItem] Models/GaugeDisplayItem.cs:11
├─ ImageDisplayItem                          Models/ImageDisplayItem.cs:9
│  ├─ SensorImageDisplayItem   [ISensorItem] Models/SensorImageDisplayItem.cs:7
│  └─ HttpImageDisplayItem     [ISensorItem] Models/HttpImageDisplayItem.cs:10
├─ ShapeDisplayItem                          Models/ShapeDisplayItem.cs:10
├─ GuideDisplayItem                          Models/GuideDisplayItem.cs:6
└─ GroupDisplayItem                          Models/GroupDisplayItem.cs:11
```

`ISensorItem` = HWiNFO + Libre + Plugin (`Models/ISensorItem.cs:11`). `TableSensorDisplayItem` implementa solo `IPluginSensorItem` (`Models/ISensorItem.cs:37-44`): non ha `Id/Instance/EntryId/LibreSensorId/HwInfoRemoteIndex`.

`Kind` (testo mostrato nella lista, non salvato): Group, Sensor, Table, Clock, Calendar, Http Image, Sensor Image, Image, Text, Graph, Bar, Gauge, Donut, Shape, Guide (`Models/DisplayItem.cs:56-96`).

### 3.2 File su disco

Cartella base su Windows: `%LOCALAPPDATA%\InfoPanel` (`Models/ConfigModel.cs:909`).

| Percorso relativo | Contenuto | Riferimento |
|---|---|---|
| `profiles.xml` | `List<Profile>`; radice `ArrayOfProfile` | `Models/ConfigModel.cs:916-923` |
| `profiles/{guid}.xml` | `List<DisplayItem>`; radice `ArrayOfDisplayItem` | `Models/SharedModel.cs:993-1002` |
| `profiles/{guid}.xml.tmp`, `.bak` | file temporanei del salvataggio | `Models/SharedModel.cs:997-1009` |
| `assets/{guid}/<file>` | immagini del profilo | `Utils/FileUtil.cs:40-59` |
| `autosave/profiles/{guid}.xml` | copia di sicurezza, stesso formato | `Models/ConfigModel.cs:164-167, 884-903` |
| `autosave/profile_{guid:N}.xml` (+`.tmp`,`.bak`) | residuo di versioni vecchie: si cancella soltanto | `Models/ConfigModel.cs:230-238` |

`{guid}` è il formato .NET predefinito: minuscolo, con trattini, senza graffe (esempio reale `b1480583-5510-4f08-9ecb-acc427ab1afe`, `LNX:tests/InfoPanel.Core.Tests/TestData/profiles.xml:4`).

**Scrittura di `profiles/{guid}.xml`**: serializza su `.tmp`; se il file esiste `File.Replace(tmp, file, bak, ignoreMetadataErrors)` e poi cancella il `.bak`; altrimenti `File.Move` (`Models/SharedModel.cs:996-1009`). **Scrittura di `profiles.xml`**: direttamente sul file, non atomica (`Models/ConfigModel.cs:919-923`).

**Pulizia dentro `SaveProfiles`**: cancella ogni file di `profiles/` diverso da `{guid}.xml` dei profili in lista e ogni cartella di `assets/` senza profilo (`Models/ConfigModel.cs:925-963`). **Pulizia alla chiusura** (`CleanupAssets`): per ogni profilo in `profiles.xml` cancella gli asset non citati da nessun `ImageDisplayItem`/`GaugeDisplayItem` (anche dentro i gruppi) del file salvato, confrontando il percorso come stringa esatta (`Utils/FileUtil.cs:88-176`).

### 3.3 Formato XML comune

Impostazioni di scrittura: `XmlWriterSettings { Encoding = Encoding.UTF8, Indent = true }` (`Models/SharedModel.cs:1000`, `Models/ConfigModel.cs:918`). Conseguenze:

| Aspetto | Valore | Prova |
|---|---|---|
| BOM | sì, `EF BB BF` in testa | byte dei file di prova `displayitems.xml:1` e `profiles.xml:1` |
| Dichiarazione | `<?xml version="1.0" encoding="utf-8"?>` | `LNX:…/TestData/displayitems.xml:1` |
| Radice | `<ArrayOfDisplayItem xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema">` (xsi prima di xsd) | `displayitems.xml:2` |
| Rientro | 2 spazi | `displayitems.xml:3-4` |
| A capo | `\n` nei file di prova (scritti su Linux); `\r\n` su Windows, perché `NewLineChars` segue il sistema **[.NET]** | nessun `\r` nei file di prova |
| Fine file | nessun a capo dopo l'ultimo tag | byte finali di `displayitems.xml` |
| Elemento vuoto | `<FontStyle />` con spazio | `displayitems.xml:18` |
| Tipo | ogni voce è `<DisplayItem xsi:type="NomeClasse">`; il nome è quello della classe senza namespace | `displayitems.xml:3,55` |
| Attributi | nessuno, tranne `xsi:type` e `xsi:nil` | non esiste `XmlAttribute` nei modelli (ricerca su tutto `InfoPanel/`) |
| Omissioni | nessun elemento viene saltato perché «uguale al predefinito»: si scrivono sempre tutti, tranne stringhe e oggetti nulli | non esistono `DefaultValue(` né `ShouldSerialize` nel codice (ricerca su tutto `InfoPanel/`) |
| `xsi:type` sconosciuto | eccezione, **tutto il file non si carica** **[.NET]**; valgono solo i 15 nomi di §3.1 | elenco in `Models/SharedModel.cs:999,1063` |

`settings.xml` è diverso: serializzato direttamente su uno stream (`Models/ConfigModel.cs:601-606`), senza BOM (primi byte del file di prova `3C 3F 78`).

**Tipi di valore:**

| Tipo C# | Testo nell'XML | Note |
|---|---|---|
| `string` | testo con `&amp; &lt; &gt;`; un a capo dentro il testo diventa `\r\n` su Windows e si rilegge `\n` **[.NET]** | `null` → elemento **assente**; `""` → `<X />`. I caratteri di controllo non ammessi in XML 1.0 fanno fallire la scrittura **[.NET]** |
| `bool` | `true` / `false` | in lettura accetta anche `1` / `0` **[.NET]** |
| `int`, `uint` | decimale | |
| `double`, `float` | formato indipendente dalla lingua, più corto che si rilegge uguale (`1.33`, `profiles.xml:22`) | infinito `INF`/`-INF`, `NaN`; esponente per numeri molto grandi o piccoli (`1E+15`, `1E-05`) **[.NET]**. Il Rust può scrivere la forma estesa, ma in lettura deve accettare tutte queste |
| `double?` nullo | `<Threshold xsi:nil="true" />` **[.NET]** | solo `ChartDisplayItem.Threshold` e `Threshold2` (`Models/ChartDisplayItem.cs:269-313`) |
| enum | nome del membro, maiuscole/minuscole esatte (`NOW`, `displayitems.xml:62`) | nome sconosciuto → eccezione, **tutto il file non si carica** **[.NET]** |
| `Guid` | `d` minuscolo con trattini | solo in `Profile` |
| colori | stringhe `#RRGGBB` o `#AARRGGBB` (**alfa davanti**) | §3.7 |
| date | nessuna data viene salvata in questi file | |
| riferimento a oggetto nullo (`TargetWindow`) | elemento assente | `profiles.xml` non lo contiene |

**Ordine degli elementi.** Regola ricavata dai file di prova e verificata voce per voce:

1. membri della classe base, poi della derivata (`displayitems.xml:4-9` poi `:10…`);
2. dentro una classe, prima i **campi pubblici** (`_valueType` precede `SensorName`, `displayitems.xml:62-63`, benché nel sorgente sia dichiarato molto dopo, `Models/GaugeDisplayItem.cs:104`);
3. poi le proprietà scritte a mano, nell'ordine del sorgente;
4. poi le proprietà generate da `[ObservableProperty]`, nell'ordine del sorgente (`IsLocked` e `Rotation` dopo `X`/`Y`, `displayitems.xml:8-9`; `Width`/`Height` del Gauge dopo `Images`, `displayitems.xml:74-76`).

In lettura `XmlSerializer` accetta gli elementi in qualunque ordine, perché nessun membro ha `Order` **[.NET]**; ignora gli elementi sconosciuti (`LNX:README.md:420-421`) e per quelli mancanti lascia il valore predefinito del costruttore senza parametri. Per prudenza il Rust deve scrivere nell'ordine qui sotto.

### 3.4 Proprietà per tipo, nell'ordine di scrittura

Tutte le proprietà elencate sono salvate con il nome indicato. «Predefinito» è il valore usato se l'elemento manca (costruttore senza parametri).

#### A. Comuni a tutti (`DisplayItem`)

| # | Elemento | Tipo | Predefinito | Rif. |
|---|---|---|---|---|
| 1 | `Name` | string | `DisplayItem` (Graph→`Graph`, Bar→`Bar`, Donut→`Donut`, Gauge→`Gauge`) | `Models/DisplayItem.cs:46-54,111-114`; `Models/ChartDisplayItem.cs:485,555,618`; `Models/GaugeDisplayItem.cs:222` |
| 2 | `Hidden` | bool | `false` | `:98-109` |
| 3 | `X` | int | `100` | `:122-130` |
| 4 | `Y` | int | `100` | `:131-139` |
| 5 | `IsLocked` | bool | `false` | `:22-23` |
| 6 | `Rotation` | int (gradi) | `0`; Donut `90` | `:141-142`; `Models/ChartDisplayItem.cs:619` |

Non salvati: `Guid` (nuovo a ogni caricamento, `:13-14`), `Profile` (`:16-17`), `ProfileGuid` (`:19-20`), `Selected` (`:33-41`), `MouseOffset` (`:43-44`), `Kind` (sola lettura, `:56`).

#### B. `TextDisplayItem` (dopo A)

| # | Elemento | Tipo | Predefinito | Note | Rif. `Models/TextDisplayItem.cs` |
|---|---|---|---|---|---|
| 1 | `Font` | string | prima famiglia di font del sistema | `null` ignorato | 12-23 |
| 2 | `FontSize` | int | `20` | ≤0 ignorato | 28-41 |
| 3 | `Bold` | bool | `false` | | 43-52 |
| 4 | `Italic` | bool | `false` | | 54-63 |
| 5 | `Underline` | bool | `false` | | 65-74 |
| 6 | `Strikeout` | bool | `false` | | 76-85 |
| 7 | `Color` | string | `#000000` | aggiunge `#` se manca, nessuna validazione | 87-105 |
| 8 | `Uppercase` | bool | `false` | usato **solo** da orologio e calendario (238, 275): su testo e sensori si salva ma non ha effetto | 113-122 |
| 9 | `GlowRadius` | int | `8` | limitato a 2…20 | 148-153 |
| 10 | `FontStyle` | string | `""` | nome dello stile del font | 25-26 |
| 11 | `RightAlign` | bool | `false` | | 107-108 |
| 12 | `CenterAlign` | bool | `false` | | 110-111 |
| 13 | `Wrap` | bool | `true` | | 124-125 |
| 14 | `Ellipsis` | bool | `true` | | 127-128 |
| 15 | `Width` | int | `0` (= automatica) | | 130-131 |
| 16 | `Height` | int | `0` | | 133-134 |
| 17 | `Marquee` | bool | `false` | | 136-137 |
| 18 | `MarqueeSpeed` | int | `50` | | 139-140 |
| 19 | `MarqueeSpacing` | int | `40` | | 142-143 |
| 20 | `GlowEnabled` | bool | `false` | | 145-146 |
| 21 | `GlowColor` | string | `#000000` | nessun controllo | 155-156 |
| 22 | `GlowBlendMode` | string | `SrcOver` | nome di `SKBlendMode` | 158-160 |

(La posizione di `GlowRadius` è dedotta dalla regola: i file di prova sono precedenti all'aggiunta dell'alone.)

#### C. `ClockDisplayItem`, `CalendarDisplayItem` (dopo A, B)

| Tipo | Elemento | Predefinito | Setter | Rif. `Models/TextDisplayItem.cs` |
|---|---|---|---|---|
| Clock | `Format` | `hh:mm:ss tt` | formato non valido → ignorato | 214-227 |
| Calendar | `Format` | `dd/MM/yyyy` | formato non valido → **eccezione** (durante la lettura fa fallire tutto il file) | 256-265 |

Una stringa vuota è un formato valido (data e ora generali), e una stringa di **un solo carattere** (`d`, `t`, `D`…) è per .NET un formato *standard*, non un modello: `d` dà la data breve, non il giorno **[.NET]**. Il Rust deve trattare a parte questi due casi.

#### D. Blocco sensore (comune a Sensor, Chart, Gauge, SensorImage, HttpImage)

| # | Elemento | Tipo | Predefinito | Note |
|---|---|---|---|---|
| 1 | `_valueType` | enum `SensorValueType` | `NOW` | campo pubblico per errore; è lo stesso dato di `ValueType` |
| 2 | `SensorName` | string | `""` | |
| 3 | `SensorType` | enum `SensorType` | `HwInfo` | |
| 4 | `HwInfoRemoteIndex` | int | `-1` (= locale) | |
| 5 | `Id` | uint | `0` | |
| 6 | `Instance` | uint | `0` | |
| 7 | `EntryId` | uint | `0` | |
| 8 | `LibreSensorId` | string | `""` | |
| 9 | `PluginSensorId` | string | `""` | |
| 10 | `ValueType` | enum | `NOW` | |

Rif.: `Models/SensorDisplayItem.cs:9-97`, `Models/ChartDisplayItem.cs:11-99`, `Models/GaugeDisplayItem.cs:14-112`, `Models/SensorImageDisplayItem.cs:9-97`, `Models/HttpImageDisplayItem.cs:12-100`.

Enum: `Enums/Rotation.cs` **non** c'entra con l'elemento `Rotation` (gradi interi): ha `RotateNone`(0), `Rotate90FlipNone`(1), `Rotate180FlipNone`(2), `Rotate270FlipNone`(3) (`Enums/Rotation.cs:5-15`) ed è usato solo da `Models/VideoBackgroundHelper.cs:12-32`; i pannelli USB in `settings.xml` usano `LCD_ROTATION`, con gli stessi nomi (`ViewModels/UsbPanelsViewModel.cs:15-25`). `SensorType` = `HwInfo`(0), `Libre`(1), `Plugin`(2) (`Enums/SensorType.cs:3-8`); `SensorValueType` = `NOW`, `MIN`, `MAX`, `AVERAGE` (`Models/ISensorItem.cs:6-9`).

`_valueType` e `ValueType` scrivono sullo stesso campo; in lettura vince l'ultimo incontrato, cioè `ValueType`.

#### E. `SensorDisplayItem` (dopo A, B): blocco D, poi

| # | Elemento | Tipo | Predefinito | Rif. `Models/SensorDisplayItem.cs` |
|---|---|---|---|---|
| 11 | `Threshold1` | double | `0` | 99-107 |
| 12 | `Threshold1Color` | string | `#000000` | 109-127 |
| 13 | `Threshold2` | double | `0` | 129-137 |
| 14 | `Threshold2Color` | string | `#000000` | 139-157 |
| 15 | `ShowName` | bool | `false` | 159-167 |
| 16 | `Unit` | string | `""` | 169-177 |
| 17 | `OverrideUnit` | bool | `false` | 179-187 |
| 18 | `ShowUnit` | bool | `true` | 189-197 |
| 19 | `AutoScale` | bool | `false` | 199-207 |
| 20 | `SeparateUnitWithSpace` | bool | `false` | 209-217 |
| 21 | `OverridePrecision` | bool | `false` | 219-227 |
| 22 | `Precision` | int | `0` | 229-237 |
| 23 | `ShowThousandsSeparator` | bool | `false` | 239-247 |
| 24 | `AdditionModifier` | double | `0` | 249-257 |
| 25 | `AbsoluteAddition` | bool | `true` | 259-267 |
| 26 | `MultiplicationModifier` | double | `1` | 269-277 |
| 27 | `DivisionToggle` | bool | `false` | 279-280 |

#### F. `TableSensorDisplayItem` (dopo A, B)

`_valueType` (campo pubblico, `NOW`, 18-19), poi generate: `SensorName` `""` (12-13), `SensorType` **`Plugin`** (15-16), `ValueType` `NOW` (18-19), `PluginSensorId` `""` (21-22), `MaxRows` int `10` (24-25), `ShowHeader` bool `true` (27-28), `TableFormat` string `0:10|1:10|2:10|3:10|4:10|5:10` (30-31). Rif. `Models/TableSensorDisplayItem.cs`.

`TableFormat`: voci separate da `|`, ognuna `indiceColonna:larghezza` (`:64-77`).

#### G. `ChartDisplayItem` (dopo A): blocco D, poi

| # | Elemento | Tipo | Predefinito | Note | Rif. `Models/ChartDisplayItem.cs` |
|---|---|---|---|---|---|
| 11 | `MinValue` | int | `0` | | 101-109 |
| 12 | `MaxValue` | int | `100` | | 111-119 |
| 13 | `AutoValue` | bool | `false` | | 121-129 |
| 14 | `Width` | int | `400` | ≤0 ignorato | 131-144 |
| 15 | `Height` | int | `50` | ≤0 ignorato | 146-158 |
| 16 | `FlipX` | bool | `false` | | 160-169 |
| 17 | `Frame` | bool | `true` | | 171-179 |
| 18 | `FrameColor` | string | `#000000` | colore validato | 181-205 |
| 19 | `Background` | bool | `true` | | 207-215 |
| 20 | `BackgroundColor` | string | `#FFFFFF` | validato | 217-241 |
| 21 | `Color` | string | `#808080` | validato | 243-267 |
| 22 | `Threshold` | double? | nullo | | 269-277 |
| 23 | `ThresholdColor` | string | `#DD8800` | validato | 279-303 |
| 24 | `Threshold2` | double? | nullo | | 305-313 |
| 25 | `Threshold2Color` | string | `#FF0000` | validato | 315-339 |

Poi, a seconda del tipo:

- **`GraphDisplayItem`**: `Type` enum `LINE`/`HISTOGRAM`, predefinito `LINE` (404-417); `Thickness` int `2`, ≤0 ignorato (419-431); `Step` int `4`, ≤0 ignorato (433-445); `Fill` bool `true` (447-455); `FillColor` string `#3C888DFF`, validato (457-481).
- **`BarDisplayItem`**: `Gradient` bool `true` (517-525); `GradientColor` string `#3B3B3B`, validato (527-551); `CornerRadius` int `0` (514-515, generata → per ultima).
- **`DonutDisplayItem`**: `Radius` int calcolato = `Width / 2`, divisione intera (577-585); se l'elemento manca restano `Width`/`Height` (predefiniti 400×50), se vale ≤0 è ignorato dai setter di `Width`/`Height`; `Thickness` int `10`, ≤0 ignorato (587-599); `Span` int `360`, accettato solo 1…360 (601-614).

I costruttori con nome usati quando l'utente crea una ciambella impostano altri valori: `Frame=false`, `BackgroundColor=#FFDCDCDC`, 100×100, `Rotation=90` (`:622-644`). Non sono i predefiniti di lettura.

#### H. `GaugeDisplayItem` (dopo A)

Ordine completo: `_valueType`, `SensorName`, `SensorType`, `HwInfoRemoteIndex`, `Id`, `Instance`, `EntryId`, `LibreSensorId`, `PluginSensorId`, **`FlipX`** (bool `false`, 94-102), `ValueType`, `MinValue` (**double** `0`, 114-122), `MaxValue` (**double** `100`, 124-132), `Scale` (int `100`, 134-142), `AnimationSpeed` (double `0`, 147-155), `Images` (165-173), `Width` (int `0`, 157-158), `Height` (int `0`, 160-161). Rif. `Models/GaugeDisplayItem.cs`.

`Images` è un elenco di `ImageDisplayItem`: ogni voce si chiama `<ImageDisplayItem>` (nome del tipo dichiarato, senza `xsi:type`) **[.NET]**; vuoto → `<Images />` (`displayitems.xml:74`). Non salvate: `DisplayImage`, `CurrentImage` (sola lettura, 178, 337).

Lo `Scale` del gauge viene **copiato dentro l'immagine** ogni volta che la si mostra (274, 282, 327, 332, 345): nel file lo `Scale` delle singole immagini può quindi valere 100 o quello del gauge, a seconda di quali sono state disegnate. In lettura conta solo quello del gauge.

#### I. `ImageDisplayItem` (dopo A)

| # | Elemento | Tipo | Predefinito | Note | Rif. `Models/ImageDisplayItem.cs` |
|---|---|---|---|---|---|
| 1 | `Type` | enum `FILE`/`URL`/`RTSP` | `FILE` | | 11-25 |
| 2 | `ReadOnly` | bool | `false` | sempre `false`; il setter non fa nulla | 27-31 |
| 3 | `FilePath` | string? | nullo | assente se nullo | 36-45 |
| 4 | `RelativePath` | bool | `false` | | 47-57 |
| 5 | `RtspUrl` | string? | nullo | accetta vuoto, `rtsp://` (maiuscole indifferenti), `rtsps://` (esatto); altro ignorato | 62-82 |
| 6 | `HttpUrl` | string? | nullo | accetta vuoto, `http://` (indifferenti), `https://` (esatto); altro ignorato | 84-105 |
| 7 | `Cache` | bool | `true` | | 139-147 |
| 8 | `RefreshInterval` | int secondi | `0` = mai | negativi → 0 | 149-159 |
| 9 | `Scale` | int % | `100` | | 172-180 |
| 10 | `Layer` | bool | `false` | | 188-196 |
| 11 | `LayerColor` | string | `#77FFFFFF` | validato | 198-222 |
| 12 | `ShowPanel` | bool | `false` | | 33-34 |
| 13 | `Volume` | int | `0` | | 59-60 |
| 14 | `Width` | int | `0` = naturale | | 182-183 |
| 15 | `Height` | int | `0` | | 185-186 |

Non salvati: `PersistentCache` (161-170), `CalculatedPath` (107-137).

- **`SensorImageDisplayItem`** (dopo A, I): blocco D, poi `Threshold1` double `0`, `Threshold2` double **`100`** (`Models/SensorImageDisplayItem.cs:99-117`).
- **`HttpImageDisplayItem`** (dopo A, I): blocco D. Ridefinisce con `new` `Type` (sempre `URL`), `ReadOnly` (sempre `true`, senza setter), `HttpUrl` (= testo attuale del sensore, setter vuoto) (`Models/HttpImageDisplayItem.cs:102-132`). Nel file quindi `Type` vale `URL` e `HttpUrl` contiene l'indirizzo **del momento** (assente se il sensore non risponde) **[.NET]**: in lettura entrambi vanno ignorati. Il testo del sensore può essere anche `plugin-image://{pluginId}/{imageId}` (`Utils/Cache.cs:41,54`), non solo un indirizzo http. Poiché `HttpUrl` cambia col sensore, anche il confronto delle istantanee per annullare (§3.11) può vedere una «modifica» che l'utente non ha fatto. La lettura completa di questo tipo funziona: è coperta dal test `"http"` (`LNX:tests/InfoPanel.Core.Tests/SensorBindingTests.cs:36-69`).

  Attenzione: `new` non è `override`. Codice che tratta l'oggetto come `ImageDisplayItem` vede `Type = FILE` e `CalculatedPath = FilePath` (per esempio `Utils/FileUtil.cs:159-165`).

#### J. `ShapeDisplayItem` (dopo A, tutte generate, `Models/ShapeDisplayItem.cs:35-78`)

`Type` (`Rectangle`), `Width` `100`, `Height` `100`, `CornerRadius` `25`, `ShowFrame` `true`, `FrameThickness` `5`, `FrameColor` `#FFFF0000`, `ShowFill` `true`, `FillColor` `#FFFF0000`, `ShowGradient` `true`, `GradientColor` `#FF00FF00`, `GradientColor2` `#FF0000FF`, `GradientType` (`Linear`), `GradientAngle` `0`, `GradientAnimationSpeed` `300`.

- `ShapeType`: `Rectangle, Capsule, Trapezoid, Parallelogram, Ellipse, Triangle, Pentagon, Hexagon, Octagon, Star, Plus, Arrow` (12-33).
- `GradientType`: `Linear, Sweep, Radial, Diamond, Reflected, Spiral` (`Drawing/GradientType.cs:3-11`).
- `GradientAnimationSpeed`: il commento dice millisecondi, ma l'uso è **gradi al secondo** (`Models/ShapeDisplayItem.cs:78,97`).
- Nessun colore viene validato o normalizzato.

#### K. `GuideDisplayItem` (dopo A): `Length` int `200`, `Color` string `#FF00FFFF` (`Models/GuideDisplayItem.cs:11-15`).

#### L. `GroupDisplayItem` (dopo A)

| # | Elemento | Tipo | Predefinito | Rif. `Models/GroupDisplayItem.cs` |
|---|---|---|---|---|
| 1 | `DisplayItems` | elenco di `<DisplayItem xsi:type="…">` | vuoto | 13 |
| 2 | `DisplayItemsCount` | int | numero di figli | 22-23, 33-42 |
| 3 | `IsExpanded` | bool | `true` | 25-26 |

`DisplayItemsCopy` non si salva (19-20). In scrittura mettere il conteggio vero; in lettura ignorarlo e ricalcolare. Il formato ammette gruppi dentro gruppi, l'interfaccia li vieta (§3.10).

### 3.5 `Profile` (`profiles.xml`, `<ArrayOfProfile><Profile>…`)

Ordine confermato da `LNX:…/TestData/profiles.xml:4-22`. Rif. `Models/Profile.cs`.

| # | Elemento | Tipo | Predefinito | Note | Righe |
|---|---|---|---|---|---|
| 1 | `Guid` | Guid | nuovo | | 41-49 |
| 2 | `Name` | string | `Profile` | | 51-67 |
| 3 | `Width` | int | `600` | ≤0 ignorato | 69-82 |
| 4 | `Height` | int | `400` | ≤0 ignorato | 84-96 |
| 5 | `Drag` | bool | `true` | | 101-109 |
| 6 | `BackgroundColor` | string | `#FFFFFFFF` | aggiunge `#` | 111-129 |
| 7 | `Active` | bool | `true` | | 131-139 |
| 8 | `Topmost` | bool | `false` | | 147-153 |
| 9 | `Font` | string | prima famiglia di sistema | | 155-167 |
| 10 | `FontSize` | int | `26` | ≤0 ignorato | 169-181 |
| 11 | `Color` | string | `#FF000000` | aggiunge `#` | 183-201 |
| 12 | `WindowX` | int | `0` | relativo al monitor | 212-220 |
| 13 | `WindowY` | int | `0` | | 222-231 |
| 14 | `TargetWindow` | oggetto | assente | figli `X`, `Y`, `Width`, `Height`, `DeviceName` (assente se nullo); `Name` non si salva | 233-242, 10-37 |
| 15 | `Resize` | bool | `true` | | 244-252 |
| 16 | `StrictWindowMatching` | bool | `false` | | 254-260 |
| 17 | `TriggerProcessNames` | string? | assente | nomi separati da virgola | 262-269 |
| 18 | `IsSelected` | bool | `false` | **si salva** benché ci sia `[XmlIgnore]`: l'attributo è sul campo e non passa alla proprietà generata; confermato da `profiles.xml:19` | 56-58 |
| 19 | `ShowFps` | bool | `false` | | 98-99 |
| 20 | `OpenGL` | bool | `false` | | 141-142 |
| 21 | `FontScale` | float | `1.33` | | 144-145 |

`PreviewBitmap` non si salva (53-54).

`Font` e i colori `null` sono ignorati (117-120, 162-165, 189-192); i colori non sono validati.

**Scelta del monitor** (`Views/DisplayWindow.xaml.cs:838-872`): prima stesso `DeviceName` **e** stesse dimensioni; se `StrictWindowMatching` è falso, poi solo il nome, poi solo le dimensioni, poi il primo monitor. Con la corrispondenza stretta e nessun monitor adatto la finestra si nasconde. `X` e `Y` di `TargetWindow` non servono alla ricerca. Posizione finale = angolo del monitor + `WindowX`/`WindowY`, in pixel fisici.

### 3.6 Effetti dei setter durante la lettura

Il lettore .NET crea l'oggetto col costruttore senza parametri e poi chiama i setter nell'ordine degli elementi nel file. Da riprodurre:

- **Donut**: `Radius` arriva dopo `Width`/`Height` e impone `Width = Height = Radius*2` (`Models/ChartDisplayItem.cs:577-585`). Una ciambella salvata con `Width=101` torna a 100; una rettangolare torna quadrata.
- **Calendar.Format** non valido → eccezione → file intero rifiutato (`Models/TextDisplayItem.cs:260-264`, `Models/SharedModel.cs:1074-1078`). Il Rust non deve mai scriverne uno.
- `GlowRadius` limitato 2…20; `RefreshInterval` ≥ 0; dimensioni ≤ 0 ignorate dove indicato; colori validati solo in Chart e `LayerColor`.
- `GaugeDisplayItem.MinValue/MaxValue` sono `double`, quelli dei `Chart` sono `int`: scrivere `12.5` in un grafico farebbe fallire il file.
- Un colore vuoto diventa `#` in `TextDisplayItem`, nelle soglie di `SensorDisplayItem` e in `Profile` (nessuna validazione); in `ChartDisplayItem` e `LayerColor` `#` è rifiutato e resta il valore precedente **[SkiaSharp]**.

Dopo la lettura ogni elemento di primo livello riceve `SetProfile(profile)`; il gruppo lo passa ai figli (`Models/GroupDisplayItem.cs:84-92`), il Gauge lo passa alle immagini e mette `PersistentCache = true` (`Models/GaugeDisplayItem.cs:391-400`).

### 3.7 Colori

- Normalizzazione: se manca `#` lo aggiunge; `null` ignorato.
- Validazione con `SKColor.Parse` solo in `ChartDisplayItem` e derivati e `ImageDisplayItem.LayerColor`; valore non valido → resta il precedente.
- `SKColor` accetta `RGB`, `ARGB`, `RRGGBB`, `AARRGGBB` **[SkiaSharp, da verificare]**. Nel formato a 8 cifre l'alfa è in testa: lo dimostrano `#77FFFFFF` (velo semitrasparente, `Models/ImageDisplayItem.cs:198`) e `#7F{RRGGBB}` (riempimento a metà trasparenza, `Models/SharedModel.SensorPanelImport.cs:184`).
- Conservare la stringa originale (maiuscole comprese): non riscriverla da un valore interpretato.

### 3.8 Esempio reale

Da `LNX:tests/InfoPanel.Core.Tests/TestData/displayitems.xml` (righe 1-28 e 55-78). È stato scritto dalla versione 1 Linux: mancano gli elementi aggiunti dopo e `SensorType` vale `Hwmon`, che **su Windows non esiste**.

```xml
<?xml version="1.0" encoding="utf-8"?>
<ArrayOfDisplayItem xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance" xmlns:xsd="http://www.w3.org/2001/XMLSchema">
  <DisplayItem xsi:type="TextDisplayItem">
    <Name>Go to Design tab to start your journey.</Name>
    <Hidden>false</Hidden>
    <X>50</X>
    <Y>100</Y>
    <IsLocked>false</IsLocked>
    <Rotation>0</Rotation>
    <Font>Arial</Font>
    <FontSize>20</FontSize>
    <Bold>false</Bold>
    <Italic>true</Italic>
    <Underline>false</Underline>
    <Strikeout>false</Strikeout>
    <Color>#000000</Color>
    <Uppercase>false</Uppercase>
    <FontStyle />
    <RightAlign>false</RightAlign>
    <CenterAlign>false</CenterAlign>
    <Wrap>true</Wrap>
    <Ellipsis>true</Ellipsis>
    <Width>0</Width>
    <Height>0</Height>
    <Marquee>false</Marquee>
    <MarqueeSpeed>50</MarqueeSpeed>
    <MarqueeSpacing>40</MarqueeSpacing>
  </DisplayItem>
  <DisplayItem xsi:type="GaugeDisplayItem">
    <Name>Pin 5</Name>
    <Hidden>false</Hidden>
    <X>100</X>
    <Y>100</Y>
    <IsLocked>false</IsLocked>
    <Rotation>0</Rotation>
    <_valueType>NOW</_valueType>
    <SensorName>Pin 5</SensorName>
    <SensorType>Hwmon</SensorType>
    <Id>0</Id>
    <Instance>0</Instance>
    <EntryId>0</EntryId>
    <LibreSensorId>hwmon4/curr5</LibreSensorId>
    <PluginSensorId />
    <ValueType>NOW</ValueType>
    <MinValue>0</MinValue>
    <MaxValue>100</MaxValue>
    <Scale>100</Scale>
    <Images />
    <Width>0</Width>
    <Height>0</Height>
  </DisplayItem>
</ArrayOfDisplayItem>
```

Esempio **costruito dalle regole** (non preso da un file vero) di un gruppo con una barra scritta dalla versione Windows attuale:

```xml
  <DisplayItem xsi:type="GroupDisplayItem">
    <Name>New Group</Name>
    <Hidden>false</Hidden>
    <X>100</X>
    <Y>100</Y>
    <IsLocked>false</IsLocked>
    <Rotation>0</Rotation>
    <DisplayItems>
      <DisplayItem xsi:type="BarDisplayItem">
        <Name>CPU</Name>
        <Hidden>false</Hidden>
        <X>10</X>
        <Y>20</Y>
        <IsLocked>false</IsLocked>
        <Rotation>0</Rotation>
        <_valueType>NOW</_valueType>
        <SensorName>CPU</SensorName>
        <SensorType>Libre</SensorType>
        <HwInfoRemoteIndex>-1</HwInfoRemoteIndex>
        <Id>0</Id>
        <Instance>0</Instance>
        <EntryId>0</EntryId>
        <LibreSensorId>/amdcpu/0/load/0</LibreSensorId>
        <PluginSensorId />
        <ValueType>NOW</ValueType>
        <MinValue>0</MinValue>
        <MaxValue>100</MaxValue>
        <AutoValue>false</AutoValue>
        <Width>400</Width>
        <Height>50</Height>
        <FlipX>false</FlipX>
        <Frame>true</Frame>
        <FrameColor>#000000</FrameColor>
        <Background>true</Background>
        <BackgroundColor>#FFFFFF</BackgroundColor>
        <Color>#808080</Color>
        <Threshold xsi:nil="true" />
        <ThresholdColor>#DD8800</ThresholdColor>
        <Threshold2 xsi:nil="true" />
        <Threshold2Color>#FF0000</Threshold2Color>
        <Gradient>true</Gradient>
        <GradientColor>#3B3B3B</GradientColor>
        <CornerRadius>0</CornerRadius>
      </DisplayItem>
    </DisplayItems>
    <DisplayItemsCount>1</DisplayItemsCount>
    <IsExpanded>true</IsExpanded>
  </DisplayItem>
```

### 3.9 Valutazione di testo, colore, dimensioni

**Lettura del sensore** (`Models/SensorReader.cs`): HWiNFO dalla chiave `(remoteIndex, id, instance, entryId)` → min, max, media, attuale, unità (13-21); Libre dalla stringa id → min, max, **media sempre 0**, attuale, con `null` → 0 (27-34); plugin → sensore numerico, testo (`ValueText`) o tabella (`ValueTable`, `ValueTableFormat`, `ValueText`) (36-53). Struttura: `Models/SensorReading.cs:43-50`.

**`SensorDisplayItem.EvaluateText`** (`Models/SensorDisplayItem.cs:396-538`):

1. sensore assente → `-`.
2. unità = `Unit` se `OverrideUnit`, altrimenti quella del sensore.
3. se il sensore ha testo non vuoto, il valore è quel testo (salta i calcoli).
4. altrimenti: sceglie MIN/MAX/AVERAGE/NOW; `DivisionToggle` ? (`MultiplicationModifier≠0` ? v/m+a : v+a) : v*m+a; `AbsoluteAddition` → valore assoluto del risultato.
5. `AutoScale` → riscala valore e unità (sotto).
6. decimali: con `OverridePrecision` 1/2/3 → `0.0`/`0.00`/`0.000`, altro → **`Math.Floor`** e `0`; senza, se riscalato: |v|<10 → 2 decimali, <100 → 1, altrimenti 0; senza riscalatura in base all'unità **originale del sensore** in minuscolo: `gb` → 1; `kb/s`, `mb/s`, `mbar/min`, `mbar` → 2; `v` → 3; altro → 0.
7. `ShowThousandsSeparator`: se il testo si legge come numero (cultura invariante) → formato `N` con gli stessi decimali.
8. `ShowUnit` → aggiunge l'unità, con spazio se `SeparateUnitWithSpace` (lo spazio si aggiunge anche se l'unità è vuota).
9. `ShowName` → antepone `Name` e uno spazio.

Casi particolari: un sensore di testo con testo **vuoto** cade nel ramo numerico con valore 0 e, con le opzioni predefinite, mostra `0` (413, 510); i passi 7-9 valgono anche per i sensori di testo; con `OverrideUnit` l'autoscala lavora sull'unità scritta dall'utente (411, 462).

**Autoscala** (540-650): prefissi `m, "", K, M, G, T, P`; unità base in quest'ordine `B/s, Hz, Pa, B, W, V, A`. Prima si confronta l'unità intera senza guardare maiuscole (così `Pa` è pascal), poi prefisso (sensibile alle maiuscole, tranne `k`=`K`) + unità base. Valore zero/NaN/infinito → niente. Fattore 1000 per volta, mai sotto l'unità per i byte (`minIndex = 1` se l'unità base inizia con `B`), massimo `P`. Il prefisso chilo si scrive sempre `K` maiuscolo (`kB/s` → `KB/s`). Trappola: `mb/s` minuscolo è letto come **milli**-byte, perché solo `k` è tollerato minuscolo (628-630).

**`EvaluateColor`** (343-394): soglie attive solo se `Threshold1 > 0` o `Threshold2 > 0`; stesso calcolo del punto 4; prima `Threshold2`, poi `Threshold1`, con `>=`; altrimenti `Color`. Il confronto usa il valore **prima** dell'autoscala. Per un sensore di testo il valore è 0.

**Orologio/calendario**: `DateTime.Now`/`DateTime.Today` formattati con la stringa .NET e la cultura corrente; maiuscolo se `Uppercase` (`Models/TextDisplayItem.cs:236-283`). Formati proposti dall'interfaccia: `h:mm tt`, `h:mm:ss tt`, `HH:mm`, `HH:mm:ss`, `h tt`, `M/d/yy`, `MMM d, yyyy`, `MMMM d, yyyy`, `dddd, MMMM d, yyyy`, `yyyy-MM-dd`, `dd/MM/yyyy`, più uno libero (`Views/Components/Text/DateTimeProperties.xaml.cs:93-108`).

**Rettangoli** (`EvaluateBounds`):

| Tipo | Regola | Rif. |
|---|---|---|
| Testo | dimensione misurata con `Profile.FontScale`; se `Width==0` e `RightAlign` il rettangolo finisce in X; allargato di `GlowRadius` se c'è alone | `Models/TextDisplayItem.cs:184-202` |
| Tabella | altezza riga (misura di «A») × (`MaxRows` + 1 se intestazione); larghezza = somma di (larghezza colonna + 10) per le colonne esistenti; senza tabella, misura del testo fisso «Invalid sensor» (`EvaluateText`, 89-92) e `RightAlign` torna a contare (103) | `Models/TableSensorDisplayItem.cs:55-106` |
| Grafici, forme | X, Y, Width, Height | `Models/ChartDisplayItem.cs:391-399`, `Models/ShapeDisplayItem.cs:126-139` |
| Immagine | Width/Height, 0 → dimensione naturale; tutto × `Scale/100` | `Models/ImageDisplayItem.cs:253-291` |
| Gauge | Width×Height se entrambi ≠ 0, altrimenti l'immagine corrente | `Models/GaugeDisplayItem.cs:353-374` |
| Guida | **centrata** su X,Y; lunga `Length`, alta 10 | `Models/GuideDisplayItem.cs:9,32-35` |
| Gruppo | vuoto (0,0,0,0) | `Models/GroupDisplayItem.cs:59-62` |

**`ContainsPoint`**: ruota il punto di `-Rotation` attorno al centro del rettangolo e controlla i bordi, inclusi (`Models/DisplayItem.cs:175-197`).

**`SensorImageDisplayItem.ShouldShow`**: visibile se `Threshold1 <= valore <= Threshold2`; sensore assente → no (`Models/SensorImageDisplayItem.cs:153-183`).

**`GaugeDisplayItem.EvaluateImageFrame`** (`Models/GaugeDisplayItem.cs:264-335`): 0 immagini → niente; 1 immagine o sensore assente → la prima; altrimenti `passo = 100/(n-1)`, `indice = round(((v-min)/(max-min)*100)/passo)` limitato a 0…n-1; con `AnimationSpeed > 0` l'indice corrente si avvicina di `velocità × secondi trascorsi` (prima volta 1/60 s) e restituisce due immagini più la quota di fusione; con velocità 0, o se tra due chiamate non è passato tempo, salta subito (306-319). Usa sempre `ValueNow`, non `ValueType`. Lo stato è nell'oggetto e avanza a ogni chiamata, quindi più finestre o anteprime dello stesso profilo lo fanno avanzare insieme. Con `MaxValue = MinValue` la divisione dà infinito o NaN: vedi §6, Trappole.

**`ShapeDisplayItem.GetGradientAnimationOffset`** (92-117): velocità 0 → `GradientAngle`; altrimenti `(int)(secondi × velocità) % 360`, invertito se `GradientAngle < 0`, riportato in 0…359. L'angolo base **non** viene sommato, nonostante il commento.

### 3.10 Gruppi, selezione, blocco, visibilità

**Visibilità**: un elemento `Hidden` non si disegna; un gruppo `Hidden` nasconde i figli (`Drawing/PanelDraw.cs:45,207-215`). Nella lista l'interruttore mostra il contrario di `Hidden` (`Views/Components/DisplayItems.xaml:104`, `DisplayItemView.xaml:141`).

**Selezione**

- `SelectedItems` = primo livello + figli diretti dei gruppi con `Selected` (`Models/SharedModel.cs:471-487`); `SelectedVisibleItems` esclude i nascosti (guarda solo l'elemento, non il gruppo che lo contiene) (489-490); `SelectedItem` = il primo; assegnarlo deseleziona gli altri (446-460).
- Selezionare un gruppo nella lista mette `Selected = true` a tutti i figli (`Views/Components/DisplayItems.xaml.cs:509-518`). Per le operazioni in blocco il gruppo selezionato conta come un'unità sola (`GetSelectedRootItems`, `Models/SharedModel.cs:497-523`).
- Sulla tela: **clic centrale** seleziona l'elemento più in alto sotto il puntatore (ordine inverso, dentro i gruppi, saltando i nascosti); con Ctrl o Shift **sinistro** aggiunge; sul vuoto deseleziona tutto; funziona solo nella finestra del profilo selezionato (`Views/DisplayWindow.xaml.cs:955-1032`). **Clic sinistro** dentro la selezione trascina; fuori deseleziona (richiesta accodata al thread dell'interfaccia, 890-899). La finestra si sposta solo se in quel momento non risulta nessun elemento visibile selezionato e `Profile.Drag` è vero (902-940), quindi dopo una deselezione può servire un secondo clic; al rilascio aggiorna `TargetWindow`, `WindowX`, `WindowY` (930-932).
- Rettangolo di selezione: visibile 600 ms ogni 1000 ms, solo sul profilo selezionato, mai per i gruppi (`Drawing/PanelDraw.cs:74-95, 669-672`).

**Blocco (`IsLocked`)**

- Elemento bloccato: non si trascina col mouse (`Views/DisplayWindow.xaml.cs:1080`) e non entra nei gruppi per trascinamento (725). Le **frecce della tastiera lo spostano comunque** (680-699), di `MoveValue` pixel, al **rilascio** del tasto: tenerlo premuto non ripete.
- Gruppo bloccato: nulla entra o esce, si può solo riordinare all'interno (`Views/Components/DisplayItems.xaml.cs:768-790, 875-896`); un nuovo elemento finisce al primo livello (`Models/SharedModel.cs:554-572`); portare in cima/in fondo resta dentro il gruppo (918-926, 947-955). Il blocco del gruppo **non** impedisce di trascinare i figli né di cancellarli.

**Trascinamento sulla tela** (`Views/DisplayWindow.xaml.cs:1036-1101`): posizione − scarto iniziale, troncata a intero, poi arrotondata al multiplo di `MoveValue` (predefinito 5, `Models/SharedModel.cs:525-526`; ciclo 1→5→10→20→1, `Views/Components/CommonProperties.xaml.cs:85-105`), poi aggancio alle guide. Shift blocca un asse dopo 4 px (`:54,1051-1072`). Aggancio: per ogni guida visibile di **primo livello** (quelle dentro un gruppo non agganciano, 405), distanza perpendicolare ≤ 5 px → correzione; le correzioni si sommano (`:63, 401-428`).

**Trascinare in un gruppo**: durante il trascinamento il gruppo bersaglio è l'**ultimo** gruppo di primo livello, visibile e non bloccato, il cui rettangolo (unione dei figli visibili, esclusi quelli trascinati) interseca quello trascinato (739-774; `GetGroupBounds`, `Models/SharedModel.cs:671-683`). Al rilascio: entra nel bersaglio; oppure esce dal proprio gruppo se non ne tocca più il rettangolo (781-824). Il rettangolo esclude gli elementi trascinati, quindi l'**unico figlio** visibile di un gruppo esce sempre; e siccome il controllo scatta al rilascio anche senza movimento (703-708), basta un clic su un elemento selezionato che non tocca i suoi fratelli per farlo uscire dal gruppo. Sembra un difetto: nel Rust agire solo se c'è stato un trascinamento. Evidenza arancione `#FFFFA500` (`Drawing/PanelDraw.cs:103-115`). Un gruppo vuoto non ha rettangolo: lì si entra solo dalla lista.

**Gruppi annidati**: vietati dal trascinamento (`Views/Components/DisplayItems.xaml.cs:792-811`) e da `AddDisplayItem` (`Models/SharedModel.cs:554`); `FindParentCollection` cerca un solo livello (650-664). Il disegno e `SetProfile` sono invece ricorsivi.

**Operazioni sull'elenco** (`Models/SharedModel.cs`), tutte precedute da un'istantanea per annullare:

| Operazione | Regola | Righe |
|---|---|---|
| Aggiungi | nel gruppo selezionato (o nel gruppo dell'elemento selezionato) se non bloccato, altrimenti in fondo al primo livello; poi lo seleziona | 547-576 |
| Rimuovi uno | seleziona il vicino allo stesso indice; gruppo svuotato → seleziona il gruppo | 578-609 |
| Rimuovi selezionati | per unità; poi nessuna selezione | 617-636 |
| Sposta selezionati ±1 | ognuno nella propria collezione; si ferma ai bordi e contro un altro selezionato | 726-774 |
| Sposta uno ±n | ai bordi di un gruppo non bloccato esce prima/dopo il gruppo; al primo livello, se il vicino è un gruppo non bloccato entra (in testa scendendo, in coda salendo) e lo espande | 776-832 |
| Duplica | copia subito dopo l'originale, +10,+10, selezionate solo le copie | 839-883 |
| Sposta dopo un altro | solo nella stessa collezione, a `indiceBersaglio+1`; usata soltanto alla creazione di un gruppo (`Views/Components/Sensors/CommonActions.xaml.cs:80-95`), che sta in fondo. Con `Move` (toglie e reinserisce) un elemento che sta **prima** del bersaglio finirebbe un posto troppo in là, e oltre la fine se il bersaglio è l'ultimo **[.NET]** | 885-901 |
| In cima / in fondo | da un gruppo non bloccato esce al primo livello | 903-959 |

**Copia (`Clone`)**: copia superficiale + nuovo `Guid`. Per il **gruppo** copia solo nome e figli: perde posizione, `Hidden`, `IsLocked`, `IsExpanded`, `Rotation` e `Profile` (`Models/GroupDisplayItem.cs:44-57`). «Duplica» assegna poi al gruppo copiato X e Y dell'originale +10 (865-866), che per un gruppo non contano. I figli di un gruppo duplicato non vengono spostati di +10, quindi stanno esattamente sopra gli originali.

**Creazione dall'interfaccia**: testo/orologio/calendario/sensore prendono font, dimensione e colore dal profilo (`Views/Components/Sensors/SensorActions.xaml.cs:49-97`, `CommonActions.xaml.cs:17-69`); orologio e calendario nascono con **`Uppercase = true`** (49, 65). I metodi omonimi in `Views/Components/DisplayItems.xaml.cs:431-484`, senza `Uppercase`, non sono collegati a nessun pulsante (i `Click` stanno in `CommonActions.xaml:16-37`). «Gruppo» crea un gruppo vuoto «New Group» subito dopo l'elemento selezionato, senza metterlo dentro (80-95); guida al centro, lunga il lato minore (`CommonActions.xaml.cs:97-109`); immagini di sensore e web 100×100 (`SensorActions.xaml.cs:464-496`, `PluginSensors.xaml.cs:144-157`); tabella col formato suggerito dal plugin (159-169); gauge fino a 101 immagini copiate negli asset (`Views/Components/Custom/CustomProperties.xaml.cs:78-107`; oltre 101 rifiuta tutta la scelta).

### 3.11 Stato vivo, thread, tempi

- Collezione viva modificata solo dal thread dell'interfaccia (`AccessDisplayItems`, `Models/SharedModel.cs:264-275`); copia immutabile per chi disegna, aggiornata **100 ms** dopo l'ultima modifica del primo livello (129-135, ritardo predefinito `Utils/Debouncer.cs:26`). La copia dei figli di un gruppo è immediata (`Models/GroupDisplayItem.cs:38-42`).
- Il salvataggio usa la copia (`:1016`), quindi un salvataggio entro 100 ms da un'aggiunta può scrivere l'elenco vecchio.
- **Caricamento pigro**: il primo accesso a un profilo restituisce subito una collezione **vuota** e avvia la lettura in sottofondo (124-149); la copia vuota viene memorizzata (968-978). Salvare un profilo prima che la lettura sia finita (`Views/Pages/ProfilesPage.xaml.cs:90-98`) può scrivere un elenco vuoto. Nel Rust distinguere «non caricato» da «vuoto» e non salvare mai il primo.
- Il pulsante **Save** dell'editor scrive `profiles.xml` e gli elementi del **solo profilo selezionato** (`Views/Components/DisplayItems.xaml.cs:423-429`).
- Modifica di proprietà → **400 ms** di quiete → serializza tutto; se diverso dall'ultimo stato, mette lo stato precedente nella pila di annullamento e segna «modificato» (193-225). `Selected` non cambia l'XML, quindi non genera passi; `IsExpanded` sì.
- Annulla/ripeti: pile per profilo, XML senza dichiarazione né BOM (`Services/UndoManager.cs:227-231`). La pila si accorcia a 50 **prima** di aggiungere, quindi arriva a 51 (19, 112-121). Elenco vuoto → nessuna istantanea (220-221): l'aggiunta del primo elemento a un profilo vuoto non si annulla. Per lo stesso motivo la cancellazione dell'ultimo elemento si annulla ma non si ripete (310-311, `Services/UndoManager.cs:156`), e una copia di sicurezza senza elementi non è ripristinabile (`Models/ConfigModel.cs:203-204`). La pila di ripetizione non ha limite (163). La selezione si ripristina per indice (421-444).
- Ricaricare da disco azzera la cronologia (277-298).
- Autosalvataggio: dopo `AutosaveIdleSeconds` (limitato 1…60) di inattività scrive la copia (`Models/ConfigModel.cs:1103-1125`); salvataggio dell'utente o «Discard» la cancellano (136-144, 218-244). Il ripristino carica gli elementi e segna «modificato» (198-212).
- Selezione iniziale: primo profilo `Active`, altrimenti il primo (994).
- Vecchia migrazione dalla versione 114: copia negli asset le immagini con percorso assoluto e le rende relative (1030-1082), usando solo 8 tipi di elemento; non è protetta, quindi un file illeggibile fa fallire la costruzione di `ConfigModel`. Segue, per ogni versione sotto 131, una seconda migrazione che corregge solo i nomi di modello dei pannelli Turing in `settings.xml` (260-265, 1015-1029) e non tocca i profili.

### 3.12 Archivio `.infopanel`

Zip con `Profile.xml`, `DisplayItems.xml`, `assets/*`.

- **Esporta** (`Models/SharedModel.cs:1231-1284`): nome file = nome profilo con caratteri vietati → `_`, spazi → `_`, `-` + secondi Unix + `.infopanel`. `Profile.xml` (radice `Profile`) contiene solo nome, dimensioni, `ShowFps`, `BackgroundColor`, `Font`, `FontSize`, `Color`, `OpenGL`, `FontScale`; il resto ai predefiniti con un `Guid` nuovo. `DisplayItems.xml` è il **file su disco**: le modifiche non salvate non entrano. Le voci degli asset hanno `\` su Windows (`Path.Combine`, 1272). Se il profilo non è mai stato salvato, `DisplayItems.xml` manca (1263) e l'archivio non si può reimportare (1105-1109).
- **Importa** (1085-1225): nomi confrontati senza maiuscole, `assets/` o `assets\`; nuovo `Guid`, nome con prefisso `[Import] `; estrae gli asset per nome semplice. Per i sensori HWiNFO non trovati cerca lo stesso `SensorName` nella stessa sorgente e corregge `Id/Instance/EntryId` — solo al primo livello, non dentro i gruppi (1131-1203). Il profilo importato resta `Active` (predefinito) e la finestra si apre subito. Se `DisplayItems.xml` è illeggibile il profilo viene importato **vuoto** e il file estratto sovrascritto (1130, 1205). Una voce di sola cartella `assets/` ha nome semplice vuoto e fa fallire l'estrazione (1212-1213): saltarla, come fa il port Linux (`LNX:src/InfoPanel.Core/Persistence/ProfileTransfer.cs:122`). Gli errori vengono rilanciati (1220-1224) e il file di elementi già estratto resta orfano fino al prossimo `SaveProfiles`. La scelta del formato guarda l'estensione in **minuscolo** (`Views/Pages/ProfilesPage.xaml.cs:77-82`): `.INFOPANEL` non fa nulla.

### 3.13 Importazione AIDA64 (`.sensorpanel`, `.rslcd`)

Rif. `Models/SharedModel.SensorPanelImport.cs`.

**Lettura** (22-74): testo ISO-8859-1, una voce per riga, meno di 2 righe → rifiutato. `<LCDPAGEn>` imposta il numero di pagina; `</LCDPAGEn>` chiude la pagina e crea il profilo `[Import] nome - Page n`. Ogni altra riga: si proteggono `<` e `>` dentro `<LBL>…</LBL>` (420-429, **non** `&`), si avvolge in `<Root>`, si legge come XML e diventa una mappa etichetta→valore; riga non valida → saltata con avviso. Una riga **vuota** è valida e aggiunge una voce vuota (60-64), che conta nella numerazione; se un'etichetta si ripete vince l'ultima (63). Un BOM in testa al file prevale su ISO-8859-1 **[.NET]**. A fine file, se restano più di 2 voci → profilo `[Import] nome`.

**Profilo** (76-88): servono più di 2 voci. La voce 0 è ignorata, la 1 dà `SPWIDTH` (1024), `SPHEIGHT` (600), `SPBGCOLOR` (se manca `LCDBGCOLOR`, poi 0).

**Numeri**: `double.TryParse` con la cultura del PC, poi `Math.Round` (metà al pari) (`Extensions/DictionaryExtensions.cs:16-20`). **Colori**: decimale BGR → `#RRGGBB`; negativo → `#000000` (431-439).

**ID della voce** (98-124): `-` iniziale → nascosta; poi prefissi `[SIMPLE]`, `[GAUGE]`, `[GRAPH]`.

Campi comuni e predefiniti (126-141): `ITMX` 0, `ITMY` 0, `LBL` = ID, `TXTBIR` "", `FNTNAM` Arial, `WID` 0, `HEI` 0, `TYP` "", `MINVAL` 0, `MAXVAL` 100, `UNT` "", `SHWUNT` 1, `TXTSIZ` 12, `LBLCOL` 0, `TXTCOL` = LBLCOL, `VALCOL` = TXTCOL. Allineamento a destra se non «simple» e ID ≠ `LBL`; se «simple» con `TXTBIR` di 3 cifre: grassetto, corsivo, destra (143-151). `[GRAPH]` con `WID` o `HEI` a 0 non viene saltato: prosegue nei casi seguenti come una voce qualunque (153, 194-251). Se manca `VALBIS` (meno di 3 caratteri), il valore eredita grassetto e corsivo dell'etichetta (143-144, 309-310, 330-334). L'etichetta non prende mai l'allineamento a destra (312-323).

| Caso | Risultato | Righe |
|---|---|---|
| `[GRAPH]` con `WID`,`HEI` ≠ 0 | `GraphDisplayItem`: `TYP` `AG`/`LG` → LINE, `HG` → HISTOGRAM, altro saltato. `AUTSCL`, `GPHSTP` (1), `GPHTCK` (1), `GPHBFG` cifra 1 sfondo, cifra 2 cornice; `Fill` = non `LG`; colore di riempimento con alfa `7F` per `AG`; `GPHCOL`, `BGCOL`, `FRMCOL` | 153-193 |
| `[GAUGE]` con `TYP=Custom` e `STAFLS` | `GaugeDisplayItem`; immagini = nomi separati da `\|`, percorso relativo; dimensioni `RESIZW`,`RESIZH` | 194-217 |
| ID vuoto | salva `GAUSTADAT` (esadecimale) come file `GAUSTAFNM` negli asset | 218-227 |
| `IMG` | salva `IMGDAT` come `IMGFIL` e crea `ImageDisplayItem`; `BGIMG=1` → grande come il pannello | 228-250 |
| `PROPERTIES` | ignorata | 255 |
| `LBL` | `TextDisplayItem` (grassetto e corsivo **non** applicati) | 257-269 |
| `SDATE` | `CalendarDisplayItem`, formato predefinito | 270-284 |
| `STIME` / `STIMENS` | `ClockDisplayItem` con `H:mm:ss` / `H:mm` | 285-301 |
| altro | fino a tre elementi: etichetta se `SHWLBL=1` (stile `LBLBIS`); valore se «simple» o `SHWVAL=1` (stile `VALBIS`, unità `UNT`, `ShowUnit`=`OverrideUnit`=`SHWUNT=1`); barra se `SHWBAR=1` | 302-395 |

Barra: `BARWID` 400, `BARHEI` 50, `BARMIN` 0, `BARMAX` 100, `BARFRMCOL`, `BARLIM3FGC` (colore), `BARLIM3BGC` (sfondo e sfumatura), `BARFS` cifra 1 cornice, 3 sfumatura, 4 specchiata; se `BARPLC=SEP` (predefinito) e `SHWVAL=1`, spostata in giù dell'altezza misurata di «HELLO WORLD» con quel font (353-394).

**Sensori** (`Utils/SensorMapping.cs`): sempre `SensorType = Libre`; se non trovato l'id è la stringa `unknown`. Tabella di 20 chiavi (13-32): `FCPU` ventola/scheda madre; `TCPU`, `TCPUDIO` temperatura/CPU; `TGPU1GPU2`, `TGPU1` temperatura/GPU; `PCPUPKG` potenza/CPU; `VCPU` tensione/CPU; `SCPUCLK` clock/CPU; `FGPU1` ventola/GPU; `SGPU1CLK` clock/GPU; `SCPUUTI` carico/CPU; `SGPU1UTI`, `SVMEMUSAGE` carico/GPU; `SGPU1USEDDEMEM` `SmallData`/GPU; `PGPU1` potenza/GPU; `SMEMUTI` carico/memoria; `SUSEDMEM`, `SFREEMEM` `Data`/memoria; `TVRM` temperatura/scheda madre; `TDIMMTS2` temperatura/memoria. Altrimenti si indovina (50-113): prima lettera T/F/P/V/S → temperatura/ventola/potenza/tensione/carico; finale `CLK`, `UTI`, `SPEED`, `MUL`, `RATE` → `Clock`, `Load`, `Frequency`, `Factor`, `Throughput`; dalla seconda lettera `CPU`, `MOBO`, `GPU`, `MEM`/`DIMM`, `HDD`, `NIC` → hardware. Vince il primo sensore dell'elenco LHM ordinato per tipo di hardware e poi per indice (`Monitors/LibreMonitor.cs:126-130`) con quel tipo (GPU: Nvidia o AMD, non Intel), esclusi i nomi `Bus Speed`, `Core Max`, `CPU Core Max` (115-134).

---

## 4. Inventario delle funzioni

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| 01-01 | Proprietà comuni, nome e tipo mostrato (`Kind`) | sì | `Models/DisplayItem.cs:22-142` | no |
| 01-02 | Blocca/sblocca elemento | sì | `Models/DisplayItem.cs:25-29` | no |
| 01-03 | Mostra/nascondi elemento o gruppo | sì | `Models/DisplayItem.cs:98-109`, `Drawing/PanelDraw.cs:45,211` | no |
| 01-04 | Test «punto dentro» con rotazione | no | `Models/DisplayItem.cs:175-197` | solo il tipo `System.Windows.Point` |
| 01-05 | `Flatten` (gruppi e immagini del gauge) | no | `Models/DisplayItem.cs:159-171` | no |
| 01-06 | Elemento testo (stile, a capo, scorrimento, alone) | sì | `Models/TextDisplayItem.cs:10-209` | elenco font di sistema |
| 01-07 | Orologio con formato | sì | `Models/TextDisplayItem.cs:212-251` | cultura .NET |
| 01-08 | Calendario con formato | sì | `Models/TextDisplayItem.cs:254-289` | cultura .NET |
| 01-09 | Valore di sensore: calcolo, decimali, migliaia, unità, nome | sì | `Models/SensorDisplayItem.cs:396-538` | cultura .NET |
| 01-10 | Autoscala dell'unità | sì | `Models/SensorDisplayItem.cs:540-650` | no |
| 01-11 | Colore per soglie (testo) | sì | `Models/SensorDisplayItem.cs:343-394` | no |
| 01-12 | Tabella da plugin (formato colonne, dimensione) | sì | `Models/TableSensorDisplayItem.cs:55-106` | `DataTable` .NET |
| 01-13 | Grafico: modello e predefiniti | sì | `Models/ChartDisplayItem.cs:402-509` | no |
| 01-14 | Barra: modello e predefiniti | sì | `Models/ChartDisplayItem.cs:511-573` | no |
| 01-15 | Ciambella: raggio, arco | sì | `Models/ChartDisplayItem.cs:575-652` | no |
| 01-16 | Gauge a immagini con animazione | sì | `Models/GaugeDisplayItem.cs:264-335` | no |
| 01-17 | Immagine da file, http, rtsp; percorso calcolato | sì | `Models/ImageDisplayItem.cs:16-137` | cartella `LocalApplicationData` |
| 01-18 | Immagine visibile per intervallo di valore | sì | `Models/SensorImageDisplayItem.cs:153-183` | no |
| 01-19 | Immagine da indirizzo fornito dal sensore | sì | `Models/HttpImageDisplayItem.cs:102-200` | no |
| 01-20 | Forma con sfumatura animata | sì | `Models/ShapeDisplayItem.cs:35-117` | no |
| 01-21 | Guida | sì | `Models/GuideDisplayItem.cs:6-57` | no |
| 01-22 | Aggancio alle guide | sì | `Views/DisplayWindow.xaml.cs:401-428` | input WPF |
| 01-23 | Gruppo: figli, conteggio, espansione, copia immutabile | sì | `Models/GroupDisplayItem.cs:11-93` | no |
| 01-24 | Lettura unificata del sensore | no | `Models/SensorReader.cs:11-54` | HWiNFO, LibreHardwareMonitor, plugin .NET |
| 01-25 | Copia di un elemento | no | `Clone()` di ogni tipo | no |
| 01-26 | Profilo: modello e predefiniti | sì | `Models/Profile.cs:39-275` | `System.Windows.Media.Fonts` |
| 01-27 | Monitor di destinazione (dati) | sì | `Models/Profile.cs:10-37` | nome dispositivo Windows |
| 01-28 | Scrittura `profiles.xml` + pulizia orfani | no | `Models/ConfigModel.cs:905-965` | `XmlSerializer` |
| 01-29 | Lettura `profiles.xml` e scelta iniziale | no | `Models/ConfigModel.cs:983-1013` | `XmlSerializer` |
| 01-30 | Ricarica un profilo da disco | sì | `Models/ConfigModel.cs:967-981` | AutoMapper |
| 01-31 | Scrittura atomica elementi | no | `Models/SharedModel.cs:991-1010` | `XmlSerializer`, `File.Replace` |
| 01-32 | Lettura elementi | no | `Models/SharedModel.cs:1040-1079` | `XmlSerializer` |
| 01-33 | Profilo iniziale al primo avvio | sì | `App.xaml.cs:349-375` | no |
| 01-34 | Autosalvataggio e indicatore | sì | `Models/ConfigModel.cs:884-903, 1084-1133` | `DispatcherTimer` |
| 01-35 | Ripristina/scarta copia di sicurezza | sì | `Models/ConfigModel.cs:172-244` | no |
| 01-36 | Migrazione file dalla 1.1.4 | no | `Models/ConfigModel.cs:1030-1082` | no |
| 01-37 | Pulizia immagini non usate alla chiusura | no | `Utils/FileUtil.cs:88-176` | no |
| 01-38 | Esporta `.infopanel` | sì | `Models/SharedModel.cs:1231-1284` | separatore `\` |
| 01-39 | Importa `.infopanel` | sì | `Models/SharedModel.cs:1085-1225` | no |
| 01-40 | Riaggancio sensori HWiNFO per nome all'importazione | sì | `Models/SharedModel.cs:1131-1203` | HWiNFO |
| 01-41 | Importa `.sensorpanel` / `.rslcd` | sì | `Models/SharedModel.SensorPanelImport.cs:22-408` | misura del testo |
| 01-42 | Traduzione chiavi AIDA64 → sensori LHM | no | `Utils/SensorMapping.cs:9-136` | LibreHardwareMonitor |
| 01-43 | Selezione singola e multipla | sì | `Models/SharedModel.cs:446-523` | input WPF |
| 01-44 | Clic centrale per selezionare sulla tela | sì | `Views/DisplayWindow.xaml.cs:955-1032` | input WPF |
| 01-45 | Trascinamento con griglia e blocco asse | sì | `Views/DisplayWindow.xaml.cs:1036-1101` | input WPF |
| 01-46 | Spostamento con le frecce, Canc | sì | `Views/DisplayWindow.xaml.cs:665-701` | input WPF |
| 01-47 | Trascina dentro/fuori da un gruppo sulla tela | sì | `Views/DisplayWindow.xaml.cs:720-824` | input WPF |
| 01-48 | Trascina nella lista con regole di blocco | sì | `Views/Components/DisplayItems.xaml.cs:742-944` | GongSolutions DragDrop |
| 01-49 | Aggiungi elemento (scelta del gruppo) | sì | `Models/SharedModel.cs:547-576` | no |
| 01-50 | Rimuovi uno / selezionati | sì | `Models/SharedModel.cs:578-636` | no |
| 01-51 | Riordina su/giù, in cima, in fondo, dopo | sì | `Models/SharedModel.cs:726-832, 885-959` | no |
| 01-52 | Duplica | sì | `Models/SharedModel.cs:839-883` | no |
| 01-53 | Sposta in gruppo / rettangolo del gruppo | sì | `Models/SharedModel.cs:671-718` | no |
| 01-54 | Annulla/ripeti per istantanee | sì | `Services/UndoManager.cs`, `Models/SharedModel.cs:193-378` | no |
| 01-55 | Stato «modificato» per profilo | sì | `Models/SharedModel.cs:42-67` | no |
| 01-56 | Copia immutabile per chi disegna | no | `Models/SharedModel.cs:111-150, 961-979` | `Dispatcher` |
| 01-57 | Ricerca nella lista: tutte le parole nel nome, oppure tutte nel tipo; un gruppo compare anche se corrisponde un figlio, e viene espanso (quindi `IsExpanded` cambia) | sì | `Views/Components/DisplayItems.xaml.cs:164-227` | `CollectionView` WPF |

Totale: **57**.

---

## 5. Cosa cambia nel port Linux

- **`SensorType`** guadagna `Hwmon = 3` (`LNX:src/InfoPanel.Core/Enums/SensorType.cs:9-14`) ed è il nuovo predefinito dei sensori. L'enum Windows non lo ha (`Enums/SensorType.cs:3-8`): un file con `Hwmon` su Windows non si carica. Il README Linux dichiara compatibilità nei due versi (`LNX:README.md:417-426`): per i sensori `Hwmon` dal codice Windows non risulta vero.
- **`HardwareSensorIdentity`** (figli `ChipName`, `ChannelLabel`, `OriginalId`, assenti se nulli) subito dopo `EntryId`, prima di `LibreSensorId` (`LNX:…/Models/SensorDisplayItem.cs:69-76`, `HardwareSensorIdentity.cs:6-15`). Il file Windows lo ignora.
- **`RefreshInterval` si chiama `RefreshIntervalSeconds`** (`LNX:…/Models/ImageDisplayItem.cs:158-167`): stesso significato, nome diverso, quindi il valore si perde passando da un programma all'altro. Il README Linux lo presenta come aggiunta del solo Linux (`LNX:README.md:420-422`), quindi il nome Windows sembra venuto dopo. Il Rust accetti entrambi in lettura e su Windows scriva `RefreshInterval`.
- Mancano su Linux: `HwInfoRemoteIndex`, `AutoScale`, `SeparateUnitWithSpace`, le quattro proprietà soglia dei grafici, `Kind` per la guida (differenze `diff` sui modelli). Un salvataggio Linux le cancella dal file. Per queste parti fa fede Windows: il port non le ha ancora.
- **`LibreSensorId` su Linux** contiene id del kernel: forma vecchia `hwmon4/curr5`, forma stabile `hwmon/v1/{chip}/{posizione}/{canale}` (`LNX:tests/InfoPanel.Core.Tests/TestCollections.cs:13`). `SensorBindingMigration` riscrive la prima nella seconda in memoria, anche nei gruppi, conservando l'originale in `OriginalId`, e non salva da sola (`LNX:src/InfoPanel.Core/Persistence/SensorBindingMigration.cs:31-87`).
- **Dimensione di `HttpImageDisplayItem`**: Linux misura solo indirizzi http(s) (`LNX:src/InfoPanel.Core/Models/HttpImageDisplayItem.cs:157-183`); Windows passa dalla cache, che gestisce anche `plugin-image://` (`Models/HttpImageDisplayItem.cs:168-200`, `Utils/Cache.cs:43-75`). Più completa quella Windows.
- **`SensorDemand`** (`LNX:src/InfoPanel.Core/Models/SensorDemand.cs:22-201`): legge solo i sensori usati dai profili visibili. Su Windows non c'è; utile per il Rust, non serve alla compatibilità.
- **Font predefinito** del profilo: `Inter` fisso (`LNX:…/Models/Profile.cs:154`).
- **Dipendenze staccate**: misura del testo in `TextMeasure`, immagini tramite `ImageCacheHook` (`ImageCacheHook.cs:11-18`), sensori tramite funzioni registrate all'avvio (`SensorReader.cs:42-50`), punto = `SKPoint`.
- **Persistenza** in `ConfigPersistence` senza interfaccia: cartella `INFOPANEL_DATA_DIR`, altrimenti `XDG_DATA_HOME`/`~/.local/share` + `InfoPanel` (`LNX:src/Shared/DataDirectory.cs:17-68`). Il salvataggio degli elementi lì **non** è atomico (`ConfigPersistence.cs:219-230`).
- **Autosalvataggio** diverso: scrive il file vero 2 s dopo l'ultima modifica e tiene in `autosave/profiles/` la copia di inizio sessione (`DisplayItemStore.cs:149-154, 207-235`).
- **Esporta/importa**: esporta gli elementi passati dal chiamante (stato in memoria) o, se mancano, quelli su disco; nel nome del file ogni carattere diverso da lettere, cifre, `-`, `_` diventa `_` (26-27); nomi delle voci con maiuscole esatte (114-122); voci zip con `/`, accetta entrambi i separatori, importato con `Active=false` (`ProfileTransfer.cs:23-25, 70, 113, 149`).
- **Copia/incolla di elementi in XML** negli appunti (`LNX:src/InfoPanel.App/Designer/DesignerSession.cs:300-347`): su Windows non c'è.
- **Importazione AIDA64 assente**: `SensorMapping` restituisce sempre `null` (`LNX:src/InfoPanel.Core/Utils/SensorMapping.cs:5-10`) e nessun file la richiama.
- Gauge legato a un sensore `Hwmon` assente: non disegna nulla invece della prima immagine (`LNX:…/Models/GaugeDisplayItem.cs`, coperto da `SensorBindingTests.cs:13-34`).

---

## 6. Indicazioni per il Rust

### Moduli proposti

| Modulo | Contenuto |
|---|---|
| `model/item.rs` | `DisplayItem { guid, base: ItemBase, kind: ItemKind, extra: Vec<XmlNode> }`, `ItemBase` (nome, nascosto, x, y, bloccato, rotazione) |
| `model/kind.rs` | `enum ItemKind` con 15 varianti; composizione invece di ereditarietà: `TextStyle`, `SensorBinding`, `ChartCommon`, `ImageSource` |
| `model/profile.rs` | `Profile`, `TargetWindow` |
| `model/enums.rs` | enum con `as_xml_str`/`from_xml_str` |
| `xml/reader.rs`, `xml/writer.rs` | lettura per nome in ordine qualunque; scrittura nell'ordine esatto di §3.4 |
| `store/files.rs` | percorsi, scrittura atomica, pulizia |
| `store/session.rs` | collezione viva, istantanee, annulla/ripeti, selezione, gruppi |
| `eval/sensor_text.rs`, `eval/dotnet_format.rs` | calcolo del testo, numeri e date in formato .NET |
| `transfer/infopanel.rs`, `transfer/aida.rs` | archivi e importazione AIDA64 |

Misura del testo, dimensione delle immagini e lettura dei sensori vanno passate come trait: il modello resta senza grafica e provabile da solo.

### Crate candidati (tutti **da verificare**: licenza, stato, vulnerabilità)

`quick-xml` (lettura e scrittura a eventi, senza serde: ordine, `xsi:type`, `xsi:nil`, `_valueType` si governano meglio a mano), `uuid`, `zip`, `thiserror`, `arc-swap` o `Arc<Vec<_>>` per le istantanee, `chrono` o `jiff` per l'ora locale. ISO-8859-1 non richiede crate: ogni byte è il code point corrispondente.

### Regole per non rompere i file

1. In lettura: errore su un singolo elemento → conservarlo grezzo, avvisare, **non** svuotare l'elenco; errore sull'intero file → bloccare salvataggi, pulizia di `assets/` e di `profiles/`, e tenere una copia del file.
2. In scrittura: solo i nomi di enum di §3.4; su Windows mai `Hwmon`; mai decimali nei campi `int`; mai un `Calendar.Format` che .NET rifiuta; togliere i caratteri vietati in XML 1.0.
3. Scrivere sia `_valueType` sia `ValueType`; `DisplayItemsCount` vero; `ReadOnly`; `IsSelected`.
4. Conservare gli elementi sconosciuti e riscriverli in coda all'elemento: il C# li ignora, il port Linux non perde i suoi (`HardwareSensorIdentity`, `RefreshIntervalSeconds`).
5. `profiles.xml` va scritto in modo atomico (nel C# non lo è).
6. BOM in testa e `\r\n` su Windows per restare identici; il C# legge anche senza.

### Trappole di traduzione

- **Arrotondamento**: `Math.Round` di .NET arrotonda le metà al pari; i formati `0.0` riducono prima il numero a 15 cifre significative e poi arrotondano le metà lontano da zero (0,25 → `0.3`; 0,35 → `0.4`) **[.NET, da verificare]**; `format!("{:.1}")` di Rust lavora sul valore binario esatto. Serve una funzione propria con casi di prova.
- **Conversione a intero di infinito e NaN**: in .NET 8 su x64 `(int)` di +∞ dà il minimo intero, quindi l'indice del gauge diventa 0; in Rust `as i32` satura al massimo e darebbe l'ultima immagine **[.NET, da verificare]**. Tocca `Models/GaugeDisplayItem.cs:288-290` quando `MaxValue = MinValue`: trattare il caso in modo esplicito.
- **Immagine passata da file a indirizzo**: `CalculatedPath` segue `Type` (`Models/ImageDisplayItem.cs:107-137`), quindi il file citato in `FilePath` non risulta più usato e viene cancellato alla chiusura (`Utils/FileUtil.cs:159-165`). Nel Rust considerare usato anche `FilePath`.
- **Zero negativo**: `{0:0}` di un valore come -0,4 può dare `-0` **[.NET]**.
- **Lingua del PC**: `string.Format` senza cultura usa la virgola in italiano; il separatore delle migliaia rilegge poi con cultura invariante, dove la virgola è separatore di migliaia: `12,5` diventa `125`. È un difetto del C# (`Models/SensorDisplayItem.cs:470-523`). Anche `GetIntValue` dell'importazione usa la cultura del PC. Nel Rust leggere sempre con cultura invariante.
- **Nomi di giorni e mesi, AM/PM** dipendono dalla lingua del sistema.
- **`new` contro `override`** in `HttpImageDisplayItem` (§3.4 I): in Rust diventa una variante con regole proprie.
- **Attributi sui campi** `[ObservableProperty]`: `[XmlIgnore]` sul campo non vale per la proprietà (`IsSelected`).
- **Percorsi nei file importati**: `IMGFIL` e `GAUSTAFNM` vengono uniti alla cartella degli asset senza controlli (`Utils/FileUtil.cs:65-78`), quindi un `.sensorpanel` malevolo può scrivere altrove. Nel Rust tenere solo il nome del file e rifiutare percorsi. Lo stesso per gli zip.
- **Esadecimale dispari** in `IMGDAT` solleva un errore che interrompe tutta l'importazione (410-418): meglio saltare la voce.
- Il profilo «sporco» si azzera su quello **selezionato**, non su quello appena caricato (`Models/SharedModel.cs:277-296`): in Rust passare l'identificativo.
- `PushDisplayItemBy` e altri escono prima di aggiornare l'ultima istantanea in alcuni rami (796, 806, 820): possibile passo di annullamento doppio.

### Stima

Circa **6.200 righe** di Rust: modello 900, XML 900, file e pulizia 450, valutazione del testo 450, formati .NET 400, sessione/gruppi/selezione 700, annulla/ripeti 250, AIDA64 550, `.infopanel` 300, prove 1.300. Il trascinamento con input della finestra è contato solo come logica pura.

---

## 7. Come provarlo senza hardware

**Già presenti**: `LNX:tests/InfoPanel.Core.Tests/TestData/{displayitems,profiles,settings}.xml`; il testo XML con sensori `Libre` e `HwInfo` in `GoldenFileTests.cs:163-183`; le regole di confronto «nulla deve andare perso» (`GoldenFileTests.cs:219-260`) da riscrivere in Rust.

**Mancano** (nel repo non c'è nessun file scritto da Windows e nessun `.sensorpanel`, `.rslcd` o `.infopanel`): vanno chiesti all'amico, che con InfoPanel C# può creare un profilo con **un elemento di ogni tipo**, un gruppo, una soglia vuota e una piena, ed esportarlo.

Prove proposte:

1. Lettura e riscrittura dei file di prova: stesso contenuto; seconda scrittura identica byte per byte (come `GoldenFileTests.cs:107-122`).
2. Per ognuno dei 15 tipi: file minimo con solo `xsi:type` → predefiniti di §3.4; file completo → ordine esatto degli elementi.
3. Setter: Donut 101×80 → 100×100; `GlowRadius` 1 e 50; dimensioni 0; colori senza `#`; `RefreshInterval` negativo.
4. File guasti: tipo sconosciuto, enum sconosciuto, XML troncato, file vuoto, `ArrayOfProfile` senza figli → nessuna cancellazione.
5. Testo: tabella valore × unità × precisione × autoscala; `Pa`, `mW`, `kB/s`, 0, NaN, negativi, metà esatte (0,25 – 2,5).
6. Gruppi: rimozione, spostamento ai bordi, gruppo bloccato, duplicazione, gruppo annidato letto da file.
7. AIDA64: file di prova scritti a mano dalla tabella di §3.13 (una voce per caso), con `LBL` contenente `<`, `>`, `&`, e nome immagine `..\x.png`.
8. Aggiunte dalla verifica: `profiles.xml` mancante con `profiles/` pieno; salvataggio chiesto prima della fine del caricamento; gauge con `MaxValue = MinValue`; formato data di un solo carattere e vuoto; zip con voce di sola cartella; riga vuota e `[GRAPH]` con `WID=0` in un `.sensorpanel`; clic senza movimento su un figlio di un gruppo.
9. **Prova incrociata su Windows**: il file scritto dal Rust aperto dal C# originale, prima su una **copia** della cartella `InfoPanel`, per il rischio di cancellazione descritto all'inizio.

---

## 8. Dubbi e punti non chiari

1. **Valori segnati [.NET]**: `xsi:nil` per le soglie nulle, nome `<ImageDisplayItem>` dentro `Images`, `\r\n`, lettura in ordine qualunque. Conformi al comportamento noto di `XmlSerializer`, ma non osservati in un file del repo.
2. **`ReadOnly` di `HttpImageDisplayItem`**: non è chiaro se scriva `true` (derivata) o `false` (base). In lettura è indifferente, il setter base non fa nulla. Per quanto noto del codice di `XmlSerializer`, un membro ridefinito con `new` viene letto dalla classe derivata, quindi `true` **[.NET, non verificato]**: è la stessa regola da cui dipende `Type = URL`.
3. **Posizione di `GlowRadius`, `AnimationSpeed`, `HwInfoRemoteIndex`** e degli altri elementi recenti: dedotta dalla regola, non da un file.
4. **Struttura vera dei `.rslcd`**: le voci prima della prima `<LCDPAGE>` restano in coda e finiscono nella prima pagina, mentre le pagine successive partono da zero; il codice prende sempre la voce 1 come intestazione. Senza un file vero non si sa se le pagine dopo la prima abbiano le loro due voci iniziali.
5. **Nome font del profilo**: `Fonts.SystemFontFamilies` di WPF e `SKFontManager` danno ordini e forse nomi diversi; il predefinito dipende dal PC.
6. **Formati accettati da `SKColor.Parse`** (spazi, 3 e 4 cifre): da controllare nella documentazione di SkiaSharp.
7. **Elementi presenti sia in vecchi file sia rinominati** prima della 1.3: nel codice ci sono la migrazione 114→115 per le immagini e quella verso 131, che riguarda solo i modelli Turing in `settings.xml` (`Models/ConfigModel.cs:251-267`); non risultano altri nomi storici.
8. **Doppia iscrizione** agli eventi in `ReloadDisplayItems` (`Models/SharedModel.cs:289-290`, più `:138-139`): sembra innocua, non va riprodotta.

---

## 9. Verifica

Rilettura avversa del 2026-12-24, fatta solo leggendo il codice (niente compilazione, nessun programma eseguito).

**Metodo e numeri.** Il documento conteneva 429 riferimenti a righe (contati con `grep`). Per quelli ai sorgenti Windows scritti col percorso completo ho controllato con uno script che il file esista e che la riga non superi la fine del file. Poi ho letto per intero i modelli Windows, `SharedModel`, `ConfigModel`, l'importazione AIDA64, `UndoManager`, `FileUtil`, `SensorMapping`, `Debouncer`, e gli intervalli citati delle finestre, confrontando tabelle e affermazioni col testo. Lato Linux: `diff` di ogni modello, persistenza, dati di prova (anche i byte iniziali e finali). Dei cinque file di test Linux aggiunti in §1, e di `SensorBindingMigrationTests.cs`, ho letto solo i nomi dei casi.

**Esito.** Nessun errore trovato in nomi di elementi XML, ordine, tipi, valori predefiniti ed enum. Sbagliate o imprecise 9 affermazioni, tutte sul comportamento o sui riferimenti.

### Correzioni

1. Creazione di orologio e calendario (§3.10): citava metodi non collegati a nessun pulsante. Quelli veri sono in `CommonActions.xaml.cs` e impostano `Uppercase = true`.
2. Clic sinistro fuori dalla selezione (§3.10): la finestra non si sposta sempre; dipende da una deselezione accodata.
3. Copia di un gruppo (§3.10): «Duplica» riassegna X e Y dopo la copia.
4. Richiesta di ripristino (§2): compare alla selezione del profilo, una volta per sessione, non «al riavvio».
5. Ricerca nella lista (01-57): le parole devono stare tutte nel nome o tutte nel tipo, non mescolate.
6. Migrazioni (§3.11, §8.7): non ce n'è una sola; esiste anche quella verso 131, solo per `settings.xml`.
7. Esportazione Linux (§5): usa lo stato in memoria solo se il chiamante lo passa, altrimenti il disco.
8. `DesignerSession.cs`: righe 300-347 (non 300-352, oltre la fine del file); in §1 285-351.
9. `CustomProperties.xaml.cs`: righe 78-107, per comprendere il limite di 101 immagini.

### Lacune colmate

- Perdita dei dati anche con `profiles.xml` mancante; avvio interrotto con lista di profili vuota.
- Caricamento pigro: rischio di salvare un elenco vuoto; **Save** salva solo il profilo selezionato.
- `Uppercase` senza effetto su testo e sensori; formati data vuoti o di un carattere.
- `xsi:type` sconosciuto; nessun elemento omesso perché predefinito; a capo nel testo; soglie dell'esponente.
- `Enums/Rotation.cs`, che era nel perimetro ma non descritto, e differenza da `LCD_ROTATION`.
- Scelta del monitor da `TargetWindow` e `StrictWindowMatching`.
- `Scale` del gauge copiato nelle immagini; `plugin-image://`; `HttpUrl` che varia nelle istantanee.
- Casi particolari di testo dei sensori, autoscala (`K`, `mb/s`) e colore; tabella senza dati.
- Uscita involontaria dal gruppo con un clic; guide nei gruppi che non agganciano; frecce al rilascio del tasto.
- Annulla/ripeti con elenco vuoto; copia di sicurezza vuota non ripristinabile.
- `.infopanel`: archivio senza `DisplayItems.xml`, elementi illeggibili, voce di sola cartella, estensione in minuscolo.
- AIDA64: righe vuote, etichette ripetute, `[GRAPH]` con dimensione 0, stile ereditato dall'etichetta, ordine dei sensori.
- Linux: id `hwmon/v1/…` e migrazione, `SensorDemand`, misura delle immagini http.
- Trappole Rust: conversione di infinito in intero, 15 cifre nei formati, file immagine cancellato quando si passa a un indirizzo.

### Dubbi che il codice non scioglie

- Tutto ciò che è segnato **[.NET]** o **[SkiaSharp]**: serve un file scritto da Windows con un elemento di ogni tipo. In particolare `Type`, `ReadOnly` e `HttpUrl` di `HttpImageDisplayItem`, `xsi:nil`, `<ImageDisplayItem>` dentro `Images`, `\r\n`.
- Zero negativo e arrotondamento dei formati `0.0`: vanno confrontati con valori prodotti da .NET 8.
- Struttura dei `.rslcd` a più pagine (§8.4): nessun file vero nel repo.
- Nome del font predefinito, diverso su ogni PC (§8.5).
- Se il salvataggio di un elenco vuoto per caricamento pigro capiti davvero: la pagina Profili carica gli elementi per le anteprime (`Services/ProfilePreviewCoordinator.cs:107-117`), quindi la finestra di rischio è breve.
