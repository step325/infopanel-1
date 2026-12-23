# 04 — Fonti dei sensori: HWiNFO, LibreHardwareMonitor e modello dei valori

Convenzioni usate in tutto il documento:

- i percorsi senza prefisso sono relativi alla radice del repo Windows (`/home/step325/Projects/infopanelrust`);
- **[L]** = relativo a `/home/step325/Projects/infopanelrust/.reference/InfoPanel-linux`;
- i nomi di file corti (es. `HWHash.cs:654`) si riferiscono ai file elencati nel perimetro;
- «*conoscenza esterna*» segna ciò che **non** è scritto in questi sorgenti e va verificato: compare solo nelle sezioni 6 e 8.

## 1. Perimetro

### Windows, letti per intero

| File | Righe | Contenuto |
|---|---:|---|
| `InfoPanel/HWHash/HWHash.cs` | 746 | lettore della memoria condivisa di HWiNFO |
| `InfoPanel/Monitors/LibreMonitor.cs` | 162 | ciclo di LibreHardwareMonitor (LHM), unità |
| `InfoPanel/Utils/SensorMapping.cs` | 137 | da chiave AIDA64 a sensore LHM |
| `InfoPanel/Utils/PawnIoHelper.cs` | 184 | rilevamento e installazione del driver PawnIO |
| `InfoPanel/Utils/DisplayNameHelper.cs` | 147 | nome commerciale dei monitor |
| `InfoPanel/Enums/SensorType.cs` | 9 | fonte del sensore |
| `InfoPanel/Models/ISensorItem.cs` | 45 | interfacce, `SensorValueType` |
| `InfoPanel/Models/SensorReader.cs` | 55 | lettura unificata delle tre fonti |
| `InfoPanel/Models/SensorReading.cs` | 52 | valore letto |
| `InfoPanel/Models/SensorDisplayItem.cs` | 652 | testo sensore: formattazione, soglie, scala |
| `InfoPanel/Models/SensorImageDisplayItem.cs` | 185 | immagine mostrata in base a un sensore |
| `InfoPanel/Models/HttpImageDisplayItem.cs` | 202 | immagine il cui URL viene da un sensore di testo |
| `InfoPanel/Models/TableSensorDisplayItem.cs` | 109 | tabella (solo plugin) |
| `InfoPanel/Models/GaugeDisplayItem.cs` | 422 | gauge a immagini |
| `InfoPanel/Models/ChartDisplayItem.cs` | 653 | grafico, barra, ciambella |
| `InfoPanel/Models/SharedModel.SensorPanelImport.cs` | 441 | importazione da AIDA64 |
| `InfoPanel/ViewModels/Components/{HwInfoSensorsVM,LibreSensorsVM,PluginSensorsVM}.cs` | 50 + 35 + 35 | stato dei tre alberi |
| `InfoPanel/ViewModels/Components/TreeItem.cs` | 225 | nodi degli alberi e icone |
| `InfoPanel/Views/Components/Sensors/HwInfoSensors.xaml(.cs)` | 155 + 197 | albero HWiNFO |
| `InfoPanel/Views/Components/Sensors/LibreSensors.xaml(.cs)` | 120 + 149 | albero Libre |
| `InfoPanel/Views/Components/Sensors/PluginSensors.xaml(.cs)` | 155 + 171 | albero plugin |
| `InfoPanel/Views/Components/Sensors/SensorActions.xaml(.cs)` | 87 + 501 | pulsanti «aggiungi» e «sostituisci» |
| `InfoPanel/Views/Converters/{SensorSource,IsSensor,IsPluginTable,Int32Value}Converter.cs` | 34 + 25 + 22 + 28 | etichette della UI |
| `InfoPanel/Services/BackgroundTask.cs` | 90 | base di avvio e arresto |
| `InfoPanel/Extensions/DoubleExtensions.cs` | 26 | formato dei valori negli alberi |
| `InfoPanel/Resources/app.manifest` | 20 | livello di privilegio |

### Windows, letti solo nei punti che toccano i sensori

`InfoPanel/App.xaml.cs` (225-440, 500-625 di 649), `InfoPanel/Models/ConfigModel.cs` (240-300, 395-440, 690-720 di 1171), `InfoPanel/Models/Settings.cs` (1-70, 173-176 di 383), `InfoPanel/Models/SharedModel.cs` (60-85, 960-1225 di 1287), `InfoPanel/Drawing/GraphDraw.cs` (636, tutto), `InfoPanel/Drawing/PanelDraw.cs` (205-300, 831-900 di 965), `InfoPanel/Views/Pages/SettingsPage.xaml(.cs)` (470-605 / 70-160), `InfoPanel/Views/Pages/DesignPage.xaml` (50-175), `InfoPanel/ViewModels/SettingsViewModel.cs` (20-80), `InfoPanel/ViewModels/ProfilesViewModel.cs` (parte display), `InfoPanel/InfoPanel.csproj` (1-125, 235-330), `InnoSetup/setup.iss` (118 righe, solo ricerca testuale: non installa né nomina PawnIO), `InfoPanel/Monitors/PluginMonitor.cs` (1-60, 340-485), `PluginProcessManager.cs` (250-361), `PluginHostConnection.cs` (1-470), `PluginProxies/*`, `InfoPanel.Plugins.Ipc/Dtos.cs` (121), `InfoPanel.Plugins.Host/SensorSnapshotManager.cs` (128). I plugin sono di un'altra zona: qui servono solo per la terza fonte dei valori.

### Linux, letti per intero

| File [L] | Righe |
|---|---:|
| `src/InfoPanel.Sensors.Linux/HwmonMonitor.cs` | 255 |
| `src/InfoPanel.Sensors.Linux/HwmonIdentity.cs` | 200 |
| `src/InfoPanel.Sensors.Linux/HwmonCatalogScanner.cs` | 92 |
| `src/InfoPanel.Sensors.Linux/DiskCatalogScanner.cs` | 66 |
| `src/InfoPanel.Sensors.Linux/SystemSensorIdentity.cs` | 67 |
| `src/InfoPanel.Sensors.Linux/SysfsAccess.cs` | 69 |
| `src/InfoPanel.Sensors.Linux/LinuxSystemSensors.cs` | 1078 |
| `src/InfoPanel.Sensors.Linux/NvmlMonitor.cs`, `INvmlApi.cs` | 672 + 48 |
| `src/InfoPanel.Sensors.Linux/NvApi.cs`, `INvApi.cs` | 340 + 13 |
| `src/InfoPanel.Sensors.Linux/RocmSmiMonitor.cs` | 455 |
| `src/InfoPanel.Sensors.Linux/IntelGpuMonitor.cs` | 622 |
| `src/InfoPanel.Sensors.Linux/XeFdinfoEngines.cs`, `XeMemoryQuery.cs` | 168 + 128 |
| `src/InfoPanel.Sensors/PluginSensorReader.cs` | 34 |
| `src/InfoPanel.Core/Sensors/{SensorId,SensorCatalog,SensorIdResolver}.cs` | 123 + 96 + 103 |
| `src/InfoPanel.Core/Models/{SensorReader,SensorDemand,SensorBinding,HardwareSensorIdentity,ISensorItem,SensorReading}.cs` | 62 + 205 + 38 + 21 + 36 + 52 |
| `src/InfoPanel.Core/Persistence/SensorBindingMigration.cs` | 98 |
| `docs/design/stable-sensor-ids.md` | 794 |
| `tests/InfoPanel.Sensors.Linux.Tests/*.cs` | 26 + 118 + 295 + 356 + 202 + 575 + 219 + 159 |

Letti in sede di verifica: `src/InfoPanel.Sensors/PluginMonitor.cs` (582, plugin caricati **nello stesso processo**, vedi 5.4) e `src/InfoPanel.Sensors/PluginConfigStore.cs` (183: configurazione dei plugin in `plugins/{id}.config.json`, righe 26-31; non riguarda i sensori, la copre la zona 08).

Letti in parte: `src/InfoPanel.App/AppHost.cs` (228-275, 318-340), `src/InfoPanel.Rendering/Drawing/GraphDraw.cs` (80-260), e i nomi dei test di `tests/InfoPanel.Core.Tests/SensorIdResolverTests.cs`.

## 2. Cosa fa

### Per chi usa il programma

Ogni elemento di un pannello (testo, grafico, barra, ciambella, gauge, immagine) può mostrare il valore di un sensore. Le fonti sono tre, ognuna con la sua scheda nella pagina Design:

1. **HWiNFO**: un programma esterno che l'utente installa e tiene aperto con «Shared Memory Support» attivo. Se manca, la scheda mostra le istruzioni (`DesignPage.xaml:72-76`). InfoPanel vede anche i PC remoti collegati a HWiNFO, scelti da un menu a tendina.
2. **Libre**: LibreHardwareMonitor, incorporato in InfoPanel. Si accende nelle impostazioni ed è acceso per impostazione predefinita. Per temperature e tensioni di CPU e scheda madre serve il driver **PawnIO**: InfoPanel se ne accorge all'avvio e propone di installarlo.
3. **Plugin**: valori numerici, testi e tabelle forniti dai plugin .NET.

L'utente sfoglia un albero (componente → categoria → sensore), vede il valore dal vivo **del solo sensore selezionato** (i nodi mostrano solo icona e nome) e con un clic lo aggiunge al pannello o sostituisce il sensore dell'elemento selezionato. Per i testi sceglie tra valore attuale, minimo, massimo o medio, cambia unità e decimali, applica moltiplicazione o divisione e somma, imposta due soglie di colore. Se il sensore non esiste sul PC, il testo mostra `-` (`SensorDisplayItem.cs:328`, `:405`).

Importando un profilo altrui, InfoPanel prova a ricollegare i sensori HWiNFO cercando lo stesso nome (`SharedModel.cs:1131-1203`). Importando un pannello AIDA64, prova a indovinare il sensore Libre equivalente.

### Per chi scrive il programma

Tre raccoglitori indipendenti riempiono tre dizionari globali; gli elementi del pannello leggono **a richiesta** da quei dizionari, a ogni disegno:

```
HWiNFO (memoria condivisa) → HWHash.SENSORHASH        chiave (remoteIndex, id, instance, entryId)
LibreHardwareMonitorLib    → LibreMonitor.SENSORHASH  chiave Identifier.ToString()
plugin host (JSON-RPC)     → PluginMonitor.SENSORHASH chiave "/plugin/container/entry"
                                    ↓
                  SensorReader.Read{HwInfo,Libre,Plugin}Sensor → SensorReading?
                                    ↓
      GetValue() degli elementi, GraphDraw (storico), alberi della pagina Design
```

Le tre fonti non si mescolano mai: ogni elemento ha un campo `SensorType` che dice quale usare. Gli identificatori delle altre due fonti possono restare compilati nello stesso elemento, inerti: «Sostituisci sensore» cambia `SensorType` e gli id della nuova fonte, ma non azzera quelli vecchi (`SensorActions.xaml.cs:137-281`).

## 3. Dettaglio tecnico

### 3.1 Modello dei valori

`SensorType` (la **fonte**, `InfoPanel/Enums/SensorType.cs:3-8`): `HwInfo = 0`, `Libre = 1`, `Plugin = 2`. Attenzione: LHM ha un enum con lo stesso nome (`LibreHardwareMonitor.Hardware.SensorType`) che indica invece la **grandezza misurata**. In Rust conviene chiamarli `SensorSource` e `LibreSensorKind`.

`SensorValueType` (`ISensorItem.cs:6-9`): `NOW, MIN, MAX, AVERAGE`.

`SensorReading` (`SensorReading.cs:10-51`): `ValueMin`, `ValueMax`, `ValueAvg`, `ValueNow` (`double`), `ValueText` (`string?`), `ValueTable` (`DataTable?`), `ValueTableFormat` (`string?`), `Unit`. Quattro costruttori: numerico `double`, numerico `float`, testo, tabella. Per testo e tabella i numeri restano 0 e `Unit` è vuota (`:30-41`).

Come ogni fonte riempie il valore (`SensorReader.cs`):

| Fonte | Min | Max | Avg | Now | Unità | Righe |
|---|---|---|---|---|---|---|
| HWiNFO | da HWiNFO | da HWiNFO | da HWiNFO | da HWiNFO | stringa di HWiNFO | 13-21 |
| Libre | `sensor.Min ?? 0` | `sensor.Max ?? 0` | **sempre 0** | `sensor.Value ?? 0` | tabella fissa `GetUnit()` | 27-34 |
| Plugin, numero | `ValueMin` | `ValueMax` | `ValueAvg` | `Value` | `Unit ?? ""` | 40-43 |
| Plugin, testo | 0 | 0 | 0 | 0 | `""`, valore in `ValueText` | 44-46 |
| Plugin, tabella | 0 | 0 | 0 | 0 | `""`, testo = `table.ToString()` | 47-50 |

Se la chiave manca, il risultato è `null` («nessuna lettura»). Conseguenze:

