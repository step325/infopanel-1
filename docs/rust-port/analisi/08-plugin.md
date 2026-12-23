# 08 — Sistema dei plugin: interfacce, host separato, protocollo e plugin inclusi

Convenzioni usate in tutto il documento:

- i percorsi senza prefisso sono relativi alla radice del repo Windows (`/home/step325/Projects/infopanelrust`);
- **[L]** = relativo a `/home/step325/Projects/infopanelrust/.reference/InfoPanel-linux`;
- «*conoscenza esterna*» segna ciò che **non** è scritto in questi sorgenti (comportamento di StreamJsonRpc, di .NET, di Windows). Compare nelle sezioni 6, 7 e 8 e, dopo la verifica, in due punti di 3.1 e 3.17; va confermato con una cattura o una prova;
- sigle dei file citati più spesso:

| Sigla | File |
|---|---|
| HS | `InfoPanel.Plugins.Host/HostService.cs` |
| HP | `InfoPanel.Plugins.Host/Program.cs` |
| SSM | `InfoPanel.Plugins.Host/SensorSnapshotManager.cs` |
| TDC | `InfoPanel.Plugins.Host/TableDtoConverter.cs` |
| DTO | `InfoPanel.Plugins.Ipc/Dtos.cs` |
| PW, PL, PLC | `InfoPanel.Plugins.Loader/PluginWrapper.cs`, `PluginLoader.cs`, `PluginLoadContext.cs` |
| PIW | `InfoPanel.Plugins.Graphics/PluginImageWriter.cs` |
| PHC | `InfoPanel/Monitors/PluginHostConnection.cs` |
| PPM | `InfoPanel/Monitors/PluginProcessManager.cs` |
| PM | `InfoPanel/Monitors/PluginMonitor.cs` |
| PPI | `InfoPanel/Monitors/PluginProxies/ProxyPluginImage.cs` |
| JO | `InfoPanel/Utils/JobObject.cs` |
| PVM | `InfoPanel/ViewModels/PluginsViewModel.cs` |
| PDV, PBV, PBI | `InfoPanel/ViewModels/PluginDetailViewModel.cs`, `PluginBrowserViewModel.cs`, `PluginBrowserItemViewModel.cs` |

### In breve: le tre cose da sapere prima di cominciare

1. **Oggi l'app non lancia `InfoPanel.Plugins.Host.exe`.** Rilancia sé stessa: `Environment.ProcessPath` con `--plugin-host --pipe … --plugin …` (PHC:82, 603-606; `InfoPanel/Program.cs:17-19`). L'eseguibile separato esiste, ha lo stesso servizio dentro, ma accetta solo `--pipe` e `--plugin` (HP:7-12) e gira con meno librerie .NET disponibili. La documentazione del repo dice il contrario (`PLUGIN-ARCHITECTURE.md:184`). Vedi 3.2.
2. **Il protocollo è StreamJsonRpc con le impostazioni predefinite**, senza nessuna personalizzazione nel codice (3.4). I nomi dei metodi e dei campi sul filo sono quelli del C#, con la maiuscola iniziale e il suffisso `Async`.
3. **Le immagini non passano dal pipe**: stanno in una memoria condivisa con nome, 16 byte di intestazione e due buffer RGBA (3.9).

---

## 1. Perimetro

### Windows, letti per intero

| File | Righe |
|---|---|
| `InfoPanel.Plugins/BasePlugin.cs` | 24 |
| `InfoPanel.Plugins/IdUtil.cs` | 44 |
| `InfoPanel.Plugins/IPlugin.cs`, `IPluginContainer.cs`, `IPluginData.cs`, `IPluginSensor.cs`, `IPluginTable.cs`, `IPluginText.cs` | 17, 10, 9, 11, 10, 7 |
| `InfoPanel.Plugins/PluginActionAttribute.cs`, `PluginConfigProperty.cs`, `PluginContainer.cs` | 19, 30, 24 |
| `InfoPanel.Plugins/PluginSensor.cs`, `PluginTable.cs`, `PluginText.cs`, `InfoPanel.Plugins.csproj` | 61, 38, 20, 9 |
| `InfoPanel.Plugins.Graphics/IPluginImageProvider.cs`, `IPluginImageWriter.cs`, `PluginImageDescriptor.cs`, `PluginImageWriter.cs`, `.csproj` | 21, 31, 21, 179, 18 |
| `InfoPanel.Plugins.Ipc/Dtos.cs`, `IPluginClientCallback.cs`, `IPluginHostService.cs`, `.csproj` | 121, 11, 11, 13 |
| `InfoPanel.Plugins.Host/HostService.cs`, `Program.cs`, `SensorSnapshotManager.cs`, `TableDtoConverter.cs`, `.csproj` | 744, 63, 128, 64, 25 |
| `InfoPanel.Plugins.Loader/PluginDescriptor.cs`, `PluginInfo.cs`, `PluginLoadContext.cs`, `PluginLoader.cs`, `PluginWrapper.cs`, `.csproj` | 23, 17, 47, 70, 136, 20 |
| `InfoPanel.Plugins.Simulator/Program.cs`, `.csproj` | 96, 14 |
| `InfoPanel.Extras/ClockPlugin.cs`, `DriveInfoPlugin.cs`, `HWiNFORegistryPlugin.cs`, `NetworkInfoPlugin.cs`, `SystemInfoPlugin.cs`, `VolumePlugin.cs`, `WeatherPlugin.cs`, `PluginInfo.ini`, `.csproj` | 72, 118, 95, 193, 306, 163, 262, 5, 30 |
| `InfoPanel.StopWatch/StopwatchPlugin.cs`, `PluginInfo.ini`, `.csproj` | 123, 5, 22 |
| `InfoPanel/Monitors/PluginHostConnection.cs`, `PluginProcessManager.cs`, `PluginMonitor.cs`, `RemotePluginWrapper.cs` | 643, 361, 485, 62 |
| `InfoPanel/Monitors/PluginProxies/ProxyPluginContainer.cs`, `ProxyPluginImage.cs`, `ProxyPluginSensor.cs`, `ProxyPluginTable.cs`, `ProxyPluginText.cs` | 16, 106, 29, 38, 19 |
| `InfoPanel/Utils/PluginStateHelper.cs` (tutto commentato, codice morto), `JobObject.cs`, `FileUtil.cs` | 201, 320, 178 |
| `InfoPanel/Models/PluginHash.cs` (usato solo dal codice morto), `StopwatchHotkeySupport.cs`, `SensorReader.cs`, `SensorReading.cs`, `TableSensorDisplayItem.cs` | 12, 11, 55, 52, 109 |
| `InfoPanel/ViewModels/PluginsViewModel.cs`, `PluginBrowserViewModel.cs`, `PluginBrowserItemViewModel.cs`, `PluginDetailViewModel.cs`, `Components/PluginSensorsVM.cs` | 723, 193, 67, 300, 35 |
| `InfoPanel/Views/Components/PluginProperties.xaml.cs`, `PluginBrowserControl.xaml.cs`, `PluginDetailControl.xaml.cs`, `Sensors/PluginSensors.xaml.cs`, `Views/Pages/PluginsPage.xaml.cs` | 157, 80, 75, 171, 105 |
| `InfoPanel/Views/Pages/PluginsPage.xaml`, `Views/Components/PluginInstalledControl.xaml(.cs)`, `PluginProperties.xaml` (letti in verifica) | 126, 22 + 12, 458 |
| `InfoPanel/Views/Converters/PluginConfigTemplateSelector.cs`, `IsPluginTableConverter.cs` | 33, 22 |
| `InfoPanel/Program.cs`, `InfoPanel/InfoPanel.csproj`, `Services/InfoPanelApiService.cs`, `Services/BackgroundTask.cs`, `Services/GlobalHotkeyService.cs` | 97, 402, 50, 90, 336 |
| `PLUGINS.md`, `PLUGIN-ARCHITECTURE.md`, `PLUGIN-REGISTRY.md`, `plugins.json` | 564, 194, 88, 118 |

### Windows, letti solo nei punti che toccano i plugin

`InfoPanel/App.xaml.cs`, `InfoPanel/Utils/Cache.cs`, `InfoPanel/Models/LockedImage.cs`, `InfoPanel/Drawing/PanelDraw.cs`, `InfoPanel/Drawing/GraphDraw.cs`, `InfoPanel/ViewModels/Components/TreeItem.cs`, `InfoPanel/Extensions/PathExtensions.cs`, `InfoPanel/Models/Settings.cs`, `InfoPanel/ApiClient/openapi.json`, `InfoPanelApiClient.cs`, `InnoSetup/setup.iss`, `.github/workflows/dotnet-desktop.yml`; dei file XAML della pagina Plugin solo testi, collegamenti ai dati e pulsanti.

### Linux

| File [L] | Righe | Note |
|---|---|---|
| `src/InfoPanel.Sensors/PluginMonitor.cs`, `PluginConfigStore.cs`, `PluginSensorReader.cs` | 582, 183, 34 | letti per intero |
| `src/InfoPanel.Plugins.Graphics/InProcPluginImageWriter.cs`, `IPluginImageWriter.cs` | 96, 39 | letti per intero |
| `src/InfoPanel.Rendering/Models/PluginImageSource.cs` | 50 | letto per intero |
| `src/InfoPanel.Extras/SystemInfoPlugin.cs`, `VolumePlugin.cs`, `SmartPlugin.cs`, `MangoHudPlugin.cs`, `Config.cs` | 251, 45, 169, 253, 134 | letti per intero |
| `src/InfoPanel.Extras/ClockPlugin.cs`, `DriveInfoPlugin.cs`, `WeatherPlugin.cs`, `NetworkInfoPlugin.cs`; `src/InfoPanel.StopWatch/StopwatchPlugin.cs` | 72, 117, 256, 173, 123 | confrontati riga per riga con quelli Windows |
| `src/InfoPanel.Plugins/*.cs` (8 file con logica), `src/InfoPanel.Plugins.Loader/*.cs` | — | confrontati con quelli Windows: stessa logica, tranne `PluginWrapper.cs` (blocco `UpdateGate`, un solo semaforo statico per tutti i plugin) e `PluginDescriptor.cs` (senza `Slug`) |
| `src/InfoPanel.Plugins.Simulator/Program.cs` | 96 | identico a quello Windows |
| `src/InfoPanel.AudioSpectrum/AudioSpectrumPlugin.cs`, `SpectrumConfig.cs`, `AudioCapture.cs`, `SpectrumAnalyzer.cs`, `SpectrumRenderer.cs` | 421, 51, 251, 140, 1356 | letti per intero |
| `src/InfoPanel.App/ViewModels/PluginsViewModel.cs` | 486 | letto per intero |
| `tests/InfoPanel.App.Tests/PluginPersistenceTests.cs`, `tests/InfoPanel.Core.Tests/PluginLoaderSmokeTests.cs` | 48, 36 | letti per intero |
| `src/InfoPanel.Core/Utils/FileUtil.cs`, `src/InfoPanel.Core/Models/SensorDemand.cs`, `src/InfoPanel.App/InfoPanel.App.csproj`, `README.md` | 180, 205, —, — | solo le parti sui plugin |

---

## 2. Cosa fa

### 2.1 Dal punto di vista di chi usa il programma

Un plugin è una cartella con una DLL .NET che aggiunge dati a InfoPanel: numeri, testi, tabelle, immagini disegnate dal plugin. Due pacchetti sono inclusi, **InfoPanel.Extras** (orologio, dischi, rete, sistema, volume, meteo, HWiNFO via registro) e **InfoPanel.StopWatch** (cronometro). Gli altri si aggiungono in tre modi: copiando la cartella, importando uno ZIP, scaricandoli dal catalogo online dopo l'accesso all'account.

La pagina **Plugin** ha in testa l'avviso sui privilegi di amministratore e i pulsanti «Import Plugin» e «Open Plugins Folder» (`PluginsPage.xaml:39-41, 58, 63`). Segue l'elenco «Bundled Plugins», sempre visibile e fuori dalle schede (`:73-83`). Sotto l'etichetta «User Plugins» (`:88`) ci sono due schede (`:106,119`):

- **Installed**: solo i plugin aggiunti (`PluginInstalledControl.xaml:15`, lista `ExternalPlugins`). Ogni riquadro, dei plugin inclusi come di quelli aggiunti, mostra nome, autore, versione, descrizione, sito, interruttore acceso/spento, consumo di CPU e memoria. Dentro ci sono i singoli moduli del pacchetto con le loro azioni (pulsanti), le impostazioni, «Open Config File» e «Reload». Un plugin aggiunto si può disinstallare solo se è spento (PVM:553).
- **Discover**: catalogo con ricerca, categoria, ordinamento, pagina di dettaglio con novità, versioni precedenti, voto da 1 a 5, installazione, aggiornamento e disinstallazione.

