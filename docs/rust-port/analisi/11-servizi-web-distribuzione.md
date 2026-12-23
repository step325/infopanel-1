# 11 — Servizi di fondo, server web integrato, log, installazione e distribuzione

Convenzioni usate in tutto il documento:

- i percorsi senza prefisso sono relativi alla radice del repo Windows (`/home/step325/Projects/infopanelrust`);
- **[L]** = relativo a `/home/step325/Projects/infopanelrust/.reference/InfoPanel-linux`;
- i nomi corti (es. `WebServerTask.cs:295`, `App.xaml.cs:102`, `setup.iss:44`) si riferiscono ai file elencati nel perimetro;
- «*conoscenza esterna*» segna ciò che **non** è scritto in questi sorgenti (comportamento di .NET, Serilog, Inno Setup, Windows, crate) e va verificato.

**Le cinque cose da sapere prima di scrivere codice**

1. Il server web è piccolo: tre percorsi HTTP, nessuna scrittura, nessuna autenticazione. Ogni richiesta d'immagine ridisegna il profilo da zero e lo comprime in PNG.
2. `BackgroundTask` non ha un tempo massimo di arresto: un pannello bloccato blocca la chiusura del programma. Il port Linux lo ha corretto con 5 secondi di grazia.
3. Oggi l'eseguibile lanciato per i plugin è `InfoPanel.exe --plugin-host`, **non** `InfoPanel.Plugins.Host.exe`. La distribuzione Rust deve portarsi dietro l'host separato e il runtime .NET (3.10).
4. Sentry (server dell'autore originale, con dati personali attivi) e il controllo aggiornamenti (`api.infopanel.net`) **non vanno copiati**: il primo manderebbe i nostri errori a un altro, il secondo può proporre di installare la versione C# sopra la nostra.
5. L'installatore ha due difetti da non replicare: cancella anche i file `.ini` che dice di conservare e non toglie l'attività pianificata alla disinstallazione.

## 1. Perimetro

### Windows, letti per intero

| File | Righe | Contenuto |
|---|---:|---|
| `InfoPanel/Services/BackgroundTask.cs` | 90 | base di tutti i servizi |
| `InfoPanel/Services/WebServerTask.cs` | 327 | server web |
| `InfoPanel/Services/PanelDrawTask.cs` | 22 | disegno di un profilo in un'immagine |
| `InfoPanel/Services/ApplicationHostService.cs` | 59 | apertura della finestra principale |
| `InfoPanel/Services/UpdateChecker.cs` | 164 | controllo aggiornamenti e notifica |
| `InfoPanel/Services/InfoPanelApiService.cs` | 50 | client di `api.infopanel.net` |
| `InfoPanel/Services/AuthService.cs` | 160 | accesso con Discord |
| `InfoPanel/Logging/InMemoryLogSink.cs` | 49 | log in memoria |
| `InfoPanel/Properties/Resources.Designer.cs`, `Resources.resx` | 63 + 119 | generati, **senza nessuna risorsa dentro** |
| `InfoPanel/Properties/PublishProfiles/FolderProfile.pubxml` | 18 | profilo di pubblicazione |
| `InfoPanel/InfoPanel.csproj` | 402 | dipendenze, risorse, passi di build |
| `InfoPanel/index.html` | 34 | pagina che mostra un profilo |
| `InfoPanel/App.xaml.cs` | 649 | avvio, arresto, log, Sentry, sospensione |
| `InfoPanel/Program.cs` | 97 | ingresso e modalità host dei plugin |
| `InfoPanel/Startup.cs`, `WpfSingleInstance.cs`, `AssemblyInfo.cs` | 31 + 80 + 10 | il primo è tutto commentato, il secondo non è chiamato da nessuno |
| `InfoPanel/Utils/PawnIoHelper.cs`, `VersionHelper.cs` | 184 + 23 | driver PawnIO, versione |
| `InfoPanel/Models/VideoBackgroundHelper.cs` | 85 | conversioni ffmpeg (non usate) |
| `InfoPanel/ViewModels/LogsViewModel.cs`, `Views/Pages/LogsPage.xaml.cs` | 88 + 32 | pagina Logs |
| `InfoPanel/ViewModels/UpdatesViewModel.cs`, `Views/Pages/UpdatesPage.xaml.cs` | 69 + 352 | pagina Updates, scaricamento |
| `InfoPanel/Resources/app.manifest` | 20 | privilegi e DPI |
| `InfoPanel/Resources/**`, `InfoPanel/FFmpeg/**` | binari | solo elenco e dimensioni |
| `InfoPanel.*/*.csproj` (9 progetti) | 9-30 ciascuno | dipendenze dei progetti secondari |
| `InfoPanel.Plugins.Host/Program.cs` | 63 | host separato dei plugin |
| `Directory.Build.props`, `NuGet.Config`, `.config/dotnet-tools.json` | — | configurazione di build |
| `InnoSetup/setup.iss` | 118 | installatore |
| `.github/workflows/dotnet-desktop.yml` | 91 | CI |
| `scripts/generate-api-client.ps1` | 26 | rigenera il client API |
| `LoggingGuidelines.md`, `LICENSES.md`, `docs/USER_GUIDE.md` | 193 + 157 + 710 | documenti |

### Windows, letti solo nei punti che toccano la zona

`InfoPanel/Models/Settings.cs` (25-75, 150-175), `InfoPanel/Models/ConfigModel.cs` (240-320, 355-500, 660-770, 818-832, 1143-1168), `InfoPanel/Views/Pages/SettingsPage.xaml(.cs)` (server web, PawnIO), `InfoPanel/Views/Windows/MainWindow.xaml(.cs)` (menu, area di notifica, chiusura), `InfoPanel/Monitors/PluginHostConnection.cs` (55-175, 603-606), `InfoPanel/Utils/JobObject.cs` (1-80), `InfoPanel/ViewModels/AboutViewModel.cs` (elenco delle licenze), `InfoPanel/ApiClient/openapi.json` e `InfoPanelApiClient.cs` (percorsi), `packages.lock.json` (versioni risolte), `README.md`, `CLAUDE.md`.

### Linux

| File [L] | Righe |
|---|---:|
| `src/InfoPanel.Web/{WebServerTask.cs,index.html,InfoPanel.Web.csproj}` | 340 + 39 + 26 |
| `src/InfoPanel.Platform/{Autostart,ForegroundApp,Hotkeys,Scsi}.cs` + csproj | 11 + 24 + 37 + 46 + 8 |
| `src/InfoPanel.Platform.Linux/{SgIoScsiTransport,X11ForegroundAppService,X11GlobalHotkeyService,XdgAutostartService}.cs` + csproj | 217 + 267 + 271 + 71 + 16 |
| `src/InfoPanel.Core/Utils/BackgroundTask.cs` | 107 |
| `src/InfoPanel.Rendering/Drawing/SharedFrameCache.cs` | 208 |
| `src/InfoPanel.App/{Program,AppHost,HeadlessRunner}.cs`, `InfoPanel.App.csproj` | 77 + 402 + 118 + 147 |
| `src/InfoPanel.App/Services/UpdateChecker.cs`, `Utils/UiLogSink.cs` | 138 + 54 |
| `src/InfoPanel.App/Services/SleepMonitor.cs` (1-140 di 211), `App.axaml.cs` (50-65, 170-200) | — |
| `packaging/**` (compresi `ci/`, `debian/`, `rpm/`, `tests/`) | tutti |
| `aur/**` | 34 + 25 + 38 + 34 |
| `.github/workflows/{packages,packaging-check,release}.yml` | 154 + 32 + 76 |
| `docs/RELEASING.md`, `docs/PORTING-NOTES.md`, `Directory.Build.{props,targets}` | 370 + 59 + 18 + 33 |
| `tests/InfoPanel.App.Tests/AutostartExecTests.cs` | 36 |
| `README.md`, `docs/USER-GUIDE.md` | solo ricerca testuale |

## 2. Cosa fa

### 2.1 Dal punto di vista di chi usa il programma

- **Remote Sensor**: nelle impostazioni si accende un server web (`SettingsPage.xaml:715-738`). Da un telefono, un tablet o un altro PC si apre `http://indirizzo:porta/`, si vede l'elenco dei profili e, toccandone uno, l'immagine del pannello che si aggiorna da sola. Non si può comandare nulla: è solo visione. IP, porta e frequenza si cambiano **solo a server spento** (`SettingsPage.xaml:745,774,803`).
- **Logs**: una pagina mostra il log della sessione corrente e lo copia negli appunti (`LogsViewModel.cs:32-86`). La guida lo descrive «in tempo reale» (`USER_GUIDE.md:683`), ma si aggiorna solo aprendo la pagina o premendo il pulsante (`LogsPage.xaml.cs:27-30`, `LogsPage.xaml:35`).
- **Updates**: all'avvio il programma chiede se c'è una versione nuova e mostra una notifica di Windows con il pulsante «View Update»; dalla pagina si scarica e si lancia l'installatore (`UpdateChecker.cs:46-122`, `UpdatesPage.xaml.cs:245-281`).
- **Una sola copia alla volta**: se InfoPanel è già aperto, il secondo avvio chiede se terminare l'altro (`App.xaml.cs:263-306`).
- **Amministratore**: Windows chiede il consenso a ogni avvio manuale (`app.manifest:10`). L'avvio automatico passa da un'attività pianificata, che non lo chiede.
- **PawnIO**: se LibreHardwareMonitor è attivo e il driver manca o è vecchio, all'avvio compare la proposta di installarlo (`App.xaml.cs:381-386,511-574`).
- **Installazione**: un solo `InfoPanelSetup.exe`, in inglese, con icona sul desktop facoltativa (`setup.iss:28,37-41`).

### 2.2 Dal punto di vista di chi scrive il programma

Ogni lavoro lungo è una classe che eredita da `BackgroundTask` ed esiste in copia unica. Sono **21**: server web, 8 gestori di famiglia di pannelli, 9 trasmettitori per singolo pannello, sensori Libre, plugin, programma in primo piano (elenco in 3.1). `App.xaml.cs` li avvia in ordine fisso, li ferma alla chiusura, li sospende con il PC; `ConfigModel` li accende e spegne quando l'utente cambia un interruttore (`ConfigModel.cs:411-550`).

Il log passa da Serilog verso tre destinazioni. Gli errori non gestiti vanno anche a Sentry. La build produce una cartella autonoma con il runtime .NET, che Inno Setup impacchetta così com'è.

## 3. Dettaglio tecnico

### 3.1 `BackgroundTask`: il modello dei servizi

**Stato** (`BackgroundTask.cs:11-23`)

| Campo | Significato |
|---|---|
| `_startStopLock` | blocco asincrono a un posto, **uno per istanza** (`:12`) |
| `_cts` | segnale di cancellazione del giro in corso |
| `_task` | lavoro in corso |
| `_shutdown` | scritto in `:28` e `:49`, **mai letto** in tutto `InfoPanel/` (verificato con `rg "_shutdown\b"`) |
| `IsRunning` | vero se `_task` esiste, non è finito e `_cts` non è cancellato (`:21`); letto senza blocco |

**`StartAsync(token?)`** (`:25-42`): prende il blocco; azzera `_shutdown`; se già in esecuzione esce senza fare nulla; crea un segnale nuovo, oppure figlio di quello ricevuto; lancia `DoWorkAsync` nel pool. Ritorna subito, senza sapere se il servizio è partito davvero.

**`StopAsync(shutdown)`** (`:44-77`): prende il blocco; se non c'è lavoro esce; cancella; **aspetta la fine senza limite di tempo** (`:58`); ignora la cancellazione, registra ogni altro errore (`:60-67`); libera e azzera (`:81-88`). È `virtual`: i gestori di famiglia lo estendono per fermare prima i figli.

Conseguenze da conservare o correggere:

- avvio ripetuto = nessun effetto; arresto ripetuto = nessun effetto;
- un servizio che finisce da solo per errore risulta fermo e può ripartire con un nuovo `StartAsync`;
- **nessun riavvio automatico** nella classe base: chi lo vuole lo scrive nel proprio ciclo;
- un `DoWorkAsync` che chiamasse `StopAsync` su sé stesso si bloccherebbe per sempre (il blocco non è rientrante);
- un trasferimento USB bloccato blocca anche chi ha chiamato `StopAsync`, quindi la chiusura.

**Classi derivate** (`rg ": BackgroundTask"`): `WebServerTask`, `ForegroundAppMonitor`, `LibreMonitor`, `PluginMonitor`; gestori `BeadaPanelTask`, `TuringPanelTask`, `LianLiPanelTask`, `ThermalrightPanelTask`, `ThermaltakePanelTask`, `JlPanelTask`, `JonsboPanelTask`, `VmaxPanelTask`; trasmettitori `BeadaPanelDeviceTask`, `TuringPanelSerialTask`, `TuringPanelUsbDeviceTask`, `LianLiPanelDeviceTask`, `ThermalrightPanelDeviceTask`, `ThermaltakePanelDeviceTask`, `JlPanelDeviceTask`, `JonsboPanelDeviceTask`, `VmaxPanelDeviceTask`.

`HWHash` (thread proprio), `GlobalHotkeyService` e il filo delle finestre **non** sono `BackgroundTask`.

### 3.2 Ciclo di vita del programma

**Ingresso** (`Program.cs:15-32`): se il primo argomento è `--plugin-host` diventa un host di plugin; altrimenti avvia WPF. Non esistono altri argomenti.

**Avvio** (`App.xaml.cs:258-398`), in quest'ordine:

1. gestori degli errori e `SentrySdk.Init` nel costruttore (`:178-200`);
2. ricerca di altre copie con lo **stesso nome di processo**, escluse quelle la cui riga di comando contiene `--plugin-host`, lette via WMI `Win32_Process` (`:263-268,576-598`). Se WMI fallisce non esclude niente. Domanda Sì/No: Sì → termina ogni copia e aspetta fino a 5000 ms (`:283-296`); No → esce con codice 0 (`:300-305`);
3. cartella corrente = cartella dell'eseguibile (`:310-315`). **Serve a più punti**: `index.html` del server web, `FFmpeg\ffmpeg.exe` (`TuringDevice.cs:738`);
4. cancella `%LOCALAPPDATA%\InfoPanel\updates\InfoPanelSetup.exe` se c'è (`:319-328`);
5. finestra principale (`:330`, `ApplicationHostService.cs:47-58`);
6. motore video Flyleaf, cartella `FFmpeg` accanto all'eseguibile (`:333-343`);
7. `ConfigModel.Initialize()` (`:346`); se non ci sono profili crea «Profile 1», attivo, con due testi in Arial corsivo a (50,100) e (50,150): «Go to Design tab to start your journey.» e «Drag this panel to reposition.» (`:349-376`);
8. HWiNFO ogni 500 ms (`:378-379`);
9. se Libre è attivo: controllo di PawnIO, poi avvio (`:382-386`);
10. plugin (`:388`);
11. ascolto della sospensione (`:389`);
12. pannelli e server web, `StartPanels()` (`:392,442-489`): Beada, Turing, LianLi, Thermalright, Thermaltake, Jl, Jonsbo, Vmax, WebServer; ciascuno solo se il suo interruttore è acceso;
13. scorciatoie globali (`:393`);
14. in sottofondo: ripristino dell'accesso (`:395`) e controllo aggiornamenti (`:397`).

**Chiusura** (`MainWindow.xaml.cs:311-336` → `App.xaml.cs:600-613`): se `CloseToMinimize` è attivo e non si è scelto «Exit» dal menu dell'area di notifica, riduce a icona. Altrimenti finestra «Cleaning up..», pulizia delle risorse orfane, poi: scorciatoie → finestre → 8 famiglie di pannelli, una dopo l'altra → Libre → plugin → `Shutdown()`. In `OnExit` salva le impostazioni aspettando al massimo 5 s e svuota il log (`App.xaml.cs:250-256`, `ConfigModel.cs:1143-1168`). `WebServerTask` e `ForegroundAppMonitor` non vengono fermati: muoiono con il processo (`App.xaml.cs:491-501,600-606`).

**Sospensione** (`:415-440`): alla sospensione ferma gli 8 gestori; al risveglio aspetta 1000 ms e richiama `StartPanels()`. Il server web non viene fermato e la seconda chiamata non ha effetto.

**Fine della sessione di Windows** (`:400-413`): ferma i pannelli in sottofondo **senza aspettare**: Windows può chiudere il processo prima che finiscano.

**Errori non gestiti**

| Origine | Comportamento | Riga |
|---|---|---|
| filo dell'interfaccia | Sentry, log `Error`, **continua** (`e.Handled = true`) | `:202-212` |
| altri fili | Sentry, log `Fatal`, attende l'invio fino a 5 s, il processo termina | `:214-225` |
| compiti asincroni abbandonati | Sentry, log `Error`, continua | `:227-248` |

### 3.3 Server web

**Impostazioni** (elementi di `settings.xml`)

| Elemento | Predefinito | Scelte nell'interfaccia | Riferimenti |
|---|---|---|---|
| `WebServer` | `false` | interruttore | `Settings.cs:161` |
| `WebServerListenIp` | `127.0.0.1` | `127.0.0.1` + ogni IPv4 delle schede Ethernet e Wi-Fi, esclusi i `169.254.*` | `Settings.cs:164`, `SettingsPage.xaml.cs:31-52` |
| `WebServerListenPort` | `80` | 80, 81, 2020, 8000, 8008, 8080, 8081, 8088, 10000, 10001 | `Settings.cs:167`, `SettingsPage.xaml.cs:54-63` |
| `WebServerRefreshRate` | `66` (ms) | 16, 33, 50, 66, 100, 200, 300, 500, 1000 | `Settings.cs:170`, `SettingsPage.xaml.cs:65-73` |

Si ascolta su **un solo indirizzo**: `0.0.0.0` non è fra le scelte. Un IP salvato che non esiste più (scheda staccata, indirizzo cambiato dal router) fa fallire l'avvio.

**Avvio** (`WebServerTask.cs:21-28,40,312-320`): attende 300 ms, costruisce il server, aggiunge `http://{ip}:{porta}`, scrive nel log gli indirizzi e serve fino alla cancellazione. Indirizzo e porta si leggono all'avvio; la frequenza a ogni richiesta (`:288`). Qualunque errore, compresa la porta occupata, finisce **solo nel log** («WebServerTask: Initialization error», `:317-320`): l'interruttore resta acceso e l'utente non vede niente.

**Intestazioni su ogni risposta** (`:30-38`)

```
Cache-Control: no-store, no-cache, must-revalidate, max-age=0
Pragma: no-cache
Expires: -1
Vary: *
```

**Percorsi** (tutti e soli)

| Metodo e percorso | Risposta | Tipo | Riferimento |
|---|---|---|---|
| `GET /` | pagina con l'elenco dei profili, costruita al momento | `text/html; charset=utf-8` | `:42-282` |
| `GET /{id}` | `index.html` letto dal disco a ogni richiesta (percorso **relativo alla cartella corrente**), con `{{REFRESH_RATE}}` sostituito | `text/html` | `:284-291` |
| `GET /{id}/image` | profilo disegnato in quel momento, PNG qualità 100 | `image/png` | `:293-310` |
| `GET /{id}/image` con id non numerico o ≥ numero dei profili | `404` senza corpo | — | `:306-309` |

Dettagli che un client può notare:

- `{id}` è la **posizione del profilo nell'elenco, da 0**, non il Guid (`:295-298`). Riordinando i profili l'indirizzo mostra un altro pannello. Il README Linux dice `{profile-id}`, ma anche lì è la posizione ([L]`src/InfoPanel.Web/WebServerTask.cs:296-299`).
- `GET /{id}` **non controlla** l'id: qualunque parola dà 200 e la pagina, `/favicon.ico` compreso. La pagina poi riceve 404 sull'immagine e riprova ogni secondo.
- Un id negativo supera il controllo (`id < Count`) e fa fallire l'accesso all'elenco (`:295,298`): errore 500 (*conoscenza esterna* sul codice). In Rust: 404.
- Nessuna autenticazione, nessun HTTPS, nessun limite di richieste.
- `Profiles` viene letto dal filo del server senza blocco (`:236,250-252,295-298`).

**Pagina di un profilo** (`index.html`, 34 righe)

- L'id si ricava dal primo segmento del percorso: `path.replace(/^\/([^\/]*).*$/, '$1')` (`:13-14`).
- `loadImage()` crea un'immagine con indirizzo `/${id}/image?t=${Date.now()}` (`:26`); quando è pronta sostituisce la precedente in `#image-container` e aspetta `{{REFRESH_RATE}}` ms (`:18-22`); se fallisce riprova dopo 1000 ms (`:23-25`).
- Quindi il periodo vero è **disegno + compressione + rete + frequenza impostata**: 66 ms non significa 15 immagini al secondo.
- L'immagine è a dimensione naturale nell'angolo in alto a sinistra (`:7-10`), senza adattarsi allo schermo. Manca la `}` che chiude la regola CSS prima di `</style>` (`:10-11`): i browser la tollerano.

**Pagina iniziale**: testa fissa (`WebServerTask.cs:47-234`), riportata per intero qui sotto; poi una parte variabile.

```html
<!DOCTYPE html>
<html lang='en'>
<head>
    <meta charset='UTF-8'>
    <meta name='viewport' content='width=device-width, initial-scale=1.0'>
    <title>InfoPanel Remote Sensor</title>
    <style>
        * { margin: 0; padding: 0; box-sizing: border-box; }
        :root {
            --mica-bg: rgba(243, 243, 243, 0.9);
            --mica-bg-dark: rgba(32, 32, 32, 0.9);
            --surface-bg: rgba(255, 255, 255, 0.7);
            --surface-bg-hover: rgba(255, 255, 255, 0.85);
            --text-primary: #323232;
            --text-secondary: #656565;
            --accent: #0078D4;
            --accent-hover: #106EBE;
            --border-subtle: rgba(0, 0, 0, 0.0578);
            --shadow-subtle: 0 2px 4px rgba(0, 0, 0, 0.04), 0 1px 2px rgba(0, 0, 0, 0.08);
            --shadow-elevated: 0 8px 16px rgba(0, 0, 0, 0.08), 0 4px 8px rgba(0, 0, 0, 0.04);
        }
        body {
            font-family: 'Segoe UI Variable Display', 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif;
            background: linear-gradient(180deg, #f3f3f3 0%, #e7e7e7 100%);
            min-height: 100vh;
            color: var(--text-primary);
            backdrop-filter: blur(60px);
            -webkit-backdrop-filter: blur(60px);
            margin: 0;
            padding: 20px;
        }
        .container {
            max-width: 1200px;
            margin: 0 auto;
            padding: 24px;
        }
        .header {
            background: var(--surface-bg);
            backdrop-filter: blur(20px);
            -webkit-backdrop-filter: blur(20px);
            border: 1px solid var(--border-subtle);
            border-radius: 8px;
            padding: 32px;
            margin-bottom: 24px;
            box-shadow: var(--shadow-subtle);
        }
        .logo {
            display: flex;
            align-items: center;
            gap: 16px;
            margin-bottom: 8px;
        }
        .logo-icon {
            width: 48px;
            height: 48px;
            background: var(--accent);
            border-radius: 8px;
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-weight: 600;
            font-size: 24px;
        }
        h1 {
            font-size: 32px;
            font-weight: 600;
            color: var(--text-primary);
            margin: 0;
        }
        .subtitle {
            color: var(--text-secondary);
            font-size: 14px;
            margin-top: 4px;
        }
        .profiles-grid {
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
            gap: 16px;
        }
        .profile-card {
            background: var(--surface-bg);
            backdrop-filter: blur(20px);
            -webkit-backdrop-filter: blur(20px);
            border: 1px solid var(--border-subtle);
            border-radius: 8px;
            padding: 24px;
            transition: all 0.2s ease;
            cursor: pointer;
            text-decoration: none;
            color: inherit;
            display: block;
            box-shadow: var(--shadow-subtle);
        }
        .profile-card:hover {
            background: var(--surface-bg-hover);
            transform: translateY(-2px);
            box-shadow: var(--shadow-elevated);
            border-color: var(--accent);
        }
        .profile-header {
            display: flex;
            align-items: center;
            gap: 16px;
            margin-bottom: 16px;
        }
        .profile-icon {
            width: 40px;
            height: 40px;
            background: var(--accent);
            border-radius: 6px;
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
            font-weight: 600;
            flex-shrink: 0;
        }
        .profile-title {
            font-size: 18px;
            font-weight: 600;
            color: var(--text-primary);
            line-height: 1.2;
        }
        .profile-details {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 12px;
        }
        .detail-item {
            background: rgba(0, 0, 0, 0.03);
            border-radius: 6px;
            padding: 12px;
            text-align: center;
        }
        .detail-label {
            font-size: 12px;
            color: var(--text-secondary);
            text-transform: uppercase;
            letter-spacing: 0.5px;
            margin-bottom: 4px;
        }
        .detail-value {
            font-size: 20px;
            font-weight: 600;
            color: var(--accent);
        }
        .empty-state {
            background: var(--surface-bg);
            backdrop-filter: blur(20px);
            -webkit-backdrop-filter: blur(20px);
            border: 1px solid var(--border-subtle);
            border-radius: 8px;
            padding: 48px;
            text-align: center;
            box-shadow: var(--shadow-subtle);
        }
        .empty-icon {
            width: 64px;
            height: 64px;
            margin: 0 auto 16px;
            opacity: 0.5;
        }
        @media (prefers-color-scheme: dark) {
            :root {
                --mica-bg: var(--mica-bg-dark);
                --surface-bg: rgba(48, 48, 48, 0.7);
                --surface-bg-hover: rgba(60, 60, 60, 0.85);
                --text-primary: #ffffff;
                --text-secondary: #c5c5c5;
                --border-subtle: rgba(255, 255, 255, 0.0837);
            }
            body {
                background: linear-gradient(180deg, #202020 0%, #181818 100%);
            }
            .detail-item {
                background: rgba(255, 255, 255, 0.05);
            }
        }
    </style>
</head>
<body>
    <div class='container'>
        <div class='header'>
                    <h1>InfoPanel Remote Sensor</h1>
                </div>
            </div>
        </div>
```

La testa apre due `<div>` e ne chiude tre (`:229-234`): la griglia dei profili finisce **fuori** da `.container`, a tutta larghezza. In Rust si può correggere togliendo una chiusura.

Senza profili (`:236-245`):

```html
        <div class='empty-state'>
            <svg class='empty-icon' xmlns='http://www.w3.org/2000/svg' fill='none' viewBox='0 0 24 24' stroke='currentColor'>
                <path stroke-linecap='round' stroke-linejoin='round' stroke-width='1.5' d='M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z' />
            </svg>
            <h2 style='font-size: 24px; margin-bottom: 8px;'>No Profiles Available</h2>
            <p style='color: var(--text-secondary);'>There are currently no display profiles configured.</p>
        </div>
```

Con profili (`:246-274`): `<div class='profiles-grid'>`, poi per ogni posizione `i`:

```html
        <a href='http://{ip}:{porta}/{i}' class='profile-card'>
            <div class='profile-header'>
                <div class='profile-icon'>{i+1}</div>
                <div class='profile-title'>{nome, con i caratteri HTML neutralizzati}</div>
            </div>
            <div class='profile-details'>
                <div class='detail-item'>
                    <div class='detail-label'>Width</div>
                    <div class='detail-value'>{larghezza}px</div>
                </div>
                <div class='detail-item'>
                    <div class='detail-label'>Height</div>
                    <div class='detail-value'>{altezza}px</div>
                </div>
            </div>
        </a>
```

Chiusura: `</div>`, `</body>`, `</html>` (`:273-278`). Compaiono **tutti** i profili, anche quelli non attivi. I collegamenti sono assoluti, con l'IP impostato (`:253`): attraverso un proxy o un nome di rete non funzionano; in Rust conviene `href='/{i}'`.

### 3.4 `PanelDrawTask.RenderSK`

`RenderSK(profile, preview=false, scale=1, cache=true, colorType=Bgra8888, alphaType=Premul)` (`PanelDrawTask.cs:12`): crea un'immagine `profile.Width × profile.Height`, prepara la tela con `profile.FontScale`, chiama `PanelDraw.Run` con chiave di cache `DISPLAY-{Guid}` e la restituisce; chi chiama la libera (`:14-19`).

- `scale` viene passato a `PanelDraw.Run` ma **non** cambia la dimensione dell'immagine.
- La chiave di cache è la stessa per tutti i consumatori dello stesso profilo.
- Lo usano il server web e tutte le famiglie di pannelli, ognuna con il proprio formato di colore: predefinito per Turing, LianLi e web; `Rgb565` opaco per Beada (`BeadaPanelDeviceTask.cs:40`). Il disegno è nel documento 03.

Ogni consumatore ridisegna per conto suo: due pannelli e un browser sullo stesso profilo fanno il lavoro tre volte. Il port Linux lo ha risolto (sezione 5).

### 3.5 Log

**Configurazione** (`App.xaml.cs:86-109`)

| Voce | Valore |
|---|---|
| Livello minimo | `Debug` in Debug, `Information` in Release (`:90-94`); `Microsoft.*` da `Information` (`:95`). Non si cambia da impostazioni né da riga di comando |
| Arricchimenti | id e nome del thread, nome del computer (`:96-99`); il nome del computer non è nel formato scritto |
| Destinazioni | finestra di debug (`:100`), memoria (`:101`), file (`:102`) |
| File | `%LOCALAPPDATA%\InfoPanel\logs\infopanel-.log`; *conoscenza esterna*: la data entra prima del punto, `infopanel-AAAAMMGG.log` |
| Rotazione | giornaliera e a 104.857.600 byte (100 MB), con file aggiuntivi nello stesso giorno (`:104-107`) |
| Conservazione | **7 file** (`:105`), non 7 giorni: con la rotazione per dimensione possono coprire meno tempo di quanto dice la guida (`USER_GUIDE.md:697`) |

**Formato di una riga** (`:108`, identico in `InMemoryLogSink.cs:19-20`):

```
{Timestamp:yyyy-MM-dd HH:mm:ss.fff zzz} [{Level:u3}] [{ThreadId}] [{ThreadName}] - [{SourceContext}] {Message:lj}{NewLine}{Exception}
```

`u3` = tre lettere maiuscole: `VRB DBG INF WRN ERR FTL` (*conoscenza esterna*, confermata dalla tabella in [L]`UiLogSink.cs:43-52`). `SourceContext` = nome completo della classe.

**Memoria** (`InMemoryLogSink.cs`): coda di 2000 righe (`:15`), evento `LogReceived`, `GetLogs()`. È collegata come destinazione, ma **nessuno la legge**: l'unico riferimento fuori dal file è `App.xaml.cs:101`.

**Pagina Logs** (`LogsViewModel.cs:33-77`): prende il file `infopanel-*.log` scritto più di recente, lo apre in condivisione, tiene le righe con data ≥ ora di avvio del processo; le righe senza data nei primi 29 caratteri (tracce di errore) seguono la sorte della precedente. Se la sessione attraversa la mezzanotte o i 100 MB mostra solo l'ultimo file. In Rust conviene mostrare la coda in memoria.

**Log dell'host dei plugin**: `plugin-host-{nome DLL}.log`, giornaliero, 3 file, livello `Debug` (`Program.cs:58-66`; uguale in `InfoPanel.Plugins.Host/Program.cs:19-27`).

**Regole di stile** (`LoggingGuidelines.md`): messaggi con parametri nominati e non testo già composto (`:110-121`); eccezione come primo argomento (`:132-144`); mai chiavi, password, dati personali o percorsi con il nome utente (`:146-151`); niente log nei cicli stretti (`:153-156`). Livelli: `Debug` protocollo e tempi, `Information` avvii e connessioni, `Warning` mancanze recuperabili, `Error` errori gestiti, `Fatal` chiusura (`:20-106`).

### 3.6 Sentry

`SentrySdk.Init` (`App.xaml.cs:188-199`): indirizzo di raccolta scritto nel codice (`:190`), `Debug = true`, `AutoSessionTracking = true`, `SendDefaultPii = true` (commento nel codice: «Include user info»), `AttachStacktrace = true`, `Environment = "production"`, `Release` = versione. Invia i tre tipi di errore di 3.2.

Non c'è interruttore, né accenno nella guida utente. Il port Linux non lo usa: nessuna occorrenza di `Sentry` in [L]`src` e la guida dichiara «no accounts or telemetry» ([L]`docs/USER-GUIDE.md:91`).

### 3.7 Aggiornamenti e servizio `api.infopanel.net`

**Client** (`InfoPanelApiService.cs`): indirizzo `https://api.infopanel.net` (`:14`), `User-Agent: InfoPanel/{versione} ({nome del computer})` (`:26,32`), `Authorization: Bearer …` se si è entrati (`:40-41`). Il codice (3427 righe) è generato da `openapi.json` con NSwag 14.6.3 (`scripts/generate-api-client.ps1:12-21`, `.config/dotnet-tools.json`).

| Percorso | Uso dichiarato in `openapi.json` |
|---|---|
| `GET v1/health` | stato |
| `GET v1/auth/discord`, `/discord/callback`, `/me`, `POST v1/auth/logout`, `GET`/`DELETE v1/auth/sessions` | account |
| `GET v1/versions` | ultime 10 versioni da GitHub |
| `GET v1/versions/latest` | ultima versione |
| `GET v1/plugins`, `/{slug}`, `/{slug}/versions`, `POST …/download`, `POST …/rate` | catalogo dei plugin |
| `GET`/`POST v1/themes`, `GET v1/themes/{id}`, `POST …/like` | temi |

Elemento di `versions[]`: `version`, `releaseUrl`, `downloadUrl` (può essere nullo), `publishedAt`, `changelog`, `changelogItems[]`.

**Controllo** (`UpdateChecker.cs:46-100`): la prima voce della lista è la più recente; confronta la parte prima di `-` come versione numerica; a parità, la stabile vince sulla prova (`:136-155`). Due versioni di prova con la stessa base **non** risultano mai più nuove l'una dell'altra (`:147`). La notifica ha tag `update`, gruppo `infopanel`, testo «InfoPanel Update Available» / «Version {v} is ready to download.» e pulsante «View Update» (`:106-116`); si toglie quando si è aggiornati (`:124-134`). Non esiste un'impostazione per disattivare il controllo.

**Scaricamento** (`UpdatesPage.xaml.cs:245-324`): blocchi da 4096 byte, file intero in memoria, salvataggio in `%LOCALAPPDATA%\InfoPanel\updates\InfoPanelSetup.exe`, lancio e `Environment.Exit(0)`. **Nessuna verifica di firma o impronta** prima di eseguirlo con i privilegi di amministratore; errori di salvataggio e lancio ignorati (`:276`); l'uscita immediata salta la chiusura ordinata di 3.2.

**Note di versione**: se il testo contiene `## Summary` seguito da una riga `---`, la prima parte è il riassunto (`:110-135`). Formattazione ridotta: `# ` saltato, `## ` in grassetto, `- `/`* ` puntati, `**…**` in grassetto (`:174-243`).

**Accesso con Discord** (`AuthService.cs`): ascolta su `http://localhost:49636`, `49637` o `49638`, percorso `/auth/discord/callback/` (`:20-25,92-109`); apre il browser; aspetta fino a 5 minuti (`:126`); scambia `code` e `state` con un token (`:149`) salvato in `%LOCALAPPDATA%\InfoPanel\auth.bin`, cifrato con la protezione dati di Windows per l'utente corrente (`:16-18,31-36`).

**Versione** (`VersionHelper.cs:9-22`, `InfoPanel.csproj:15,18-24`): MinVer la ricava dal tag git, minimo 1.4; dal testo si toglie ciò che segue `+`.

### 3.8 Privilegi di amministratore

Il manifesto chiede `requireAdministrator` e DPI `PerMonitorV2` (`app.manifest:10,16-17`). Motivi trovati nel codice:

| Motivo | Dove | Serve ancora in Rust? |
|---|---|---|
| Sensori a basso livello (LHM + PawnIO) | `USER_GUIDE.md:35`, `App.xaml.cs:381-386` | sì, ma al **processo aiutante** |
| Pannelli SCSI: apre `\\.\PhysicalDrive0-15` in lettura e scrittura | `ScsiPanelDevice.cs:142-150,228-231` | sì, nel processo che parla col pannello |
| Installazione di PawnIO | `PawnIoHelper.cs:110-114` (`runas`: chiede da sé) | no |
| Avvio automatico con privilegi massimi | `ConfigModel.cs:394` | solo se il programma resta elevato |

Effetti collaterali: anche i plugin di terzi girano come amministratori, e l'interfaccia lo avverte (`PluginsPage.xaml:40`); la finestra deve sbloccare a mano il messaggio `TaskbarCreated` (`MainWindow.xaml.cs:164-173`). Leggere il programma in primo piano **non** richiede privilegi (`ForegroundWindowHelper.cs:38`).

### 3.9 Risorse incorporate e file distribuiti

**Dentro l'assembly, lette a runtime**

| Risorsa | Byte | Uso |
|---|---:|---|
| `PawnIO_setup.exe` | 3.225.016 | estratto in `%TEMP%\PawnIO_setup_{guid}.exe`, lanciato con `-install`, atteso, cancellato (`PawnIoHelper.cs:94-182`); versione minima 2.0.0.0 (`:17`) |
| `Overlays/mask_rounded_{all,left}_{0,90,180,270}.png` | 5.449-10.329 | maschere per Thermalright (`ThermalrightPanelDeviceTask.cs:329-333`) |

**Risorse dell'interfaccia** (`InfoPanel.csproj:170-214,282-286`)

| Risorsa | Stato |
|---|---|
| `favicon.ico` (icona dell'eseguibile e dell'installatore), `home.jpg` (6,3 MB), `hwinfo_icon.ico`, `hwinfo_logo_white.png`, `libre_icon.ico`, `libre_icon.png`, `logo.ico` | usate |
| `Libre/`: amd, battery, chip, clock, cpu, current, empty, fan, hdd, intel, load, mainboard, nic, nvidia, power, power-supply, ram, temperature, voltage | usate in `TreeItem.cs` |
| `Libre/`: ati, barback, barblue, computer, control, data, factor, flow, humidity, level, loudspeaker, throughput, time; `logo.png`; `no_image.png`; `Effects/DeeperColor.*` | **nessun uso trovato** per nome |

**File accanto all'eseguibile**

- `index.html` (`:215-217`).
- `FFmpeg\` (`:337-360`): 7 DLL (`avcodec-62`, `avdevice-62`, `avfilter-11`, `avformat-62`, `avutil-60`, `swresample-6`, `swscale-9`) più `ffmpeg.exe`, in tutto **146 MB**. Le usa Flyleaf per i video (`App.xaml.cs:341`); `ffmpeg.exe` serve a convertire i filmati in H.264 per i pannelli Turing (`TuringDevice.cs:738-756`). `VideoBackgroundHelper` non è chiamato da nessuno.
- `plugins\InfoPanel.Extras\` e `plugins\InfoPanel.StopWatch\`, compilati e copiati da passi appositi (`:26-75`).

**Font**: il progetto elenca otto file `NunitoSans_7pt_Condensed-*.ttf` (`:361-384`) che **non esistono nel repo**. Nessun font viene distribuito: si usano quelli di Windows.

**DLL locali** in `InfoPanel/Lib`: `FlyleafLib.dll` (versione modificata, `InfoPanel.csproj:230-234`), `TuringSmartScreenLib.dll`, `TuringSmartScreenLib.Helpers.SkiaSharp.dll`, `LcdDriver.TuringSmartScreen.dll`, `LcdDriver.TrofeoVision.dll`. Il progetto cita anche `Lib\LibreHardwareMonitorLib.dll` (`:97-99`), che non c'è: vale il pacchetto NuGet (`:245`).

### 3.10 Host dei plugin: cosa va distribuito

`GetHostExePath()` restituisce l'eseguibile **corrente** (`PluginHostConnection.cs:603-606`), con argomenti `--plugin-host --pipe "…" --plugin "…"` (`:82`). L'host separato accetta solo `--pipe` e `--plugin` (`InfoPanel.Plugins.Host/Program.cs:7-12`) ed è `net8.0` semplice, senza WPF né ASP.NET (`InfoPanel.Plugins.Host.csproj:5`). Le conseguenze per i plugin di terzi sono nel documento 08 (3.2 e 6.2). Per la distribuzione:

- la cartella Rust deve contenere l'host, le sue DLL, i due plugin inclusi e un runtime .NET;
- lo stesso runtime serve all'aiutante LibreHardwareMonitor: conviene **una sola cartella .NET** per entrambi;
- i figli vanno legati alla vita del padre, come fa `JobObject` con `KILL_ON_JOB_CLOSE` (`JobObject.cs:22-36`);
- il filtro WMI su `--plugin-host` (3.2, punto 2) non serve più: l'host ha un altro nome.

### 3.11 Installatore

`InnoSetup/setup.iss`:

| Aspetto | Valore | Riga |
|---|---|---|
| Identità | `AppId` `761BE813-4A06-4646-B930-3E647446A307`, nome `InfoPanel`, autore `Habib Rehman` | 4-19 |
| Versione | letta da `InfoPanel.exe` | 5 |
| Cartella | `{autopf}\InfoPanel` | 22 |
| Uscita | `InfoPanelSetup.exe`, LZMA2 solido, solo inglese | 28-31, 38 |
| Privilegi | amministratore (la riga «solo utente» è commentata) | 26-27 |
| Programma aperto | `CloseApplications=force` | 33 |
| Cosa copia | tutta `bin\publish\win-x64\`, esclusi i `*.pdb` | 44 |
| Prima di copiare | svuota `{app}\plugins`, cancella `{app}\*.*`, `{app}\FFmpeg`, `{app}\runtimes` | 90-111 |
| Icone | menu Start, disinstalla, desktop facoltativo | 41, 113-116 |
| Alla fine | propone di avviare il programma | 119 |

Non installa PawnIO, HWiNFO, il runtime .NET (è dentro la pubblicazione) né regole del firewall.

Difetti da non copiare:

1. `DeletePluginFilesExceptIni` confronta `ExtractFileExt(nome)` con `.dll.ini` (`:77`). *Conoscenza esterna*: la funzione restituisce solo l'ultima estensione, `.ini`, quindi il confronto non è mai vero e **vengono cancellati anche i file che il commento dice di conservare** (`:96`). I plugin dell'utente in `%ProgramData%` non sono toccati.
2. Nessuna sezione di disinstallazione: restano l'attività pianificata `InfoPanel`, i dati in `%LOCALAPPDATA%` e i plugin in `%ProgramData%`.
3. `TaskKill` è definita e mai chiamata (`:49-55`).
4. Manca `ArchitecturesInstallIn64BitMode`: *conoscenza esterna*, un programma a 64 bit finirebbe in `C:\Program Files (x86)`.

**Firma**: nessuna. Il passo `Sign` contiene solo una riga commentata con `signtool` (`InfoPanel.csproj:82-84`) e `SignTool` è commentato nell'installatore (`setup.iss:13`).

### 3.12 CI

`.github/workflows/dotnet-desktop.yml`: parte su push a `main`, `master`, `all-changes`, su ogni tag, sulle PR e a mano (`:6-15`). Macchina `windows-2022` (`:19`). Passi: checkout con tutta la storia, che serve a MinVer (`:22-24`); .NET 8.0.x (`:26-31`); `dotnet restore --force-evaluate` e pubblicazione autonoma `win-x64` (`:42-45`); `iscc setup.iss` (`:47-51`); caricamento dell'installatore per 90 giorni (`:53-58`). Solo sui tag: note di versione chieste a `api.infopanel.net` con un segreto (`:63-80`) e release GitHub, segnata come prova se il tag contiene `-` (`:82-91`).

Non esegue test: il repo Windows non ne ha (`CLAUDE.md:192`). `--force-evaluate` ricalcola il file di blocco invece di rispettarlo. Le azioni sono fissate per versione, non per impronta (nel port Linux sì).

Pubblicazione (`FolderProfile.pubxml`): Release, x64, autonoma, non in un file solo, precompilata.

### 3.13 Dipendenze NuGet

Versioni da `InfoPanel.csproj:220-271`, uguali a quelle risolte in `packages.lock.json`. «Usi» = file di `InfoPanel/` che la nominano.

| Pacchetto | Versione | A cosa serve qui | In Rust (candidati, **da verificare**) |
|---|---|---|---|
| `Microsoft.AspNetCore.App` (framework) | 8.0 | server web | `axum` o `tiny_http` |
| MinVer | 7.0.0 | versione dal tag git | `build.rs` o versione in `Cargo.toml` |
| AsyncKeyedLock | 8.0.2 | blocchi in `BackgroundTask`, cache, rilevamento | `tokio::sync::Mutex` |
| AutoMapper | 16.1.1 | copie di oggetti in `ConfigModel.cs` | `Clone` |
| BouncyCastle.NetCore | 2.2.1 | cifratura dei comandi Turing (`TuringDevice.cs`), `BeadaPanelDevice.cs` | `des`, `cbc` (vedi doc 05) |
| Microsoft.Toolkit.Uwp.Notifications | 7.1.3 | notifica di aggiornamento | `tauri-winrt-notification` / `notify-rust` |
| StreamJsonRpc | 2.24.84 | protocollo dei plugin | scritto a mano (doc 08) |
| CommunityToolkit.Mvvm | 8.4.2 | proprietà osservabili e comandi | non serve |
| Flurl.Http | 4.0.2 | solo `using` in `AboutPage.xaml.cs:1-2` e `TuringPanelModelDatabase.cs:1`, nessuna chiamata trovata | non serve |
| FlyleafLib (DLL locale) | 3.10.3 modificata | video e flussi | `ffmpeg` come processo o `ffmpeg-next` |
| Flyleaf.FFmpeg.Bindings | 8.0.1 | collegamento alle DLL FFmpeg | come sopra |
| Vortice.D3DCompiler, .Direct3D11, .DirectComposition, .MediaFoundation, .XAudio2 | 3.7.6-beta | nessun uso diretto; le aggiunge la DLL Flyleaf locale (deduzione) | non servono |
| Vortice.Mathematics | 1.9.3 | come sopra | non serve |
| gong-wpf-dragdrop | 4.0.0 | trascinamento nella lista elementi | dipende dall'interfaccia |
| HidSharp | 2.6.4 | pannelli HID | `hidapi` |
| ini-parser-netstandard | 2.5.3 | `PluginInfo.ini`, usato da `PluginLoader.cs:3-15` | `rust-ini` |
| LibreHardwareMonitorLib | 0.9.7-pre742 | sensori | resta nel processo .NET |
| LibUsbDotNet | 2.2.75 | pannelli USB | `nusb` o `rusb` |
| MahApps.Metro | 2.4.11 | alcuni controlli e temi | non serve |
| Microsoft.Extensions.Caching.Memory | 10.0.6 | cache di immagini e grafici | `moka` o `HashMap` con scadenza |
| Microsoft.Extensions.Hosting | 10.0.6 | contenitore dei servizi | non serve |
| SecureStore | 1.3.0 | solo in `PluginStateHelper.cs`, dove il codice è commentato | non serve |
| Sentry | 6.4.0 | errori non gestiti | vedi decisione |
| Serilog + Extensions.Hosting, Sinks.Console, Sinks.Debug, Sinks.File, Enrichers.Thread, Enrichers.Environment | 4.3.1, 10.0.0, 6.1.1, 3.0.0, 7.0.0, 4.0.0, 3.0.1 | log | `tracing`, `tracing-subscriber`, rotazione propria |
| SkiaSharp | 3.119.2 | disegno | doc 03 |
| Svg.Skia | 4.3.0 | SVG | `resvg` |
| System.Diagnostics.PerformanceCounter | 10.0.6 | memoria dei processi host (`PluginHostConnection.cs:45`) | `sysinfo` o API Win32 |
| System.Management | 10.0.12 | WMI: porte seriali, processi | `serialport`, API Win32 |
| System.IO.Ports | 10.0.12 | pannelli seriali | `serialport` |
| TaskScheduler | 2.12.2 | avvio automatico (`ConfigModel.cs:380-402`) | `schtasks.exe` con XML, o crate `windows` |
| Topten.RichTextKit | 0.4.167 | impaginazione del testo | doc 03 |
| WPF-UI, .Tray, .DependencyInjection | 4.2.0 | interfaccia e area di notifica | interfaccia; `tray-icon` |
| System.Security.Cryptography.ProtectedData | 10.0.6 | token cifrato | crate `windows` (DPAPI) |
| System.Threading.Tasks.Extensions | 4.6.3 | nessun uso diretto trovato | non serve |

Progetti secondari: `InfoPanel.Extras` → NAudio.Wasapi 2.3.0, OpenWeatherMap.Cache 3.0.0, Sentry 6.4.0 (nessun uso trovato), Serilog, PerformanceCounter 10.0.6; `InfoPanel.Plugins.Host` → System.CommandLine 2.0.6, StreamJsonRpc, Serilog; `InfoPanel.Plugins.Loader` → AsyncKeyedLock, ini-parser, Serilog; `InfoPanel.Plugins.Graphics` → SkiaSharp; `InfoPanel.Views.Skia` → OpenTK.GLWpfControl 4.3.6, SkiaSharp.Views.Desktop.Common 3.119.2. In più 115 pacchetti transitivi.

**Licenze**: InfoPanel è GPL-3 (`LICENSE`), quindi il fork resta GPL-3. FFmpeg è distribuito come «GPL 2+» (`LICENSES.md:143-146`). `LICENSES.md` non cita LibreHardwareMonitor (MPL 2.0 secondo `AboutViewModel.cs`) né PawnIO, che però viene ridistribuito.

### 3.14 Funzioni promesse dalla guida utente

Lista di controllo per la completezza. «Stato»: «sì» = confermata nel codice letto in questa zona; «→ NN» = da confermare nel documento NN; «diverso» = la guida non corrisponde al codice.

| # | Promessa | Guida | Stato |
|---|---|---|---|
| G01 | Profilo predefinito al primo avvio | 39 | sì: `App.xaml.cs:349-376` |
| G02 | Pagine Home, Profiles, Design, Plugins, USB Panels, Settings, Logs, About | 41-48 | diverso: ci sono anche **Updates** e **Account** (`MainWindow.xaml:98,122`) |
| G03 | Tre fonti: HWiNFO, LibreHardwareMonitor, plugin | 50-56 | → 04, 08 |
| G04 | Più profili, ciascuno con dimensioni, sfondo ed elementi; assegnabili a finestre e pannelli | 62 | → 01, 02 |
| G05 | Creazione: nome, larghezza, altezza, colore | 64-70 | → 09 |
| G06 | Impostazioni del profilo: nome, dimensioni fino a 10000×10000, sfondo, Active, Topmost, Show FPS, Font Scale 1.33, font e colore predefiniti, OpenGL, Start Minimized, Resize | 76-89 | → 02, 09 |
| G07 | Esporta `.infopanel` con le risorse; importa `.infopanel` e `.sensorpanel` (AIDA64) | 93-94 | → 02, 04 |
| G08 | Annulla e ripeti «illimitati», Ctrl+Z / Ctrl+Y | 98 | diverso: massimo 50 passi (`UndoManager.cs:19`) |
| G09 | 13 tipi di elemento: Text, Sensor, Clock, Calendar, Image, Http Image, Graph, Bar, Donut, Gauge, Shape, Table, Group | 109-121 | → 01, 03 |
| G10 | Trascinamento, coordinate X/Y, griglia con aggancio, linee guida | 125-128 | → 09 |
| G11 | Selezione singola e multipla (Ctrl+clic), bordo colorato | 132-134 | → 09 |
| G12 | Tastiera: Ctrl+D duplica, Canc elimina, frecce di 1 pixel | 138-144 | → 09 |
| G13 | Proprietà comuni: nome, posizione, rotazione 0-360, blocco, nascosto | 150-154 | → 01, 09 |
| G14 | Alberi dei sensori HWiNFO, Libre, Plugin | 172-181 | → 04 |
| G15 | Collegare un sensore trascinandolo su un elemento o dal pannello proprietà | 193-204 | → 04, 09 |
| G16 | Valore NOW/MIN/MAX/AVG, nome, unità, separatore delle migliaia, precisione, unità propria, soglie di colore | 215-223, 311-321 | → 04 |
| G17 | Moltiplicatore, divisione, somma fissa | 320-321 | → 04 |
| G18 | Testo: font, stile, colore, allineamento, maiuscole, a capo, scorrimento | 299-305 | → 03 |
| G19 | Orologio e calendario con formato personalizzato | 323-339 | → 03 (formati .NET da riprodurre) |
| G20 | Tabella da plugin: righe massime, intestazione, colonne | 341-349 | → 03, 08 |
| G21 | Proposta di installare PawnIO | 366 | sì: `App.xaml.cs:511-574` |
| G22 | Grafico a linee e istogramma, barra, ciambella, gauge con lancetta | 388-429 | → 03 |
| G23 | 12 forme con riempimento, bordo, sfumatura animata, angoli | 437-447 | → 03 |
| G24 | Immagini PNG, JPG, GIF, SVG, WebP; animazioni automatiche | 455-462 | → 03 |
| G25 | Immagini da URL aggiornate | 464-470 | → 03 |
| G26 | Immagini dai plugin in tempo reale, via memoria condivisa | 472-478 | → 08 |
| G27 | Video (.mp4, .avi, .mkv) e flussi (.m3u8, rtsp) in ciclo, con volume | 480-487 | → 03 |
| G28 | Pannelli BeadaPanel, Turing, Thermalright (oltre 40 modelli) | 495-513 | → 05, 06 |
| G29 | Rilevamento dei pannelli, profilo, rotazione, luminosità, FPS 1-30, qualità JPEG 50-100 | 515-531 | → 05-07 |
| G30 | Navigatore dei plugin con installazione, o copia manuale in `%ProgramData%` | 539-549 | → 08 |
| G31 | Plugin inclusi: System, Network, Drive, Volume, Weather | 551-558 | → 08 (in più StopWatch, `InfoPanel.csproj:29`) |
| G32 | Configurazione dei plugin con effetto immediato | 560-565 | → 08 |
| G33 | Scorciatoie globali per cambiare profilo; modifica, rimozione, blocco dei doppioni | 569-586 | → 09, 10 |
| G34 | Tema chiaro o scuro | 596 | → 09 |
| G35 | Avvio con Windows e ritardo | 597-598 | sì: `ConfigModel.cs:370-409` |
| G36 | Autosave «salva automaticamente» | 599 | diverso: salva una **copia di recupero**, non il profilo (`SettingsPage.xaml:168`) |
| G37 | Riduzione nell'area di notifica, avvio ridotto, chiusura che riduce | 600-602 | sì: `MainWindow.xaml.cs:177-180,211-214,313-318` |
| G38 | Colore di selezione, griglia (5-200 px) | 608-610 | → 09 |
| G39 | Libre: attivo, dischi, intervallo 1-300 s | 616-618 | → 04 |
| G40 | Frequenza massima delle finestre 1-60 | 624 | → 09 (limite a `SettingsPage.xaml:646`) |
| G41 | Pagina Logs «in tempo reale», copia negli appunti | 683 | diverso: si ricarica a mano (3.5) |
| G42 | Dati in `%LOCALAPPDATA%\InfoPanel` e `%ProgramData%\InfoPanel\plugins` | 691-698 | sì |
| G43 | Log conservati 7 giorni | 697 | diverso: 7 file |

**Presenti nel programma ma assenti dalla guida**: server web, controllo aggiornamenti, account Discord, profili legati a un programma, scala dell'interfaccia (`SettingsPage.xaml:73`), frequenza dei grafici (`:694`), pannelli Lian Li, Thermaltake, Jonsbo, Jungle Leopard e VMAX (`README.md:29-34`), soglie su barre e grafici, assegnazione dello schermo e scorciatoie del cronometro (`README.md:42-48`).

## 4. Inventario delle funzioni

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| 11-01 | Avvio, arresto e stato di un servizio di fondo | no | `BackgroundTask.cs:21-88` | no |
| 11-02 | Avvio ordinato di pannelli e server web secondo le impostazioni | sì | `App.xaml.cs:442-489` | no |
| 11-03 | Accensione e spegnimento dei servizi al cambio di un interruttore | sì | `ConfigModel.cs:411-550` | no |
| 11-04 | Chiusura ordinata | sì (finestra «Cleaning up..») | `App.xaml.cs:600-613`, `MainWindow.xaml.cs:311-336` | sì: WPF |
| 11-05 | Sospensione e risveglio del PC | sì | `App.xaml.cs:415-440` | sì: `SystemEvents.PowerModeChanged` |
| 11-06 | Arresto dei pannelli alla fine della sessione | no | `App.xaml.cs:400-413` | sì: `SessionEnding` |
| 11-07 | Copia unica, con proposta di terminare le altre | sì | `App.xaml.cs:263-306` | sì: processi, `MessageBox` |
| 11-08 | Esclusione degli host dei plugin dal controllo | no | `App.xaml.cs:576-598` | sì: WMI |
| 11-09 | Cartella corrente = cartella del programma | no | `App.xaml.cs:310-315` | no |
| 11-10 | Profilo e testi di benvenuto al primo avvio | sì | `App.xaml.cs:349-376` | no |
| 11-11 | Server web: avvio e arresto | sì | `WebServerTask.cs:21-40,312-320` | no |
| 11-12 | Intestazioni contro la cache | no | `WebServerTask.cs:30-38` | no |
| 11-13 | Pagina con l'elenco dei profili, chiara e scura | sì | `WebServerTask.cs:42-282` | no |
| 11-14 | Messaggio «No Profiles Available» | sì | `WebServerTask.cs:236-245` | no |
| 11-15 | Pagina di un profilo con aggiornamento automatico | sì | `WebServerTask.cs:284-291`, `index.html` | no |
| 11-16 | Immagine PNG del profilo | sì | `WebServerTask.cs:293-310` | no |
| 11-17 | Scelta dell'indirizzo fra le schede di rete | sì | `SettingsPage.xaml.cs:31-52` | no |
| 11-18 | Scelta di porta e frequenza | sì | `SettingsPage.xaml.cs:54-73` | no |
| 11-19 | Blocco delle opzioni a server acceso | sì | `SettingsPage.xaml:745,774,803` | sì: WPF |
| 11-20 | Disegno di un profilo in un'immagine | no | `PanelDrawTask.cs:12-20` | no |
| 11-21 | Log su file con rotazione e conservazione | sì (cartella) | `App.xaml.cs:102-108` | no |
| 11-22 | Livelli di log | no | `App.xaml.cs:90-95` | no |
| 11-23 | Log in memoria, 2000 righe | no (non usato) | `InMemoryLogSink.cs:10-48` | no |
| 11-24 | Log verso il debugger | no | `App.xaml.cs:100` | sì: finestra di debug |
| 11-25 | Pagina Logs della sessione corrente | sì | `LogsViewModel.cs:33-77` | no |
| 11-26 | Copia dei log negli appunti | sì | `LogsViewModel.cs:80-86` | sì: appunti WPF |
| 11-27 | Log separato per ogni host di plugin | no | `Program.cs:58-66`, `InfoPanel.Plugins.Host/Program.cs:19-27` | no |
| 11-28 | Errori non gestiti: raccolta e proseguimento | no | `App.xaml.cs:180-186,202-248` | sì: WPF |
| 11-29 | Invio degli errori a Sentry | no | `App.xaml.cs:188-199` | no |
| 11-30 | Controllo aggiornamenti all'avvio e a richiesta | sì | `UpdateChecker.cs:46-100`, `UpdatesPage.xaml.cs:137-148` | no |
| 11-31 | Confronto delle versioni con le versioni di prova | no | `UpdateChecker.cs:136-155` | no |
| 11-32 | Notifica con pulsante «View Update» | sì | `UpdateChecker.cs:30-44,102-134` | sì: notifiche WinRT |
| 11-33 | Note di versione formattate | sì | `UpdatesPage.xaml.cs:86-135,174-243` | sì: WPF |
| 11-34 | Scaricamento con avanzamento e lancio dell'installatore | sì | `UpdatesPage.xaml.cs:245-324` | sì: installatore |
| 11-35 | Pulizia dell'installatore scaricato | no | `App.xaml.cs:319-328` | no |
| 11-36 | Client di `api.infopanel.net` | no | `InfoPanelApiService.cs:14-49` | no |
| 11-37 | Accesso con Discord e token cifrato | sì | `AuthService.cs:27-159` | sì: DPAPI |
| 11-38 | Versione del programma | sì | `VersionHelper.cs:7-22`, `InfoPanel.csproj:15-24` | no |
| 11-39 | Esecuzione come amministratore | sì | `app.manifest:10` | sì: UAC |
| 11-40 | DPI per monitor | sì | `app.manifest:16-17` | sì: manifesto |
| 11-41 | Avvio automatico con ritardo | sì | `ConfigModel.cs:370-409` | sì: Utilità di pianificazione |
| 11-42 | Controllo e proposta di installazione di PawnIO | sì | `App.xaml.cs:511-574`, `PawnIoHelper.cs` | sì: registro, `runas` |
| 11-43 | Maschere incorporate per i pannelli | sì | `InfoPanel.csproj:326-333` | no |
| 11-44 | Icone e immagini dell'interfaccia | sì | `InfoPanel.csproj:170-214` | no |
| 11-45 | Librerie FFmpeg e `ffmpeg.exe` distribuiti | no | `InfoPanel.csproj:337-360` | sì: DLL Windows |
| 11-46 | Plugin inclusi copiati accanto al programma | sì | `InfoPanel.csproj:26-75` | no |
| 11-47 | Installatore con icone e avvio finale | sì | `setup.iss:10-46,113-119` | sì: Inno Setup |
| 11-48 | Aggiornamento sopra una versione esistente | sì | `setup.iss:33,90-111` | sì: Inno Setup |
| 11-49 | Disinstallazione | sì | `setup.iss:34-35,115` | sì: Inno Setup |
| 11-50 | Compilazione automatica dell'installatore | no | `dotnet-desktop.yml:42-58` | sì: `windows-2022` |
| 11-51 | Pubblicazione delle versioni su GitHub | sì | `dotnet-desktop.yml:63-92` | no |
| 11-52 | Elenco delle licenze di terzi | sì | `LICENSES.md`, `AboutViewModel.cs` | no |
| 11-53 | Modalità host dei plugin nell'eseguibile principale | no | `Program.cs:17-20,34-95` | sì: named pipe |

## 5. Cosa cambia nel port Linux

| Tema | Windows | Linux |
|---|---|---|
| Servizi di fondo | arresto senza limite | blocco per istanza e **5 s di grazia**, poi abbandona il lavoro e lo scrive nel log ([L]`BackgroundTask.cs:5-16,66-74`) |
| Immagine web | PNG, disegnata a ogni richiesta | **JPEG qualità 90** presa da `SharedFrameCache` con età massima `max(50, WebServerRefreshRate)` ms; 500 se la compressione fallisce ([L]`WebServerTask.cs:301-317`) |
| `index.html` | cartella corrente, `?t=` contro la cache | cartella del programma ([L]`WebServerTask.cs:287`), senza `?t=` ([L]`index.html:28-29`) |
| Impostazioni web | tre elenchi | testo libero per l'IP, porta 1-65535, frequenza 16-5000, indirizzo mostrato ([L]`SettingsPage.axaml:65-75`, `SettingsPage.axaml.cs:127-128`) |
| Log | tre destinazioni | console, pannello, file: 7 file, senza limite di dimensione ([L]`Program.cs:16-24`); `--verbose` per `Debug` (`:14,17`) |
| Log nell'interfaccia | rilettura del file | flusso dal vivo, ultime 500 righe ([L]`UiLogSink.cs:17,33-40`) |
| Sentry e account | presenti | **tolti** |
| Aggiornamenti | `api.infopanel.net`, scarica ed esegue | GitHub Releases: una richiesta anonima, 10 s dopo l'avvio, scadenza 15 s; mostra note e collegamento, **non installa** ([L]`UpdateChecker.cs:19-21,44,84-136`) |
| Notifica | WinRT | comando `notify-send` ([L]`UpdateChecker.cs:57-77`) |
| Copia unica | ricerca per nome e chiusura forzata | file `.lock` aperto in esclusiva; la seconda copia fa riaprire la finestra ([L]`App.axaml.cs:140-190`) |
| Avvio automatico | attività pianificata | `~/.config/autostart/infopanel.desktop`, ritardo con `sh -c "sleep N; exec '…'"` perché la chiave di GNOME è ignorata altrove ([L]`XdgAutostartService.cs:51-69`) |
| Sospensione | `PowerModeChanged` | segnale `PrepareForSleep` di logind con blocco ritardante: i pannelli si fermano **prima** della sospensione ([L]`SleepMonitor.cs:10-20,58-90`) |
| Fine sessione | non attende | `SIGTERM` gestito con la chiusura normale ([L]`App.axaml.cs:54-65`) |
| Privilegi | amministratore | utente normale: regole udev `MODE="0666"` per i pannelli ([L]`packaging/infopanel-udev.rules`), servizio di sistema facoltativo per i dati SMART ([L]`packaging/infopanel-smart.*`) |
| Riga di comando | solo `--plugin-host` | `--headless`, `--render-once <cartella>`, `--dump-sensors`, `--verbose` ([L]`HeadlessRunner.cs`) |
| Cartella dati | fissa | spostabile con `INFOPANEL_DATA_DIR` ([L]`README.md:577-590`) |
| Distribuzione | Inno Setup | tarball, deb, rpm, AUR; installati in `/opt/infopanel` ([L]`aur/stage-package.sh`) |

**`SharedFrameCache`** ([L]`SharedFrameCache.cs`) merita di entrare già nella versione Windows:

- una voce per (Guid, larghezza, altezza), immagine RGBA riusata, blocco lettori/scrittore (`:34-42,72`);
- si ridisegna solo se l'immagine è più vecchia dell'età chiesta; l'età conta dall'**inizio** del disegno (`:152-158,171-175`);
- la versione aumenta solo se i pixel cambiano: chi vede la stessa versione salta compressione e invio (`:188-205`);
- dopo 5 disegni identici l'età raddoppia a ogni ulteriore disegno identico, fino a 100 ms (`:49-70`);
- `RecentlyRendered(30 s)` dice quali profili sono guardati davvero, e quindi quali sensori leggere (`:138-150`, [L]`AppHost.cs:246-272`).

**Pacchetti e CI Linux**, da riusare nella seconda fase:

- la versione sta in un punto solo e il tag deve coincidere ([L]`packaging/version.py`);
- `stage-package.sh` è l'unica descrizione della cartella installata, comune ai tre formati;
- ogni pacchetto si compila **e si installa** in un contenitore pulito, dove `--dump-sensors` deve trovare almeno un sensore da plugin ([L]`packaging/ci/install.sh:53-67`);
- la pubblicazione si può ripetere senza sovrascrivere file già pubblicati ([L]`packaging/release.py:114-139`), con 12 test senza rete ([L]`packaging/tests/test_automation.py`).

Con un eseguibile Rust le dipendenze di sistema cambiano: vanno riviste, non copiate, le liste in [L]`build-deb.sh:20`, `infopanel.spec:10`, `PKGBUILD:9`. Il runtime .NET resta comunque necessario per l'host dei plugin.

## 6. Indicazioni per il Rust

### 6.1 Moduli e tipi proposti

Un file per responsabilità, sotto le 200 righe; errori con `thiserror`, niente `unwrap()`.

| Modulo | Contenuto |
|---|---|
| `service` | `Service { name, state: Mutex<Option<Running>> }`, `Running { cancel, handle }`, `StopOutcome { NotRunning, Stopped, Failed, Abandoned }` |
| `app::lifecycle` | ordine di avvio e arresto, sospensione, fine sessione |
| `app::cli` | `--dump-sensors`, `--render-once`, `--headless`, `--verbose`, `--data-dir` |
| `app::single_instance` | copia unica e richiamo della finestra |
| `web::server`, `web::routes`, `web::pages` | server; `web::pages` con i due HTML in `include_str!` |
| `frame_cache` | porting di `SharedFrameCache`, comune a web e pannelli |
| `logging::{setup, rolling, memory, format}` | file con doppia rotazione, coda in memoria |
| `platform` | tratti `Autostart`, `PowerEvents`, `Notifier`, `Elevation`; `platform::windows`, `platform::linux` |
| `update` | ricerca su GitHub Releases, confronto delle versioni |
| `paths` | cartella dati, cartella del programma, plugin inclusi ed esterni |

```rust
#[derive(Debug, PartialEq, Eq)]
pub enum StopOutcome { NotRunning, Stopped, Failed, Abandoned }

impl Service {
    /// Nessun effetto se il servizio è già attivo.
    pub async fn start<F, Fut>(&self, work: F)
    where F: FnOnce(CancellationToken) -> Fut, Fut: Future<Output = anyhow::Result<()>> + Send + 'static;

    /// Cancella e aspetta al massimo `grace`, poi abbandona.
    pub async fn stop(&self, grace: Duration) -> StopOutcome;
}
```

Il server web dovrebbe legare la porta **prima** di dichiararsi avviato e restituire l'errore all'interfaccia («porta 80 occupata»), cosa che oggi non succede.

### 6.2 Scelte consigliate

1. **Server web**: stessi tre percorsi e stesse impostazioni. In più: 404 per id non validi o negativi, collegamenti relativi, immagine da `frame_cache`. Tenere PNG come risposta predefinita per compatibilità con chi usa l'indirizzo in OBS; JPEG semmai con `/{id}/image?format=jpg`. Un `ETag` con la versione dell'immagine eviterebbe trasferimenti inutili, ma richiede di cambiare le intestazioni.
2. **Log**: stesso formato di riga, così gli strumenti e gli occhi abituati restano validi. Nome file diverso da `infopanel-*.log`: la pagina Logs della versione C# prende il file più recente con quel modello (`LogsViewModel.cs:37-39`) e mostrerebbe il nostro. Proposta: `infopanelrs-AAAAMMGG.log`.
3. **Log prima di tutto**: attivare `tracing` come prima istruzione di `main` (vedi dubbio 1).
4. **Niente Sentry**: file locale `crash-AAAAMMGG-HHMMSS.txt` da un gancio di `panic`, che l'amico può spedire. Attenzione: con `panic = "abort"` il gancio gira, ma non si può proseguire.
5. **Aggiornamenti**: GitHub Releases del nostro repo, come nel port Linux; notifica e collegamento, senza installazione automatica finché non c'è una firma. Aggiungere l'interruttore per disattivarlo.
6. **Account e temi**: fuori dalla prima versione. Il catalogo dei plugin (`GET v1/plugins`) si legge senza accesso (da confermare nel documento 08).
7. **Copia unica**: blocco con nome (mutex su Windows, file su Linux). Controllare **anche** se è aperta la versione C#: scrivono gli stessi XML e si contendono gli stessi pannelli.
8. **Arresto dei pannelli**: in parallelo con un limite complessivo, invece che otto famiglie in fila. Alla fine della sessione e alla sospensione aspettare davvero (*conoscenza esterna*: Windows concede pochi secondi in entrambi i casi).

### 6.3 Privilegi

| Strada | Pro | Contro |
|---|---|---|
| A. Tutto amministratore, come oggi | nessuna sorpresa, un solo consenso | plugin di terzi e server web con pieni poteri |
| B. Programma normale, solo l'aiutante dei sensori elevato | molto più sicuro | consenso separato a ogni avvio, o attività pianificata per l'aiutante; i pannelli SCSI vanno spostati nell'aiutante |

Per la prova dall'amico conviene **A**, tenendo già il codice diviso in modo che B sia un cambio di manifesto e di lancio.

### 6.4 Distribuzione

Prima consegna: **uno zip portatile**, senza installatore, prodotto da GitHub Actions su `windows-2022`. Da Linux si compila e si prova la logica; le prove su Windows le fa la CI, senza pesare sulla RAM di questo PC.

```
InfoPanel-Rust\
  infopanel-rs.exe
  LICENSE, LICENSES.md
  dotnet\            host dei plugin + aiutante LHM + runtime .NET condiviso
  plugins\InfoPanel.Extras\ , plugins\InfoPanel.StopWatch\
  drivers\PawnIO_setup.exe
  ffmpeg\            solo se il video resta su FFmpeg
```

- `PawnIO_setup.exe` come file a parte, non incorporato: un eseguibile non firmato che ne contiene un altro insospettisce gli antivirus (*conoscenza esterna*).
- Installatore in seconda battuta, sempre Inno Setup: **`AppId`, nome, cartella e nome dell'attività pianificata nuovi**, per non sostituire la versione C#; `ArchitecturesInstallIn64BitMode=x64compatible`; rimozione dell'attività alla disinstallazione; domanda se conservare i dati.
- Senza firma Windows SmartScreen mostrerà un avviso: va detto all'amico.
- *Conoscenza esterna*: il supporto di .NET 8 è finito a novembre 2026. L'host è `net8.0`: valutare di pubblicarlo su .NET 10 (il port Linux carica plugin `net8.0` da un programma `net10.0`, [L]`InfoPanel.App.csproj:5,62-73`).

### 6.5 Crate candidati (tutti **da verificare**: versione, manutenzione, `cargo audit`)

| Bisogno | Candidato | Nota |
|---|---|---|
| Esecuzione asincrona | `tokio`, `tokio-util` (`CancellationToken`) | già utile per la named pipe dei plugin |
| Server web | `axum`; alternativa minima `tiny_http` | con `axum` arresto ordinato incluso |
| Log | `tracing`, `tracing-subscriber`; `tracing-appender` | l'ultimo ruota a tempo ma non per dimensione: scrittore proprio, ~120 righe |
| PNG / JPEG | `png`, `jpeg-encoder` o `turbojpeg` | la libreria di disegno può già farlo |
| HTTP in uscita | `ureq` (sincrono, piccolo) o `reqwest` | |
| Versioni | `semver` | confronta bene anche `preview.1` < `preview.2` |
| API Windows | `windows` | mutex, energia, DPAPI, Job Object, Utilità di pianificazione |
| Icona, manifesto, versione | `winresource` o `embed-resource` | l'installatore legge la versione dall'eseguibile |
| Notifiche | `notify-rust` (Linux), `tauri-winrt-notification` (Windows) | |
| Copia unica | `windows` + `fs4` | |

### 6.6 Trappole di traduzione

1. **Annullare non è fermare**: in Rust un thread bloccato in una lettura USB non si interrompe. Servono scadenze su ogni trasferimento; abbandonare il `JoinHandle` lascia il thread vivo e l'interfaccia USB occupata.
2. **Il disegno blocca**: `RenderSK` è lavoro di CPU; dentro un gestore asincrono va in `spawn_blocking` con un limite di uno o due disegni insieme, altrimenti più browser rallentano tutto.
3. **Errori inghiottiti**: un `JoinHandle` ignorato nasconde i `panic`; il supervisore deve leggerlo e scriverlo nel log.
4. **Cartella corrente**: non dipenderne. Usare la cartella dell'eseguibile per pagine, plugin e ffmpeg.
5. **Neutralizzare l'HTML** del nome del profilo, con apici compresi: la pagina usa attributi fra apici singoli.
6. **Fuso orario nel log**: `zzz` scrive `+01:00`; `tracing-subscriber` di suo scrive in UTC.
7. **Eventi di energia**: con un programma senza finestra principale serve una finestra nascosta per ricevere i messaggi di Windows (*conoscenza esterna*).
8. **Attività pianificata `InfoPanel`**: `ValidateStartupAsync` gira a ogni avvio (`ConfigModel.cs:826`) e, se `AutoStart` è spento, **cancella** l'attività con quel nome (`:382-386`). Poiché `settings.xml` è condiviso, se usassimo lo stesso nome le due versioni si sovrascriverebbero a vicenda.

### 6.7 Stima delle righe di Rust

| Parte | Righe |
|---|---:|
| Servizi, ciclo di vita, riga di comando | 550 |
| Server web e pagine (più ~230 righe di HTML) | 350 |
| Cache delle immagini | 200 |
| Log, coda in memoria, rapporto di errore | 350 |
| Piattaforma Windows: copia unica, avvio automatico, energia, PawnIO, notifiche, privilegi | 600 |
| Piattaforma Linux: le stesse voci (scorciatoie, SCSI e primo piano sono in altre zone) | 250 |
| Aggiornamenti e versioni | 200 |
| Prove | 700 |
| **Totale** | **3200** |

Fuori dal conto: circa 400 righe di CI, installatore e script. L'accesso con Discord, se richiesto, ne aggiunge circa 300.

## 7. Come provarlo senza hardware

### 7.1 Dati già presenti

- [L]`tests/InfoPanel.Core.Tests/TestData/settings.xml` (righe 22-23 e 33-36: avvio automatico e server web), `profiles.xml`, `displayitems.xml`.
- [L]`tests/InfoPanel.App.Tests/AutostartExecTests.cs`: quattro casi per la riga `Exec`, da tradurre così come sono.
- [L]`tests/InfoPanel.App.Tests/SleepMonitorTests.cs` (non letto per intero) per la sequenza di sospensione.
- [L]`packaging/tests/test_automation.py`: 12 casi su versioni e pubblicazione.

Nessuno dei due repo ha test del server web o di `BackgroundTask`.

### 7.2 Test da scrivere (tutti eseguibili su Linux)

| Tema | Casi |
|---|---|
| Servizio | doppio avvio; doppio arresto; fine per errore e nuovo avvio; lavoro che ignora la cancellazione → `Abandoned` entro la grazia; `panic` nel lavoro; avvii e arresti concorrenti |
| Percorsi web | `/` con zero, uno e più profili; nome con `<`, `'`, `&`; `/0`; `/0/image` con firma PNG e dimensioni giuste; `/99/image`, `/-1/image`, `/abc/image` → 404; intestazioni su **ogni** risposta, 404 compresa |
| Avvio web | porta occupata → errore restituito; indirizzo inesistente; porta 0 per le prove; spegnimento con richiesta in corso |
| Cache delle immagini | due consumatori, un solo disegno; versione ferma a pixel uguali; allungamento fino a 100 ms e ritorno al primo cambiamento |
| Log | formato confrontato con una riga vera della versione C#; rotazione a mezzanotte e per dimensione con orologio e limite finti; restano 7 file; coda a 2000 righe |
| Versioni | `1.4.0-preview.1` < `1.4.0`; `v1.4.1` > `1.4.0`; testo non valido senza errori |
| Installazione | elenco dei file dello zip confrontato con una lista attesa, in CI |

La prova completa da linea di comando è `--dump-sensors` e `--render-once`, da avere **dalla prima versione**: permettono di verificare sensori, plugin e disegno anche nella CI Windows, senza interfaccia.

### 7.3 Da chiedere all'amico

1. Un file `infopanel-*.log` della versione C# attuale: serve per il formato e per il dubbio 1.
2. La cartella d'installazione (`Program Files` o `Program Files (x86)`) e se contiene `InfoPanel.Plugins.Host.exe`.
3. Prova del server web dal telefono: avviso del firewall, porta 80 libera o no.
4. Sospensione e risveglio, spegnimento con i pannelli accesi.
5. Reazione di SmartScreen e antivirus allo zip.

### 7.4 Casi limite

Profilo cancellato mentre un browser lo guarda; riordino dei profili a pagina aperta; profilo 10000×10000 richiesto dal web (400 MB per immagine a 4 byte per pixel); cambio di indirizzo IP; orologio spostato indietro; disco pieno; cartella dei log non scrivibile; due avvii nello stesso istante; versione C# già aperta.

## 8. Dubbi e punti non chiari

1. **I messaggi di `App` arrivano nel log?** `Logger` è creato alla riga 39 di `App.xaml.cs`, prima di `_host` (`:86`), che configura Serilog. *Conoscenza esterna*: un logger preso prima della configurazione resta muto. Se è così, «InfoPanel starting up» e soprattutto gli **errori non gestiti** (`:208,221,237`) non compaiono mai nel file. Si verifica con il log dell'amico.
2. **`InfoPanel.Plugins.Host.exe` nella cartella pubblicata**: il progetto è referenziato (`InfoPanel.csproj:277`), ma dai sorgenti non si ricava se l'eseguibile sia presente e funzionante. Vedi anche documento 08.
3. **Quale repository alimenta `GET v1/versions`?** La descrizione dice solo «from GitHub». La versione C# modificata potrebbe proporre l'installatore del progetto originale.
4. **Log di ASP.NET**: il server è costruito con `WebApplication.CreateBuilder()` senza Serilog (`WebServerTask.cs:27`); i suoi messaggi probabilmente non arrivano al file.
5. **Codici per i casi estremi** (id negativo, richiesta `HEAD`, barra finale): dedotti, non provati.
6. **PawnIO**: licenza di ridistribuzione dell'installatore e comportamento preciso di `-install` non risultano dai sorgenti.
7. **FFmpeg**: versione esatta e opzioni di compilazione non documentate; `LICENSES.md` dice «GPL 2+». Il codice sorgente corrispondente va indicato a chi riceve il programma.
8. **Pacchetti Vortice**: che servano solo alla DLL Flyleaf locale è una deduzione dall'assenza di altri usi.
9. **Ordine di `[InstallDelete]` e `CurStepChanged`**: entrambi agiscono prima della copia; l'ordine fra loro non è scritto nello script.
10. **Attività pianificata e cartella corrente**: l'azione non imposta la cartella di lavoro (`ConfigModel.cs:393`); regge solo perché `App.xaml.cs:310-315` la corregge.
