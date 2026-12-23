# 06 — Pannelli USB: Thermalright (Trofeo, Elite, Wonder Vision) e Thermaltake

Convenzioni sui riferimenti:

- Percorsi Windows relativi a `/home/step325/Projects/infopanelrust/InfoPanel/`; con prefisso `L:` relativi a `/home/step325/Projects/infopanelrust/.reference/InfoPanel-linux/`.
- `TDT` = `Services/ThermalrightPanelDeviceTask.cs`, `TPT` = `Services/ThermalrightPanelTask.cs`, `HID` = `ThermalrightPanel/HidPanelDevice.cs`, `SCSI` = `ThermalrightPanel/ScsiPanelDevice.cs`, `HLP` = `ThermalrightPanel/ThermalrightPanelHelper.cs`, `DB` = `ThermalrightPanel/ThermalrightPanelModelDatabase.cs`, `DEV` = `Models/ThermalrightPanelDevice.cs`, `INFO` = `ThermalrightPanel/ThermalrightPanelModelInfo.cs`.
- `TTH` = `ThermaltakePanel/ThermaltakeHidDevice.cs`, `TTD` = `Services/ThermaltakePanelDeviceTask.cs`, `TTS` = `Services/ThermaltakePanelTask.cs`, `TTP` = `ThermaltakePanel/ThermaltakePanelHelper.cs`, `TTB` = `ThermaltakePanel/ThermaltakePanelModelDatabase.cs`, `TTM` = `Models/ThermaltakePanelDevice.cs`.
- `LTDT` = `L:src/InfoPanel.Devices.Thermalright/ThermalrightPanelDeviceTask.cs`, `LHLP` = `L:src/InfoPanel.Devices.Thermalright/ThermalrightPanelHelper.cs`, `LTTH` = `L:src/InfoPanel.Devices.Thermaltake/ThermaltakeHidDevice.cs`.
- «LE» = byte meno significativo per primo, «BE» = più significativo per primo. I numeri fra parentesi quadre `[n]` sono posizioni nel pacchetto, da 0.
- **[calc]** = valore ricavato a mano applicando l'algoritmo letto nel codice. Non viene da un pannello vero.
- **[fuori codice]** = conoscenza generale non presente nei sorgenti: da verificare.
- «TRCC» è il programma ufficiale Thermalright, citato nei commenti come origine del protocollo.

## 1. Perimetro

### Windows (letti per intero)

| File | Righe |
|---|---|
| `Services/ThermalrightPanelDeviceTask.cs` | 2058 |
| `Services/ThermalrightPanelTask.cs` | 168 |
| `Services/ThermaltakePanelDeviceTask.cs` | 252 |
| `Services/ThermaltakePanelTask.cs` | 123 |
| `ThermalrightPanel/HidPanelDevice.cs` | 272 |
| `ThermalrightPanel/ScsiPanelDevice.cs` | 450 |
| `ThermalrightPanel/ThermalrightPanelHelper.cs` | 507 |
| `ThermalrightPanel/ThermalrightPanelModel.cs` | 126 |
| `ThermalrightPanel/ThermalrightPanelModelDatabase.cs` | 1157 |
| `ThermalrightPanel/ThermalrightPanelModelInfo.cs` | 55 |
| `ThermaltakePanel/ThermaltakeHidDevice.cs` | 284 |
| `ThermaltakePanel/ThermaltakePanelHelper.cs` | 109 |
| `ThermaltakePanel/ThermaltakePanelModel.cs` | 9 |
| `ThermaltakePanel/ThermaltakePanelModelDatabase.cs` | 47 |
| `ThermaltakePanel/ThermaltakePanelModelInfo.cs` | 12 |
| `Models/ThermalrightPanelDevice.cs` | 261 |
| `Models/ThermaltakePanelDevice.cs` | 151 |
| `Services/BackgroundTask.cs` | 90 |
| `Utils/FpsCounter.cs` | 61 |
| `Lib/LcdDriver.TrofeoVision.dll` | 7168 byte (letto il CIL) |

Letti solo nelle parti pertinenti: `Views/Pages/UsbPanelsPage.xaml.cs` (495-710), `Views/Pages/UsbPanelsPage.xaml` (861-1500, solo collegamenti e limiti dei controlli), `Extensions/SKBitmapExtensions.cs` (1-86), `Services/PanelDrawTask.cs`, `App.xaml.cs` (400-500), `Models/ConfigModel.cs` (490-518), `Services/GlobalHotkeyService.cs` (285-310), `InfoPanel.csproj`, `Resources/app.manifest`, le otto maschere in `Resources/Overlays/`.

`PANELS.md` (189 righe) non descrive i protocolli Thermalright. Nomina solo «Thermaltake / ASRock LCD» fra i tipi da abilitare (`PANELS.md:144`) e il marchio Thermaltake fra i rimarchiati JL (`PANELS.md:95`), che sono un altro protocollo (lo stesso vale per `PANELS.md:106`). Le voci utili sono in `README.md:30`, `:37` e `docs/USER_GUIDE.md:506-513`, `:665`.

### Linux

| File | Righe | Come |
|---|---|---|
| `L:src/InfoPanel.Devices.Thermalright/ThermalrightPanelDeviceTask.cs` | 2187 | confronto riga per riga con Windows |
| `L:src/InfoPanel.Devices.Thermalright/ThermalrightPanelHelper.cs` | 604 | intero |
| `L:src/InfoPanel.Devices.Thermalright/ScsiPanelDevice.cs` | 175 | intero |
| `L:src/InfoPanel.Devices.Thermalright/HidPanelDevice.cs` | 272 | identico a Windows |
| `L:src/InfoPanel.Devices.Thermalright/ThermalrightPanelTask.cs` | 171 | confronto |
| `L:src/InfoPanel.Devices.Thermalright/Resources/Overlays/*.png` | 8 file | byte identici a Windows |
| `L:src/InfoPanel.Devices.Thermaltake/ThermaltakeHidDevice.cs` | 338 | intero |
| `L:src/InfoPanel.Devices.Thermaltake/ThermaltakePanelDeviceTask.cs` | 272 | confronto |
| `L:src/InfoPanel.Devices.Thermaltake/ThermaltakePanelHelper.cs`, `ThermaltakePanelTask.cs` | 109, 123 | confronto (differenze minime) |
| `L:src/InfoPanel.Core/ThermalrightPanel/*.cs` | 126, 1157, 55 | confronto: cambiano solo i trattini nei commenti |
| `L:src/InfoPanel.Core/ThermaltakePanel/*.cs` | 9, 58, 12 | confronto: un modello in più |
| `L:src/InfoPanel.Core/Models/Therm*Device.cs` | 257, 147 | confronto |
| `L:src/InfoPanel.Platform/Scsi.cs`, `L:src/InfoPanel.Platform.Linux/SgIoScsiTransport.cs` | 46, 217 | interi |
| `L:src/InfoPanel.Rendering/Drawing/SharedFrameConsumer.cs`, `FramePacer.cs`, `L:src/InfoPanel.Rendering/Imaging/JpegEncoder.cs`, `L:src/InfoPanel.Devices/UsbConfiguration.cs` | 110, 41, 280, 43 | interi |
| `L:tests/InfoPanel.App.Tests/{FpsCounterTests,FramePacerTests,JpegEncoderTests}.cs` | 53, 94, 226 | interi |
| `L:docs/PORTING-NOTES.md` (1-60), `L:packaging/infopanel-udev.rules`, `L:README.md` (185-335) | | parti |

### La DLL `LcdDriver.TrofeoVision.dll`: è codice morto

Il progetto la referenzia (`InfoPanel.csproj:109-111`), ma **nessun file `.cs` la usa**: l'unico `using LcdDriver.*` è quello di `LcdDriver.TuringSmartScreen` (`Services/TuringPanelUsbDeviceTask.cs:4`) e il tipo `ScreenDevice` compare solo lì (`:119`). In Rust si ignora.

Contiene una sola classe, `ScreenDevice` (`VendorId` 0x0416, `ProductId` 0x5302), con `DrawJpeg` e `SendImageData`. Dal CIL (offset file 0x250-0x424) risulta lo stesso protocollo di `HID`: report da 513 byte con primo byte 0, magic `DA DB DC DD` (dati a 0x1340), `[4]=0x02`, 1280 a `[8]`, 480 a `[10]`, tipo compressione a `[12]` (2 = JPEG), lunghezza a `[16]`, 492 byte di dati nel primo pacchetto e 512 nei successivi, `WriteTimeout` 5000. È una **conferma indipendente** del formato del fotogramma Trofeo 6,86". Non ha handshake.

## 2. Cosa fa

### Dal punto di vista di chi usa il programma

1. Nella pagina «USB Panels» accende la famiglia «Thermalright Displays» o «Thermaltake / ASRock LCD» (`UsbPanelsPage.xaml:878`, `:891`, `:1221`, `:1234`). Sono due interruttori separati, spenti in partenza (`Models/Settings.cs:92`, `:102`).
2. Preme «Discover Devices». Il programma interroga le porte e aggiunge i pannelli trovati, con il primo profilo già assegnato e **disabilitati** (`UsbPanelsPage.xaml.cs:514-520`, `DEV:43`).
3. Se un Thermalright bulk ha il driver sbagliato compare l'avviso «Wrong USB Driver… Use Zadig to install WinUSB driver.» per 10 secondi (`UsbPanelsPage.xaml.cs:546-556`).
4. Per ogni pannello sceglie profilo, rotazione, attivazione; sotto «Advanced» luminosità, FPS e qualità JPEG. I Vision 360 hanno in più la maschera che copre il foro della telecamera, i Trofeo 9,16" il «Flicker Fix».
5. Vede stato, FPS, millisecondi per fotogramma, messaggio d'errore; il suggerimento sul nome mostra `DeviceInfo` (`UsbPanelsPage.xaml:934`).
6. Un pannello scollegato riparte da solo quando torna, se la sua identità è rimasta la stessa.

| Controllo | Limiti | Riferimento |
|---|---|---|
| Luminosità | 0-100, passo 1, predefinito 100 | `UsbPanelsPage.xaml:1029-1031`, `:1369-1371`; `DEV:52`, `TTM:48` |
| FPS | 1-30, passo 1, predefinito 15 | `UsbPanelsPage.xaml:1055-1057`, `:1395-1397`; `DEV:55`, `TTM:51` |
| Qualità JPEG | 50-100, passo 5; predefinito **95** Thermalright, **85** Thermaltake | `UsbPanelsPage.xaml:1082-1084`, `:1421-1423`; `DEV:58`, `TTM:54` |

I limiti stanno solo nell'interfaccia: il file XML può contenere valori fuori intervallo.

### Dal punto di vista di chi scrive il programma

- Un **supervisore** per famiglia ogni secondo avvia i pannelli abilitati che non girano e ferma gli altri (`TPT:115-166`, `TTS:88-121`).
- Un **task per pannello** sceglie il trasporto (WinUSB bulk, HID, SCSI), fa l'handshake, riconosce il modello dalla risposta, poi entra in un ciclo comune.
- Il ciclo ha **due lavoratori**: uno disegna e codifica, l'altro spedisce. In mezzo c'è un solo posto: un fotogramma nuovo sostituisce quello non ancora spedito (`TDT:1890-1989`, `TTD:100-179`).
- La luminosità è **solo software** per tutte e due le famiglie: si scurisce l'immagine. Il comando hardware Thermaltake esiste ma nessuno lo chiama (`TTH:105`, unico risultato della ricerca).

Combinazioni effettive:

