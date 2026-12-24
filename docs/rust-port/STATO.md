# Stato dei lavori

Aggiornato a mano dall'orchestratore. Serve a riprendere il filo dopo un'interruzione.

## Obiettivo in corso

Versione Windows completa (fasi 1-9 di [PIANO.md](PIANO.md)), impacchettata in uno zip e accompagnata da `COLLAUDO.md` per l'amico.

## Corsie

Ogni corsia è una copia di lavoro git con un suo ramo. Alla fine di una corsia il ramo si fonde in `rust`.

| Corsia | Copia di lavoro | Ramo | Contenuto | Stato |
|---|---|---|---|---|
| 1 | radice del repo | `rust` | fase 1: `ip-dotnet`, `ip-model`, `ip-store` | in corso dal 24/12 |
| 2 | `.worktrees/pannelli` | `rust-pannelli` | fase 5: `ip-frame`, `ip-transport`, `ip-panels` | in corso dal 24/12 |
| 3 | `.worktrees/sensori` | `rust-sensori` | fasi 4 e 6: `ip-sensors`, `ip-plugins`, progetti `dotnet/` | in corso dal 24/12 |

Dopo la corsia 1: fase 2 (`ip-render`), poi fase 3 (`ip-overlay`, `ip-platform`, `ip-app`), fase 7 (`ip-editor`, `ip-ui`), fase 8 (`ip-web`, installatore), fase 9 (`ip-video`).

## Come lavora ogni corsia

Compiti in sequenza, ciascuno scritto da un agente (test prima del codice) e chiuso solo con `tests/run_all_tests.sh <crate>` verde. A fine gruppo un agente diverso fa la revisione contro i documenti di analisi e il C#; i rilievi gravi tornano a un agente che li corregge, fino a tre giri.

I valori attesi dei test vengono, dove possibile, da un «oracolo»: un piccolo programma .NET in `tools/oracle/` che esegue il codice C# originale o il vero `XmlSerializer`.

## Registro delle funzioni

`docs/rust-port/inventario.csv` elenca le 815 funzioni inventariate dall'analisi. Stati: `da-fare`, `fatta`, `rimandata` (con motivo), `solo-windows` (scritta, ma provabile solo sul PC Windows). Conteggi: `tools/inventario.py stato`.

## In attesa dell'amico

- Modello del pannello USB, se ne ha uno, con VID:PID e driver.
- Fonte dei sensori (HWiNFO o integrati) e plugin usati.
- Copia di `%LOCALAPPDATA%\InfoPanel` senza `auth.bin` e `logs`.
- PNG dei suoi profili dal server web del programma originale.

Nessuna di queste blocca le fasi in corso.
