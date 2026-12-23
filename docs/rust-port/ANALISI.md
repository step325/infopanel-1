# InfoPanel in Rust — sintesi dell'analisi

Data: 24/12/2026. Sorgente analizzato: `emaspa/infopanel-1`, ramo `all-changes` (commit `a5543a8`), più il port Linux C#/Avalonia `emaspa/InfoPanel-linux` (commit `5356c69`) come riferimento.

Questo file riassume. Il dettaglio, con riferimenti `file:riga`, sta nei dodici documenti di `analisi/`.

## Come è stata fatta

- 12 zone, un agente per zona, lettura integrale dei file della zona.
- Sulle 8 zone dove contano byte e formati (01-08) un secondo agente ha riletto il sorgente contro il documento e lo ha corretto: 76 correzioni su circa 3.150 riferimenti ricontrollati.
- Controllate a mano dall'orchestratore le cinque scoperte che cambiano le decisioni (segnate ✔ sotto).
- **Non eseguito**: nessuna compilazione, nessun test, nessuna prova su Windows o su un pannello. Tutto viene dalla lettura del codice. I vettori di byte dei protocolli sono calcolati dall'algoritmo, non catturati da hardware.

## I documenti

| # | Documento | Funzioni inventariate | Righe Rust stimate | Verifica |
|---|---|---|---|---|
| 01 | [Elementi di un profilo e XML](analisi/01-modello-elementi.md) | 57 | 6.200 | 9 correzioni |
| 02 | [Configurazione e persistenza](analisi/02-configurazione-persistenza.md) | 56 | 3.900 | 10 |
| 03 | [Motore di disegno](analisi/03-disegno.md) | 73 | 5.800 | 10 |
| 04 | [Sensori](analisi/04-sensori.md) | 54 | 8.050 (3.550 Windows + 4.500 Linux) | 8 |
| 05 | [Pannelli Beada e Turing](analisi/05-pannelli-beada-turing.md) | 67 | 3.500 | 7 |
| 06 | [Pannelli Thermalright e Thermaltake](analisi/06-pannelli-thermalright-thermaltake.md) | 73 | 3.700 | 8 |
| 07 | [Pannelli Jonsbo, Lian Li, JL, VMAX](analisi/07-pannelli-jonsbo-lianli-jl-vmax.md) | 68 | 3.200 | 9 |
| 08 | [Plugin](analisi/08-plugin.md) | 57 | 3.900 | 15 |
| 09 | [Interfaccia: pagine](analisi/09-interfaccia-pagine.md) | 114 | 6.450 | — |
| 10 | [Interfaccia: editor e overlay](analisi/10-interfaccia-editor-finestre.md) | 99 | 10.000 | — |
| 11 | [Servizi, web, distribuzione](analisi/11-servizi-web-distribuzione.md) | 53 | 3.200 | — |
| 12 | [Ecosistema Rust](analisi/12-ecosistema-rust.md) | 44 | 1.400 | — |

Totale: 815 funzioni inventariate. La somma grezza delle stime è 59.300 righe; tolti i sensori Linux e i doppioni tra zone, la fase Windows vale **circa 40.000 righe di codice più 10-12.000 di test**. È una stima a occhio, con errore possibile del 30%.

## Cosa abbiamo scoperto

### Buone notizie

- **Il motore di disegno vero è uno solo** ✔: `PanelDraw` + `GraphDraw` + `SkiaGraphics`. `AcceleratedGraphics`, `CompatGraphics` e `MyGraphics` sono file interamente commentati (0 righe di codice). Circa 700 righe in meno da portare.
- **Skia esiste anche per Rust** (`skia-safe`), ed è lo stesso motore di SkiaSharp: i profili esistenti possono uscire uguali al pixel.
- **HWiNFO si legge direttamente da Rust**: struttura della memoria condivisa documentata per intero (blocchi da 44, 264 e 316 byte). L'analisi dei byte si prova anche su Linux.
- **Il server web integrato è piccolo** ✔: tre percorsi (`/`, `/{id}`, `/{id}/image`). Ed è anche lo strumento di confronto: restituisce il profilo in PNG, quindi il programma originale può produrre le immagini di riferimento.
- **Il PC di sviluppo è già attrezzato**: target `x86_64-pc-windows-msvc`, `cargo-xwin`, `wine`, `makensis`, `dotnet`, Rust 1.99.1.
- **Il port Linux ha già fatto parte del lavoro di separazione**: persistenza staccata dall'interfaccia, fotogramma condiviso tra finestra, pannelli e web, dati di prova XML, opzioni `--render-once` e `--dump-sensors`. Sono idee da copiare.
- **L'editor Windows non ha una tela interna**: si modifica direttamente sull'overlay. È meno interfaccia da scrivere di quanto sembrava.