| Protocollo | Trasporto | VID:PID | Immagine |
|---|---|---|---|
| ChiZhu (`12 34 56 78`) | WinUSB bulk | 87AD:70DB | JPEG o RGB565 BE |
| Trofeo (`DA DB DC DD`) | HID, con passaggio al bulk se disponibile | 0416:5302 | JPEG, RGB565 LE o BE |
| TrofeoBulk LY (`02 FF`) | WinUSB bulk | 0416:5408 | JPEG, obiettivo ≤ 230.000 byte (non garantito, §3.6) |
| TrofeoBulk LY1 (`02 FF`) | WinUSB bulk | 0416:5409 | JPEG, obiettivo ≤ 230.000 byte (non garantito, §3.6) |
| Ali (`F5`) | WinUSB bulk | 0416:5406 | RGB565 LE |
| SCSI (`F5` nel CDB) | SCSI pass-through | riconosciuto dal nome `USBLCD` | RGB565 BE |
| Thermaltake/ASRock (testo `POST`) | HID | 264A:2347, 26CE:0A10 | JPEG |

## 3. Dettaglio tecnico

### 3.1 Costanti USB

`DB:8-32`: Thermalright 0x87AD:0x70DB; Trofeo 0x0416 con 0x5302 (HID), 0x5408 (LY), 0x5409 (LY1), 0x5406 (Ali); alternativo 0x0418 con 0x5303 e 0x5304; SCSI 0x87CD:0x70DB, 0x0416:0x5406, 0x0402:0x3922. `SupportedDevices` elenca le dieci coppie, con 0416:5406 **due volte** (Ali e SCSI) (`DB:62-74`).

Tre conseguenze, tutte presenti anche su Linux (`LHLP:37-55`):

1. **Ali non viene mai cercato.** `ScanDevices` scarta dal giro WinUSB ogni coppia che abbia almeno un modello SCSI (`HLP:36-42`); 0416:5406 ne ha uno (`WinbondScsi`, `DB:552-565`). Il protocollo Ali è quindi raggiungibile solo con un file di impostazioni già compilato.
2. **0418:5303 e 0418:5304 non funzionano.** Nessun modello li dichiara, quindi non sono considerati HID (`HLP:46-51`) e vengono cercati come WinUSB con la sonda ChiZhu. L'intenzione dell'autore era un'altra: il commento dice «same HID protocol as 0x0416», con report da 64 byte per 5303 e da 512 per 5304 (`DB:18-21`). Se anche apparissero, il modello sarebbe `Unknown` e il task userebbe 87AD:70DB (`TDT:562-563`).
3. **I pannelli SCSI non sono distinti per VID/PID**: si prende sempre il primo modello SCSI, `EliteVisionScsi` (`HLP:180-181`).

### 3.2 Tabella dei modelli Thermalright

Tutti i 69 elementi di `DB:88-921`, **nell'ordine del dizionario**: le ricerche restituiscono il primo che corrisponde, quindi l'ordine va conservato. «Resa» è la dimensione spedita; dove non indicato, nativa = resa.

| # | Modello (valore XML) | Nome mostrato | Resa | Protocollo | Pixel | Riconoscimento | DB |
|---|---|---|---|---|---|---|---|
| 1 | `PeerlessVision360` | Grand / Hydro / Hyper / Peerless Vision 240/360 | 480×480 | ChiZhu | JPEG | `SSCRM-V1` | 90 |
| 2 | `WonderVision360` | Wonder Vision 360 6.67" | 1600×720 (nativa 2400×1080) | ChiZhu | JPEG | `SSCRM-V3`, SUB 0x01 | 102 |
| 3 | `WonderVision360V2` | Wonder Vision 360 6.67" v2 | 1600×720 (2400×1080) | ChiZhu | JPEG | `SSCRM-V3`, SUB 0x20 | 118 |
| 4 | `RainbowVision360` | Rainbow Vision 360 6.67" | 1600×720 (2400×1080) | ChiZhu | JPEG | `SSCRM-V3`, SUB 0x02 | 131 |
| 5 | `LevitaVision360` | Levita Vision 360 6.67" | 1600×720 (2400×1080) | ChiZhu | JPEG | `SSCRM-V3`, SUB 0x03 | 144 |
| 6 | `TLM10Vision` | TL-M10 Vision | 1920×462 | ChiZhu | JPEG | `SSCRM-V4` | 157 |
| 7 | `TrofeoVision` | Trofeo Vision 6.86" | 1280×480 | Trofeo HID | JPEG | PM 0x80 | 169 |
| 8 | `FrozenWarframe` | Frozen Warframe SE | 240×320 | Trofeo HID | RGB565 LE | PM 0x3A, sub 0x00 | 184 |
| 9 | `FrozenWarframeLM26` | LM26 | 240×320 | Trofeo HID | RGB565 LE | PM 0x3A, sub ≠ 0 | 201 |
| 10 | `TrofeoVision916` | Trofeo Vision 9.16" | 1920×480 | LY | JPEG | 0416:5408, `[20]`=0x01 o altro | 217 |
| 11 | `TrofeoVision916V2` | Trofeo Vision 9.16" v2 | 1920×480 | LY, VID/PID = 0 | JPEG | `[20]`=0x02/0x03 o altezza ≠ 480 | 233 |
| 12 | `TrofeoVision113` | Trofeo Vision 11.3" | 1920×400 | LY, VID/PID = 0 | JPEG | `[20]`=0x05 | 250 |
| 13 | `TrofeoVision320` | Trofeo Vision 320x320 | 320×320 | Trofeo HID | RGB565 **BE** | PM 0x20 | 262 |
| 14 | `TrofeoVision1600x720` | Trofeo Vision 1600x720 | 1600×720 | Trofeo HID | JPEG | PM 0x40 | 278 |
| 15 | `TrofeoVision960x540` | Trofeo Vision 960x540 | 960×540 | Trofeo HID | JPEG | PM 0x0A | 293 |
| 16 | `TrofeoVision800x480` | Trofeo Vision 800x480 | 800×480 | Trofeo HID | JPEG | PM 0x0C | 308 |
| 17 | `AssassinSpirit120Vision` | Assassin Spirit 120 Vision 1.54" | 240×240 | Trofeo HID | RGB565 LE | PM 0x24 | 323 |
| 18 | `AS120Vision` | Frozen Warframe | 320×320 | Trofeo HID | JPEG | PM 0x32 | 340 |
| 19 | `AS120VisionB` | Frozen Warframe | 240×320 | Trofeo HID | RGB565 LE | PM 0x33 | 356 |
| 20 | `BA120Vision` | BA120 Vision 2.4" | 240×320 | Trofeo HID | RGB565 LE | PM 0x34 | 372 |
| 21 | `BA120VisionB` | LF20 | 320×320 | Trofeo HID | JPEG | PM 0x35 | 389 |
| 22 | `FrozenWarframePro` | Frozen Warframe Pro | 320×320 | Trofeo HID | JPEG | PM 0x64 | 405 |
| 23 | `EliteVisionHid` | Elite Vision | 320×320 | Trofeo HID | JPEG | PM 0x65 | 421 |
| 24 | `FrozenWarframe49` | Frozen Warframe | 240×320 | Trofeo HID | RGB565 LE | PM 0x31 | 437 |
| 25 | `LC5` | LC5 | 360×360 | Trofeo HID | JPEG | PM 0x36 | 454 |
| 26 | `EliteVision1920` | Elite Vision 9.16" | 1920×462 | Trofeo HID | JPEG | PM 0x41 | 470 |
| 27 | `ChiZhuVision320x320` | ChiZhu Vision 320x320 | 320×320 | ChiZhu | RGB565 BE | PM 0x20 | 485 |
| 28 | `EliteVision360` | Thermalright 320x320 (SPISCRM-V2) | 320×320 | ChiZhu | RGB565 BE | `SPISCRM-V2`, SUB 0x20 | 504 |
| 29 | `EliteVisionScsi` | Elite Vision 360 2.73" | 320×320 (rilevata) | SCSI | RGB565 BE | 0402:3922 | 520 |
| 30 | `ThermalrightScsi` | Thermalright LCD (SCSI) | 320×320 (rilevata) | SCSI | RGB565 BE | 87CD:70DB | 537 |
| 31 | `WinbondScsi` | Thermalright AIO LCD (SCSI) | 320×320 (rilevata) | SCSI | RGB565 BE | 0416:5406 | 552 |
| 32 | `TrofeoVision916LY1` | Trofeo Vision 9.16" (LY1) | 1920×480 | LY1 | JPEG | 0416:5409 | 568 |
| 33 | `AliVision320x240` | ALi Vision 320x240 | 320×240 | Ali | RGB565 LE | tipo 54 | 584 |
| 34 | `AliVision320x320` | ALi Vision 320x320 | 320×320 | Ali | RGB565 LE | tipo diverso da 54 | 599 |
| 35 | `CoreVision` | Core Vision | 480×480 | ChiZhu | JPEG | PM 3 | 621 |
| 36 | `HyperVision` | Hyper Vision | 480×480 | ChiZhu | JPEG | PM 4, SUB 1 | 629 |
| 37 | `RP130Vision` | RP130 Vision | 480×480 | ChiZhu | JPEG | PM 4, SUB 2 | 637 |
| 38 | `LM16SE` | LM16 SE | 480×480 | ChiZhu | JPEG | PM 4, SUB 3 | 645 |
| 39 | `LF10V` | LF10V | 480×480 | ChiZhu | JPEG | PM 4, SUB 4 | 653 |
| 40 | `LM19SE` | LM19 SE | 480×480 | ChiZhu | JPEG | PM 4, SUB 5 | 661 |
| 41 | `PhantomSpirit120Vision` | Phantom Spirit 120 Vision EVO | 480×480 | ChiZhu | JPEG | PM 4, SUB 0x2E | 669 |
| 42 | `GrandVisionBulk` | Grand Vision | 480×480 | ChiZhu | JPEG | PM 129 | 677 |
| 43 | `MjolnirVision` | Mjolnir Vision | 320×240 | ChiZhu | JPEG | PM 5 | 687 |
| 44 | `FrozenWarframeUltra` | Frozen Warframe Ultra | 480×480 | ChiZhu | JPEG | PM 6, SUB 1 | 695 |
| 45 | `FrozenVisionV2` | Frozen Vision V2 | 480×480 | ChiZhu | JPEG | PM 6, altri SUB | 703 |
| 46 | `StreamVision` | Stream Vision | 640×480 | ChiZhu | JPEG | PM 7/14, SUB ≠ 2 | 711 |
| 47 | `MjolnirVisionPro` | Mjolnir Vision Pro | 640×480 | ChiZhu | JPEG | PM 7/14, SUB 2 | 719 |
| 48 | `LC2JD` | LC2JD | 854×480 | ChiZhu | JPEG | PM 9, SUB < 5 | 729 |
| 49 | `LF19` | LF19 | 854×480 | ChiZhu | JPEG | PM 9 SUB ≥ 5; PM 11 SUB ≠ 6 | 737 |
| 50 | `LD8` | LD8 | 854×480 | ChiZhu | JPEG | PM 11, SUB 6 | 745 |
| 51 | `LC3` | LC3 | 960×540 | ChiZhu | JPEG | PM 10, altri SUB | 755 |
| 52 | `LF16` | LF16 | 960×540 | ChiZhu | JPEG | PM 10, SUB 5 | 763 |
| 53 | `LF18` | LF18 | 960×540 | ChiZhu | JPEG | PM 10, SUB 6 | 771 |
| 54 | `LD6` | LD6 | 960×540 | ChiZhu | JPEG | PM 10, SUB 7 | 779 |
| 55 | `CZ2` | CZ2 | 960×540 | ChiZhu | JPEG | PM 16 | 787 |
| 56 | `LF17` | LF17 | 800×480 | ChiZhu | JPEG | PM 12 | 797 |
| 57 | `PC1` | PC1 | 960×320 | ChiZhu | JPEG | PM 13; PM 17 SUB ≠ 2 | 807 |
| 58 | `LC9` | LC9 | 960×320 | ChiZhu | JPEG | PM 17, SUB 2 | 815 |
| 59 | `LC7` | LC7 | 640×172 | ChiZhu | JPEG | PM 15, SUB 1 | 825 |
| 60 | `LC8` | LC8 | 640×172 | ChiZhu | JPEG | PM 15, SUB ≠ 1 | 833 |
| 61 | `LM24` | LM24 | 1280×480 | ChiZhu | JPEG | PM 68 | 843 |
| 62 | `LM24B` | LM24 | 1280×480 | ChiZhu | JPEG | PM 128 | 851 |
| 63 | `LM22` | LM22 | 1600×720 | ChiZhu | JPEG | PM 1 SUB 48; PM 63/64 SUB 1 | 861 |
| 64 | `LM27` | LM27 | 1600×720 | ChiZhu | JPEG | PM 63/64, SUB 2 | 869 |
| 65 | `LM30` | LM30 | 1600×720 | ChiZhu | JPEG | PM 63/64, SUB 3 | 877 |
| 66 | `LF14` | LF14 | 1920×462 | ChiZhu | JPEG | PM 1 SUB 49; PM 65/66 SUB 1-2 | 887 |
| 67 | `LD7` | LD7 | 1920×462 | ChiZhu | JPEG | PM 65 SUB 3/5; PM 66 SUB 3/4 | 895 |
| 68 | `LD10` | LD10 | 1920×462 | ChiZhu | JPEG | PM 65, SUB 4 | 903 |
| 69 | `LD9` | LD9 | 1920×440 | ChiZhu | JPEG | PM 69, SUB 2 | 913 |

