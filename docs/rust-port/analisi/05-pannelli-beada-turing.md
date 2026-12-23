# 05 — Pannelli USB: BeadaPanel e Turing Smart Screen / Turzx

Convenzioni sui riferimenti:

- Percorsi Windows relativi a `/home/step325/Projects/infopanelrust/InfoPanel/`; percorsi con prefisso `L:` relativi a `/home/step325/Projects/infopanelrust/.reference/InfoPanel-linux/`.
- `BPDT` = `Services/BeadaPanelDeviceTask.cs`, `BPT` = `Services/BeadaPanelTask.cs`, `TD` = `TuringPanel/TuringDevice.cs`, `TUDT` = `Services/TuringPanelUsbDeviceTask.cs`, `TST` = `Services/TuringPanelSerialTask.cs`, `TPT` = `Services/TuringPanelTask.cs`, `TPH` = `TuringPanel/TuringPanelHelper.cs`, `TPMD` = `TuringPanel/TuringPanelModelDatabase.cs`.
- `DLL-LCD` = `Lib/LcdDriver.TuringSmartScreen.dll`, `DLL-TSL` = `Lib/TuringSmartScreenLib.dll`. Non hanno righe: il riferimento è `tipo.metodo @offset IL` (decimale), letto dal CIL della DLL Windows. Dove il sorgente vendorizzato nel port Linux coincide, è indicata anche la riga Linux.
- «LE» = byte meno significativo per primo, «BE» = più significativo per primo.
- **[calc]** = valore calcolato in questa analisi (con `openssl`/`sha256sum`/aritmetica) applicando l'algoritmo letto nel codice. Non viene da un pannello vero.

## 1. Perimetro

### Windows

| File | Righe |
|---|---|
| `BeadaPanel/BeadaPanelHelper.cs` | 101 |
| `BeadaPanel/BeadaPanelInfo.cs` | 48 |
| `BeadaPanel/BeadaPanelModelDatabase.cs` | 36 |
| `BeadaPanel/BeadaPanelModelInfo.cs` | 19 |
| `BeadaPanel/BeadaPanelModelType.cs` | 34 |
| `BeadaPanel/BeadaPanelParser.cs` | 90 |
| `BeadaPanel/PanelLink/PanelLinkMessage.cs` | 84 |
| `BeadaPanel/PanelLink/PanelLinkMessageType.cs` | 18 |
| `BeadaPanel/StatusLink/StatusLinkMessage.cs` | 67 |
| `BeadaPanel/StatusLink/StatusLinkMessageType.cs` | 18 |
| `TuringPanel/TuringDevice.cs` | 1313 |
| `TuringPanel/TuringPanelHelper.cs` | 183 |
| `TuringPanel/TuringPanelModel.cs` | 26 |
| `TuringPanel/TuringPanelModelDatabase.cs` | 34 |
| `TuringPanel/TuringPanelModelInfo.cs` | 23 |
| `Services/BeadaPanelDeviceTask.cs` | 319 |
| `Services/BeadaPanelTask.cs` | 163 |
| `Services/TuringPanelSerialTask.cs` | 209 |
| `Services/TuringPanelTask.cs` | 188 |
| `Services/TuringPanelUsbDeviceTask.cs` | 285 |
| `Models/BeadaPanelDevice.cs` | 212 |
| `Models/TuringPanelDevice.cs` | 165 |
| `../PANELS.md` | 189 |
| `Lib/LcdDriver.TuringSmartScreen.dll` | 8.704 byte |
| `Lib/TuringSmartScreenLib.dll` | 27.648 byte |
| `Lib/TuringSmartScreenLib.Helpers.SkiaSharp.dll` | 5.632 byte |

Letti per intero anche perché la zona ne dipende: `Extensions/SKBitmapComparison.cs`, `Utils/FpsCounter.cs`, `Services/BackgroundTask.cs`, `Services/PanelDrawTask.cs`, `ViewModels/TuringDeviceWindowViewModel.cs` (534), `ViewModels/UsbPanelsViewModel.cs` (69), `Views/Windows/TuringDeviceWindow.xaml.cs` (20), `EnsureBitmapSize` in `Extensions/SKBitmapExtensions.cs`. Letti nelle parti pertinenti: `Views/Pages/UsbPanelsPage.xaml(.cs)`, `Models/ConfigModel.cs`, `Models/Settings.cs`, `Models/HotkeyBinding.cs`, `Services/GlobalHotkeyService.cs`, `App.xaml.cs`, `Extensions/StringExtensions.cs`. `Views/Windows/TuringDeviceWindow.xaml` (307 righe, finestra oggi irraggiungibile, §2.1) è stato letto nella verifica (§9).

Pacchetti usati su Windows: `LibUsbDotNet` 2.2.75 (`InfoPanel.csproj:246`), `System.IO.Ports` 10.0.12 (`InfoPanel.csproj:263`).

### Linux

| File | Righe |
|---|---|
| `L:src/InfoPanel.Devices.BeadaPanel/BeadaPanelDeviceTask.cs` | 345 |
| `L:src/InfoPanel.Devices.BeadaPanel/BeadaPanelHelper.cs` | 186 |
| `L:src/InfoPanel.Devices.BeadaPanel/BeadaPanelParser.cs` | 90 |
| `L:src/InfoPanel.Devices.BeadaPanel/BeadaPanelTask.cs` | 174 |
| `L:src/InfoPanel.Devices.BeadaPanel/PanelLink/*`, `StatusLink/*` | 84+18, 67+18 |
| `L:src/InfoPanel.Devices.TuringPanel/TuringDevice.cs` | 1444 |
| `L:src/InfoPanel.Devices.TuringPanel/TuringPanelHelper.cs` | 387 |
| `L:src/InfoPanel.Devices.TuringPanel/TuringPanelSerialTask.cs` | 243 |
| `L:src/InfoPanel.Devices.TuringPanel/TuringPanelTask.cs` | 208 |
| `L:src/InfoPanel.Devices.TuringPanel/TuringPanelUsbDeviceTask.cs` | 379 |
| `L:src/TuringSmartScreenLib/*.cs` (22 file) | 2.033 in tutto; `RevisionA.cs` 149, `RevisionB.cs` 180, `RevisionC.cs` 396, `RevisionE.cs` 571 |
| `L:src/TuringSmartScreenLib.Helpers.SkiaSharp/Extensions.cs` | 35 |
| `L:src/InfoPanel.Devices/` (`DeviceRuntime` 27, `LinuxHidRawFeature` 90, `Ms9132PanelProbe` 52, `UsbConfiguration` 43) | 212 |
| `L:src/InfoPanel.Core/BeadaPanel/*` | 48+36+19+34 |
| `L:src/InfoPanel.Core/TuringPanel/*` | 31+34+27 |
| `L:src/InfoPanel.Core/Models/{Beada,Turing}PanelDevice.cs` | 210, 160 |
| `L:tests/InfoPanel.App.Tests/TuringSerialPortTests.cs` | 61 |

I file Linux derivati da un file Windows sono stati letti come differenza riga per riga rispetto a quello.

### Come sono state lette le DLL

Con gli strumenti `rea` (metadati, costanti, chiamate e salti del CIL, byte grezzi delle parti dubbie). Tre prove forti:

1. In `DLL-LCD` il campo statico della chiave porta come nome lo SHA-256 del contenuto, `8BCB443B…F3B5`: coincide con lo SHA-256 di `slv3tuzx\0` **[calc]**. La chiave è quindi confermata.
2. Lo stesso metodo conferma tutti i vettori di comando di `DLL-TSL` (hello, luminosità, avvio immagine, pre-aggiornamento, aggiornamento, stato) contro il sorgente Linux.
3. Le formule di `DLL-TSL` hanno la stessa struttura del sorgente Linux, con le **differenze** elencate in §3.8.

## 2. Cosa fa

### 2.1 Dal punto di vista di chi usa il programma

Nella pagina «USB Panels» ci sono due riquadri di questa zona: «BeadaPanel Displays» e «Turzx Displays» (`Views/Pages/UsbPanelsPage.xaml:35`, `:280`). Ognuno ha:

- un interruttore generale (`BeadaPanelMultiDeviceMode` / `TuringPanelMultiDeviceMode`, `UsbPanelsPage.xaml:48`, `:293`). Spento: nessun pannello di quella famiglia parte;
- un pulsante di ricerca, visibile solo a interruttore acceso (`:75-78`, `:311-314`);
- una scheda per ogni pannello trovato: nome, identificativo, posizione, risoluzione, stato. Se attivo mostra «Panel is running: N FPS @ N ms», altrimenti «Display is not running. Check your USB connection and try again.» (Turing `:363-393`);
- profilo da mostrare, rotazione (0/90/180/270), interruttore del singolo pannello, pulsante di rimozione;
- pulsante «Advanced», che apre un riquadro a comparsa (`Popup`, non una finestra; `:163-210`, `:401-511`): luminosità 0–100. Solo per i Turing «IsUsbDevice» anche «Target FPS» 1–60 e «JPEG Quality» 50–100 a passi di 5 (`:455-508`).

Il pannello mostra il profilo scelto, scalato e centrato con bande nere se le proporzioni non coincidono. Luminosità, profilo e rotazione cambiano al volo. Se il cavo si stacca, il programma riprova circa ogni secondo. Una scorciatoia globale può cambiare il profilo di un pannello («Beada» e «Turing», `Services/GlobalHotkeyService.cs:262-284`).

Dettagli della scheda:

- Beada: il nome è `BeadaPanel <nome modello>`, ma finché il pannello non ha risposto almeno una volta nella sessione è «Device not detected» (`Models/BeadaPanelDevice.cs:179-190`), e misure e firmware (`Dimensions: W×H | Firmware: vN`, `UsbPanelsPage.xaml:118-123`) restano vuoti: vengono dalla risposta del pannello, non dal file.
- Turing: nome e misure vengono dal database tramite `Model` (`Models/TuringPanelDevice.cs:25-47`); `Model` non riconosciuto → «Unknown Model».
- `ErrorMessage` («Device not found», «Draw failed», …) viene impostato ma **non è mostrato** per queste due famiglie: nessun collegamento nelle schede `UsbPanelsPage.xaml:35-565`, a differenza di altre (`:998`). Inoltre non viene mai azzerato quando il pannello riparte.

**Funzione spenta**: la finestra di gestione memoria dei Turing USB (caricare video, avviarli, cancellarli, impostazioni di avvio, riavvio) esiste ancora nel codice, ma il pulsante che la apre è commentato con la nota «disabled — no longer supported» (`UsbPanelsPage.xaml:408-417`). Tutta la classe `TuringDevice` di Windows è usata soltanto da quella finestra (`ViewModels/TuringDeviceWindowViewModel.cs:154`). La finestra cerca solo il VID:PID fisso `1cbe:0088` (`:114`): con gli altri sei modelli USB non troverebbe il pannello, anche se il pulsante era previsto per tutti i modelli «IsUsbDevice».

### 2.2 Dal punto di vista di chi scrive il programma

Tre driver distinti:

| Driver | Trasporto | Immagine | Usato da |
|---|---|---|---|
| BeadaPanel | USB bulk, 2 canali (comandi e immagini) | RGB565 grezzo, fotogramma intero | tutti i BeadaPanel |
| Turing USB | USB bulk, 1 canale, comandi cifrati DES | JPEG, fotogramma intero | 7 modelli con VID `1cbe` |
| Turing seriale | porta COM | pixel grezzi, intero o a rettangoli cambiati | 3,5", 2,1", 5", 8,8" Rev 1.0 |

Ogni famiglia ha un supervisore (`BeadaPanelTask`, `TuringPanelTask`) che una volta al secondo confronta i pannelli abilitati con quelli in funzione, avvia i mancanti e ferma i non più voluti. La riconnessione è tutta qui: il lavoro del singolo pannello termina al primo errore **di invio di un fotogramma** (nel seriale, a qualunque eccezione) e il supervisore lo ricrea. Fanno eccezione gli errori di disegno nei due driver USB, che su Windows non fanno terminare il lavoro (§3.11, difetto 2), e gli esiti che il codice ignora (§3.2, §3.4).

