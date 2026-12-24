# Stato dei lavori

Aggiornato a mano dall'orchestratore. Serve a riprendere il filo dopo un'interruzione.

## Obiettivo in corso

Versione Windows completa (fasi 1-9 di [PIANO.md](PIANO.md)), impacchettata in uno zip e accompagnata da `COLLAUDO.md` per l'amico.

## Corsie

Ogni corsia è una copia di lavoro git con un suo ramo. Alla fine di una corsia il ramo si fonde in `rust`.

Pausa del 24/12/2026 (01:25-02:05 circa, ordine del titolare) terminata: corsie riprese una alla volta dal punto in cui erano. Gli script di ripresa con i parametri incorporati si rigenerano da `docs/rust-port/corsie/*.json` e `fase-rust.workflow.js`. Sono pronti anche i parametri delle corsie successive: `disegno-app` (fasi 2-3), `editor-interfaccia` (fase 7), `web-piattaforma-pacchetto` (fasi 8-9).

| Corsia | Copia di lavoro | Ramo | Contenuto | Stato al 24/12 |
|---|---|---|---|---|
| 1 | radice del repo | `rust` | fase 1: `ip-dotnet`, `ip-model`, `ip-store` | **chiusa**, verificata dall'orchestratore, pushata (esito in `PIANO.md`) |
| 2 | `.worktrees/pannelli` | `rust-pannelli` | fase 5: `ip-frame`, `ip-transport`, `ip-panels` | in corso (workflow `wf_a9a10747-6df`); fatti fotogrammi, trasporti, Beada, Turing USB, Lian Li, Turing seriale |
| 3 | `.worktrees/sensori` | `rust-sensori` | fasi 4 e 6: `ip-sensors`, `ip-plugins`, progetti `dotnet/` | in corso (workflow `wf_54a2ba17-b9f`); fatti HWiNFO, LibreHardwareMonitor nei due modi, protocollo dei plugin |
| 4 | radice del repo | `rust` | fasi 2 e 3: `ip-eval`, `ip-render`, `ip-platform`, `ip-overlay`, `ip-app` | in corso dal 24/12 (workflow `wf_45036b44-13e`, parametri in `corsie/disegno-app.json`) |

Unioni parziali: il 24/12 i rami `rust-pannelli` e `rust-sensori` sono stati uniti in `rust` allo stato in cui erano (commit `f64d934` e `04fafb3`), perché la corsia 4 ha bisogno di `ip-frame` e `ip-sensors`. Gli otto crate risultano verdi sul ramo unito. `ip-panels` e `ip-plugins` sono quindi in `rust` in forma parziale e non ancora del tutto revisionata. Alla fine delle corsie 2 e 3 i rami vanno uniti di nuovo: farlo tra un compito e l'altro della corsia 4, mai mentre un suo agente sta compilando.

Per riprendere una corsia: rilanciare il suo workflow con lo stesso script e gli stessi parametri, indicando il workflow precedente come punto di ripresa (i compiti già chiusi non vengono rifatti). Script e parametri sono salvati in `docs/rust-port/corsie/`. Nelle copie di lavoro possono esserci file non committati del compito interrotto: l'agente che riprende parte da `git status`.

Dopo la corsia 1: fase 2 (`ip-render`), poi fase 3 (`ip-overlay`, `ip-platform`, `ip-app`), fase 7 (`ip-editor`, `ip-ui`), fase 8 (`ip-web`, installatore), fase 9 (`ip-video`).

## Come lavora ogni corsia

Compiti in sequenza, ciascuno scritto da un agente (test prima del codice) e chiuso solo con `tests/run_all_tests.sh <crate>` verde. A fine gruppo un agente diverso fa la revisione contro i documenti di analisi e il C#; i rilievi gravi tornano a un agente che li corregge, fino a tre giri.

I valori attesi dei test vengono, dove possibile, da un «oracolo»: un piccolo programma .NET in `tools/oracle/` che esegue il codice C# originale o il vero `XmlSerializer`.

## Registro delle funzioni

`docs/rust-port/inventario.csv` elenca le 815 funzioni inventariate dall'analisi. Stati: `da-fare`, `fatta`, `rimandata` (con motivo), `solo-windows` (scritta, ma provabile solo sul PC Windows). Conteggi: `tools/inventario.py stato`.

## Rilievi aperti

- **Campione di diagnosi di HWiNFO (`ip-sensors`)**: i tre punti deboli trovati dalla revisione di sicurezza del 24/12 sono corretti nel commit `160313a` del ramo `rust-sensori` (nomi cercati anche nella code page del campione e senza distinguere le maiuscole, testo tra parentesi mascherato nei gruppi dei dischi, memoria non pulibile tagliata alla sola intestazione). Controlli rieseguiti dall'orchestratore: 143 test passati, compilazione per Windows senza errori. Restano due limiti da chiudere prima di chiedere un campione all'amico: su Windows l'unico nome privato cercato è quello del computer (non il nome utente né il nome di rete lungo), e nessun eseguibile offre ancora la funzione.

## Cancelli di revisione accettati dall'orchestratore

| Cancello | Rilievo rimasto al terzo giro | Decisione |
|---|---|---|
| `ip-frame` (5.1) | il codificatore JPEG in Rust puro scrive un'intestazione diversa dall'originale e file più grandi | i pannelli usano il codificatore di Skia; quello in Rust resta per test e ripiego |
| `ip-sensors` (4.3, 4.4) | lettura di un'istanza esterna: pagina senza identificativi data per «connessa» con zero sensori | corretto con un agente dedicato (`160313a`) e verificato a mano |

## Kit di prova per l'amico

`dist/kit-prova-amico.zip` (fuori da git; si ricrea con `spikes/pacchetto.sh` dopo aver compilato le quattro prove). Verificato sotto Wine il 24/12: i quattro programmi partono ed escono con 0. Non verificato: tutto ciò che riguarda un Windows vero.

## In attesa dell'amico

- Modello del pannello USB, se ne ha uno, con VID:PID e driver.
- Fonte dei sensori (HWiNFO o integrati) e plugin usati.
- Copia di `%LOCALAPPDATA%\InfoPanel` senza `auth.bin` e `logs`.
- PNG dei suoi profili dal server web del programma originale.

Nessuna di queste blocca le fasi in corso.