Identificatori non visibili in tabella: **tutti** i modelli Trofeo HID dichiarano `BP21940` (`DB:36`, `:173` e seguenti), quindi l'identificatore non li distingue; il n. 27, i modelli dal n. 35 in poi e quelli LY, LY1, Ali e SCSI hanno l'identificatore vuoto. `SubByte` è dichiarato solo per i n. 2-5 (`SSCRM-V3`), 8 e 28.

La tabella PM+SUB è `DB:1052-1155`. Le combinazioni non elencate (per esempio PM 1 SUB 0, PM 4 SUB 6, PM 63 SUB 4, PM 69 SUB 1) danno «nessuno».

Valori usati per i campi non dichiarati: trasporto WinUSB, protocollo ChiZhu, pixel JPEG, VID/PID 0, identificatore vuoto, `PmByte` e `SubByte` assenti (`INFO:39-51`). `Unknown` è nell'enum ma non nella tabella. `TrofeoVision686` è un **alias** di `TrofeoVision` (`ThermalrightPanelModel.cs:124`): in lettura XML va accettato.

Funzioni di ricerca:

- `GetModelByVidPid` (`DB:923-936`): il modello solo se è **unico** per la coppia. Risponde per 5408, 5409 e per le coppie SCSI 0402:3922 e 87CD:70DB; «nessuno» per 87AD:70DB, 5302 e 5406.
- `GetModelByPM(pm, sub)` (`DB:971-991`), byte HID: prima PM + `SubByte` uguali, poi PM con `SubByte` assente.
- `GetResolutionFromPM` (`DB:942-964`): riserva con la sola risoluzione. Per PM 0x33 dà 320×320, ma non viene mai usata perché la ricerca precedente trova 240×320.
- `GetModelByIdentifierAndSub` (`DB:1016-1024`) e `GetModelByIdentifier` (`DB:1031-1045`): confronto esatto, sensibile alle maiuscole.
- `GetResolutionFromScsiPollByte` (`DB:997-1008`): 0x24→240×240, 0x32 e 0x33→320×240, 0x64 e 0x65→320×320.

### 3.3 Ricerca dei pannelli (`ScanDevices`, `HLP:25-211`)

**WinUSB.** Per ogni coppia non SCSI e non HID scorre `UsbDevice.AllDevices`. Richiede `DeviceID` e `LocationInformation`, altrimenti salta il dispositivo (`HLP:69-73`). Poi:

1. `CheckDriverService` (`HLP:218-254`): dal percorso `\\?\usb#vid_…&pid_…#seriale#{guid}` ricava `HKLM\SYSTEM\CurrentControlSet\Enum\USB\{VID&PID}\{seriale}` e legge `Service`. Vuoto, illeggibile o `WinUSB` = a posto; altro = nome del driver sbagliato, e la sonda si salta.
2. Se la coppia è ambigua (87AD:70DB) sonda ChiZhu (`HLP:295-382`).
3. Se è 0416:5408 sonda TrofeoBulk (`HLP:423-493`): init da 2048 byte, risposta da almeno 21 byte, decide `[20]`: 0x05→11,3"; 0x02-0x03→9,16" v2; altro→v1.

Le sonde hanno 5000 ms totali, 3000 per scrittura e 3000 per lettura (`HLP:264`, `:341`, `:349`, `:393`, `:464`, `:472`).

Esiti particolari delle sonde:

- La sonda ChiZhu vuole almeno 12 byte di risposta (`HLP:350`). Se fallisce, se il pannello è in avvio (`A1 A2 A3 A4`, `HLP:357-363`) o se il driver è sbagliato, il pannello viene aggiunto lo stesso con `Model = Unknown` (`HLP:111`). Per 87AD:70DB funziona comunque: senza `ModelInfo` il task usa WinUSB, ChiZhu, 87AD:70DB e 480×480, poi riconosce il modello alla risposta (`TDT:409-410`, `:562-563`). `Unknown` è quindi un valore che può comparire nel file XML.
- Se fallisce la sonda TrofeoBulk resta il modello v1 (`HLP:94-95`).
- Allo scadere dei 5000 ms la ricerca prosegue, ma il lavoro della sonda **non viene interrotto**: il token è controllato solo all'inizio (`HLP:270`, `:297`, `:425`). Scrittura e lettura possono durare fino a 6000 ms e tengono aperto il dispositivo.

Tre differenze fra sonda e collegamento vero:

- la sonda ChiZhu prova **prima PM+SUB** e poi l'identificatore, il collegamento il contrario. Un Wonder Vision v2 (PM 7, SUB 0x20) viene quindi aggiunto come Stream Vision e corretto al primo avvio (`HLP:371-381`, `TDT:773-800`);
- la sonda legge solo 8 caratteri di identificatore (`HLP:379`): `SPISCRM-V2` diventa `SPISCRM-` e non corrisponde a nulla. Il pannello è comunque preso da PM 0x20;
- le sonde usano l'**ultimo** endpoint trovato per direzione, il collegamento il **primo** (`HLP:315-328`, `TDT:638-647`).

Per 0416:5408 c'è una quarta differenza: la sonda riconosce la v2 da `[20]` = 0x02/0x03 (`HLP:486`), il collegamento solo dall'altezza dichiarata diversa da 480 (`TDT:1093`). `[20]` = 0x05 vale per entrambi.

**HID** (`HLP:126-168`). Tiene solo le interfacce con report di uscita ≥ 513 byte. Nessuna sonda: il modello iniziale è il primo della tabella con quel VID/PID, cioè `TrofeoVision`. `DeviceId` è sintetico, `HID\VID_0416&PID_5302`; `DeviceLocation` è il percorso HID completo.

**SCSI** (`SCSI:138-174`). Apre `\\.\PhysicalDrive0`…`15` in lettura e scrittura condivise e interroga il descrittore (`IOCTL_STORAGE_QUERY_PROPERTY` 0x2D1400, `SCSI:37`, risposta 1024 byte). Tiene chi ha `USBLCD` nel nome del produttore, senza distinguere maiuscole. `DeviceId` = `SCSI\{produttore}_{prodotto}`, `DeviceLocation` = `\\.\PhysicalDriveN`. Serve l'amministratore; il programma lo richiede già (`Resources/app.manifest:10`).

**Thermaltake** (`TTP:29-81`). Coppie 264A:2347 e 26CE:0A10 (`TTB:8-18`), report di uscita ≥ 1025 (`TTP:24`). Il percorso si divide su `#`: `DeviceId` = `parti[1]\parti[2]`, `DeviceLocation` = `parti[2]` (`TTP:83-107`).

**Abbinamento con i salvati.** `IsMatching` (`DEV:129-173`), in ordine: id+posizione+modello; id+porta+modello; id+porta; id+posizione; solo id, ma non se l'id inizia con `HID\`. «Porta» è il testo di `DeviceLocation` prima del primo punto (`DEV:40`). Conseguenze:

- per SCSI la porta è sempre `\\`, quindi due pannelli con lo stesso id si fondono in uno;
- per HID la porta è in pratica tutto il percorso: cambiando presa USB si crea un pannello nuovo;
- Thermaltake ha le stesse regole senza l'ultima (`TTM:76-94`).

Se il pannello esiste già si aggiorna **solo la posizione**, non il modello (`UsbPanelsPage.xaml.cs:530-543`).

### 3.4 Scelta del percorso e apertura WinUSB

`DoWorkAsync` (`TDT:405-419`): attesa 300 ms, poi SCSI, HID o WinUSB secondo il modello.

`DoWorkWinUsbAsync` (`TDT:558-694`):

1. VID/PID dal modello; se sono 0 (9,16" v2 e 11,3") li legge dal `DeviceId` con `VID_([0-9A-Fa-f]{4})&PID_([0-9A-Fa-f]{4})` (`:567-575`).
2. Cerca il dispositivo con lo stesso `DeviceID`, senza distinguere maiuscole (`:426-446`).
3. Se non c'è o non si apre: messaggio, attesa **10.000 ms** (`:48`), fine.
4. `SetConfiguration(1)` e `ClaimInterface(0)` solo se l'oggetto è `IUsbDevice`. Con WinUSB non lo è e i passi si saltano (`:606-615`; confermato da `L:src/InfoPanel.Devices/UsbConfiguration.cs:12-16`).
5. Prende il primo endpoint OUT e il primo IN (`:620-650`); in mancanza EP 0x01 e 0x81.
6. Passa al protocollo (`:658-679`).

Endpoint indicati dai commenti, utili come riscontro ma mai imposti dal codice di collegamento:

| Protocollo | OUT | IN | Riferimento |
|---|---|---|---|
| LY 0416:5408 | 0x09 | 0x81 | `HLP:439-441` (qui 0x09 è anche il valore di riserva della sonda) |
| LY1 0416:5409 | 0x02 | 0x81 («EP1 IN») | `TDT:1269` |
| Ali 0416:5406 | 0x02 | 0x81 («EP1 IN») | `TDT:1463` |
| Trofeo 0416:5302, canale bulk | 0x02 | non usato | `TDT:1768-1769` |
| ChiZhu 87AD:70DB | non indicato | non indicato | riserva 0x01/0x81, `TDT:620-621` |

`DoWinUsbTrofeoProtocol` (`TDT:883-954`) è **irraggiungibile**: tutti i modelli con protocollo `Trofeo` hanno trasporto HID (§3.2). La sua funzione di invio, invece, serve al §3.7.

### 3.5 Protocollo ChiZhu (87AD:70DB)

**Init**, 64 byte (`TDT:82-97`), scrittura con limite 5000 ms:

```
[0..4)   12 34 56 78
[4..56)  zeri
[56..60) 01 00 00 00
[60..64) 00 00 00 00
```

**Risposta** fino a 1024 byte, limite 5000 ms (`TDT:707`, `:729`):

| Posizione | Significato | Riferimento |
|---|---|---|
| `[4..8)` = `A1 A2 A3 A4` | pannello in avvio | `TDT:732-738` |
| `[4..20)` | identificatore ASCII, si tolgono gli zeri finali | `TDT:764-771` |
| `[17]` = 0x10 | seriale presente in `[21..37)`, esadecimale maiuscolo | `TDT:823-828` |
| `[20]` | flag | `TDT:831` |
| `[24]` | PM | `TDT:750` |
| `[28]` | SUB | `TDT:751` |
| `[32]`, `[36]`, `[40]` | disp1, disp2, disp3 (solo mostrati) | `TDT:832-834` |