- con Libre, «AVERAGE» mostra sempre 0;
- con Libre, un sensore che esiste ma non ha un valore mostra 0, non `-`;
- un testo di plugin **vuoto** non mostra una stringa vuota: `EvaluateText` controlla `IsNullOrEmpty(ValueText)` (`SensorDisplayItem.cs:413`) e ricade sul ramo numerico, che parte da 0. A video compare `0` (o la somma impostata), non `-`. Il valore iniziale di un testo è proprio `""` (`PluginProxies/ProxyPluginText.cs:12`), quindi succede finché il plugin non scrive qualcosa;
- l'unità di un sensore di plugin è fissata alla registrazione (`PluginHostConnection.cs:466`): gli aggiornamenti cambiano solo i quattro valori (`:390-394`), anche se il DTO porta di nuovo `Unit`.

Per una tabella, `ToString()` è la prima riga con le celle unite da `", "`, oppure `"-"` se è vuota (`PluginProxies/ProxyPluginTable.cs:16-36`). Un sensore di plugin si scrive con un decimale e unità; con unità `%` i valori arrotondati 100 e 0 diventano `100%` e `0%` (`ProxyPluginSensor.cs:19-27`).

### 3.2 HWiNFO — memoria condivisa

**Nomi degli oggetti**

| Cosa | Valore | Riga |
|---|---|---|
| Memoria locale | `Global\HWiNFO_SENS_SM2` | `HWHash.cs:25` |
| Memorie remote | `Global\HWiNFO_SENS_SM2_REMOTE_` + n, n da 1 | `HWHash.cs:26`, `:142-157` |
| Mutex | **nessuno**: il codice non ne apre | tutto il file |

Apertura in sola lettura con `MemoryMappedFile.OpenExisting(path, Read)` (`:259`), poi una vista di 44 byte per l'intestazione (`:260`).

**Intestazione `HWINFO_MEM`** (`:684-697`, `Pack = 1`, 44 byte; offset calcolati dalla dichiarazione)

| Offset | Tipo | Campo | Uso |
|---:|---|---|---|
| 0 | u32 | `Sig` | firma |
| 4 | u32 | `Ver` | mai controllata |
| 8 | u32 | `Rev` | mai controllata |
| 12 | i64 | `PollTime` | letta, mai usata. **Non allineata a 8** |
| 20 | u32 | `SS_OFFSET` | inizio dei gruppi di sensori |
| 24 | u32 | `SS_SIZE` | passo tra un gruppo e il successivo |
| 28 | u32 | `SS_SensorElements` | numero dei gruppi |
| 32 | u32 | `OFFSET_Reading` | inizio delle letture |
| 36 | u32 | `SIZE_Reading` | passo tra una lettura e la successiva |
| 40 | u32 | `TOTAL_ReadingElements` | numero delle letture |

**Gruppo di sensori `HWHASH_HEADER`** (`:672-681`, `Pack = 1`, 264 byte usati)

| Offset | Tipo | Campo |
|---:|---|---|
| 0 | u32 | `ID` |
| 4 | u32 | `Instance` |
| 8 | char[128] | `NameDefault` |
| 136 | char[128] | `NameCustom` |

**Lettura `HWHASH_ELEMENT`** (`:654-670`, `Pack = 1`, 316 byte usati)

| Offset | Tipo | Campo |
|---:|---|---|
| 0 | u32 (enum) | `SENSOR_TYPE` |
| 4 | u32 | `Index`: posizione del gruppo a cui appartiene |
| 8 | u32 | `ID` |
| 12 | char[128] | `NameDefault` |
| 140 | char[128] | `NameCustom` |
| 268 | char[16] | `Unit` |
| 284 | f64 | `Value` |
| 292 | f64 | `ValueMin` |
| 300 | f64 | `ValueMax` |
| 308 | f64 | `ValueAvg` |

Lunghezze delle stringhe: 128 e 16 (`:27-28`). Il passo reale è sempre quello scritto nell'intestazione (`SS_SIZE`, `SIZE_Reading`: `:307`, `:343-349`), mai la dimensione della struttura: gli elementi possono essere più lunghi e i byte in più si ignorano. Questo tiene il lettore compatibile con versioni di HWiNFO che accodano campi.

**Codifica delle stringhe.** I campi sono `ByValTStr` in strutture senza `CharSet` (`:654`, `:660-665`, `:672`, `:677-680`): in C# vale ANSI, cioè la code page di sistema di Windows, fino al primo NUL. Il simbolo dei gradi nelle unità passa da qui. In Rust non si può usare `from_utf8`.

**Tipo di lettura** (`:699-710` e nomi in `:437-472`)

| Valore | Enum | Nome mostrato |
|---:|---|---|
| 0 | `SENSOR_TYPE_NONE` | `None` |
| 1 | `SENSOR_TYPE_TEMP` | `Temperature` |
| 2 | `SENSOR_TYPE_VOLT` | `Voltage` |
| 3 | `SENSOR_TYPE_FAN` | `Fan` |
| 4 | `SENSOR_TYPE_CURRENT` | `Current` |
| 5 | `SENSOR_TYPE_POWER` | `Power` |
| 6 | `SENSOR_TYPE_CLOCK` | `Frequency` |
| 7 | `SENSOR_TYPE_USAGE` | `Usage` |
| 8 | `SENSOR_TYPE_OTHER` | `Other` |
| altri | — | `Unknown` |