**Profilo mancante** (vale per i tre driver): se `ProfileGuid` non corrisponde a nessun profilo la funzione di disegno restituisce `null` (`BPDT:37-47`, `TUDT:44-63`, `TST:82-97`). Il pannello viene aperto e acceso, `IsRunning` è vero, ma non parte nessun fotogramma e non c'è errore. In quello stato un cavo staccato non viene rilevato, perché l'unico controllo è sull'invio. Lo stesso vale per il driver seriale quando nessun settore cambia: non scrive nulla.

Nei driver USB due attività: una disegna e tiene solo l'ultimo fotogramma, l'altra lo spedisce. Nel driver seriale c'è un solo ciclo.

## 3. Dettaglio tecnico

### 3.1 Tabella dei modelli BeadaPanel

VID `0x4e58`, PID `0x1001` per tutti (`BPDT:52-53`, `UsbPanelsPage.xaml.cs:60-61`). Il modello si scopre solo interrogando il pannello.

| Codice (byte) | Nome enum | Nome | W×H | mm | Riga DB |
|---|---|---|---|---|---|
| 0 | `Model5` | 5 | 800×480 | 108×65 | :20 |
| 1 | `Model7` | — | **assente dal database** | — | — |
| 2 | `Model6` | 6 | 480×1280 | 60×161 | :23 |
| 3 | `Model3` | 3 | 320×480 | 40×62 | :15 |
| 4 | `Model4` | 4 | 480×800 | 56×94 | :16 |
| 10 | `Model5C` | 5C | 800×480 | 108×65 | :19 |
| 11 | `Model5T` | 5T | 800×480 | 108×65 | :21 |
| 12 | `Model7C` | 7C | 800×480 | 62×110 | :26 |
| 13 | `Model3C` | 3C | 480×320 | 62×40 | :17 |
| 14 | `Model4C` | 4C | 800×480 | 94×56 | :18 |
| 15 | `Model6C` | 6C | 1280×480 | 161×60 | :24 |
| 16 | `Model6S` | 6S | 1280×480 | 161×60 | :25 |
| 17 | `Model2` | 2 | 480×480 | 53×53 | :13 |
| 18 | `Model2W` | 2W | 480×480 | 70×70 | :14 |
| 19 | `Model7S` | 7S | 1280×400 | 190×59 | :27 |
| 20 | `Model5S` | 5S | 480×854 | 62×110 | :22 |
| 21 | `Model8` | 8 | 480×1920 | 54×219 | :28 |
| 22 | `Model11` | 11 | 440×1920 | 58×253 | :30 |
| 23 | `Model9` | 9 | 462×1920 | 55×226 | :32 |
| 24 | `ModelY` | Y | 480×1920 | 54×219 | :29 |
| 25 | `ModelX` | X | 440×1920 | 58×253 | :31 |
| 26 | `ModelZ` | Z | 462×1920 | 55×226 | :33 |

Codici: `BeadaPanel/BeadaPanelModelType.cs:11-32`; database: `BeadaPanel/BeadaPanelModelDatabase.cs`. Codice non in tabella (1 compreso) → il parser restituisce `null` e il pannello non parte (`BeadaPanelParser.cs:61-71`).

### 3.2 Protocollo BeadaPanel

#### Interfaccia ed endpoint

- Configurazione 1, interfaccia 0, richieste solo se il dispositivo è `IUsbDevice` (`BPDT:108-112`, `BeadaPanelHelper.cs:54-58`). Una nota del port Linux dice che con WinUSB su Windows non lo è, quindi `SetConfiguration` non viene mai inviato (`L:src/InfoPanel.Devices/UsbConfiguration.cs:10-18`).
- Bulk OUT `0x02`: StatusLink (comandi). Bulk IN `0x82`: risposte (`BPDT:119`, `:126`).
- Bulk OUT `0x01`: PanelLink e pixel (`BPDT:184`).

#### Somma di controllo (uguale per i due protocolli)

`StatusLinkMessage.cs:50-65`, `PanelLinkMessage.cs:65-80`: somma a 32 bit delle parole a 16 bit LE; `sum = (sum >> 16) + (sum & 0xFFFF)`; `sum += sum >> 16`; risultato `!(sum as u16)`, scritto LE. Se la lunghezza è dispari l'ultimo byte vale come parola con byte alto 0 (non capita: 18 e 268 sono pari).

#### StatusLink (comandi), intestazione di 20 byte

`StatusLinkMessage.cs:12-48`

| Offset | Lungh. | Campo | Valore |
|---|---|---|---|
| 0 | 11 | nome | ASCII `STATUS-LINK` |
| 11 | 1 | versione | 1 |
| 12 | 1 | tipo | tabella sotto |
| 13 | 1 | riservato | 0 |
| 14 | 2 LE | sequenza | sempre 0 |
| 16 | 2 LE | lunghezza totale | 20 + payload |
| 18 | 2 LE | somma | **solo sui primi 18 byte**: non copre il payload |
| 20 | n | payload | |

Tipi (`StatusLinkMessageType.cs:11-16`): 1 `GetPanelInfo`, 2 `PanelLinkReset`, 3 `SetBacklight`, 4 `PushStorage`, 5 `GetTime`, 6 `SetTime`. Usati: 1, 2, 3.

Byte attesi **[calc]**:

```
GetPanelInfo   53 54 41 54 55 53 2d 4c 49 4e 4b 01 01 00 00 00 14 00 3f 68
PanelLinkReset 53 54 41 54 55 53 2d 4c 49 4e 4b 01 02 00 00 00 14 00 3e 68
SetBacklight   53 54 41 54 55 53 2d 4c 49 4e 4b 01 03 00 00 00 15 00 3c 68 <livello>
```

`SetBacklight` è lungo 21 byte e i primi 20 sono uguali per ogni livello.

#### Risposta a GetPanelInfo (100 byte)

`BeadaPanelParser.cs:14-88`. Il buffer è sempre di 100 byte: se ne arrivano meno, il resto è zero.

| Offset assoluto | Lungh. | Campo | Riga |
|---|---|---|---|
| 0 | 11 | deve essere `STATUS-LINK` | :23-28 |
| 12 | 1 | deve essere 1 | :31-36 |
| 20 | u16 LE | `FirmwareVersion` | :43 |
| 22 | 1 | `PanelLinkVersion` | :44 |
| 23 | 1 | `StatusLinkVersion` | :45 |
| 24 | 1 | `Platform` | :46 |
| 25 | 1 | codice modello | :47 |
| 26 | 64 | numero di serie ASCII; si tolgono i NUL ai bordi, poi gli spazi. Se non rispetta `^[a-zA-Z0-9]+$` diventa stringa vuota | :48-53, `StringExtensions.cs:23` |
| 90 | u16 LE | `ResolutionX` | :55 |
| 92 | u16 LE | `ResolutionY` | :56 |
| 94 | u32 LE | `StorageSizeKB` | :57 |
| 98 | 1 | `MaxBrightness` | :58 |
| 99 | 1 | `CurrentBrightness` | :59 |

Versione (offset 11), lunghezza e somma della risposta **non** vengono verificate.

Esempio sintetico per i test **[calc]**: 100 byte a zero, poi `STATUS-LINK` a 0; `[11]=1`; `[12]=1`; `[16..18]=64 00`; `[20..22]=02 03` (firmware 0x0302 = 770); `[22]=2`; `[23]=1`; `[24]=1`; `[25]=2`; `ABC123` a 26; `[90..92]=e0 01`; `[92..94]=00 05`; `[98]=100`; `[99]=50`. Atteso: `Model6`, 480×1280, serie `ABC123`, `Platform` 1.

#### PanelLink (canale immagini), 270 byte fissi

`PanelLinkMessage.cs:16-51`

| Offset | Lungh. | Campo | Valore |
|---|---|---|---|
| 0 | 10 | nome | ASCII `PANEL-LINK` |
| 10 | 1 | versione | 1 (sempre, anche per la versione 2) |
| 11 | 1 | tipo | 1 `LegacyCommand1`, 2 `LegacyCommand2`, 3 `ResetDisplay`, 4 `ClearScreen`, 5 `StartMediaStream`, 6 `EndMediaStream` (`PanelLinkMessageType.cs:11-16`) |
| 12 | 256 | formato ASCII, zeri in coda | solo per i tipi 1 e 5 (:38); oltre 256 byte: errore (:40) |
| 268 | 2 LE | somma sui primi 268 byte | :47-48 |

Scelta dei tipi: se `PanelLinkVersion == 1` si usano 1 (inizio) e 2 (fine), altrimenti 5 e 6 (`BPDT:152-161`). I tipi 3 e 4 non sono usati.

Testo del formato (`PanelLinkMessage.cs:53-63`), con spazio dopo ogni virgola:

- `writeThroughMode`: `image/x-raw, format=BGR16, width=W, height=H, framerate=0/1`, W e H dal **database del modello**;
- altrimenti: `video/x-raw, format=RGB16, width=W, height=H, framerate=0/1`, W e H **riferiti dal pannello**.

`writeThroughMode = Platform == 1 || Platform == 2` (`BPDT:139`; il controllo su `ModelInfo` è sempre vero). La stessa regola decide la dimensione dei fotogrammi (`BPDT:141-150`).

Somme attese **[calc]** (byte 268 e 269):

| Tipo | Formato | Somma |
|---|---|---|
| 5 | `image/x-raw, format=BGR16, width=480, height=1280, framerate=0/1` (64 byte) | `de e1` |
| 1 | stesso | `de e5` |
| 5 | `video/x-raw, format=RGB16, width=800, height=480, framerate=0/1` (63 byte) | `c9 16` |
| 6 | vuoto | `79 b1` |
| 2 | vuoto | `79 b5` |
| 3 / 4 | vuoto | `79 b4` / `79 b3` |

#### Fotogramma

Dopo il messaggio di inizio, ogni fotogramma è un'unica scrittura bulk di `W*H*2` byte su `0x01`, senza intestazione (`BPDT:258`). Sono i byte di una bitmap Skia `Rgb565` (`BPDT:40-44`). Il codice non gestisce pacchetti di lunghezza zero né spezza il trasferimento. Es.: 480×1280 → 1.228.800 byte **[calc]**. Il risultato della scrittura è verificato solo come codice d'errore, non come numero di byte (`BPDT:258-263`).

#### Luminosità

`BPDT:180`, `:248`: con `PanelLinkVersion == 1`, `(byte)(b / 100.0 * 75 + 25)` in doppia precisione troncato (0→25, 50→62, 100→100); altrimenti `b` diretto.

#### Sequenza completa e tempi

1. Attesa 300 ms (`BPDT:89`).
2. Ricerca: per ogni dispositivo VID/PID, interrogazione **prima** del confronto (`BPDT:55-81`) con apertura separata, timeout 1000 ms in scrittura e lettura (`BeadaPanelHelper.cs:66`, `:77`), una alla volta per tutto il processo (`:17`, `:21`), risposta tenuta in memoria 2 s per percorso (`:90-93`).
3. Apertura, nuovo `GetPanelInfo` (scrittura e lettura 2000 ms, esiti non controllati) e analisi della risposta; se fallisce il lavoro finisce (`BPDT:101-134`).
4. `PanelLinkReset` su `0x02`, 2000 ms (`:174`); attesa **1000 ms** (`:176`).
5. `SetBacklight` su `0x02` (`:182`).
6. Messaggio di inizio su `0x01` (`:185`).
7. `IsRunning = true`, partono disegno e invio (`:200-281`).
8. All'uscita, ma **solo se si è arrivati al passo 7** (il `finally` è quello del `try` di `:189`): `SetBacklight` 0 (**grezzo**, senza la formula della versione 1), un fotogramma nero, messaggio di fine su `0x01` (`:291-308`), esiti ignorati, 2000 ms ciascuno. Se l'annullamento arriva prima, per esempio durante l'attesa di 1000 ms del passo 4, non viene inviato nulla di tutto questo (`:176`, `:310-313`).
9. `IsRunning = false` (`:316`).

Gli esiti di reset, luminosità e messaggio di inizio non vengono controllati: conta solo il fallimento di un fotogramma.