- In avvio: fino a 5 tentativi, 3000 ms fra l'uno e l'altro (`TDT:708-741`). Al quinto prosegue comunque.
- Scrittura fallita: errore «Init command failed: …» e fine (`:721-726`).
- Nessuna risposta: prosegue con la dimensione corrente (`:842-846`).
- Riconoscimento in tre passi (`:773-820`): identificatore+SUB; poi PM+SUB; poi solo identificatore. Il primo passo **azzera** il modello precedente se non trova nulla. Lunghezze minime: identificatore 12 byte, PM 25, SUB 29 (`:750-751`, `:764`). Con meno di 29 byte il primo e il secondo passo si saltano e resta il modello salvato; solo se era `Unknown` interviene il terzo passo.
- **Modello ignoto dopo i tre passi**: `_detectedModel` è nullo, quindi si spedisce **JPEG** con comando 2 (`:111-112`, `:138`) alla dimensione del modello salvato (480×480 se era `Unknown`), e il nome diventa «Thermalright Panel (LxA)» (`:1879-1881`). Lo stesso accade se il pannello risponde ancora `A1 A2 A3 A4` al quinto tentativo con almeno 29 byte: quei byte vengono letti come identificatore. Un pannello RGB565 riceverebbe allora un JPEG.
- **Trappola del numero di serie**: la zona dell'identificatore `[4..20)` contiene anche `[17]`, il byte che vale 0x10 quando c'è il seriale. Il codice toglie solo gli zeri **finali** (`:768-769`), quindi con `[17]` = 0x10 la stringa diventa `SSCRM-V3`, zeri, 0x10 e non corrisponde più a nulla: falliscono il primo e il terzo passo e decide solo PM+SUB. Un Wonder v2 (PM 7, SUB 0x20) col seriale diventerebbe Stream Vision 640×480. Linux ha lo stesso codice. In Rust tagliare al **primo** zero. Non è noto se esistano pannelli che mandano insieme i due dati (§8).
- Testo mostrato: `PM=0x.. SUB=0x.. Flags=0x.. Disp=../../..` (`:840`).
- Attesa di 100 ms, poi il ciclo (`:849`).

**Intestazione del fotogramma**, 64 byte (`TDT:103-134`):

| Posizione | Valore |
|---|---|
| `[0..4)` | `12 34 56 78` |
| `[4..8)` | comando LE: 2 = JPEG, 3 = RGB565 |
| `[8..12)`, `[12..16)` | larghezza, altezza LE |
| `[16..56)` | zeri |
| `[56..60)` | sempre 2, anche per RGB565 |
| `[60..64)` | lunghezza dei dati LE |

Intestazione e dati vanno in **un'unica scrittura**, limite 500 ms. Se il totale è multiplo di 512 segue un pacchetto di lunghezza zero. Poi 15 ms di pausa. Nessuna conferma dal pannello (`TDT:851-876`). Nessun limite alla dimensione del JPEG: `_maxJpegSize` resta 0 (`TDT:54`).

Esempi **[calc]**:

```
480×480 JPEG, 1000 byte → 1064 byte, nessun pacchetto vuoto
12 34 56 78 02 00 00 00 E0 01 00 00 E0 01 00 00 [40 zeri] 02 00 00 00 E8 03 00 00

1600×720 JPEG, 448 byte → 512 byte + pacchetto vuoto
12 34 56 78 02 00 00 00 40 06 00 00 D0 02 00 00 [40 zeri] 02 00 00 00 C0 01 00 00

320×320 RGB565, 204800 byte → 204864 byte, nessun pacchetto vuoto
12 34 56 78 03 00 00 00 40 01 00 00 40 01 00 00 [40 zeri] 02 00 00 00 00 20 03 00
```

### 3.6 Protocollo Trofeo su HID (0416:5302)

Ogni pacchetto è da **512 byte**, preceduto dal numero di report 0x00: 513 byte scritti (`HID:250-260`). Limiti di scrittura e lettura 5000 ms (`HID:53-54`).

L'apertura prova i dispositivi con quel VID/PID e tiene **il primo che si apre** (`HID:30-68`). Non guarda `DeviceLocation` né la lunghezza del report: con due pannelli uguali, o con più interfacce, può aprire quello sbagliato.

**Init** (`HID:73-95`): `DA DB DC DD`, zeri, `[12]=0x01`, zeri fino a 512.

Sequenza (`TDT:1613-1648`): fino a 3 tentativi, 500 ms fra i tentativi; ogni volta 50 ms di attesa, invio, 200 ms, lettura. Dopo tre fallimenti «HID init failed after 3 attempts» e fine.

**Risposta**, posizioni dopo aver tolto il numero di report (`HID:107-117`):

| Posizione | Significato | Riferimento |
|---|---|---|
| `[0..4)` | `DA DB DC DD`; se diverso solo avviso | `TDT:1653-1657` |
| `[4]` | sub | `TDT:1671` |
| `[5]` | PM | `TDT:1670` |
| `[12]` | 0x01 atteso; se diverso solo avviso | `TDT:1658-1662` |
| `[15]` = 0x10 | seriale in `[19..35)` | `TDT:1730-1735` |
| `[20..28)` | identificatore, si tolgono i caratteri sotto lo spazio | `TDT:1704-1711` |

Riconoscimento: PM+sub, poi sola risoluzione dal PM. L'identificatore serve solo se il modello è ancora ignoto, cosa che non accade: il costruttore lo ha già preso dal salvato (`TDT:70-75`). Effetto: con un PM sconosciuto restano dimensione e formato pixel del modello salvato. Anche la riserva «sola risoluzione» non scatta mai: ogni PM che elenca ha già un modello con `SubByte` assente (`DB:942-964`, `:985-989`).

Lunghezze minime della risposta (senza numero di report): 6 byte per PM e sub, 28 per l'identificatore, 35 per il seriale (`TDT:1666`, `:1704`, `:1730`). Una risposta più corta di 6 byte non è un errore: si prosegue col modello salvato. Una scrittura di init fallita conta come tentativo (`TDT:1627-1631`). Dopo il riconoscimento 100 ms di attesa (`TDT:1740`).

**Fotogramma** (`HID:137-245`):

| Posizione | Valore |
|---|---|
| `[0..4)` | `DA DB DC DD` |
| `[4]` | 0x02 |
| `[6]` | 0x00 JPEG, 0x01 RGB565 |
| `[8..10)`, `[10..12)` | larghezza, altezza LE16 |
| `[12]` | 0x02 |
| `[16..20)` | lunghezza dati LE32 |
| `[20..512)` | primi 492 byte di dati |

I pacchetti seguenti portano 512 byte grezzi, l'ultimo riempito di zeri. Per RGB565 la pausa è di 1 ms ogni 32 pacchetti (`HID:231-235`). Dopo ogni fotogramma: 20 ms per RGB565, 1 ms per JPEG (`TDT:1852`). Nessuna conferma dal pannello.

I commenti di `INFO:31-32` dicono che in RGB565 altezza e larghezza sono scambiate: **il codice non le scambia** (`HID:209-211`).

Esempi **[calc]** (senza il byte 0x00 iniziale):

```
Init:  DA DB DC DD 00 00 00 00 00 00 00 00 01 [499 zeri]

1280×480 JPEG, 1000 byte → 2 pacchetti (492 + 508 dati, 4 zeri finali)
DA DB DC DD 02 00 00 00 00 05 E0 01 02 00 00 00 E8 03 00 00 …

240×320 RGB565, 153600 byte → 301 pacchetti, 9 pause da 1 ms
DA DB DC DD 02 00 01 00 F0 00 40 01 02 00 00 00 00 58 02 00 …
```

#### Il limite che evita il blocco

`_maxJpegSize = 400.000` byte per i JPEG Trofeo, sia via HID sia via bulk (`TDT:1817-1827`). Il commento spiega la causa: TRCC non spedisce mai JPEG ≥ 450.000 byte; oltre il limite del buffer il Trofeo 6,86" mostra un fotogramma e poi resta nero finché non lo si ricollega (segnalazione #139).

L'algoritmo (`TDT:201-218`):

```
q = qualità scelta
codifica(q)
se limite > 0 e dimensione > limite:
    per q = q-5; q >= 50 e dimensione > limite; q -= 5:
        codifica(q)
```

**Non è una garanzia.** Se a qualità 50 il JPEG è ancora troppo grande viene spedito lo stesso, e se l'utente ha scelto 50 non si riprova affatto. In Rust conviene non spedire mai sopra il limite (§6).

### 3.7 Passaggio dal canale HID al bulk

Dopo l'init HID il programma cerca un'interfaccia WinUSB sullo stesso 0416:5302, senza confrontare l'id (`TDT:1742-1811`). Se la trova, spedisce i fotogrammi su quel canale. L'endpoint è il primo OUT dell'**ultima** interfaccia che ne ha uno, perché il `break` esce solo dal ciclo più interno (`TDT:1770-1784`); 0x02 se non ce n'è nessuno. Riportano all'HID solo gli errori **di apertura** (`TDT:1795-1804`): un errore di scrittura durante l'invio dei fotogrammi chiude il task come ogni altro errore di invio, e al riavvio il programma ritenta il bulk. Il canale HID resta aperto per tutto il tempo.

Il formato è quello del §3.6 **senza** il byte 0x00 iniziale: 512 byte per scrittura, limite 500 ms (`TDT:1213-1265`). Pausa di 1 ms dopo ogni fotogramma, **anche per RGB565** (`TDT:1837`), senza le pause ogni 32 pacchetti.

### 3.8 TrofeoBulk LY (0416:5408)

**Init** (`TDT:963-1011`): 50 ms di attesa, poi 2048 byte: `02 FF 00 00 00 00 00 00 01` e zeri. Scrittura (5000 ms) e lettura (512 byte, 10.000 ms) partono insieme; controllo dopo 200 ms. **Non** si azzerano gli endpoint: il commento dice che su alcune unità provoca sfarfallio permanente (`TDT:972-974`).

Solo la scrittura fallita è un errore («TrofeoBulk init failed», `TDT:1005-1010`). Se manca la risposta si registra un avviso e si prosegue con la dimensione del modello salvato (`TDT:1060-1063`). `[22]` viene solo registrato (`TDT:1021-1025`). Prima del ciclo altri 100 ms (`TDT:1121`).

**Risposta**:

| Posizione | Significato | Riferimento |
|---|---|---|
| `[0]`,`[1]`,`[8]` | attesi `03`, `FF`, `01`; se diversi solo avviso | `TDT:1028-1035` |
| `[16..20)` | seriale | `TDT:1038-1043` |
| `[20]` | variante | `TDT:1070` |
| `[24..28)`, `[28..32)` | larghezza, altezza LE32, accettate fra 1 e 4096 | `TDT:1046-1058` |

**Variante** (`TDT:1070-1118`), nell'ordine:

1. `[20]` = 0x05 → 11,3", 1920×400;
2. altrimenti, modello salvato 11,3" → si forza 1920×400;
3. altrimenti, altezza ≠ 480 e modello `TrofeoVision916` → v2, 1920×480 (il pannello dichiara 599, che deformerebbe);
4. altrimenti, modello salvato v2 → 1920×480.

Se l'altezza è 480 e non è l'11,3" si rende disponibile il ritaglio a **462** righe. L'utente lo attiva con «Flicker Fix»: alcune unità hanno 462 righe di memoria e le 18 in più finiscono in cima allo schermo (`TDT:1108-1118`). Si può cambiare a caldo. Il ritaglio toglie le righe in basso (`TDT:177-185`). Il fotogramma nero senza profilo **non** viene ritagliato: esce sempre a 480 righe, codificato con Skia (`TDT:228-229`, `:395-403`).

**Fotogramma** (`TDT:1136-1205`): il JPEG si divide in blocchi da 496 byte, ciascuno in un sotto-pacchetto da 512:

| Posizione | Valore |
|---|---|
| `[0]`, `[1]` | `01 FF` |
| `[2..6)` | lunghezza totale JPEG LE32 |
| `[6..8)` | byte utili in questo blocco LE16 |
| `[8]` | **0x01** |
| `[9..11)` | numero di blocchi LE16 |
| `[11..13)` | indice del blocco LE16 |
| `[13..16)` | zeri |
| `[16..512)` | dati, poi zeri |

Il numero di sotto-pacchetti si arrotonda a un multiplo di 4 aggiungendone di vuoti, ma `[9..11)` conta solo quelli veri. Si scrive a pezzi di 4096 byte, limite 1000 ms. Poi si legge la conferma (512 byte, 500 ms): basta che arrivi qualcosa. Alla **quinta** mancata conferma di fila il ciclo termina.