**Firma «DEAD»** (`:276-298`). I 4 byte di `Sig` vengono invertiti e confrontati col testo `DEAD`; in Rust equivale a `sig == 0x4445_4144` letto little-endian, cioè ai byte in memoria `44 41 45 44` (in ASCII `DAED`: non cercare `DEAD` nell'ordine dei byte). È l'unico controllo: all'apertura la firma **non** viene verificata (`:253-274`), quindi una memoria già morta viene aperta e poi scartata al giro successivo.

**Chiave e identità.** `KEY = (RemoteIndex, gruppo.ID, gruppo.Instance, lettura.ID)` (`:375`), con `RemoteIndex = -1` per il PC locale e 1, 2, … per i remoti (`:99`, `:155`). Nei profili gli stessi quattro numeri sono `HwInfoRemoteIndex`, `Id`, `Instance`, `EntryId`. L'indice della lettura non fa parte della chiave: se due letture dello stesso gruppo hanno lo stesso `ID`, occupano una sola voce, con nome e unità della prima e valori dell'ultima letta (`:377-433`).

Esistono anche due id composti usati **solo** nell'albero, mai salvati: `UniqueID = FastConcat(lettura.ID, lettura.Index)` (`:376`) e `ParentUniqueID = FastConcat(gruppo.ID, gruppo.Instance)` (`:409`). `FastConcat` accosta le cifre decimali: `a * 10^cifre(b) + b`, con 10^9 come massimo fattore (`:712-723`). In Rust si possono sostituire con tuple.

**Thread e tempi**

- `App.OnStartup` chiama `SetDelay(500)` e poi `Launch()` (`App.xaml.cs:378-379`): un giro ogni **500 ms**. `SetDelay` accetta 20-60000 ms (`HWHash.cs:59-67`; il commento dice 100, il codice 20); il valore iniziale del timer è 1000 (`:36`).
- `Launch` crea un thread che si limita ad agganciare il timer e termina (`:82-88`, `:175-179`). Il lavoro gira nei thread del pool di `System.Timers.Timer`. `HighPriority` e `HighPrecision` sono spenti e nessuno li accende (`:49-53`).

**Sequenza a ogni scatto** (`PollSensorData`, `:181-251`)

1. Se non collegato → `Prepare` (`:94-138`):
   - apre la memoria locale. Se fallisce: `HwInfoAvailable = false`, ferma il timer, attende **1000 ms**, lo riavvia. Si riprova quindi circa ogni 1,5 s;
   - se riesce: aggiunge la connessione, legge i gruppi (`BuildHeaders`), azzera `IndexOrder`, mette `HwInfoAvailable = true`, cerca i remoti.
2. Se collegato:
   - ogni **5** scatti (`REPROBE_INTERVAL`, `:40`, `:186-191`), cioè ogni 2,5 s, cerca nuovi remoti: parte da 1, salta quelli già aperti e si ferma al primo che manca (`:142-172`);
   - per ogni connessione rilegge l'intestazione e controlla `DEAD`. Se è viva legge tutte le letture; se è morta toglie le sue chiavi, chiude e rimuove la connessione (`:199-245`);
   - se è morta quella **locale**, chiude anche tutti i remoti e svuota i dizionari (`:229-242`). I remoti non funzionano mai senza HWiNFO locale.

**Aggiornamento di una lettura** (`FormatSensor`, `:373-434`). Chiave nuova: si crea il record completo con `IndexOrder` progressivo (serve a mostrare i sensori nell'ordine di HWiNFO). Chiave già presente: si aggiornano solo `ValuePrev`, `ValueNow`, `ValueMin`, `ValueMax`, `ValueAvg`; nomi, unità e tipo **restano quelli della prima lettura**.

**Difetti presenti, da decidere se conservare**

1. *Gruppi letti una volta sola.* `BuildHeaders` gira solo all'apertura (`:123`, `:161`), mentre `TOTAL_ReadingElements` si rilegge a ogni giro. Se HWiNFO aggiunge un gruppo dopo il collegamento, `HeaderDict[READING.Index]` (`:375`) solleva un'eccezione: il giro si interrompe lì, e con esso le letture successive e le connessioni che seguono, finché HWiNFO non riparte. Se invece i gruppi cambiano posizione, le letture finiscono sotto un'identità sbagliata.
2. *Letture sparite mai rimosse*: finché la connessione vive, resta l'ultimo valore.
3. *`HwInfoAvailable` resta `true`* dopo la morte della memoria locale, finché un `Prepare` successivo non fallisce (`:125-126`, `:133`, `:229-232`).
4. *Nessuna sincronizzazione con chi scrive*: si può leggere un elemento a metà di un aggiornamento.
5. *Nessun controllo dei limiti*: offset, passo e numero sono creduti ciecamente. Con `SIZE_Reading` minore di 316, `PtrToStructure` leggerebbe oltre il buffer (`:349-357`).
6. *Scatti sovrapponibili*: il timer non aspetta la fine del giro precedente; `IndexOrder` e `_reprobeCounter` non sono protetti.
7. *Blocco definitivo se la lettura dei gruppi fallisce al collegamento.* `Prepare` mette la connessione locale in `_connections` (`:110`) **prima** di `BuildHeaders` (`:123`) e di `HWINFO_RUNNING = true` (`:125`). Se `BuildHeaders` solleva un'eccezione, la connessione resta nell'elenco; ogni `Prepare` successivo la trova già presente, chiude il duplicato e ritorna (`:108-121`), quindi `HWINFO_RUNNING` non diventa mai vero e HWiNFO non funziona più fino al riavvio di InfoPanel. In Rust: aggiungere la connessione solo dopo aver letto i gruppi.
8. *Collegamento a memoria ancora vuota*: se HWiNFO ha creato la memoria ma non l'ha ancora riempita (`SS_SensorElements` = 0), l'elenco dei gruppi resta vuoto finché quella memoria non muore, e si cade nel difetto 1.
9. *Memoria «DEAD» che resta aperta*: se l'oggetto continua a esistere, InfoPanel alterna apertura e scarto. Per il locale `HwInfoAvailable` resta `true`; per un remoto il ciclo si ripete a ogni nuova ricerca, e lascia un avviso nel log ogni volta (`:207`).

**Codice morto da non portare**: `SENSORHASH_MINI`, `GetOrderedListMini`, `GetJsonString`, `GetJsonStringMini`, `GetHWHashStats`, `MiniBenchmark`, `ValuePrev`, `IsRunning`, `HighPriority`, `HighPrecision`. La ricerca di `HWHash` in tutto il repo trova usi soltanto di `SetDelay`, `Launch`, `SENSORHASH`, `GetOrderedList(int)` e `GetAvailableConnections`.

**Nomi delle connessioni** (`GetAvailableConnections`, `:528-565`): ordinate per indice; `Local` per -1; per i remoti `Remote {n}` oppure `Remote {n}: {nome}`, dove il nome è il `NameDefault` del gruppo 0. Se inizia con `[` si tiene solo il testo tra parentesi quadre (la seconda deve stare oltre la posizione 1).

### 3.3 LibreHardwareMonitor

**Libreria**: pacchetto NuGet `LibreHardwareMonitorLib` **0.9.7-pre742** (`InfoPanel.csproj:245`). Il progetto contiene anche un riferimento diretto a `Lib\LibreHardwareMonitorLib.dll` (`:97-99`), ma il file non c'è in `InfoPanel/Lib`.

**Cosa viene acceso** (`LibreMonitor.cs:54-63`)

| Proprietà di `Computer` | Valore |
|---|---|
| `IsCpuEnabled`, `IsGpuEnabled`, `IsMemoryEnabled`, `IsMotherboardEnabled`, `IsControllerEnabled`, `IsNetworkEnabled` | `true` |
| `IsStorageEnabled` | impostazione `LibreHardwareMonitorStorage` |

Le altre categorie della libreria (per esempio alimentatori e batterie) non vengono accese, anche se le icone per `Psu`, `Battery` e `Cooler` esistono (`TreeItem.cs:63-65`).

**Dischi**: `StorageDevice.SmartUpdateCycleCount = max(1, LibreHardwareMonitorStorageInterval / 2)`, divisione intera (`:51-52`). È espresso in giri da 2 s: con il valore predefinito 30 fa 15 giri.

**Sequenza** (`DoWorkAsync`, `:40-124`)

1. attesa iniziale di 300 ms (`:42`);
2. imposta l'intervallo SMART, crea `Computer`, chiama `Open()`, registra la durata nel log;
3. ciclo: `computer.Accept(updateVisitor)`; riempie il dizionario; attende **2000 ms** (`:101`). Il periodo reale è 2 s più il tempo di aggiornamento;
4. all'uscita: `computer.Close()` e dizionari svuotati (`:113-118`).

**Errori** (rami da riprodurre o migliorare nell'aiutante):

- un'eccezione qualsiasi durante un giro, anche di un solo componente, **termina il servizio**: viene scritta nel log, `Computer` si chiude, i dizionari si svuotano e nessuno lo riavvia (`:109-118`). Tutti i testi Libre passano a `-` finché l'utente non spegne e riaccende l'impostazione o riavvia InfoPanel;
- un'eccezione in `Open()` o nella creazione di `Computer` finisce solo nel log (`:120-123`); in quel caso `Close()` non viene chiamato, perché il `finally` copre solo il ciclo (`:70-118`);
- nessuno dei due casi avvisa l'utente: la scheda Libre resta visibile e vuota, perché la visibilità dipende dall'impostazione e non dallo stato del servizio (`DesignPage.xaml:146`). Con l'impostazione spenta, la scheda mostra invece un invito ad attivarla e un pulsante verso le impostazioni (`DesignPage.xaml:125-141`).

`HEADER_DICT` (`:35`, `:81`, `:116`) viene riempito ma mai letto: è codice morto.

`UpdateVisitor` (`:14-27`) chiama `hardware.Update()` e poi visita i `SubHardware`, ricorsivamente. La raccolta dei sensori invece scende **un solo livello**: sensori dell'hardware e dei suoi figli diretti (`:78-99`).

**Chiave**: `sensor.Identifier.ToString()` (`:90`, `:97`). È la stessa stringa salvata nei profili in `LibreSensorId`. Il dizionario contiene l'oggetto `ISensor` vivo, non una copia: il valore si legge al momento del disegno. I sensori spariti non vengono tolti finché il servizio gira.

**Ordinamento** (`GetOrderedList`, `:126-130`): per `Hardware.HardwareType`, poi per `Index`. A parità, l'ordine è quello interno del dizionario, cioè **non definito**. Conta, perché `FindMatchingIdentifier` prende il primo che trova.

**Unità** (`:135-160`)

| Grandezza | Unità | Grandezza | Unità |
|---|---|---|---|
| `Voltage` | `V` | `Factor` | `1` |
| `Current` | `A` | `Power` | `W` |
| `Clock` | `MHz` | `Data` | `GB` |
| `Temperature` | `°C` | `Frequency` | `Hz` |
| `Load` | `%` | `Energy` | `mWh` |
| `Fan` | `RPM` | `Noise` | `dBA` |
| `Flow` | `L/h` | `Conductivity` | `µS/cm` |
| `Control` | `%` | `Humidity` | `%` |
| `Level` | `%` | `Throughput` | `KB/s` |

Ogni altra grandezza ha unità vuota. `SmallData` è usata altrove nel codice (`SensorMapping.cs:24`) ma qui manca, quindi la memoria della GPU appare senza unità. L'unità di `Factor` è letteralmente il testo `1`: un moltiplicatore 42 si legge `421`. `Throughput` è etichettato `KB/s` senza convertire il valore (dubbio in sezione 8).

**Avvio e riavvio**

| Evento | Azione | Riga |
|---|---|---|
| avvio, impostazione attiva | controllo PawnIO, poi `StartAsync` | `App.xaml.cs:382-386` |
| cambia `LibreHardwareMonitor` | ferma; riavvia se attivo (senza controllo PawnIO) | `ConfigModel.cs:417-425` |
| cambia `LibreHardwareMonitorStorage` o `…Interval` | ferma e riavvia, se Libre è attivo | `ConfigModel.cs:426-434` |
| PawnIO installato dalle impostazioni | ferma e riavvia | `SettingsPage.xaml.cs:122-129` |
| chiusura del programma | ferma | `App.xaml.cs:605` |

Sospensione e ripresa del PC **non** toccano né LHM né HWiNFO: il gestore riavvia solo i pannelli USB (`App.xaml.cs:415-440`).

`BackgroundTask` serializza avvio e arresto con un lucchetto asincrono e ignora un avvio se è già in corso (`BackgroundTask.cs:25-42`); l'arresto attende la fine del lavoro (`:44-77`).

**Impostazioni** (elementi omonimi in `settings.xml`): `LibreHardwareMonitor` = `true`, `LibreHardwareMonitorStorage` = `true`, `LibreHardwareMonitorStorageInterval` = `30` (`Settings.cs:54-61`). La UI limita l'intervallo a 1-300 secondi (`SettingsPage.xaml:591-593`); al caricamento il valore del file viene copiato senza controlli (`ConfigModel.cs:710-712`), e a proteggere da 0 o negativi è solo il `max(1, …)` visto sopra.

### 3.4 PawnIO

PawnIO è il driver kernel che dà a LHM l'accesso di basso livello (`PawnIoHelper.cs:10-13`). La sua logica è separata da LHM e si può scrivere tutta in Rust.

**Rilevamento** (`:57-88`): legge `DisplayVersion` da `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO`, prima nella vista normale, poi aprendo esplicitamente quella a 64 bit (`RegistryView.Registry64`). Versione minima: **2.0.0.0** (`:17`).

**Testi di stato** (`:37-47`): `Not installed`; `Outdated (v{x}, requires v2.0.0.0 or higher)`; `Installed (v{x})`. Prima del primo controllo la pagina mostra `Click to check` (`SettingsViewModel.cs:34`).

**Installazione** (`:94-152`):

1. estrae la risorsa incorporata `InfoPanel.Resources.PawnIO_setup.exe` (`:164`; file sorgente `InfoPanel/Resources/PawnIO_setup.exe`, 3.225.016 byte; `InfoPanel.csproj:325`) in `%TEMP%\PawnIO_setup_{guid}.exe`;
2. la lancia con l'argomento **`-install`**, `UseShellExecute = true`, verbo `runas`;
3. attende la fine, registra il codice di uscita, rilegge il registro, cancella il file temporaneo.

Restituisce `true` anche se il codice di uscita indica un errore; per questo i chiamanti controllano anche `IsInstalled` (`App.xaml.cs:551`, `SettingsPage.xaml.cs:118`). Restituisce `false` se l'estrazione fallisce, se il processo non parte o per qualsiasi eccezione (`:101-105`, `:116-120`, `:147-151`): il commento alla riga 93 promette `true` quando l'utente annulla, ma il codice non ha un ramo per quel caso.

Due conseguenze: dopo un aggiornamento non riuscito di una versione vecchia, `IsInstalled` è comunque vero e compare «installed successfully» con la versione vecchia; se invece l'installatore termina ma il registro resta vuoto, all'avvio non compare alcun messaggio (`App.xaml.cs:551-563`), e lo stesso vale per la pagina impostazioni (`SettingsPage.xaml.cs:118-137`).

Se `DisplayVersion` non si lascia leggere come versione .NET (`Version.TryParse`, `:65`, `:75`), PawnIO risulta **non installato**, non «da aggiornare».

**Finestre di dialogo**: all'avvio (`App.xaml.cs:511-574`) e dal pulsante «Check Status» (`SettingsPage.xaml.cs:82-158`), con pulsanti OK e Annulla. Chi annulla all'avvio rivede la domanda a ogni avvio: la scelta non viene salvata.

**Trappola sul confronto delle versioni**: in .NET una parte mancante vale -1, quindi `2.0` e `2.0.0` risultano **minori** di `2.0.0.0` e PawnIO apparirebbe da aggiornare. In Rust conviene trattare le parti mancanti come 0.

**Privilegi**: tutto InfoPanel gira come amministratore (`Resources/app.manifest:10`, `requireAdministrator`). Un processo aiutante lanciato normalmente eredita quel livello.

### 3.5 Come un elemento del profilo identifica il suo sensore

Cinque famiglie di elementi portano tutti i campi: `SensorDisplayItem`, `ChartDisplayItem` (base di `GraphDisplayItem`, `BarDisplayItem`, `DonutDisplayItem`), `GaugeDisplayItem`, `SensorImageDisplayItem`, `HttpImageDisplayItem`. `TableSensorDisplayItem` ha solo la parte plugin.

| Elemento XML | Tipo | Predefinito | Usato quando | Riga (in `SensorDisplayItem.cs`) |
|---|---|---|---|---|
| `SensorName` | stringa | `""` | nome originale; serve a ricollegare | 9-17 |
| `SensorType` | nome dell'enum | `HwInfo` (`Plugin` nella tabella) | sempre | 19-27 |
| `HwInfoRemoteIndex` | i32 | `-1` | `HwInfo` | 29-37 |
| `Id` | u32 | `0` | `HwInfo`: `ID` del gruppo | 39-47 |
| `Instance` | u32 | `0` | `HwInfo`: `Instance` del gruppo | 49-57 |
| `EntryId` | u32 | `0` | `HwInfo`: `ID` della lettura | 59-67 |
| `LibreSensorId` | stringa | `""` | `Libre`: `Identifier` di LHM | 69-77 |
| `PluginSensorId` | stringa | `""` | `Plugin` | 79-87 |
| `ValueType` | nome dell'enum | `NOW` | testo e immagine da sensore | 89-97 |
| `_valueType` | nome dell'enum | `NOW` | **doppione** di `ValueType` | 89 |

Punti che chi scrive il lettore XML deve sapere:

- **`_valueType` finisce davvero nel file.** È un campo `public` (`SensorDisplayItem.cs:89`, `ChartDisplayItem.cs:91`, `GaugeDisplayItem.cs:104`, `SensorImageDisplayItem.cs:89`, `HttpImageDisplayItem.cs:92`, `TableSensorDisplayItem.cs:19`) e `XmlSerializer` serializza i campi pubblici. Lo conferma il file di prova `[L] tests/InfoPanel.Core.Tests/TestData/displayitems.xml:62` e `:70`, che contiene sia `<_valueType>NOW</_valueType>` sia `<ValueType>NOW</ValueType>`. In lettura va accettato, in scrittura va emesso con lo stesso valore di `ValueType`, prima di `SensorName`.
- **`SensorType` è scritto per nome**, e il port Linux ne aggiunge un quarto, `Hwmon = 3` (`[L] src/InfoPanel.Core/Enums/SensorType.cs:8-14`), i cui id stanno in `LibreSensorId`. Il lettore Rust deve accettarlo anche su Windows e trattarlo come «non risolto». Nel programma C# Windows un errore di deserializzazione fa tornare un elenco vuoto (`SharedModel.cs:1074-1078`).
- Se `HwInfoRemoteIndex` manca (profili vecchi) vale -1, cioè il PC locale.
- **Se manca `SensorType` i due programmi divergono**: Windows assume `HwInfo` (`SensorDisplayItem.cs:19`, `ChartDisplayItem.cs:21`, `GaugeDisplayItem.cs:24`, `SensorImageDisplayItem.cs:19`, `HttpImageDisplayItem.cs:22`), il port Linux `Hwmon` (`[L] SensorDisplayItem.cs:19`, `[L] ChartDisplayItem.cs:21`, `[L] GaugeDisplayItem.cs:24`, `[L] SensorImageDisplayItem.cs:19`, `[L] HttpImageDisplayItem.cs:22`). Vale la regola Windows, che è la fonte primaria; il serializzatore scrive sempre l'elemento, quindi il caso riguarda solo file molto vecchi o scritti a mano.
- **Un profilo passato dal port Linux può aver perso dati**: `SensorImageDisplayItem` e `HttpImageDisplayItem` Linux non hanno `HwInfoRemoteIndex` (lo hanno solo `[L] SensorDisplayItem.cs:30`, `[L] ChartDisplayItem.cs:32`, `[L] GaugeDisplayItem.cs:35`), e `SensorDisplayItem` Linux non ha `AutoScale` né `SeparateUnitWithSpace`. Al ritorno su Windows questi elementi mancano e valgono i predefiniti.
- Il valore convenzionale `"unknown"` in `LibreSensorId` significa «importato da AIDA64, nessuna corrispondenza» (`SharedModel.SensorPanelImport.cs:169`, `:201`, `:325`).
- Elementi XML non previsti vanno conservati o almeno ignorati: il port Linux scrive anche `HardwareSensorIdentity` (`[L] SensorDisplayItem.cs:69-76`).

Le soglie cambiano tipo e predefinito secondo l'elemento: `SensorDisplayItem` 0 e 0 (`:99`, `:129`), con colori `Threshold1Color` e `Threshold2Color` entrambi `#000000` (`:109`, `:139`), `SensorImageDisplayItem` 0 e 100 (`:99`, `:109`), grafici `null` e `null` (`ChartDisplayItem.cs:269`, `:305`). Nei grafici la prima soglia si chiama `Threshold`, non `Threshold1` (`ChartDisplayItem.cs:270`), e i colori sono `ThresholdColor` `#DD8800` e `Threshold2Color` `#FF0000` (`:279`, `:315`).

**Identificatore dei plugin** (`PluginProcessManager.cs:341-343`):

- normale: `/{pluginId}/{containerId}/{entryId}`;
- con `IsEphemeralPath`: `/{pluginId}/{entryId}`.

`IndexOrder` riparte da 0 per ogni plugin (`:335`, `:354`), quindi l'ordine tra plugin diversi non è definito. Alla caduta del processo host le chiavi che iniziano con `/{pluginId}/` vengono tolte (`:312-326`); il riavvio avviene dopo 2 s (`:287`), al massimo 3 volte in 60 s (`:33-34`, `:262-280`).

### 3.6 Ricollegamento automatico

**Importazione di un `.infopanel`** (`SharedModel.cs:1131-1203`). Solo per `SensorType.HwInfo`, solo per gli elementi di primo livello: **non** scende nei `GroupDisplayItem`. Se la chiave non esiste, cerca nella stessa connessione (`HwInfoRemoteIndex`), nell'ordine di HWiNFO, la prima lettura con `NameDefault == SensorName`, e copia `Id`, `Instance`, `EntryId`. Nomi ripetuti in gruppi diversi prendono il primo. L'unico momento in cui avviene è l'importazione: non all'avvio.

**Importazione da AIDA64** (`SensorMapping.FindMatchingIdentifier`, `SensorMapping.cs:35-135`). Restituisce l'`Identifier` di un sensore LHM oppure `null`.

1. Chiave vuota → `null`.
2. Tabella fissa (`:11-33`):

| Chiave | Grandezza | Hardware | Chiave | Grandezza | Hardware |
|---|---|---|---|---|---|
| `FCPU` | Fan | Motherboard | `SGPU1UTI` | Load | GpuNvidia |
| `TCPU` | Temperature | Cpu | `SGPU1USEDDEMEM` | SmallData | GpuNvidia |
| `TGPU1GPU2` | Temperature | GpuNvidia | `TGPU1` | Temperature | GpuNvidia |
| `PCPUPKG` | Power | Cpu | `PGPU1` | Power | GpuNvidia |
| `VCPU` | Voltage | Cpu | `SMEMUTI` | Load | Memory |
| `SCPUCLK` | Clock | Cpu | `SUSEDMEM` | Data | Memory |
| `TCPUDIO` | Temperature | Cpu | `SFREEMEM` | Data | Memory |
| `FGPU1` | Fan | GpuNvidia | `SVMEMUSAGE` | Load | GpuNvidia |
| `SGPU1CLK` | Clock | GpuNvidia | `TVRM` | Temperature | Motherboard |
| `SCPUUTI` | Load | Cpu | `TDIMMTS2` | Temperature | Memory |

3. Altrimenti si deduce la grandezza dalla prima lettera: `T` Temperature, `F` Fan, `P` Power, `V` Voltage, `S` Load (`:52-69`); poi il suffisso, se c'è, vince: `CLK` Clock, `UTI` Load, `SPEED` Frequency, `MUL` Factor, `RATE` Throughput (`:71-87`).
4. L'hardware si deduce dal testo dopo la prima lettera: `CPU`, `MOBO`, `GPU` (→ GpuNvidia), `MEM` o `DIMM` (→ Memory), `HDD` (→ Storage), `NIC` (→ Network) (`:89-112`).
5. Si scorre `GetOrderedList()` e si prende il primo sensore con grandezza e hardware uguali. «GpuNvidia» accetta anche `GpuAmd`, ma non le GPU Intel (`:118-125`). Sono esclusi i nomi `Bus Speed`, `Core Max`, `CPU Core Max` (`:128`).

Se Libre è spento durante l'importazione l'elenco è vuoto e ogni sensore diventa `unknown`.

Altri casi:

- se la grandezza o l'hardware non si deducono (prima lettera diversa, testo non riconosciuto), nessun sensore corrisponde e il risultato è `null`;
- il confronto usa il tipo dell'hardware **a cui il sensore appartiene direttamente** (`:119-123`). I sensori di un componente figlio hanno il tipo del figlio: le chiavi mappate su `Motherboard` (`FCPU`, `TVRM`, `?MOBO…`) non trovano quindi i sensori di un figlio `SuperIO`. Da non «correggere» senza deciderlo: cambia il risultato dell'importazione;
- negli elementi importati `SensorName` è la **chiave AIDA64** (per esempio `TCPU`), non il nome del sensore (`SharedModel.SensorPanelImport.cs:173`, `:204`, `:337`, `:377`), e `SensorType` è `Libre` anche con id `unknown`. Nel testo `Unit` = `UNT`, mentre `ShowUnit` e `OverrideUnit` valgono entrambi `SHWUNT == 1` (`:341-343`).

### 3.7 Dal valore al testo (`SensorDisplayItem`)

**Testo** (`EvaluateText`, `:408-538`), nell'ordine:

1. nessuna lettura → `-`;
2. unità mostrata = `Unit` dell'elemento se `OverrideUnit`, altrimenti quella del sensore (`:411`);
3. se `ValueText` non è vuoto, si usa quello e si saltano i passi numerici (`:413-416`);
4. si sceglie Now, Min, Max o Avg secondo `ValueType`;
5. modificatori (`:438-452`): con `DivisionToggle` `v / MultiplicationModifier + AdditionModifier` (se il divisore è 0, solo la somma); altrimenti `v * MultiplicationModifier + AdditionModifier`. Predefiniti: moltiplicatore 1, somma 0;
6. se `AbsoluteAddition` (predefinito **`true`**) si prende il valore assoluto (`:454-457`);
7. se `AutoScale`, si riscala (vedi sotto);
8. decimali:

| Caso | Formato | Righe |
|---|---|---|
| `OverridePrecision`, `Precision` 1 / 2 / 3 | `0.0` / `0.00` / `0.000` | 465-477 |
| `OverridePrecision`, altri valori | intero, arrotondato **per difetto** (`Math.Floor`) | 478-480 |
| riscalato, modulo < 10 | `0.00` | 486-488 |
| riscalato, modulo < 100 | `0.0` | 489-490 |
| riscalato, altrimenti | `0` | 491 |
| unità originale `gb` | `0.0` | 497-499 |
| unità originale `kb/s`, `mb/s`, `mbar/min`, `mbar` | `0.00` | 500-505 |
| unità originale `v` | `0.000` | 506-508 |
| tutto il resto | `0` | 509-511 |

   L'unità originale è quella **del sensore**, in minuscolo, non quella sostituita (`:495`);

9. `ShowThousandsSeparator`: rilegge il testo con cultura invariante e lo riscrive con le virgole delle migliaia e gli stessi decimali (`:516-524`);
10. `ShowUnit` (predefinito `true`): accoda l'unità, con uno spazio se `SeparateUnitWithSpace` (`:526-529`). Lo spazio viene aggiunto anche se l'unità è vuota, quindi resta in coda al testo e conta nella misura;
11. `ShowName`: antepone `Name` e uno spazio (`:531-534`).

I passi 9-11 valgono anche per i testi dei plugin.

**Colore** (`:343-394`): si valuta solo se `Threshold1 > 0` o `Threshold2 > 0`. Stessi modificatori e valore assoluto del testo, ma **senza** riscalatura. `Threshold2` ha la precedenza; il confronto è `>=`. Una soglia a 0 o negativa è spenta.

**Riscalatura automatica** (`:540-650`)

- prefissi: `m` 0,001; vuoto 1; `K` 10³; `M` 10⁶; `G` 10⁹; `T` 10¹²; `P` 10¹⁵;
- unità di base: `B/s`, `Hz`, `Pa`, `B`, `W`, `V`, `A`, confrontate senza badare alle maiuscole;
- prima si prova l'unità nuda (così `Pa` è pascal), poi prefisso più unità. I prefissi distinguono maiuscole e minuscole, tranne `K` che accetta `k`;
- si porta il valore all'unità base, si sale finché è ≥ 1000 e si scende finché è < 1; le unità in byte non scendono sotto `B`;
- valore 0, NaN, infinito o unità sconosciuta: nessuna riscalatura; i decimali tornano a dipendere dall'unità originale;
- l'unità di partenza è quella **mostrata** (`:462`): con `OverrideUnit` si riscala a partire dal testo scritto dall'utente, dopo i modificatori;
- il prefisso prodotto è sempre maiuscolo tranne `m`: `kB/s` diventa `KB/s` anche quando il valore non cambia ordine di grandezza (`:593`);
- il prefisso `m` è milli: `mb/s` scritto in minuscolo vale 0,001 B/s, non mega (`:621-646`).

Esempio dal commento del codice: 1500 `MB/s` diventa 1,5 `GB/s` (`:556`); con la tabella dei decimali il testo è `1.50GB/s`.

**Immagine da sensore** (`SensorImageDisplayItem.cs:153-183`): visibile se `Threshold1 <= valore <= Threshold2`; nascosta se non c'è lettura. Rispetta `ValueType`. Non ha modificatori: confronta il valore grezzo. Un sensore di testo o tabella vale 0.

**Gauge** (`GaugeDisplayItem.cs:264-335`): usa sempre `ValueNow`, ignora `ValueType`. Indice = `round(((v - MinValue) / (MaxValue - MinValue) * 100) / (100 / (n - 1)))`, limitato tra 0 e n-1. Senza lettura, o con una sola immagine, mostra la prima (`:271-284`). `Math.Round` qui arrotonda la metà al pari. Con `AnimationSpeed` maggiore di 0 l'indice non salta: si avvicina al bersaglio di al più `AnimationSpeed` × secondi trascorsi per disegno (1/60 s al primo), e quando cade tra due immagini restituisce entrambe più la frazione di dissolvenza (`:292-334`). Senza immagini non restituisce nulla (`:270`). Con `MaxValue == MinValue` la divisione dà NaN o infinito, convertito in intero prima del limite (`:288-290`): vedi la trappola 11 in 6.5.

**URL da sensore** (`HttpImageDisplayItem.cs:119-132`): l'indirizzo è `ValueText`, quindi con HWiNFO, Libre e i sensori numerici dei plugin è sempre `null`. Lo riempiono i testi dei plugin e, tecnicamente, anche le tabelle, il cui `ValueText` è la prima riga (`SensorReader.cs:49`): non è un indirizzo utile, ma il codice ci prova.

**Tabella** (`TableSensorDisplayItem.cs:50-53`): legge sempre dai plugin, qualunque sia `SensorType`. Se la lettura manca o non è una tabella, il pannello disegna il testo fisso `Invalid sensor` (`TableSensorDisplayItem.cs:89-92`, `PanelDraw.cs:218-236`), non `-`.

**Testo nell'albero** (`DoubleExtensions.cs:11-24`): interi senza decimali, altrimenti due decimali togliendo gli zeri finali.

**Cultura.** `string.Format` senza cultura usa quella di Windows (`SensorDisplayItem.cs:470-510`) e il repo non la imposta mai: la ricerca di `CurrentCulture`, `DefaultThreadCurrent` e `InvariantGlobalization` non trova nulla. Su un Windows italiano il testo è quindi `12,5`. Se è attivo il separatore delle migliaia, la rilettura invariante interpreta la virgola come separatore e produce `125`: è un errore presente oggi, da non copiare. La stessa causa tocca gli alberi: `ToFormattedString` toglie gli zeri e poi il **punto** finale (`DoubleExtensions.cs:22`), quindi con la virgola decimale un valore come 5,001 si legge `5,`.

### 3.8 Storico per i grafici (`GraphDraw.cs`)

- Tre dizionari di code, uno per fonte, con le stesse chiavi dei sensori (`:25-27`). La coda nasce la prima volta che un grafico, una barra o una ciambella viene disegnato (`:84-127`, `:203-214`); da lì in poi non viene mai tolta.
- Il campionamento è innescato **dal disegno**: quando sono passati più di `TargetGraphUpdateRate` ms (predefinito **1000**, `Settings.cs:176`) si aggiunge un campione a tutte le code e si azzera il cronometro (`:131-195`). Se nessun pannello disegna grafici, non si campiona.
- Massimo **4096** campioni per coda (`:146`, `:164`, `:183`).
- Sensore mancante: HWiNFO e Libre accodano **0** (`:140-144`, `:159-162`); i plugin non accodano nulla (`:177-181`).
- Si accoda sempre `ValueNow`: `ValueType` non ha effetto su grafici, barre e ciambelle.
- La barra legge il valore corrente (`:431-436`), la ciambella l'ultimo campione della coda (`:534`), il grafico gli ultimi campioni. Senza lettura la barra usa 0.
- Finché la coda è vuota, grafico e ciambella non disegnano **nulla**, nemmeno lo sfondo; la barra sì (`:216-219`). La coda nasce vuota, quindi un grafico nuovo resta invisibile fino al primo campionamento. Con un sensore di plugin mancante, o di testo, resta invisibile finché non arriva un numero.
- Le soglie si confrontano (`>=`, la seconda prima della prima) col valore grezzo; un valore `null` è spento, ma 0 è una soglia **valida**, al contrario di `SensorDisplayItem` (`:581-594`). Valgono per grafico e barra; la ciambella le ignora e usa sempre `Color` (`:546`).
- Un'impostazione `TargetGraphUpdateRate` di 0 o negativa campiona quasi a ogni disegno: non c'è un minimo (`:133`).

Il disegno vero e proprio e la scala automatica (`ResolveAutoRange`, `:37-77`) appartengono alla zona del rendering.

### 3.9 Alberi della pagina Design

Tutti e tre si aggiornano ogni secondo (`HwInfoSensors.xaml.cs:20`, `LibreSensors.xaml.cs:20`, `PluginSensors.xaml.cs:19`) e ricostruiscono i nodi solo se **cambia il numero** dei sensori; in quel giro aggiungono, non tolgono (`HwInfoSensors.xaml.cs:112-114`, `LibreSensors.xaml.cs:92-94`, `PluginSensors.xaml.cs:91-93`). L'albero HWiNFO però si **svuota e si ricostruisce** a ogni cambio della connessione scelta (`HwInfoSensors.xaml.cs:164-171`), anche quando il cambio nasce dall'aggiornamento dell'elenco delle connessioni (`:79-102`: si tiene la scelta precedente, altrimenti il locale, altrimenti la prima). I timer girano solo mentre la scheda è caricata (`:34-52`). Valore e unità si rileggono solo per il sensore selezionato (`:186-189`); se la lettura manca restano gli ultimi mostrati (`TreeItem.cs:174-183`).

| | HWiNFO | Libre | Plugin |
|---|---|---|---|
| Radice | gruppo, `NameDefault`; per i remoti senza il prefisso `[...] ` (`:122-132`) | `Hardware.Parent` se c'è, altrimenti `Hardware` (`:98-100`) | plugin |
| Livello 2 | tipo di lettura; `Other` e `None` stanno direttamente sotto la radice (`:139-152`) | grandezza (`:111-117`) | contenitore |
| Foglia | `NameDefault` (`:158`) | `sensor.Name` (`:123`) | nome della voce |
| Dettagli | `Id`, `Instance`, `Entry Id` in esadecimale `0x…` (`HwInfoSensors.xaml:108-139`, `Int32ValueConverter.cs:15-18`) | `Sensor Id` (`LibreSensors.xaml:102`) | `Sensor Id`, cioè il percorso `/plugin/…` (`PluginSensors.xaml:96-101`) |

I nomi personalizzati in HWiNFO (`NameCustom`) non sono mai mostrati.

**Icone Libre** (`TreeItem.cs:50-68`): `Cpu` cpu, `GpuNvidia` nvidia, `GpuAmd` amd, `GpuIntel` intel, `Storage` hdd, `Motherboard` mainboard, `SuperIO` e `EmbeddedController` chip, `Memory` ram, `Network` nic, `Cooler` fan, `Psu` power-supply, `Battery` battery, altri empty (tutti `.png` in `InfoPanel/Resources/Images/Libre/`). Icona della grandezza: nome dell'enum in minuscolo + `.png` (`:80`); non tutte esistono, per esempio mancano `smalldata.png` ed `energy.png`.

**Icone HWiNFO**: dedotte dal nome del gruppo con una catena di ricerche testuali, predefinita `chip.png` (`TreeItem.cs:93-121`); per categoria in `:133-146`.

**Azioni** (`SensorActions.xaml.cs`): testo, barra, ciambella, grafico, gauge, immagine da sensore (100×100), sostituzione. I testi ereditano carattere, dimensione e colore dal profilo. Con Libre, scegliere un **componente** invece di un sensore aggiunge un testo fisso col suo nome (`:73-82`). Solo per i plugin: «immagine HTTP» e «tabella», quest'ultima con `TableFormat` preso dal plugin (`PluginSensors.xaml.cs:144-169`). La sostituzione cambia anche `Name`, sovrascrivendo l'etichetta dell'utente (`:141`); nei testi cambia anche `Unit`, ma non `OverrideUnit` (`:148`, `:200`, `:240`). Il pulsante è attivo per tutti e sei i tipi con sensore (`IsSensorConverter.cs:12-17`), però una tabella si può sostituire solo dalla scheda Plugin (`:270-280`): dalle altre due il clic non fa nulla. Il pulsante «tabella» è attivo solo se il sensore scelto è una tabella (`PluginSensors.xaml:139-142`).

**Etichetta della fonte** (`SensorSourceConverter.cs:19-26`): `HWiNFO Remote Sensor {n}` se l'indice è ≥ 0, `HWiNFO Sensor`, `Libre Sensor`, `Plugin Sensor`.

### 3.10 Nomi dei monitor (`DisplayNameHelper.cs`)

Non riguarda i sensori ma è nel perimetro. Associa il nome GDI (`\\.\DISPLAY2`) al nome commerciale preso dall'EDID, per il menu di scelta del monitor (`ProfilesViewModel.cs:71-88`).

Sequenza: `GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS = 2)` → `QueryDisplayConfig` → per ogni percorso `DisplayConfigGetDeviceInfo` due volte, tipo 1 (nome della sorgente) e tipo 2 (nome del monitor) (`:18-20`, `:95-145`). Ogni errore produce una mappa vuota o salta quel monitor. Chiavi senza distinzione tra maiuscole e minuscole; vince il primo nome trovato (`:97`, `:136`). Il crate di binding a Windows fornisce già queste strutture, non serve ridichiararle.

## 4. Inventario delle funzioni

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| 04-01 | Apertura della memoria condivisa locale di HWiNFO | sì | `HWHash.cs:94-138`, `:253-274` | sì: file mapping `Global\` |
| 04-02 | Scoperta dei PC remoti, con nuova ricerca ogni 5 giri | sì | `HWHash.cs:140-173`, `:186-191` | sì: file mapping |
| 04-03 | Lettura di intestazione, gruppi e letture | no | `HWHash.cs:300-371`, `:654-710` | solo per l'accesso alla memoria |
| 04-04 | Rilevamento della memoria «DEAD» e ricollegamento | sì | `HWHash.cs:199-245`, `:276-298` | sì |
| 04-05 | Registro delle letture HWiNFO con ordine originale | no | `HWHash.cs:373-434`, `:507-514` | no |
| 04-06 | Elenco delle connessioni con nome leggibile | sì | `HWHash.cs:528-565` | no |
| 04-07 | Stato «HWiNFO disponibile» che scopre le istruzioni | sì | `HWHash.cs:126`, `:133`; `DesignPage.xaml:72-83` | no |
| 04-08 | Servizio LHM: apertura, ciclo da 2 s, chiusura | sì | `LibreMonitor.cs:40-124` | sì: LHM, driver |
| 04-09 | Attivazione e intervallo dei dischi SMART | sì | `LibreMonitor.cs:51-62` | sì: LHM |
| 04-10 | Unità delle grandezze LHM | sì | `LibreMonitor.cs:135-160` | no |
| 04-11 | Ordinamento dei sensori LHM | sì | `LibreMonitor.cs:126-130` | no |
| 04-12 | Riavvio di LHM al cambio delle impostazioni | sì | `ConfigModel.cs:417-434` | no |
| 04-13 | Impostazioni Libre e valori predefiniti | sì | `Settings.cs:54-61`; `SettingsPage.xaml:470-598` | no |
| 04-14 | Rilevamento di PawnIO e testo di stato | sì | `PawnIoHelper.cs:32-88` | sì: registro |
| 04-15 | Installazione di PawnIO con richiesta di elevazione | sì | `PawnIoHelper.cs:94-182` | sì: ShellExecute `runas` |
| 04-16 | Proposta di installare PawnIO all'avvio | sì | `App.xaml.cs:511-574` | sì |
| 04-17 | Controllo di PawnIO dalle impostazioni e riavvio di LHM | sì | `SettingsPage.xaml.cs:82-158` | sì |
| 04-18 | Lettura unificata delle tre fonti | no | `SensorReader.cs:13-53` | no |
| 04-19 | Campi di collegamento nei cinque tipi di elemento e nella tabella | sì | `SensorDisplayItem.cs:9-97` e omologhi | no |
| 04-20 | Scelta Now, Min, Max, Average | sì | `ISensorItem.cs:6-9`; `SensorDisplayItem.cs:422-436` | no |
| 04-21 | Modificatori: moltiplica o dividi, somma, valore assoluto | sì | `SensorDisplayItem.cs:438-457` | no |
| 04-22 | Decimali automatici per unità e decimali scelti | sì | `SensorDisplayItem.cs:465-513` | no |
| 04-23 | Riscalatura automatica dei prefissi | sì | `SensorDisplayItem.cs:540-650` | no |
| 04-24 | Migliaia, unità, spazio, nome | sì | `SensorDisplayItem.cs:516-534` | no |
| 04-25 | Colori a due soglie | sì | `SensorDisplayItem.cs:343-394` | no |
| 04-26 | Immagine visibile entro un intervallo | sì | `SensorImageDisplayItem.cs:153-183` | no |
| 04-27 | Indice dell'immagine del gauge dal valore | sì | `GaugeDisplayItem.cs:264-335` | no |
| 04-28 | URL dell'immagine da un sensore di testo | sì | `HttpImageDisplayItem.cs:119-132` | no |
| 04-29 | Storico dei campioni per i grafici | sì | `GraphDraw.cs:84-195` | no |
| 04-30 | Ricollegamento per nome all'importazione | sì | `SharedModel.cs:1131-1203` | no |
| 04-31 | Corrispondenza delle chiavi AIDA64 | sì | `SensorMapping.cs:11-135` | no |
| 04-32 | Albero dei sensori HWiNFO con dettagli | sì | `HwInfoSensors.xaml.cs:54-189` | no (WPF) |
| 04-33 | Albero dei sensori Libre | sì | `LibreSensors.xaml.cs:59-145` | no (WPF) |
| 04-34 | Albero dei sensori dei plugin | sì | `PluginSensors.xaml.cs:58-140` | no (WPF) |
| 04-35 | Icone per hardware, categoria e nome | sì | `TreeItem.cs:50-146` | no |
| 04-36 | Aggiunta di un elemento da un sensore | sì | `SensorActions.xaml.cs:37-101`, `:283-500` | no |
| 04-37 | Sostituzione del sensore di un elemento | sì | `SensorActions.xaml.cs:103-281` | no |
| 04-38 | Aggiunta di tabella e immagine HTTP da plugin | sì | `PluginSensors.xaml.cs:144-169` | no |
| 04-39 | Etichetta della fonte e id esadecimali | sì | `SensorSourceConverter.cs:19-26`; `Int32ValueConverter.cs:15-18` | no |
| 04-40 | Identificatore e registro dei sensori dei plugin | no | `PluginProcessManager.cs:312-359` | no |
| 04-41 | Nomi commerciali dei monitor | sì | `DisplayNameHelper.cs:95-145` | sì: user32 |
| 04-42 | Linux: catalogo hwmon e zone termiche con id stabili | sì | `[L] HwmonCatalogScanner.cs:25-89` | no: sysfs |
| 04-43 | Linux: derivazione dell'identità dell'hardware | no | `[L] HwmonIdentity.cs:26-199` | no: sysfs |
| 04-44 | Linux: risoluzione e migrazione dei vecchi id | sì | `[L] SensorIdResolver.cs:22-102`; `SensorBindingMigration.cs:25-88` | no |
| 04-45 | Linux: lettura dei soli sensori richiesti | no | `[L] SensorDemand.cs:64-141` | no |
| 04-46 | Linux: potenza dai contatori di energia | sì | `[L] HwmonMonitor.cs:212-228` | no |
| 04-47 | Linux: CPU, memoria, carico, uptime, processi | sì | `[L] LinuxSystemSensors.cs:146-271`, `:358-372`, `:570-651` | no: /proc |
| 04-48 | Linux: dischi, rete, filesystem, batteria, RAPL | sì | `[L] LinuxSystemSensors.cs:273-356`, `:374-568`, `:653-729` | no: /proc, sysfs |
| 04-49 | Linux: NVIDIA con NVML | sì | `[L] NvmlMonitor.cs:47-520` | no: libnvidia-ml |
| 04-50 | Linux: hotspot, VRAM e tensione NVIDIA con NvAPI | sì | `[L] NvApi.cs:69-240` | no: libnvidia-api |
| 04-51 | Linux: AMD con ROCm SMI | sì | `[L] RocmSmiMonitor.cs:32-318` | no: librocm_smi64 |
| 04-52 | Linux: Intel i915 e xe | sì | `[L] IntelGpuMonitor.cs:80-564` | no: perf, sysfs |
| 04-53 | Linux: VRAM Intel xe | sì | `[L] XeMemoryQuery.cs:80-108` | no: ioctl DRM |
| 04-54 | Linux: uso per motore Intel xe | sì | `[L] XeFdinfoEngines.cs:43-142` | no: fdinfo |

**54 funzioni**, di cui 41 su Windows (04-01 … 04-41) e 13 solo Linux.

## 5. Cosa cambia nel port Linux

HWiNFO e LHM non esistono; al loro posto c'è una quarta fonte, `Hwmon`, che riusa il campo XML `LibreSensorId`. Gli elementi `HwInfo` e `Libre` di un profilo Windows restano leggibili ma non danno valori: vanno ricollegati a mano (`[L] README.md:426-433`). `FindMatchingIdentifier` torna sempre `null` (`[L] SensorMapping.cs:5-10`).

### 5.1 Architettura

`SensorReader` diventa un punto di innesto: le fonti si registrano all'avvio (`[L] SensorReader.cs:42-50`, `[L] AppHost.cs:234-236`). È la forma da copiare in Rust.

`HwmonMonitor` ha **un solo thread** che legge e riscandisce in serie (`[L] HwmonMonitor.cs:103-126`): lettura con periodo `TargetGraphUpdateRate` (`[L] AppHost.cs:332`), nuova scansione ogni **10 s** (`:32`), prima lettura di tutto e sincrona con l'avvio (`:57-73`, `:107`). Orologio e filesystem sono iniettabili: è ciò che rende i test deterministici.

Un errore di scansione conserva il catalogo precedente (`:159`). Un valore illeggibile o non finito **toglie** la lettura (`:185-190`), quindi a video compare `-` e non l'ultimo numero: comportamento migliore di quello Windows. Vale per hwmon e zone termiche, per i dischi (`[L] LinuxSystemSensors.cs:309-311`, `:725-727`) e per le GPU NVIDIA e AMD (`[L] NvmlMonitor.cs:429-430`, `[L] RocmSmiMonitor.cs:196-197`). **Non** vale per le altre letture di sistema (rete, filesystem, alimentazione, RAPL) né per Intel: `UpdateSensor` le scrive e nessuno le toglie, quindi una scheda di rete staccata conserva l'ultimo valore.

Media: `(min + max) / 2`, non una vera media (`:201`).

### 5.2 Identificatori stabili

Grammatica (`[L] SensorId.cs:86-122`):

```
hwmon/v1/<chip>/<ancora>[~<secondaria>]/<canale>
thermal/v1/<ancora>[~<secondaria>]/temp
system/<disk|block|gpu|amdgpu>/<ancora>[~<secondaria>]/<metrica>
ancora = tipo+token{+token}
```

- tipi di ancora: `nvme-serial`, `block-wwid`, `block-serial`, `gpu-uuid`, `usb-serial`, `usb-port`, `pci`, `platform`, `type`, `i2c`, `name` (`:13-14`); secondarie: `pci`, `acpi`, `of`, `port`, `role`, `adapter`, `meta` (`:15-16`);
- canali: `temp|fan|in|curr|power|energy|freq|humidity` più indice senza zeri iniziali (`:11`);
- token: UTF-8 con escape percentuale maiuscolo per tutto ciò che non è `[A-Za-z0-9._-]`; codificati anche il punto finale, `.`/`..` e l'iniziale dei nomi riservati di Windows (`:47-63`); l'analisi pretende la forma canonica (`:117`);
- `iwlwifi_N` → `iwlwifi`, `r8169_…` → `r8169` (`:38-44`).

Priorità dell'ancora (`[L] HwmonIdentity.cs:68-167`): NVMe per seriale → disco per WWID o seriale → client I²C → USB per seriale o porta → zona termica (dagli antenati) → PCI → piattaforma → zona termica **con lo stesso nome di chip** fuori dagli antenati (`:158-165`) → nome. Un chip `drivetemp`, o con un proprietario SCSI o a blocchi, non arriva mai a USB o PCI: se il disco non ha identità passa subito al nome (`:89-112`). Il client I²C vince sull'USB solo se è più vicino al sensore (`:117`). Con «nome», la parte secondaria è `meta+` seguita dall'etichetta del chip o, se manca, dall'elenco ordinato dei canali con le loro etichette (`:194-199`). Seriali `unknown`, `none`, `n/a` o vuoti sono scartati (`:19-20`). Identità identiche sono «ambigue» e **non collegabili** (`[L] SensorCatalog.cs:80-85`); lo sono anche un proprietario con più dischi (`:108-109`) e un hwmon termico che non ha esattamente un canale `temp` (`:134-145`, `:158-165`).

Il risolutore (`[L] SensorIdResolver.cs:41-102`) prova: id esatto; alias di sistema dell'avvio corrente; vecchio `hwmonN/…` solo se chip, canale ed etichetta indicano un solo sensore; ricerca per chip, canale ed etichetta con un solo candidato. Una posizione debole non viene mai spostata su un altro dispositivo (`:62-64`). Cache fino a 4096 riferimenti (`:11`).

Metadati nel profilo: elemento facoltativo `HardwareSensorIdentity` con `ChipName`, `ChannelLabel`, `OriginalId` (`[L] HardwareSensorIdentity.cs:6-15`).

### 5.3 Fonti

**hwmon** (`[L] HwmonCatalogScanner.cs:16-23`): `*_input` in `/sys/class/hwmon/hwmonN`

| Prefisso | Categoria | Unità | Divisore |
|---|---|---|---:|
| `temp` | Temperature | °C | 1000 |
| `fan` | Fan | RPM | 1 |
| `in` | Voltage | V | 1000 |
| `curr` | Current | A | 1000 |
| `power` | Power | W | 1000000 |
| `freq` | Frequency | MHz | 1000000 |
| `humidity` | Humidity | % | 1000 |
| `energy` | Power (derivata) | W | 1000000 |

`energy` si usa solo se il chip non espone `power` (`:61-64`) ed è escluso dal calcolo dell'identità (`:66-68`). La potenza è la media su **5 s** (`[L] HwmonMonitor.cs:35`); un contatore che torna indietro azzera i campioni, e un campione più vecchio di 10 s si scarta (`:213-228`). Zone termiche: `temp` diviso 1000.

**/proc e sysfs** (`[L] LinuxSystemSensors.cs`)

| Id | Fonte | Formula | Righe |
|---|---|---|---|
| `system/cpu/total`, `system/cpu/core{n}` (%) | `/proc/stat` | 1 − (idle + iowait)/totale tra due letture | 146-198 |
| `system/cpu/freq/core{n}` (MHz) | `/proc/cpuinfo` | `cpu MHz` | 201-218 |
| `system/cpufreq/core{n}`, `system/cpufreq/governor` | `scaling_cur_freq`, `scaling_governor` | kHz/1000 | 570-594 |
| `system/memory/*` (GB, %) | `/proc/meminfo` | kB/1048576; usata = totale − disponibile | 221-271 |
| `system/disk/{ancora}/read_speed`, `write_speed` (MB/s) | `/proc/diskstats` campi 5 e 9 | settori × 512 / 2²⁰ / s | 273-313 |
| `system/block/{ancora}/*` | `/sys/class/block/*/stat` | profondità della coda, IOPS, latenza | 679-729 |
| `system/network/{if}/rx_speed`, `tx_speed` (MB/s) | `/proc/net/dev` | byte / 2²⁰ / s, esclusa `lo` | 315-356 |
| `system/network/{if}/link_speed`, `state` | `/sys/class/net` | Mbps, testo | 653-677 |
| `system/load/{1,5,15}min` | `/proc/loadavg` | diretto | 358-372 |
| `system/power/{nome}/*` | `/sys/class/power_supply` | `power_now` µW, oppure corrente × tensione | 374-429 |
| `system/rapl/…/power` (W) | `/sys/class/powercap/intel-rapl:*` | ΔµJ/s, con giro del contatore | 431-521 |
| `system/filesystem/{nome}/*` (GB, %) | `/proc/mounts` + `statvfs` | solo dispositivi `/dev/` | 523-568 |
| `system/uptime/{seconds,hours,days}` | `/proc/uptime` | diretto | 596-610 |
| `system/processes/{count,threads}` | `/proc/*/task` | conteggio | 612-651 |

**NVIDIA** (`[L] NvmlMonitor.cs`): libreria `nvidia-ml`, 20 metriche fisse più `fan{n}_rpm` (`:434-456`, `:477-479`), con id `system/gpu/gpu-uuid+…~pci+…/<metrica>`. Se manca il driver riprova dopo 60 s (`:32`). Solo i codici 1, 9, 15, 16, 18 significano sessione persa (`:255-261`); gli altri saltano la singola metrica. Limitazioni termiche: maschera `0x60`; di potenza: `0x84` (`:337-338`).

**NvAPI** (`[L] NvApi.cs`): hotspot, VRAM e tensione da `libnvidia-api.so.1`, con query id e strutture alle righe 19-36 e 271-339. Il commento dice che è lo stesso meccanismo di `nvapi.dll` su Windows (`:9-11`). Su Blackwell l'hotspot richiede `CAP_SYS_ADMIN`: si prova una volta sola (`[L] NvmlMonitor.cs:177-191`).

Dettagli che servono a riscriverla (`[L] NvApi.cs`; dimensioni calcolate dalle dichiarazioni):

| Struttura | Byte | Campo `version` | Righe |
|---|---:|---|---|
| termica: `version` u32, `mask` i32, 40 × i32 | 168 | `168 \| (2 << 16)` = `0x200A8` | 273-286 |
| tensione: `version` u32, 32 byte, `railId` u32, µV u32, 32 byte | 76 | `76 \| (1 << 16)` = `0x1004C` | 296-314 |
| registro: `version` u32, `opCount` u32, 256 × 24 byte | 6152 | `6152 \| (1 << 16)` = `0x11808` | 316-339 |

- temperature = valore / 256 (divisione intera), valide solo tra 1 e 254 (`:288-293`); posizioni 9 hotspot, 15 VRAM, 10 VRAM su Blackwell (`:31-33`); su Blackwell la posizione 9 dà la temperatura del bordo e non va usata (`:173-179`);
- la maschera si trova chiedendo un bit alla volta: al primo bit rifiutato vale `(1 << bit) - 1`, altrimenti 0 (`:155-171`);
- registro hotspot Blackwell `0xad0aa0`, flag `1 | 4 | 16`, valore `(raw & 0xFFFF) / 256` (`:34-36`, `:205-212`); Blackwell = architettura NVML ≥ 10 (`[L] NvmlMonitor.cs:163-172`);
- gli stati -4, -6, -8, -10, -220, -221 significano sessione persa, gli altri solo «dato non disponibile» (`:242-249`).

La struttura NVML dei giri della ventola ha `version = 12 | (1 << 24)` (`[L] NvmlMonitor.cs:664-672`); al massimo 8 ventole per scheda (`:116`, `:366`).

**AMD** (`[L] RocmSmiMonitor.cs`): `rocm_smi64`, 13 metriche (`:257-272`); frequenze da `pp_dpm_sclk` e `pp_dpm_mclk`, riga che finisce con `*` (`:230-255`).

**Intel** (`[L] IntelGpuMonitor.cs`): i915 con `perf_event_open` (syscall 298, solo x86_64, `:586-589`) e sysfs; xe con `tile*/gt*/freq0` e `gtidle/idle_residency_ms` (`:148-197`, `:404-437`). Id `system/igpu/…`, prima scheda per indirizzo PCI. VRAM con ioctl `0xC0286440` (`[L] XeMemoryQuery.cs:25-33`). Uso per motore facoltativo, spento, perché ogni lettura sveglia la GPU (`[L] IntelGpuMonitor.cs:54-55`).

- i915: il tipo PMU si legge da `/sys/bus/event_source/devices/i915_<pci con _>/type`, poi da `i915/type` (`:199-220`). `config`: motore `(classe << 12) | (istanza << 4)`, frequenza effettiva `0x100000`, richiesta `0x100001`, RC6 `0x100003` (`:596-622`); struttura `perf_event_attr` di 112 byte, `pid = -1`, `cpu = 0` (`:259-273`);
- uso = 100 − percentuale di RC6 (i915, `:338-349`) o di inattività (xe, `:426-436`), limitata a 0-100; dopo un azzeramento del contatore si salta un campione (`:466-474`);
- su i915 `system/igpu/frequency` viene scritto due volte per giro: prima col valore grezzo del contatore PMU, poi con quello di sysfs (`:328-331`, `:391-394`), quindi minimo e massimo mescolano le due fonti. Il commento dice che il contatore dà MHz (`:224`); *conoscenza esterna, da verificare*: nel kernel è un valore cumulativo, e in quel caso senza sysfs il numero mostrato è sbagliato. In Rust conviene usare solo sysfs, o dividere la differenza per il tempo;
- VRAM xe: risposta con intestazione di 8 byte e regioni di 88; classe u16 a +0 (1 = VRAM), totale u64 a +8, usata u64 a +16; usata = 0 significa «non comunicata» (`[L] XeMemoryQuery.cs:24-34`, `:80-96`);
- motori xe: ricerca di nuovi processi ogni 5 s, riesame completo ogni 30 s (`[L] XeFdinfoEngines.cs:27-28`); uso = somma dei Δcicli/Δtotale per cliente, diviso la capacità della classe (`:83-101`).

### 5.4 Lettura a richiesta

`SensorDemand` raccoglie gli id usati dai profili attivi o disegnati negli ultimi 30 s (`[L] AppHost.cs:246-272`). Il filtro vale per hwmon e zone termiche (`[L] HwmonMonitor.cs:177`), dischi, GPU NVIDIA e AMD (`[L] LinuxSystemSensors.cs:286`, `:685`, `:733`; `[L] NvmlMonitor.cs:277`; `[L] RocmSmiMonitor.cs:122`), i motori Intel xe (`[L] IntelGpuMonitor.cs:450`) e i plugin. **CPU, memoria, rete, carico, batteria, RAPL, filesystem, uptime, processi e il resto di Intel si leggono sempre**, a ogni giro (`[L] LinuxSystemSensors.cs:126-138`): il conteggio dei thread, che apre `/proc/*/task` per ogni processo, è il più costoso, e in Rust conviene filtrare anche questi. Con un albero dei sensori aperto si legge tutto (`[L] SensorDemand.cs:54-58`). Ricalcolo al massimo una volta al secondo, salvo cambio di catalogo (`:64-97`). Se la raccolta fallisce o si riferisce a un catalogo superato, si legge tutto (`:99-106`). Windows non ha nulla di simile.

Anche i plugin Linux seguono la richiesta: gli aggiornamenti si sospendono (`[L] PluginMonitor.cs:381`) e un plugin a intervallo non richiesto da **5 minuti** viene fermato, conservando le voci con l'ultimo valore (`:228-294`). Su Windows i plugin girano in processi separati e sempre: per la prima fase vale Windows.

### 5.5 Differenze nei grafici e nel testo

Le code inutilizzate da 300 s vengono tolte (`[L] GraphDraw.cs:30`, `:106-114`) e un sensore mancante non accoda zeri (`:166-173`). Altre due divergenze: con la coda vuota un grafico hwmon disegna comunque lo sfondo, e solo quelli dei plugin restano invisibili (`:242-243`), mentre Windows non disegna in nessun caso; e per i plugin Linux accoda qualunque lettura, testi compresi, con valore 0 (`:182-187`), mentre Windows accetta solo i sensori numerici (`GraphDraw.cs:177`). Sul primo punto il comportamento Linux è più recente e più sensato; sul secondo è più corretto Windows. Il `SensorDisplayItem` Linux **non** ha `AutoScale` né `SeparateUnitWithSpace`: la fonte per il testo è la versione Windows.

## 6. Indicazioni per il Rust

### 6.1 Moduli e stima

| Modulo | Contenuto | Righe codice | Righe test |
|---|---|---:|---:|
| `sensors::model` | `SensorSource`, `SensorValueKind`, `Reading`, `SensorBinding` | 150 | 60 |
| `sensors::store` | istantanee per fonte, lettura unificata | 150 | 80 |
| `sensors::hwinfo::layout` | analisi pura dei byte | 200 | 200 |
| `sensors::hwinfo::monitor` | connessioni, ciclo, remoti; accesso Win32 dietro un trait | 250 | 150 |
| `sensors::libre` | processo aiutante, protocollo, catalogo, unità | 400 | 200 |
| `sensors::aida` | corrispondenza delle chiavi AIDA64 | 170 | 100 |
| `sensors::format` | testo, colore, riscalatura, arrotondamento .NET | 300 | 250 |
| `sensors::history` | code dei campioni | 120 | 60 |
| `sensors::tree` | albero comune alle tre fonti, icone, ricollegamento | 300 | 100 |
| `platform::windows::{pawnio, displays}` | registro, elevazione, nomi dei monitor | 280 | 40 |
| **Totale Windows** | | **2.320** | **1.240** |
| `sensors::linux::{id, catalog, identity, hwmon}` | id, catalogo, risolutore, monitor | 1.000 | 700 |
| `sensors::linux::{proc, nvml, rocm, intel}` | fonti di sistema e GPU | 2.200 | 600 |
| **Totale Linux** | | **3.200** | **1.300** |

Circa **3.550 righe per la prima fase (Windows)** e **8.050 in tutto**, più circa 250 righe di C# per l'aiutante. L'interfaccia grafica degli alberi non è compresa.

### 6.2 Tipi proposti

```rust
pub enum SensorSource { HwInfo, Libre, Plugin, Hwmon }   // nomi XML identici, incluso Hwmon

pub struct HwInfoKey { pub remote: i32, pub id: u32, pub instance: u32, pub entry: u32 }

pub enum Reading {
    Number { now: f64, min: f64, max: f64, avg: Option<f64>, unit: Arc<str> },
    Text(Arc<str>),
    Table(Arc<Table>),
}
```

`avg: Option` permette di decidere in un solo punto cosa mostrare per Libre. Ogni monitor pubblica un'istantanea immutabile (per esempio `Arc` sostituito in blocco): chi disegna non attende mai e vede dati coerenti. Il disegno legge gli stessi valori più volte per fotogramma (testo, colore, dimensioni), quindi una sola istantanea per fotogramma evita incongruenze.

### 6.3 Lettore HWiNFO

- Separare l'analisi (`fn parse(&[u8]) -> Result<Snapshot, LayoutError>`) dall'accesso alla memoria. L'analisi si prova su Linux; l'accesso è un trait con un'implementazione Win32 di poche decine di righe.
- Leggere i campi con `from_le_bytes`: `PollTime` e i `f64` non sono allineati, quindi niente riferimenti a strutture `packed`.
- Rifiutare: passo dei gruppi < 264, passo delle letture < 316, intervalli oltre la dimensione mappata (aritmetica controllata, in u64), numeri assurdi.
- Copiare l'area in un buffer prima di analizzarla, per ridurre le letture a metà.
- Rileggere i gruppi a ogni giro, o almeno quando cambia il numero o quando manca un indice: chiude il difetto 1 di 3.2 e costa poco.
- Una lettura con gruppo mancante si salta, non interrompe il giro.
- Togliere le letture sparite, così a video compare `-`.
- Un solo thread con attesa di 500 ms al posto del timer.

### 6.4 Protocollo del processo aiutante LHM

Aiutante: un eseguibile .NET 8 (`InfoPanel.Sensors.Libre.exe`, nome proposto) che contiene solo LHM e il ciclo di `LibreMonitor`. Trasporto proposto: **JSON, un messaggio per riga, UTF-8, su stdin e stdout** del processo figlio; i log su stderr. È più semplice delle named pipe, non ha nomi da indovinare e la chiusura di stdin dice all'aiutante che il programma è finito. Vale finché InfoPanel gira già elevato (3.4); se si togliesse `requireAdministrator`, l'aiutante andrebbe elevato a parte, stdin e stdout non sarebbero più disponibili e servirebbe una named pipe.

Dal programma all'aiutante:

```json
{"t":"start","proto":1,"storage":true,"smart_cycles":15,"interval_ms":2000}
{"t":"stop"}
```

Un cambio di impostazioni si gestisce riavviando il processo, come fa oggi il C#: niente messaggio di riconfigurazione.

Dall'aiutante al programma:

```json
{"t":"hello","proto":1,"lhm":"0.9.7-pre742","elevated":true}
{"t":"catalog","gen":3,
 "hw":[{"i":0,"id":"<Identifier>","name":"<Name>","type":"Cpu","parent":null}],
 "s":[{"i":0,"hw":0,"id":"<Identifier>","name":"<Name>","type":"Temperature","index":4}]}
{"t":"values","gen":3,"v":[[0,61.5,40.0,83.25],[1,null,null,null]]}
{"t":"error","where":"open","msg":"..."}
```

Regole per restare compatibili:

- `id` = `sensor.Identifier.ToString()`, **copiato senza modifiche**: è il valore di `LibreSensorId` nei profili;
- `type` è il **nome** dell'enum, non il numero: serve per unità, icone e AIDA64, e non dipende dall'ordine degli enum;
- `index` e l'ordine di `HardwareType` servono all'ordinamento. L'elenco va trasmesso già ordinato per tipo di hardware e `Index`, e a parità per ordine di scoperta: rende stabile ciò che oggi non lo è;
- `parent` serve all'albero (radice = padre, se c'è);
- valori `null` quando LHM non ha un valore; il programma decide se mostrare 0 (come oggi) o `-`. NaN e infinito non esistono in JSON: anche loro `null`;
- l'unità **non** viaggia: la calcola Rust da `type`, così la tabella sta in un posto solo;
- il catalogo si rimanda quando cambia l'insieme dei sensori; i valori sono completi a ogni giro. Nessuna notifica incrementale: poche decine di KB ogni 2 s non la giustificano;
- `values` con `gen` diverso dal catalogo in uso si scarta.

Controlli dalla parte Rust: attesa massima per `hello`; riavvio con numero limitato di tentativi (il modello c'è già per i plugin, `PluginProcessManager.cs:262-309`); svuotamento dei valori alla caduta; processo figlio in un job object con chiusura automatica, come `InfoPanel/Utils/JobObject.cs:26`.

**Alternative valutate**

| Alternativa | Pro | Contro |
|---|---|---|
| Aiutante dedicato (proposta) | id identici, versione di LHM fissata, piccolo | un eseguibile .NET in più |
| LHM come plugin caricato da `InfoPanel.Plugins.Host.exe` | nessun protocollo nuovo | gli id diventano `/plugin/…` e servirebbe una traduzione verso `LibreSensorId`; il DTO non porta hardware padre, grandezza né indice (`Dtos.cs:34-62`); riavvio e impostazioni legati al ciclo dei plugin |
| LHM esterno già aperto dall'utente | nessun driver da installare per noi, nessun .NET nostro | l'utente deve installarlo e tenerlo aperto; versione non controllata, quindi id forse diversi; formato di uscita da verificare (sezione 8). Da offrire, semmai, come seconda possibilità |
| Riscrivere LHM in Rust | niente .NET | centinaia di chip e moduli PawnIO; per la CPU e la scheda madre non è realistico ora |

Per una fase successiva: le letture **NVIDIA** si possono fare in Rust anche su Windows, perché il port Linux mostra già strutture e query id di NVML e NvAPI (`[L] NvApi.cs:19-36`). Per non rompere i profili dovrebbero però uscire con gli stessi `Identifier` di LHM.

### 6.5 Trappole di traduzione

1. **Stringhe ANSI** di HWiNFO: decodificare con la code page di sistema, non come UTF-8. Un confronto `NameDefault == SensorName` fallisce se la decodifica cambia, e il ricollegamento per nome smette di funzionare.
2. **Arrotondamento dei formati .NET**: `0.0` arrotonda la metà lontano dallo zero sulle cifre decimali; `format!("{:.1}")` di Rust lavora sul valore binario esatto e sceglie il pari nei casi esatti. Serve una funzione dedicata con test di confronto.
3. **`Math.Round` predefinito** arrotonda la metà al pari (gauge); in Rust `f64::round` va lontano dallo zero: usare `round_ties_even`.
4. **Cultura**: scegliere una regola unica (vedi decisioni).
5. **Virgola mobile**: i costruttori `float` e `double` di `SensorReading` (`:12`, `:21`) indicano che Libre e plugin arrivano in `float`. Leggere il JSON come `f32` e poi convertirlo a `f64`, altrimenti cambiano le ultime cifre.
6. **Divisione intera** in `LibreHardwareMonitorStorageInterval / 2`.
7. **`_valueType`** doppio nel file XML.
8. **`unknown`** come id Libre è un valore ammesso, non un errore.
9. **HKLM e viste a 32 e 64 bit**: con un eseguibile a 64 bit basta `KEY_WOW64_64KEY`.
10. **Spazio dei nomi `Global\`**: aprire un oggetto esistente, mai crearlo.
11. **Da `double` a intero nel gauge** (`GaugeDisplayItem.cs:288-290`). Con `MaxValue == MinValue` si converte NaN o infinito. *Conoscenza esterna, da verificare*: su .NET 8 x64 il risultato fuori intervallo è `int.MinValue`, che dopo il limite dà 0, cioè la **prima** immagine anche per +∞; in Rust `as i32` satura e +∞ darebbe l'**ultima**. Decidere e coprire con un test.
12. **Cifre significative dei formati personalizzati.** *Conoscenza esterna, da verificare*: con formati come `0.0` .NET riduce prima il numero a 15 cifre significative e poi arrotonda, quindi 0,15 dà `0.2` mentre `format!("{:.1}", 0.15)` dà `0.1`. I formati standard `F2` (alberi) e `F1` (celle delle tabelle) seguono un percorso diverso. Non dedurre la regola: generare i casi dal C# (7.3).

### 6.6 Crate candidati

Tutti **da verificare**: non ne ho controllato versione, manutenzione o avvisi di sicurezza.

| Uso | Candidato |
|---|---|
| API Win32 (file mapping, registro, ShellExecute, DisplayConfig) | `windows` |
| JSON dell'aiutante | `serde`, `serde_json` |
| Istantanee senza lucchetti | `arc-swap` |
| Code page | `MultiByteToWideChar` via `windows`, oppure `encoding_rs` nei test |
| Linux: `statvfs`, `ioctl`, `perf_event_open` | `rustix` o `libc` |
| Linux: NVML, caricamento dinamico | `nvml-wrapper`, `libloading` |

## 7. Come provarlo senza hardware

### 7.1 HWiNFO

Un costruttore di byte in Rust che produce intestazione, gruppi e letture dagli offset di 3.2. Casi:

1. un gruppo e tre letture: valori, unità, tipo, chiave `(-1, id, instance, entry)`;
2. passi più grandi di 264 e 316: stesso risultato;
3. unità con byte `0xB0` → `°`;
4. nome lungo 128 byte senza NUL finale;
5. firma `0x44454144` → connessione morta e chiavi tolte;
6. lettura con indice di gruppo inesistente → saltata, le altre restano;
7. gruppo aggiunto a collegamento aperto;
8. offset o numeri oltre la dimensione, passo troppo corto, moltiplicazioni che traboccano → errore, nessun arresto;
9. remoti: 1 e 3 presenti, 2 assente → si vede solo 1; caduta del locale → spariscono tutti;
10. nome del remoto con e senza `[Desktop-ID]`, e con `[]` iniziale (il nome resta intero);
11. memoria aperta con zero gruppi, che si riempie dopo → il collegamento si completa da solo;
12. errore nella lettura dei gruppi al primo collegamento → il giro successivo riprova (difetto 7);
13. due letture dello stesso gruppo con lo stesso `ID`.

La stessa sequenza di byte si può pubblicare con un piccolo programma di prova in una memoria condivisa vera, su Windows, senza installare HWiNFO.

**Dal PC dell'amico**: un comando diagnostico che salva su file la memoria di HWiNFO (con nomi ripuliti) dà un campione reale. Vale più di tutti i casi inventati e chiarisce i dubbi 1 e 2.

### 7.2 Aiutante LHM

- Un finto aiutante, anche un file di righe JSON registrate, prova catalogo, valori, riavvio, righe rotte, `gen` vecchia, chiusura improvvisa.
- La corrispondenza AIDA64 e l'albero si provano con cataloghi finti: 20 chiavi fisse, ogni prefisso e suffisso, GPU AMD con chiave `TGPU1`, esclusione di `Bus Speed`.
- L'aiutante vero si può compilare e avviare solo su Windows. Una modalità «simula», che trasmette un catalogo fisso, permette di provare la catena anche in una macchina virtuale senza sensori.

### 7.3 Testo e soglie

Tabella di casi (valore, unità, opzioni → testo): precisione per unità, `Floor` con precisione 0, divisore 0, valore negativo con e senza `AbsoluteAddition`, 0,125 con due decimali, 1500 `MB/s` → `1.50GB/s`, `Pa`, `kB/s`, `MHz`, 0 `W` non riscalato, migliaia, solo una soglia attiva, 0,15 con un decimale, un negativo piccolo che arrotonda a zero (possibile `-0`), testo di plugin vuoto, `mb/s` minuscolo riscalato, unità vuota con `SeparateUnitWithSpace`. I risultati attesi vanno generati una volta dal programma C# su Windows.

### 7.4 Dati già presenti [L]

| Dati | Cosa danno |
|---|---|
| `tests/InfoPanel.Core.Tests/TestData/displayitems.xml` | un `GaugeDisplayItem` con i campi di collegamento, `_valueType` compreso; `SensorType` è `Hwmon`. **Manca `HwInfoRemoteIndex`** (righe 55-77), e mancano `FlipX` e `AnimationSpeed`: è un file di una versione precedente, buono per provare i valori predefiniti ma non come modello di ciò che va scritto |
| `tests/InfoPanel.Core.Tests/TestData/settings.xml` | impostazioni; non contiene gli elementi `LibreHardwareMonitor*`: prova dei valori predefiniti |
| `tests/InfoPanel.Sensors.Linux.Tests/FakeSysfs.cs` | albero sysfs finto con collegamenti simbolici, da riscrivere tale e quale |
| `HwmonIdentityTests.cs`, `SystemSensorTests.cs`, `SensorIdResolverTests.cs` | id attesi, carattere per carattere |
| `HwmonMonitorTests.cs` | richiesta, nuova scansione, energia, ambiguità |
| `NvmlMonitorTests.cs` | finto NVML e finto NvAPI, recupero dopo errore |
| `IntelGpuMonitorTests.cs`, `XeFdinfoEnginesTests.cs` | risposta ioctl e fdinfo come byte e testo |

Nessun file di prova contiene elementi `HwInfo` o `Libre`: ne servono di nuovi, meglio se esportati dall'amico.

### 7.5 Casi limite

HWiNFO avviato dopo InfoPanel, chiuso, riavviato; sospensione e ripresa del PC; Libre acceso e spento più volte di seguito; PawnIO assente (LHM parte lo stesso, con meno sensori); utente che rifiuta l'elevazione; aiutante terminato a mano; antivirus che blocca il driver.

## 8. Dubbi e punti non chiari

1. **Codifica di HWiNFO.** Il codice legge ANSI. *Conoscenza esterna, da verificare*: le versioni recenti accodano copie UTF-8 dei nomi e dell'unità dopo i campi storici, il che spiegherebbe passi maggiori di 264 e 316. Usarle eviterebbe la code page, ma potrebbe cambiare i nomi rispetto a quelli salvati in `SensorName`.
2. **Mutex.** *Conoscenza esterna, da verificare*: HWiNFO documenta un mutex per leggere in modo coerente. Il C# non lo usa e funziona; con la copia in un buffer il rischio è basso.
3. **Limite di tempo.** *Conoscenza esterna, da verificare*: la versione gratuita di HWiNFO spegne la memoria condivisa dopo alcune ore. Se è così, il ricollegamento automatico (04-04) è una funzione usata spesso, non un caso raro.
4. **`Throughput` in `KB/s`.** Il valore di LHM non viene convertito. *Conoscenza esterna, da verificare*: LHM lo misura in byte al secondo; in quel caso l'etichetta è sbagliata di mille volte. Gli utenti possono aver compensato col moltiplicatore, quindi correggerlo cambia i loro pannelli.
5. **Tipo di `ISensor.Value`**: dal codice si deduce `float?`, ma la libreria non è nel repo. Da confermare scrivendo l'aiutante.
6. **Ordine di `HardwareType`** in LHM: determina l'ordine dell'albero e la scelta AIDA64. Non è nel repo: per questo il protocollo trasmette l'elenco già ordinato.
7. **Stabilità di `Identifier`** tra versioni di LHM: non verificabile qui. Finché non si controlla, tenere esattamente la 0.9.7-pre742.
8. **Provenienza della 0.9.7-pre742**: `NuGet.Config:4` indica solo nuget.org, mentre `CLAUDE.md:46` parla di DLL in una cartella vicina. Da verificare che il pacchetto si scarichi ancora.
9. **LHM esterno.** *Conoscenza esterna, da verificare*: offre un server web con un albero JSON e, in alcune versioni, WMI. Non so se l'`Identifier` e i valori non formattati siano sempre presenti: senza, l'alternativa non è compatibile coi profili.
10. **PawnIO**: licenza di ridistribuzione dell'installatore e formato reale di `DisplayVersion` (`2.0.0` o `2.0.0.0`) non ricavabili dai sorgenti. `LICENSES.md` non cita PawnIO né LHM.
11. **Eccezioni nel timer**: che `System.Timers.Timer` le ignori in silenzio è comportamento di .NET, non scritto nel repo. Da questo dipende l'effetto esatto del difetto 1 di 3.2.
12. **Duplicati nel port Linux**: `link_speed` e `state` compaiono anche come «Upload» (`[L] LinuxSystemSensors.cs:836-857`, `:1016-1050`), e i sottodomini RAPL sembrano pubblicabili due volte con chiavi diverse, perché la ricerca `intel-rapl:*` può trovare anche `intel-rapl:0:0` (`:438`, `:475`, `:479`, `:515`). Da non copiare, dopo una prova su una macchina vera.
13. **Icone mancanti**: non esistono `smalldata.png`, `energy.png`, `frequency.png`, `noise.png` e `conductivity.png` in `Resources/Images/Libre/`, benché `TreeItem.cs:80` ne componga il nome. Non ho verificato cosa si veda a schermo; in Rust conviene ripiegare su `empty.png`.
14. **Dove LHM mette i sensori del chip Super I/O.** *Conoscenza esterna, da verificare*: in un hardware figlio di tipo `SuperIO`. In quel caso le chiavi AIDA64 `FCPU` e `TVRM`, mappate su `Motherboard`, non trovano mai nulla (3.6).
15. **Stringhe HWiNFO senza NUL finale**: che .NET prenda tutti i 128 (o 16) byte del campo dipende dal suo marshalling, non dal repo. Da fissare con la prova 4 di 7.1.

## 9. Verifica

Verifica avversa fatta riaprendo i sorgenti citati, Windows e Linux. Solo lettura: niente è stato compilato o eseguito.

**Ricontrollate**: circa 340 citazioni di riga (quelle presenti prima della verifica, contate con una ricerca testuale), con i valori che portano: offset e dimensioni delle tre strutture HWiNFO ricalcolati dalle dichiarazioni, tabella delle unità, 20 chiavi AIDA64, prefissi e decimali, impostazioni, testi, id e formule Linux. Offset, lunghezze, chiavi, nomi XML e valori predefiniti sono risultati corretti.

**Sbagliate o fuorvianti**: 8, tutte corrette nel testo.

1. 3.9: la scheda Plugin risultava senza dettagli; mostra `Sensor Id` (`PluginSensors.xaml:96-101`).
2. 3.9: «gli alberi non tolgono mai nodi»; quello HWiNFO si svuota al cambio di connessione (`HwInfoSensors.xaml.cs:164-171`).
3. 2: «vede il valore dal vivo»; solo quello del sensore selezionato (`HwInfoSensors.xaml.cs:186-189`).
4. 3.7: «l'URL funziona solo con i testi dei plugin»; anche le tabelle riempiono `ValueText` (`SensorReader.cs:49`).
5. 5.1: «un valore illeggibile toglie la lettura» valeva come regola generale; non copre rete, filesystem, alimentazione, RAPL e Intel.
6. 5.2: nella priorità delle ancore mancava il passo della zona termica con lo stesso nome di chip (`[L] HwmonIdentity.cs:158-165`).
7. 5.4: «il monitor legge solo i sensori richiesti»; le fonti `/proc` si leggono sempre (`[L] LinuxSystemSensors.cs:126-138`).
8. 7.4: `displayitems.xml` non contiene tutti i campi di collegamento: manca `HwInfoRemoteIndex`.

**Lacune colmate**

- HWiNFO: blocco definitivo se la lettura dei gruppi fallisce al collegamento, collegamento a memoria vuota, memoria «DEAD» che resta aperta, letture con `ID` ripetuto, ordine dei byte della firma.
- LHM: un'eccezione ferma il servizio senza riavvio né avviso; errore in `Open()`; `HEADER_DICT` morto; nessuna azione su sospensione e ripresa; impostazioni caricate senza controlli.
- PawnIO: quando restituisce `false`, falso «installato con successo», versione illeggibile.
- Valori e testo: testo di plugin vuoto mostrato come `0`, unità dei plugin fissa, tabella senza dati → `Invalid sensor`, spazio con unità vuota, prefissi della riscalatura, colori predefiniti delle soglie, virgola residua negli alberi.
- Grafici: nulla a video con la coda vuota, soglia 0 valida, ciambella senza soglie.
- AIDA64: chiavi non deducibili, componenti figli, `SensorName` uguale alla chiave.
- Interfaccia: sostituzione di una tabella, `Unit` senza `OverrideUnit`, visibilità della scheda Libre.
- Linux: strutture e stati NvAPI, configurazioni i915, struttura della risposta xe, doppia scrittura della frequenza i915, arresto dei plugin inattivi.
- File prima non coperti: `PluginSensors.xaml`, `[L] PluginConfigStore.cs`, il resto di `[L] PluginMonitor.cs`.

**Divergenze Windows/Linux aggiunte**: `SensorType` mancante (vale Windows), campi persi passando da Linux (3.5), sfondo del grafico vuoto e testi dei plugin nelle code (5.5).

**Dubbi che il codice non scioglie**: i punti 1-15 della sezione 8 e le trappole 11 e 12 di 6.5. I più importanti per la prima fase sono la code page di HWiNFO (1), l'unità di `Throughput` (4), la versione di LHM e la stabilità degli `Identifier` (7, 8) e l'arrotondamento dei formati .NET (trappola 12): si chiariscono solo sul PC Windows.