I sensori dei plugin compaiono nell'albero dell'editor (plugin → contenitore → voce) e si aggiungono al profilo come testo, barra, grafico, indicatore, tabella o immagine. InfoPanel continua a funzionare anche se un plugin ha problemi, ma i casi sono tre e si comportano in modo diverso:

- il **processo host cade**: i valori spariscono e l'host viene riavviato (3.11);
- il plugin **lancia un'eccezione** durante un aggiornamento: finisce al massimo nel log, i valori restano fermi all'ultimo, nessun riavvio (3.8);
- il plugin **si blocca**: nessuno se ne accorge. Non c'è un controllo di vitalità, contano solo il processo terminato e il pipe chiuso (PHC:108-112, 133-137). Un blocco in `UpdateAsync` ferma quel modulo; un blocco in `Update()` ferma l'invio dei valori di **tutta** la DLL, perché gira dentro il ciclo comune (HS:411-424).

### 2.2 Dal punto di vista di chi scrive il programma

Ogni **cartella** di plugin ha un proprio processo host (PPM:36-59, una connessione per `descriptor.FilePath`). Una DLL può contenere più classi `IPlugin`: girano tutte nello stesso processo (HS:57). Con i due pacchetti inclusi attivi i processi host sono quindi 2.

L'app crea il pipe, lancia l'host, aspetta che si colleghi, chiama `InitializeAsync`, riceve la struttura (plugin, contenitori, voci) e la copia in oggetti locali «proxy». Da lì in poi l'host manda solo i valori cambiati, ogni 100 ms. I proxy finiscono in un dizionario globale, `PluginMonitor.SENSORHASH`, che il disegno legge per chiave di testo.

---

## 3. Dettaglio tecnico

### 3.1 Cartelle e file

| Cosa | Percorso | Riferimento |
|---|---|---|
| Plugin inclusi | `plugins` relativo alla cartella corrente, che all'avvio è quella dell'eseguibile | `FileUtil.cs:15-18`; `App.xaml.cs:310-315` |
| Plugin aggiunti | `%ProgramData%\InfoPanel\plugins`, creata se manca | `FileUtil.cs:20-23`; PM:36-41 |
| Plugin spenti | `%LOCALAPPDATA%\InfoPanel\plugins.bin` | `FileUtil.cs:25-28` |
| Impostazioni di un plugin | `%LOCALAPPDATA%\InfoPanel\plugins\{pluginId}.config.json`, scritto **dall'host** | HS:580-587 |
| Log dell'host | `%LOCALAPPDATA%\InfoPanel\logs\plugin-host-{nome DLL}.log`, un file al giorno, ne restano 3 | HP:19-27 |
| Scheda del plugin | `{cartella}\PluginInfo.ini` | PL:12 |
| Provenienza dal catalogo | `{cartella}\.hub`, contiene solo lo slug; letto con `Trim()` | PM:337-350 |
| DLL principale | `{cartella}\{nome cartella}.dll`, convenzione obbligata | PM:333-334 |

Attenzione: la cartella dei plugin aggiunti (ProgramData) e quella delle loro impostazioni (LocalAppData) hanno lo stesso nome finale ma sono diverse.

**Plugin inclusi ammessi**: solo `plugins\InfoPanel.Extras` e `plugins\InfoPanel.StopWatch` (PM:302-306). Il confronto è sul percorso relativo esatto restituito da `Directory.GetDirectories("plugins")` (PM:313-316): altre cartelle lì dentro vengono ignorate. L'installatore cancella tutti i **file** sotto `{app}\plugins`, sottocartelle comprese, a ogni aggiornamento; le cartelle restano (`setup.iss:57-88, 94-101`). Il commento promette di conservare i `.ini`, ma il confronto è fra `ExtractFileExt` e `.dll.ini` (`setup.iss:77`): *conoscenza esterna*, quella funzione dà solo l'ultima estensione, quindi non conserva nulla.

**`PluginInfo.ini`**: sezione `[PluginInfo]`, chiavi `Name`, `Description`, `Author`, `Version`, `Website`, tutte facoltative (PL:18-25; `PluginInfo.cs:11-15`). Il file di Extras inizia con un BOM UTF-8, quello di StopWatch no e non ha `Website` (`InfoPanel.StopWatch/PluginInfo.ini:1-5`). Se il file manca, `PluginInfo` è nullo e il nome mostrato è quello della cartella, poi quello della DLL (PVM:662).

### 3.2 I due modi di avviare l'host

| | `InfoPanel.exe --plugin-host` (usato oggi) | `InfoPanel.Plugins.Host.exe` |
|---|---|---|
| Argomenti | `--plugin-host` come **primo** argomento, poi `--pipe <nome>` e `--plugin <dll>` in qualsiasi ordine (`InfoPanel/Program.cs:17,39-49`) | `--pipe <nome>` e `--plugin <dll>`, entrambi obbligatori (HP:7-12) |
| Analisi | a mano, ignora ciò che non conosce | `System.CommandLine` 2.0.6 (`InfoPanel.Plugins.Host.csproj:11`) |
| Servizio esposto | `JsonRpc.Attach(pipe, hostService)` (`InfoPanel/Program.cs:80`) | `new JsonRpc(pipe, pipe)` + `AddLocalRpcTarget(hostService)` + `StartListening()` (HP:41-45) |
| Chiusura | `OnShutdownRequested` **non** è impostato: dopo `ShutdownAsync` il processo resta vivo finché l'app non chiude il pipe o lo uccide | `OnShutdownRequested = () => jsonRpc.Dispose()` (HP:44): dopo `ShutdownAsync` il processo esce da solo |
| Codici di uscita | 1 solo se mancano gli argomenti (`InfoPanel/Program.cs:54`); dopo un errore fatale esce comunque con 0 (`:86-95`), quindi il codice non distingue nulla | 0 chiusura normale, 1 errore (HP:49,54) |
| Piattaforma .NET | `net8.0-windows10.0.19041.0` con WPF, Windows Forms e `Microsoft.AspNetCore.App` (`InfoPanel.csproj:5-10,221`) | `net8.0` semplice (`InfoPanel.Plugins.Host.csproj:5`) |
| Tipo di eseguibile | `WinExe` (`InfoPanel.csproj:4`), con `requireAdministrator` nel manifesto (`Resources/app.manifest:10`) | `Exe` console, nessun manifesto nel progetto |
| Librerie a disposizione dei plugin | tutte quelle nella cartella di InfoPanel | solo quelle dell'host: SkiaSharp, Serilog, StreamJsonRpc e dipendenze |

La penultima e l'ultima differenza contano per i plugin di terzi: un plugin che usa WPF, Windows Forms o ASP.NET senza portarsi le DLL oggi le trova nel processo di InfoPanel. Nell'host separato, così com'è, no. Vedi 6.2 per come rimediare senza toccare il sorgente.

`InfoPanel.exe` include l'host come riferimento di progetto (`InfoPanel.csproj:277`) e la pubblicazione è `--self-contained` (`dotnet-desktop.yml:45`). Se in quella cartella finisca anche un `InfoPanel.Plugins.Host.exe` funzionante non si ricava dai sorgenti (sezione 8).

### 3.3 Avvio di un host, passo per passo

Lato app, `PluginHostConnection.StartAsync` (PHC:67-163):

1. Nome del pipe: `InfoPanel.Plugin.` + GUID di 32 cifre esadecimali senza trattini (PHC:63).
2. Crea il **server** del pipe: bidirezionale, 1 istanza, modo byte, asincrono (PHC:69-74). L'app è il server del pipe, l'host è il client.
3. Controlla che l'eseguibile esista (PHC:76-80) e lancia l'host nel job object (PHC:86-89), con `CREATE_NO_WINDOW` (JO:111). La cartella corrente è ereditata (`null`, JO:121): il percorso relativo della DLL dei plugin inclusi funziona solo per questo.
4. Aspetta la connessione per 30 s; se scade, uccide il processo e dà errore (PHC:115-127). L'host dal suo lato prova a collegarsi per 30 s (HP:36). Se l'host **muore subito**, l'app non se ne accorge: l'attesa guarda solo il pipe (PHC:120) e l'evento di caduta viene scartato, perché la connessione non è ancora in `_connections` (PPM:244-248). Passano quindi 30 s interi. In Rust aspettare insieme la connessione e la fine del processo.
5. Crea `JsonRpc` sul pipe e registra i metodi di `IPluginClientCallback` (PHC:131-138).
6. Chiama `InitializeAsync` senza argomenti, limite 30 s (PHC:141-146). I metodi dell'host non accettano un segnale di annullamento (`IPluginHostService.cs:5-9`): se scade il tempo, l'host continua comunque.
7. Aspetta `OnPluginsLoaded` fino a 10 s; se non arriva, prosegue con un avviso e **senza contenitori** (PHC:151-160).
8. Registra le voci in `SENSORHASH` e crea i `RemotePluginWrapper` (PM:373-394).

All'avvio dell'app i plugin partono **uno dopo l'altro**, dopo 300 ms (PM:252, 265-273): un plugin lento a partire ritarda tutti i seguenti, fino a 70 s ciascuno se i limiti di tempo scattano davvero (vedi il dubbio 8.12). `StartPluginModulesAsync` non riceve il segnale di annullamento (PM:272, 377): chiudendo l'app durante gli avvii si aspetta la fine di quello in corso.

Lato host, `HostService.InitializeAsync` (HS:47-208), per ogni classe `IPlugin` della DLL:

1. `new PluginWrapper(...)`, poi `wrapper.Initialize()`, che chiama `Plugin.Initialize()`, `Plugin.Load(contenitori)` e, se `UpdateInterval > 0`, avvia il ciclo del plugin (PW:53-64).
2. Se il plugin è `IPluginConfigurable` **e** `ConfigFilePath` è nullo: carica e applica le impostazioni salvate; se il file non c'è lo crea con i valori attuali (HS:69-77). Avviene quindi **dopo** `Initialize` e `Load`; `PLUGINS.md:396-397` dice «prima di Load», ed è sbagliato.
3. Raccoglie i metodi pubblici con `[PluginAction]` (HS:80-91).
4. Costruisce `PluginMetadataDto`. `ConfigFilePath` è il file `.config.json` se le impostazioni le gestisce l'host, altrimenti quello dichiarato dal plugin (HS:98-100).
5. Se è `IPluginImageProvider`: crea una memoria condivisa per immagine e chiama `OnImageBuffersReady` (HS:109-142).
6. Converte contenitori e voci. Se ci sono immagini aggiunge un contenitore `Id = "__images_{pluginId}"`, `Name = "Images"`, con una voce di tipo `text` per immagine, valore `plugin-image://{pluginId}/{imageId}` (HS:160-176).

Alla fine manda la notifica `OnPluginsLoaded`, avvia il ciclo dei valori e quello delle prestazioni, poi risponde alla chiamata con l'elenco dei metadati (HS:199-207).

**Errori in fase di avvio**

| Caso | Effetto |
|---|---|
| Eccezione in `Initialize`/`Load`/impostazioni/immagini di un plugin | log, notifica `OnPluginError(id, messaggio)`, gli altri proseguono (HS:180-184). La notifica parte **prima** di `OnPluginsLoaded`. Cosa resta dipende dal punto: errore in `Initialize`/`Load` → il plugin non esiste da nessuna parte e `Close()` non viene chiamato; errore dopo la riga 65 (azioni, `ConfigProperties`, immagini) → manca da metadati e contenitori ma **continua a girare**, e l'host ne manda i valori, che l'app ignora; errore nella conversione dei contenitori (HS:147-178), dopo la riga 144 → compare nei metadati **senza contenitori** |
| Due plugin della stessa DLL con lo stesso id | nessun controllo: `TryAdd` fallisce in silenzio ma entrambi restano in `_wrappers` (HS:64-65) e l'elenco dei contenitori del secondo sostituisce il primo (HS:178). Azioni e impostazioni vanno sempre al primo (HS:212, 225, 325) |
| DLL mancante o illeggibile, `PluginInfo.ini` che non si analizza | eccezione fuori dal `try` (HS:51-52): `InitializeAsync` risponde con un errore, l'avvio fallisce |
| Costruttore di una classe che lancia, o classe `IPlugin` astratta | l'eccezione esce dal `foreach` (PL:49-54, HS:57), quindi anche qui fallisce l'intera chiamata |
| Nessuna classe `IPlugin` | `ApplicationException` «Can't find any type which implements ICommand…» (PL:61-67). Succede anche se il plugin si porta una sua copia di `InfoPanel.Plugins.dll`: solo `InfoPanel.Plugins.Graphics` e `SkiaSharp` sono condivise per forza con l'host (PLC:13-17), quindi l'interfaccia risulterebbe un tipo diverso (stessa spiegazione in [L] `tests/InfoPanel.Core.Tests/PluginLoaderSmokeTests.cs:17-20`) |

### 3.4 Protocollo: cosa dice il codice