Limite JPEG 230.000 byte (`TDT:1129`): sono 464 blocchi, 237.568 byte, 58 scritture **[calc]**. Il codificatore è GDI+ «per imitare TRCC» (`TDT:1123-1128`, `:1995-2046`).

Esempio **[calc]**, JPEG da 1000 byte: 3 blocchi (496, 496, 8) + 1 vuoto = 2048 byte in una scrittura.

```
blocco 0: 01 FF E8 03 00 00 F0 01 01 03 00 00 00 00 00 00 …
blocco 1: 01 FF E8 03 00 00 F0 01 01 03 00 01 00 00 00 00 …
blocco 2: 01 FF E8 03 00 00 08 00 01 03 00 02 00 00 00 00 …
blocco 3: 512 zeri
```

### 3.9 TrofeoBulk LY1 (0416:5409)

Come LY, con queste differenze (`TDT:1274-1459`):

| | LY | LY1 |
|---|---|---|
| Prima dell'init | 50 ms di attesa (`:977`), nessun azzeramento | nessuna attesa; `Abort` dei due endpoint, poi `Reset` dei due (`:1283-1286`) |
| Init | 2048 byte | 512 byte, stessi primi 9 (`:1289-1292`) |
| Risposta e conferma | 512 | 511 byte (`:1280`) |
| `[8]` del fotogramma | 0x01 | **0x02** (`:1432`) |
| Arrotondamento a 4 | sì | no (`:1411`) |
| Scritture | 4096 per volta | tutto il restante, avanzando di quanto trasferito; 0 byte = errore (`:1441-1453`) |
| Varianti e ritaglio | sì | no: usa la dimensione dichiarata dal pannello |
| Codificatore | GDI+ | Skia |

Esempio **[calc]**: JPEG da 1000 byte → 1536 byte; blocco 0 `01 FF E8 03 00 00 F0 01 02 03 00 00 00 …`. JPEG da 992 byte → 2 blocchi esatti, 1024 byte.

### 3.10 Ali (0416:5406)

**Init** 1040 byte (`TDT:1477-1481`): `F5 00 01 00 BC FF B6 C8 00 00 00 00 00 04 00 00` + 1024 zeri. La lettura (1024 byte, 10.000 ms) parte 50 ms **prima** della scrittura (5000 ms).

**Risposta** (`TDT:1515-1545`): `[0]` = 54 → 320×240; qualunque altro → 320×320; `[1]` sottotipo, solo registrato; `[10..14)` seriale.

**Senza risposta** l'avviso dice «using default 320x320», ma cambia solo la lunghezza dichiarata (204.800 byte, `TDT:1508`): dimensione e modello restano quelli salvati. Con `AliVision320x240` salvato si disegnano 153.600 byte dentro un pacchetto da 204.816, e gli ultimi 51.200 sono residui della memoria riusata, mai azzerata (`TDT:1565-1573`). In Rust ricavare sempre la lunghezza dalla dimensione usata per disegnare.

**Fotogramma** (`TDT:1555-1586`): 16 byte + pixel RGB565 LE, in una scrittura da 100 ms; poi lettura di 16 byte entro 100 ms, e **un solo** errore ferma il ciclo.

```
320×320: F5 01 01 00 BC FF B6 C8 00 00 00 00 00 20 03 00 + 204800 byte
320×240: F5 01 01 00 BC FF B6 C8 00 00 00 00 00 58 02 00 + 153600 byte
```

La lunghezza è a `[12..16)`: il commento di `TDT:1555` la mette a `[8..12)`, il codice (`:1557`) no.

### 3.11 SCSI pass-through

**CDB** di 20 byte (`SCSI:248-259`): comando LE32, 8 zeri, lunghezza LE32, CRC-32 LE32 dei primi 16 byte. Il CRC (`SCSI:261-271`) ha polinomio riflesso 0xEDB88320, valore iniziale 0xFFFFFFFF e complemento finale: è il CRC-32 comune.

| Comando | Primi 16 byte | Dati |
|---|---|---|
| Interroga (0xF5) | `F5 00 00 00` 8×`00` `00 E1 00 00` | legge 57.600 byte |
| Init (0x1F5) | `F5 01 00 00` 8×`00` `00 E1 00 00` | scrive 57.600 zeri |
| Blocco *i* (0x101F5 \| i<<24) | `F5 01 01 ii` 8×`00` lunghezza | scrive il blocco |

Blocchi (`SCSI:314-345`): 57.600 byte se i pixel sono ≤ 76.800, altrimenti 65.536. **[calc]**:

- 240×240 → 57600 + 57600
- 320×240 → 57600 + 57600 + 38400 (`00 96 00 00`)
- 320×320 → 3 × 65536 (`00 00 01 00`) + 8192 (`00 20 00 00`), indici 0-3

**Sequenza** (`TDT:448-556`): apertura; fino a 5 interrogazioni (1000 ms dopo un errore, 3000 ms se `[4..8)` = `A1 A2 A3 A4`); `[0]` dà la risoluzione; se falliscono tutte prosegue con la dimensione del modello; init; ciclo. Nessuna pausa fra fotogrammi. Il nome mostrato non viene aggiornato con la risoluzione trovata. Un byte `[0]` sconosciuto non è un errore: si usa la dimensione del modello (`TDT:507-511`).

**Pericolo**: il task apre il `\\.\PhysicalDriveN` salvato in `DeviceLocation` **senza ricontrollare** che sia ancora il pannello (`TDT:453-456`, `SCSI:226-242`), poi manda anche comandi con dati in scrittura (init, blocchi). Il numero N può passare a un altro disco dopo un riavvio o un collegamento. In Rust, a ogni apertura e prima di qualunque comando, interrogare il descrittore e pretendere `USBLCD`; se non c'è, cercare di nuovo il pannello fra i dischi.

**Chiamata Windows** (`SCSI:352-439`): `DeviceIoControl` 0x4D014 con un blocco di 92 byte: struttura x64 da 56 byte, dati di errore a 60. Campi: 0 lunghezza 56; 6 lunghezza CDB; 7 = 32; 8 direzione (1 legge, 0 scrive); 12 lunghezza dati; 16 = 10 secondi; 24 puntatore ai dati; 32 = 60; 36 il CDB. I 4 byte di CRC cadono in 52-55, cioè nel riempimento finale della struttura. In errore registra `[2]&0x0F`, `[12]`, `[13]` dei dati di errore.

**Rischio da chiarire**: vengono dichiarati 20 byte di CDB in una struttura che ne prevede 16 (`SCSI:371`, `:376`). **[fuori codice]** Per quanto ne so Windows rifiuta con questa chiamata i CDB oltre 16 byte, e il trasporto USB di archiviazione ne può portare al massimo 16: il CRC potrebbe non arrivare mai al pannello, o l'intera chiamata fallire. Vedi §8.

### 3.12 Preparazione dell'immagine

Ordine, uguale in ogni protocollo JPEG (`TDT:144-230`):

1. disegno del profilo alla sua dimensione, RGBA 8888 opaco;
2. adattamento alla dimensione di resa con rotazione (`Extensions/SKBitmapExtensions.cs:9-65`): scala uniforme, centrato, filtro lineare, fasce nere; dimensioni scalate troncate a intero. L'angolo è positivo (`RotateDegrees(90/180/270)`, `:41-45`, `:76-85`), cioè in senso orario sull'immagine; la scala si calcola sulle misure già scambiate a 90 e 270 (`:67-74`). Se la misura è già giusta e non c'è rotazione usa l'originale;
3. luminosità < 100: ogni canale × `luminosità/100`, con limite 0-100 (`TDT:272-288`);
4. maschera;
5. ritaglio a 462;
6. codifica JPEG, con il ciclo del §3.6.

Per RGB565 solo 1-3 e conversione: **niente maschera né ritaglio** (`TDT:232-266`).

**RGB565** (`TDT:350-391`): per troncamento, senza retinatura.

```
hi = (r & 0xF8) | (g >> 5)
lo = ((g & 0x1C) << 3) | (b >> 3)
BE: hi, lo     LE: lo, hi
```

**[calc]** rosso (255,0,0) → BE `F8 00`, LE `00 F8`; verde → BE `07 E0`; blu → BE `00 1F`; (18,52,86) → hi 0x11, lo 0xAA.

**Senza profilo** si spedisce un fotogramma nero, creato una volta (`TDT:228-229`, `:264-265`, `:395-403`). Il JPEG nero usa la qualità scelta in quel momento e sempre Skia, senza limite di dimensione, maschera né ritaglio.

**JPEG.** Sottocampionamento 4:2:0, secondo le note Linux (`L:docs/PORTING-NOTES.md:12-17`), che lo indicano come la proprietà necessaria alla compatibilità con TRCC. I byte prodotti da codificatori diversi non coincidono.

**Maschera** (`TDT:169-175`, `:294-341`): PNG RGBA sovrapposto in (0,0). Stili `RoundedLeft` e `RoundedAll`; file `mask_rounded_{left|all}_{0|90|180|270}.png`. L'angolo è la rotazione del pannello, più 180 per il Levita. Offerta solo per i quattro Vision 360 (`DEV:85-94`), ma applicata a qualunque modello JPEG che abbia il valore salvato.

I file a 0 e 180 gradi misurano 1600×720, quelli a 90 e 270 gradi 720×1600. Il buffer però è **sempre 1600×720**, anche ruotato: con 90 e 270 la maschera copre solo una parte del bordo. Vedi §8.

### 3.13 Ciclo di disegno e invio

`TDT:1890-1989`, identico nello spirito a `TTD:100-179`:

- stato «in funzione», errore azzerato;
- **disegno**: produce, mette nel posto unico, segnala, attende `1000/max(1, FPS) − tempo impiegato` (divisione intera). FPS riletto ogni volta;
- **invio**: aspetta il segnale al massimo 100 ms, prende il fotogramma, spedisce, aggiorna le misure;
- se l'invio fallisce registra l'errore e ferma il disegno; il task finisce e il supervisore riparte;
- se **il disegno** fallisce, l'invio continua ad attendere: controlla `token` e non `renderToken` (`TDT:1955`, `TTD:147`). Il pannello resta fermo finché non lo si spegne e riaccende. Linux lo ha corretto (`LTDT:2153`);
- alla fermata si completa il fotogramma in corso: il controllo avviene fra un fotogramma e l'altro.

`FpsCounter` (`Utils/FpsCounter.cs`): FPS ricalcolati ogni 0,5 s, limitati a 1-60; tempo = media degli ultimi 60 invii. Verso l'interfaccia passa al massimo un aggiornamento al secondo, tranne stato ed errori (`DEV:178-198`).

### 3.14 Riconnessione e arresto

| Caso | Attesa prima di riprovare | Riferimento |
|---|---|---|
| Thermalright assente o non apribile | 10 s, poi il giro del supervisore (≤ 1 s) e 300 ms | `TDT:48`, `TPT:154`, `TDT:407` |
| Init SCSI fallito | 10 s | `TDT:532` |
| Init ChiZhu, LY, LY1, Ali o HID fallito; errore di invio | solo supervisore e 300 ms | `TDT:721-726`, `:1005-1010`, `:1643-1648` |
| Thermaltake assente | 1 s per i primi 3 tentativi, poi 5 s | `TTD:55-61` |
| Thermaltake, handshake fallito | 2 s | `TTD:65-72` |
| Thermaltake, errore di invio (fine del ciclo) | sempre 1 s: il contatore è stato azzerato dall'handshake riuscito e l'errore è trattenuto nel ciclo | `TTD:74-77`, `:164-168`, `:95-96` |
| Thermaltake, eccezione durante l'handshake (scrittura HID fallita) | 1 s, 5 s quando il contatore arriva a 3 | `TTD:83-96` |
| Thermaltake, modello `Unknown` | «Unknown model», riparte a ogni giro del supervisore | `TTD:31-36` |

