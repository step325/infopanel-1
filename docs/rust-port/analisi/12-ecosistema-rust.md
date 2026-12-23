# 12 — Ecosistema Rust: librerie candidate e scelte tecniche

Controlli fatti il 24/12/2026. Come leggere le affermazioni:

- **senza segno** o con `file:riga`: letto nel codice dei due repo;
- **[V]**: controllato oggi su crates.io, documentazione ufficiale, sorgente della libreria o OSV (indirizzi in fondo);
- **[C]**: conoscenza generale, **non verificata** in questa sessione;
- **[D]**: dedotto da fatti verificati, da confermare con una prova.

Nessuna compilazione è stata eseguita: tutto ciò che riguarda «compila», «si collega», «quanta RAM usa» resta da provare (§7.1).

## 0. Le scelte in una tabella

| # | Bisogno | Raccomandato | Alternativa | Limite principale |
|---|---|---|---|---|
| 0 | Compilare per Windows da Linux | `x86_64-pc-windows-msvc` con `cargo-xwin` | CI GitHub su Windows | Skia pronta non esiste per `windows-gnu` |
| 1 | Interfaccia | `egui`/`eframe` 0.38 con renderer `glow` | Slint 1.19 | aspetto non nativo; versioni che rompono ogni 2 mesi circa |
| 2 | Overlay | finestra propria: `windows` + `UpdateLayeredWindow`; poi `smithay-client-toolkit` e `x11rb` | `winit` | tre implementazioni; GNOME senza layer-shell |
| 3 | Disegno 2D e testo | `skia-safe` con binari pronti | `vello_cpu` + `parley` | libreria C++; combinazione di feature obbligata |
| 4 | Immagini, SVG, JPEG | codec di Skia; `resvg` se l'SVG di Skia non basta | `image`, `jpeg-encoder` | JPEG di Skia lento secondo il port Linux |
| 5 | Video | processo `ffmpeg` con fotogrammi grezzi su pipe | Media Foundation; `ffmpeg-next` | niente audio dalla stessa pipe; manca `ffprobe.exe` |
| 6 | USB, HID, seriale, SCSI | `nusb`, `hidapi` (`windows-native`), `serialport`, SCSI diretto | `rusb`, `async-hid` | `nusb` su Windows parla solo WinUSB |
| 7 | Pipe, memoria condivisa, JSON-RPC | `tokio`, `windows`, protocollo a mano con `serde_json` | `interprocess` | — |
| 8 | XML | `quick-xml` a eventi | `roxmltree` + scrittore `quick-xml` | serde non adatto a `xsi:type` |
| 9 | Server HTTP | `axum` ridotto | `tiny_http` | `tiny_http` fermo dal 2022 |
| 10 | Tray, tasti, istanza, avvio, notifiche | `tray-icon`; il resto con API di Windows dirette | `global-hotkey`, `auto-launch` | Wayland chiede altre strade |
| 11 | Log, errori, aggiornamenti, installazione | `tracing`; file di crash locale; avviso su GitHub Releases; zip, poi NSIS | Velopack, Inno Setup | nessuna firma del codice |
| 12 | Cifratura | `des` + `cbc` (**non AES**) | — | — |
| 13 | Sensori Linux | lettura diretta di `/sys` e `/proc`, `nvml-wrapper` | `sysinfo`, `libmedium` | `sysinfo` non dà gli stessi identificatori |

**Correzione al brief**: il punto 12 parlava di AES-CBC. Nei sorgenti AES non c'è: la cifratura dei pannelli è **DES-CBC** (`InfoPanel/TuringPanel/TuringDevice.cs:73`, `InfoPanel/LianLiPanel/LianLiUsbScreenDevice.cs:66`; la ricerca di `Aes` in tutto il repo non trova nulla).

## 1. Perimetro

Zona di ricerca: il C# è stato guardato solo per ricavare i bisogni.

| File | Righe | Lettura |
|---|---:|---|
| `InfoPanel/InfoPanel.csproj` | 402 | intero |
| `InfoPanel/Resources/app.manifest` | 20 | intero |
| `InnoSetup/setup.iss` | 118 | intero |
| `InfoPanel/WpfSingleInstance.cs` | 80 | intero |
| `InfoPanel/Views/DisplayWindow.xaml` | 51 | intero |
| `InfoPanel.Plugins.Host/InfoPanel.Plugins.Host.csproj` | 25 | intero |
| `InfoPanel/Views/DisplayWindow.xaml.cs` | 1168 | righe 60-300 |
| `InfoPanel/Services/UpdateChecker.cs` | 164 | 20-164 |
| `InfoPanel/App.xaml.cs` | 649 | 165-300 |
| `InfoPanel/Services/GlobalHotkeyService.cs` | 336 | 100-215 |
| `InfoPanel/Services/WebServerTask.cs` | 327 | 40-150 e ricerche |
| `InfoPanel/ThermalrightPanel/ScsiPanelDevice.cs` | 450 | 20-130 e ricerche |
| `InfoPanel/Monitors/PluginHostConnection.cs` | 643 | 55-150 |
| `InfoPanel/Models/ConfigModel.cs` | 1171 | 365-440 |
| `LICENSES.md` | 157 | inizio e ricerche |
| Linux: `src/InfoPanel.App/InfoPanel.App.csproj` | 147 | 1-60 |
| Linux: `src/InfoPanel.Rendering/Video/FfmpegVideoDecoder.cs` | 721 | 1-60 e ricerche |
| Linux: `src/InfoPanel.Rendering/Imaging/JpegEncoder.cs` | 280 | 1-60 |
| Linux: `src/InfoPanel.App/Views/DisplayWindow.axaml.cs` | 450 | 1-60 |
| Linux: `src/InfoPanel.Platform.Linux/X11GlobalHotkeyService.cs` | 271 | 1-60 |
| Linux: gli altri 28 `.csproj` | 553 | solo pacchetti e versione .NET |

Lette anche le sezioni 6 dei documenti 01-11 di questa cartella, per non contraddirle. Percorsi Linux relativi a `.reference/InfoPanel-linux/`.

Dimensione del lavoro: 54.670 righe di `.cs` nei progetti `InfoPanel*` e 12.582 di `.xaml` in `InfoPanel` (conteggio `wc`).

## 2. Cosa fa

**Per chi usa il programma** le librerie non si vedono, ma decidono quattro cose: se i profili appaiono uguali a prima (motore di disegno), se gli overlay stanno al loro posto senza disturbare (finestre), se il pannello LCD viene riconosciuto (USB), se il programma parte con un doppio clic senza installare altro (distribuzione).

**Per chi scrive il codice** il punto è sostituire questi pacchetti .NET:

| Oggi (riga di `InfoPanel.csproj`) | Serve a | In Rust |
|---|---|---|
| WPF (7), WPF-UI (266-268), MahApps (247), gong-wpf-dragdrop (242) | interfaccia | `egui` |
| SkiaSharp 3.119.2 (259), Svg.Skia (260), Topten.RichTextKit (265) | disegno, SVG, testo | `skia-safe` |
| FlyleafLib (232), Flyleaf.FFmpeg (235), Vortice (236-241) | video | processo `ffmpeg` |
| LibUsbDotNet (246), HidSharp (243), System.IO.Ports (263) | dispositivi | `nusb`, `hidapi`, `serialport` |
| `TuringSmartScreenLib`, `LcdDriver.*` (100-111) | pannelli seriali | riscritti (documento 05) |
| BouncyCastle (225) | DES | `des`, `cbc` |
| StreamJsonRpc (227) | plugin | protocollo a mano |
| AspNetCore (221) | server web | `axum` |
| Serilog (252-258), Sentry (251) | log, errori | `tracing`, file locale |
| TaskScheduler (264), Uwp.Notifications (226) | avvio, notifiche | API di Windows |
| LibreHardwareMonitorLib (245) | sensori | resta .NET, nell'aiutante |
| System.Management (262) | WMI | SetupAPI con `windows`, oppure `wmi` 0.18.4 [V] |
| ProtectedData (269) | sessione dell'account | DPAPI con `windows`, solo se si tiene l'account |
| AutoMapper, Hosting, Mvvm, Caching | infrastruttura | non servono |

