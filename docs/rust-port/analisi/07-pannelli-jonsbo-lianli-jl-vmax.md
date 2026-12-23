# 07 — Pannelli USB: Jonsbo (MS9132), Lian Li, Jungle Leopard / Hongtai, VMAX

Convenzioni sui riferimenti:

- Percorsi Windows relativi a `/home/step325/Projects/infopanelrust/InfoPanel/`; con prefisso `L:` relativi a `/home/step325/Projects/infopanelrust/.reference/InfoPanel-linux/src/`; con prefisso `LR:` relativi alla radice `.reference/InfoPanel-linux/`.
- Windows: `MSD` = `JonsboPanel/JonsboMs9132Device.cs`, `JSD` = `JonsboPanel/JonsboSerialDevice.cs`, `JDB` = `JonsboPanel/JonsboPanelModelDatabase.cs`, `JH` = `JonsboPanel/JonsboPanelHelper.cs`, `JDT` = `Services/JonsboPanelDeviceTask.cs`, `LLD` = `LianLiPanel/LianLiUsbScreenDevice.cs`, `LLDT` = `Services/LianLiPanelDeviceTask.cs`, `LLDB` = `LianLiPanel/LianLiPanelModelDatabase.cs`, `JLD` = `JlPanel/JlSerialDevice.cs`, `JLDT` = `Services/JlPanelDeviceTask.cs`, `JLDB` = `JlPanel/JlPanelModelDatabase.cs`, `VD` = `VmaxPanel/VmaxUsbDevice.cs`, `VH` = `VmaxPanel/VmaxPanelHelper.cs`, `VDT` = `Services/VmaxPanelDeviceTask.cs`, `PAGE` = `Views/Pages/UsbPanelsPage.xaml.cs`.
- «LE» = byte meno significativo per primo; «BE» = più significativo per primo.
- **[calc]** = calcolato a mano in questa analisi applicando la formula letta nel codice. Non viene da un pannello vero.
- Byte in esadecimale, salvo indicazione diversa.

## 1. Perimetro

### Windows, letti per intero

| File | Righe |
|---|---|
| `JonsboPanel/JonsboMs9132Device.cs` | 453 |
| `JonsboPanel/JonsboPanelHelper.cs` | 116 |
| `JonsboPanel/JonsboPanelModel.cs` | 15 |
| `JonsboPanel/JonsboPanelModelDatabase.cs` | 64 |
| `JonsboPanel/JonsboPanelModelInfo.cs` | 26 |
| `JonsboPanel/JonsboSerialDevice.cs` | 175 |
| `LianLiPanel/LianLiPanelHelper.cs` | 59 |
| `LianLiPanel/LianLiPanelModel.cs` | 10 |
| `LianLiPanel/LianLiPanelModelDatabase.cs` | 82 |
| `LianLiPanel/LianLiPanelModelInfo.cs` | 14 |
| `LianLiPanel/LianLiUsbScreenDevice.cs` | 328 |
| `JlPanel/JlPanelHelper.cs` | 81 |
| `JlPanel/JlPanelModel.cs` | 9 |
| `JlPanel/JlPanelModelDatabase.cs` | 57 |
| `JlPanel/JlPanelModelInfo.cs` | 18 |
| `JlPanel/JlSerialDevice.cs` | 275 |
| `VmaxPanel/VmaxPanelHelper.cs` | 156 |
| `VmaxPanel/VmaxPanelModel.cs` | 8 |
| `VmaxPanel/VmaxPanelModelDatabase.cs` | 34 |
| `VmaxPanel/VmaxPanelModelInfo.cs` | 12 |
| `VmaxPanel/VmaxUsbDevice.cs` | 418 |
| `Services/JonsboPanelDeviceTask.cs` / `JonsboPanelTask.cs` | 469 / 123 |
| `Services/LianLiPanelDeviceTask.cs` / `LianLiPanelTask.cs` | 356 / 138 |
| `Services/JlPanelDeviceTask.cs` / `JlPanelTask.cs` | 294 / 123 |
| `Services/VmaxPanelDeviceTask.cs` / `VmaxPanelTask.cs` | 237 / 122 |
| `Services/BackgroundTask.cs`, `Services/PanelDrawTask.cs` | 90, 22 |
| `Models/JonsboPanelDevice.cs`, `LianLiPanelDevice.cs`, `JlPanelDevice.cs`, `VmaxPanelDevice.cs` | 133, 138, 132, 146 |
| `Extensions/SKBitmapExtensions.cs`, `Utils/FpsCounter.cs` | 194, 61 |
| `/JL-PROTOCOL.md`, `/PANELS.md` (radice del repo) | 168, 189 |

Letti solo nelle parti che riguardano queste famiglie: `UsbPanelsPage.xaml` (2506), `UsbPanelsPage.xaml.cs` (962), `Models/ConfigModel.cs` (1171), `Models/Settings.cs` (383), `App.xaml.cs` (649), `Services/GlobalHotkeyService.cs` (336), `Models/HotkeyBinding.cs` (115), `ViewModels/UsbPanelsViewModel.cs` (69), `README.md`.

### Linux

| File | Righe | Modo |
|---|---|---|
| `L:InfoPanel.Devices.JonsboPanel/JonsboMs9132Device.cs` | 251 | intero |
| `L:…JonsboPanel/JonsboPanelHelper.cs` | 201 | intero |
| `L:…JonsboPanel/JonsboPanelDeviceTask.cs` | 489 | righe 215-489, il resto per confronto con Windows |
| `L:…JonsboPanel/JonsboSerialDevice.cs`, `JonsboPanelTask.cs` | 175, 123 | confronto riga per riga |
| `L:InfoPanel.Devices.LianLiPanel/LianLiPanelDeviceTask.cs` | 406 | intero |
| `L:…LianLiPanel/LianLiUsbScreenDevice.cs`, `LianLiPanelHelper.cs`, `LianLiPanelTask.cs` | 310, 59, 122 | confronto |
| `L:InfoPanel.Devices.JlPanel/JlPanelHelper.cs` | 124 | intero |
| `L:…JlPanel/JlPanelDeviceTask.cs`, `JlPanelTask.cs`, `JlSerialDevice.cs` | 320, 123, 275 | confronto (`JlSerialDevice.cs` identico) |
| `L:InfoPanel.Devices.VmaxPanel/VmaxUsbDevice.cs`, `VmaxPanelDeviceTask.cs`, `VmaxPanelHelper.cs` | 491, 331, 143 | intero |
| `L:…VmaxPanel/ValkyrieV360Protocol.cs`, `ValkyrieUsbProtocol.cs`, `ValkyrieUsbDevice.cs`, `IValkyriePanelDevice.cs` | 125, 88, 164, 8 | intero |
| `L:…VmaxPanel/VmaxPanelTask.cs` | 122 | confronto |
| `L:InfoPanel.Devices/{LinuxHidRawFeature,Ms9132PanelProbe,UsbConfiguration,DeviceRuntime}.cs` | 90, 52, 43, 27 | intero |
| `L:InfoPanel.Core/{JonsboPanel,LianLiPanel,JlPanel,VmaxPanel}/`, `L:InfoPanel.Core/Models/*PanelDevice.cs`, `ValkyriePanelSettings.cs` | — | confronto; Vmax e Valkyrie interi |
| `L:InfoPanel.Rendering/Drawing/SharedFrameConsumer.cs`, `Imaging/JpegEncoder.cs` | 110, 280 | intero |
| `L:InfoPanel.App/Services/PanelDiscoveryReconciler.cs` | 98 | intero |
| `LR:tests/InfoPanel.App.Tests/Valkyrie{V360,Mc360,Discovery}Tests.cs` | 67, 121, 168 | intero |
| `LR:docs/VALKYRIE-V360.md`, `VALKYRIE-MC360.md`, `LR:packaging/infopanel-udev.rules` | 69, 63, — | intero |

I documenti `JONSBO-PROTOCOL.md` (`JDB:11`) e `JONSBO-AIO PROTOCOL.md` (`MSD:15`), citati nei commenti, **non sono nel repo**.

## 2. Cosa fa

### 2.1 Dal punto di vista di chi usa il programma

Quattro famiglie, ognuna con la propria sezione nella pagina dei pannelli USB:

| Famiglia | Pannelli | Come si collega |
|---|---|---|
| Jonsbo | DS916 (462×1920) e DS339 (376×960) | DS916 come porta COM; DS339 come dispositivo USB con due parti (HID e video) |
| Lian Li | Universal Screen 8.8" e 9.2", HydroShift II OLED Curve e LCD | USB diretto |
| Jungle Leopard / Hongtai | Chill Arc 360 (480×960), striscia 1920×462 | porta COM |
| VMAX | 4.6" (320×960) | USB, stesso chip del DS339 |

Per ogni famiglia l'utente:

1. accende l'interruttore generale; solo allora compare il pulsante di ricerca (`UsbPanelsPage.xaml:596-617`, `:1532-1552`, `:1825-1845`, `:2116-2135`);
2. preme la ricerca: i pannelli nuovi entrano nell'elenco con il primo profilo;
3. abilita il singolo pannello, sceglie profilo e rotazione, regola luminosità, FPS e qualità JPEG;
4. vede «Panel is running: N FPS @ N ms» oppure un messaggio di errore;
5. può rimuoverlo.

Se il pannello si scollega, il programma riprova da solo. Alla sospensione del PC parte l'arresto di tutte le famiglie, ma nessuno lo aspetta: Windows può sospendere prima che sia finito (`App.xaml.cs:426-438`). Alla ripresa riparte dopo un secondo (`App.xaml.cs:419-425`).

### 2.2 Dal punto di vista di chi scrive il programma

Quattro protocolli, che si riducono a **tre meccanismi**:

- **MS9132** (DS339 e VMAX 4.6"): comandi da 8 byte come *feature report* HID, immagini grezze su un canale bulk. Stesso chip e stesso VID:PID, due driver C# separati con sequenze quasi uguali.
- **Seriale CDC con JPEG** (DS916 e JL): il DS916 riceve JPEG nudi, il JL li vuole in una busta con lunghezza e somma.
- **Bulk con comandi DES** (Lian Li): parente stretto del Turing USB (documento 05), con le differenze elencate in §3.6.

Attorno c'è la stessa impalcatura per tutte (§3.1).

## 3. Dettaglio tecnico

### 3.1 Struttura comune a tutte le famiglie

| Pezzo C# | Ruolo |
|---|---|
| `XxxPanelModel` | enum dei modelli, salvato **per nome** nel file XML |
| `XxxPanelModelInfo` | dati fissi: nome, larghezza, altezza, VID, PID, limiti |
| `XxxPanelModelDatabase` | dizionario modello→dati e ricerca per VID/PID |
| `XxxPanelHelper` | ricerca dei dispositivi collegati |
| `XxxPanelDevice` | impostazioni salvate + stato a video |
| `XxxPanelDeviceTask` | un lavoro per pannello: apre, prepara, disegna, invia, riprova |
| `XxxPanelTask` | supervisore unico della famiglia |
| `XxxUsbDevice` / `XxxSerialDevice` | solo protocollo |

**Supervisore** (uguale nelle quattro famiglie; riferimento `Services/JonsboPanelTask.cs`):

- attesa iniziale 300 ms (`:73`); se l'interruttore generale è spento termina (`:78`);
- ogni 1000 ms (`:112`): avvia i pannelli `Enabled` non in funzione (`:99-103`), ferma quelli non più abilitati (`:105-110`);
- la chiave è `Id`, un GUID casuale nuovo a ogni caricamento e non salvato (`Models/JonsboPanelDevice.cs:51-53`);
- arresto: prima se stesso, poi tutti i pannelli in parallelo **aspettandoli** (`:23-27`, `:54-64`). Qui, a differenza di Beada, l'attesa c'è.

**BackgroundTask**: `IsRunning` = lavoro non completato e non annullato (`Services/BackgroundTask.cs:21`); `StopAsync` annulla e aspetta (`:44-77`).

**Stato a video**: `UpdateRuntimeProperties` passa subito se cambia `isRunning` o `errorMessage`, altrimenti al massimo una volta al secondo (`Models/JonsboPanelDevice.cs:80-97`). Attenzione: anche un aggiornamento di stato rinvia di un secondo il successivo aggiornamento degli FPS (`:89`).

**FPS** (`Utils/FpsCounter.cs:33-59`): FPS ricalcolati ogni ≥ 0,5 s come `clamp(int(n/s), 1, max)`; `FrameTime` = media intera degli ultimi `max` tempi. `max` è 60 per DS916, DS339, JL e Lian Li (`JDT:119`, `:377`; `JLDT:111`; `LLDT:227`), 30 per VMAX (`VDT:125`).

**Tre schemi di ciclo**:

| Schema | Chi | Come |
|---|---|---|
| A. due thread, posto unico | DS916, JL, Lian Li | il disegno sovrascrive «l'ultimo fotogramma», l'invio prende il più recente; quelli saltati si perdono |
| B. un solo ciclo | DS339 | disegna, invia, aspetta (`JDT:375-403`) |
| C. coda di 2 | VMAX | il disegno riempie la coda e si blocca (`VDT:88-111`) |

Lo schema C ha un effetto visibile: con 1 FPS (valore predefinito) restano in anticipo 2 fotogrammi in coda più 1 in attesa, quindi l'immagine a video può essere vecchia di circa 3 s, e un cambio di luminosità, rotazione o profilo arriva con lo stesso ritardo. `ScreenSwitch` invece è letto al momento dell'invio (`VDT:138`) e arriva dopo un solo fotogramma.

**Adattamento dell'immagine** (`Extensions/SKBitmapExtensions.cs:9-85`): lati scambiati a 90° e 270°; se nessuna rotazione e misura giusta restituisce l'originale; altrimenti `scale = min(tw/ew, th/eh)` in f32, dimensioni troncate, centrate con divisione intera, filtro lineare senza mipmap, sfondo trasparente (nero su bitmap opache).

**Rotazione**: `RotateNone`, `Rotate90FlipNone`, `Rotate180FlipNone`, `Rotate270FlipNone` = 0…3 (`ViewModels/UsbPanelsViewModel.cs:15-25`). È sempre applicata in software: **nessuna** famiglia manda un comando di rotazione.

### 3.2 Tabella dei modelli

| Famiglia | Modello (nome nell'XML) | Nome a video | L×A nativi | VID:PID | Trasporto | FPS alla ricerca | Altro | Riferimento |
|---|---|---|---|---|---|---|---|---|
| Jonsbo | `DS916` | Jonsbo DS916 | 462×1920 | 33C3:F101 | CDC | 25 | JPEG max 262.144 | `JDB:16-17`, `:30-41` |
| Jonsbo | `DS339` | Jonsbo DS339 | 376×960 | 345F:9132 | HID + bulk | 15 | VIC 171 | `JDB:19-20`, `:45-56` |
| Lian Li | `UniversalScreen88Inch` | Lian Li Universal Screen 8.8" | 480×1920 | 1CBE:A088 | bulk | 30 (modello) | | `LLDB:9`, `:13-21` |
| Lian Li | `UniversalScreen92Inch` | Lian Li Universal Screen 9.2" | 464×1920 | 1CBE:A092 | bulk | 30 | | `LLDB:22-30` |
| Lian Li | `HydroShiftIIOledCurve` | Lian Li HydroShift II OLED Curve | 2288×1080 | 1CBE:A068 | bulk | 30 | | `LLDB:31-39` |
| Lian Li | `HydroShiftIILcd` | Lian Li HydroShift II LCD | 480×480 | 1CBE:A034 | bulk | 30 | | `LLDB:40-48` |
| JL | `ChillArc360` | JL Chill Arc 360 | 480×960 | 33C3:7788 | CDC | 30 | JPEG max 81.920 | `JLDB:14-15`, `:28-38` |
| JL | `StripDisplay` | JL Strip Display | 1920×462 | 33C3:7788 | CDC | 60 | JPEG max 81.920 | `JLDB:39-49` |
| VMAX | `Vmax46Inch` | VMAX 4.6" LCD | 320×960 | 345F:9132 | HID + bulk | 1 (modello) | | `VmaxPanel/VmaxPanelModelDatabase.cs:8-9`, `:18-26` |

Gli enum Jonsbo, JL e VMAX hanno anche `Unknown` come primo valore; quello Lian Li no.

Conseguenze da conoscere:

- **`StripDisplay` non viene mai scelto dalla ricerca**: ha lo stesso VID:PID di `ChillArc360` e `GetModelByVidPid` restituisce il primo (`JLDB:46`, `:52-55`). La striscia funziona solo perché le misure vere arrivano dal pannello (§3.5).
- **I PID OEM 7791…7810 non sono riconosciuti**: `JLDB:17-24` li cita ma l'elenco contiene solo 7788. `PANELS.md:106` promette di più di quanto il codice faccia.
- `SupportedDevices` di Jonsbo e JL non è usato dalla ricerca, che passa da `GetModelByVidPid`.
- `RequiresPortraitRotationOffset` (Lian Li) non è impostato da nessun modello: la rotazione aggiuntiva in `LLDT:70-85` è codice morto.

### 3.3 MS9132: chip comune a DS339 e VMAX

#### Interfacce

- **Controllo**: interfaccia HID, driver standard del sistema (`MSD:139-142`).
- **Immagini**: interfaccia **3** («msusb video»), bulk OUT **0x04** (`MSD:21-22`, `:195`, `:198`; `VD:88`, `:164-192`). Serve un driver WinUSB o libusb: il messaggio d'errore parla del driver «MSUSBDisplay» Jonsbo (`MSD:187`).
- Con libusb «dispositivo intero» il DS339 fa `SetConfiguration(1)` e `ClaimInterface(3)` (`MSD:192-196`); il VMAX solo `ClaimInterface(3)`, e ne registra l'esito senza controllarlo (`VD:128-136`).
- Il VMAX cerca l'endpoint: prende `0x04` se c'è, altrimenti l'**ultimo** OUT trovato, altrimenti `0x04` (`VD:164-192`).

#### Il rapporto HID

Scambio = `SetFeature` seguito **sempre** da `GetFeature`, anche quando la risposta non serve (`MSD:17-20`, `:268-287`; `VD:258-270`).

Buffer di **9 byte** in entrambe le direzioni: `[0]` = 0 (numero di rapporto), `[1..9]` = 8 byte utili. Risposta: `[1]` codice, `[2..4]` indirizzo, `[4..9]` cinque byte di dati (`MSD:276-286`). Timeout HID 1000 ms (`MSD:160-161`; `VD:214-215`).

| Codice | Forma | Significato |
|---|---|---|
| `A6` | `A6 op …` | comando |
| `B5` | `B5 ah al` | legge un registro |
| `B6` | `B6 ah al val` | scrive un registro |
| `C5` / `C6` | indirizzo / valore | scrittura xdata a coppie |
| `F5` | `F5 …` | legge la flash |

(`MSD:17-20`)

Comandi `A6`:

| Byte (gli altri a 0) | Significato | Riferimento |
|---|---|---|
| `A6 07 01 02` | accende | `MSD:61` |
| `A6 07 00 00` | spegne | `MSD:363` |
| `A6 05 00` / `A6 05 01` | uscita video spenta / accesa | `MSD:63`, `:84` |
| `A6 03 03` | non documentato | `MSD:333` |
| `A6 01 wH wL hH hL 11 00` | formato in ingresso: misure BE, `11` = RGB888 | `MSD:335` |
| `A6 02 vic 00 wH wL hH hL` | formato in uscita: VIC e misure BE | `MSD:337` |
| `A6 04 01` | accetta fotogrammi | `MSD:339` |

#### Attese dopo ogni rapporto

| Rapporto | DS339 (`MSD:290-303`) | VMAX, solo avvio e interruttore schermo (`VD:272-293`) |
|---|---|---|
| `A6 07 …` | 105 ms | 105 ms (solo `A6 07 01`) |
| `A6 05 …` | 15 | 15 (solo `A6 05 00`; `A6 05 01` = 1) |
| `A6 03`, `A6 01` | 15 | 1 |
| `A6 02` | 25 | 1 |
| `B5 00 32` | 108 | 108 |
| altri | 3 | 1 |

#### Sequenza di avvio DS339

Tre fasi, con le attese della tabella.

**Fase 1 — accensione, registri, EDID** (56 rapporti: 24 + 32, `MSD:50-77`):

```
 1 B5 FF 00      2 B5 F0 00      3 B5 00 31      4 B5 00 30      5 B5 F4 39
 6 F5 00 1F E0   7 F5 00 1F E8   8 F5 00 1F F0   9 F5 00 1F F8
10 A6 07 01 02  11 B5 C4 54     12 A6 05 00     13 B5 C5 55
14 B5 F0 05     15 B6 F0 05 20
16 C5 B0 00     17 C6 B0 DF     18 C5 A0 00     19 C6 A0 E4     20 C5 A0 00     21 C6 A0 F0
22 B5 F0 16     23 B6 F0 16 00  24 B5 00 32
25…56 B5 C0 oo, con oo = 00, 04, 08, … 7C
```

Ogni riga è completata con zeri fino a 8 byte. Le sole attese valgono circa 390 ms **[calc]**.

**Fase 2 — `SetMode(l, a, vic)`** (`MSD:326-344`):

```
B5 00 32
B5 F4 39
A6 03 03
B5 C5 58
A6 01 01 78 03 C0 11 00      376×960, RGB888
B5 C5 56
A6 02 AB 00 01 78 03 C0      VIC 171
B5 C5 57
A6 04 01
attesa 400 ms                (MSD:47, :340)
```

I byte sopra sono per il DS339 **[calc]** dalla formula di `:328-337`.

**Fase 3 — `EnableVideo`**, una sola volta, **dopo il secondo fotogramma** (`MSD:80-86`, `:350-359`; `JDT:394`):

```
B5 F0 05
B6 F0 05 30
A6 05 01
B5 C5 55
```

#### Il timeout di avvio del DS339

È la correzione citata in `README.md:38`. Se l'uscita video si accende **prima** che il chip abbia ricevuto dati, il canale bulk non si svuota e la scrittura scade: `USB bulk write failed: IoTimedOut (0/65536)`, segnalazione #166 (`MSD:28-34`). Tre regole da conservare:

1. `A6 05 01` solo dopo due fotogrammi interi;
2. 400 ms tra `A6 04 01` e il primo fotogramma;
3. dopo un errore di scrittura: reset dell'endpoint (`MSD:410-413`), riapertura completa e **niente spegnimento** in chiusura, altrimenti il pannello lampeggia a ogni tentativo (`MSD:128-132`; `JDT:359-361`).

Timeout di ogni scrittura: 5000 ms (`MSD:44`).

La regola 3 vale solo per gli errori **dopo** un'apertura riuscita. Se `Open` fallisce dopo la fase 1, per esempio perché manca il driver sull'interfaccia 3, `Dispose` manda `A6 07 00` (`MSD:183-190`, `:424-428`). Ogni tentativo quindi accende e spegne il pannello: è lo stesso lampeggio, non corretto. In Rust conviene aprire **prima** il canale bulk e solo dopo mandare la fase 1.

#### EDID

Nella fase 1, `B5 C0 oo` restituisce **4 byte** a partire dall'offset `oo` (dati `[0..4]` della risposta): 32 letture = 128 byte (`MSD:220-225`).

- Validità: `edid[1]=FF, [2]=FF, [6]=FF, [7]=00` (`MSD:234`). I byte 0, 3, 4 e 5 non sono controllati, e nemmeno la somma di controllo. Linux controlla i byte 0, 1 e 7, scarta un descrittore con frequenza zero e misure oltre 4096, e legge **un byte per richiesta** (`L:InfoPanel.Devices/Ms9132PanelProbe.cs:20-43`): il primo dato della risposta è lo stesso nei due casi.
- Larghezza o altezza a zero: `EdidResolution` resta vuoto, ma il nome viene letto lo stesso (`MSD:246-258`).
- Larghezza = `((e[0x3A] & 0xF0) << 4) | e[0x38]` (`MSD:244`).
- Altezza = `((e[0x3D] & 0x30) << 4) | e[0x3B]` (`MSD:245`).
- Frequenza dei pixel, solo per il registro: `((e[0x37] << 8) | e[0x36]) / 100` MHz (`MSD:261`).
- Nome: descrittori a `0x48`, `0x5A`, `0x6C`; byte 0 e 1 a zero e byte 3 = `FC`; 13 caratteri ASCII da +5, fino al primo `\n`, senza spazi ai bordi (`MSD:250-258`).

> **Difetto nel C# Windows.** La maschera dell'altezza è `0x30`, ma i bit alti occupano tutto il nibble. Un'altezza di 1600 (`0x640`) viene letta 576 **[calc]**, quindi il pannello 600×1600, presente nella tabella VIC, non può mai essere riconosciuto. Il port Linux usa `0xF0` (`L:InfoPanel.Devices/Ms9132PanelProbe.cs:39`). In Rust usare `0xF0`; per 960 (`0x3C0`) i due risultati coincidono.

#### Scelta della risoluzione

Tabella VIC (`MSD:95-106`):

| Misura | VIC | | Misura | VIC |
|---|---|---|---|---|
| 480×480 | 143 | | 360×960 | 160 |
| 240×320 | 147 | | 376×960 | 171 |
| 320×240 | 148 | | 600×1600 | 177 |
| 240×240 | 156 | | 320×960 | 178 |
| 480×272 | 159 | | | |

Regola (`JDT:320-343`): se l'EDID dà una misura **presente in tabella**, si usano quella misura e il suo VIC, qualunque modello sia salvato; se la misura non è in tabella o l'EDID non è valido, restano 376×960 e VIC 171. Il nome a video diventa `Jonsbo DS339 <nome EDID> (LxA)` (`JDT:347-348`). `DisplayWidth/Height` della pagina restano quelli del database (`Models/JonsboPanelDevice.cs:67-68`).

`IsPanelConnected` (registro `00 32`, primo byte dati = 1) produce solo un avviso, non ferma (`JDT:314-318`). È comunque uno scambio vero, mandato **tra la fase 1 e la fase 2**: sul filo i due `B5 00 32` (questo e il primo di `SetMode`) sono consecutivi, ognuno con 108 ms di attesa. Prima del primo fotogramma i rapporti sono quindi 56 + 1 + 9 = **66**.

Ordine completo dopo l'avvio: fotogramma 1, `B5 00 32`, fotogramma 2, `B5 00 32`, i 4 rapporti della fase 3, fotogramma 3, … (`JDT:386-394`).

#### Sequenza di avvio VMAX

`VD:20-86`, poi `:219-240`. 64 rapporti di tabella + 42 + 2 = 108. Differenze dal DS339:

| Punto | DS339 | VMAX |
|---|---|---|
| dopo `B5 00 30` | — | `B5 F2 42` in più (`VD:26`) |
| `B6 F0 05` | `20` | `00` (`VD:37`) |
| EDID | letto e usato | letto e **ignorato** (`VD:47-78`) |
| prima di `B5 F4 39` | `B5 00 32` | — |
| formato in ingresso | dipende dall'EDID | fisso `A6 01 01 40 03 C0 11 00` (`VD:82`) |
| formato in uscita | idem | fisso `A6 02 B2 00 01 40 03 C0`, VIC 178 (`VD:84`) |
| prima di `A6 04 01` | `B5 C5 57` una volta | `B5 C5 57` una volta, poi altre **42** volte, 2 ms tra l'una e l'altra (`VD:226-230`) |
| dopo `A6 04 01` | 400 ms | 25 ms, `B5 00 32`, 25 ms (`VD:232-240`) |
| accensione video | dopo 2 fotogrammi, `B6 F0 05 30` | dopo il primo, `B6 F0 05 10` (`VD:341-373`) |
| spegnimento in chiusura | `A6 07 00` | nessuno (`VD:397-416`) |

Se nessuna interfaccia HID accetta la sequenza, `Open` solleva un'eccezione (`VD:255`) **senza chiudere** il dispositivo USB già aperto: difetto corretto su Linux (`L:…VmaxPanel/VmaxUsbDevice.cs:167-171`).

**Interruttore schermo** (`ScreenSwitch`, solo VMAX): inviato quando cambia, e comunque non prima del primo fotogramma (`VD:343`):

```
acceso:  B5 F0 05 | B6 F0 05 10 | A6 05 01 | B5 C5 55
spento:  B5 F0 05 | B6 F0 05 00 | A6 05 00 | B5 C5 55
```

Un errore qui non interrompe l'invio (`VD:361-364`); lo stato memorizzato non cambia, quindi i 4 rapporti vengono riprovati dopo **ogni** fotogramma (`VD:343`, `:355`).

Le sole attese dell'avvio VMAX valgono circa 423 ms: 289 per i 64 rapporti, 84 per i 42 ripetuti, 50 finali **[calc]**.

#### Fotogramma

```
intestazione 8 byte | pixel | coda FF C0 00 00 00 00 00 00
```

| Offset | Campo |
|---|---|
| 0-1 | `FF 00` |
| 2 | x/16 = 0 |
| 3-4 | y BE = 0 |
| 5 | larghezza/16, arrotondata per difetto |
| 6-7 | altezza BE; **DS339: con il bit `0x8000`; VMAX: senza** |

| | DS339 376×960 | VMAX 320×960 |
|---|---|---|
| Intestazione | `FF 00 00 00 00 17 83 C0` **[calc]** da `MSD:384-392` | `FF 00 00 00 00 14 03 C0` (`VD:15`) |
| Pixel | 1.082.880 byte | 921.600 byte |
| Totale | 1.082.896 (`MSD:26`) | 921.616 **[calc]** |
| Blocchi da 65.536 | 17, ultimo 34.320 | 15, ultimo 4.112 **[calc]** |
| Timeout per blocco | 5000 ms | 1000 ms (`VD:89`) |

La larghezza/16 di 376 è 23 (cioè 368), ma i dati portano tutte le 376 colonne (`MSD:24-26`). Le scritture sono sequenziali e ogni blocco deve essere scritto per intero.

Su errore a metà fotogramma il DS339 fa il reset dell'endpoint prima di chiudere (`MSD:412`); il **VMAX no**, solleva solo l'eccezione e il lavoro riapre il dispositivo (`VD:329-332`). In Rust il reset va bene per entrambi.

#### Formato dei pixel: Windows e Linux si contraddicono

| | Windows | Linux |
|---|---|---|
| Byte 6 di `A6 01` | `11` | `22` |
| Formato | BGR888, 3 byte | UYVY 4:2:2, 2 byte |
| Prova dichiarata | cattura USB dell'app originale: 17 URB, 1.082.896 byte (`MSD:23-26`; `JDB:42-44`) | «RGB produce solo immondizia lampeggiante sul DS339 vero» (`L:…JonsboMs9132Device.cs:168-173`) |

Le due prove non sono dello stesso tipo:

- **Windows**: la prova è la cattura dell'app originale, non una prova dichiarata di InfoPanel. Che con quel driver un'immagine compaia lo suggerisce solo il commento sulla segnalazione #166 («sheared, washed-out image» con misura sbagliata, `JDT:320-323`).
- **Linux**: il driver stesso è stato provato su un DS339 vero, con UYVY (`L:…JonsboMs9132Device.cs:134-138`, `:168-173`; segno ✓ in `LR:README.md:358`, spiegato a `:237-238`).
- Anche il commento del port Linux ammette però che l'app originale manda `A6 01 … 11 00`, cioè RGB888 (`L:…JonsboMs9132Device.cs:18-25`). Sul formato usato dall'app originale i due repo **concordano**.

Le due versioni differiscono anche nella sequenza di avvio: Linux salta la fase 1 e accende il video **prima** dei fotogrammi (`L:…JonsboMs9132Device.cs:139-160`). È quindi possibile, ma non dimostrato, che il guasto visto su Linux con RGB dipendesse dalla sequenza. La versione Windows è la più completa (ripete tutta la sequenza originale e contiene la correzione #166, assente su Linux): per Windows si parte da BGR888; UYVY va scritto lo stesso come alternativa selezionabile.

**Anche il VMAX 4.6" su Linux usa UYVY**: `A6 01 01 40 03 C0 22 00` (`L:…VmaxPanel/VmaxUsbDevice.cs:82`), stessa intestazione. Qui però la scelta è dedotta dal DS339, non provata su un VMAX (`L:…VmaxPanelDeviceTask.cs:263-267`; nessun ✓ in `LR:README.md:337`). L'interruttore BGR888/UYVY serve quindi per entrambi i modelli.

| UYVY **[calc]** | DS339 | VMAX 4.6" |
|---|---|---|
| Pixel | 721.920 byte | 614.400 byte |
| Totale | 721.936 | 614.416 |
| Blocchi da 65.536 | 12, ultimo 1.040 | 10, ultimo 24.592 |

Conversioni:

- **BGR888, DS339** (`JDT:430-458`): righe dall'alto, `B, G, R`; `scale = clamp(lum, 0, 100) / 100f`; se < 1, `(byte)(c * scale)` in f32 troncato.
- **BGR888, VMAX** (`VDT:197-222`): `c * clamp(lum, 0, 99) / 100` **intero**, applicato sempre. Con il massimo (99) il bianco diventa 252: il VMAX non arriva mai a 255.
- **UYVY, Linux** (`L:…JonsboPanelDeviceTask.cs:450-487`; identica per il VMAX, `L:…VmaxPanelDeviceTask.cs:268-306`): per coppia di pixel, ordine `U Y1 V Y2`:

```
s  = clamp(lum,0,100) * 256 / 100 ; se s < 256: c = c * s >> 8
y  = ((16<<16) + 16763 r + 32904 g + 6391 b) >> 16
u  = (((128<<17) -  9676 (r1+r2) - 18996 (g1+g2) + 28672 (b1+b2)) >> 1) >> 16
v  = (((128<<17) + 28672 (r1+r2) - 24009 (g1+g2) -  4663 (b1+b2)) >> 1) >> 16
```

Vettori UYVY **[calc]**: nero `80 10 80 10`; bianco `80 EA 80 EA`; rosso pieno `5A 51 EF 51`. Un buffer a zero sarebbe verde, non nero (`L:…VmaxPanelDeviceTask.cs:315`).

#### Ritmo

- **DS339**: dopo ogni fotogramma legge `B5 00 32` (`JDT:393`), che comporta l'attesa di **108 ms** (`MSD:299`). Il ciclo non può quindi superare circa 9 FPS (1000/108), anche se il valore predefinito è 15 **[calc]**. Non è chiaro se sia voluto (§8). Il port Linux **non** legge lo stato durante l'invio (`L:…JonsboPanelDeviceTask.cs:382-399`) e non ha questo limite. Un errore di questa lettura è ignorato (`MSD:316-320`).
- **VMAX**: `1000 / max(1, min(fps, 30))` ms (`VDT:143`); lettura dello stato al massimo ogni 500 ms e senza attesa aggiunta (`VD:375-395`).
- Entrambi inviano anche se nulla è cambiato.

### 3.4 Jonsbo DS916 (seriale «HLVMAX»)

**Porta**: 9600 baud nominali, ignorati dal firmware; DTR e RTS accesi; nessun controllo di flusso; lettura 2000 ms, scrittura 5000 ms (`JSD:28-30`, `:53-63`). Formato 8N1 implicito (valori predefiniti di `SerialPort`).

**Presentazione** (`JSD:80-136`):

1. svuota l'ingresso, invia `F0 A5 5A 0F` (`:26`, `:84-85`);
2. aspetta il primo byte fino a 2000 ms; se non arriva → nessuna risposta;
3. raccoglie per **300 ms** o fino a 64 byte, con pause di 10 ms. Il commento dice «finché la porta tace», ma il ciclo aspetta sempre i 300 ms interi (`:97-109`);
4. toglie `\0`, `\r`, `\n` e spazi ai bordi, poi applica `^(.{7})(\d{3,4})\*(\d{3,4})(\S*)` (`:117-126`, `:172`).

Esempio reale riportato nel commento (`JSD:15-17`), 26 byte:

```
VMAXB160462*1920S261301227  →  modello "VMAXB16", 462 × 1920, serie "S261301227"
```

Se la risposta manca **o non corrisponde all'espressione** (`JSD:122-126`), attesa di 1000 ms e **un** nuovo tentativo; poi «No identity reply», 2000 ms e riapertura (`JDT:66-82`). La decodifica è ASCII (`JSD:117`): un byte oltre `7F` non è un errore, diventa un altro carattere; in Rust non usare una conversione UTF-8 che fallisce. Le misure dichiarate prevalgono sul database (`JDT:87-92`).

**Fotogramma**: i byte del JPEG e **nient'altro**: niente busta, somma, terminatore o segnale di vita (`JSD:18-20`, `:142-146`). Il JPEG deve avere le misure native verticali.

**Ripetizione**: se per 1000 ms non arriva un fotogramma nuovo, rimanda l'ultimo; altrimenti il pannello torna all'animazione di avvio (`JDT:159-191`; `JSD:156-157`).

**Chiusura**: nessun comando noto, si chiude la porta.

**Luminosità**: solo sui pixel (`JDT:231-237`), con una matrice colore Skia (`JDT:262-277`).

### 3.5 Jungle Leopard / Hongtai

**Porta**: 2.000.000 baud, DTR e RTS accesi, nessun controllo di flusso, lettura 2000 ms, scrittura 5000 ms (`JLD:35-37`, `:71-78`).

**Apertura** (`JLD:66-97`): apri → 200 ms → `FF D9 FF D9 00 00 00 00` → 200 ms → svuota l'ingresso.

**Comando** (`JLD:102-118`):

```
55 AA | lunghezza totale u16 LE | cmd | dati | somma u16 LE
```

lunghezza = dati + 7; somma = somma dei byte precedenti modulo 65536.

| Cmd | Nome | Dati | Byte attesi **[calc]** | Usato |
|---|---|---|---|---|
| `06` | getDeviceInfo | — | `55 AA 07 00 06 0C 01` | sì (`JLD:190`) |
| `11` | segnale di vita | — | `55 AA 07 00 11 17 01` | sì (`JLD:210`) |
| `03` | luminosità | 1 byte 0-100 | 100: `55 AA 08 00 03 64 6E 01`; 50: `55 AA 08 00 03 32 3C 01` | sì (`JLD:213-217`) |
| `21` | chiudi | — | `55 AA 07 00 21 27 01` | sì (`JLD:262`) |
| `01` | riavvia | — | `55 AA 07 00 01 07 01` | no |
| `20` | regione | testo UTF-8 | — | no |

> **Errore nel documento.** `JL-PROTOCOL.md:144` dà per il segnale di vita `55 AA 07 00 11 11 01` (somma `0x111`). La regola dello stesso documento (`:39`) e il codice danno `0x117`, cioè `17 01`. Vale il codice.

Altri comandi documentati ma non realizzati: `0C`, `14`, `15`, `23`, `25`, `26` (`JL-PROTOCOL.md:65-78`).

**Risposta** (`JLD:140-185`): cerca `55`, poi vuole `AA` subito dopo (altrimenti rinuncia); lunghezza ammessa 7…65536; la somma viene letta e **non** controllata; il codice comando non viene guardato.

**getDeviceInfo** (`JLD:190-207`): almeno 5 byte di dati, UTF-8 JSON senza `\0` ai bordi, nomi senza distinzione di maiuscole: `status`, `uid`, `model`, `version`, `width`, `height`, `angle`, `region`. Esempio in `JL-PROTOCOL.md:125-136`. Accettato solo con `status == 200`: se il campo manca vale 0 e il collegamento fallisce (`JLDT:65-72`). Le misure dichiarate, se > 0, prevalgono (`JLDT:78-82`). `angle` viene solo registrato.

- Un errore del pannello arriva come **un solo byte** di dati invece del JSON: `01` operazione fallita, `02` memoria esaurita, `03` memoria interna piena, `04` scheda SD piena, `05` file non trovato, `06` apertura fallita, `07` scrittura fallita (`JL-PROTOCOL.md:50-61`). Il codice non lo interpreta: meno di 5 byte = «getDeviceInfo failed» (`JLD:193`).
- `status`, `width`, `height` e `angle` sono interi (`JLD:53-59`): un valore di tipo diverso fa fallire tutta la lettura, compreso `angle` che non serve (`JLD:202-206`). In Rust leggere solo `status`, `width` e `height` come obbligatori nel tipo, il resto come facoltativo. I campi in più sono ignorati.
- Il nome a video **non** viene aggiornato con le misure vere: resta «JL Chill Arc 360 (480x960)» anche per la striscia (`JLDT:43`; il DS916 invece lo aggiorna, `JDT:94`).

**Fotogramma** (`JLD:223-250`), tre scritture:

1. segnale di vita `55 AA 07 00 11 17 01`;
2. busta: `lunghezza JPEG u32 LE | JPEG | somma u16 LE` di lunghezza e JPEG;
3. terminatore `FF D9 FF D9`.

Vettori **[calc]**:

```
JPEG finto FF D8 FF D9        → 04 00 00 00 FF D8 FF D9 B3 03
1000 byte tutti FF            → E8 03 00 00 … 03 E5      (la somma supera 65535)
```

**Segnale di vita**: il firmware lo vuole almeno ogni 1500 ms (`JLD:22`); se per 1000 ms non c'è un fotogramma ne parte uno da solo (`JLDT:162`, `:183-192`). Se questo invio fallisce il giro si chiude e si riconnette, ma **senza** messaggio d'errore a video (`JLDT:187-191`).

**Luminosità doppia**: il comando `03` va al pannello all'inizio e a ogni cambio (`JLDT:85`, `:170-175`), **e** i pixel vengono scuriti dello stesso fattore (`JLDT:231-238`). Al 50% l'effetto è circa un quarto di luce, se la retroilluminazione è lineare. È voluto secondo il commento (`:233-235`). Il comando parte solo insieme a un fotogramma; se fallisce è registrato e **non** viene ripetuto, perché il nuovo valore è già memorizzato (`JLDT:170-175`).

**Chiusura**: comando `21`, poi chiude la porta (`JLD:252-272`).

### 3.6 Lian Li

#### Trasporto

VID 1CBE; configurazione 1 e interfaccia 0 solo con «dispositivo intero» (`LLD:56-60`); bulk IN `0x81`, OUT `0x01` (`LLD:62-63`).

#### Pacchetto di comando, 512 byte

In chiaro, 500 byte azzerati a ogni comando (`LLD:205-213`):

| Offset | Lungh. | Campo |
|---|---|---|
| 0 | 1 | comando |
| 1 | 1 | 0 |
| 2 | 1 | `1A` |
| 3 | 1 | `6D` |
| 4 | 4 LE | tempo in ms |
| 8… | | argomenti |

Tempo: `(int)(UtcNow - (Today - 1 giorno)).TotalMilliseconds`, con `Today` **locale** e fissato alla prima chiamata (`LLD:27`, `:211`). È quindi un contatore che cresce, non l'ora del giorno, e contiene la differenza tra ora locale e UTC. All'avvio vale fra 24 e 48 ore, meno lo scarto da UTC: alle 15:04:05 in Italia d'inverno, 38 h 04 min 05 s = 137.045.000 (`08 24 2B 08`) **[calc]**. Nulla nel codice indica che il pannello lo controlli.

Cifratura: **DES-CBC con riempimento PKCS7**, chiave e vettore iniziale `slv3tuzx` (`73 6C 76 33 74 75 7A 78`), vettore ripristinato a ogni pacchetto (`LLD:26`, `:65-69`, `:217`). 500 byte + 4 byte `04` = 504 cifrati. Poi 504-509 zero, 510 = `A1`, 511 = `1A` (`LLD:218-222`).

**Confronto con Turing USB** (documento 05, §3.4), utile per condividere il codice:

| | Lian Li | Turing USB |
|---|---|---|
| Riempimento | PKCS7: byte 500-503 = `04` | nessuno: byte 500-503 = 0 |
| Dati immagine | **stesso trasferimento** del comando | secondo trasferimento |
| Ferma riproduzione | 123 | 111 |
| Tempo | contatore | ora del giorno, UTC (`TuringPanel/TuringDevice.cs:139-146`) |
| Nessuna risposta dopo un'immagine | successo | errore (`TuringPanel/TuringDevice.cs:408-412`) |
| Attesa della risposta a un'immagine | 200 ms | come i comandi, 2000 ms (`TuringPanel/TuringDevice.cs:374`, `:406`) |
| Svuotamento dell'ingresso | **prima** di scrivere (`LLD:249`) | **dopo** aver letto (`TuringPanel/TuringDevice.cs:344`, `:419`) |

La prima differenza tocca solo gli ultimi 8 byte cifrati (496-503): i primi 496 byte coincidono a parità di contenuto e di tempo.

#### Comandi

| Id | Nome | Argomenti | In chiaro (`tt` = tempo) | Riferimento |
|---|---|---|---|---|
| 10 | versione, usato come «Sync» | — | `0A 00 1A 6D tt tt tt tt` | `LLD:72` |
| 14 | luminosità | `[8]` = 0-100 | `0E 00 1A 6D tt… 64` | `LLD:74-79` |
| 15 | FPS del pannello | `[8]` = fps | `0F 00 1A 6D tt… 1E` | `LLD:131-136` |
| 51 | imposta orologio | `[8..10]` anno BE, mese, giorno, ora, minuto, secondo, `[15]` = 2 | 24/12/2026 15:04:05 → `33 00 1A 6D tt… 07 EA 0C 18 0F 04 05 02` **[calc]** | `LLD:83-98` |
| 52 | ferma orologio | `[8]` = 0 | `34 00 1A 6D tt… 00` | `LLD:100-105` |
| 101 | JPEG (sfondo) | `[8..12]` lunghezza BE | 123.456 byte → `65 00 1A 6D tt… 00 01 E2 40` | `LLD:114-119`, `:185-186` |
| 102 | PNG (livello sopra) | idem | `66 00 1A 6D tt… 00 01 E2 40` | `LLD:107-112` |
| 122 | livello della coda | — | `7A 00 1A 6D tt…` | `LLD:142-151` |
| 123 | ferma riproduzione | — | `7B 00 1A 6D tt…` | `LLD:81` |

**Vettori cifrati.** Con tempo fissato a 43.200.000 ms (`00 2E 93 02`) i primi 32 byte sono quelli già calcolati nel documento 05, perché il testo in chiaro coincide:

```
10 Sync              b28eb6286a778b2f9b33144cb53926137ff9dd19d4350dc7dc14fe20a2661e45
14 luminosità 100    211e9bceb33759d1d03e8baad5f0f42cccf3129e70d08397624cc695f5545f17
14 luminosità 0      211e9bceb33759d1552f016a1447944219c6673ff98cb0957131eb5a75ed4309
101 JPEG 123456      b2c00838fe641591d130522976621ada73dba92d9dbeb9bc33e413112b6adcd5
102 PNG 123456       6c49443441cd6d52bc70fc4b253c65dba8ddf5819e586f611a3a19b2c969da36
```

Gli SHA-256 del documento 05 **non** valgono qui. L'impronta dell'intero pacchetto con PKCS7 non è stata calcolata in questa analisi: va generata una volta con uno strumento indipendente e fissata nel test. Controllo di coerenza sempre possibile: decifrando, i byte 500-503 devono valere `04 04 04 04`.

#### Scambio (`LLD:230-290`)

1. svuota l'ingresso;
2. **una sola** scrittura: 512 byte, oppure 512 + immagine; timeout 2000 ms; errore se incompleta;
3. lettura di 512 byte: 2000 ms per i comandi, **200 ms** per le immagini;
4. per un'immagine, il timeout di lettura è un **successo** senza risposta; ogni altro errore, o una lunghezza diversa da 512, è un fallimento.

Mandare comando e immagine separati fa accettare qualche fotogramma e poi blocca il pannello (`LLD:18-22`).

**Limite**: immagini oltre 512.000 byte scartate; la funzione restituisce falso (`LLD:33`, `:176-183`), e per il ciclo questo equivale a «Draw failed» e fine del lavoro (`LLDT:290-295`). A differenza di JL e Jonsbo la qualità **non** viene abbassata: un profilo complesso sul 2288×1080 può entrare in un giro continuo di riavvii.

**Controllo di flusso**: se la risposta all'immagine ha `[8] > 3`, manda il comando 122 ogni 2 ms finché `risposta[8] <= 2` oppure manca la risposta; massimo 1000 giri (`LLD:158-172`, `:189-194`).

#### Sequenza di avvio (`LLDT:165-225`)

1. 300 ms; ricerca per VID, PID e `DeviceId`; «Device not found» o «Failed to open USB device» terminano;
2. `isRunning = true` prima della presentazione (`:190`);
3. Sync → 200 ms → Sync → 200 ms (un fallimento termina: «Device not ready (sync failed)»);
4. 123 → 200 ms;
5. preparazione dei livelli (`:97-132`), esiti solo registrati: 51 → 50 ms → 52 → 50 ms → PNG trasparente a misura piena → 50 ms → JPEG nero qualità 95 → 50 ms → 15 con `(byte)TargetFrameRate`;
6. 200 ms → 14 → Sync → 200 ms. Anche questo Sync, se fallisce, termina con lo stesso messaggio (`:219-224`).

Ogni uscita dopo il passo 2, comprese le Sync fallite, passa dalla sequenza di uscita qui sotto (`:324-343`): con un pannello che non risponde sono altre attese fino a 2000 ms per scrittura e per lettura.

`TargetFrameRate` e `Brightness` sono convertiti a byte **senza limiti** (`LLDT:115`, `:217`, `:274`): un 300 scritto a mano nel file diventa 44. Linux limita gli FPS a 1-60 sia nel modello sia nel comando (`L:InfoPanel.Core/Models/LianLiPanelDevice.cs:41-46`, `L:…LianLiPanelDeviceTask.cs:129`): fare lo stesso.

#### Ciclo

- Disegno: `Bgra8888` premoltiplicato, JPEG con `JpegQuality` (`:53-56`). Senza profilo **non** manda nulla (`:67`), mentre le altre famiglie mandano nero.
- Ritmo: `max(FrameTime medio, 1000 / max(1, fps))` meno il tempo già speso (`:250-258`).
- Luminosità: 14, Sync, 200 ms (`:271-282`). Solo comando, nessuna modifica dei pixel.
- L'invio aspetta al massimo 100 ms un nuovo fotogramma; se non arriva non rimanda nulla (`:284`).
- Un cambio di FPS dopo l'avvio non viene comunicato al pannello.

**Uscita** (`:324-343`; `LLD:292-326`): 123, luminosità 0, rilascio dell'interfaccia e reset USB solo con «dispositivo intero», chiusura, `UsbDevice.Exit()`.

Su Linux la chiusura rilascia l'interfaccia ma **non** fa il reset USB (`L:…LianLiPanel/LianLiUsbScreenDevice.cs:291-297`). Su Windows, se il dispositivo passa da WinUSB, configurazione, rilascio e reset non partono comunque (`L:InfoPanel.Devices/UsbConfiguration.cs:14-15`).

**Riconnessione**: nessun ciclo interno; il lavoro finisce e il supervisore lo riavvia entro 1 s (più i 300 ms iniziali), all'infinito e senza rallentare.

### 3.7 Riconnessione

| Evento | DS916 | DS339 | JL | VMAX | Lian Li |
|---|---|---|---|---|---|
| Apertura fallita | 1000 ms i primi 3, poi 5000 | uguale | uguale | 2000 | fine lavoro |
| Presentazione fallita | (1000) + 2000 | — | 2000 | eccezione | fine lavoro |
| Eccezione nel ciclo | 1000, dalla terza 5000 | uguale | uguale | uguale | fine lavoro |
| Errore di invio | 1000 | come eccezione | 1000 | come eccezione | fine lavoro |

(`JDT:49-114`, `:297-372`; `JLDT:45-106`; `VDT:44-81`)

Il contatore torna a 0 appena il ciclo di invio parte: i 5000 ms si raggiungono solo con errori ripetuti **prima** di quel punto (apertura, modo, avvio). Un errore durante l'invio porta quindi sempre a un'attesa di 1000 ms.

In DS916 e JL un errore di invio viene gestito dentro il ciclo (`JDT:193-201`, `JLDT:195-203`): il giro si chiude normalmente, il contatore resta a 0 e si riprova ogni secondo.

### 3.8 Ricerca e riconoscimento

| Famiglia | Ricerca | `DeviceId` | `DeviceLocation` | Riconoscimento |
|---|---|---|---|---|
| DS916 | WMI `SELECT * FROM Win32_SerialPort` (`JH:34`) | `PNPDeviceID` | `COMn` | stesso `DeviceId` (con maiuscole) e modello (`Models/JonsboPanelDevice.cs:70-78`) |
| DS339 | prima interfaccia HID 345F:9132, una sola (`JH:69-91`) | `USB\VID_345F&PID_9132\<serie>` | serie, o `MS9132` | uguale |
| JL | come DS916 (`JlPanel/JlPanelHelper.cs:33`) | `PNPDeviceID` | `COMn` | uguale |
| Lian Li | dispositivi libusb/WinUSB (`LianLiPanel/LianLiPanelHelper.cs:21-48`) | proprietà `DeviceID` | `LocationInformation` | `DeviceId` senza maiuscole (`Models/LianLiPanelDevice.cs:70-79`) |
| VMAX | registro `HKLM\SYSTEM\CurrentControlSet\Enum\USB\VID_345F&PID_9132`, al massimo tante voci quante le interfacce HID presenti; se nessuna, libusb (`VH:27-154`) | `USB\VID_345F&PID_9132\<istanza>` | `LocationInformation` | `DeviceId`, posizione (o vuota) e modello, senza maiuscole (`Models/VmaxPanelDevice.cs:84-89`) |

VID e PID si estraggono con `VID_([0-9A-Fa-f]{4})&PID_([0-9A-Fa-f]{4})` (`JH:113`).

Alla prima scoperta: profilo = primo dell'elenco; `TargetFrameRate` dal database per JL e Jonsbo (`PAGE:744`, `:828`), dai valori della classe per Lian Li e VMAX. Se già noto si aggiorna la posizione, e per Lian Li anche il modello (`PAGE:230-231`).

Problemi:

1. **DS339 e VMAX si confondono.** Stesso VID:PID: la ricerca Jonsbo chiama «DS339» qualunque MS9132, quella VMAX chiama «VMAX 4.6"» lo stesso apparecchio. Se l'utente abilita entrambi, due driver si contendono lo stesso pannello. Il driver Jonsbo si adatta all'EDID, quello VMAX no: su un DS339 programmerebbe 320×960.
2. All'apertura il DS339 ignora il `DeviceId`: per i comandi prova tutte le interfacce HID 345F:9132 e tiene la prima che accetta la fase 1 (`MSD:142-173`), per le immagini apre il primo dispositivo USB con quel VID:PID (`MSD:183-184`). Con due MS9132 collegati i due canali possono finire su **apparecchi diversi**; il VMAX accetta qualunque MS9132, perché il confronto riesce già con il prefisso (`VD:159-161`).
3. La ricerca VMAX nel registro può includere dispositivi non collegati (`VH:115-118`).
4. I driver seriali usano la COM salvata senza ricontrollarla: se cambia, serve una nuova ricerca.
5. Lian Li: un dispositivo senza `DeviceID` o senza `LocationInformation` viene saltato con un avviso (`LianLiPanel/LianLiPanelHelper.cs:29-37`); Linux ripiega sul percorso del dispositivo (`L:…LianLiPanel/LianLiPanelHelper.cs:28-37`).
6. Un errore di WMI non ferma la ricerca Jonsbo: la parte MS9132 gira comunque (`JH:60-67`).

### 3.9 Dati salvati in `settings.xml`

Su `Settings` (`Models/Settings.cs:77-82`, `:104-132`): elenchi `LianLiPanelDevices`, `JlPanelDevices`, `JonsboPanelDevices`, `VmaxPanelDevices`; interruttori `LianLiPanelMultiDeviceMode`, `JlPanelMultiDeviceMode`, `JonsboPanelMultiDeviceMode`, `VmaxPanelMultiDeviceMode`, tutti `false`.

| Elemento | Jonsbo | Lian Li | JL | VMAX |
|---|---|---|---|---|
| `DeviceId`, `DeviceLocation` | "" | "" | "" | "" |
| `Model` (enum) | `DS916` | `UniversalScreen88Inch` | `ChillArc360` | `Vmax46Inch` |
| `Enabled` | false | false | false | false |
| `ProfileGuid` | vuoto | vuoto | vuoto | vuoto |
| `Rotation` | **`Rotate90FlipNone`** | `RotateNone` | `RotateNone` | `RotateNone` |
| `Brightness` | 100 | 100 | 100 | **99**, limitato 0-99 |
| `ScreenSwitch` | — | — | — | true |
| `TargetFrameRate` | 15 | 30 | 15 | **1**, limitato 1-30 |
| `JpegQuality` | 80 | 90 | 80 | 85 (mai usato) |

(`Models/JonsboPanelDevice.cs:14-48`; `LianLiPanelDevice.cs:14-55`; `JlPanelDevice.cs:15-47`; `VmaxPanelDevice.cs:14-63`)

Non salvati: `Id`, `RuntimeProperties` (`XmlIgnore`) e le proprietà di sola lettura.

Qui `Model` è un **vero enum** (in Beada e Turing è testo): un nome sconosciuto fa fallire la lettura dell'intero file in C#. Peggio: in quel caso il C# carica `settings.xml.bak` e lo **copia sopra** `settings.xml` (`Models/ConfigModel.cs:662-680`), quindi si perdono tutte le modifiche fatte dal Rust, non solo quella voce. Il programma Rust non deve quindi scrivere valori che il C# Windows non conosce, compresi `ValkyrieV360` e `ValkyrieMc360` di Linux.

**Migrazione Turing → Lian Li** a ogni caricamento (`Models/ConfigModel.cs:737-770`): ogni voce Turing il cui `DeviceId` contiene VID e PID di un modello Lian Li diventa una voce Lian Li con gli stessi valori; poi si aggiungono le voci Lian Li salvate non ancora presenti. L'interruttore generale non viene modificato: chi aveva acceso solo Turing deve accendere Lian Li a mano. Nella pagina Turing quelle voci sono nascoste (`ViewModels/UsbPanelsViewModel.cs:39-43`).

- A parità di `DeviceId` vince la voce venuta da Turing, non quella Lian Li già salvata (`:764-770`).
- Le scorciatoie da tastiera **non** vengono spostate: una con `DeviceType` = `Turing` non trova più il pannello (`:817-822`; `Services/GlobalHotkeyService.cs:274-284`). Linux le converte in `LianLi`, ma migra solo le voci con modello `LIANLI_88INCH_USB` e non copia `JpegQuality` (`L:InfoPanel.App/AppHost.cs:40-71`). In Rust: regola Windows per il riconoscimento, più la conversione delle scorciatoie.

**Salvataggio**: ogni proprietà cambiata su un pannello, tranne `RuntimeProperties`, fa salvare le impostazioni (`Models/Settings.cs:248-382`; `Models/ConfigModel.cs:551`).

**Solo Linux**: `ValkyriePanelDevices` (voci di tipo `VmaxPanelDevice`) e `ValkyriePanelMultiDeviceMode`, separati dai VMAX (`L:InfoPanel.Core/Models/ValkyriePanelSettings.cs:9-28`). Un file venuto da Linux li contiene: conservarli.

### 3.10 Interfaccia

| | Lian Li | JL | Jonsbo | VMAX |
|---|---|---|---|---|
| Luminosità | 0-100 | 0-100 | 0-100 | 0-100 (poi limitata a 99) |
| FPS | 1-60 | 1-60 | 1-60 | 1-30 |
| Qualità JPEG | 50-100, passo 5 | idem | idem, anche sul DS339 dove non serve | idem, ma non serve |
| Interruttore schermo | — | — | — | sì |
| Errore mostrato | **no**, solo testo fisso | sì | sì | sì |

(`UsbPanelsPage.xaml:694-783`, `:1624-1717`, `:1917-2010`, `:2200-2285`)

Testi quando il pannello non va: JL e Jonsbo mostrano «Display is not running. Check the COM port and connection.» più l'errore, anche per il DS339 che non ha una porta COM (`:1628`, `:1921`); VMAX mostra **solo** l'errore, quindi niente se non c'è (`:2200`); Lian Li solo «Display is not running. Check your USB connection and try again.» (`:694`). La riga «Dimensions» usa sempre le misure del database, non quelle dichiarate dal pannello (`:658-661`, `:1593-1596`, `:1886-1889`, `:2170-2173`).

Scorciatoie da tastiera: il servizio gestisce `LianLi` e `Vmax` (`Services/GlobalHotkeyService.cs:286-320`), ma la casella dei dispositivi propone solo Beada, Turing, Lian Li e Thermalright (`PAGE:291-325`). JL e Jonsbo non sono gestiti. Il testo VMAX «serial LCD panels» (`UsbPanelsPage.xaml:2108`) è sbagliato: è USB.

### 3.11 Limite di dimensione del JPEG (DS916 e JL)

`JDT:239-251`, `JLDT:240-252`: al massimo 5 codifiche; si accetta se la dimensione rientra nel limite **o** se la qualità è già ≤ 30; altrimenti `qualità = max(30, qualità - 15)`; dopo 5 tentativi, codifica a 30.

Da 80: 80, 65, 50, 35, 30. Da 100: 100, 85, 70, 55, 40, poi 30 **[calc]**. Il limite è morbido: a 30 si invia comunque.

Senza profilo: JPEG nero qualità 50, tenuto in memoria (`JDT:281-291`; `JLDT:282-292`).

### 3.12 Difetti di Windows da non copiare

1. Maschera `0x30` dell'altezza EDID (§3.3).
2. **Pannello bloccato se il disegno fallisce.** In DS916 e JL l'invio controlla `token` e non `renderToken` (`JDT:168`; `JLDT:160`): se il disegno solleva un'eccezione, il DS916 rimanda per sempre l'ultima immagine e il JL solo il segnale di vita. In Lian Li il disegno non ha proprio `catch` (`LLDT:234-260`, `:269`). Correzione Linux: l'invio controlla `renderToken` in tutte e tre (`L:…LianLiPanelDeviceTask.cs:302-319`, `L:…JonsboPanelDeviceTask.cs:181-183`, `L:…JlPanelDeviceTask.cs:171-173`). DS339 e VMAX non hanno il difetto: nel primo disegno e invio sono nello stesso ciclo, nel secondo l'errore del disegno chiude la coda e arriva all'invio (`VDT:116-120`, `:130`).
3. Dispositivo USB non chiuso se fallisce l'avvio VMAX (§3.3).
4. `UsbDevice.Exit()` è globale e viene chiamato alla chiusura di un solo Lian Li (`LLD:316`); Linux lo ha tolto.
5. Alla fine della sessione Windows e alla sospensione gli arresti partono senza essere attesi, e uno dopo l'altro: Lian Li, JL, Jonsbo e VMAX vengono dopo Beada e Turing (`App.xaml.cs:400-413`, `:426-438`).
6. Lian Li oltre 512.000 byte: riavvii continui (§3.6).
7. DS339 acceso e spento a ogni tentativo se manca il driver video (§3.3).
8. Migrazione Turing → Lian Li senza le scorciatoie da tastiera (§3.9).

## 4. Inventario delle funzioni

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| 07-01 | Interruttore generale per famiglia (×4) | sì | `UsbPanelsPage.xaml:596`, `:1532`, `:1825`, `:2116`; `ConfigModel.cs:446-549` | WPF |
| 07-02 | Supervisore: avvio e arresto dei pannelli abilitati | no | `Services/JonsboPanelTask.cs:71-121` e gemelli | no |
| 07-03 | Arresto con attesa della chiusura | no | `Services/JonsboPanelTask.cs:23-64` | no |
| 07-04 | Avvio con il programma | no | `App.xaml.cs:442-482` | WPF |
| 07-05 | Sospensione e ripresa | sì | `App.xaml.cs:415-440` | `SystemEvents` |
| 07-06 | Chiusura della sessione | no | `App.xaml.cs:400-413` | WPF |
| 07-07 | Stato a video (attivo, FPS, tempo, errore) | sì | `Models/JonsboPanelDevice.cs:83-111` | Dispatcher |
| 07-08 | Contatore FPS | sì | `Utils/FpsCounter.cs:9-60` | no |
| 07-09 | Adattamento e rotazione | sì | `Extensions/SKBitmapExtensions.cs:9-85` | no (Skia) |
| 07-10 | Scelta del profilo per pannello | sì | `UsbPanelsPage.xaml:812`, `:1746`, `:2039`, `:2312` | WPF |
| 07-11 | Rimozione di un pannello | sì | `PAGE:238-257`, `:774-793`, `:858-877`, `:940-959` | WPF |
| 07-12 | Cambio di profilo da tastiera (Lian Li, VMAX) | sì | `Services/GlobalHotkeyService.cs:286-320` | tasti globali Win32 |
| 07-13 | Salvataggio delle impostazioni (4 tipi) | no | `Models/Settings.cs:77-132` | `XmlSerializer` |
| 07-14 | Migrazione Turing → Lian Li | no | `Models/ConfigModel.cs:737-770` | no |
| 07-15 | Voci Lian Li nascoste nell'elenco Turing | sì | `ViewModels/UsbPanelsViewModel.cs:38-45` | WPF |
| 07-16 | Database dei modelli (×4) | no | §3.2 | no |
| 07-17 | Ricerca DS916 | sì | `JH:32-63` | WMI |
| 07-18 | Ricerca DS339 | sì | `JH:67-97` | HidSharp |
| 07-19 | Ricerca JL | sì | `JlPanel/JlPanelHelper.cs:27-66` | WMI |
| 07-20 | Ricerca Lian Li | sì | `LianLiPanel/LianLiPanelHelper.cs:15-57` | LibUsbDotNet |
| 07-21 | Ricerca VMAX dal registro | sì | `VH:88-154` | registro, HidSharp |
| 07-22 | Ricerca VMAX via libusb | sì | `VH:54-86` | LibUsbDotNet |
| 07-23 | Riconoscimento del pannello salvato | no | `Models/*PanelDevice.cs` (`IsMatching`) | `PNPDeviceID` |
| 07-24 | MS9132: scambio di rapporti HID | no | `MSD:272-287`; `VD:258-270` | HidSharp |
| 07-25 | MS9132: attese per comando | no | `MSD:290-303`; `VD:272-301` | no |
| 07-26 | DS339: avvio e registri | no | `MSD:50-77`, `:211-229` | no |
| 07-27 | DS339: prova di più interfacce HID | no | `MSD:150-180` | HidSharp |
| 07-28 | DS339: lettura EDID e nome | sì (nome) | `MSD:231-266` | no |
| 07-29 | DS339: tabella VIC e scelta della misura | sì | `MSD:95-109`; `JDT:320-343` | no |
| 07-30 | DS339: impostazione del modo | no | `MSD:326-344` | no |
| 07-31 | DS339: accensione video dopo 2 fotogrammi | sì | `MSD:350-359`; `JDT:394` | no |
| 07-32 | DS339: invio del fotogramma | sì | `MSD:371-422` | LibUsbDotNet |
| 07-33 | DS339: conversione BGR888 e luminosità | sì | `JDT:409-467` | no |
| 07-34 | DS339: lettura dello stato a ogni fotogramma | no | `MSD:316-320`; `JDT:393` | HidSharp |
| 07-35 | DS339: spegnimento e sua sospensione nei tentativi | sì | `MSD:132`, `:361-365`; `JDT:361` | no |
| 07-36 | DS339: controllo pannello collegato | no | `MSD:306-310` | HidSharp |
| 07-37 | DS916: apertura della porta | no | `JSD:48-74` | porta COM |
| 07-38 | DS916: identità | sì (nome) | `JSD:80-136` | porta COM |
| 07-39 | DS916: invio JPEG | sì | `JSD:142-146` | porta COM |
| 07-40 | DS916: ripetizione dell'ultimo fotogramma | sì | `JDT:171-180` | no |
| 07-41 | JPEG entro il limite di dimensione (DS916, JL) | sì | `JDT:239-251`; `JLDT:240-252` | no (Skia) |
| 07-42 | Luminosità sui pixel (DS916, JL) | sì | `JDT:262-277`; `JLDT:263-278` | no (Skia) |
| 07-43 | Fotogramma nero senza profilo | sì | `JDT:281-291`; `JLDT:282-292`; `VDT:226-230` | no |
| 07-44 | JL: apertura e pulizia | no | `JLD:66-97` | porta COM |
| 07-45 | JL: costruzione dei comandi | no | `JLD:102-126` | no |
| 07-46 | JL: lettura delle risposte | no | `JLD:140-185` | porta COM |
| 07-47 | JL: informazioni sul pannello | sì (misure) | `JLD:190-207`; `JLDT:64-82` | no |
| 07-48 | JL: luminosità del pannello | sì | `JLD:213-217`; `JLDT:85`, `:170-175` | no |
| 07-49 | JL: busta del fotogramma | sì | `JLD:223-250` | no |
| 07-50 | JL: segnale di vita | no | `JLD:210`; `JLDT:183-192` | no |
| 07-51 | JL: chiusura ordinata | sì | `JLD:252-272` | no |
| 07-52 | Lian Li: pacchetto cifrato | no | `LLD:205-223` | no |
| 07-53 | Lian Li: scambio in un trasferimento solo | no | `LLD:230-290` | LibUsbDotNet |
| 07-54 | Lian Li: Sync e controllo di prontezza | sì (errore) | `LLD:72`; `LLDT:194-225` | no |
| 07-55 | Lian Li: orologio e livelli iniziali | sì | `LLDT:97-132` | no |
| 07-56 | Lian Li: luminosità | sì | `LLD:74-79`; `LLDT:271-282` | no |
| 07-57 | Lian Li: FPS del pannello | no | `LLD:131-136` | no |
| 07-58 | Lian Li: controllo di flusso | no | `LLD:142-172`, `:189-194` | no |
| 07-59 | Lian Li: ritmo adattivo | no | `LLDT:250-258` | no |
| 07-60 | Lian Li: uscita (ferma, luce 0) | sì | `LLDT:324-343`; `LLD:292-326` | LibUsbDotNet |
| 07-61 | VMAX: apertura e scelta dell'endpoint | no | `VD:105-192` | LibUsbDotNet |
| 07-62 | VMAX: sequenza di avvio | no | `VD:20-86`, `:194-256` | HidSharp |
| 07-63 | VMAX: invio del fotogramma | sì | `VD:308-339` | LibUsbDotNet |
| 07-64 | VMAX: conversione BGR888 e luminosità intera | sì | `VDT:197-222` | no |
| 07-65 | VMAX: interruttore schermo | sì | `VD:341-373` | HidSharp |
| 07-66 | VMAX: lettura dello stato ogni 500 ms | no | `VD:375-395` | HidSharp |
| 07-67 | VMAX: coda di 2 fotogrammi | no | `VDT:84-169` | no |
| 07-68 | Riconnessione con attese | sì | §3.7 | no |

**68 funzioni.** Solo su Linux, non contate: Valkyrie V360, Valkyrie MC360, distinzione dei pannelli MS9132 tramite EDID, correzione automatica delle voci salvate.

## 5. Cosa cambia nel port Linux

| Tema | Windows | Linux |
|---|---|---|
| Feature report HID | HidSharp | `ioctl` diretti su `/dev/hidrawN`, 9 byte, codici `C0094806` / `C0094807`: HidSharp usa 8 byte e il chip risponde `EOVERFLOW` (`L:InfoPanel.Devices/LinuxHidRawFeature.cs:9-33`) |
| Configurazione USB | `SetConfiguration(1)` | mai sul DS339: può bloccare il chip (`L:…JonsboMs9132Device.cs:84-95`); altrove solo se diversa (`L:InfoPanel.Devices/UsbConfiguration.cs:10-41`). Secondo quel commento su Windows, con WinUSB, il comando non parte comunque |
| Driver del kernel | — | distacco automatico, per esempio di `ms912x` |
| Porte seriali | WMI | `/sys/class/tty/ttyACM*`, risalendo fino a `idVendor` e `idProduct` (`L:…JlPanel/JlPanelHelper.cs:61-122`) |
| `DeviceId` seriale | `PNPDeviceID` | `USB\VID_…&PID_…\ttyACMn`: cambia se cambia la porta |
| DS339 | fase 1 + EDID + BGR888 | sequenza breve senza fase 1, attese 150/30/200 ms, misura fissa 376×960, **UYVY**, video acceso subito (`L:…JonsboMs9132Device.cs:139-160`) |
| DS339, risposta HID | letta dopo ogni comando | letta **solo** per `B5`: i comandi `A6` hanno la sola scrittura (`L:…JonsboMs9132Device.cs:110-124`) e il pannello vero funziona |
| DS339, attese | dalla cattura (105 ms dopo l'accensione) | 150 ms: «il chip impiega circa 100 ms e scarta in silenzio i comandi mandati mentre è occupato» (`L:…JonsboMs9132Device.cs:133-138`). Le attese **non** sono decorative |
| DS339, dopo un errore | reset dell'endpoint, nessuno spegnimento | nessun reset, spegne sempre (`L:…JonsboMs9132Device.cs:211-212`, `:222-226`): più recente Windows |
| VMAX 4.6" | BGR888, `ClaimInterface` non controllato | **UYVY** (§3.3), errore se `ClaimInterface` fallisce (`L:…VmaxUsbDevice.cs:143-145`), salta le interfacce HID con EDID di un altro pannello (`:258-266`) |
| Voci nuove alla ricerca | primo profilo dell'elenco; FPS del database per JL e Jonsbo | nessun profilo assegnato; FPS predefinito della classe, quindi 15 anche per DS916 e JL (`L:InfoPanel.App/Services/PanelDiscoveryReconciler.cs:21-24`, `L:InfoPanel.App/Views/Pages/DevicesPage.axaml.cs:1015-1020`, `:1044`). Tenere la regola Windows |
| Distinzione DS339 / VMAX | nessuna | l'EDID decide: 376×960 DS339, 320×240 V360, resto VMAX; EDID illeggibile = scartato con avviso (`L:…JonsboPanelHelper.cs:70-113`; `L:…VmaxPanelHelper.cs:54-109`) |
| Risposta HID mancante (VMAX) | errore | tollerata (`L:…VmaxUsbDevice.cs:307-323`) |
| Lian Li scollegato e ricollegato | `DeviceId` esatto | ripiego su VID/PID e nuovo `DeviceId` (`L:…LianLiPanelDeviceTask.cs:170-184`) |
| Contenuto invariato | ridisegna e ricodifica | riusa l'ultimo risultato ma continua a **inviare** al ritmo pieno; almeno una codifica al secondo (`L:…/SharedFrameConsumer.cs:26-37`). Il VMAX invece salta l'invio (`L:…VmaxPanelDeviceTask.cs:28`, `:144-149`) |
| Codifica JPEG | Skia | `libturbojpeg` 4:2:0, con ripiego su Skia (`L:…/JpegEncoder.cs:10-32`) |
| Interruttore generale | a mano | acceso alla prima scoperta (`L:InfoPanel.App/Views/Pages/DevicesPage.axaml.cs:1060-1079`) |
| Permessi | — | regole udev per 33c3, 345f:9132, 374a:a021 (`LR:packaging/infopanel-udev.rules`). Per i Lian Li c'è solo 1cbe:a088: mancano a092, a068 e a034 |

### Valkyrie V360 (solo Linux, 345F:9132, 320×240)

Provato su un pannello vero (`LR:docs/VALKYRIE-V360.md:50-56`). HID e video abbinati per numero di serie, EDID ricontrollato prima dell'avvio. UYVY, 153.616 byte: `FF 00 00 00 00 14 00 F0` + 153.600 + coda. Sequenza di 77 comandi **senza attese**; `r` = legge anche la risposta (`L:…ValkyrieV360Protocol.cs:36-115`, licenza MIT itsmylife44, da riportare se si copia):

```
A6 03 03 · B5 C5 58 r · B6 DE EE 01 · A6 07 01 02 · B5 C4 54 r · A6 05 00 · B5 C5 55 r
B5 F0 04 r · B6 F0 04 6D · F5 00 1F {E0,E8,F0,F8} r · B5 C4 24 r · B5 C6 50 r · B5 C3 0F r
B5 FF 00 r · B5 F0 00 r · B5 00 31 r · B5 00 30 r · B5 00 32 r · B5 00 32 r
B5 C0 {00,04,…,7C} r (32) · F5 00 1F {E0,E8,F0,F8} r · B5 00 32 r · A6 05 00 · B5 C5 55 r
B5 F5 07 r · B6 F5 07 02 · A6 04 00 · B5 C5 55 r · B5 00 32 r · A6 03 03 · B5 C5 58 r
A6 01 01 40 00 F0 22 00 · B5 C5 55 r · A6 02 94 00 01 40 00 F0 · B5 C5 57 r · A6 04 01 00
B5 C5 55 r · B6 F2 4E 00 · B5 00 32 r · B5 F2 42 00 r
```

Dopo il primo fotogramma: `B5 F5 07 r · B6 F5 07 00 · A6 05 01 00 · B5 C5 55 r`; poi `B5 00 32 r` ogni 30 fotogrammi. Interruttore schermo: solo `A6 05 01` / `A6 05 00` (`L:…VmaxUsbDevice.cs:389-417`).

### Valkyrie MC360 (solo Linux, 374A:A021, 640×480, mai provato)

Interfaccia 0, OUT `02`, IN `81`. Richiesta: comando u16 LE, lunghezza u32 LE, dati. Risposta: comando `| 8000`, stessa forma, stato 0 = riuscito. Apertura `1003` con `45 23 01 00`, informazioni `0001` (28 byte), luminosità `0002`, annuncio `1001` con la dimensione, pixel BGR565 LE a blocchi da 131.072 byte, ognuno seguito da un pacchetto vuoto se multiplo di 4096; segnale di vita `000F` con `78 56 34 12` (`L:…ValkyrieUsbProtocol.cs:13-87`; `L:…ValkyrieUsbDevice.cs:80-160`).

## 6. Indicazioni per il Rust

### Interfaccia unica dei pannelli

```rust
trait PanelSession {                 // un collegamento aperto e pronto
    fn geometry(&self) -> Size;      // misura vera, dopo EDID / identità / JSON
    fn display_name(&self) -> Option<String>;
    fn send(&mut self, frame: &EncodedFrame) -> Result<(), PanelError>;
    fn idle(&mut self) -> Result<(), PanelError>;            // vita o ripetizione
    fn apply(&mut self, opts: &LiveOptions) -> Result<(), PanelError>; // luce, schermo
    fn close(self: Box<Self>, reason: CloseReason);          // Ordered | TransportError
}
trait PanelFamily {
    fn open(&self, cfg: &DeviceConfig, io: &dyn Io, clock: &dyn Clock)
        -> Result<Box<dyn PanelSession>, PanelError>;
    fn policy(&self) -> Policy;      // formato, limite JPEG, luce sui pixel, ritmo, tentativi
}
```

`CloseReason` serve a non spegnere il DS339 durante i tentativi. `Policy` descrive in dati ciò che oggi è copiato quattro volte. Un solo supervisore generico per tutte le famiglie, compreso il documento 05.

### Moduli

```
panels/
  common/        dal documento 05, più jpeg_fit.rs e pixels.rs (BGR888, UYVY)
  ms9132/        report.rs  edid.rs  vic.rs  script.rs  frame.rs  session.rs
                 profili: ds339, vmax46 (poi v360)
  jonsbo_serial/ identity.rs  session.rs
  jl/            codec.rs  info.rs  session.rs
  lianli/        session.rs   (pacchetto DES condiviso con turing/usb)
```

Le sequenze MS9132 vanno scritte come **dati** (`Step { bytes: [u8; 8], delay_ms, use_reply }`): il test confronta la tabella e lo stesso motore serve DS339, VMAX e V360.

### Crate candidati

| Uso | Crate | Stato |
|---|---|---|
| Bulk | `nusb` | controllato nella documentazione: `transfer_blocking` con timeout (scadenza = `Cancelled`), `clear_halt`. **Da verificare**: interfaccia 3 con WinUSB mentre l'interfaccia 0 resta all'HID; driver installati dai produttori |
| HID | `hidapi` | la libreria C sottostante usa il buffer con il numero di rapporto in testa, `HidD_SetFeature` su Windows e `HIDIOCGFEATURE(lunghezza)` su Linux: quindi 9 byte interi, come serve all'MS9132. Interfaccia Rust **da verificare** |
| Seriale | `serialport` | da verificare 2.000.000 baud con `usbser` e il `PNPDeviceID` (vedi 05) |
| DES-CBC con PKCS7 | `des` + `cbc` | da verificare |
| JSON | `serde_json` | da verificare |
| JPEG | come deciso nel documento 03 | 4:2:0 su Linux; Windows usa i valori di Skia |

### Trappole di traduzione

1. **Leggere sempre la risposta HID**, anche se non serve: è ciò che fa l'app originale (`MSD:19-20`). Linux ne fa a meno per i comandi `A6` del DS339 (§5), quindi una lettura fallita dopo un `A6` si può tollerare.
2. DS339: bit `0x8000` nell'altezza; VMAX: no. Non unificare senza prova.
3. `(byte)(c * scale)` in f32 (DS339) e `c * s / 100` intero (VMAX) danno risultati diversi: due funzioni.
4. JL: la somma va fatta con `wrapping_add` su `u16`; in debug una somma normale va in errore.
5. JL: `serde` distingue le maiuscole, il C# no. Usare alias o abbassare i nomi. `status` mancante = 0 = rifiuto.
6. DS916: la lettura dura sempre 300 ms. Si può uscire appena l'espressione corrisponde, tenendo il limite.
7. Lian Li: comando e immagine in **un** buffer; il timeout di lettura dopo un'immagine è un successo.
8. Lian Li: oltre 512.000 byte abbassare la qualità, non fallire.
9. Scritture seriali: `write_all`; un JPEG da 120 KB può essere scritto a pezzi.
10. La chiusura ordinata (JL `21`, Lian Li 123 e luce 0, DS339 `A6 07 00`) deve partire anche quando il lavoro viene annullato: thread dedicati, non futures annullabili.
11. XML: conservare come testo un `Model` sconosciuto e non scrivere mai valori nuovi (§3.9). Applicare i limiti VMAX in lettura.
12. Il tempo Lian Li va preso da un orologio iniettato, altrimenti i vettori non sono ripetibili.

### Stima

| Parte | Righe |
|---|---|
| Motore MS9132 (rapporti, EDID, VIC, sequenze, fotogrammi) | 500 |
| DS916 | 180 |
| JL | 280 |
| Lian Li (pacchetto condiviso con Turing) | 330 |
| Politiche, cicli e adattamento al supervisore | 350 |
| Modelli, configurazione, migrazione | 280 |
| Ricerca su Windows | 280 |
| Test | 1.000 |
| **Totale** | **3.200** |
| In più: V360 150, MC360 250, ricerca Linux 200 | 600 |

Le parti comuni del documento 05 (circa 700 righe) e l'interfaccia grafica non sono comprese.

## 7. Come provarlo senza hardware

### Dati già presenti

- `LR:tests/InfoPanel.App.Tests/ValkyrieV360Tests.cs:23-47`: impronta SHA-256 dei 77 comandi (`4F23…F8A2`) e sequenza dopo il fotogramma.
- `ValkyrieMc360Tests.cs:48-120`: richieste, risposte malformate, colori BGR565, blocchi e pacchetti vuoti.
- `ValkyrieDiscoveryTests.cs:21-74`: regole EDID → modello; `:31-129`: correzione delle voci salvate.
- `JSD:15`: una risposta reale del DS916. `JL-PROTOCOL.md:125-136`: esempio di JSON (non una cattura).
- **Nessun test** su DS916, DS339, JL, Lian Li o VMAX 4.6" in nessuno dei due repo, e nessuna cattura USB. Un EDID reale non c'è: il programma lo scrive nel registro (`MSD:263-265`), quindi si può chiedere a chi ha il pannello.

### Test sui byte

1. **MS9132, sequenze**: DS339 56 + 1 (stato) + 9 rapporti prima del primo fotogramma, 1 dopo ogni fotogramma, 4 dopo il secondo; 108 rapporti VMAX; controllare byte, ordine, attese e che ogni scrittura abbia la sua lettura.
2. **EDID** sintetico: intestazione `00 FF FF FF FF FF FF 00`; `[38]=78 [3A]=10 [3B]=C0 [3D]=30` → 376×960; `[38]=40` → 320×960; `[38]=58 [3A]=20 [3B]=40 [3D]=60` → 600×1600 (**il C# dà 576**) **[calc]**; nome `VMAXB01\n`; intestazione errata; misura non in tabella → 376×960 con VIC 171.
3. **Fotogrammi**: intestazioni, coda, 1.082.896 e 921.616 byte, 17 e 15 blocchi; le stesse prove in UYVY (721.936 e 614.416 byte, 12 e 10 blocchi); errore a metà → reset dell'endpoint e nessuno spegnimento; driver video assente → nessuna accensione.
4. **Accensione video**: nessun `A6 05 01` prima del secondo fotogramma (DS339) o del primo (VMAX).
5. **Pixel**: DS339 255 al 50% → 127; VMAX 255 a 99 → 252; vettori UYVY di §3.3.
6. **DS916**: identità di esempio, a pezzi, con `\0`, a 3 cifre, senza asterisco, silenzio; JPEG inviato senza byte in più; ripetizione dopo 1000 ms.
7. **JL**: tabella di §3.5; busta; somma oltre 65535; risposta con byte estranei prima di `55`, `55` senza `AA`, lunghezza 6, troncata, `status` 404 o assente, nomi in maiuscolo.
8. **Lian Li**: testo in chiaro, primi 32 byte cifrati, coda `A1 1A`; un solo trasferimento di 512 + N; timeout dopo immagine = successo, dopo comando = errore; risposta di 511 byte = errore; `[8]` = 4 → comando 122 fino a ≤ 2; 512.000 e 512.001 byte.
9. **JPEG entro il limite** con codificatore finto: sequenze di qualità di §3.11.
10. **Riconnessione** con tempo simulato: 1000, 1000, 1000, 5000 ms per aperture fallite.
11. **Disegno che fallisce**: il lavoro deve finire e ripartire (difetto 2 di §3.12).
12. **XML**: lettura e riscrittura dei quattro tipi; luminosità VMAX 100 → 99; FPS VMAX 60 → 30; migrazione Turing → Lian Li con e senza doppioni.

### Prova dall'amico

Le porte COM (DS916 e JL) sono le più semplici: nessun driver da installare. Per DS339, VMAX e Lian Li serve prima un controllo in **sola lettura** (elenco delle interfacce, driver associato, EDID), poi l'invio delle immagini. Un registro facoltativo con byte e tempi renderebbe utile anche una prova fallita.

## 8. Dubbi e punti non chiari

1. **BGR888 o UYVY sull'MS9132**: Windows si basa sulla cattura dell'app originale, Linux su una prova del proprio driver (§3.3). Si chiude solo con un pannello vero.
2. **Bit `0x8000` nell'altezza**: presente per DS339, assente per VMAX e V360. Il significato non è spiegato.
3. **Attesa di 108 ms a ogni fotogramma DS339**: limita a circa 9 FPS. Può essere il ritmo dell'app originale (`MSD:289`: «presa dalla cattura») o un effetto collaterale. Il driver Linux, provato su un DS339 vero, non legge lo stato tra i fotogrammi: è un indizio che non sia indispensabile, ma con un formato e una sequenza diversi. Conservarla finché non c'è un pannello su cui toglierla.
4. **VMAX 4.6"**: la sua sequenza non legge né controlla l'EDID, che secondo Linux non è mai stato catturato (`L:…VmaxPanelHelper.cs:58-62`). La voce 320×960 = 178 viene da una cattura (`MSD:91-93`).
5. **Driver sull'interfaccia 3**: non è chiaro quale driver installi il software Jonsbo o VMAX e se `nusb` riesca ad aprirlo. Il codice nomina solo «libusb o WinUSB».
6. **PID OEM JL 7791…7810**: la documentazione li dichiara compatibili, il codice non li cerca. `7793` è citato sia nell'intervallo sia come variante CH340 diversa (`JL-PROTOCOL.md:17`, `:22-24`).
7. **JL prima della versione 2.8**: la busta vale da 2.8 in poi (`JL-PROTOCOL.md:88`); l'esempio di risposta dichiara «Ver1.0». Il codice non guarda la versione.
8. **Risposte ai comandi JL durante l'invio**: il segnale di vita e la luminosità non leggono risposte. Se il firmware risponde, i byte restano nel buffer d'ingresso.
9. **Lian Li, immagini con 512 + N multiplo di 512**: il codice non manda un pacchetto vuoto finale. Non si sa se il pannello ne abbia bisogno.
10. **Lian Li, tempo**: non risulta alcun controllo da parte del pannello; con un contatore a 32 bit dopo circa 24,8 giorni la conversione esce dai limiti.
11. **Sottocampionamento JPEG su Windows**: il codice passa solo la qualità a Skia; il 4:2:0 è scritto esplicitamente solo nel port Linux.
12. **Modelli Lian Li**: solo l'8.8" ha una storia d'uso nel repo (era nella famiglia Turing, `L:InfoPanel.App/AppHost.cs:35-37`). Per 9.2" e HydroShift non risultano prove.
13. **Impronta del pacchetto Lian Li intero**: non calcolata qui (§3.6).

## 9. Verifica

Verifica avversa svolta riaprendo tutti i sorgenti Windows del perimetro e i corrispondenti Linux.

**Conteggio** (approssimato: una riga di tabella o una frase con un dato = una affermazione): circa **430 ricontrollate, 9 sbagliate o imprecise**, tutte corrette sul posto. Nessun errore trovato in VID/PID, sequenze di byte, intestazioni, formule di conversione, timeout e valori predefiniti.

### Correzioni

1. §2.1: «alla sospensione tutto si ferma». L'arresto parte ma nessuno lo aspetta.
2. §2.2 e §3.6: le differenze fra Lian Li e Turing USB non sono quattro ma sette (aggiunte: risposta mancante dopo un'immagine, attesa della risposta, momento dello svuotamento).
3. §3.3, regola 3: «niente spegnimento nei tentativi» vale solo dopo un'apertura riuscita. Se manca il driver video il DS339 viene acceso e spento a ogni tentativo.
4. §3.3, EDID: oltre al byte 0 non sono controllati nemmeno i byte 3, 4 e 5.
5. §3.3, EDID: la «frequenza a video» è la frequenza dei pixel.
6. §3.3 e §8.1: non è vero che entrambi i repo dichiarano una prova su un DS339 vero. Windows si basa sulla cattura dell'app originale; solo Linux dichiara una prova del proprio driver.
7. §3.4: il secondo tentativo e «No identity reply» scattano anche per una risposta non riconosciuta, non solo assente.
8. §3.8: il DS339 non prende «il primo MS9132». Prova tutte le interfacce HID e apre a parte il primo dispositivo USB: i due canali possono essere di apparecchi diversi.
9. §7: la sequenza DS339 «56 + 9 + 4» saltava lo scambio di stato fra le prime due fasi e quelli dopo ogni fotogramma.

### Lacune colmate

- Il VMAX 4.6" su Linux usa UYVY (`22`), non solo il DS339; misure e blocchi dei fotogrammi UYVY (§3.3).
- Ordine completo dei rapporti DS339 sul filo; attese totali dell'avvio VMAX; nessun reset dell'endpoint sul VMAX; interruttore schermo riprovato a ogni fotogramma dopo un errore (§3.3).
- Differenze Linux sul DS339: `A6` senza lettura della risposta, attese necessarie, nessuna lettura di stato fra i fotogrammi, spegnimento dopo ogni errore (§3.3, §5).
- JL: risposte di errore a un byte, tipi rigidi nel JSON, nome a video non aggiornato, segnale di vita fallito senza messaggio, luminosità non ripetuta (§3.5).
- Lian Li: valore iniziale del contatore, terzo Sync, uscita anche dopo Sync fallito, FPS e luminosità senza limiti, chiusura diversa su Linux (§3.6).
- Ricerca: dispositivi Lian Li saltati, errore WMI isolato (§3.8).
- Configurazione: un `Model` sconosciuto fa sovrascrivere `settings.xml` con la copia `.bak`; scorciatoie perse nella migrazione Turing → Lian Li; elementi `Valkyrie…` solo Linux (§3.9).
- Interfaccia: testi quando il pannello non va e misure mostrate (§3.10).
- Difetto del disegno: corretto su Linux anche per DS916 e JL; DS339 e VMAX non ne soffrono (§3.12).

### Controlli eseguiti e saltati

- **Eseguiti**: lettura per intero dei file Windows delle quattro famiglie (driver, lavori, modelli, ricerca), di `BackgroundTask`, `SKBitmapExtensions`, `FpsCounter`, `PanelDrawTask`, `JL-PROTOCOL.md`; confronto riga per riga con i file Linux omonimi; lettura delle parti citate di `UsbPanelsPage`, `ConfigModel`, `Settings`, `App.xaml.cs`, `GlobalHotkeyService`, `TuringDevice.cs`; test, documenti e regole udev Linux. Rifatti a mano: somme JL, misure e blocchi, vettori UYVY, valori EDID, campi BE e LE, attese di avvio, i 77 comandi V360.
- **Saltati**: i vettori DES di §3.6 non sono stati ricalcolati, perché gli strumenti ammessi erano di sola lettura. Sono stati confrontati con il documento 05 (identici), e il testo in chiaro dei due driver coincide. **Il primo test Rust deve ricalcolarli con una libreria indipendente.** Saltate anche le affermazioni sui crate di §6, la stima delle righe e il comportamento interno di LibUsbDotNet, HidSharp e `XmlSerializer`.

### Dubbi che il codice non scioglie

Quelli di §8. I più importanti per la prima prova con un pannello: BGR888 o UYVY (1), driver sull'interfaccia 3 (5), attesa di 108 ms (3), EDID del VMAX 4.6" mai catturato (4), pacchetto finale vuoto per i Lian Li (9), impronta del pacchetto Lian Li intero (13).