- Trasporto: un pipe con nome per host, bidirezionale, a byte (PHC:69-74, HP:31).
- Libreria: StreamJsonRpc 2.24.84 da entrambi i lati (`InfoPanel.csproj:227`, `InfoPanel.Plugins.Host.csproj:12`).
- **Nessuna personalizzazione**: i costruttori sono `new JsonRpc(_pipeServer)` (PHC:131), `new JsonRpc(pipeStream, pipeStream)` (HP:41) e `JsonRpc.Attach` (`InfoPanel/Program.cs:80`). Nei progetti dei plugin non compare nessun formatter, message handler, trasformazione dei nomi o attributo JSON (ricerca di `CamelCase|JsonProperty|MethodNameTransform|MessageFormatter|MessageHandler|NamingPolicy|ContractResolver|DataMember`: zero risultati). L'unica opzione passata è `NotifyClientOfEvents = false` (PHC:132).
- Il formatter è quello basato su Newtonsoft.Json: l'host riceve i valori come `JToken` (HS:5, 229, 261) e l'app pure (PVM:22, 500).
- I nomi dei metodi vengono da `nameof(...)`: quindi `InitializeAsync`, `OnSensorUpdate` e così via, con quella grafia (PHC:145,173,180,187,208; HS:668,680,692,724,736).
- Gli argomenti sono passati in ordine, non per nome (stesse righe).

La forma esatta dei messaggi sul filo (incorniciatura, campi nulli, numeri speciali) dipende dalla libreria e non è scritta nel repo: è in 6.3, da confermare con una cattura.

### 3.5 Metodi app → host (richieste con risposta)

| Metodo | Argomenti in ordine | Risposta | Comportamento |
|---|---|---|---|
| `InitializeAsync` | nessuno | `PluginMetadataDto[]` | vedi 3.3. Non è protetto da una seconda chiamata: ricaricherebbe tutto |
| `InvokeActionAsync` | `pluginId`, `methodName` | nessuna | cerca un metodo pubblico senza parametri con quel nome, **senza controllare** che abbia `[PluginAction]` (HS:334), e lo chiama in modo sincrono. Plugin o metodo assente: solo un avviso nel log. Eccezione: `OnPluginError` con «Action '{nome}' failed: …»; la risposta è comunque positiva (HS:342-353) |
| `GetConfigPropertiesAsync` | `pluginId` | `PluginConfigPropertyDto[]` | lista vuota se il plugin non c'è o non è configurabile (HS:210-218). **L'app non lo chiama mai**: l'unico passaggio è `RemotePluginWrapper.cs:42-50`, che nessuno usa. I valori iniziali vengono da `ConfigProperties` nei metadati, poi dalle risposte di `ApplyConfigAsync` (`RemotePluginWrapper.cs:52-60`) |
| `ApplyConfigAsync` | `pluginId`, `key`, `value` | `PluginConfigPropertyDto[]` | converte il valore, lo applica, salva il file se lo gestisce l'host, restituisce **tutte** le proprietà aggiornate, perché una può cambiarne altre (HS:220-257). Errore: `OnPluginError` con «Config '{key}' apply failed: …» e risposta comunque positiva |
| `ShutdownAsync` | nessuno | nessuna | ferma i cicli, ferma i plugin, libera le immagini, poi segnala la chiusura (HS:356-398) |

**Conversione del valore in `ApplyConfigAsync`** (HS:259-321), per tipo della proprietà:

| Tipo | Regola |
|---|---|
| `Boolean` | booleano JSON; altrimenti testo «true»/«false»; altrimenti `false` |
| `Integer` | intero; decimale arrotondato (`Math.Round`); testo; altrimenti 0 |
| `Double` | qualunque numero; testo in formato indipendente dalla lingua; altrimenti 0.0 |
| `String`, `Choice` | testo |

La tabella descrive il ramo `JToken` (HS:261-292). Se una conversione lancia (per esempio un intero fuori dai 32 bit) il valore diventa `false`, 0 o 0.0 (HS:281-291). C'è un secondo ramo per i valori già convertiti in tipi .NET (HS:294-320), con regole diverse: `Boolean` usa `Convert.ToBoolean`, quindi un numero diverso da 0 vale `true` e non `false`; `Integer` usa `Convert.ToInt32`; `null` diventa `false`/0/0.0, e resta `null` per `String` e `Choice`. Quale ramo scatti dipende dalla libreria. Il Rust evita il problema mandando **sempre il tipo JSON giusto**: booleano, intero senza parte decimale entro 32 bit, numero, stringa.

Plugin assente o non configurabile: risposta con lista **vuota** (HS:255-256), da non confondere con «nessuna proprietà».

Chiave sconosciuta: il valore passa così com'è (HS:232).

`ShutdownAsync` non chiama `Close()` sui plugin con `UpdateInterval <= 0`: per loro `_cts` e `_task` sono nulli e `StopAsync` esce subito (PW:69).

### 3.6 Notifiche host → app (senza risposta)

| Notifica | Argomenti in ordine | Quando | Cosa fa l'app |
|---|---|---|---|
| `OnPluginsLoaded` | `PluginMetadataDto[]`, dizionario `pluginId → ContainerDto[]` | una volta, a fine inizializzazione (HS:200) | costruisce proxy di contenitori, voci e immagini (PHC:310-373) |
| `OnSensorUpdate` | `SensorUpdateBatchDto[]` | ogni 100 ms circa, solo se qualcosa è cambiato (HS:444-447, 454) | aggiorna i proxy (PHC:375-410) |
| `OnPluginError` | `pluginId`, `errorMessage` | errori di avvio, azioni, impostazioni | log ed evento `OnError` (PHC:412-416), che **nessuno ascolta**: l'utente non vede l'errore |
| `OnPerformanceUpdate` | `PluginPerformanceDto[]` | ogni 2 s, dopo i primi 2 s (HS:460, 493) | salva i tempi e la CPU del primo elemento (PHC:418-430) |
| `OnImageResize` | `pluginId`, `ImageDescriptorDto` | dopo `Resize` di un'immagine (HS:700-718) | apre la nuova memoria, invalida la cache, chiude la vecchia (PHC:432-460) |

### 3.7 DTO, campo per campo

Nomi esatti, tipi e valori predefiniti da DTO:5-120. «?» = può essere nullo.

**`PluginMetadataDto`**: `Id` testo, `Name` testo, `Description` testo, `ConfigFilePath` testo?, `UpdateIntervalMs` double, `Actions` `PluginActionDto[]`, `IsConfigurable` bool, `ConfigProperties` `PluginConfigPropertyDto[]`, `ImageDescriptors` `ImageDescriptorDto[]`.

**`PluginActionDto`**: `MethodName` testo, `DisplayName` testo.

**`ImageDescriptorDto`**: `Id` testo, `Name` testo, `Width` int32, `Height` int32, `MmfName` testo, `BufferSize` int64 (dimensione **totale** della memoria, intestazione compresa: HS:116,134). In `OnImageResize` il campo `Name` contiene l'**id** dell'immagine, non il nome (HS:706-707).

**`PluginConfigPropertyDto`**: `Key` testo, `DisplayName` testo, `Description` testo?, `Type` testo fra `String`, `Integer`, `Double`, `Boolean`, `Choice` (HS:569, `PluginConfigProperty.cs:3-10`), `Value` qualunque valore?, `MinValue` double?, `MaxValue` double?, `Step` double?, `Options` testo[]?.

**`ContainerDto`**: `Id` testo, `Name` testo, `IsEphemeralPath` bool, `Entries` `EntryDto[]`.

**`EntryDto`**: `Id` testo, `Name` testo, `Type` testo (`sensor`, `text`, `table`), `SensorValue` `SensorValueDto`?, `TextValue` testo?, `TableValue` `TableValueDto`?. Una voce che non è nessuno dei tre tipi arriva con `Type` vuoto (HS:528-560) e l'app la tratta come testo (PHC:335).

**`SensorValueDto`**: `Value`, `ValueMin`, `ValueMax`, `ValueAvg` float a 32 bit, `Unit` testo?.

**`TableValueDto`**: `Columns` testo[], `Rows` `TableCellDto[][]`, `DefaultFormat` testo.

**`TableCellDto`**: `Type` testo (`sensor` o `text`), `TextValue` testo?, `SensorValue` `SensorValueDto`?, `SensorName` testo?, `SensorUnit` testo?. Una cella che non è né sensore né testo diventa testo con `ToString()` o vuoto (TDC:51-55).

**`SensorUpdateBatchDto`**: `PluginId` testo, `Updates` `EntryUpdateDto[]`.

**`EntryUpdateDto`**: `ContainerId` testo, `EntryId` testo, `Type` testo, `SensorValue`?, `TextValue`?, `TableValue`?.

**`PluginPerformanceDto`**: `PluginId` testo, `UpdateTimeMilliseconds` int64, `CpuPercent` double.

### 3.8 Ciclo dei valori

**Nell'host** ci sono tre orologi:

| Ciclo | Attesa iniziale | Periodo | Riferimento |
|---|---|---|---|
| Plugin con `UpdateInterval > 0`: ognuno il suo ciclo, chiama `UpdateAsync` | 300 ms | durata dell'aggiornamento **più** l'intervallo | PW:91-118 |
| Ciclo dei valori: chiama `Update()` sui plugin con intervallo ≤ 0, poi confronta e spedisce | 300 ms | durata più 100 ms | HS:400-456 |
| Prestazioni | 2000 ms | 2000 ms | HS:458-495 |

Le eccezioni di `UpdateAsync` finiscono nel log dell'host e il ciclo continua (PW:106-109); quelle di `Update()` vengono ingoiate in silenzio (PW:47-50).

**Cosa conta come cambiato** (SSM:35-120):