## 3. Dettaglio tecnico

### 3.0 Compilare per Windows da Linux

**Situazione di questo PC** (controllata, sola lettura): `rustc` 1.94.0 come `stable`, più le toolchain 1.98.1 e 1.99.1; il target `x86_64-pc-windows-msvc` è già in tutte e tre; `cargo-xwin` 0.21.4 (l'ultimo è 0.25.0 del 13/12/2026 [V]) con 1,1 GB di cache; `clang`, `lld-link`, LLVM 23, `cmake`, `makensis` con i suoi stub, `wine` 11.23, SDK .NET 8. **Mancano** `mingw` e `nasm`. È attivo un involucro di `rustc` («freno») che mette in coda le compilazioni pesanti.

| | `windows-msvc` + `cargo-xwin` | `windows-gnu` + mingw |
|---|---|---|
| Già pronto qui | sì | no, manca mingw |
| Binari pronti di Skia | **sì** [V] | **no**: il target non è nell'elenco [V]; Skia andrebbe compilata, 4-8 GB di disco secondo l'autore di `tiny-skia` [V] |
| Stessa forma dei programmi Windows usuali | sì | dipende da mingw [C] |
| Licenza | si accetta quella dell'SDK Microsoft [V] | nessuna |
| Prove | `cargo xwin test` esegue i test con Wine [V] | possibile con Wine [C] |

**Scelta: msvc.** La disponibilità di Skia decide da sola.

Cinque regole da fissare subito:

1. **Versione di Rust.** `egui` 0.38, `sysinfo` 0.40, `slint` 1.19, `parking_lot` 0.13 chiedono 1.95; `parley` 0.14 e `fontique` 0.14 chiedono 1.96 [V]. La `stable` locale (1.94.0) non basta. Mettere `rust-toolchain.toml` con `1.99.1`, già installata: nessuna modifica al resto del PC.
2. **Mai compilare Skia per sbaglio.** `skia-safe` scarica un archivio il cui nome contiene target, feature e `static` se si usa `crt-static` [V]. Se il nome non esiste, compila da sorgente: su questo PC da evitare. La feature `no-compile` trasforma quel caso in un errore immediato («Refusing to full-build skia») [V]: **tenerla sempre accesa**. In alternativa `SKIA_BINARIES_URL=file:///…` usa un archivio locale [V].
3. **Niente `crt-static`.** Tra i binari di Skia 0.159 per Windows nessuno ha `static` nel nome [V]. Quindi l'eseguibile userà il runtime C++ dinamico, e sul PC dell'amico servono `vcruntime140.dll`, `vcruntime140_1.dll`, `msvcp140.dll` [D]. Vanno messe accanto all'eseguibile, o va installato il pacchetto VC++. È il motivo più probabile di un «non parte» alla prima prova.
4. **CRT di xwin abbastanza recente.** Skia pronta è compilata con Visual Studio 2022 o successivo; se la libreria standard scaricata da xwin è più vecchia, il collegamento può fallire su simboli mancanti [C]. Non ho trovato casi documentati con Skia: è la prova numero 1 del §7.1.
5. **Allineare le versioni di `windows`.** La 0.101.0 è del 30/11/2026, ma quasi tutto l'ecosistema è ancora fermo a prima: `eframe`, `hidapi`, `interprocess` usano `windows-sys` 0.61, `sysinfo` e `tauri-winrt-notification` usano `windows` 0.62 [V]. Partire da **`windows` 0.62.2** e **`windows-sys` 0.61.2** evita una copia in più da compilare. `serialport` (0.52) e `global-hotkey` (0.59) ne portano comunque altre [V].

**Cosa si può provare con Wine**

| Cosa | Con Wine |
|---|---|
| Test di logica compilati per Windows | sì, `cargo xwin test` [V] |
| Pipe con nome, memoria condivisa, mutex, registro, avvio di processi | probabilmente sì [C] |
| Host dei plugin .NET 8 | forse, installando il runtime .NET di Windows dentro Wine [C] |
| Overlay a trasparenza per pixel | incerto: nel 2025 il supporto a `UpdateLayeredWindow` era incompleto nel driver Wayland di Wine e in correzione in quello X11 [V]. Usare X11/XWayland e non fidarsi dell'esito |
| Icona di notifica, tasti globali | in parte [C] |
| WinUSB, HID, SCSI, LibreHardwareMonitor, Utilità di pianificazione, elevazione, DPI misto | no, o risultato non significativo [C] |

Queste ultime voci si provano solo dall'amico o in una macchina virtuale Windows.

### 3.1 Interfaccia grafica

Che cosa serve: 9 pagine, 45 file XAML, una pagina USB da 2.506 righe e una impostazioni da 874; albero di elementi con gruppi, alberi dei sensori lunghi, selettore di colore con alfa, tela con trascinamento.

| | `egui`/`eframe` | Slint | `iced` | GTK4 | Tauri |
|---|---|---|---|---|---|
| Versione, data [V] | 0.38.1, 15/12/2026 | 1.19.1, 24/11/2026 | 0.14.0, 07/12/2025 | 0.11.5, 20/09/2026 | 2.13.1, 12/12/2026 |
| Licenza [V] | MIT/Apache-2.0 | GPL-3.0, gratuita o commerciale | MIT | MIT (GTK è LGPL [C]) | MIT/Apache-2.0 |
| Rust minimo [V] | 1.95 | 1.95 | 1.88 | 1.92 | 1.92 |
| Stile | immediato | dichiarativo, linguaggio proprio | a messaggi (Elm) | oggetti | HTML + JS |
| Tela con trascinamento | naturale: si disegna e si legge il mouse nello stesso punto | possibile con `TouchArea` e immagine aggiornata | `canvas` | possibile [C] | `<canvas>`, ma i fotogrammi passano dal ponte [C] |
| Albero | `egui_ltreeview` 0.11, compatibile con 0.38 [V] | assente nella panoramica dei widget [V] | da scrivere o cercare | sì [C] | librerie web |
| Selettore colore con alfa | incluso [C] | assente nella panoramica dei widget [V] | `iced_aw` [C] | sì [C] | sì |
| Compilare per Windows da Linux | solo Rust con `glow` [D] | solo Rust con `femtovg` o software [D] | solo Rust [D] | servono le DLL di GTK [C] | documentato, con riserve [V] |
| Test senza schermo | `egui_kittest` 0.38 [V] | sì [C] | sì, feature `tester` [V] | difficile [C] | nel browser |
| Aspetto | da «strumento tecnico» | più curato, stile Fluent [C] | neutro | da GNOME [C] | libero |
| Rischio | 0.36 ad agosto, 0.37 a ottobre, 0.38 a dicembre: rompe spesso [V] | meno rotture (1.x) | si dichiara sperimentale; 15 mesi tra 0.13 e 0.14 [V] | su Windows pesante | WebView2 e un secondo linguaggio |

GTK4 si esclude anche perché ha tolto `gtk_window_move` e `gtk_window_set_keep_above` [V]. Tauri è un secondo mondo (HTML, JS, webview) per un programma nato per pesare poco.

**Raccomandazione: `egui`.** Motivi concreti per *questo* programma:

- i pannelli di proprietà dell'editor sono molti e dipendono dal tipo di elemento: con `egui` diventano tabelle di campi percorse da una funzione, come propone il documento 10;
- la tela si fa disegnando il profilo con Skia e caricandolo come texture; maniglie e guide si disegnano sopra;
- è tutto Rust e si prova senza schermo;
- non deve gestire gli overlay (§3.2), che sono il suo punto debole.

Configurazione: `default-features = false`, con `glow`, `default_fonts`, `clipboard`, `links`, `accesskit`, `x11`, `wayland`. Dalla 0.34 il predefinito è `wgpu` [V]: funziona meglio dove manca OpenGL, ma compila molto di più [C]. `glow` va provato sul PC dell'amico; se fallisce si cambia feature, non codice. **Bloccare la versione** (`=0.38.1`) e aggiornare quando si decide, non da soli.

`eframe` ridisegna direttamente le finestre nascoste, così il comando «mostra» dall'icona di notifica viene elaborato [V]: è il caso «riduci nell'area di notifica», attivo di fabbrica (`InfoPanel/Models/Settings.cs:37`).

**Alternativa: Slint**, se conta di più l'aspetto. Attenzione: il suo renderer Skia vuole `skia-safe` 0.157 [V], mentre `skia-bindings` dichiara `links = "skia"` [V]: Cargo non accetta due versioni insieme. O si usa Slint con `femtovg`/software, o si allinea tutto a 0.157 (i binari pronti che servono ci sono anche per quella [V]).

### 3.2 Finestre overlay

**Che cosa fa oggi il C#**: finestra senza bordi e trasparente, fuori dalla barra delle applicazioni (`DisplayWindow.xaml:15,22,24`), in primo piano solo se il profilo lo chiede (`:23`), fuori da Alt+Tab con `WS_EX_TOOLWINDOW` e senza aggancio ai bordi (`DisplayWindow.xaml.cs:109,112`). Con la modalità OpenGL la trasparenza è **spenta** (`:250`), altrimenti accesa (`:274`). DPI per monitor v2 (`app.manifest:17`).

**Clic passante**: nel C# non esiste un'opzione. La ricerca di `WS_EX_TRANSPARENT` e `ClickThrough` non trova nulla. C'è solo l'effetto delle finestre a strati: dove l'alfa vale zero il clic passa a ciò che sta sotto [V, Microsoft]. Il clic passante totale sarebbe una funzione nuova.

**Windows — finestra propria con `windows`**

- `CreateWindowExW` con `WS_POPUP`, `WS_EX_LAYERED | WS_EX_TOOLWINDOW` e, se serve, `WS_EX_TOPMOST`; contenuto con `UpdateLayeredWindow`, che accetta alfa per pixel [V];
- Skia disegna in memoria BGRA premoltiplicata, lo stesso formato richiesto [C]: nessuna conversione, nessuna GPU;
- stessa regola dei clic del programma attuale;
- clic passante totale, se lo si vuole: `WS_EX_TRANSPARENT` [V];
- un solo thread con ciclo dei messaggi per tutti gli overlay; lo stesso thread può ospitare `RegisterHotKey`;
- costo: una copia dell'intera superficie a fotogramma. A 15 FPS predefiniti (`Settings.cs:173`) dovrebbe bastare; da misurare con profili 4K.

Perché non `winit` o le finestre di `egui`: hanno trasparenza, livello e clic passante (`with_transparent`, `with_always_on_top`, `with_mouse_passthrough` [V]), ma `set_cursor_hittest` vale per l'intera finestra e non per pixel [V], servirebbe una superficie GPU per overlay, e su Wayland la posizione non si può impostare [V]. Restano l'alternativa rapida per un prototipo.

**Linux**

| Ambiente | Strada | Note |
|---|---|---|
| KDE, sway, Hyprland, COSMIC | `smithay-client-toolkit` 0.21.1, modulo `shell::wlr_layer` [V] | livello `overlay` o `bottom`, posizione con margini da un angolo, regione di input vuota per il clic passante [C] |
| GNOME | XWayland | Mutter non offre layer-shell [V] |
| X11 | `x11rb` 0.14.0 [V] | visual a 32 bit, `_NET_WM_STATE_ABOVE`, regione di input con XFixes [C] |

Il port Linux usa sempre X11, quindi XWayland nelle sessioni Wayland (`src/InfoPanel.App/Views/DisplayWindow.axaml.cs:19`). **Cominciare da `x11rb`** copre tutti gli ambienti con una sola implementazione; layer-shell dopo, dove c'è. `gtk4-layer-shell` 0.9.0 e `iced_layershell` 0.19.1 (il cui repo oggi punta su `iced_exwlshell`) [V] obbligherebbero a portare GTK o iced.

### 3.3 Disegno 2D e testo

| | `skia-safe` | `tiny-skia` + `cosmic-text` | `vello_cpu` + `parley` |
|---|---|---|---|
| Versione, data [V] | 0.159.0, 13/12/2026 | 0.12.0, 02/02/2026 + 0.19.0, 22/04/2026 | 0.5.0 + 0.14.0, 07 e 02/12/2026 |
| Licenza [V] | MIT (Skia: BSD [C]) | BSD-3 + MIT/Apache | Apache/MIT |
| Uguaglianza col programma attuale | **stesso motore** di SkiaSharp | forme quasi uguali; testo diverso | motore diverso |
| Testo | sì, con impaginazione (`textlayout`) | «funzione principale mancante» in `tiny-skia` [V]; lo fa `cosmic-text` | `parley` |
| Riduzione di immagini | mipmap e cubica | niente bilineare con mipmap [V] | da verificare |
| Sfocatura, operazioni sui percorsi | sì | fuori dagli obiettivi [V] | in parte, da verificare |
| Velocità | riferimento | 20-100% più lento di Skia su x86-64 [V] | da misurare |
| Compilazione | scarica 16-24 MB, poi solo Rust e collegamento | leggerissima: < 5 s [V] | leggera [C] |

`fontdue` 0.9.5 [V] disegna glifi ma non impagina testo [C]: non basta. `vello` 0.12.1 (GPU) non serve: i pannelli vogliono i byte in memoria. `femtovg` richiede la GPU.

**Raccomandazione: `skia-safe`.** I profili esistenti devono apparire uguali, e il C# usa Skia ovunque: gradienti, `SKCubicResampler.Mitchell` (`InfoPanel/Models/LockedImage.cs:682,729`), filtro lineare con mipmap (`InfoPanel/Drawing/SkiaGraphics.cs:55`). La differenza resta tra Skia 119 e 159.

**Le due combinazioni di feature utilizzabili.** Non sono libere: deve esistere l'archivio con quel nome esatto, su Windows **e** su Linux. Verificate entrambe per 0.159.0 e 0.157.0 [V]:

| | Feature Cargo (oltre alle predefinite `binary-cache`, `embed-icudtl`, `pdf`, `jpeg`) | Peso Win / Linux | Contiene |
|---|---|---|---|
| **A, piena** | `ganesh`, `vulkan`, `svg`, `textlayout`, `webp` | 22 / 18 MB | anche SVG e WebP |
| **B, minima** | `textlayout` | 18 / 16 MB | JPEG, PNG, GIF, ICO, BMP |

Consiglio la **A**, usata solo su CPU: `SKCodec` è ciò che oggi apre tutte le immagini, animazioni comprese (`LockedImage.cs:290`), e così la sequenza dei fotogrammi resta quella. Vulkan è incluso solo perché l'archivio esiste in quella forma. Combinazioni apparentemente ragionevoli, come `gl` + `webp` su Windows, **non** hanno binari.

```toml
skia-safe = { version = "=0.159.0", features = ["ganesh", "vulkan", "svg", "textlayout", "webp", "no-compile"] }
```

Tre conseguenze:

- **Testo per piattaforma.** Su Windows Skia usa DirectWrite, su Linux FreeType [V]: lo stesso profilo non sarà identico al pixel tra i due sistemi. La feature `freetype-alongside-native` li uniforma, ma obbliga a compilare Skia [V]. Su Windows il confronto giusto è col programma originale.
- **Thread.** Gli oggetti di Skia non passano tra thread se non con `Sendable`, e solo con un unico riferimento [V]. Regola: un thread di disegno possiede le sue superfici e i suoi font; fuori escono solo byte.
- **RichTextKit** (altezza di riga, puntini, font di riserva) non è `skparagraph`: vedi documento 03, §6.5.

### 3.4 Immagini e JPEG

| Formato | Raccomandato | Alternativa [V] |
|---|---|---|
| PNG, JPEG, WebP, GIF, ICO, BMP, anche animati | codec di Skia (combinazione A) | `image` 0.25.10 con `default-features = false` e solo `png`, `jpeg`, `webp`, `gif`, `ico`, `bmp`: di fabbrica porta anche AVIF e EXR |
| SVG | `svg::Dom` di Skia | `resvg` 0.51.0, puro Rust, usa `tiny-skia`: probabilmente più completo [C]. Il C# usa Svg.Skia (`LockedImage.cs:277`), diverso da entrambi |
| Ridimensionamento | Skia, stesso Mitchell | `fast_image_resize` 6.2.0, `pic-scale` 0.7.18 |
| JPEG per i pannelli | codificatore di Skia, lo stesso del C# (`TuringPanelUsbDeviceTask.cs:52`, `LianLiPanelDeviceTask.cs:56`) | vedi sotto |

**Velocità del JPEG.** Il port Linux usa libturbojpeg perché la misura «circa 7 volte più veloce» del codificatore di Skia, tenendo Skia come ripiego (`src/InfoPanel.Rendering/Imaging/JpegEncoder.cs:11-13`). Quindi: un trait `JpegEncoder`, prima implementazione con Skia (compatibilità), e misura. Se serve velocità:

- `turbojpeg` 1.6.0: compila il C con `cmake`; per il codice veloce vuole `nasm` [V], che **qui manca**; licenza Unlicense o MIT;
- `jpeg-encoder` 0.7.1: puro Rust, sottocampionamento selezionabile, AVX2 facoltativo [V]; licenza `(MIT o Apache) AND IJG`, compatibile con la GPL [V]. È la prova più facile;
- `mozjpeg` 0.10.13: ultimo rilascio febbraio 2025 [V], più lento per scelta [C]: escluso.

### 3.5 Video di sfondo

Oggi: Flyleaf nel processo, con volume regolabile e partenza muta (`LockedImage.cs:87-103,197`), più 145 MB di librerie FFmpeg 8 e un `ffmpeg.exe` da 612 KB che dipende da quelle DLL. **`ffprobe.exe` non c'è**.

| | Processo `ffmpeg` | Media Foundation (`windows`) | `ffmpeg-next` 9.1.0 |
|---|---|---|---|
| Compilazione | nulla | solo Rust | intestazioni e librerie FFmpeg per Windows |
| Formati e RTSP | tutti | quelli di Windows; RTSP da verificare | tutti |
| Peso distribuito | quello di oggi | zero | quello di oggi |
| Se si blocca | si uccide il processo | si blocca il programma | si blocca il programma |
| Linux | stesso codice | no | stesso codice |
| Audio | secondo processo o altra libreria | incluso | da scrivere |
| Licenza | la build decide LGPL o GPL [C] | sistema | WTFPL [V], compatibile [V] |

**Raccomandazione: processo**, come il port Linux: `-f rawvideo -pix_fmt rgba pipe:1` (`FfmpegVideoDecoder.cs:248`), 5 secondi senza fotogrammi = bloccato (`:34`), 2 secondi prima di riprovare (`:39`), accelerazione hardware spenta di fabbrica perché un driver si è bloccato (`:52-54`). Basta `std::process`; `ffmpeg-sidecar` 2.7.1 [V] aggiunge comodità non necessarie. Il port Linux vuole anche `ffprobe` (`:27-28`): su Windows va aggiunto al pacchetto, o si leggono dimensioni e ritmo da stderr. L'audio si rimanda e si dichiara. Il video è l'ultima parte da scrivere.

### 3.6 USB, HID, seriale, SCSI

| Bisogno | Raccomandato [V] | Da sapere |
|---|---|---|
| Bulk | `nusb` 0.2.10 (22/12/2026), MIT/Apache, puro Rust | `transfer_blocking` con scadenza (esito `Cancelled`), `clear_halt`, chiusura con pacchetto vuoto tramite `EndpointWrite::submit_end` |
| HID | `hidapi` 2.6.7, `default-features = false`, feature `windows-native` (parla con `windows-sys`, senza C [D]); su Linux `linux-native-basic-udev` | primo byte scritto = numero del rapporto, 0 se non numerati; in lettura il numero compare **solo** se i rapporti sono numerati |
| Seriale | `serialport` 4.10.1, `default-features = false` su Linux per non volere `libudev` | licenza MPL-2.0; il progetto cerca manutentori, «soprattutto per Windows» |
| SCSI Windows | `windows`: `DeviceIoControl` con `IOCTL_SCSI_PASS_THROUGH_DIRECT` 0x4D014 (`ScsiPanelDevice.cs:36`) | struttura da 88 byte (`:96-109`); richiede di aprire il disco in lettura e scrittura, quindi privilegi [C] |
| SCSI Linux | `rustix` 1.1.7 o `libc`: `SG_IO` 0x2285 (`SgIoScsiTransport.cs:70`) | regole udev |

**Il rischio più serio: il driver installato sul PC dell'amico.** `nusb` su Windows usa WinUSB e l'interfaccia deve essere associata a quel driver [V]. LibUsbDotNet sa parlare anche con altri driver, come libusb-win32 [C]. Se un pannello dell'amico ha un driver diverso, il C# funziona e il Rust no. Prima di scrivere il primo driver: chiedergli il nome del driver in Gestione dispositivi. Piano B: `rusb` 0.9.4, che passa da libusb (più driver [C]) ma ha l'ultimo rilascio ad aprile 2024 [V] e porta una libreria C.

Limiti di `nusb` su Windows [V]: niente `reset()` del dispositivo, niente `set_configuration`. Il C# chiama `SetConfiguration(1)` solo se il dispositivo è un `IUsbDevice` (`BeadaPanelHelper.cs:54-57`), quindi non è essenziale con WinUSB [D]. `_writer.Reset()` dell'MS9132 (`JonsboMs9132Device.cs:412`) diventa annullamento più `clear_halt`. Per i dispositivi composti l'elenco interfacce esiste solo col driver `usbccgp` [V]: da provare con l'MS9132 (interfaccia 3, `:195`).

`UsbPortInfo` di `serialport` ha solo VID, PID, seriale, produttore, prodotto [V]: il `PNPDeviceID` completo si prende con SetupAPI. Il pannello JL vuole 2.000.000 baud (`JlSerialDevice.cs:35`).

`async-hid` 0.5.3 [V] è l'alternativa per HID; non serve, i pannelli lavorano meglio con thread dedicati (documenti 05-07).

### 3.7 Pipe, memoria condivisa, JSON-RPC

- **Pipe con nome**: `tokio` 1.55.0 [V], `net::windows::named_pipe` [C]. Il programma è il **server** (`PluginHostConnection.cs:69`), l'host si collega entro 30 s (`:116`). `interprocess` 2.4.11 [V] è l'alternativa sincrona; `named_pipe` è fermo al 2019 [V], escluso.
- **Avvio dell'host**: la riga di comando del C# contiene `--plugin-host` (`:82`), da togliere con l'host separato (documento 08, §6.2).
- **Memoria condivisa**: `OpenFileMappingW` e `MapViewOfFile` da `windows`. Nomi creati dall'host: `InfoPanel.Image.{pid}.{plugin}.{immagine}` (`HostService.cs:115`). HWiNFO: `HWHash.cs:259`. Nessun crate generico.
- **JSON-RPC**: scritto a mano, 150-300 righe. `jsonrpsee` 0.26.2 è pensato per HTTP e WebSocket [C]; `lsp-server` 0.10.0 legge proprio messaggi con `Content-Length` ma è legato ai tipi di LSP [C]. Il protocollo del C# usa il costruttore predefinito di StreamJsonRpc (`:131`, `InfoPanel.Plugins.Host/Program.cs:41`): che l'intestazione sia `Content-Length` è conoscenza esterna, da confermare **registrando una sessione vera**. Si può fare su Linux: l'SDK .NET 8 è installato e il port Linux ha lo stesso codice.

### 3.8 XML

`quick-xml` 0.43.0 (20/12/2026), MIT [V], **solo a eventi**:

- la documentazione dice che gli enum con etichetta interna «non sono supportati» da serde e propone una macro di aggiramento [V]. `xsi:type`, cioè la forma dei `DisplayItem`, è esattamente quel caso;
- serve scrivere nell'ordine del C#, con BOM e `xsi:nil`, e conservare gli elementi sconosciuti (documenti 01 e 02).

Alternativa: `roxmltree` 0.21.3 [V] per leggere un albero in sola lettura e `quick-xml` per scrivere. È più comodo da leggere e permette di ricopiare gli elementi sconosciuti dal testo originale. `serde-xml-rs` 0.8.2 e `xmltree` 0.12.0 [V] non danno vantaggi.

### 3.9 Server HTTP

Tre percorsi (`/`, `/{id}`, `/{id}/image` in PNG: `WebServerTask.cs:42,284,293,301`), porta predefinita 80 (`Settings.cs:167`).

`axum` 0.8.9 [V] con `default-features = false`, `http1`, `tokio`: `tokio` c'è già per le pipe. Il disegno va in `spawn_blocking`. `tiny_http` 0.12.0 è adatto e semplice, ma l'ultimo rilascio è dell'ottobre 2022 [V]; nessun avviso di sicurezza noto oggi [V]. Scelta giusta solo se si rinuncia a `tokio`.

### 3.10 Integrazione col sistema

| Bisogno | Windows | Linux |
|---|---|---|
| Icona di notifica | `tray-icon` 0.29.0 [V]; vuole un ciclo dei messaggi nello stesso thread [V] | `tray-icon` con feature `ksni` e senza le predefinite, che portano GTK3 [V] |
| Tasti globali | `RegisterHotKey` diretto con `MOD_NOREPEAT`, come oggi (`GlobalHotkeyService.cs:150-153`) | X11: `x11rb`; Wayland: portale GlobalShortcuts con `ashpd` 0.14.3 [V] |
| Istanza singola | mutex con nome da `windows` | blocco su file |
| Avvio automatico | Utilità di pianificazione: ritardo e `RunLevel.Highest` (`ConfigModel.cs:392-394`), via COM da `windows` o `schtasks /XML` | `~/.config/autostart` |
| Notifiche | `tauri-winrt-notification` 0.9.0 [V] | `notify-rust` 4.19.1 [V] |
| Scelta file | `rfd` 0.18.0 [V] | idem |
| Apri collegamento | `open` 5.4.5 [V] | idem |

Perché non `global-hotkey` 0.11.0: su Linux funziona solo con X11 [V], e su Windows ha tipi di tasto propri mentre i file contengono nomi WPF da tradurre in codici virtuali. Sono poche righe dirette. Perché non `auto-launch` 0.6.1: usa la chiave `Run` del registro [C], che non avvia un programma con `requireAdministrator` (`app.manifest:10`) senza chiedere conferma [C]. `planif` 1.0.0 è fermo al 2023, `single-instance` 0.3.3 al 2021 [V]. Le notifiche di un programma non installato possono non comparire se manca l'identificativo in un collegamento del menu Start [C]: ripiego con l'avviso dell'icona (`Shell_NotifyIconW`).

Nome dell'attività e dell'installazione **diversi** da `InfoPanel` (`ConfigModel.cs:401`, `setup.iss:14`), per non pestare l'originale.

### 3.11 Log, errori, aggiornamenti, installazione

- **Log**: `tracing` 0.1.45, `tracing-subscriber` 0.3.24, `tracing-appender` 0.2.6 [V]. Oggi il programma ruota per giorno **e** per dimensione e conserva 7 file (`InfoPanel/App.xaml.cs:102-107`), l'host dei plugin ne conserva 3 (`InfoPanel/Program.cs:65`). `tracing-appender` non ruota per dimensione: serve uno scrittore proprio (documento 11).
- **Errori**: gancio di `panic` che scrive un file locale. `sentry` 0.49.6 [V] esiste, ma il DSN nel codice (`App.xaml.cs:190`) è **dell'autore originale** e con `SendDefaultPii = true` (`:195`): non va usato. Gli arresti dentro librerie C (Skia) non passano dal gancio: se capitano, `crash-handler` 0.8.1 e `minidumper` 0.11.0 [V].
- **Aggiornamenti**: controllo su GitHub Releases del nostro repo, avviso e collegamento. `ureq` 3.6.0 [V] basta. Per dopo: `self_update` 1.4.0 (sostituisce l'eseguibile, ma noi abbiamo una cartella intera [D]) o Velopack.
- **Installazione**:

| | Pro | Contro |
|---|---|---|
| **Zip portatile** | subito, nessuno strumento | niente menu Start |
| **NSIS** | `makensis` è già qui e gira su Linux; Tauri documenta la stessa strada [V] | script da scrivere |
| Inno Setup | `setup.iss` esiste già (118 righe) | il compilatore è per Windows: Wine o CI [C] |
| Velopack 1.2.161 [V] | crea pacchetti Windows da Linux, aggiornamenti differenziali [V] | `vpk` richiede .NET [C]; di fabbrica installa in `%LocalAppData%`; per Programmi serve l'MSI [V] |
| `cargo-packager` 0.11.8 [V] | NSIS da configurazione | ultimo rilascio novembre 2025 [V]; poco adatto a una cartella con host .NET e plugin [D] |
| `cargo-wix` 0.3.9 | — | ultimo rilascio marzo 2025 [V]; WiX è per Windows [C] |

Ordine: zip per le prove con l'amico, NSIS alla prima versione vera. Senza firma Windows mostrerà l'avviso SmartScreen [C].

- **Manifesto e icona**: `embed-manifest` 1.5.1 e `winresource` 0.1.34 [V]. Con `cargo-xwin` serve `llvm-rc`, presente con LLVM [C].
- **.NET 8 è fuori supporto dal 10/11/2026**; .NET 10 è coperto fino a novembre 2028 [V]. L'host è `net8.0` (`InfoPanel.Plugins.Host.csproj:5`). Per i due processi .NET conviene pubblicare con il runtime incluso, meglio su .NET 10 se i plugin lo reggono.

### 3.12 Cifratura

`des` 0.9.0 + `cbc` 0.2.1, entrambi su `cipher` 0.5 [V], quindi compatibili tra loro. MIT/Apache. Attenzione al riempimento, diverso nei due usi: vedi documenti 05 (Turing, nessuno) e 07 (Lian Li, PKCS7). `crc32fast` 1.5.6 [V] per i CRC.

DES qui non protegge nulla: è il formato richiesto dal pannello. I controlli di sicurezza automatici lo segnaleranno; va documentato come eccezione.

### 3.13 Sensori

- **Windows**: HWiNFO con `windows`; LHM nell'aiutante .NET (documento 04).
- **Linux**: `hwmon` letto direttamente da `/sys/class/hwmon`. Sono file di testo, e il port Linux ha regole proprie per gli identificatori (`HwmonIdentity.cs`, 200 righe) che nessun crate riproduce. `libmedium` 0.13.4 è fermo ad agosto 2025 [V].
- `nvml-wrapper` 0.13.0 [V]: carica la libreria NVIDIA a tempo di esecuzione [C]. Il port Linux usa anche funzioni NvAPI (`NvApi.cs`, 340 righe), non coperte.
- `sysinfo` 0.40.5 [V]: utile per l'elenco dei processi; per i sensori darebbe nomi diversi da quelli nei profili [D].

### 3.14 Licenze e avvisi di sicurezza

Il programma è GPL-3.0. Controllo su 161 crate, solo alla versione indicata:

- MIT, BSD, Zlib, ISC, Unlicense: nessun problema. Apache-2.0 è compatibile con la GPL **versione 3** [V]; vale per `winit` e `glutin`, che sono solo Apache. IJG e WTFPL compatibili [V]. MPL-2.0 (`serialport`) compatibile [C].
- Da evitare: `dssim-core`, AGPL-3.0 [V] (confronto immagini). Per i test basta `image-compare` 0.5.0, MIT [V].
- **OSV/RustSec** [V]: due segnalazioni, entrambe «non più mantenuto»: `chrono` (RUSTSEC-2026-0543; al suo posto `jiff` 1.1.1 o `time`) e `rustybuzz` (RUSTSEC-2026-0206; al suo posto `harfrust`). I documenti 01, 02 e 03 citano ancora questi due nomi: usare `jiff` e, se serve, `harfrust`.
- Le dipendenze **indirette** non sono state controllate: `cargo audit` (già installato) e `cargo-deny` 0.22.3 [V] in CI dal primo giorno.

## 4. Inventario delle funzioni

Qui le «funzioni» sono i bisogni tecnici, con la libreria scelta.

| ID | Funzione | Visibile | Sorgente | Legata a Windows |
|---|---|---|---|---|
| 12-01 | Finestra principale a pagine | sì | `InfoPanel/InfoPanel.csproj:7,266` | sì, WPF → `egui` |
| 12-02 | Tela dell'editor con trascinamento | sì | `Views/Pages/DesignPage.xaml` (525 righe) | sì, WPF → `egui` + texture Skia |
| 12-03 | Alberi di elementi e sensori | sì | `Views/Components/DisplayItems.xaml` (486 righe) | sì, WPF → `egui_ltreeview` |
| 12-04 | Overlay senza bordi trasparente | sì | `Views/DisplayWindow.xaml:15,24` | sì → `windows` |
| 12-05 | Overlay in primo piano a scelta | sì | `Views/DisplayWindow.xaml:23` | sì → `WS_EX_TOPMOST` |
| 12-06 | Overlay fuori da barra e Alt+Tab | sì | `Views/DisplayWindow.xaml:22`, `DisplayWindow.xaml.cs:109` | sì → `WS_EX_TOOLWINDOW` |
| 12-07 | Clic che passa nelle zone trasparenti | sì | `DisplayWindow.xaml.cs:274` | sì → finestra a strati |
| 12-08 | Più monitor e DPI misti | sì | `Resources/app.manifest:17`, `Utils/ScreenHelper.cs:108` | sì → `windows` |
| 12-09 | Modalità OpenGL dell'overlay | sì | `DisplayWindow.xaml.cs:248-262` | sì; proposta: solo CPU |
| 12-10 | Disegno 2D su CPU | sì | `InfoPanel.csproj:259` | no → `skia-safe` |
| 12-11 | Impaginazione del testo | sì | `InfoPanel.csproj:265` | no → `skia-safe` |
| 12-12 | Font di sistema | sì | `InfoPanel.csproj:259` | in parte, DirectWrite |
| 12-13 | Ridimensionamento cubico | sì | `Models/LockedImage.cs:682,729` | no → `skia-safe` |
| 12-14 | Immagini fisse e animate | sì | `Models/LockedImage.cs:290` | no → codec di Skia |
| 12-15 | SVG | sì | `Models/LockedImage.cs:277` | no → Skia o `resvg` |
| 12-16 | JPEG per i pannelli | no | `Services/TuringPanelUsbDeviceTask.cs:52` | no → Skia, poi `jpeg-encoder` |
| 12-17 | Video di sfondo | sì | `Models/LockedImage.cs:175` | sì, Direct3D → processo `ffmpeg` |
| 12-18 | Volume del video | sì | `Models/LockedImage.cs:87-103` | sì; rimandato |
| 12-19 | USB bulk | no | `BeadaPanel/BeadaPanelHelper.cs:54-65` | driver WinUSB → `nusb` |
| 12-20 | HID | no | `InfoPanel.csproj:243` | no → `hidapi` |
| 12-21 | Porta seriale | no | `JlPanel/JlSerialDevice.cs:35,71` | no → `serialport` |
| 12-22 | Identità PnP dei dispositivi | no | `InfoPanel.csproj:262` | sì, WMI → SetupAPI |
| 12-23 | SCSI pass-through | no | `ThermalrightPanel/ScsiPanelDevice.cs:36,403` | sì → `windows` |
| 12-24 | Cifratura DES-CBC | no | `TuringPanel/TuringDevice.cs:73` | no → `des`, `cbc` |
| 12-25 | Pipe con nome verso i plugin | no | `Monitors/PluginHostConnection.cs:69` | sì → `tokio` |
| 12-26 | JSON-RPC | no | `Monitors/PluginHostConnection.cs:131` | no → a mano |
| 12-27 | Processi figli legati alla vita del programma | no | `Utils/JobObject.cs:278-301` | sì → Job Object con `windows` |
| 12-28 | Memoria condivisa dei plugin | sì | `Monitors/PluginProxies/ProxyPluginImage.cs:43` | sì → `windows` |
| 12-29 | Memoria condivisa di HWiNFO | sì | `HWHash/HWHash.cs:259` | sì → `windows` |
| 12-30 | Lettura e scrittura XML | no | `Models/ConfigModel.cs` (documento 02) | no → `quick-xml` |
| 12-31 | Server web | sì | `Services/WebServerTask.cs:42,284,293` | no → `axum` |
| 12-32 | Icona di notifica con menu | sì | `Views/Windows/MainWindow.xaml:166` | sì → `tray-icon` |
| 12-33 | Tasti globali | sì | `Services/GlobalHotkeyService.cs:25,153` | sì → `RegisterHotKey` |
| 12-34 | Istanza singola | sì | `WpfSingleInstance.cs:32`, `App.xaml.cs:265-280` | sì → mutex |
| 12-35 | Avvio automatico con ritardo | sì | `Models/ConfigModel.cs:392-401` | sì → Utilità di pianificazione |
| 12-36 | Notifica di aggiornamento | sì | `Services/UpdateChecker.cs:106` | sì → `tauri-winrt-notification` |
| 12-37 | Controllo versioni | sì | `Services/UpdateChecker.cs:46` | no → `ureq`, `semver` |
| 12-38 | Log su file con rotazione | sì | `App.xaml.cs:102-107` | no → `tracing` |
| 12-39 | Segnalazione errori | no | `App.xaml.cs:188-199` | no → file locale |
| 12-40 | Privilegi di amministratore | sì | `Resources/app.manifest:10` | sì → `embed-manifest` |
| 12-41 | Installazione | sì | `InnoSetup/setup.iss` | sì → zip, poi NSIS |
| 12-42 | Segreti dell'account | no | `Services/AuthService.cs:32,73` | sì, DPAPI; fuori dalla prima versione |
| 12-43 | Installazione di PawnIO | sì | `InfoPanel.csproj:325` | sì; file separato |
| 12-44 | Sensori LibreHardwareMonitor | sì | `InfoPanel.csproj:97,245` | sì → aiutante .NET |

## 5. Cosa cambia nel port Linux

| Tema | Windows (C#) | Port Linux (C#) | Rust |
|---|---|---|---|
| Interfaccia | WPF | Avalonia 12.1 (`InfoPanel.App.csproj:31`) | `egui` su entrambi |
| Overlay | finestra a strati | X11, anche sotto Wayland (`DisplayWindow.axaml.cs:19`) | trait con tre implementazioni |
| Video | Flyleaf, Direct3D | processo `ffmpeg` di sistema | processo su entrambi |
| JPEG | Skia | libturbojpeg caricata a runtime, Skia di riserva | trait |
| USB | LibUsbDotNet | LibUsbDotNet | `nusb` |
| SCSI | `DeviceIoControl` | `SG_IO` | due file, stesso trait |
| Tasti | `RegisterHotKey` | `XGrabKey`; sotto Wayland valgono solo con una finestra X11 attiva (`X11GlobalHotkeyService.cs:13-14`) | in più il portale |
| Avvio | Utilità di pianificazione | file `.desktop` (`XdgAutostartService.cs:5`) | trait |
| Pacchetti | Inno Setup | deb, rpm, AUR, script (`packaging/`, `aur/`) | riusabili quasi com'è |
| Permessi | amministratore | regole udev (83 righe) | riusare lo stesso file |

Lezione utile: il port separa interfacce (`InfoPanel.Platform`) e implementazione (`InfoPanel.Platform.Linux`), e un progetto per famiglia di pannelli. Il workspace qui sotto segue lo stesso taglio.

## 6. Indicazioni per il Rust

### 6.1 Workspace proposto

```
infopanel-rs/
  Cargo.toml  rust-toolchain.toml  deny.toml
  crates/
    ip-dotnet/     numeri, date e arrotondamenti come .NET
    ip-model/      elementi, profili, impostazioni, XML
    ip-store/      file, copie, migrazioni, import/export
    ip-frame/      fotogramma in memoria, RGB565, settori, trait JpegEncoder
    ip-sensors/    HWiNFO, protocollo dell'aiutante, storia; poi Linux
    ip-plugins/    pipe, JSON-RPC, processi, memoria condivisa
    ip-render/     disegno con Skia, immagini, SVG
    ip-video/      processo ffmpeg
    ip-transport/  bulk, HID, seriale, SCSI, versioni finte
    ip-panels/     protocolli e driver, una feature per famiglia
    ip-platform/   monitor, tasti, avvio, notifiche, istanza singola
    ip-overlay/    finestre overlay
    ip-editor/     logica dell'editor senza interfaccia
    ip-web/        server HTTP
    ip-ui/         pagine egui
    ip-app/        eseguibile `infopanel-rs`
  dotnet/InfoPanel.Sensors.Libre/   aiutante LHM (C#)
  packaging/windows/                zip e NSIS
  spikes/                           prove usa e getta, fuori dal workspace
```

| Crate | Dipende da | Librerie pesanti | Provabile su Linux senza Wine |
|---|---|---|---|
| `ip-dotnet` | — | nessuna | tutto |
| `ip-model` | `ip-dotnet` | `quick-xml`, `uuid` | tutto |
| `ip-store` | `ip-model` | `zip`, `arc-swap` | tutto |
| `ip-frame` | — | nessuna | tutto |
| `ip-sensors` | `ip-dotnet`, `ip-model` | `windows`, `serde_json` | analisi dei byte e protocollo |
| `ip-plugins` | `ip-sensors` | `tokio`, `windows` | protocollo, con flussi finti |
| `ip-render` | `ip-model`, `ip-sensors`, `ip-frame` | **`skia-safe`** | tutto |
| `ip-video` | `ip-frame` | nessuna | tutto, con `ffmpeg` |
| `ip-transport` | — | `nusb`, `hidapi`, `serialport` | le versioni finte |
| `ip-panels` | `ip-transport`, `ip-frame`, `ip-model` | `des`, `cbc` | tutti i byte |
| `ip-platform` | `ip-model` | `windows`, `tray-icon` | le parti pure |
| `ip-overlay` | `ip-frame`, `ip-platform` | `windows`; poi `x11rb` | scelta del monitor |
| `ip-editor` | `ip-model`, `ip-store` | nessuna | tutto |
| `ip-web` | `ip-frame` | `axum` | tutto |
| `ip-ui` | `ip-editor`, `ip-store`, `ip-platform`, `ip-plugins` | **`eframe`** | con `egui_kittest` |
| `ip-app` | tutti | — | avvio senza schermo |

Le regole che tengono bassa la RAM:

1. **Skia sta in un crate solo, `egui` in un altro.** I pannelli ricevono `ip-frame`, non tipi di Skia: chi lavora sui driver non compila né l'uno né l'altro.
2. `ip-ui` non dipende da `ip-render`: la tela riceve un `Frame` già pronto. L'unione avviene in `ip-app`.
3. Lavorare con `cargo test -p <crate>`, mai con `--workspace` di abitudine.
4. In sviluppo `debug = "line-tables-only"`; niente LTO pieno nei rilasci fatti su questo PC, eventualmente in CI [C]. Il collegamento finale di `ip-app` è probabilmente il punto di massimo consumo [C]: misurarlo.
5. Dipendenze dichiarate una volta in `[workspace.dependencies]`, con feature minime. Le librerie da interfaccia e da disegno bloccate con `=`.
6. Codice per sistema dietro `cfg(windows)` e `cfg(target_os = "linux")` nel singolo crate, mai sparso.

### 6.2 Versioni di partenza

Tutte controllate oggi su crates.io [V].

```toml
[workspace.dependencies]
quick-xml = "0.43"
uuid = { version = "1.30", features = ["v4"] }
zip = { version = "9.10", default-features = false, features = ["deflate"] }
arc-swap = "1.9"
thiserror = "2.0"
jiff = "1.1"
serde = { version = "1", features = ["derive"] }          # versione da verificare
serde_json = "1.0"
tokio = { version = "1.55", default-features = false }    # feature per crate
axum = { version = "0.8", default-features = false, features = ["http1", "tokio"] }
skia-safe = { version = "=0.159.0", features = ["ganesh", "vulkan", "svg", "textlayout", "webp", "no-compile"] }
eframe = { version = "=0.38.1", default-features = false, features = ["glow", "default_fonts", "clipboard", "links", "accesskit", "x11", "wayland"] }
egui_ltreeview = "=0.11.0"
nusb = "0.2.10"
hidapi = { version = "2.6.7", default-features = false }   # windows-native / linux-native-basic-udev
serialport = { version = "4.10", default-features = false }
des = "0.9"
cbc = "0.2"
crc32fast = "1.5"
tray-icon = { version = "0.29", default-features = false } # ksni su Linux
rfd = "0.18"
ureq = "3.6"
semver = "1.0"
tracing = "0.1"
tracing-subscriber = "0.3"
windows = "0.62.2"
```

### 6.3 Ordine di costruzione

| Passo | Crate | Perché ora |
|---|---|---|
| 0 | `spikes/` | chiude i dubbi che possono cambiare le scelte (§7.1) |
| 1 | `ip-dotnet`, `ip-model`, `ip-store` | tutto dipende da qui; leggeri; dati di prova già presenti |
| 2 | `ip-frame`, `ip-render` | si vede un profilo in un PNG |
| 3 | `ip-platform` (monitor), `ip-overlay`, `ip-app` minimo | **prima consegna all'amico**: un suo profilo sul desktop |
| 4 | `ip-sensors` + aiutante .NET | valori veri |
| 5 | `ip-transport`, `ip-panels` | prima la famiglia che l'amico possiede |
| 6 | `ip-plugins` | |
| 7 | `ip-editor`, `ip-ui` | la parte più grossa, su basi già provate |
| 8 | `ip-web`, resto di `ip-platform`, aggiornamenti, NSIS | |
| 9 | `ip-video` | |
| 10 | Linux: `x11rb`, `hwmon`, udev, layer-shell | |

I passi 4, 5 e 6 non dipendono tra loro e possono andare in parallelo.

### 6.4 Stima

Proprie di questa zona, non contate altrove: prove iniziali 500 (da buttare), tipi di `ip-frame` 150, collegamento dei crate e canali in `ip-app` 500, strumenti per le immagini di confronto 250. **Circa 1.400 righe**, più circa 150 di script di pacchetto.

Somma grezza delle stime dei documenti 01-11 per la fase Windows: circa **46.000 righe di codice e 12.000 di test**. Contiene doppioni: XML e annulla/ripeti in 01, 02 e 10; pagina plugin in 08 e 09; piattaforma in 09, 10 e 11; formati .NET in 01, 03 e 04. Il totale vero sarà più basso.

### 6.5 Trappole

1. Aggiungere una feature a `skia-safe` cambia il nome dell'archivio: con `no-compile` la compilazione si ferma, senza parte la compilazione di Skia.
2. `cargo update` può portare insieme due `skia-bindings`: errore per via di `links`. Vale con Slint.
3. `tray-icon` e `RegisterHotKey` funzionano solo su un thread con ciclo dei messaggi: decidere quale prima di scrivere `ip-platform`.
4. `hidapi` in lettura non mette il numero di rapporto se i rapporti non sono numerati, mentre HidSharp lo mette (documento 06): tutte le posizioni si spostano di uno.
5. `serialport` di fabbrica su Linux vuole `libudev`.
6. `image` di fabbrica compila AVIF, EXR e altri: spegnere le predefinite.
7. Non usare `panic = "abort"` se si vuole che un errore in un driver non chiuda tutto.

## 7. Come provarlo senza hardware

### 7.1 Prove iniziali, prima di ogni altra riga

Ognuna è un programma di 50-150 righe. L'ordine è quello del rischio.

| # | Prova | Riesce se | Se fallisce |
|---|---|---|---|
| S1 | `skia-safe` con le feature A, compilata con `cargo-xwin`, scrive un PNG con testo; eseguita con Wine | nessuna compilazione di Skia; PNG corretto; annotati RAM massima, tempo e peso dell'eseguibile | aggiornare `cargo-xwin` o CRT; poi combinazione B; poi CI su Windows |
| S2 | Lo stesso eseguibile sul PC dell'amico | parte con un doppio clic | aggiungere le DLL di VC++ |
| S3 | Overlay con `UpdateLayeredWindow`: cerchio sfumato, clic nel vuoto | trasparenza giusta, il clic passa, resta sopra | DirectComposition |
| S4 | `eframe` con `glow`: una pagina di proprietà, un albero da 2.000 voci, una tela da 1920×480 aggiornata a 30 FPS | fluida, si apre dall'amico | feature `wgpu`; poi la stessa prova con Slint |
| S5 | `nusb` e `hidapi` elencano i dispositivi dell'amico: VID, PID, driver, interfacce | si vede il driver di ogni pannello | `rusb` per i driver non WinUSB |
| S6 | Registrazione dei byte tra C# e host dei plugin | intestazioni e nomi confermati | correggere il documento 08 |
| S7 | JPEG da 1920×480: Skia contro `jpeg-encoder` | tempo per fotogramma noto | scegliere il codificatore |

S1, S6 e S7 si fanno tutte su questo PC.

### 7.2 Strumenti di test

- `insta` 1.49 per i byte dei protocolli, `proptest` 1.12 per i lettori (XML, memoria di HWiNFO, intestazioni), `image-compare` 0.5 per le immagini, `egui_kittest` 0.38 per l'interfaccia, `wiremock` 0.6.5 per le chiamate di rete [V].
- Immagini di riferimento prodotte dal programma C#: su Windows dall'amico; su Linux dal port, sapendo che i font non coincidono.
- Dati già presenti: `tests/InfoPanel.Core.Tests/TestData/{displayitems,profiles,settings}.xml` del port Linux; i test sui byte in `tests/InfoPanel.App.Tests` (`ValkyrieV360Tests.cs`, `ValkyrieMc360Tests.cs`, `TuringSerialPortTests.cs`), quelli degli argomenti di ffmpeg (`VideoDecoderTests.cs`) e i sensori finti (`FakeSysfs.cs`, `FakeNvmlApi.cs`).

### 7.3 Casi limite legati alle librerie

- PC senza OpenGL recente o in desktop remoto: `glow` non parte. Serve un messaggio chiaro, e gli overlay devono andare comunque.
- Nessuna rete durante la compilazione: `SKIA_BINARIES_URL` verso un file locale.
- Due pannelli uguali collegati insieme; pannello già aperto dal programma del produttore.
- Porta 80 occupata; pipe già esistente; host dei plugin che non parte perché manca .NET.

## 8. Dubbi e punti non chiari

1. **Mai provato**: collegamento di Skia pronta con `cargo-xwin`. Non ho trovato né conferme né smentite in rete. È S1.
2. **RAM e tempi di compilazione**: nessuna misura. Le frasi su «leggero» e «pesante» sono stime.
3. **Driver USB dell'amico** e quali pannelli possiede, se ne possiede: ignoto. Decide `nusb` o `rusb` e l'ordine dei driver.
4. **DLL di VC++**: la necessità è dedotta dall'assenza di binari `static`; da confermare guardando le dipendenze dell'eseguibile di S1.
5. **Qualità dell'SVG** di Skia rispetto a Svg.Skia: non verificata.
6. **RTSP con Media Foundation**: non verificato; conta solo se si scarta `ffmpeg`.
7. **Licenza della build di FFmpeg** inclusa nel repo: `LICENSES.md:143-146` cita FFmpeg, ma non ho stabilito se la build è LGPL o GPL. Con un programma GPL-3.0 il problema è piccolo [C].
8. **Stato di layer-shell in GNOME**: fonti concordi, nessuna del 2026 dalla parte di GNOME.
9. **Supporto di Wine** a `UpdateLayeredWindow`: le notizie trovate sono del 2025.
10. **Dipendenze indirette** non controllate per licenza e sicurezza.
11. La versione di `serde` in §6.2 e le feature di `tokio` che servono non sono state controllate.

### Fonti

- Versioni, date, licenze, feature e dipendenze: `https://crates.io/api/v1/crates/<nome>`; avvisi: `https://api.osv.dev`
- Skia: https://github.com/rust-skia/rust-skia (README, `skia-bindings/build.rs`, `build_support/binary_cache`), https://github.com/rust-skia/skia-binaries/releases
- https://github.com/rust-cross/cargo-xwin · https://github.com/linebender/tiny-skia · https://github.com/linebender/vello
- https://docs.rs/egui/0.38.1/egui/viewport/struct.ViewportBuilder.html · https://github.com/emilk/egui/blob/main/crates/eframe/CHANGELOG.md
- https://docs.rs/winit/0.30.13/winit/window/struct.Window.html · https://docs.slint.dev · https://github.com/iced-rs/iced
- https://docs.gtk.org/gtk4/migrating-3to4.html · https://v2.tauri.app/distribute/windows-installer/
- https://learn.microsoft.com/en-us/windows/win32/winmsg/window-features
- https://docs.rs/nusb/0.2.10 · https://docs.rs/hidapi/2.6.7 · https://docs.rs/serialport/4.10.1 · https://docs.rs/quick-xml/0.43.0/quick_xml/de/
- https://github.com/tauri-apps/tray-icon · https://github.com/tauri-apps/global-hotkey · https://github.com/honzasp/rust-turbojpeg · https://github.com/vstroebel/jpeg-encoder
- https://docs.velopack.io/packaging/cross-compiling · https://docs.velopack.io/packaging/installer · https://github.com/crabnebula-dev/cargo-packager
- https://github.com/wmww/gtk4-layer-shell · https://github.com/waycrate/exwlshelleventloop
- Wine: https://list.winehq.org/archives/list/wine-gitlab@list.winehq.org/message/2FNSGNTSH3SDQ5Z677LDBIOL4AVHFOPR
- https://www.gnu.org/licenses/license-list.html · https://endoflife.date/dotnet