Il contatore Thermaltake è **uno solo** per «non trovato», handshake fallito ed eccezioni. Ogni chiusura del dispositivo, anche dopo un handshake fallito, prova a mandare `{"enable":false}` e aspetta la risposta fino a 2 s (`TTD:68`, `TTH:273-282`): le attese reali sono quindi più lunghe di quelle in tabella.

Fermata per sospensione, riavvio 1 s dopo la ripresa (`App.xaml.cs:415-442`); fermata anche a fine sessione, senza attenderla (`:400-413`). All'uscita normale invece `CleanShutDown` attende la fermata di tutti i pannelli, uno dopo l'altro (`App.xaml.cs:491-501`, `:600-604`). Thermalright non manda nessun comando di chiusura; Thermaltake sì (§3.15). La fermata attende senza limite (`Services/BackgroundTask.cs:56-59`).

### 3.15 Thermaltake e ASRock

| Modello | VID:PID | Dimensione | Rif. |
|---|---|---|---|
| `ToughLiquid6Inch` «Thermaltake 6" LCD» | 264A:2347 | 1480×720 | `TTB:22-30` |
| `AsrockPhantomGaming360LCD` «ASRock Phantom Gaming 360 LCD» | 26CE:0A10 | 480×480 | `TTB:31-39` |

Pacchetti da 1024 byte più il numero di report 0x00: 1025 scritti (`TTH:262-271`). Limite di scrittura 5000 ms, di lettura 2000 (`TTH:63-64`). Anche qui si apre il primo dispositivo che corrisponde, saltando quelli con report < 1025 (`TTH:51-73`).

**Comandi di testo** (`TTH:201-240`):

```
5A 00 [len] [testo] [checksum] 5A 00, poi zeri fino a 1024
len      = (lunghezza testo + 5) mod 256
checksum = (len + somma dei byte del testo) mod 256

testo = COMANDO\r\n SeqNumber=N\r\n Date=<ms Unix>\r\n
        [ContentType=json\r\n ContentLength=n\r\n] \r\n [corpo]
```

(gli spazi sopra servono solo alla lettura). `SeqNumber` parte da 100 a ogni apertura e cresce di 1 per comando (`TTH:31`, `:206`).

Handshake (`TTH:83-100`): `POST conn 1` senza corpo; poi `POST realtimeDisplay 1` con `{"enable":true}`. Dopo ogni comando 50 ms, una lettura, e deve comparire `200` fra i caratteri stampabili (`TTH:242-257`). La lettura salta il numero di report, vale solo se arrivano più di 4 byte e **scarta** i byte fuori da 32-126, CR e LF, unendo ciò che resta (`TTH:163-193`). Chiusura: lo stesso comando con `{"enable":false}` (`TTH:146-158`, `:273-282`). Mai usato: `POST brightness 1` con `{"value":N}`.

Esempi **[calc]** con `SeqNumber` da 100 e `Date=1700000000000`:

```
conn: testo di 50 byte, len 0x37, checksum 0x8B
5A 00 37 | "POST conn 1\r\nSeqNumber=100\r\nDate=1700000000000\r\n\r\n" | 8B 5A 00

realtimeDisplay (SeqNumber=101): testo di 112 byte, len 0x75, checksum 0x64
5A 00 75 | "POST realtimeDisplay 1\r\nSeqNumber=101\r\nDate=1700000000000\r\n
ContentType=json\r\nContentLength=15\r\n\r\n{"enable":true}" | 64 5A 00
```

**Fotogramma JPEG** (`TTH:115-141`), blocchi da 1000 byte, contatori **BE**:

| Posizione | Valore |
|---|---|
| `[0..4)` | `5C 03 FD 00` |
| `[4..6)` | numero di blocchi BE16 |
| `[6..8)` | indice BE16 |
| `[8]` | 0x01 |
| `[9..24)` | zeri |
| `[24..1024)` | dati, poi zeri |

`03 FD` è fisso anche nell'ultimo blocco corto. Nessuna conferma, pausa o limite di dimensione. Esempio **[calc]**, 2500 byte: tre pacchetti, il terzo inizia con `5C 03 FD 00 00 03 00 02 01` e porta 500 byte.

Senza profilo spedisce un JPEG nero a qualità 50 (`TTD:239-250`).

### 3.16 Dati salvati

In `settings.xml`, `ThermalrightPanelDevices` e `ThermaltakePanelDevices` con gli interruttori `…MultiDeviceMode` (dettagli nel documento 02). Campi: `DeviceId`, `DeviceLocation`, `Model`, `Enabled`, `ProfileGuid`, `Rotation`, `Brightness`, `TargetFrameRate`, `JpegQuality`; solo Thermalright `DisplayMask` e `FlickerFix` (`DEV:16-64`, `TTM:15-54`). Se `Model` manca vale `WonderVision360` (`DEV:23`) o `ToughLiquid6Inch` (`TTM:22`).

| Campo | Predefinito | Valori scritti nel file |
|---|---|---|
| `DeviceId`, `DeviceLocation` | vuoto | testo |
| `Model` | vedi sopra | nome dell'enum (§3.2, §3.15), compreso `Unknown` |
| `Enabled`, `FlickerFix` | `false` | `true` / `false` |
| `ProfileGuid` | Guid vuoto | Guid |
| `Rotation` | `RotateNone` | `RotateNone`, `Rotate90FlipNone`, `Rotate180FlipNone`, `Rotate270FlipNone` (`ViewModels/UsbPanelsViewModel.cs:15-25`) |
| `DisplayMask` | `None` | `None`, `RoundedLeft`, `RoundedAll` (`INFO:3-11`) |
| `Brightness`, `TargetFrameRate`, `JpegQuality` | 100, 15, 95 (85 Thermaltake) | interi |

`Id` e `RuntimeProperties` non si salvano (`DEV:67-73`, `TTM:57-63`). I file più vecchi non hanno `DisplayMask` e `FlickerFix`: l'esempio in `L:tests/InfoPanel.Core.Tests/TestData/settings.xml:6-16` ne è privo, quindi in lettura vanno trattati come facoltativi.

Il task riscrive `Model` quando riconosce il pannello (`TDT:781`, `:796`, `:811`, `:1076`, `:1097`, `:1526`, `:1533`, `:1681`): va salvato.