- sensore: hash di `Value`, `ValueMin`, `ValueMax`, `ValueAvg`. L'**unità non c'è**: se cambia solo quella, non parte nulla;
- testo: confronto della stringa intera (non dell'hash, come scrive `PLUGIN-ARCHITECTURE.md:164`);
- tabella: numero di righe, di colonne e contenuto (`ComputeTableHash`, SSM:92-120). Nomi delle colonne, nomi e unità dei sensori non contano. Se cambia, viaggia **tutta la tabella**.

Particolarità dell'host che si vedono dal lato Rust:

- un testo `null` non risulta mai uguale a sé stesso (`lastVal is string`, SSM:61): viene rispedito **a ogni giro** con `TextValue` nullo, e l'app lo ignora (PHC:396);
- la chiave in memoria si calcola una volta per coppia (contenitore, voce) **senza il plugin** (SSM:11, 21-23). Se due plugin della stessa DLL hanno contenitore e voce con gli stessi id, condividono il valore ricordato: gli aggiornamenti dell'uno possono ripetersi a ogni giro o non partire affatto. Gli inclusi non hanno questo conflitto;
- il confronto segna il valore come spedito **prima** dell'invio (SSM:43, 64, 79). Se durante il giro una lista o una tabella viene modificata dal plugin, l'eccezione fa saltare l'intero invio (HS:449-452) e i valori già segnati non ripartono finché non cambiano ancora;
- le notifiche non vengono attese (`_jsonRpc?.NotifyAsync(…)` senza `await`, HS:668-736) e la lista `batches` è riusata al giro dopo (HS:404, 427). L'host non rallenta se l'app legge piano: il Rust deve svuotare il pipe sempre, senza fare lavoro pesante nel compito che legge.

Al primo giro la memoria dei valori è vuota, quindi tutte le voci vengono rispedite una volta. Le voci del contenitore `__images_…` non passano da qui: il loro testo non cambia mai.

**Nell'app** (PHC:375-410): la voce si trova con la chiave `{ContainerId}/{EntryId}` nel dizionario del plugin; se non c'è, l'aggiornamento è ignorato. Il tipo deve corrispondere a quello del proxy.

- Sensore: copia i quattro numeri, **non l'unità**. Effetto visibile: nel plugin Meteo il passaggio Metric/Imperial cambia i numeri ma non «°C» finché il plugin non viene ricaricato.
- Testo: copia se non nullo.
- Tabella: se numero di righe e colonne coincide e i tipi delle celle pure, aggiorna le celle sul posto (nomi di colonna, unità e nomi dei sensori restano quelli vecchi); altrimenti ricostruisce (PHC:494-574).

La struttura (contenitori e voci) è fissata a `OnPluginsLoaded`: voci aggiunte dopo dal plugin non compaiono mai nell'app, anche se l'host ne manda i valori.

### 3.9 Immagini in memoria condivisa

**Nome**: `InfoPanel.Image.{pid dell'host}.{pluginId}.{imageId}` (HS:115). Dopo il ridimensionamento numero N: stesso nome con suffisso `.v{N}`, N da 1 (PIW:110-111). Nessun prefisso `Global\` o `Local\`. Dopo un riavvio il pid cambia, quindi il nome si legge sempre da `MmfName`, non si ricostruisce.

**Struttura** (PIW:11-16, 38, 63-66, 146, 174-177), interi a 32 bit nell'ordine dei byte della macchina:

| Offset | Dimensione | Contenuto |
|---|---|---|
| 0 | 4 | indice del buffer attivo, 0 o 1 |
| 4 | 4 | larghezza |
| 8 | 4 | altezza |
| 12 | 4 | riservato, sempre 0 |
| 16 | L×A×4 | buffer 0 |
| 16 + L×A×4 | L×A×4 | buffer 1 |

Totale `16 + 2 × L × A × 4`. Pixel **RGBA a 8 bit, alfa premoltiplicata**, righe senza riempimento (`SKColorType.Rgba8888`, `SKAlphaType.Premul`, PIW:141,147).

**Scrittura** (host): all'inizio l'indice è 0 e il plugin disegna nel buffer 1 (PIW:54). `Invalidate()` scambia l'indice in modo atomico e sposta il plugin sull'altro buffer (PIW:73-89).

**Lettura** (app, PPI:67-82): legge l'indice in modo volatile, legge larghezza e altezza dall'intestazione, copia il buffer attivo. Se larghezza o altezza è 0 non c'è immagine. L'offset usa la dimensione del **descrittore**, non quella dell'intestazione (PPI:39,78). La memoria si apre in sola lettura con la dimensione `BufferSize` (PPI:43-44). Prima del primo `Invalidate` si legge un buffer tutto zero, cioè trasparente.

**Sincronizzazione**: solo l'indice. La documentazione dice «no tearing possible» (`PLUGIN-ARCHITECTURE.md:136`), ma non è garantito: se durante la copia il plugin pubblica un fotogramma e comincia il successivo, scrive proprio nel buffer che si sta copiando. Non esiste un contatore di fotogrammi: due scambi fra due letture lasciano lo stesso indice, quindi l'app non può sapere con certezza se l'immagine è cambiata.

**Ridimensionamento** (PIW:91-137, HS:700-718, PHC:432-460): l'host chiude la memoria vecchia, ne crea una con il nome nuovo, manda `OnImageResize`. L'app apre la nuova, la sostituisce nell'elenco, invalida la cache e chiude la vecchia. `Resize` con la stessa dimensione non fa nulla; con larghezza o altezza ≤ 0 lancia un'eccezione nel plugin (PIW:93-95).

**Se l'apertura fallisce** il costruttore del proxy scrive nel log e **non** lancia (PPI:41-60): l'immagine resta in elenco senza memoria e dà sempre «nessun fotogramma» (PPI:71). Succede con due ridimensionamenti ravvicinati: quando arriva l'avviso di `.v1` l'host l'ha già chiusa per creare `.v2`; il secondo avviso rimette a posto. In Rust non trattarlo come errore definitivo.

*Caso limite*: se il plugin ridimensiona prima che l'host abbia mandato `OnPluginsLoaded` (possibile, il suo ciclo parte 300 ms dopo `Initialize`, mentre altri plugin della stessa DLL si stanno ancora avviando), l'app riceve `OnImageResize` per un plugin che non conosce e lo scarta (PHC:437); poi riceve metadati con il nome della memoria vecchia, già chiusa. L'immagine resta vuota fino al ricaricamento.

**Nel disegno**: l'elemento immagine legge il testo del sensore; se inizia per `plugin-image://` si divide al primo `/` in id plugin e id immagine (`Cache.cs:41-91`). L'immagine in cache non scade (`Cache.cs:328-343`). A ogni disegno si copia il fotogramma; se la dimensione richiesta è identica si usa così com'è, altrimenti si ridimensiona con filtro cubico Mitchell (`LockedImage.cs:658-688`). Il commento `LockedImage.cs:665-670` racconta perché: con un'immagine 2650×720 il solo ridimensionamento a scala 1 occupava quasi tutto il thread di disegno.

### 3.10 Come un profilo identifica un dato di un plugin

La chiave è il testo salvato in `PluginSensorId`, con `SensorType = Plugin` (valore 2, `Enums/SensorType.cs:3-8`):

- contenitore normale: `/{pluginId}/{containerId}/{entryId}`
- contenitore con `IsEphemeralPath = true`: `/{pluginId}/{entryId}`

(PPM:341-343). Il confronto è esatto. La proprietà esiste su `SensorDisplayItem`, `ChartDisplayItem` (grafici, barre, ciambelle), `GaugeDisplayItem`, `SensorImageDisplayItem`, `HttpImageDisplayItem`, `TableSensorDisplayItem` (documento 01).

Un'immagine di plugin è un `HttpImageDisplayItem` con `PluginSensorId = /{pluginId}/__images_{pluginId}/{imageId}`; il valore testuale di quella voce è l'indirizzo `plugin-image://…`. Lo stesso elemento mostra anche un indirizzo web, se il testo è un URL (`Cache.cs:54-61`): così funziona l'icona del meteo.

**Identificativi ricavati dal nome**: quando il plugin non dà un id, si calcola con `IdUtil.Encode` (`IdUtil.cs:15-42`):

1. scomposizione Unicode NFD;
2. si tengono solo lettere, cifre e spazi, si scartano i segni diacritici;
3. ricomposizione NFC e minuscole;
4. ogni gruppo di spazi diventa `-`, via i `-` ai bordi;
5. si toglie tutto ciò che non è `a-z`, `0-9` o `-`.

Lo calcola l'host, il Rust riceve gli id già pronti. Serve solo per i test.

**Lettura del valore** (`SensorReader.cs:36-53`): un sensore dà min, max, media, attuale e unità; un testo dà solo il testo; una tabella dà la tabella, il formato predefinito e un riassunto testuale. Il riassunto è la prima riga con i valori separati da `, `, oppure `-` se non ci sono righe (`ProxyPluginTable.cs:16-36`).

**Testo di un sensore dentro una tabella** (`ProxyPluginSensor.cs:19-27`): una cifra decimale fissa più l'unità (`12.5%`, `450.0 MB`); con unità `%` i valori che si arrotondano a 100 e a 0 diventano `100%` e `0%`. L'arrotondamento è `Math.Round` su double, il separatore decimale segue la lingua di Windows.

**Formato delle tabelle**: `colonna:larghezza|colonna:larghezza`, per esempio `0:200|1:60|2:70|3:100`. Le colonne inesistenti si saltano; fra una colonna e l'altra ci sono 10 pixel (`TableSensorDisplayItem.cs:62-78`; `PanelDraw.cs:849-886`). Aggiungendo una tabella al profilo si copia il formato predefinito del plugin (`PluginSensors.xaml.cs:163-166`).

**Ordine nell'albero**: si ordina per `IndexOrder` (PM:407-411), che riparte da 0 per ogni plugin (PPM:335). Fra plugin diversi l'ordine dipende quindi dal dizionario e non è stabile. L'albero si rilegge ogni secondo ma si ricostruisce solo se cambia il **numero** delle voci, e le voci non vengono mai tolte (`PluginSensors.xaml.cs:19, 91-93, 95-121`).

**Grafici**: per ogni sensore di plugin usato in un grafico si tiene una coda di 4096 valori (`GraphDraw.cs:172-191`), dettagli nel documento 03.

### 3.11 Chiusura, cadute e riavvii

**Fermata voluta** (PHC:199-218, 576-601): `ShutdownAsync` con limite di 5 s, poi in ogni caso chiude JSON-RPC e pipe e, se il processo è ancora vivo, lo uccide **con tutti i figli** e lo aspetta 5 s. Alla chiusura dell'app tutti gli host si fermano in parallelo con un tetto complessivo di 2 s (PPM:76-97); al resto pensa il job object.

**Caduta** (PPM:241-310): l'evento arriva dal processo terminato o dal pipe chiuso, una volta sola per connessione (PHC:190-197). L'app toglie da `SENSORHASH` le voci dei plugin di quell'host, aspetta 2 s, chiude la vecchia connessione, rilancia e registra di nuovo i proxy.

La regola scritta è «al massimo 3 tentativi in 60 secondi» (PPM:33-34, `PLUGIN-ARCHITECTURE.md:194`). **Il codice fa altro**:

- un avvio riuscito azzera il contatore (PPM:46): un plugin che parte e poi cade viene riavviato **all'infinito**, ogni 2 s più il tempo di avvio;
- se invece il riavvio fallisce, non si riprova più: la connessione fallita non è mai entrata in `_connections`, quindi l'evento di caduta viene scambiato per una fermata voluta (PPM:42-57, 244-248). C'è un tentativo solo.

**Dopo un riavvio automatico** `RemoteWrappers` non viene rifatto (PPM:298-299, a differenza di PM:383-391). I pannelli della pagina Plugin restano legati alla connessione morta, con l'interruttore però acceso: azioni che non fanno nulla (PHC:167-171), tasti rapidi del cronometro muti, finché non si preme «Reload» o si spegne e riaccende. Le impostazioni si comportano in due modi: se erano già state caricate **restano visibili** ma ogni modifica va persa, perché `ApplyConfigAsync` restituisce una lista vuota senza errore (PHC:185; `_configLoaded` resta vero, PVM:276-279); se il riquadro nasce dopo la caduta non compaiono (PVM:241-247).

**Interruttore toccato durante i 2 s di attesa**: il riavvio programmato non viene mai annullato (PPM:283-299).

- Se l'utente spegne (può farlo solo finché il riquadro mostra ancora «acceso», cioè entro 1 s, PVM:42, 683), la connessione viene tolta ma `LaunchHostAsync` parte lo stesso: il plugin si riaccende da solo.
- Se l'utente accende, parte un secondo host; il riavvio lo toglie da `_connections`, lo uccide e ne lancia un altro (PPM:293-298), lasciando la pagina legata a quello ucciso.

**Job object** (JO): limite `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` `0x2000` (JO:26,177); il processo è assegnato al job già alla creazione con `PROC_THREAD_ATTRIBUTE_JOB_LIST` `0x0002000D` (JO:102-107,183); riga di comando `"{exe}" {argomenti}` (JO:110). Uscita ed errori vengono reindirizzati su due pipe anonimi i cui capi di lettura si chiudono subito (JO:65-86, 149-153): l'uscita dell'host va persa.

### 3.12 Attivazione: `plugins.bin`

Nonostante l'estensione è **testo semplice**: un percorso di DLL per riga, l'elenco dei plugin **spenti** (PM:48-80). Si scrive con `File.WriteAllLines`.

- Plugin inclusi: percorso relativo, `plugins\InfoPanel.Extras\InfoPanel.Extras.dll` (viene da `FileUtil.cs:17` e PM:313-318).
- Plugin aggiunti: percorso assoluto sotto ProgramData.
- Il confronto in lettura è esatto, maiuscole comprese (PM:267).

Si salva quando si accende o spegne un plugin (PVM:606), dopo un'installazione (PM:213) e una disinstallazione (PM:234). «Spento» significa «il suo host non è in esecuzione **in questo momento**» (PM:55-58). Conseguenza: se un plugin è caduto o non è partito e intanto l'utente ne accende un altro, quello caduto resta spento anche ai prossimi avvii.

`PluginStateHelper.cs` (hash delle DLL, file cifrato `PluginState.dat`) è interamente commentato: non va portato.

### 3.13 Azioni e tasti rapidi

Le azioni sono i metodi con `[PluginAction("Nome")]`: pubblici e senza parametri (HS:81-91, 334). Nota: gli esempi di `PLUGINS.md:285,292` usano `[PluginAction(DisplayName = "…")]`, che non compila, perché `DisplayName` è in sola lettura e il costruttore vuole il testo (`PluginActionAttribute.cs:12-17`).

`InvokePluginHotkeyActionAsync` (PM:442-471) cerca il plugin per id senza distinguere le maiuscole e il metodo distinguendole, poi chiama `InvokeActionAsync`. Lo usa solo il cronometro: id `infopanel-stopwatch`, azioni `Start`, `Stop`, `Reset` (`StopwatchHotkeySupport.cs:6`, `GlobalHotkeyService.cs:134-140, 238-243`). I riquadri per impostare i tasti compaiono nella scheda il cui nome in `PluginInfo.ini` è `InfoPanel.StopWatch` (PVM:548-549). Serve almeno un modificatore (`GlobalHotkeyService.cs:144`). I sei campi in `settings.xml` sono nel documento 02, compreso il difetto per cui non vengono riletti.

### 3.14 Impostazioni dei plugin

Il file `{pluginId}.config.json` è un oggetto piatto `chiave → valore`, indentato (HS:578, 625-642). Lo legge e lo scrive l'host: **l'app non lo tocca**, passa solo da `ApplyConfigAsync`. Alla lettura le chiavi sconosciute si ignorano (HS:603-604).

**Un valore di tipo sbagliato interrompe la lettura**: `CoerceJsonElement` è chiamata fuori dal `try` interno (HS:606-610), quindi l'eccezione salta tutte le chiavi successive (HS:619-622). Lanciano, per esempio, un numero dove è atteso un testo o un booleano (`GetString`) e un decimale dove è atteso un intero (`GetInt32`, HS:644-662). Le chiavi già lette restano applicate, le altre tengono il valore predefinito, e al primo cambio dall'interfaccia il file viene riscritto con quei predefiniti. Il port Linux converte ogni chiave da sola e arrotonda i decimali ([L] `PluginConfigStore.cs:61-68, 130-154`): è la versione più robusta. Conta solo se un giorno si riscrive l'host, o se il file viene modificato a mano.

Se il plugin dichiara un proprio `ConfigFilePath`, l'host non salva nulla (HS:241).

Lato interfaccia (PVM:289-530):

| Tipo | Controllo | Quando si applica |
|---|---|---|
| `String` | casella di testo | quando perde il fuoco (`PluginProperties.xaml:32`) |
| `Integer` | casella numerica, passo 1 se manca | a ogni cambio, dopo arrotondamento e limiti min/max |
| `Double` | casella numerica, passo 0.1 se manca | a ogni cambio, dopo i limiti |
| `Boolean` | interruttore | subito |
| `Choice` | menu a tendina con `Options` | subito |

Tipo sconosciuto: `String` (PVM:374). Per gli interi i limiti si calcolano con l'intero superiore del minimo e l'intero inferiore del massimo (PVM:329). Dopo ogni modifica si riallineano le **altre** proprietà con i valori restituiti dall'host (PVM:461-478), perché una può spegnerne un'altra. La proprietà appena modificata **non** viene riallineata (PVM:465): se l'host o il plugin la rifiuta o la corregge, l'interfaccia mostra il valore digitato e non quello vero. In Rust riallinearle tutte.

Le caselle numeriche mostrano 0 decimali per `Integer` e **al massimo 2** per `Double` (`PluginProperties.xaml:51, 76`): valori come 0.007 non si possono scrivere bene.

«Open Config File» e «Reload» compaiono solo se `ConfigFilePath` non è nullo (`PluginProperties.xaml:340-349`). «Reload» ferma e rilancia l'intero host, quindi tutti i moduli della stessa DLL (PM:401-405).

### 3.15 Consumi mostrati

- CPU: la calcola l'host. `tempo CPU consumato / (tempo trascorso × numero di processori) × 100`, fra 0 e 100 (HS:497-526). Vale per il processo, non per il singolo modulo: tutti ricevono lo stesso numero (HS:475-480).
- Memoria: la legge l'app dal contatore «Process / Working Set - Private», cercando l'istanza giusta per nome e numero (`Nome`, `Nome#1`, …) e confrontando il pid (PPM:140-188). Il ciclo gira ogni 2 s solo mentre la pagina Plugin è aperta (PPM:118-138, PVM:49-60).
- Formato: `F1` seguito da `MB` o `GB` a base 1024 (PVM:583-590).
- `UpdateTimeMilliseconds` arriva ma nessuna schermata lo mostra.

### 3.16 Installazione da ZIP

`InstallPluginFromZipAsync` (PM:164-217):

1. Sbircia la **prima voce** dello ZIP. Se contiene `(InfoPanel\.[a-zA-Z0-9]+)\/` è uno ZIP «con cartella» e quello è il nome; altrimenti vale il nome del file se corrisponde a `^InfoPanel\.[a-zA-Z0-9]+$` (PM:137-158).
2. Se un plugin con quel nome di cartella è già nell'elenco, lo ferma e lo toglie dall'elenco.
3. Estrae sovrascrivendo: ZIP con cartella nella cartella dei plugin, ZIP piatto in una cartella con il nome del file (PM:106-131).
4. Cancella lo ZIP, crea il descrittore, avvia il plugin, salva lo stato.

**Nomi ammessi**: dopo `InfoPanel.` solo lettere e cifre, un solo segmento. `InfoPanel.My.Plugin/` o `InfoPanel.My-Plugin/` non corrispondono e lo ZIP viene rifiutato, se non ha per caso un nome di file valido (PM:112, 122). L'espressione della prima voce non è ancorata all'inizio: `altro/InfoPanel.X/…` viene accettato ma estratto in `altro\InfoPanel.X`, mentre il descrittore punta a `InfoPanel.X`.

L'importazione a mano controlla la prima voce, poi copia lo ZIP nella cartella dei plugin e lo installa. Se il nome non è valido non succede nulla e l'utente non riceve messaggi. Se lo ZIP è vuoto o rovinato l'eccezione nasce **fuori** dal `try` (PVM:138-144) e non viene gestita qui (PVM:124-161). All'avvio si estraggono anche gli `InfoPanel.*.zip` trovati nella cartella (PM:82-99).

Difetti da non copiare: se l'estrazione fallisce, il plugin precedente è già uscito dall'elenco (PM:180-193); i file della versione vecchia non più presenti restano; un plugin spento, se aggiornato, si riaccende; uno ZIP rotto all'avvio blocca l'estrazione dei seguenti (PM:84-98); uno ZIP con cartella può scrivere anche in cartelle di altri plugin, perché si controlla solo la prima voce.

**Disinstallazione** (PM:223-248): ferma, toglie dall'elenco, salva lo stato, cancella la cartella; se la cancellazione fallisce c'è solo un avviso nel log. Il file `.config.json` resta.

### 3.17 Catalogo online

Il catalogo di partenza è `plugins.json` (19 voci: `repo`, `name`, `description`, `category`, più `minVersion` e `icon` facoltativi, `PLUGIN-REGISTRY.md:11-23`), ma **l'app non lo legge**: interroga `https://api.infopanel.net` (`InfoPanelApiService.cs:14`), che lo arricchisce con i dati delle release ogni ora (`PLUGIN-REGISTRY.md:3,76`).

| Chiamata | Accesso | Parametri | Risposta usata |
|---|---|---|---|
| `GET /v1/plugins` | no | `page` ≥ 1, `pageSize` 1-100 (l'app usa 20), `search`, `category` fra `media`, `monitoring`, `utilities`, `other`, `sort` fra `downloads`, `rating`, `name`, `newest` | `data[]` e `pagination` `{page, pageSize, total, totalPages}` |
| `GET /v1/plugins/{slug}` | facoltativo | — | come sopra più `stars`, `releases[]`, `userRating`, `hasDownloaded` |
| `POST /v1/plugins/{slug}/download` | sì | — | `downloadUrl` (può essere nullo), `downloads` |
| `POST /v1/plugins/{slug}/rate` | sì | corpo `{"rating": 1..5}` | `rating`, `averageRating`, `ratingCount` |
| `GET /v1/plugins/{slug}/versions` | no | — | non usata dall'app |

Fonte: `InfoPanel/ApiClient/openapi.json:1` (tutto su una riga), `InfoPanelApiClient.cs:1012-1387`, PBV:138-143.

Campi di un plugin in `data[]`: `slug`, `repoName`, `name`, `description`, `icon`, `author`, `authorUrl`, `authorAvatar`, `category`, `latestVersion`?, `minVersion`?, `downloadUrl`?, `sourceUrl`, `downloads`, `averageRating`, `ratingCount`. Una release: `version`, `downloadUrl`?, `changelog`, `changelogItems[]`, `publishedAt`.

- L'accesso all'account è richiesto dall'interfaccia per tutta la scheda Discover (`PluginBrowserControl.xaml:42`, PBV:49-56) e dal server solo per scaricare e votare.
- La ricerca parte 300 ms dopo l'ultimo tasto (PBV:68).
- **Installato?** Si confronta lo slug, poi `repoName`, con i nomi di cartella e gli slug locali, senza distinguere maiuscole (PBV:171-191, PBI:51-52).
- **Aggiornamento disponibile** se entrambe le versioni si leggono come `Version` di .NET e quella online è maggiore (PBI:57-63). Con `v1.2.0` o `1.2.0-beta` non si legge e l'aggiornamento non viene segnalato. `minVersion` non viene mai controllato. Il dettaglio scrive la versione con una `v` davanti (`PluginDetailControl.xaml:147, 242, 286`), segno che il server dovrebbe darla senza. *Conoscenza esterna*: per `Version` di .NET servono almeno due numeri («1» non si legge) e i numeri mancanti valgono meno di zero, quindi `1.0` è **minore** di `1.0.0` e l'aggiornamento verrebbe proposto.
- Lo scaricamento salva `{slug}.zip` nella cartella dei plugin, installa e scrive `.hub` (PDV:180-190). Se l'installazione fallisce restituendo nullo, l'interfaccia segna comunque «installato» (PDV:192). Uno ZIP senza cartella interna si installa solo se lo slug ha la forma `InfoPanel.Nome`, perché il nome della cartella si ricava dal nome del file (PM:120-125); la forma degli slug dei plugin non è documentata nel repo. Nessun controllo di integrità sul file.
- Ogni chiamata manda nello `User-Agent` la versione e il **nome del computer** (`InfoPanelApiService.cs:26-32`).

### 3.18 Plugin inclusi

Id del contenitore e delle voci ricavati dai costruttori e da `IdUtil.Encode`. Percorso completo: `/{plugin}/{contenitore}/{voce}`.

**InfoPanel.Extras** — `Version=1.0.0`, progetto `net8.0-windows`, librerie NAudio.Wasapi 2.3.0, OpenWeatherMap.Cache 3.0.0, Sentry 6.4.0, Serilog 4.3.1, System.Diagnostics.PerformanceCounter 10.0.6 (`InfoPanel.Extras.csproj:4,11-15`). `InfoPanel.Plugins.dll` è esclusa apposta dalla cartella (`:19-22`), per il motivo spiegato in 3.3.

| Plugin (id) | Intervallo | Contenitore → voci | Cosa usa di Windows |
|---|---|---|---|
| `clock-plugin` | 0, quindi ogni 100 ms (`ClockPlugin.cs:23`) | `clock` → `day`, `month`, `year`, `12-hour`, `24-hour`, `minute`, `second`, `pm` (1 di pomeriggio) | niente |
| `drive-info-plugin` | 2 s | uno per disco pronto all'avvio, id dal nome senza `\` (`C:` → `c`) → testi `name`, `type`, `volume_label`, `format`; sensori in MB `total_size`, `free_space`, `available_space`, `used_space` (`DriveInfoPlugin.cs:26-46`) | `DriveInfo` di .NET. Dischi inseriti dopo l'avvio non compaiono |
| `hwinfo-registry-plugin` | 1 s | uno per nome di sensore, **con percorso corto**: `/hwinfo-registry-plugin/{indice}` (`HWiNFORegistryPlugin.cs:43-48`) | registro `SOFTWARE\HWiNFO64\VSB` in HKCU, poi HKLM: valori `Sensor{n}`, `Label{n}`, `Value{n}`, `ValueRaw{n}` |
| `network-info-plugin` | 5 s | `public-ip` → `ipv4`, `ipv6`; uno per scheda (id = identificativo della scheda) → `id`, `name`, `description`, `status`, `speed` in Mbps, `ipv4-0…`, `ipv6-0…` | `NetworkInterface`. IP pubblico da `https://api.ipify.org` e `https://api6.ipify.org` ogni 12 giri (`NetworkInfoPlugin.cs:17-22, 104, 114`) |
| `system-info-plugin` | 1 s | `uptime` → testi `formatted`, `days`, `hours`, `minutes`, `seconds`; `processes` → `process-count`, `thread-count`, `handle-count`, `cpu-usage` %, `cpu-utility` %, `memory-usage` e `memory-compression` con unità `" MB"`, **spazio iniziale compreso** (`SystemInfoPlugin.cs:22-23`; altrove è `"MB"`), tabelle `top-cpu-usage`, `top-cpu-utility`, `top-memory-usage` | contatori «Processor Information» e «Process V2» (`SystemInfoPlugin.cs:175-187`) |
| `volume-plugin` | 250 ms | `default` e uno per uscita audio attiva (id = identificativo del dispositivo) → `device_friendly_name`, `friendly_name`, `short_name`, `volume` %, `mute` (`True`/`False`) | Core Audio tramite NAudio |
| `weather-plugin` | 1 min | `weather` → testi `name`, `weather`, `weather_desc`, `weather_icon`, `weather_icon_url`; sensori `temp`, `max_temp`, `min_temp`, `pressure`, `sea_level`, `ground_level`, `feels_like`, `humidity`, `wind_speed`, `wind_deg`, `wind_gust`, `clouds`, `rain`, `snow` | niente; servizio openweathermap.org con chiave |

Impostazioni: Meteo ha `APIKey`, `City`, `MeasurementSystem` (`Metric`/`Imperial`) e l'azione `LaunchApiUrl` «Get API Key» (`WeatherPlugin.cs:50-77, 172-188`); Sistema ha `Blacklist`, elenco di processi separati da virgole (`SystemInfoPlugin.cs:32, 40-59`).

Tabelle di Sistema: colonne `Process Name`, `Usage`, `Utility`, `Memory`; formato `0:200|1:60|2:70|3:100` (`SystemInfoPlugin.cs:25, 276-279`). Contengono tutti i processi **raggruppati per nome** (`:210, 224-233`) meno quelli della `Blacklist`, confrontata con le maiuscole (`:284`); non sono i primi dieci (`:282-295`). Tre tabelle intere cambiano ogni secondo: è il traffico più pesante del protocollo.

- In `OnPluginsLoaded` le tabelle hanno **0 colonne e 0 righe** (`:26-28`). Dopo il primo aggiornamento hanno 4 colonne e ancora 0 righe, perché manca il campione precedente (`:204`). I dati arrivano dal secondo aggiornamento.
- `NaN` nasce solo se il contatore totale non avanza fra due campioni e il processo neppure (0/0); se avanza solo il processo si ha un infinito (`:206-217`).
- Il plugin riempie la **stessa** tabella che l'host sta leggendo da un altro thread, partendo da `Rows.Clear()` (`:253-264, 272`). Possono quindi arrivare tabelle a metà o saltare interi invii (3.8). Il Rust non deve dare per scontato un numero di righe stabile.

Altri comportamenti degli inclusi da conoscere:

- **HWiNFO**: contenitori e voci si leggono una volta sola, in `Load` (`HWiNFORegistryPlugin.cs:24-57`). Se HWiNFO parte dopo InfoPanel non compare nulla fino al ricaricamento. I numeri si leggono con `float.TryParse` senza lingua fissa (`:45, 74`): seguono le impostazioni di Windows.
- **Volume**: senza un'uscita audio predefinita `GetDefaultAudioEndpoint` è fuori da ogni `try` (`VolumePlugin.cs:26-27`): se lancia, il plugin intero manca. I dispositivi collegati dopo l'avvio non hanno un contenitore; `default` invece segue i cambi (`:85-104`).
- **Rete**: gli indirizzi sono tante voci quante all'avvio (`NetworkInfoPlugin.cs:52-62`); quelli aggiunti dopo non compaiono.
- **Meteo**: le voci valgono `-` e 0 finché mancano chiave e città (`WeatherPlugin.cs:202-205`). Gli errori di rete o di chiave sono ingoiati senza log (`:257-259`).
- **Minimi, massimi e medie** li calcola `PluginSensor` nell'host: minimo e massimo partono dal valore del **costruttore**, quasi sempre 0, quindi il minimo di una temperatura resta 0; la media è sugli ultimi 60 campioni (`PluginSensor.cs:9-39`).

**InfoPanel.StopWatch** — `Version=1.0.2`. Plugin `infopanel-stopwatch`, 100 ms, contenitore `stopwatch` → testi `elapsed` (`HH:MM:SS.cc`), `state` (`Running`/`Stopped`); sensori `seconds_total`, `hours`, `minutes`, `seconds`. Azioni `Start`, `Stop`, `Reset` (`StopwatchPlugin.cs:14-43, 68-100`). Il tempo si perde alla chiusura dell'host.

`InfoPanel.Plugins.Simulator` è uno strumento da console per provare un plugin senza l'app; ha percorsi fissi di sviluppo (`Simulator/Program.cs:8-13`). Non va portato.

---

## 4. Inventario delle funzioni

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| P08-01 | Trova i plugin inclusi ammessi | sì | PM:307-320 | no (percorsi) |
| P08-02 | Trova i plugin aggiunti | sì | PM:322-326 | cartella ProgramData |
| P08-03 | Estrae all'avvio gli ZIP lasciati nella cartella | sì | PM:82-99 | no |
| P08-04 | Legge `PluginInfo.ini` | sì | PL:10-30 | no |
| P08-05 | Legge e scrive `.hub` | no | PM:337-350 | no |
| P08-06 | Legge `plugins.bin` | sì | PM:69-80 | cartella LocalAppData |
| P08-07 | Scrive `plugins.bin` | sì | PM:48-66 | cartella LocalAppData |
| P08-08 | Avvia in sequenza i plugin attivi | sì | PM:250-300 | no |
| P08-09 | Crea il pipe con nome casuale | no | PHC:63-74 | named pipe Win32 |
| P08-10 | Lancia l'host nascosto | no | PHC:76-105, JO:48-155 | `CreateProcess` |
| P08-11 | Lega l'host alla vita dell'app | no | JO:16-42, 98-107 | Job Object |
| P08-12 | Limiti di tempo di avvio (30, 30, 10 s) | no | PHC:115-160 | no |
| P08-13 | Client JSON-RPC: richieste e risposte | no | PHC:131-188 | no |
| P08-14 | Ricezione delle notifiche | no | PHC:310-460 | no |
| P08-15 | Chiamata `InitializeAsync` | no | PHC:144-148 | no |
| P08-16 | Costruzione dei proxy da `OnPluginsLoaded` | sì | PHC:310-373 | no |
| P08-17 | Registro dei sensori con id a percorso | sì | PPM:328-359 | no |
| P08-18 | Aggiornamento di sensori e testi | sì | PHC:388-398 | no |
| P08-19 | Aggiornamento e ricostruzione delle tabelle | sì | PHC:399-406, 494-574 | no |
| P08-20 | Lettura di un valore per il disegno | sì | `SensorReader.cs:36-53` | no |
| P08-21 | Testo di sensore e di tabella | sì | `ProxyPluginSensor.cs:19-27`, `ProxyPluginTable.cs:16-36` | no |
| P08-22 | Apertura della memoria condivisa di un'immagine | sì | PPI:32-61 | file mapping con nome |
| P08-23 | Copia del fotogramma attivo | sì | PPI:67-82 | file mapping |
| P08-24 | Cambio di dimensione di un'immagine | sì | PHC:432-460 | file mapping |
| P08-25 | Indirizzo `plugin-image://` | sì | `Cache.cs:80-91, 305-348` | no |
| P08-26 | Invalidazione delle immagini alla chiusura | no | PHC:246-254, `Cache.cs:354-365` | no |
| P08-27 | Fermata ordinata di un host | no | PHC:199-218 | no |
| P08-28 | Uccisione dell'host e dei suoi figli | no | PHC:576-601 | albero dei processi |
| P08-29 | Fermata di tutti gli host entro 2 s | no | PPM:76-97 | no |
| P08-30 | Rilevamento della caduta | sì | PHC:108-112, 133-137, 190-197 | no |
| P08-31 | Riavvio automatico | sì | PPM:241-310 | no |
| P08-32 | Pulizia dei sensori di un plugin fermo | sì | PM:352-371, PPM:312-326 | no |
| P08-33 | Accensione e spegnimento | sì | PVM:592-616 | no |
| P08-34 | Ricaricamento | sì | PM:401-405, PVM:188-204 | no |
| P08-35 | Esecuzione di un'azione | sì | PHC:165-174, PVM:225-237 | no |
| P08-36 | Tasti rapidi del cronometro | sì | PM:442-471, `GlobalHotkeyService.cs:134-166` | `RegisterHotKey` |
| P08-37 | Lettura delle impostazioni di un plugin, dai metadati (non da `GetConfigPropertiesAsync`, mai chiamata) | sì | PVM:239-261, HS:104-106 | no |
| P08-38 | Modifica di un'impostazione con limiti e tipo | sì | PVM:308-455 | no |
| P08-39 | Riallineamento delle altre impostazioni | sì | PVM:460-478 | no |
| P08-40 | Apertura del file di configurazione | sì | `PluginProperties.xaml:340` | apertura con il programma associato |
| P08-41 | CPU dell'host | sì | PHC:418-430 | no (la calcola l'host) |
| P08-42 | Memoria dell'host | sì | PPM:118-188, PHC:264-283 | contatori di prestazioni |
| P08-43 | Importazione di uno ZIP a mano | sì | PVM:124-161 | finestra di scelta file |
| P08-44 | Riconoscimento ZIP con cartella o piatto | no | PM:106-158 | no |
| P08-45 | Installazione e aggiornamento da ZIP | sì | PM:164-217 | no |
| P08-46 | Disinstallazione con conferma | sì | PM:223-248, PVM:619-650 | no |
| P08-47 | Elenco e schede dei plugin installati | sì | PVM:67-120, 657-721 | no |
| P08-48 | Albero dei sensori dei plugin | sì | `PluginSensors.xaml.cs:58-122` | no |
| P08-49 | Aggiunta di immagine o tabella al profilo | sì | `PluginSensors.xaml.cs:144-169` | no |
| P08-50 | Catalogo: elenco, ricerca, filtri, pagine | sì | PBV:110-169 | no |
| P08-51 | Catalogo: installato e aggiornabile | sì | PBV:171-191, PBI:50-64 | no |
| P08-52 | Catalogo: dettaglio e versioni | sì | PDV:89-153 | no |
| P08-53 | Catalogo: scarica e installa | sì | PDV:156-206 | no |
| P08-54 | Catalogo: disinstalla | sì | PDV:209-245 | no |
| P08-55 | Catalogo: voto | sì | PDV:248-277 | no |
| P08-56 | Esclusione degli host dal controllo «già in esecuzione» | no | `App.xaml.cs:264-268, 576-598` | WMI. Inutile con un eseguibile host separato |
| P08-57 | Apertura della cartella dei plugin | sì | `PluginsPage.xaml:63-64` | Esplora file |

---

## 5. Cosa cambia nel port Linux

Il port Linux ha fatto la scelta opposta: **niente processi separati**. I plugin girano dentro l'app.

| Tema | Windows | Linux |
|---|---|---|
| Isolamento | un processo per cartella | stesso processo, `AssemblyLoadContext` per pacchetto ([L] `README.md:228-232`) |
| Protocollo | JSON-RPC su pipe | nessuno, chiamate dirette ([L] `PluginMonitor.cs:142-167`) |
| Immagini | memoria condivisa con nome | due bitmap in memoria con un blocco, contatore di fotogrammi e segnale «fotogramma letto» ([L] `InProcPluginImageWriter.cs:23-29, 74-83`) |
| Contratto grafico | — | aggiunto `LastFrameConsumed`, vero per chi non lo sa dire ([L] `IPluginImageWriter.cs:31-37`) |
| Impostazioni | applicate **dopo** `Initialize` | applicate **prima**, così contano anche numero di bande e dimensioni ([L] `PluginMonitor.cs:370-376`). Stesso nome di file |
| Cartella dei plugin | ProgramData | `{cartella dati}/plugins`, la stessa dei `.config.json` ([L] `FileUtil.cs:18-20`, `PluginConfigStore.cs:28-30`) |
| Spegnimento | per pacchetto | anche per singolo modulo, in `plugin-modules.bin`, un id per riga ([L] `PluginMonitor.cs:304-366`) |
| Plugin non usati | girano sempre | si mettono in pausa, dopo 5 minuti si fermano, ripartono entro un secondo quando servono ([L] `PluginMonitor.cs:228-294`) |
| Installazione da ZIP | subito attiva | serve riavviare l'app ([L] `PluginsPage.axaml:138`) |
| Catalogo online | sì | assente |
| Inclusi | Extras, StopWatch | anche AudioSpectrum ([L] `PluginMonitor.cs:181`) |

**Plugin inclusi su Linux**: Orologio e Cronometro uguali; Dischi uguale tranne la pulizia in `Close`; Rete senza le cache; Meteo con un'altra libreria, conversioni locali e contenitore chiamato come la città ([L] `WeatherPlugin.cs:167`), quindi con **id diversi** da Windows; Sistema legge `/proc/stat` e `/proc/meminfo`, non ha `cpu-utility`, `memory-compression`, `top-cpu-utility`, e la tabella CPU è ordinata per memoria ([L] `SystemInfoPlugin.cs:210-215`), con le colonne `Usage` e `Utility` sempre a 0 (`:236-237`) e `handle-count` sempre a 0 (`:178`); Volume è un segnaposto con le sole voci `volume` (sempre 0) e `mute` (sempre `N/A`), ogni 50 ms ([L] `VolumePlugin.cs:14, 16-23`). HWiNFO via registro non c'è.

**Impostazioni degli inclusi su Linux**: Sistema, Smart, Meteo e MangoHud leggono ancora un file `InfoPanel.Extras.dll.ini`, accanto alla DLL o nella cartella dati ([L] `Config.cs:15-53`). Sistema non è configurabile dall'interfaccia: la `Blacklist` sta solo lì ([L] `SystemInfoPlugin.cs:44-48`). C'è anche un **difetto da non copiare**: le impostazioni salvate si applicano prima di `Initialize` ([L] `PluginMonitor.cs:374-376`), ma l'`Initialize` del Meteo le sovrascrive con quelle dell'ini ([L] `WeatherPlugin.cs:141-157`). La città dell'ini esiste sempre, `Singapore` per default ([L] `Config.cs:86-89`), quindi quella scelta nell'interfaccia si perde a ogni avvio; lo stesso accade alla `LogFolder` di MangoHud ([L] `MangoHudPlugin.cs:87-98`). Su Windows l'ini non esiste più e vale solo il `.config.json`: per questi plugin fa fede Windows.

In più ci sono: `smart-plugin`, salute dei dischi da `/run/infopanel/smart.json` prodotto da un servizio con privilegi ([L] `SmartPlugin.cs:16`); `mangohud-plugin`, FPS dai file CSV di MangoHud ([L] `MangoHudPlugin.cs`); `audio-spectrum`, spettro audio a circa 30 fotogrammi al secondo, 24 impostazioni, 12 stili, 9 schemi di colore, cattura con `parec` ([L] `AudioSpectrumPlugin.cs:37, 342-402`, `AudioCapture.cs:50-60`).

I percorsi dei sensori sono gli stessi sulle due piattaforme ([L] `README.md:425-428`), salvo il caso del Meteo.

**Per il Rust su Linux** (fase successiva): il programma Rust non può ospitare DLL .NET al suo interno, quindi anche lì servirà un host separato. `HostService` usa `MemoryMappedFile.CreateOrOpen` con un nome (HS:118); la ragione per cui il port ha scelto bitmap in memoria non è spiegata in termini di sistema operativo, ma vedi il dubbio 8.10: su Linux quell'API non dovrebbe funzionare, e l'host andrà adattato.

---

## 6. Indicazioni per il Rust

### 6.1 Moduli e stima

| Modulo | Contenuto | Righe |
|---|---|---|
| `plugin/ipc/dto.rs` | tipi di 3.7 con lettura tollerante | 220 |
| `plugin/ipc/framing.rs` | incorniciatura dei messaggi | 150 |
| `plugin/ipc/rpc.rs` | richieste in attesa, notifiche, limiti di tempo | 280 |
| `plugin/process/windows.rs` | pipe, avvio, job object, fine del processo | 330 |
| `plugin/connection.rs` | stati di una connessione, avvio, chiusura | 330 |
| `plugin/manager.rs` | ricerca, attivazione, riavvii, ricaricamento | 420 |
| `plugin/registry.rs` | sensori per chiave, tabelle, testi | 260 |
| `plugin/image.rs` | memoria condivisa, copia, ridimensionamento | 200 |
| `plugin/state.rs`, `info.rs` | `plugins.bin`, `PluginInfo.ini`, `.hub` | 150 |
| `plugin/install.rs` | ZIP, aggiornamento, disinstallazione | 260 |
| `plugin/config.rs` | tipi, limiti, conversioni | 180 |
| `plugin/catalog.rs` | chiamate al catalogo e confronto versioni | 250 |
| `plugin/metrics.rs` | memoria del processo | 90 |
| pagina Plugin | schede, impostazioni, catalogo, dettaglio | 800 |
| **Totale** | | **circa 3900** |
| Test | in più | circa 1300 |

La pagina Plugin dipende dalla libreria grafica scelta: è la voce più incerta.

### 6.2 Quale host lanciare

La decisione «stesso `InfoPanel.Plugins.Host.exe`» è praticabile, con tre avvertenze:

1. **Riga di comando**: `InfoPanel.Plugins.Host.exe --pipe "<nome>" --plugin "<dll>"`, **senza** `--plugin-host`. L'opzione non è dichiarata in HP:7-12; *conoscenza esterna*: `System.CommandLine` rifiuta le opzioni sconosciute e il processo uscirebbe subito.
2. **Librerie mancanti per i plugin di terzi** (3.2). *Conoscenza esterna*: i framework disponibili sono elencati nel file `InfoPanel.Plugins.Host.runtimeconfig.json` accanto all'eseguibile; aggiungendovi `Microsoft.WindowsDesktop.App` e `Microsoft.AspNetCore.App` l'host li carica senza ricompilare. Da provare sul PC dell'amico. Vale solo se l'host dipende da un .NET installato; la pubblicazione attuale è `--self-contained` (`dotnet-desktop.yml:45`), e in quel caso i framework non si aggiungono da quel file. In alternativa, un piccolo progetto nostro che compila gli stessi sorgenti con il profilo Windows completo.
3. **Chiusura**: dopo `ShutdownAsync` l'host separato chiude la connessione dall'interno della chiamata (HP:44, HS:397). *Conoscenza esterna*: la risposta potrebbe non arrivare mai. Il Rust deve considerare riuscita la chiusura anche se il pipe si chiude prima della risposta, poi aspettare l'uscita del processo e solo allora ucciderlo.

Come percorso d'emergenza conviene saper lanciare anche `InfoPanel.exe --plugin-host` di un'installazione esistente: stesso protocollo, compatibilità massima. Basta un'opzione nascosta.

Passare all'host un percorso **assoluto** della DLL, ma continuare a scrivere in `plugins.bin` la forma relativa dei plugin inclusi. Tenere quindi due campi distinti: `dll_path` e `state_key`.

### 6.3 Forma attesa dei messaggi (*conoscenza esterna*, da confermare con una cattura)

Con i costruttori usati qui, StreamJsonRpc dovrebbe comportarsi così:

- ogni messaggio è preceduto da un'intestazione in stile HTTP: `Content-Length: N`, riga vuota, poi N **byte** di JSON UTF-8. Può comparire anche `Content-Type`: va accettato e ignorato. Le righe finiscono con `\r\n`;
- JSON-RPC 2.0, argomenti in un array;
- proprietà con la grafia del C# (maiuscola iniziale); chiavi del dizionario di `OnPluginsLoaded` invariate;
- i campi nulli potrebbero essere **omessi** oppure scritti `null`: accettare entrambi;
- `NaN` e infinito nei `float` potrebbero arrivare come **testo** (`"NaN"`, `"Infinity"`, `"-Infinity"`): `serde_json` non li legge come numeri, serve una funzione apposta. Caso reale: le tabelle di Sistema (3.18);
- un errore arriva come `{"error":{"code":…,"message":…,"data":…}}`; usare solo `message`;
- una richiesta annullata genera `$/cancelRequest`. Al Rust non serve: i metodi dell'host non si possono interrompere.

Esempio atteso, un'inizializzazione:

```
→ {"jsonrpc":"2.0","id":1,"method":"InitializeAsync","params":[]}
← {"jsonrpc":"2.0","method":"OnPluginsLoaded","params":[[{"Id":"infopanel-stopwatch","Name":"Stopwatch",…}],{"infopanel-stopwatch":[{"Id":"stopwatch","Name":"Stopwatch","IsEphemeralPath":false,"Entries":[{"Id":"elapsed","Name":"Elapsed","Type":"text","TextValue":"00:00:00.00"},…]}]}]}
← {"jsonrpc":"2.0","id":1,"result":[{"Id":"infopanel-stopwatch",…}]}
← {"jsonrpc":"2.0","method":"OnSensorUpdate","params":[[{"PluginId":"infopanel-stopwatch","Updates":[{"ContainerId":"stopwatch","EntryId":"state","Type":"text","TextValue":"Stopped"}]}]]}
→ {"jsonrpc":"2.0","id":2,"method":"InvokeActionAsync","params":["infopanel-stopwatch","Start"]}
```

Regole di lettura consigliate: ogni campo con valore predefinito, campi sconosciuti ignorati, intestazioni senza distinzione di maiuscole, un tetto alla dimensione del messaggio (per esempio 64 MB) con errore chiaro. Rispondere con «metodo non trovato» se l'host mandasse una richiesta con `id` che non conosciamo.

### 6.4 Tipi proposti

```rust
enum PluginValue {
    Sensor(SensorValue),          // f32 ×4 + unità
    Text(Arc<str>),
    Table(Arc<PluginTable>),      // colonne, righe di celle, formato predefinito
}

struct PluginEntry { key: Arc<str>, name, plugin_id, container_id, order: (u32, u32), value }

enum HostState { Stopped, Starting, Running, Restarting { attempt: u8 }, Failed(String) }
```

- Un compito per connessione che possiede il pipe, legge i messaggi e aggiorna il registro. Il registro si legge dal disegno senza bloccare a lungo: per le tabelle si sostituisce un `Arc` intero, niente aggiornamento cella per cella.
- `order` = (posizione del plugin, posizione della voce): rende stabile l'albero.
- `HostState::Failed` con il motivo va mostrato nella scheda, insieme agli errori di `OnPluginError`: oggi l'utente non li vede.

### 6.5 Difetti da correggere

1. Aggiornare anche l'unità quando arriva un valore nuovo.
2. Riavvii: contare le cadute in una finestra di 60 s senza azzerare al primo avvio riuscito; riprovare anche se il riavvio fallisce; oltre 3, stato «fallito» visibile.
3. Dopo un riavvio rifare i collegamenti di azioni, impostazioni e tasti rapidi: passare sempre dal gestore per id, non conservare la connessione.
4. Distinguere «spento dall'utente» da «non in esecuzione» quando si scrive `plugins.bin`.
5. Conservare gli `OnImageResize` arrivati prima di `OnPluginsLoaded` e applicarli dopo.
6. Avviare i plugin in parallelo, pochi alla volta.
7. ZIP: controllare **tutte** le voci (nessuna fuori dalla cartella attesa), estrarre in una cartella provvisoria e poi scambiare.
8. Dire all'utente quando uno ZIP è rifiutato.
9. Annullare il riavvio programmato se nel frattempo il plugin viene spento, acceso o disinstallato (3.11).
10. Accorgersi subito se l'host muore prima di collegarsi (3.3).
11. Un `PluginInfo.ini` rovinato o una cartella `plugins` mancante devono togliere un plugin, non tutti (8.7).
12. Riallineare anche la proprietà appena modificata con il valore restituito dall'host (3.14).
13. Limiti di tempo locali: allo scadere si smette di aspettare e si procede, senza dipendere dalla risposta dell'host (8.12).

### 6.6 Immagini

- Aprire con `OpenFileMappingW` in sola lettura e `MapViewOfFile`. Controllare che `BufferSize` sia almeno `16 + 2·L·A·4` prima di leggere; larghezza e altezza dal processo host non sono fidate.
- L'indice si legge con un'operazione atomica (`Acquire`). Accettare solo 0 e 1.
- Contro i fotogrammi a metà: leggere l'indice, copiare, rileggerlo; se è cambiato, ripetere una o due volte.
- Usare la dimensione dell'intestazione solo se coincide con il descrittore.
- Tenere la mappatura viva (`Arc`) finché una copia è in corso: nel C# la chiusura dopo un ridimensionamento o una caduta (PHC:452, 616-624) non si coordina con `GetCurrentFrame`, che legge il puntatore senza blocco (PPI:67-82).
- La copia si fa in un buffer riutilizzato, una volta per giro di disegno anche se l'immagine compare in più elementi.

### 6.7 Avvio del processo e job object

- La libreria standard di Rust non assegna il job alla creazione. Due strade: `CreateProcessW` con `PROC_THREAD_ATTRIBUTE_JOB_LIST`, come oggi, oppure avvio sospeso, `AssignProcessToJobObject`, ripresa.
- **Non** mettere l'app stessa nel job: alla chiusura verrebbero uccisi anche browser o installatori lanciati da lei.
- Uscita ed errori su `NUL`.
- Gli argomenti contengono percorsi con spazi: usare la composizione della riga di comando della libreria, non concatenare a mano.
- Il pipe va creato prima di lanciare l'host, con accesso limitato all'utente e connessioni remote rifiutate.

### 6.8 Crate candidati (tutti da verificare: versioni, manutenzione, audit)

| Uso | Candidato |
|---|---|
| Asincrono e pipe con nome | `tokio` (`net::windows::named_pipe`) |
| JSON | `serde`, `serde_json` |
| API di Windows | `windows` |
| ZIP | `zip` |
| INI | lettore scritto a mano, bastano 40 righe |
| HTTP | `reqwest` o `ureq` |
| Versioni | confronto a mano: `Version` di .NET ha da 2 a 4 numeri, non è semver |
| Errori | `thiserror` |

Il protocollo è piccolo: conviene scriverlo a mano invece di adattare una libreria JSON-RPC generica.

### 6.9 Trappole di traduzione

1. Lunghezza del messaggio in byte, non in caratteri: unità come `°C` occupano più byte.
2. `Value` nelle impostazioni è di qualunque tipo: tenerlo come `serde_json::Value`.
3. I `float` a 32 bit vanno letti come `f32` e poi convertiti, altrimenti l'arrotondamento a una cifra può cambiare.
4. `Math.Round` di .NET arrotonda le metà al pari; `f64::round` no. Usare `round_ties_even`.
5. Le chiavi di `SENSORHASH` distinguono le maiuscole; il confronto di cartelle e slug no.
6. `plugins.bin` va scritto con fine riga di Windows per restare identico a quello attuale; in lettura accettare entrambi e il BOM.
7. `IsSubdirectoryOf` è un semplice «inizia con» (`PathExtensions.cs:19`): `plugins2` risulterebbe dentro `plugins`. Confrontare per componenti.
8. Il Meteo apre il browser dall'interno dell'host (`WeatherPlugin.cs:177-181`): il processo eredita il job e i privilegi dell'host.

---

## 7. Come provarlo senza hardware

Nessuna parte di questa zona richiede un pannello. Il problema è un altro: l'host e i plugin inclusi sono per Windows, noi siamo su Linux.

### 7.1 Test che girano su Linux

| Test | Come |
|---|---|
| Incorniciatura | byte spezzati in ogni punto, due messaggi in un blocco solo, `Content-Type` presente, lunghezza assente o assurda, testo con `°` |
| DTO | campi mancanti, nulli, in più; `"NaN"`; `Type` vuoto; tabella con righe più corte delle colonne |
| Sequenza | un host finto in Rust su un canale in memoria: notifica prima della risposta, dopo, mai arrivata; errore di inizializzazione; pipe chiuso durante `ShutdownAsync` |
| Registro | chiave normale e corta; aggiornamento di voce ignota; tipo sbagliato; tabella che cambia forma |
| Riavvii | orologio finto: 3 cadute in 60 s, caduta dopo 61 s, avvio che fallisce |
| Immagini | scrittura e lettura su un blocco di memoria qualunque: indice 0 e 1, indice 7, dimensioni incoerenti, scambio durante la copia, ridimensionamento prima di `OnPluginsLoaded` |
| `plugins.bin` | percorsi relativi e assoluti, righe vuote, file assente |
| `PluginInfo.ini` | i due file veri del repo: uno con BOM, uno senza `Website` |
| ZIP | con cartella, piatto, vuoto, prima voce fuori posto, voce con `..`, separatori `\` |
| Versioni | `1.0`, `1.0.0.0`, `v1.0`, `1.0-beta`, vuota |

`HostService`, `PluginLoader` e i DTO sono `net8.0` puri: è plausibile compilare l'host su Linux e collegarlo a StopWatch per catturare messaggi veri, ma l'app e l'host parlano su pipe di Windows, che su Linux .NET realizza in altro modo (*conoscenza esterna*). In questa fase non l'abbiamo provato, per il limite di memoria del PC.

### 7.2 Da fare sul PC Windows dell'amico

1. **Cattura del protocollo**: un piccolo programma Rust che crea il pipe, lancia `InfoPanel.Plugins.Host.exe` con StopWatch, salva i byte grezzi per 10 secondi, preme `Start`, chiude. Il file diventa il dato di prova dei test su Linux. **È il primo passo di tutta la zona**: conferma 6.3 in una volta sola.
2. Stessa cosa con Extras, per tabelle e dimensioni dei messaggi.
3. Due o tre plugin veri dal catalogo, scelti fra quelli che toccano Windows (per esempio `InfoPanel.Windows11NowPlaying`, `InfoPanel.RTSS`, `InfoPanel.OBS`), con l'host separato e con `InfoPanel.exe --plugin-host`: confronto dei log.
4. Una copia di `plugins.bin`, di una cartella di plugin e di un `.config.json`. Attenzione: il `.config.json` del Meteo contiene la chiave personale in chiaro.

### 7.3 Dati e test già presenti

- [L] `tests/InfoPanel.App.Tests/PluginPersistenceTests.cs`: lo stato si salva anche se la cartella dati è sparita.
- [L] `tests/InfoPanel.Core.Tests/PluginLoaderSmokeTests.cs`: Extras si carica in una cartella senza `InfoPanel.Plugins.dll`.
- [L] `tests/InfoPanel.Core.Tests/SensorDemandTests.cs`: quali plugin servono a un profilo.
- `plugins.json` e `InfoPanel/ApiClient/openapi.json` per il catalogo.

Non esistono catture del protocollo né test dell'host in nessuno dei due repo.

---

## 8. Dubbi e punti non chiari

1. **Forma esatta dei messaggi** (6.3): dedotta dalla conoscenza della libreria, non dal repo. Il pacchetto StreamJsonRpc non è presente su questo PC. Da chiudere con la cattura di 7.2.
2. **`InfoPanel.Plugins.Host.exe` è davvero distribuito?** Il progetto è referenziato (`InfoPanel.csproj:277`) e l'installatore copia tutta la cartella di pubblicazione (`setup.iss:44`), ma non risulta se l'eseguibile ci sia e se parta. Chiedere all'amico di guardare in `C:\Program Files (x86)\InfoPanel` e in `C:\Program Files\InfoPanel`: la cartella è `{autopf}\InfoPanel` (`setup.iss:22`) e manca `ArchitecturesInstallIn64BitMode`, quindi la prima è la più probabile (*conoscenza esterna*, vedi documento 11). Se manca o non parte, lo compiliamo noi.
3. **Quanti plugin di terzi si appoggiano alle librerie di InfoPanel** (WPF, Windows Forms, ASP.NET, WinRT)? Si sa solo provandoli.
4. **Privilegi**: InfoPanel gira come amministratore e gli host ereditano. Un'app Rust senza elevazione potrebbe rompere plugin che leggono FPS o hardware, e la scrittura in ProgramData. Da decidere insieme alla zona avvio.
5. **Versione di .NET**: tutto è `net8.0`. *Conoscenza esterna*: il supporto di .NET 8 è terminato a novembre 2026. Il port Linux carica già plugin `net8.0` su un host più recente ([L] `README.md:229-230`): stessa strada possibile.
6. **Percorso relativo della DLL**: oggi l'host riceve `plugins\InfoPanel.Extras\…` relativo per i plugin inclusi e funziona. Con quello assoluto non ci sono motivi noti di problemi, ma va provato.
7. **`PluginInfo.ini` senza sezione, con caratteri accentati o commenti**: il comportamento di `ini-parser` non è nel repo. In Rust: lettura tollerante, UTF-8, mai un errore che blocchi gli altri plugin. Oggi un'eccezione qui interrompe tutta la ricerca, perché `FindPlugins` non la gestisce (PM:307-328). Lo stesso vale se manca la cartella `plugins` accanto all'eseguibile (PM:313) o se `.hub` non si legge (PM:340). Il danno è totale: il `finally` elimina il gestore dei processi e il suo job object (PM:290-299, PPM:190-195), quindi in quella sessione **nessun plugin si può più avviare**, neppure a mano (`ObjectDisposedException`, JO:50-51).
8. **ZIP con separatori `\`**: l'espressione di riconoscimento vuole `/` (PM:112). `PLUGIN-REGISTRY.md:70-73` consiglia `Compress-Archive`, che in alcune versioni potrebbe scrivere `\` (*conoscenza esterna*). In Rust normalizzare.
9. **Accesso all'account per scaricare**: il server lo richiede. Si può evitare leggendo `plugins.json` e le release di GitHub, ma si perdono voti e conteggi.
10. **Memoria condivisa con nome su Linux**: *conoscenza esterna*, .NET non la supporta fuori da Windows. L'host per Linux andrà modificato, per esempio con file in `/dev/shm`.
11. **Pagina dell'editor aperta durante un riavvio**: le voci non spariscono dall'albero (3.10). Non è chiaro se sia voluto.
12. **I limiti di 30 s su `InitializeAsync` e 5 s su `ShutdownAsync` scattano davvero?** Il codice passa un segnale di annullamento a `InvokeWithCancellationAsync` (PHC:144-146, 206-209). *Conoscenza esterna*: dopo l'invio, StreamJsonRpc manda solo la richiesta di annullamento e continua ad aspettare la risposta. L'host non la ascolta (`IPluginHostService.cs:5-9`), quindi con un plugin bloccato in `Initialize` l'attesa potrebbe non finire mai, e con lei l'avvio di tutti i plugin seguenti. Il repo non lo scioglie. In Rust i limiti si fanno in locale.
13. **Quale ramo di conversione usa l'host in `ApplyConfigAsync`** (`JToken` o tipi .NET, 3.5)? I commenti del codice dicono entrambe le cose (HS:229 e HS:294). Non conta se il Rust manda sempre il tipo giusto.
14. **La versione restituita dal catalogo ha la `v` iniziale?** I tag consigliati sono `v1.0.0` (`PLUGIN-REGISTRY.md:47`), l'interfaccia aggiunge una `v` (3.17): il server probabilmente la toglie. Basta una chiamata a `GET /v1/plugins` per saperlo. Intanto accettare entrambe le forme.

---

## 9. Verifica

Verifica avversa fatta riaprendo i sorgenti, Windows e Linux. Solo lettura: niente è stato compilato o eseguito.

**Ricontrollate**: 439 affermazioni puntuali, cioè le 379 citazioni `file:riga` presenti prima della verifica (estratte con una ricerca testuale e confrontate una per una con le righe citate) più i 60 campi dei DTO di 3.7. Riletti anche, senza contarli, gli id dei plugin inclusi, i limiti di tempo e le frasi senza riferimento. I byte dell'intestazione delle immagini, la formula della dimensione, i nomi dei metodi, l'ordine degli argomenti, i nomi e i tipi dei campi, i percorsi e gli id dei sensori sono risultati **corretti**.

**Sbagliate, imprecise o fuorvianti**: 15, tutte corrette nel testo.

1. 2.1: «Bundled Plugins» e i pulsanti risultavano dentro la scheda «Installed»; stanno fuori dalle schede.
2. 2.1: «se un plugin si blocca viene riavviato». Un blocco non viene rilevato; si riavvia solo alla caduta del processo o del pipe.
3. 3.1: l'installatore «svuota» `plugins`: cancella i file, non le cartelle, e il filtro sui `.ini` non funziona.
4. 3.2 e 3.4: `Program.cs:17, 39-49, 54, 80` era ambiguo (nel repo ce ne sono tre): ora `InfoPanel/Program.cs`.
5. 3.3: un plugin fallito «manca da metadati e contenitori»: dipende dal punto, e può continuare a girare.
6. 3.5: la conversione dei valori descriveva uno solo dei due rami; nell'altro un numero vale `true`.
7. 3.11: dopo un riavvio le impostazioni non «spariscono»: di solito restano visibili ma le modifiche vanno perse.
8. 3.16: uno ZIP vuoto o rovinato, importato a mano, non è «nessun effetto» ma un'eccezione non gestita.
9. 3.18: `NaN` «al primo giro»: al primo giro le tabelle sono vuote.
10. 3.18: le tabelle di Sistema con «tutti i processi»: sono raggruppate per nome e senza quelli della `Blacklist`.
11. 3.18: unità `MB` di Sistema: è `" MB"`, con lo spazio.
12. 3.18: nelle librerie di Extras mancavano Sentry e Serilog.
13. 3.5 e P08-37: `GetConfigPropertiesAsync` era indicata come fonte delle impostazioni; l'app non la chiama mai.
14. 5: `[L] VolumePlugin.cs:267-294` non esiste (45 righe): ora `:14, 16-23`.
15. 8.2: cartella d'installazione, più probabile `Program Files (x86)`.

**Lacune colmate**

- Avvio: host che muore prima di collegarsi, cartella corrente ereditata, chiusura durante gli avvii, id duplicati nella stessa DLL, `PluginInfo.ini` rovinato anche nell'host.
- Ciclo dei valori: testo `null` rispedito a ogni giro, chiave condivisa fra plugin della stessa DLL, invii persi per modifica concorrente, notifiche senza attesa.
- Immagini: apertura fallita senza errore, doppio ridimensionamento, vita della mappatura durante la copia.
- Riavvii: interruttore toccato durante l'attesa.
- Impostazioni: lettura interrotta da un tipo sbagliato, proprietà modificata non riallineata, due decimali al massimo.
- ZIP: nomi non ammessi, espressione non ancorata. Catalogo: confronto fra `1.0` e `1.0.0`.
- Plugin inclusi: tabelle vuote all'inizio, HWiNFO letto una volta sola, uscita audio assente, minimi che partono da 0.
- `FindPlugins` fallita: nessun plugin avviabile per tutta la sessione.
- Linux: ini residuo di Extras e città del Meteo persa a ogni avvio, valori fissi di Sistema e Volume.
- File prima non coperti: `PluginInstalledControl.xaml(.cs)`, `PluginProperties.xaml` e `PluginsPage.xaml` per intero, `[L] InfoPanel.Plugins.Simulator`, il contenuto di `[L] Config.cs`.

**Divergenze Windows/Linux**: per i valori delle impostazioni salvate è più robusto Linux, che converte ogni chiave da sola; per Meteo, Sistema e Volume fa fede Windows. Per l'ordine «impostazioni prima o dopo `Initialize`» decide l'host che si lancia: con quello di Windows è **dopo**.

**Non riletto per intero**: `[L] SpectrumRenderer.cs` (1356 righe, disegno dello spettro audio): controllati solo gli elenchi di stili e colori, perché il plugin non fa parte della versione Windows.

**Dubbi che il codice non scioglie**: 8.1 (forma dei messaggi), 8.2 (eseguibile host distribuito), 8.3 (librerie dei plugin di terzi), 8.12 (limiti di tempo effettivi), 8.13 (ramo di conversione), 8.14 (forma della versione nel catalogo). I primi due si chiudono con la cattura descritta in 7.2.