Particolari della ricerca (passo 2, `BPDT:55-81`): un dispositivo senza `DeviceID` o senza `LocationInformation` viene saltato; vengono interrogati **tutti** i BeadaPanel collegati, compresi quelli già in uso da un altro lavoro, fino al primo che corrisponde. In `BeadaPanelHelper.cs:68-83` una scrittura fallita, una lettura fallita o 0 byte letti danno `null`; solo le risposte valide entrano nella memoria di 2 s. Nel passo 3, invece, conta solo che i 100 byte si lascino interpretare.

#### Ritmo

- Disegno (`BPDT:202-234`): obiettivo `max(int(FrameTime * 0.9), 1000 / Settings.TargetFrameRate)` con divisione intera; dorme la parte restante. `TargetFrameRate` è **globale** (default 15, `Models/Settings.cs:173`; l'interfaccia ammette 1–60, `Views/Pages/SettingsPage.xaml:646-647`, ma il file non è controllato, `ConfigModel.cs:717`); se vale 0 la divisione solleva un'eccezione, dopo che il primo fotogramma è già stato consegnato: il pannello resta fermo su quello (§3.11, difetto 2).
- Invio (`BPDT:236-279`): controlla se la luminosità è cambiata, aspetta un fotogramma fino a 100 ms, spedisce con timeout 2000 ms, aggiorna le statistiche.
- Scambio: un solo posto, l'ultimo fotogramma sostituisce il precedente (`:214`, `:254`).

`FpsCounter` (`Utils/FpsCounter.cs`): FPS aggiornati ogni 0,5 s, limitati fra 1 e 60; `FrameTime` = media intera delle ultime 60 durate. Non è protetto da accessi concorrenti: viene scritto dall'invio e letto dal disegno. FPS e tempo arrivano all'interfaccia al massimo una volta al secondo; `isRunning`, dati del pannello ed errori subito (`Models/BeadaPanelDevice.cs:110-133`, `Models/TuringPanelDevice.cs:92-115`).

#### Riconoscimento del pannello salvato

`Models/BeadaPanelDevice.cs:59-108`. In ordine: serie non vuota e `DeviceId` che termina con la serie; poi varie combinazioni di `DeviceId`, posizione, porta e modello. **Trappola**: `Model.Equals(panelInfo.Model)` confronta una stringa con un enum, quindi è sempre falso (`:70`, `:79`): le regole 2 e 3 non scattano mai. Le regole 4, 5 e finale richiedono tutte `DeviceId` uguale e la finale basta da sola. Regola effettiva: **serie come suffisso di `DeviceId`, oppure `DeviceId` identico**.

`DevicePort` è la parte di `DeviceLocation` prima del primo punto (`:31`).

### 3.3 Tabella dei modelli Turing

`TPMD:14-25`; ordine dell'enum in `TuringPanel/TuringPanelModel.cs:6-23`.

| Enum | Nome | W×H | VID:PID | Trasporto | Revisione |
|---|---|---|---|---|---|
| `TURING_3_5` | Turing Smart Screen 3.5" | 320×480 | 1a86:5722 | COM | A |
| `XUANFANG_3_5` | XuanFang 3.5" | 320×480 | 1a86:5722 | COM | **non supportato** (`TPT:55-58`) |
| `REV_2INCH` | Turing Smart Screen 2.1" | 480×480 | 1d6b:0121 | COM | E |
| `REV_5INCH` | Turing Smart Screen 5" | 800×480 | 1d6b:0106 | COM | C |
| `REV_8INCH` | Turing Smart Screen 8.8" Rev 1.0 | 480×1920 | 0525:a4a7 | COM | E |
| `REV_88INCH_USB` | Turing Smart Screen 8.8" Rev 1.1 | 480×1920 | 1cbe:0088 | bulk | USB |
| `REV_8INCH_USB` | Turing Smart Screen 8" | 800×1280 | 1cbe:0080 | bulk | USB |
| `REV_92INCH_USB` | Turing Smart Screen 9.2" | 464×1920 | 1cbe:0092 | bulk | USB |
| `REV_46INCH_USB` | Turing Smart Screen 4.6" | 320×960 | 1cbe:0046 | bulk | USB |
| `REV_5INCH_USB` | Turing Smart Screen 5" | 720×1280 | 1cbe:0050 | bulk | USB |
| `REV_16INCH_USB` | Turing Smart Screen 1.6" | 400×400 | 1cbe:0016 | bulk | USB |
| `REV_21INCH_USB` | Turing Smart Screen 2.1" | 480×480 | 1cbe:0021 | bulk | USB |

Il port Linux aggiunge `REV_13INCH_USB` («Shiny Snake G600 11.3" (Turing 10.2")», 440×1920, 0525:a4a7, seriale Rev E malgrado il nome): `L:src/InfoPanel.Core/TuringPanel/TuringPanelModelDatabase.cs:25`.

Quattro PID Lian Li usano lo stesso VID `1cbe` ma appartengono a un'altra famiglia: `a088`, `a092`, `a068`, `a034` (`LianLiPanel/LianLiPanelModelDatabase.cs:13-48`; il confronto è su questi valori esatti, non su un intervallo `a0xx`, `:51-72`). Alla lettura delle impostazioni i dispositivi Turing con quell'identificativo passano a `LianLiPanelDevices` (`Models/ConfigModel.cs:739-757`) e la pagina li esclude dall'elenco Turing (`ViewModels/UsbPanelsViewModel.cs:39-43`).

### 3.4 Protocollo Turing USB (VID 1cbe)

Il ciclo in uso su Windows chiama `LcdDriver.TuringSmartScreen.ScreenDevice` (`TUDT:4`, `:119`). `TuringDevice.cs` è una seconda realizzazione dello stesso protocollo con in più i comandi di memoria.

#### Interfaccia

Configurazione 1 e interfaccia 0 (solo se `IUsbDevice`), bulk IN `0x81` e bulk OUT `0x01` (`ScreenDevice..ctor @36-70`; `TD:96-103`).

#### Pacchetto di comando: 512 byte

In chiaro, 504 byte azzerati a ogni comando (`ScreenDevice.PrepareCommandHeader`; `TD:127-157` ne usa 500 e poi arrotonda a 504, stesso risultato):

| Offset | Lungh. | Campo |
|---|---|---|
| 0 | 1 | identificativo del comando |
| 1 | 1 | 0 |
| 2 | 1 | `0x1A` |
| 3 | 1 | `0x6D` |
| 4 | 4 LE | millisecondi dalla mezzanotte |
| 8… | | argomenti |

Ora: la DLL usa `DateTime.Now.TimeOfDay` (ora **locale**, `PrepareCommandHeader @48-64`); `TuringDevice` usa la mezzanotte **UTC** (`TD:139-146`). Il codice accetta entrambi i comportamenti, quindi non risulta che il pannello verifichi il valore.

Cifratura: **DES-CBC senza riempimento**, chiave e vettore iniziale entrambi `slv3tuzx` ASCII (`73 6c 76 33 74 75 7a 78`), vettore ripristinato a ogni pacchetto (`TD:57`, `:161-162`; `ScreenDevice.RequestResponse @20-69`, `PaddingMode` = 1 = `None`).

Pacchetto finale: byte 0–503 cifrati, 504–509 zero, 510 = `0xA1` (161), 511 = `0x1A` (26) (`TD:194-213`; `RequestResponse @76-103`).

#### Scambio

`RequestResponse(payload)` nella DLL: 1) `ReadFlush` del canale IN (`@107`); 2) scrittura dei 512 byte, 1500 ms, fallisce se errore o lunghezza diversa (`@119-156`); 3) se c'è un payload, **seconda** scrittura dei soli dati, 1500 ms, stessi controlli (`@161-192`); 4) lettura fino a 512 byte, 1500 ms; successo se e solo se senza errore e lunga esattamente 512 (`@197-229`). Il **contenuto** della risposta non viene guardato.

La risposta di 512 byte viene letta per **ogni** comando, luminosità compresa: tutti i metodi passano da `RequestResponse`. `ScreenDevice.Dispose`: solo se il dispositivo è ancora aperto, chiude i due canali, rilascia l'interfaccia 0 se `IUsbDevice` e chiude (`Dispose @1-64`); non chiama `UsbDevice.Exit()`.

`TuringDevice` su Windows: timeout 2000 ms, pulizia **dopo** la lettura (`TD:303-368`, `:379-437`); anche qui la risposta deve essere lunga esattamente 512 byte (`TD:346-359`, `:421-425`). `TuringDevice` su Linux pulisce **prima e dopo** e accetta risposte più corte: qualunque lunghezza oltre 0 per i comandi semplici, nessun controllo per comando più dati. Da seguire la DLL Windows, che è il percorso in uso. Un commento del port Linux spiega che la risposta va sempre letta, altrimenti il pannello smette di accettare dati (`L:src/InfoPanel.Devices.TuringPanel/TuringDevice.cs`, commento prima di `WriteToDevice`).

#### Comandi