### Correzioni a quanto detto prima dell'analisi

- **L'host dei plugin non è `InfoPanel.Plugins.Host.exe`** ✔. Oggi l'app rilancia sé stessa con `InfoPanel.exe --plugin-host` (`Program.cs:17`). Il progetto dell'host separato esiste e ha lo stesso servizio, ma offre ai plugin meno librerie .NET: quelli di terzi che usano WPF o Windows Forms potrebbero non caricarsi. Rimedio: compilare noi l'host dagli stessi sorgenti con il profilo Windows completo.
- **La cifratura dei pannelli è DES-CBC, non AES** ✔ (Turing USB e Lian Li, chiave e vettore `slv3tuzx`).
- **`LcdDriver.TrofeoVision.dll` è citata nel progetto ma mai usata**: si ignora.

### Difetti del programma originale da non copiare

Il più grave ✔: **se `profiles.xml` è illeggibile o manca, il C# crea «Profile 1» e cancella i file e le immagini di tutti gli altri profili** (`ConfigModel.cs:925-963`, lettura fallita che restituisce una lista vuota a `1003-1013`). Vale anche al contrario: un file scritto male dal nostro Rust farebbe cancellare al C# i profili dell'amico.

Altri, tutti documentati nelle rispettive zone:

- Un errore nel disegno di un elemento annulla tutto il fotogramma; se succede su un pannello USB, il pannello resta fermo senza ripartire.
- Un aggiornamento da URL fallito cancella l'immagine buona che c'era.
- L'arresto dei servizi non ha limite di tempo: un pannello bloccato blocca la chiusura del programma.
- Riavvio dei plugin: infinito oppure un solo tentativo; dopo un riavvio automatico azioni e impostazioni del plugin non funzionano più.
- Lettore HWiNFO: se compare un gruppo di sensori nuovo, la lettura si interrompe finché HWiNFO non riparte.
- Pannelli Thermalright «Ali» (`0416:5406`) mai trovati dalla ricerca; altezza EDID letta male sui Jonsbo (1600 diventa 576).
- Installatore: cancella file che dichiara di conservare e non rimuove l'attività pianificata.
- Telemetria Sentry verso il server dell'autore, con dati personali e senza interruttore; aggiornamenti scaricati ed eseguiti senza verifica.
- La guida utente promette funzioni che nel codice non esistono (Ctrl+D, frecce da 1 px, trascinamento dei sensori sulla tela, annulla illimitato).

### Rischi veri

| Rischio | Perché conta | Come si riduce |
|---|---|---|
| Nessun file scritto da Windows nel repo | Alcuni dettagli dell'XML (.NET) sono dedotti, non osservati | Copia della cartella dati dell'amico come dato di prova |
| Nessun pannello e nessuna cattura USB | I test sui byte provano la fedeltà al C#, non che il pannello accetti i dati | Se l'amico ha un pannello: quel driver per primo, più una cattura USB dal programma originale |
| Collegamento di Skia già compilata con `cargo-xwin` mai provato | Decide il motore di disegno | Prova S1, prima di ogni altra riga |
| `nusb` su Windows parla solo WinUSB | Con un altro driver installato il C# funziona e il Rust no | Prova S5 sul PC dell'amico; ripiego `rusb` |
| Testo: altezza di riga e linea di base le decide RichTextKit | Senza le stesse regole i testi si spostano nei profili esistenti | Confronto con i PNG di riferimento dell'amico |
| Overlay, icona di notifica, tasti globali, DPI misti | Non collaudabili su Linux; Wine non basta | Cicli di prova dall'amico, strumenti di diagnosi fin da subito |
| Formati numerici e date di .NET | Arrotondamenti e lingua del PC non hanno un equivalente diretto in Rust | Crate dedicato con test presi dal comportamento .NET |
| .NET 8 fuori supporto da novembre 2026 | Host dei plugin e aiutante sensori sono .NET 8 | Valutare .NET 10 dopo la prima versione |
| Eseguibile non firmato, elevato, con dentro un driver | Avvisi di SmartScreen e antivirus sul PC dell'amico | Prima consegna come zip, PawnIO scaricato dal sito ufficiale |

## Cosa serve dall'amico

1. Quale pannello LCD USB ha, se ne ha uno: nome, e in Gestione dispositivi VID:PID e driver.
2. Se usa HWiNFO o i sensori integrati, e quali plugin.
3. Una copia di `%LOCALAPPDATA%\InfoPanel` **senza** `auth.bin` e senza `logs`, e dopo aver tolto la chiave personale del plugin Meteo.
4. Un profilo esportato (`.infopanel`) con un elemento di ogni tipo, un gruppo, soglie vuote e piene.
5. I PNG di alcuni profili presi dal server web del programma originale (`http://127.0.0.1/0/image`), da usare come riferimento visivo.
