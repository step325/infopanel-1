# Stato dei lavori

Aggiornato a mano dall'orchestratore. Serve a riprendere il filo dopo un'interruzione.

## Obiettivo in corso

Versione Windows completa (fasi 1-9 di [PIANO.md](PIANO.md)), impacchettata in uno zip e accompagnata da `COLLAUDO.md` per l'amico.

## Corsie

Ogni corsia è una copia di lavoro git con un suo ramo. Alla fine di una corsia il ramo si fonde in `rust`.

Pausa del 24/12/2026 (01:25-02:05 circa, ordine del titolare) terminata: corsie riprese una alla volta dal punto in cui erano. Gli script di ripresa con i parametri incorporati si rigenerano da `docs/rust-port/corsie/*.json` e `fase-rust.workflow.js`. Sono pronti anche i parametri delle corsie successive: `disegno-app` (fasi 2-3), `editor-interfaccia` (fase 7), `web-piattaforma-pacchetto` (fasi 8-9).

| Corsia | Copia di lavoro | Ramo | Contenuto | Fatto prima della pausa | Workflow |
|---|---|---|---|---|---|
| 1 | radice del repo | `rust` | fase 1: `ip-dotnet`, `ip-model`, `ip-store` | compiti 1.1 e 1.2 committati (`ip-dotnet`); revisione di `ip-dotnet` interrotta | `wf_b51016a3-414` |
| 2 | `.worktrees/pannelli` | `rust-pannelli` | fase 5: `ip-frame`, `ip-transport`, `ip-panels` | compito 5.1 e sue correzioni committati (`ip-frame`); il resto interrotto | `wf_a9a10747-6df` |
| 3 | `.worktrees/sensori` | `rust-sensori` | fasi 4 e 6: `ip-sensors`, `ip-plugins`, progetti `dotnet/` | compito 4.1 committato; 4.2 interrotto con file non committati | `wf_54a2ba17-b9f` |
| kit | radice, `spikes/` | `rust` | kit di prova per l'amico (S1, S3, S4, S5) | interrotto, nulla committato | agente singolo |

Per riprendere una corsia: rilanciare il suo workflow con lo stesso script e gli stessi parametri, indicando il workflow precedente come punto di ripresa (i compiti già chiusi non vengono rifatti). Script e parametri sono salvati in `docs/rust-port/corsie/`. Nelle copie di lavoro possono esserci file non committati del compito interrotto: l'agente che riprende parte da `git status`.

Dopo la corsia 1: fase 2 (`ip-render`), poi fase 3 (`ip-overlay`, `ip-platform`, `ip-app`), fase 7 (`ip-editor`, `ip-ui`), fase 8 (`ip-web`, installatore), fase 9 (`ip-video`).

## Come lavora ogni corsia

Compiti in sequenza, ciascuno scritto da un agente (test prima del codice) e chiuso solo con `tests/run_all_tests.sh <crate>` verde. A fine gruppo un agente diverso fa la revisione contro i documenti di analisi e il C#; i rilievi gravi tornano a un agente che li corregge, fino a tre giri.

I valori attesi dei test vengono, dove possibile, da un «oracolo»: un piccolo programma .NET in `tools/oracle/` che esegue il codice C# originale o il vero `XmlSerializer`.

## Registro delle funzioni

`docs/rust-port/inventario.csv` elenca le 815 funzioni inventariate dall'analisi. Stati: `da-fare`, `fatta`, `rimandata` (con motivo), `solo-windows` (scritta, ma provabile solo sul PC Windows). Conteggi: `tools/inventario.py stato`.

## Rilievi aperti

- **Campione di diagnosi di HWiNFO (`ip-sensors`, `hwinfo/scrub.rs` e `hwinfo/diagnose.rs`, corsia 3)**: la revisione automatica di sicurezza del 24/12 ha trovato tre punti in cui la pulizia dei dati personali può lasciare passare qualcosa nel file che l'amico ci manderebbe. (1) I nomi privati sono cercati solo in UTF-8, mentre HWiNFO li scrive nella code page di Windows. (2) I numeri di serie tra parentesi sfuggono se la parentesi non si chiude, se contengono spazi o se sono corti. (3) Se l'intestazione non si legge, la memoria viene salvata comunque non pulita. Da correggere con un agente dedicato appena la corsia 3 passa a `ip-plugins`; fino ad allora il campione di diagnosi non va chiesto all'amico.

## Kit di prova per l'amico

`dist/kit-prova-amico.zip` (fuori da git; si ricrea con `spikes/pacchetto.sh` dopo aver compilato le quattro prove). Verificato sotto Wine il 24/12: i quattro programmi partono ed escono con 0. Non verificato: tutto ciò che riguarda un Windows vero.

## In attesa dell'amico

- Modello del pannello USB, se ne ha uno, con VID:PID e driver.
- Fonte dei sensori (HWiNFO o integrati) e plugin usati.
- Copia di `%LOCALAPPDATA%\InfoPanel` senza `auth.bin` e `logs`.
- PNG dei suoi profili dal server web del programma originale.

Nessuna di queste blocca le fasi in corso.