| Id | Nome | Argomenti in chiaro | Payload | Riferimento |
|---|---|---|---|---|
| 10 | Sync | — | — | `ScreenDevice.Sync`; `TD:218` |
| 11 | Restart | — | — | `ScreenDevice.Restart`; `TD:231` |
| 13 | SetOrientation | `[8]` = 0 Portrait, 1 Landscape, 2 ReversePortrait, 3 ReverseLandscape (ordine dei campi dell'enum) | — | `ScreenDevice.SetOrientation`; **mai chiamato** |
| 14 | SetBrightness | `[8]` = livello | — | `ScreenDevice.SetBrightness`; `TD:244-245` |
| 38 | apri file in scrittura | `[8..12]` lunghezza percorso BE, `[12..16]` 0, `[16..]` percorso ASCII | — | `TD:840-873`; riesce se `risposta[8] == 200` |
| 39 | scrivi blocco | `[8..12]` 1.048.576 BE, `[12..16]` byte validi BE, `[16]` = 1 se ultimo | 1.049.088 byte: dati e zeri | `TD:874-948` |
| 42 | cancella file | come 38 | — | `TD:1141` |
| 99 | elenco file | come 38 | — | `TD:489-615` |
| 100 | spazio disponibile | — | — | `TD:664-726` |
| 101 | JPEG | `[8..12]` lunghezza BE | byte JPEG | `ScreenDevice.DrawJpeg`; `TD:1178-1189` |
| 102 | PNG | `[8..12]` lunghezza BE | byte PNG | `ScreenDevice.DrawPng`; `TD:1191-1202` |
| 110 | avvia video | come 38 | — | `TD:971`; alterna avvio e pausa (`:961-962`) |
| 111 | ferma riproduzione | — | — | `ScreenDevice.StopMedia`; `TD:1096` |
| 113 | mostra PNG salvato | come 38 | — | `TD:977` |
| 125 | salva impostazioni | `[8]` luminosità (102), `[9]` avvio (0; 2 = video), `[10]` 0, `[11]` rotazione (0 o 2), `[12]` sospensione, `[13]` offline | — | `TD:254-273`; valori UI `ViewModels/TuringDeviceWindowViewModel.cs:401-404` |

Il payload del comando 39 è lungo 512 + 1.048.576 byte: i dati partono dall'offset 0 e il resto è zero, anche se il commento parla di intestazione (`TD:878-880`, `:916-917`).

Percorsi: `/tmp/sdcard/mmcblk0p1/img/<nome>` e `/tmp/sdcard/mmcblk0p1/video/<nome>` (`TD:803`, `:812`).

Risposta al 100: u32 LE a 8 (totale), 12 (usato), 16 (valido), in KB; tutti zero = errore (`TD:697-707`). Se né `risposta[1]` né `risposta[8]` valgono 200 c'è solo un avviso (`:690`); attenzione: il byte 8 è anche il primo del totale. La finestra calcola lo spazio libero come totale − usato, senza usare «valido» (`TuringDeviceWindowViewModel.cs:198`).

Risposta al 99: il comando viene **ripetuto** fino a 20 volte (`MAX_RETRIES`, `TD:56`, `:513`) accumulando fino a 10.240 byte. Nel testo si cerca `result:dir:file:` e si divide per `/`; in alternativa si usa ciò che segue l'ultimo `file:` (`TD:553-593`).

Video: conversione con `ffmpeg.exe` esterno: `-y -i "<in>" -c:v libx264 -preset fast -crf 23 -pix_fmt yuv420p -bsf:v h264_mp4toannexb -an -f h264 "<in>.h264"` (`TD:730`, `:754`). Se il file di uscita esiste già viene riusato. `ffmpeg.exe` è cercato in `<cartella corrente>/FFmpeg/ffmpeg.exe` (`TD:738`); conta solo il codice di uscita 0 (`:766`).

Altri comportamenti della parte memoria: `UploadFile` accetta `.png`, `.mp4`, `.h264` (`TD:801-820`), `DeleteFile` e `PlayFile` solo `.png` e `.h264` (`:1123-1136`, `:967-984`). Un file vuoto apre il file sul pannello ma non manda blocchi 39 (`:892`). `PlayFile` manda prima 111 (`:963`); la finestra ne manda già uno e aspetta 100 ms (`TuringDeviceWindowViewModel.cs:306-316`), quindi i 111 sono due. Per 110 e 113 lo stato nella risposta non è controllato (`TD:1079-1085`). La finestra elenca solo la cartella `video/` (`:214`).

PNG vuoto di pulizia: 112 byte fissi, 3.568 zeri, 23 byte fissi = 3.703 byte (`TD:277-294`); dichiara 480×1920 per ogni modello. SHA-256 `510cb254f2278a4b8727620d7aa657ca5b3b6563fc12b99f6652596b3bade74c` **[calc]**.

#### Vettori di prova [calc]

Ora fissata a 43.200.000 ms (mezzogiorno, `00 2e 93 02`) salvo la prima riga. In ordine: inizio in chiaro (il resto dei 504 byte è zero), primi 32 byte cifrati, SHA-256 dei 512 byte finali.

```
10 Sync, ora 0
  0a001a6d00000000
  3e7d4dc507d9a2156af8c661aba0a30e2db90d1e09893730d121dae273c47106
  dea4947a7daf8c7c8b0dc43093d29f96ded238c33cb1efadfa37e97122fd4410
10 Sync
  0a001a6d002e9302
  b28eb6286a778b2f9b33144cb53926137ff9dd19d4350dc7dc14fe20a2661e45
  46cc695d1a0d5ef56ce1a2084d55efc1610189b51bf421516c4130ef15de3816
11 Restart
  0b001a6d002e9302
  1de5f72419fb53748a8b80d0546d6612dd7986b49cc7b88a9aef1a34b1658807
  6f3c582b4e40723f22a778f3cc0e7d45ac3af7bee877542587a7eb4f3accb74a
13 SetOrientation 2
  0d001a6d002e930202
  7c04118a102d0a1fae2e770c35743aa89b4da20c87ec9cde75be012f940ccd06
  2981100240e3c9c7e052105f98296a8f8dad75132c8a54f091ee609d4107bae9
14 SetBrightness 100
  0e001a6d002e930264
  211e9bceb33759d1d03e8baad5f0f42cccf3129e70d08397624cc695f5545f17
  83a6573d2269f9d6f4ab930ae7493f9e39aad3d3ca34fd8bcf10a5507b433280
14 SetBrightness 0
  0e001a6d002e930200
  211e9bceb33759d1552f016a1447944219c6673ff98cb0957131eb5a75ed4309
  1e49e745102548cbaa4b490e056ab689387b24e62190c4a847e77be0873c2f80
38 apri /tmp/sdcard/mmcblk0p1/video/test.h264 (37 byte)
  26001a6d002e93020000002500000000 + percorso
  95cd3644da9d3f4723b643db073de0266b31b4aafcc5d039b0273bed09c087cc
  0695527fff83938c41f2e6921439e9c3c747747e959a6f2339f2b57f0453fffc
39 blocco, 1000 byte validi, ultimo
  27001a6d002e930200100000000003e801
  9912bc688702b21eaee82de32fb580905d8ef28913e6886bf522270d84ee10ef
  eef2a0b77f55c7b1b57e8281853c25789de4abb3ab894628b370ff9a4bb19f4c
42 cancella, stesso percorso del 38
  2a001a6d002e93020000002500000000 + percorso
  2f766ecc332d44dc6a3b1adcfcdc13ff215d26efa06ce40ea83aba80a9b3f037
  78d7f795494db2e258cb98ff4fdf7b1b20e3bae1805d16c4d9371739fc70e0bd
99 elenco /tmp/sdcard/mmcblk0p1/video/ (28 byte)
  63001a6d002e93020000001c00000000 + percorso
  70956d80928784c2f274deea69ee8439607e1c8460ab6ea9c3626e2d6f617c9e
  197858a925ec8a8dd94188936ee7e14c9586410efdc3d31163cbf5a68c8f242c
100 spazio
  64001a6d002e9302
  536a23784b434ac07d9bb09f8ae6bc6ffab551cf7f2a83fe522dab00afff5133
  87fc807ab8401ce6cfa6fc363cbaedaaf807b7f46f2f4d0f1ef42c83e7bf54a6
101 JPEG di 123.456 byte
  65001a6d002e93020001e240
  b2c00838fe641591d130522976621ada73dba92d9dbeb9bc33e413112b6adcd5
  b8f81ccdd3c37840ec7ee90af1095f35bb76bb57f3801165ff09869f4554177b
102 PNG di 123.456 byte
  66001a6d002e93020001e240
  6c49443441cd6d52bc70fc4b253c65dba8ddf5819e586f611a3a19b2c969da36
  0fe26c4924ef4d6bcf6c5f9bcbce27d665a1e0864e95da1a5fc61a1607399edb
110 avvia video, stesso percorso del 38
  6e001a6d002e93020000002500000000 + percorso
  d7546fb9ef8cbcc3726dc9f804af84a687c0fd6a5dc05a0f00688c5f22658165
  077e396372775a3adbf87acb36869a99524d3ca58ce801e95c176ea0001e3327
111 ferma
  6f001a6d002e9302
  900b9befe5b6b92960e0ba1ce101fb595869d05c6dfee3daf40566cbe6a1b227
  1d55dea4036351676f14f6f00e2374284c7f4d01354aa454a787de983d1ffdb8
113 mostra /tmp/sdcard/mmcblk0p1/img/test.png (34 byte)
  71001a6d002e93020000002200000000 + percorso
  8f5715a9da73d923c448ea4655055e34da0313dbbf1bc19bfa7f0f7f1d40de86
  82a38e4b11eaa59b9ccb502b5a6023287159da8a340e69320368c356f8901acf
125 salva, valori predefiniti (102, 0, 0, 0, 0)
  7d001a6d002e930266
  8b6ff7209d77bc327b6564223a428d45043e6b5b3648ecb7dcb50449680311dd
  e9f540691da14dd6974dedaaf7d7c847f1440cbcf9c651fdc26faabcde1e4316
```

#### Sequenza del ciclo di visualizzazione

`TUDT:97-283`

1. Attesa 300 ms; ricerca per VID, PID e `DeviceId`; se manca, errore «Device not found» (`:99-110`).
2. Apertura; se fallisce «Failed to open USB device» (`:112-117`).
3. `IsRunning = true` (**prima** dell'handshake, `:122`).
4. Sync → 200 ms → Sync → 200 ms → StopMedia (esito ignorato) → 200 ms → SetBrightness (esito ignorato) → Sync → 200 ms (`:127-157`). Un Sync fallito termina con «Device not ready (sync failed)».
5. Ciclo: JPEG con comando 101. Un invio fallito mette «Draw failed» e termina (`:228-233`).
6. Cambio di luminosità: SetBrightness (esito ignorato), Sync, attesa 200 ms (`:209-220`). Se il Sync fallisce: «Sync failed» e fine.
7. Uscita: SetBrightness 0 (`:266`), anche dopo un Sync iniziale fallito. Nessuna immagine nera e nessun comando di fine.

Le attese di 200 ms sono `Thread.Sleep`: l'annullamento non le interrompe. Tra SetBrightness e il Sync successivo non c'è attesa.

Ritmo del disegno: `max(FrameTime, 1000 / max(1, TargetFrameRate))`, con il `TargetFrameRate` **del pannello**, default 30 (`TUDT:182-183`; `Models/TuringPanelDevice.cs:62`). Nessun fattore 0,9, a differenza di Beada.

Immagine: bitmap `Bgra8888` premoltiplicata (default di `PanelDrawTask.cs:12`), adattata, codificata JPEG con `JpegQuality` (default 90, `Models/TuringPanelDevice.cs:65`; `TUDT:47-60`). Nessun limite di dimensione nel codice.

### 3.5 Turing seriale: parametri della porta

| | Rev A | Rev B | Rev C | Rev E |
|---|---|---|---|---|
| Velocità | 115200 | 115200 | 115200 | 115200 |
| Formato | 8N1 | 8N1 | N1, dati al default di `SerialPort` | come C |
| DTR / RTS | **non impostati** | accesi | accesi | accesi |
| Timeout lettura | 1000 ms | 1000 ms | 1000 ms | 1000 ms |
| Timeout scrittura | non impostato | non impostato | 1000 ms | 1000 ms |

Da `DLL-TSL` (`TuringSmartScreenRevisionA/B/C/E..ctor`). Il port Linux differisce su A ed E (§3.8). Dopo l'apertura tutte svuotano i buffer di ingresso e uscita (`Open @12-28`).

### 3.6 Revisione A (3,5")

Comandi senza risposta. Comando sempre al byte 5. `L:src/TuringSmartScreenLib/RevisionA.cs:79-148`, costanti confermate in `DLL-TSL`.

| Id | Comando | Lungh. | Byte |
|---|---|---|---|
| 101 | Reset | 6 | tutti 0, `[5]` |
| 102 | Clear | 6 | idem |
| 108 | ScreenOff | 6 | idem |
| 109 | ScreenOn | 6 | idem |
| 110 | SetBrightness(l) | 6 | `[0]=l>>2`, `[1]=(l&3)<<6` |
| 121 | SetOrientation | 11 | `[6]=orient+100`, `[7..9]` larghezza BE, `[9..11]` altezza BE |
| 197 | DisplayBitmap | 6 + dati | sotto |

Orientamento A: 0 Portrait, 1 ReversePortrait, 2 Landscape, 3 ReverseLandscape (`RevisionA.cs:9-15`). Il programma non lo invia mai: ruota l'immagine.

Luminosità **invertita**: `255 - (byte)(livello / 100f * 255)` in precisione singola (`ScreenWrapperRevisionA.SetBrightness`; `L:…/RevisionA.Abstraction.cs:41`).

Coordinate, con `ex = x+w-1`, `ey = y+h-1` (`RevisionA.cs:115-128`):

```
[0] = x >> 2
[1] = ((x & 3) << 6) + (y >> 4)
[2] = ((y & 15) << 4) + (ex >> 6)
[3] = ((ex & 63) << 2) + (ey >> 8)
[4] = ey & 255
[5] = 197
```

Seguono `w*h*2` byte RGB565 **LE**: `((r>>3)<<11)|((g>>2)<<5)|(b>>3)`. Sono due scritture separate sulla porta.

Byte attesi **[calc]**:

```
ScreenOn             00 00 00 00 00 6d
ScreenOff            00 00 00 00 00 6c
Luminosità 100 -> 0  00 00 00 00 00 6e
Luminosità 50 -> 128 20 00 00 00 00 6e
Luminosità 0 -> 255  3f c0 00 00 00 6e
Orientamento Portrait 00 00 00 00 00 79 64 01 40 01 e0
Schermo intero       00 00 04 fd df c5  + 307.200 byte
x=20 y=40 w=20 h=20  05 02 80 9c 3b c5  + 800 byte
Pixel rosso          00 f8
```

#### Revisione B (XuanFang): non usata

Documentata solo nel caso si voglia abilitarla (`L:…/RevisionB.cs`). Hello `ca 48 45 4c 4c 4f 00 00 00 ca`; risposta di 10 byte, valida se inizia con `ca HELLO` e finisce con `ca`; se `[6] == 0x0A` la versione è `[7]` (`:83-108`). Comandi di 10 byte con l'id in testa e in coda: `CE` luminosità, `CB` orientamento, `CC` + x, y, ex, ey in u16 BE, poi RGB565 **BE** (`:138-179`). Con bit `0x10` della versione acceso la luminosità è 0–255, altrimenti 0/1 (`L:…/RevisionB.Abstraction.cs:110`, `:120`; `L:…/ScreenFactory.cs:25`). Una risposta assente o diversa non è un errore: la versione resta 0 (`:91-107`), poi il buffer di ingresso viene svuotato. La luminosità qui **non** è invertita.

### 3.7 Revisioni C (5") ed E (8,8" Rev 1.0 e 2,1")

#### Blocchi da 250 byte

Tutto il traffico in uscita è spezzato in blocchi di 250 byte: **249 utili e l'ultimo di riempimento** (`L:…/RevisionC.cs:155-206`; `Write @5`, `FlushInternal @51`). `Flush` completa il blocco con il riempimento e lo spedisce. Il riempimento è `0x00`, tranne per il blocco di avvio che è tutto `0x2C`. I messaggi logici sono sempre allineati all'inizio di un blocco. Blocchi per N byte: `ceil(N / 249)`.

Regola fine: il blocco parte quando `occupati + nuovi > 249`; con esattamente 249 byte resta in attesa fino alla scrittura successiva o a `Flush`. Il risultato sul filo è lo stesso.

#### Comandi (prima del riempimento)

| Nome | Byte | Verifica DLL |
|---|---|---|
| Hello | `01 ef 69 00 00 00 01 00 00 00 c5 d3` | sì |
| SetBrightness | `7b ef 69 00 00 00 01 00 00 00 <livello>` | sì |
| Start | `2c` (blocco riempito di `2c`) | sì |
| DisplayBitmap C | `c8 ef 69 00 17 70` (con lo zero che segue: 0x177000 = 800·480·4) | sì |
| DisplayBitmap E | `c8 ef 69 00` + `W*H*4` in u24 BE; 480×1920 → `38 40 00` | sì (`RevisionE..ctor @27-141`) |
| PreUpdateBitmap | `86 ef 69 00 00 00 01` | sì |
| UpdateBitmap | `cc ef 69 00 00` + lunghezza u16 BE + `00 00 00` + contatore u32 BE | sì |
| QueryStatus | `cf ef 69 00 00 00 01` | sì |
| Fine rettangolo | `ef 69` | sì |

SHA-256 del blocco completo di 250 byte **[calc]**:

```
Hello            033de41d2d118fd7b0c40c1f5b85aa0571dc0d45912ace07f1ed0df14310c1c1
Luminosità 100   4eb459ecc73b3ced5b44782e77939548ebf7be40b73c272d1766ab6e27ec0f3a
DisplayBitmap E  45e06e7340c4ba91ad7393e53b4f0d32201b00665c04864b3d4c00e7e35038a4
DisplayBitmap C  a68731dc5c85773b9b85cf5ed990e1d4668e691b54332e4df02b0cce8a8f0d8d
```

#### Apertura

Si invia Hello e si leggono byte **fino al primo `0x00`** (escluso) o fino al timeout (`RevisionC/E.ReadTo`, chiamato con 0). Deve iniziare con `chs_5inch` per C e con **`chs_`** per E; altrimenti eccezione «Unknown response» (`RevisionC.Open @59-106`, `RevisionE.Open @59-105`). I byte dopo lo zero restano nel buffer: non c'è una pulizia successiva. La lettura è un byte alla volta, quindi il timeout di 1000 ms vale per ogni byte, e si ferma comunque quando il buffer (affittato per 1024 byte) è pieno (`ReadTo @34-43`).

**Trappola sul nuovo tentativo**: se l'hello fallisce, `ScreenFactory.Create` lancia l'eccezione senza chiudere la porta già aperta (nessun blocco di chiusura nel suo CIL; `L:…/ScreenFactory.cs:15-20`). Finché il raccoglitore di memoria non passa, il tentativo del secondo dopo può trovare la porta occupata. In Rust la porta si chiude da sola quando esce dallo scope.

#### Fotogramma intero

`L:…/RevisionC.cs:297-334`, `L:…/RevisionE.cs:316-352`: Start → DisplayBitmap → pixel in ordine di riga, 4 byte ciascuno (`B G R FF`), riempimento → PreUpdateBitmap → lettura → QueryStatus → lettura. Le risposte vengono **ignorate**; il contatore dei parziali torna a 0 e la funzione restituisce sempre vero.

| | Byte utili | Blocchi dati | Blocchi totali | Byte sul filo |
|---|---|---|---|---|
| C 800×480 | 1.536.000 | 6.169 | 6.173 | 1.543.250 |
| E 480×1920 | 3.686.400 | 14.805 | 14.809 | 3.702.250 |

(**[calc]**; i quattro blocchi in più sono Start, DisplayBitmap, PreUpdate, QueryStatus.)

#### Rettangolo parziale

Il rettangolo chiesto è diviso in tessere di al massimo 80×80 (`PartialBlockSize`; `RevisionC.cs:282-292`). Per ogni tessera (`:336-395`):

1. UpdateBitmap con lunghezza `((w*bpp)+5)*h + 2`, dove bpp = **3** per C e **4** per E, e contatore che cresce di 1 per tessera riuscita;
2. per ogni riga: posizione del primo pixel `(y+riga)*Width + x` in u24 BE, larghezza u16 BE, pixel `B G R` (C) o `B G R FF` (E);
3. `ef 69`, riempimento, QueryStatus;
4. lettura della risposta. **C** riesce se inizia con `needReSend:0`; **E** riesce se **non** inizia con `needReSend:1`.

Se una tessera fallisce le successive dello stesso rettangolo non partono.

I rettangoli uniti dal ciclo seriale (§3.9) sono più grandi di una tessera, quindi un «rettangolo» può costare più comandi e più letture: 120×80 su C → 2 tessere (80+40), 128×96 su E → 4 tessere (80×80, 48×80, 80×16, 48×16) **[calc]**.

Esempi **[calc]**:

```
C, x=40 y=60 w=20 h=20, contatore 0
  comando:    cc ef 69 00 00 05 16 00 00 00 00 00 00 00
  prima riga: 00 bb a8 00 14 + 60 byte
  dati 1.302 byte = 6 blocchi; totale con comando e stato: 2.000 byte
E, x=32 y=64 w=32 h=32, contatore 0
  comando:    cc ef 69 00 00 10 a2 00 00 00 00 00 00 00
  prima riga: 00 78 20 00 20 + 128 byte
  dati 4.258 byte = 18 blocchi; totale: 5.000 byte
Tessera massima 80x80: lunghezza 0x4c92 (C), 0x6592 (E)
```

#### Letture

`ReadResponse(1024)` legge finché non ha 1024 byte **o** scade il timeout di 1000 ms, ignorando timeout ed errori di I/O (`RevisionC.ReadResponse`; `L:…/RevisionC.cs:124-153`). Se un pannello rispondesse con meno di 1024 byte ogni lettura costerebbe un secondo.

#### Rotazione nella libreria

`DisplayBitmap` accetta rotazioni, ma il programma non cambia mai l'orientamento della libreria: `CalcRotateOption` resta `None`. C nasce Landscape 800×480, E nasce Portrait (`L:…/RevisionC.Abstraction.cs:8`, `L:…/RevisionE.Abstractions.cs:8`). Il ramo rotazioni si può omettere.

`ScreenOn` e `ScreenOff` per C ed E sono luminosità 100 e 0.

### 3.8 Differenze tra la DLL Windows e il sorgente Linux

Chi scrive il Rust deve seguire la colonna Windows, che è ciò che gira oggi sul PC da imitare.

| Punto | DLL Windows | Sorgente Linux |
|---|---|---|
| Rev A: DTR/RTS | non impostati | accesi (`RevisionA.cs:31-32`) |
| Rev C: risposta hello | fino al primo NUL, prefisso `chs_5inch` | 23 byte esatti e stesso prefisso (`:117-118`) |
| Rev E: risposta hello | fino al primo NUL, prefisso `chs_` | 24 byte esatti e `chs_88inch` o `chs_113inch` (`:136-137`) |
| Rev E: timeout | 1000 ms | 5000 ms (`:74-75`) |
| Rev C/E: scritture | una da 250 byte per blocco | raggruppate fino a 64 KB, stessi byte (`RevisionC.cs:25-29`) |
| Rev E: chiusura | chiude | svuota i buffer e chiude (`:106-125`) |
| Rev E: comandi di memoria | assenti | presenti (`:28-30`, `:416-570`) |

**Conseguenza sul 2,1" seriale** (`REV_2INCH`, 480×480). Su Windows `ScreenFactory.Create` è chiamato senza dimensioni (`TST:105`), quindi Rev E lavora come 480×1920 (`ScreenFactory.Create @9-28`). L'immagine 480×480 non è mai «intera» (`IsFullBitmap`): ogni aggiornamento passa dalle tessere (36 per lo schermo). Le posizioni tornano perché la larghezza è comunque 480. Su Linux si passano le dimensioni vere (`L:…/TuringPanelSerialTask.cs:44-45`, `:144`), ma il controllo più stretto sull'hello rifiuta tutto ciò che non è 88 o 113 pollici.

Comandi di memoria di Rev E presenti solo su Linux (`RevisionE.cs:416-570`): `64` spazio, `65` elenco, `66` cancella, `6f` crea file, `79` ferma, `96` avvia. Con percorso: `<cmd> ef 69 00 00 00 <lunghezza percorso, 1 byte> 00 00 00` + percorso ASCII (`:418-435`); per `6f` seguono 4 byte LE con la dimensione, si attende `create_success` e poi i dati vanno sulla porta **senza** i blocchi da 250 (`:510-538`). Fuori dal perimetro della versione Windows.

### 3.9 Ciclo del driver seriale

`TST:100-207`

1. Attesa 300 ms; apertura sulla porta salvata in `DeviceLocation`.
2. `IsRunning = true`, `ScreenOn()`, luminosità.
3. A ogni giro: luminosità se cambiata; disegno; se è il primo fotogramma o l'ultimo invio è fallito → schermo intero; altrimenti confronto col precedente.
4. Se i rettangoli cambiati superano `_maxSectors` → schermo intero; altrimenti uno per uno.
5. Attesa del tempo restante: `1000.0 / Settings.TargetFrameRate` (**globale**, `:175`).
6. Uscita: `ScreenOff()`.

L'esito che decide il giro successivo è quello dell'**ultimo** rettangolo inviato (`:160-163`): un errore in mezzo può andare perso. Se nessun settore cambia non si scrive nulla e l'esito precedente resta valido. L'immagine di confronto viene aggiornata anche quando l'invio è fallito (`:167-168`); il recupero è affidato allo schermo intero del giro dopo.

Se `TargetFrameRate` globale vale 0, qui la divisione è in virgola mobile e dà infinito (`:175-180`): la conversione a intero non è definita e l'attesa può sollevare un'eccezione che chiude il lavoro. In Rust usare `max(1, …)`.

Modello non previsto o sconosciuto: il costruttore lancia un'eccezione (`:70-77`), ma il supervisore filtra prima. Porta mancante, occupata o hello errato: avviso «Initialization error», `IsRunning = false` e nuovo tentativo dal supervisore (`:198-206`). Il driver seriale non imposta mai `ErrorMessage`.

| Modello | Settore | Massimo unito | Limite rettangoli | Riga `TST` |
|---|---|---|---|---|
| `TURING_3_5` (A) | 20×20 | 40×40 | 76 | :45-52 |
| `REV_5INCH` (C) | 20×20 | 120×80 | 30 | :53-60 |
| `REV_8INCH`, `REV_2INCH` (E) | 32×32 | 128×96 | 38 | :61-69 |

#### Settori cambiati

`Extensions/SKBitmapComparison.cs`. Griglia con ultimo settore ridotto al bordo (`:41-54`), confronto dei byte grezzi. Se il settore è già grande quanto il massimo si restituisce la griglia (`:66`). Altrimenti unione golosa (`:168-212`): ordina per `Top` poi `Left`; per ogni rettangolo non usato scorre i successivi e unisce quelli **adiacenti** (bordi a contatto, angoli compresi, o sovrapposti, `:214-222`) se il rettangolo che li contiene resta entro il massimo; ripete finché unisce qualcosa. Il risultato può includere settori non cambiati.

#### Conversione dei pixel

`DLL-TSL.Helpers.SkiaSharp` legge ogni pixel con `SKBitmap.GetPixel` e scrive rosso, verde, blu (`Extensions.ReadFrom`; `L:src/TuringSmartScreenLib.Helpers.SkiaSharp/Extensions.cs:24-34`). L'alfa viene scartato. La bitmap è premoltiplicata, quindi Skia restituisce il colore **non** premoltiplicato: per pixel semitrasparenti differisce da una copia diretta.

### 3.10 Ricerca dei dispositivi

**Beada** (`UsbPanelsPage.xaml.cs:58-127`): scorre i dispositivi USB, prende `DeviceID` e `LocationInformation`, interroga, poi aggiorna la posizione di un pannello noto o ne aggiunge uno con `Model` = nome dell'enum e il primo profilo. Un pannello già in uso di solito non risponde e viene saltato (`:117`).

**Turing USB** (`TPH:21-58`): stessa enumerazione, confronto con il database limitato a `IsUsbDevice`.

**Turing seriale** (`TPH:61-165`): prima «risveglia», poi interroga `SELECT * FROM Win32_SerialPort` via WMI, estrae VID e PID con `VID_([0-9A-Fa-f]{4})&PID_([0-9A-Fa-f]{4})` (`:181`) e salva `DeviceId = PNPDeviceID`, `DeviceLocation` = nome COM.

Risveglio (`:125-165`): apre e chiude a 115200 ogni porta il cui identificativo contiene `VID_1A86` e `PID_5722`; ripete ogni secondo, al massimo 5 tentativi. Il conteggio cresce anche se l'apertura fallisce, quindi con un 3,5" collegato i 5 tentativi si consumano sempre: circa 4 s di attesa.

La ricerca USB e quella seriale partono insieme, seriale per prima (`UsbPanelsPage.xaml.cs:163-166`), ma condividono lo stesso blocco (`TPH:19`, `:23`, `:63`): anche i pannelli USB aspettano la fine del risveglio. La ricerca seriale confronta tutto il database **senza** filtro su `IsUsbDevice` (`TPH:95-97`); Linux lo filtra (`L:…/TuringPanelHelper.cs:200`), scelta più prudente.

Per un pannello già noto si aggiorna solo `DeviceLocation`: `Model` e `DeviceId` restano quelli salvati (`UsbPanelsPage.xaml.cs:92-96`, `:182-187`). Un pannello nuovo parte disabilitato (`Enabled` false) e con il primo profilo.

Il 3,5" produce due voci (`TURING_3_5` e `XUANFANG_3_5`, stesso VID:PID), ma la seconda ha lo stesso `DeviceId` e non viene aggiunta (`UsbPanelsPage.xaml.cs:170-189`). Un XuanFang finisce quindi trattato come Rev A.

Il riconoscimento all'avvio per i Turing è solo `DeviceId` uguale senza distinguere maiuscole (`Models/TuringPanelDevice.cs:81-90`). Il driver seriale **non ricontrolla**: usa la porta COM salvata, aggiornata solo da una nuova ricerca.

### 3.11 Supervisori e ciclo di vita

`BPT:90-162`, `TPT:114-187`

- Attesa iniziale 300 ms (Beada) o 1000 ms (Turing).
- Ogni 1000 ms: esce se l'interruttore generale è spento; avvia i pannelli abilitati non in funzione; ferma quelli non più abilitati.
- La chiave è `Id`, un GUID casuale creato a ogni caricamento e non salvato (`BeadaPanelDevice.cs:46-48`).
- Turing: i modelli ignoti o non supportati vanno in `_unsupportedDevices` e non si riprovano (`TPT:55-58`, `:69`, `:163`).
- `IsRunning` del lavoro = non completato e non annullato (`Services/BackgroundTask.cs:21`).
- Prima di ricreare un pannello il supervisore aspetta la fine del lavoro vecchio (`BPT:37-41`, `TPT:27-31`), **senza limite di tempo** (`Services/BackgroundTask.cs:54-58`). I pannelli sono avviati e fermati uno dopo l'altro nello stesso ciclo: uno bloccato in un trasferimento ferma anche gli altri della famiglia.
- Differenze Linux nel supervisore Turing: attesa iniziale 300 ms (`L:…/TuringPanelTask.cs:121`) e nessun elenco dei non supportati, quindi un modello sconosciuto viene ritentato e registrato come errore ogni secondo. Più sensata la versione Windows.

Avvio: `App.xaml.cs:442-452`. Interruttori a caldo: `ConfigModel.cs:435-445`, `:472-482`. Sospensione: ferma tutto; ripresa: attesa 1000 ms e riavvio (`App.xaml.cs:415-440`).

**Difetti di Windows da non copiare** (corretti nel port Linux):

1. Fermare il supervisore annulla i pannelli ma **non aspetta** che finiscano la sequenza di uscita (`BPT` non ridefinisce `StopAsync`); uscendo o sospendendo il PC il pannello può restare a metà flusso. Correzione: `L:…/BeadaPanelTask.cs:33-44`.
2. Se il **disegno** solleva un'eccezione, l'invio continua ad aspettare e il pannello resta fermo senza riavvio: l'invio guarda `token`, non `renderToken` (`BPDT:243`, `TUDT:207`). Correzione: `L:…/BeadaPanelDeviceTask.cs:252-257`, `:267-269`.
3. L'arresto ordinato del supervisore viene registrato come errore: la cancellazione finisce nel `catch` generico (`BPT:156-160`), dove la nuova attesa viene annullata a sua volta e produce un secondo errore (`BPT:109-112`). Idem per i Turing (`TPT:181-185`, `:134-137`).
4. `TuringDevice.Dispose` chiama `UsbDevice.Exit()`, che è globale (`TD:652`; commento contrario in `L:…/TuringDevice.cs:717`).

### 3.12 Adattamento dell'immagine

`Extensions/SKBitmapExtensions.cs:9-65`. Dimensioni effettive scambiate a 90° e 270°. Se nessuna rotazione e misura già giusta, restituisce la bitmap originale. Altrimenti: `scale = min(tw/ew, th/eh)` in f32, dimensioni scalate troncate, centrate con divisione intera; trasformazioni: trasla al centro, ruota di 90/180/270 gradi, scala, trasla di metà sorgente; filtro lineare senza mipmap, antialias acceso; sfondo trasparente (nero su RGB565 opaco e dopo la conversione JPEG o seriale).

### 3.13 Dati salvati in `settings.xml`

Su `Settings` (`Models/Settings.cs:63-75`): `BeadaPanelDevices`, `BeadaPanelMultiDeviceMode` (false), `TuringPanelDevices`, `TuringPanelMultiDeviceMode` (false).

| Elemento | Beada (`Models/BeadaPanelDevice.cs:17-43`) | Turing (`Models/TuringPanelDevice.cs:16-65`) |
|---|---|---|
| `DeviceId` | "" | "" |
| `DeviceLocation` | "" | "" |
| `Model` | "" — nome enum, es. `Model6` | "" — nome enum, es. `REV_88INCH_USB` |
| `Enabled` | false | false |
| `ProfileGuid` | GUID vuoto | GUID vuoto |
| `Rotation` | `RotateNone` | `RotateNone` |
| `Brightness` | 100 | 100 |
| `TargetFrameRate` | assente (su Linux esiste, 15) | 30 (su Linux 15) |
| `JpegQuality` | assente | 90 |

Non salvati: `Id`, `RuntimeProperties` (`XmlIgnore`) e le proprietà di sola lettura. Valori di `Rotation`: `RotateNone`, `Rotate90FlipNone`, `Rotate180FlipNone`, `Rotate270FlipNone` (`ViewModels/UsbPanelsViewModel.cs:15-25`).

Migrazione (`ConfigModel.cs:260-262`, `:1015-1029`): se `Version < 131`, un dispositivo `REV_8INCH_USB` con `DeviceId` che inizia per `USB\VID_1CBE&PID_0088\` diventa `REV_88INCH_USB`. Il secondo ramo (4,6") riscrive lo stesso valore.

## 4. Inventario delle funzioni

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| 05-01 | Interruttore generale BeadaPanel | sì | `UsbPanelsPage.xaml:48`, `ConfigModel.cs:472` | solo WPF |
| 05-02 | Interruttore generale Turing | sì | `UsbPanelsPage.xaml:293`, `ConfigModel.cs:435` | solo WPF |
| 05-03 | Ricerca BeadaPanel | sì | `UsbPanelsPage.xaml.cs:58` | sì: LibUsbDotNet/WinUSB, proprietà PnP |
| 05-04 | Ricerca Turing USB | sì | `TPH:21` | sì: come sopra |
| 05-05 | Ricerca Turing seriali | sì | `TPH:61` | sì: WMI `Win32_SerialPort` |
| 05-06 | Risveglio pannelli 1a86:5722 | no | `TPH:125` | sì: WMI, porte COM |
| 05-07 | Estrazione VID/PID dall'identificativo PnP | no | `TPH:167` | formato PnP |
| 05-08 | Rimozione BeadaPanel | sì | `UsbPanelsPage.xaml.cs:139` | no |
| 05-09 | Rimozione Turing | sì | `UsbPanelsPage.xaml.cs:259` | no |
| 05-10 | Abilitazione del singolo pannello | sì | `UsbPanelsPage.xaml:540` | no |
| 05-11 | Scelta del profilo | sì | `UsbPanelsPage.xaml:515` | no |
| 05-12 | Rotazione | sì | `UsbPanelsPage.xaml:523` | no |
| 05-13 | Luminosità a caldo | sì | `BPDT:245`, `TUDT:209`, `TST:131` | no |
| 05-14 | FPS per pannello (Turing USB) | sì | `UsbPanelsPage.xaml:455`, `TUDT:182` | no |
| 05-15 | Qualità JPEG (Turing USB) | sì | `UsbPanelsPage.xaml:482`, `TUDT:52` | no |
| 05-16 | Stato, FPS e tempo per fotogramma | sì | `BeadaPanelDevice.cs:113`, `TuringPanelDevice.cs:95` | Dispatcher WPF |
| 05-17 | Cambio profilo da scorciatoia | sì | `GlobalHotkeyService.cs:262`, `:274` | sì: scorciatoie globali |
| 05-18 | Nome del pannello nell'elenco scorciatoie | sì | `HotkeyBinding.cs:75`, `:88` | no |
| 05-19 | Supervisore Beada | no | `BPT:115` | no |
| 05-20 | Supervisore Turing | no | `TPT:140` | no |
| 05-21 | Scelta del driver per modello | no | `TPT:38` | no |
| 05-22 | Elenco dei non supportati | no | `TPT:19` | no |
| 05-23 | Riconnessione automatica | sì | `BPT:135`, `TPT:160` | no |
| 05-24 | Arresto a sospensione, riavvio a ripresa | sì | `App.xaml.cs:415` | sì: `SystemEvents` |
| 05-25 | Arresto a fine sessione | no | `App.xaml.cs:400` | sì: evento WPF |
| 05-26 | Database modelli Beada | no | `BeadaPanelModelDatabase.cs:11` | no |
| 05-27 | Database modelli Turing | no | `TPMD:12` | no |
| 05-28 | Messaggi StatusLink | no | `StatusLinkMessage.cs:20` | no |
| 05-29 | Messaggi PanelLink | no | `PanelLinkMessage.cs:26` | no |
| 05-30 | Testo del formato | no | `PanelLinkMessage.cs:53` | no |
| 05-31 | Somma di controllo | no | `PanelLinkMessage.cs:65` | no |
| 05-32 | Lettura della risposta GetPanelInfo | no | `BeadaPanelParser.cs:14` | no |
| 05-33 | Interrogazione con memoria di 2 s | no | `BeadaPanelHelper.cs:38` | sì: WinUSB |
| 05-34 | Riconoscimento del pannello Beada salvato | no | `BeadaPanelDevice.cs:59` | formato PnP |
| 05-35 | Avvio Beada (reset, luce, inizio) | no | `BPDT:174` | sì: WinUSB |
| 05-36 | Flusso fotogrammi Beada | sì | `BPDT:202` | sì: WinUSB |
| 05-37 | Chiusura Beada (luce 0, nero, fine) | sì | `BPDT:293` | sì: WinUSB |
| 05-38 | Curva di luminosità della versione 1 | sì | `BPDT:180` | no |
| 05-39 | Riconoscimento Turing USB | no | `TUDT:66`, `TuringPanelDevice.cs:81` | formato PnP |
| 05-40 | Pacchetto Turing cifrato | no | `DLL-LCD PrepareCommandHeader`, `TD:127` | no |
| 05-41 | Scambio comando, dati, risposta | no | `DLL-LCD RequestResponse` | sì: WinUSB |
| 05-42 | Handshake Turing USB | no | `TUDT:127` | sì: WinUSB |
| 05-43 | Flusso JPEG Turing USB | sì | `TUDT:166` | sì: WinUSB |
| 05-44 | Spegnimento Turing USB | sì | `TUDT:266` | sì: WinUSB |
| 05-45 | Apertura e handshake seriale C/E | no | `DLL-TSL RevisionC/E.Open` | porta COM |
| 05-46 | Driver Rev A | sì | `DLL-TSL RevisionA`, `L:RevisionA.cs` | porta COM |
| 05-47 | Driver Rev B (non raggiungibile) | no | `DLL-TSL RevisionB`, `L:RevisionB.cs` | porta COM |
| 05-48 | Blocchi da 250 byte | no | `L:RevisionC.cs:155` | no |
| 05-49 | Fotogramma intero C/E | sì | `L:RevisionC.cs:297`, `L:RevisionE.cs:316` | porta COM |
| 05-50 | Aggiornamento parziale C/E | sì | `L:RevisionC.cs:336`, `L:RevisionE.cs:354` | porta COM |
| 05-51 | Ciclo seriale | sì | `TST:100` | porta COM |
| 05-52 | Settori cambiati e unione | no | `SKBitmapComparison.cs:9`, `:168` | no |
| 05-53 | Adattamento e rotazione | sì | `SKBitmapExtensions.cs:9` | no |
| 05-54 | Conversioni RGB565 LE/BE, BGR888, BGRA | no | `L:ScreenBuffer*.cs` | no |
| 05-55 | Contatore FPS e ritmo | sì | `FpsCounter.cs:33` | no |
| 05-56 | Migrazione modelli da 1.3.0 | no | `ConfigModel.cs:1015` | no |
| 05-57 | Spostamento Lian Li fuori dai Turing | no | `ConfigModel.cs:739` | no |
| 05-58 | Finestra memoria Turing (**pulsante disattivato**) | no | `TuringDeviceWindowViewModel.cs:23` | WPF, WinUSB |
| 05-59 | Spazio disponibile | no | `TD:664` | WinUSB |
| 05-60 | Elenco file | no | `TD:489` | WinUSB |
| 05-61 | Conversione MP4 → H.264 | no | `TD:727` | `ffmpeg.exe` |
| 05-62 | Caricamento file | no | `TD:788` | WinUSB |
| 05-63 | Riproduzione e arresto | no | `TD:953`, `:1090` | WinUSB |
| 05-64 | Cancellazione file | no | `TD:1114` | WinUSB |
| 05-65 | Salvataggio impostazioni sul pannello | no | `TD:254` | WinUSB |
| 05-66 | Riavvio del pannello | no | `TD:227` | WinUSB |
| 05-67 | Pulizia schermo con PNG | no | `TD:274`, `:1251` | WinUSB |

Totale: 67. Le voci 05-58…05-67 non sono raggiungibili dall'utente nella versione Windows attuale; 05-47 non lo è affatto.

## 5. Cosa cambia nel port Linux

| Tema | Soluzione | Riferimento |
|---|---|---|
| Accesso USB | LibUsbDotNet 2.2.75 su libusb, stesso pacchetto; permessi via udev | `L:packaging/infopanel-udev.rules:11-41` |
| `SetConfiguration` | solo se la configurazione attiva è diversa: su Linux ripeterla azzera gli endpoint e il Beada non rispondeva più | `L:src/InfoPanel.Devices/UsbConfiguration.cs:10-41` |
| Beada muto | prima di chiedere si svuotano fino a 4 pacchetti da `0x82` (50 ms l'uno); `0x81` si svuota allo stesso modo **solo se** da `0x82` non è uscita una risposta valida (`:79`); una risposta valida trovata in coda è tenuta di riserva se la domanda o la lettura falliscono (`:89-115`); la risposta si accetta da `0x82` (1000 ms) o da `0x81` (500 ms); buffer da 512. Il commento parla di firmware 7.x che invia da solo un pacchetto di stato su `0x81` | `L:…/BeadaPanelHelper.cs:65-150` |
| Driver Turing USB | niente `LcdDriver`: un adattatore usa `TuringDevice` | `L:…/TuringPanelUsbDeviceTask.cs:28-57` |
| Driver del kernel | distacco automatico, poi reset degli endpoint | `L:…/TuringDevice.cs:157-180` |
| Identificativi | mancano le proprietà PnP: si usa il percorso; se l'identificativo salvato non c'è si prende il primo VID/PID uguale e si aggiorna | `L:…/TuringPanelUsbDeviceTask.cs:128-166` |
| Porte seriali | sysfs (`/sys/bus/usb-serial/devices`, `/sys/class/tty/ttyACM*`) al posto di WMI | `L:…/TuringPanelHelper.cs:87-155` |
| Porta che cambia numero | cercata per VID/PID a ogni avvio, preferendo quella salvata se ancora valida | `L:…/TuringPanelHelper.cs:251-294` |
| 5" addormentato | si presenta come 1a86:ca21; si apre con RTS/CTS solo se non c'è già un 1d6b:0106 o 0121 | `L:…/TuringPanelHelper.cs:303-310`, `:344-348` |
| 10,2"/11,3" | se è presente 1a86:ca11, il 0525:a4a7 diventa `REV_13INCH_USB` | `L:…/TuringPanelHelper.cs:171-207` |
| Rotazione iniziale | 90° per i pannelli più alti che larghi, solo alla scoperta | `L:…/TuringPanelHelper.cs:57-60` |
| Fotogrammi | bitmap condivisa fra consumatori, nuova produzione almeno ogni 1000 ms. Contenuto invariato → **Beada e Turing USB** rispediscono l'ultimo pacchetto pronto (`ResendCachedOnSkip`, `L:…/BeadaPanelDeviceTask.cs:36`, `L:…/TuringPanelUsbDeviceTask.cs:74`); il **seriale** no: salta il giro (`L:…/TuringPanelSerialTask.cs:94`). Motivo dichiarato: alcuni firmware considerano fermo un flusso lento | `L:src/InfoPanel.Rendering/Drawing/SharedFrameConsumer.cs:27-63` |
| FPS | per singolo pannello anche su Beada e seriali | `L:src/InfoPanel.Core/Models/BeadaPanelDevice.cs:44` |
| Arresto | i supervisori aspettano i pannelli; ogni arresto ha 5 s di tolleranza | `L:…/BeadaPanelTask.cs:40-44`, `L:src/InfoPanel.Core/Utils/BackgroundTask.cs:16`, `:66` |
| Interfaccia | `UiThread.Post` al posto del Dispatcher | `L:src/InfoPanel.Core/Models/TuringPanelDevice.cs:117` |

`TuringDevice` di Linux e Windows divergono nei comandi di memoria. Linux: `PlayFile` pulisce lo schermo, mette luminosità 100, invia 111 e 112, poi 110 o 113; `StopPlay` invia 111 e 114; `PlayImage` usa 98; `UploadFile` non controlla `risposta[8]`; l'unità dello spazio è etichettata male. La versione Windows è più recente nella parte memoria (cita le osservazioni sul programma TURZX) e va preferita. `ResetUsbDevice` di Linux (`:87`) è definita ma non chiamata.

**Da non copiare dal port Linux**: l'adattatore del Turing USB ignora l'esito dell'invio e restituisce sempre vero (`L:…/TuringPanelUsbDeviceTask.cs:49-53`), mentre `SendJpegBytes` segnala l'errore con `false`. Un pannello staccato non farebbe quindi terminare il ciclo. Su Windows `DrawJpeg` falso chiude il lavoro (`TUDT:228-233`): è il comportamento giusto.

`LinuxHidRawFeature` e `Ms9132PanelProbe` non riguardano questa zona (Jonsbo, VMAX).

## 6. Indicazioni per il Rust

### Moduli proposti

```
panels/
  common/   frame_slot.rs   posto unico "ultimo fotogramma"
            fps.rs          contatore e calcolo del ritmo (puro)
            supervisor.rs   avvio, arresto con attesa, riavvio
            fit.rs          adattamento e rotazione
            sectors.rs      settori cambiati e unione
            transport.rs    trait BulkTransport / SerialTransport / Clock
  beada/    model.rs  status_link.rs  panel_link.rs  info.rs  driver.rs
  turing/   model.rs  matching.rs
    usb/    packet.rs (DES)  device.rs  driver.rs  storage.rs (facoltativo)
    serial/ rev_a.rs  chunker.rs  rev_ce.rs  pixels.rs  driver.rs
  discovery/ windows.rs  linux.rs
```

Tipi utili:

- `BeadaModel` e `TuringModel` con `serde`/XML sul nome esatto dell'enum C#. Un valore sconosciuto nel file va **conservato come testo**, non scartato: C# lo tiene in una stringa.
- `trait BulkTransport { write(ep, &[u8], Duration); read(ep, &mut [u8], Duration); flush_in(ep) }` e una versione finta che registra tutto: è la base dei test sui byte.
- `trait Clock` per il campo ora dei comandi Turing, altrimenti i vettori di §3.4 non sono riproducibili.
- `struct RevParams { hello_prefix, bpp_partial, start_cmd, resend_rule }`: C ed E sono lo stesso driver con quattro differenze.

### Crate candidati

| Uso | Crate | Stato |
|---|---|---|
| USB bulk | `nusb` | controllato nella documentazione: apertura, `claim_interface`, `transfer_blocking` con timeout, `instance_id()`, `location_paths()`, `driver()` su Windows. **Da verificare**: comportamento con i driver installati dai produttori |
| Porte seriali | `serialport` | controllato nella documentazione: `available_ports` con VID/PID, `dtr_on_open`, `write_request_to_send`, `clear`. **Da verificare**: su Windows non risulta il `PNPDeviceID` completo |
| `PNPDeviceID`, `LocationInformation` | `windows` (SetupAPI o CfgMgr32) oppure `wmi` | da verificare |
| DES-CBC | `des` + `cbc` (RustCrypto) | da verificare |
| JPEG | quello di Skia se si usa `skia-safe`, altrimenti `turbojpeg` o `jpeg-encoder` | dipende dalla scelta del motore grafico |

### Trappole di traduzione

1. **`Model.Equals(enum)` è sempre falso** (§3.2). Correggerlo cambia comportamento: meglio tradurre la regola effettiva.
2. `EndsWith` in C# usa la cultura corrente ed è sensibile alle maiuscole; in Rust usare il confronto diretto.
3. Conversioni a byte: C# tronca. In Rust `as u8` da virgola mobile **satura**; con valori 0–100 il risultato coincide, ma `Brightness` nel file non è limitato: con 300 C# scrive 44 (intero troncato), `300i32 as u8` pure, una conversione da virgola mobile no. Meglio limitare a 0–100 in lettura.
4. `TargetFrameRate` globale a 0 manda in errore il disegno Beada e il ciclo seriale (§3.9): proteggere con `max(1, …)`, come già fa il Turing USB.
5. Il campo ora della DLL è **locale**, quello di `TuringDevice` è UTC. Tenere quello locale, che è il percorso in uso.
6. DES senza riempimento su 504 byte: non aggiungere PKCS7, altrimenti i byte 504–509 non sono zero.
7. Nel JPEG Turing comando e dati sono **due** trasferimenti. Unirli non è provato.
8. Nelle scritture seriali su Windows provare a raggruppare i blocchi (stessi byte): è ciò che fa Linux per la velocità; il flusso non cambia.
9. `ReadResponse(1024)` aspetta il timeout se arrivano meno byte. Conservare la regola, ma registrare quanti byte arrivano e in quanto tempo.
10. Non usare la cancellazione brusca: la sequenza di uscita (luce 0, nero, fine) deve sempre poter terminare. Thread dedicati con timeout sono più prevedibili di futures annullabili.
11. `ArrayPool.Rent` in C# può restituire buffer più grandi. In Rust usare le lunghezze esatte.
12. Il conteggio dei parziali (`renderCount`) torna a 0 solo dopo un fotogramma **intero**; sul 2,1" Windows cresce per sempre.
13. Il confronto dei settori lavora sui byte premoltiplicati, l'invio sui colori non premoltiplicati (§3.9). Con sfondo opaco non c'è differenza.

### Scelte suggerite

- Copiare i byte di Windows, ma **prendere da Linux**: attesa della sequenza di uscita, riavvio se il disegno fallisce, svuotamento iniziale del Beada, ricerca della porta per VID/PID, risveglio di 1a86:ca21.
- Beada e Turing USB: rispedire l'ultimo fotogramma se nulla è cambiato, non smettere di inviare. Il seriale invece, su Windows come su Linux, non scrive nulla se nulla è cambiato.
- Rimandare la parte memoria (05-58…05-67): l'utente oggi non può usarla. I byte sono comunque documentati.

### Stima

| Parte | Righe |
|---|---|
| Comuni (ritmo, supervisore, adattamento, settori, trait) | 700 |
| Beada (protocollo, modelli, driver) | 550 |
| Turing USB (pacchetti, driver) | 450 |
| Turing seriale A + C/E | 650 |
| Ricerca e riconoscimento Windows | 350 |
| Test | 800 |
| **Totale** | **3.500** |
| In più, se servono: memoria Turing 400, Rev B 150, ricerca Linux 200 | 750 |

L'interfaccia grafica non è compresa.

## 7. Come provarlo senza hardware

### Dati già presenti

- `L:tests/InfoPanel.App.Tests/TuringSerialPortTests.cs`: 6 casi su scelta e risveglio delle porte, traducibili direttamente.
- `L:tests/InfoPanel.App.Tests/FpsCounterTests.cs`: accesso concorrente al contatore (difetto realmente capitato).
- `L:tests/InfoPanel.Core.Tests/TestData/settings.xml:3-4`, `:30-31`: solo liste **vuote** per queste famiglie.
- Nessuna cattura USB, nessuna risposta reale di pannello, nessun test sui byte di Beada o Turing in nessuno dei due repo.

### Test sui byte (tutti possibili su Linux)

1. StatusLink e PanelLink: i messaggi e le somme di §3.2.
2. Risposta GetPanelInfo: l'esempio sintetico di §3.2; poi nome sbagliato, tipo sbagliato, codice 1 e codice 5 (→ nessun pannello), serie con caratteri non ammessi (→ vuota), risposta corta riempita di zeri.
3. Turing USB: i 17 vettori di §3.4 con orologio finto.
4. Trasporto finto Turing USB: ordine svuota → comando → dati → lettura; risposta di 511 byte = errore; errore sulla prima scrittura = nessuna seconda.
5. Rev A: vettori di §3.6, compreso l'angolo `x=319, y=479`.
6. Blocchi: 0, 1, 248, 249, 250, 498, 499 byte; ogni blocco lungo 250, ultimo byte = riempimento.
7. Rev C/E: totali di §3.7, vettori parziali, `needReSend:0`, `needReSend:1`, risposta vuota (C fallisce, E riesce).
8. Apertura C/E: `chs_5inch…\0`, `chs_88inch…\0`, `chs_21inch…\0` con Rev E (accettato), risposta estranea.
9. 2,1" seriale: 480×480 produce 36 tessere e nessun comando `c8`.
10. Settori: nessun cambiamento, un pixel, due settori vicini, ad angolo, dimensioni non multiple, tutto cambiato oltre il limite.
11. Sequenze intere con trasporto finto e tempo simulato: avvio, cambio di luminosità, errore a metà, arresto; verificare che la sequenza di uscita parta **sempre**, anche se l'arresto arriva nell'attesa di 1000 ms dopo il reset (caso che Windows non copre, §3.2 passo 8).
12. Ritmo: `max(int(FrameTime*0.9), 1000/fps)` per Beada, `max(FrameTime, 1000/fps)` per Turing USB.
13. Lettura e riscrittura XML dei due tipi di dispositivo, compresi modello sconosciuto e migrazione `< 131`.

Un confronto indipendente si può fare a richiesta con una porta seriale virtuale e un emulatore in Rust che ricostruisce l'immagine dai byte: prova che driver ed emulatore sono coerenti, **non** che il pannello vero li accetti.

### Prova dall'amico su Windows

Sapere **prima** quale pannello possiede: decide quale dei tre driver provare. Utile un'opzione che scriva in un file i primi byte di ogni comando, le risposte complete e i tempi. Con il programma C# attuale e lo stesso pannello, una cattura USB darebbe il confronto definitivo.

## 8. Dubbi e punti non chiari

1. **Lunghezza delle risposte Rev C/E**: il codice aspetta 1024 byte o un secondo. `PANELS.md:81-82` dichiara circa 10 FPS parziali, quindi probabilmente arrivano davvero 1024 byte; non è verificabile dal codice.
2. **Risposta hello del 2,1"**: `chs_21inch` è una supposizione; il codice Windows accetta qualsiasi `chs_`. Su Linux quel modello sembra non poter partire.
3. **Rev A senza DTR/RTS**: letto nella DLL Windows. Linux li accende. Non è chiaro se il pannello li richieda.
4. **`BGR16` contro `RGB16`**: con gli stessi byte Skia `Rgb565` il programma dichiara nomi diversi secondo `Platform`. Va copiato così com'è; il motivo non è spiegato.
5. **`Platform`**: significato dei valori 1 e 2 ignoto.
6. **Firmware Beada 7.x** che scrive su `0x81`: la nota è del port Linux; non è detto se accada anche con WinUSB su Windows, dove lo svuotamento non c'è.
7. **BeadaPanel 6P** è citato in `PANELS.md:62` ma non esiste nel database; `Model7` (codice 1) esiste nell'enum ma non nel database.
8. **Trasferimenti multipli di 512 byte**: nessun pacchetto di lunghezza zero nel codice. Le librerie possono comportarsi in modo diverso: da controllare con `nusb`.
9. **Driver Windows**: il programma richiede che i pannelli siano accessibili via WinUSB; da dove arrivi il driver non risulta nei file letti.
10. **Testo di `LocationInformation`**: il codice conta sulla parte prima del punto, ma nei file non ci sono esempi del valore reale.
11. **Campioni JPEG e dimensione massima**: Skia usa i suoi valori predefiniti; il codice non dice se i pannelli accettino altri sottocampionamenti o abbiano un limite.
12. **Comando 13 (orientamento)** e **comandi 98, 112, 114**: presenti nella DLL o nel port Linux, mai usati dal ciclo Windows; effetto reale ignoto.
13. **Risposta del comando 99**: perché lo si ripeta fino a 20 volte non è spiegato; potrebbe rileggere la stessa risposta.
14. **Ordine degli elementi XML** dei due dispositivi: dipende dal codice generato; va fissato con la zona impostazioni su un file vero.
15. La guida dice FPS 1–30 (`docs/USER_GUIDE.md:530`), l'interfaccia permette 1–60.
16. Il CIL delle DLL è stato letto con le costanti brevi in parte omesse dallo strumento; i punti decisivi (chiave, riempimento DES, prefissi, timeout, regole `needReSend`) sono stati controllati sui byte grezzi, il resto per coincidenza di struttura col sorgente Linux. (Ampliato nella verifica: vedi §9.)
17. **`ReadFlush` di LibUsbDotNet**: quanti byte legge e con quale timeout dipende dalla libreria, che non è nel repo. In Rust va scelto un criterio proprio (il port usa 5 letture da 512 byte a 100 ms nel suo metodo pubblico `ReadFlush`, `TD:439-471`, che però non è quello usato dagli scambi).
18. **Dati del database Beada sospetti**: `Model7C` è 800×480 ma 62×110 mm (`BeadaPanelModelDatabase.cs:26`), le stesse misure fisiche del 5S verticale (`:22`). `PANELS.md:60` dà il 5S come 854×480, il database 480×854. I millimetri compaiono solo nel testo di registro; la risoluzione invece decide il fotogramma se `Platform` è 1 o 2.
19. **Pannelli 5" addormentati su Windows** (1a86:ca21): il codice Windows non li gestisce; non è detto se sul PC dell'amico si presentino così.

## 9. Verifica

Verifica avversa svolta riaprendo i sorgenti Windows e Linux della zona e le tre DLL. Le DLL sono state lette con `rea` e guardando i byte grezzi del CIL.

**Conteggio** (approssimato: una riga di tabella o una frase con un dato = una affermazione): circa **500 ricontrollate, 7 sbagliate o imprecise**, tutte corrette sul posto.

### Correzioni

1. §3.2 passo 8: la sequenza di uscita Beada era data come «sempre» eseguita. Parte solo dopo l'avvio del ciclo; un annullamento nell'attesa di 1000 ms la salta.
2. §3.4, risposta al comando 100: l'avviso scatta se **sia** il byte 1 **sia** il byte 8 sono diversi da 200, non per un solo byte di stato.
3. §3.3: i PID Lian Li sono quattro valori esatti, non l'intervallo `a0xx`.
4. §5 e §6, fotogramma invariato su Linux: la rispedizione vale per Beada e Turing USB, non per il seriale.
5. §5, svuotamento Beada: `0x81` viene svuotato solo se `0x82` non ha già dato una risposta valida.
6. §2.2: «il lavoro termina al primo errore» non valeva per gli errori di disegno nei driver USB né per gli esiti ignorati; contraddiceva §3.11.
7. §2.1: «Advanced» è un riquadro a comparsa, non una finestra.

### Lacune colmate

- Profilo mancante e contenuto invariato: nessun invio, quindi nessun rilevamento del distacco (§2.2).
- `ErrorMessage` impostato ma non mostrato; nome Beada «Device not detected»; ritmo di aggiornamento dell'interfaccia (§2.1, §3.2).
- Finestra memoria legata al solo `1cbe:0088`; estensioni accettate, percorso di `ffmpeg`, doppio comando 111 (§2.1, §3.4).
- Ricerca Beada: casi saltati e interrogazione di tutti i pannelli (§3.2).
- Risposta letta per ogni comando, chiusura di `ScreenDevice`, tolleranza diversa di Linux sulle risposte corte (§3.4).
- Turing USB: ramo «Sync failed», luce a 0 anche dopo handshake fallito, attese non interrompibili (§3.4).
- Seriale: limite della lettura hello, porta lasciata aperta dopo hello fallito, tessere per rettangolo unito, `TargetFrameRate` 0, rami di errore (§3.7, §3.9).
- Blocco comune fra le due ricerche Turing e assenza del filtro `IsUsbDevice` (§3.10).
- Supervisori: attesa senza limite, avvio in serie, doppio errore all'arresto, differenze Linux (§3.11).
- Difetto del port Linux: esito di `SendJpegBytes` ignorato (§5).

### Controlli eseguiti e saltati

- **Eseguiti**: lettura per intero di tutti i file `.cs` Windows del perimetro, delle librerie seriali Linux e delle differenze fra Windows e Linux; CIL di `ScreenDevice` per intero; costanti, prefissi, timeout, regole `needReSend`, formule e ordine dei valori di `ScreenOrientation` sui byte di `DLL-TSL` e `DLL-LCD`; rifatte a mano le somme di controllo StatusLink e PanelLink, le lunghezze dei messaggi, i conti sui blocchi da 250 e i vettori della Rev A.
- **Saltati**: gli esiti DES e tutti gli SHA-256 marcati **[calc]** (§3.4, §3.7, PNG vuoto, chiave) non sono stati ricalcolati: gli strumenti ammessi erano di sola lettura. Sono stati controllati gli ingressi in chiaro, le lunghezze e una coerenza interna (i due vettori di luminosità hanno in comune il primo blocco cifrato, come deve essere). **Il primo test Rust deve confrontarli con una libreria DES indipendente**: se non tornano, valgono l'algoritmo e i byte in chiaro, non il valore cifrato scritto qui.
- **Saltati**: le affermazioni sui crate Rust di §6 (`nusb`, `serialport`) e la stima delle righe.

### Dubbi che il codice non scioglie

Quelli di §8. I più importanti per il primo collaudo: comportamento di `ReadFlush` (17), pacchetti di lunghezza zero (8), DTR/RTS sulla Rev A (3), lunghezza reale delle risposte Rev C/E (1), testo di `LocationInformation` (10).