## 4. Inventario delle funzioni

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| 06-01 | Interruttore famiglia Thermalright | sì | `UsbPanelsPage.xaml:891`, `ConfigModel.cs:495` | solo WPF |
| 06-02 | Interruttore famiglia Thermaltake/ASRock | sì | `UsbPanelsPage.xaml:1234`, `ConfigModel.cs:506` | solo WPF |
| 06-03 | Pulsante «Discover» Thermalright | sì | `UsbPanelsPage.xaml.cs:499` | solo WPF |
| 06-04 | Pulsante «Discover» Thermaltake | sì | `UsbPanelsPage.xaml.cs:642` | solo WPF |
| 06-05 | Ricerca WinUSB | no | `HLP:55-123` | sì: LibUsbDotNet, proprietà PnP |
| 06-06 | Ricerca HID Thermalright | no | `HLP:126-168` | HidSharp (multipiattaforma) |
| 06-07 | Ricerca SCSI | no | `SCSI:138` | sì: `CreateFile`, `IOCTL_STORAGE_QUERY_PROPERTY` |
| 06-08 | Ricerca HID Thermaltake | no | `TTP:29` | formato del percorso HID |
| 06-09 | Controllo del driver installato | no | `HLP:218` | sì: registro |
| 06-10 | Avviso «Wrong USB Driver» | sì | `UsbPanelsPage.xaml.cs:546` | sì: concetto di driver |
| 06-11 | Sonda modello ChiZhu | no | `HLP:295` | LibUsbDotNet |
| 06-12 | Sonda modello TrofeoBulk | no | `HLP:423` | LibUsbDotNet |
| 06-13 | Abbinamento ai pannelli salvati | no | `DEV:129`, `TTM:76` | no |
| 06-14 | Rimozione di un pannello Thermalright | sì | `UsbPanelsPage.xaml.cs:609` | no |
| 06-15 | Rimozione di un pannello Thermaltake | sì | `UsbPanelsPage.xaml.cs:690` | no |
| 06-16 | Attivazione del singolo pannello | sì | `UsbPanelsPage.xaml:1178`, `:1477` | no |
| 06-17 | Scelta del profilo | sì | `UsbPanelsPage.xaml:1154`, `:1453` | no |
| 06-18 | Rotazione a 4 posizioni | sì | `UsbPanelsPage.xaml:1160`, `SKBitmapExtensions.cs:9` | no |
| 06-19 | Luminosità software | sì | `TDT:272`, `TTD:220` | no |
| 06-20 | FPS per pannello | sì | `TDT:1923`, `TTD:125` | no |
| 06-21 | Qualità JPEG (nascosta se RGB565) | sì | `DEV:100`, `TTD:205` | no |
| 06-22 | Maschera del foro (Vision 360) | sì | `TDT:294`, `DEV:85` | no |
| 06-23 | Flicker Fix, ritaglio a 462 (9,16") | sì | `TDT:178`, `DEV:114` | no |
| 06-24 | Dimensioni mostrate | sì | `DEV:120-122`, `TTM:73-74` | no |
| 06-25 | Stato, FPS, tempo, errore | sì | `DEV:178`, `TTM:99` | sì: Dispatcher WPF |
| 06-26 | Nome col modello riconosciuto | sì | `TDT:1877`, `TTD:43` | no |
| 06-27 | Informazioni tecniche nel suggerimento | sì | `TDT:840`, `UsbPanelsPage.xaml:934` | no |
| 06-28 | Lettura del numero di serie | no | `TDT:823`, `:1038`, `:1340`, `:1540`, `:1730` | no |
| 06-29 | Cambio profilo da scorciatoia (solo Thermalright) | sì | `GlobalHotkeyService.cs:298` | sì: scorciatoie globali |
| 06-30 | Supervisore Thermalright | no | `TPT:115` | no |
| 06-31 | Supervisore Thermaltake | no | `TTS:88` | no |
| 06-32 | Fermata e ripresa con la sospensione | sì | `App.xaml.cs:415` | sì: eventi di alimentazione |
| 06-33 | Fermata a fine sessione | no | `App.xaml.cs:400` | sì: evento WPF |
| 06-34 | Database dei 69 modelli e ricerche | no | `DB:88-1045` | no |
| 06-35 | Tabella ChiZhu PM+SUB | no | `DB:1052` | no |
| 06-36 | Database Thermaltake/ASRock | no | `TTB:20` | no |
| 06-37 | Scelta del trasporto | no | `TDT:405` | no |
| 06-38 | Apertura WinUSB e scelta degli endpoint | no | `TDT:558` | sì: WinUSB via LibUsbDotNet |
| 06-39 | VID/PID dal `DeviceId` | no | `TDT:567` | formato PnP |
| 06-40 | ChiZhu: init e attesa avvio | no | `TDT:82`, `:710` | no |
| 06-41 | ChiZhu: riconoscimento in tre passi | no | `TDT:773` | no |
| 06-42 | ChiZhu: fotogramma e pacchetto vuoto | no | `TDT:103`, `:851` | no |
| 06-43 | Trofeo HID: apertura | no | `HID:30` | HidSharp |
| 06-44 | Trofeo HID: init con 3 tentativi | no | `TDT:1613`, `HID:73` | no |
| 06-45 | Trofeo HID: riconoscimento PM/sub | no | `TDT:1665` | no |
| 06-46 | Trofeo HID: fotogramma JPEG | no | `HID:137` | no |
| 06-47 | Trofeo HID: fotogramma RGB565 con pause | no | `HID:197` | no |
| 06-48 | Trofeo: passaggio al bulk | no | `TDT:1742` | sì: WinUSB su dispositivo composito |
| 06-49 | Trofeo: fotogramma su bulk | no | `TDT:1213` | no |
| 06-50 | Trofeo su solo WinUSB (irraggiungibile) | no | `TDT:883` | WinUSB |
| 06-51 | Limite JPEG e qualità adattiva | sì (niente blocchi) | `TDT:201`, `:1129`, `:1369`, `:1826` | no |
| 06-52 | LY: init e risposta | no | `TDT:963` | no |
| 06-53 | LY: varianti 9,16" v1/v2 e 11,3" | sì (nome) | `TDT:1070` | no |
| 06-54 | LY: fotogramma e conferma | no | `TDT:1136` | no |
| 06-55 | LY1: init | no | `TDT:1274` | azzeramento pipe WinUSB |
| 06-56 | LY1: fotogramma e conferma | no | `TDT:1400` | no |
| 06-57 | Ali: init e riconoscimento (non raggiunto dalla ricerca) | no | `TDT:1468` | no |
| 06-58 | Ali: fotogramma e conferma | no | `TDT:1562` | no |
| 06-59 | SCSI: CDB e CRC-32 | no | `SCSI:248` | no |
| 06-60 | SCSI: interrogazione, avvio, risoluzione | no | `TDT:474`, `SCSI:277` | no |
| 06-61 | SCSI: init e fotogramma a blocchi | no | `SCSI:302`, `:314` | no |
| 06-62 | SCSI: invio del comando | no | `SCSI:352` | sì: `IOCTL_SCSI_PASS_THROUGH_DIRECT` |
| 06-63 | Conversione RGB565 LE/BE | no | `TDT:350` | no |
| 06-64 | Codifica JPEG Skia | no | `TDT:196` | no |
| 06-65 | Codifica JPEG GDI+ (solo LY) | no | `TDT:1995` | sì: `System.Drawing` |
| 06-66 | Fotogramma nero senza profilo | sì | `TDT:395`, `TTD:239` | no |
| 06-67 | Ciclo disegno/invio a due lavoratori | no | `TDT:1890`, `TTD:100` | no |
| 06-68 | Misura FPS e tempo | sì | `Utils/FpsCounter.cs:9` | no |
| 06-69 | Riconnessione automatica | sì | `TPT:133`, `TTD:45` | no |
| 06-70 | Thermaltake: comandi con checksum | no | `TTH:201` | no |
| 06-71 | Thermaltake: handshake e chiusura | no | `TTH:83`, `:146` | no |
| 06-72 | Thermaltake: fotogramma JPEG | no | `TTH:115` | no |
| 06-73 | Thermaltake: luminosità hardware (mai chiamata) | no | `TTH:105` | no |

## 5. Cosa cambia nel port Linux

Tabelle dei modelli e formati sono gli stessi; le note del port dichiarano tempi e sequenze identici salvo le differenze elencate (`L:docs/PORTING-NOTES.md:3-8`).

| Tema | Windows | Linux |
|---|---|---|
| USB bulk | LibUsbDotNet su WinUSB | LibUsbDotNet su libusb; permessi con regole udev |
| Configurazione USB | saltata, l'oggetto WinUSB non la espone | si imposta solo se non è già attiva: altrimenti il kernel reimposta gli endpoint (`L:src/InfoPanel.Devices/UsbConfiguration.cs:10-16`) |
| Id del dispositivo | PnP, stabile | `usbdevB.D`, cambia a ogni collegamento: si riabbina al primo VID/PID libero e si salva (`LTDT:466-552`) |
| Due pannelli uguali | possibile conflitto | registro dei percorsi occupati (`LTDT:473-494`) |
| Varianti con VID/PID 0 | dal `DeviceId` | dal modello base 9,16" (`LTDT:686-702`) |
| Ricerca HID | nessuna sonda | sonda PM/sub, saltata se il pannello sta ricevendo; segna il modello come incerto (`LHLP:155-188`, `:399-472`) |
| Trofeo dal canale HID al bulk | sì | **mai**: l'endpoint appartiene al driver HID del kernel (`LTDT:1888-1894`) |
| Scritture LY e Trofeo bulk | 4096 o 512 byte per volta, limite 1000 o 500 ms ciascuna | una sola, stessi byte, limite 2000 ms (`LTDT:1310-1315`, `:1366-1390`); LY1 è invariato |
| Uscita da un init fallito (LY, LY1, Ali) | non aspetta la lettura in corso | la aspetta: altrimenti il programma cade (`LTDT:1136-1139`, `:1450-1451`, `:1636-1637`) |
| SCSI | `PhysicalDriveN`, SPTI | `/dev/sg0-15`, `SG_IO` 0x2285, limite 10.000 ms; controlla anche lo stato del trasporto (`L:src/InfoPanel.Platform.Linux/SgIoScsiTransport.cs:70-178`) |
| JPEG | Skia, GDI+ per LY | libturbojpeg 4:2:0, con Skia di riserva (`L:src/InfoPanel.Rendering/Imaging/JpegEncoder.cs`) |
| Immagine invariata | ridisegna sempre | Thermalright rispedisce l'ultimo pacchetto **non più spesso** di ogni max(1000/FPS, 250) ms, per non intasare il pannello; sotto circa 1 fotogramma al secondo il Trofeo torna al logo (`LTDT:130-133`, `:2099-2130`). Thermaltake lo rispedisce a piena cadenza (`L:src/InfoPanel.Devices.Thermaltake/ThermaltakePanelDeviceTask.cs:193-196`). In ogni caso il fotogramma si rifà almeno ogni 1000 ms (`SharedFrameConsumer.cs:27`, `:46`, `:81`) |
| Ritmo | attesa dopo il lavoro | Thermalright: calendario assoluto (`FramePacer.cs`, `LTDT:2073-2085`). Thermaltake: ancora attesa dopo il lavoro |
| Errore nel disegno | l'invio resta in attesa | si chiude tutto e riparte (`LTDT:2149-2153`; Thermaltake `:157-159` del suo task) |
| Fermata | senza limite | 5 secondi (`L:src/InfoPanel.Core/Utils/BackgroundTask.cs:16`) |
| Nuovo modello nella ricerca | aggiorna solo la posizione | aggiorna anche il modello, tranne quando il trovato è `Unknown`, è incerto, oppure il salvato è già v2 o 11,3" (`L:src/InfoPanel.App/Views/Pages/DevicesPage.axaml.cs:900-917`) |
| Abbinamento ai salvati | regole di `IsMatching` | solo `DeviceId` uguale (`DevicesPage.axaml.cs:888`): due pannelli HID uguali, con lo stesso id sintetico, diventano uno |
| Profilo di un pannello nuovo | il primo della lista | nessuno (`DevicesPage.axaml.cs:891-896`) |
| Report HID illeggibile nella ricerca | l'eccezione interrompe la ricerca Thermalright | il dispositivo si salta (`LHLP:138-149`) |

Dove i due divergono, il port Linux è la versione **più recente**: dichiara il ramo `all-changes` come origine (`L:docs/PORTING-NOTES.md:3-8`) e i commenti spiegano quale difetto corregge ogni differenza. Le parti legate a libusb (nessun passaggio al bulk, scritture uniche, id riabbinato) valgono però solo su Linux.

**Verificato su hardware vero** secondo il port (segno ✓, `L:README.md:236-239`): Trofeo 6,86" (`:254`), 9,16" v1 e v2 (`:273`), 11,3" (`:274`), Wonder Vision 360 v1 e v2 (`:287`), Phantom Spirit 120 Vision EVO (`:292`), Thermaltake 6" (`:320`). **Nessun** pannello SCSI, Ali, LY1, RGB565 o ASRock ha il segno: su quei protocolli il codice C# non è una prova sufficiente.

Il commento nel supervisore Linux avverte che chiudere il programma a metà trasferimento **blocca il firmware Trofeo** finché non si scollega il pannello (`L:src/InfoPanel.Devices.Thermalright/ThermalrightPanelTask.cs:25-28`).

**Modello in più**: ASRock Steel Legend 360 LCD, 26CE:0A11, 480×480, assente su Windows. Stesso involucro, ma (`LTTH:85-107`, `:149-212`):

- handshake `POST power 1` con `{"event":"resume"}`, 100 ms, `realtimeDisplay`, 100 ms; niente `conn`;
- nel fotogramma `[1..3)` = byte utili + 21 in BE16, `[3]` = secondi Unix mod 256, uguale per tutti i blocchi;
- in chiusura anche `{"event":"suspend"}`.

**[calc]** blocco pieno `03 FD`, blocco da 500 byte `02 09`. Quindi il `03 FD` fisso degli altri modelli è con ogni probabilità la stessa lunghezza (1021).

## 6. Indicazioni per il Rust

### Moduli proposti

```
panels/thermalright/
  models.rs        enum, tabella ordinata, ricerche
  identify.rs      da risposta grezza a modello (funzioni pure)
  proto/chizhu.rs  trofeo.rs  trofeo_bulk.rs  ali.rs  scsi.rs
  driver.rs        sequenze di avvio e ciclo
  discovery/windows.rs  linux.rs
panels/thermaltake/  models.rs  proto.rs  driver.rs  discovery.rs
panels/common/       pacing, supervisore, adattamento, rgb565, jpeg, maschere
transport/           bulk.rs  hid.rs  scsi_windows.rs  scsi_linux.rs  finto.rs
```

La regola principale: **ogni protocollo è una funzione da dati a byte**, senza toccare l'USB.

```rust
trait BulkTransport {
    fn write(&mut self, data: &[u8], timeout: Duration) -> Result<usize, TransportError>;
    fn read(&mut self, buf: &mut [u8], timeout: Duration) -> Result<usize, TransportError>;
    fn write_zlp(&mut self, timeout: Duration) -> Result<(), TransportError>;
    fn reset(&mut self) -> Result<(), TransportError>;
}
trait HidTransport  { fn write_report(&mut self, r: &[u8]) -> …; fn read_report(…) -> …; }
trait ScsiTransport { fn command(&mut self, cdb: &[u8], data: ScsiData<'_>) -> …; }
```

L'orologio va passato da fuori: serve a `Date`, `SeqNumber` e alle pause nei test.

### Crate candidati (tutti da verificare)

| Uso | Crate |
|---|---|
| Bulk | `nusb` (nel documento 05 già controllato in parte); pacchetto vuoto, annullamento e due pannelli composti da provare |
| HID | `hidapi`; verificare la lunghezza del report di uscita, che serve per scegliere l'interfaccia |
| SCSI, registro, PnP | `windows` o `windows-sys`; `rustix`/`libc` su Linux |
| CRC-32 | `crc32fast` |
| JPEG | `turbojpeg` o `mozjpeg` (4:2:0 esplicito); lo stesso Skia, se il disegno usa `skia-safe` |
| PNG maschere | la libreria del disegno |

### Trappole di traduzione

1. **L'ordine della tabella conta**: usare un array, non una `HashMap`. Per `BP21940` deve vincere `TrofeoVision`, per `SSCRM-V3` senza SUB `WonderVision360`.
2. Contatori **LE** in Trofeo e ChiZhu, **BE** in Thermaltake.
3. Il byte 0x00 del report va scritto in HID e **non** nel bulk. In lettura HidSharp lo mette in testa; **[fuori codice]** `hidapi` di solito no, se i report non sono numerati: sbaglierebbe tutte le posizioni di 1.
4. `[56]` del ChiZhu vale 2 anche in RGB565 (`TDT:125-128`).
5. Il conteggio LY esclude i blocchi di riempimento.
6. L'enum dice che `EliteVision360` è LE (`ThermalrightPanelModel.cs:61`), la tabella usa BE (`DB:516`): vale la tabella.
7. `len` Thermaltake è un byte troncato: un testo oltre 250 byte lo farebbe ripartire da zero. Oggi non succede.
8. `Contains("200")` accetta anche un `SeqNumber=200` rimandato indietro. Meglio cercare la riga di stato, ma solo dopo aver visto una risposta vera.
9. Mai chiudere un dispositivo con una lettura ancora in corso. Thread dedicati con limiti di tempo, non attività annullabili a metà.
10. Limitare in lettura luminosità (0-100), FPS (≥ 1) e qualità (1-100).
11. **[fuori codice]** `nusb` pretende letture multiple della dimensione massima di pacchetto: i 511 byte di LY1 e i 16 di Ali vanno chiesti come 512, accettando risposte più corte. Da provare.
12. Su Windows `DeviceIoControl` vuole buffer allineati e una struttura `#[repr(C)]`, non posizioni scritte a mano.

### Comportamenti da correggere, non da copiare

- **Mai spedire sopra il limite JPEG**: se a qualità 50 è ancora troppo grande, scendere ancora o saltare il fotogramma. Applicarlo anche se l'utente ha scelto 50.
- Aprire il pannello HID del percorso salvato, con report ≥ 513, e non il primo che capita.
- Se il disegno fallisce, chiudere tutto e ripartire, come su Linux.
- Rispedire l'ultimo pacchetto quando nulla cambia.
- Far completare l'ultimo fotogramma alla chiusura, con un limite di tempo.
- Stesso ordine di riconoscimento in sonda e collegamento: identificatore+SUB, PM+SUB, identificatore.
- Leggere l'identificatore ChiZhu fino al primo zero (§3.5), non togliendo solo gli zeri finali.
- Prima di ogni comando SCSI ricontrollare che il disco aperto sia davvero `USBLCD` (§3.11).
- Con un modello ChiZhu ignoto, non spedire alla cieca: mostrare PM, SUB e identificatore e chiedere il modello.
- Scorciatoia di profilo: `GlobalHotkeyService.cs:298-307` cambia solo il **primo** pannello con quel `DeviceId`; con due pannelli HID uguali il secondo non è raggiungibile.
- Cercare 0416:5406 **sia** come WinUSB **sia** come SCSI.
- Cercare 0418:5304 (512 byte) come Trofeo HID, com'era nelle intenzioni (`DB:18-21`); 5303 solo per la diagnostica, finché non se ne conosce il formato.
- Non sondare un pannello che sta già ricevendo.

### Stima

| Parte | Righe |
|---|---|
| Modelli e riconoscimento | 450 |
| Protocolli (funzioni pure) | 500 |
| Driver e sequenze di avvio | 600 |
| Trasporti bulk, HID, SCSI Windows | 450 |
| Ricerca Windows | 350 |
| Thermaltake/ASRock (con Steel Legend) | 300 |
| Maschere, RGB565, limite JPEG | 150 |
| Test | 900 |
| **Totale** | **3.700** |

Ritmo, supervisore e adattamento dell'immagine sono contati nel documento 05. SCSI e ricerca Linux: altre 250 circa, dopo.

## 7. Come provarlo senza hardware

### Dati già presenti

- **Nessun test sui byte** di questi pannelli esiste in alcuno dei due sorgenti: vanno scritti da zero con gli esempi del §3.
- `L:tests/InfoPanel.Core.Tests/TestData/settings.xml:5-17`: un `TrofeoVision916` salvato da Linux. `GoldenFileTests.cs:194-211`: maschera e Flicker Fix.
- `FramePacerTests.cs`, `FpsCounterTests.cs`, `JpegEncoderTests.cs`: casi da riportare in Rust.
- La DLL del §1 conferma il fotogramma Trofeo.

### Test da scrivere

| Test | Verifica |
|---|---|
| Init | byte esatti dei sei init (ChiZhu, Trofeo, LY, LY1, Ali, SCSI) |
| Fotogrammi | esempi del §3 con 0, 1, 491-493, 495-497, 992, 1000, 1984 byte; numero di pacchetti e riempimento |
| Pacchetto vuoto ChiZhu | dati 447, 448, 449 e 960 byte |
| Ricomposizione | un lettore di prova ricostruisce il JPEG dai pacchetti e lo confronta |
| Tabella modelli | i 69 elementi con dimensione, pixel, VID/PID; tutte le 65.536 coppie PM/SUB contro la tabella del §3.2 |
| Riconoscimento | Wonder v2 (PM 7, SUB 0x20), SPISCRM-V2, SSCRM-V1 con PM 7, PM 0x3A con sub 0 e 1, PM ignoto |
| Risposte corte | 0, 5, 12, 24, 25, 28, 29 byte: nessun errore di indice |
| Identificatore con seriale | `SSCRM-V3`, PM 7, SUB 0x20, `[17]` = 0x10 → `WonderVision360V2` |
| Ali senza risposta | modello salvato 320×240 → 153.600 byte dichiarati e spediti |
| SCSI su disco cambiato | descrittore senza `USBLCD` → nessun comando inviato |
| Avvio | `A1 A2 A3 A4` una volta e poi pronto; cinque volte di fila |
| LY | altezza 480/599, `[20]` 0/1/2/3/5, modello salvato v1/v2/11,3" |
| RGB565 | colori del §3.12 in LE e BE; righe con riempimento |
| Limite JPEG | rumore casuale a 1280×480 e 1920×480, qualità 100: mai sopra 400.000 e 230.000 |
| SCSI | primi 16 byte dei CDB; CRC contro il valore noto `123456789` → `CBF43926`; blocchi delle tre misure |
| Struttura SPTI | posizioni dei campi del §3.11 |
| Thermaltake | i due comandi con checksum 0x8B e 0x64; blocchi BE; risposta senza `200` |
| Trasporto finto | conferma mancante 4 e 5 volte; errore di invio; ripartenza; fermata a metà fotogramma |
| Percorsi Windows | `CheckDriverService`, `DeviceId` HID e USB, estrazione VID/PID |

### Prova dall'amico su Windows

Serve sapere **quale pannello ha**, se ne ha uno. Utile una modalità diagnostica che elenchi VID/PID, driver e report HID e salvi in un file la risposta all'init, senza spedire fotogrammi. Il pannello non deve essere usato contemporaneamente da InfoPanel C# o da TRCC.

## 8. Dubbi e punti non chiari

1. **SCSI su Windows con CDB da 20 byte** (§3.11). Il codice non dice se abbia mai funzionato. La fonte citata è `Lexonight1/thermalright-trcc-linux`, `USBLCD_PROTOCOL.md` (`SCSI:13`): va letta per sapere se il CRC viaggia davvero nel CDB. Provare prima con 16 byte sembra ragionevole. Anche il port Linux manda 20 byte, e nemmeno lì un pannello SCSI risulta verificato (§5).
2. **CRC degli esempi SCSI non calcolato**: con i soli strumenti ammessi non c'era modo affidabile. L'algoritmo è però quello comune.
3. **Maschera ruotata** (§3.12): a 90 e 270 gradi le misure non corrispondono al buffer, e a 180 la maschera passa dal lato opposto benché il foro resti fermo sul pannello. Dal codice sembra un difetto, ma senza pannello non si può dire. Dai file risulta che `mask_rounded_left_0` copre una fascia a sinistra di circa 63 pixel.
4. **ChiZhu senza limite JPEG**: un 1600×720 a qualità 95 può superare i 450.000 byte che TRCC non oltrepassa mai (`TDT:1817-1818`). Non è chiaro se quei firmware si blocchino.
5. **0416:5406**: due protocolli diversi sullo stesso VID/PID. Non è noto quale presentino i pannelli in vendita.
6. **0418:5303**: il commento parla di report da 64 byte (`DB:20`), quindi il formato da 512 non andrebbe bene comunque. `L:README.md:250` li elenca fra i pannelli Trofeo HID supportati, ma il codice Linux ha la stessa lacuna di Windows.
7. **LY1** non corregge la dimensione dichiarata: se un'unità dicesse 599, come il 9,16" v2, l'immagine sarebbe deformata.
8. **Passaggio al bulk del Trofeo HID**: non si sa se su un PC normale, senza Zadig, l'interfaccia abbia mai WinUSB. Su Linux i test dell'autore indicano un endpoint di tipo interrupt sull'interfaccia HID (`LTDT:1888-1893`). Con RGB565 mancherebbero le pause.
9. **GDI+ per LY**: il port Linux ne fa a meno e giudica innocua la differenza (`L:docs/PORTING-NOTES.md:16-17`).
10. **Alias `TrofeoVision686`**: non verificato quale dei due nomi scriva il serializzatore .NET. In lettura accettarli entrambi, in scrittura usare `TrofeoVision`.
11. **Steel Legend**: aggiungerlo a Windows introduce un valore `AsrockSteelLegend360LCD` che la versione C# Windows non sa leggere.
12. **Driver WinUSB**: per 87AD:70DB, 5408 e 5409 l'utente deve averlo già installato. Non è noto quale driver installi TRCC, né se i due programmi possano convivere.
13. **Identificatore ChiZhu e seriale insieme** (§3.5): non è noto se un firmware mandi `[17]` = 0x10 con un identificatore `SSCRM`. Il port dichiara verificato il Wonder v2, che senza identificatore non sarebbe riconosciuto: almeno quell'unità non ha il difetto.
14. **Pannelli RGB565**: il commento dell'enum dà `BA120Vision` come 320×240 e `AS120VisionB` come 320×320 JPEG (`ThermalrightPanelModel.cs:49-50`), la tabella 240×320 RGB565 per entrambi (`DB:356-387`). Il codice usa la tabella; nessuna prova su hardware la conferma.

## 9. Verifica

Rilettura avversa sui sorgenti Windows (interi) e sulle differenze riga per riga col port Linux. Nessuna compilazione, nessuna prova su hardware.

**Affermazioni ricontrollate**: circa 300, cioè le 69 righe della tabella dei modelli (nome, dimensione, protocollo, pixel, riconoscimento, riga) e circa 230 fra costanti, posizioni, tempi, formule, riferimenti ed esempi. Gli esempi di byte e i due checksum Thermaltake (0x8B, 0x64) sono stati ricalcolati a mano e tornano. Della DLL sono state ritrovate nel file le costanti 513, 512, 492, 1280, 480, 5000, 0416, 5302 e la magic a 0x1340; il CIL non è stato decodificato di nuovo istruzione per istruzione.

**Sbagliate o fuorvianti**: 8, tutte corrette nel testo.

| § | Diceva | Corretto in |
|---|---|---|
| 2 | LY e LY1: «JPEG ≤ 230.000 byte» | è un obiettivo, non una garanzia (contraddiceva §3.6) |
| 3.7 | qualunque errore del bulk riporta all'HID | solo gli errori di apertura; un errore di invio chiude il task |
| 3.9 | LY prima dell'init: «niente» | LY aspetta 50 ms, LY1 no |
| 3.10 | Ali senza risposta: 320×320 | cambia solo la lunghezza; la dimensione resta quella salvata |
| 3.14 | Thermaltake: 5 s dopo 3 errori a fine ciclo | dopo un errore di invio sempre 1 s; i 5 s valgono per gli errori prima del ciclo |
| 5 | Linux rispedisce «almeno ogni 250 ms» | non più spesso di max(1000/FPS, 250) ms; Thermaltake a piena cadenza |
| 5 | calendario assoluto per tutti | solo Thermalright |
| 5 | modello aggiornato tranne se incerto | anche `Unknown`, v2 e 11,3" già salvati sono esclusi |

**Lacune colmate**: identificatore ChiZhu col seriale; modello ChiZhu ignoto e quinto tentativo di avvio; lunghezze minime delle risposte; pannelli aggiunti come `Unknown`; sonde che continuano dopo il limite di tempo; differenza fra sonda e collegamento per la v2; endpoint attesi; endpoint scelto nel passaggio al bulk; LY senza risposta; fotogramma nero senza ritaglio né limite; pericolo del `PhysicalDriveN` cambiato; verso della rotazione; contatore e chiusura Thermaltake; lettura della risposta Thermaltake; uscita normale dal programma; valori XML ammessi e campi facoltativi; limiti di scrittura Linux; abbinamento e profilo su Linux; elenco dei modelli verificati su hardware; intenzione dichiarata per 0418; scorciatoia con due pannelli HID uguali.

**Il codice non scioglie**: i punti del §8, in particolare 1 (SCSI a 20 byte), 3 (maschera ruotata), 4 (ChiZhu senza limite), 5 (0416:5406), 8 (bulk del Trofeo su Windows), 13 e 14. I CRC degli esempi SCSI restano da calcolare col primo test Rust.
