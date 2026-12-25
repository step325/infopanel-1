# Chi ha scritto e chi ha rivisto, fase per fase

Generato il 25/12/2026 dai registri degli agenti della sessione di lavoro (fuori da git), con `.session-logs/corsia-9/revisioni.py`. Ogni agente è una conversazione separata con un suo identificativo, qui abbreviato ai primi nove caratteri. Chi scrive il codice (`dev`) e chi lo corregge (`correzioni`) usa il modello Sonnet; chi lo rivede (`revisione`) usa il modello Opus e non ha scritto ciò che rivede.

Controllo sugli identificativi di questa pagina: 132 agenti autori o correttori, 103 agenti revisori, **nessun identificativo nei due ruoli**. L'orchestratore non ha scritto codice: ha deciso, lanciato gli agenti e rieseguito i controlli.

## Fase 1 — dati e formati

| Compiti (workflow) | Crate | Autori (Sonnet) | Revisori (Opus), giri | Correttori (Sonnet) |
|---|---|---|---|---|
| 1.1, 1.2 (`wf_b51016a3-414`) | `ip-dotnet` | `a2db4b65d`, `a1fdb24ba` | 3: `a82fc451f`, `a753ab920`, `a24ed2168` | `a4b5aff0d`, `a93b068a6` |
| 1.3, 1.4, 1.5, 1.6, 1.7 (`wf_b51016a3-414`) | `ip-model` | `a27dd38a6`, `aa19a8edb`, `a9f0d0ab9`, `a44ac6dd5`, `a42cd6325` | 2: `a85803875`, `a8f708c1e` | `a1d220176` |
| 1.8 (`wf_b51016a3-414`) | `ip-store` | `a7da4f669` | 2: `ab439d041`, `a38c6a229` | `abb9238df` |

## Fase 2 — disegno

| Compiti (workflow) | Crate | Autori (Sonnet) | Revisori (Opus), giri | Correttori (Sonnet) |
|---|---|---|---|---|
| 2.1 (`wf_45036b44-13e`) | `ip-eval` | `abd3e2792` | 1: `a663212ce` | — |
| 2.2, 2.3, 2.4, 2.5 (`wf_45036b44-13e`) | `ip-render` | `ae4102a1d`, `a2f94b12e`, `add0704a7`, `ad57a76a1` | 6: `ac4668d80`, `a36cdcbeb`, `ac66d6b64`, `aec469cc7`, `a3e292def`, `a1ee15e3a` | `a7cc6bac1`, `aa2dee067`, `ab21ac119`, `ad554770f` |
| 2.6 (`wf_95823545-bb6`) | `ip-render`, `ip-svg` | `ab178b023` | 3: `a4be6ea0d`, `a15342ff4`, `a10ff248b` | `aaf07129d`, `ab8e8aaac` |

Agenti lanciati dall'orchestratore per chiudere cancelli e rilievi. Hanno scritto (esecutore, Sonnet): SVG letti in un processo separato `a55ddc068`; Minori SVG giro 3 `aae7c12fc`. Hanno rivisto (Opus): Revisione SVG in processo separato `aae73f3eb`.

## Fase 3 — programma minimo e overlay

| Compiti (workflow) | Crate | Autori (Sonnet) | Revisori (Opus), giri | Correttori (Sonnet) |
|---|---|---|---|---|
| 3.3 (`wf_45036b44-13e`) | `ip-app` | `a70b8bbdc` | 3: `a3061a3b1`, `a61ff02e2`, `a1740add7` | `a72751c92`, `a5318c7ec` |
| 3.2 (`wf_45036b44-13e`) | `ip-overlay` | `abe9506aa` | 3: `a6964ad9f`, `a013b57a7`, `a1ac06de0` | `a15a2c79e`, `a8d364f44` |
| 3.1 (`wf_45036b44-13e`) | `ip-platform` | `ac986ed8f` | 2: `a13811f10`, `ae825e152` | `a3a407148` |

Agenti lanciati dall'orchestratore per chiudere cancelli e rilievi. Hanno scritto (esecutore, Sonnet): Overlay: trascinamento e cambi di monitor `a75325503`; Cancello ip-app giro 3 `a3b626f5d`; ip-app ultimi rilievi `a8da6e0a3`. Hanno rivisto (Opus): Revisione overlay: regola unica `afd40d750`; Revisione cancello ip-app `ae7edf396`.

## Fase 4 — sensori

| Compiti (workflow) | Crate | Autori (Sonnet) | Revisori (Opus), giri | Correttori (Sonnet) |
|---|---|---|---|---|
| 4.1, 4.2, 4.3, 4.4 (`wf_54a2ba17-b9f`) | `ip-sensors` | `a1114a193`, `ae02a8dfe`, `aeabbcbe1`, `abf9de260` | 5: `a40e3c565`, `a17621412`, `a9b8c5564`, `a2a2b00ad`, `a0fc57245` | `ab33c5036`, `acc88f347`, `aa687c833` |

Agenti lanciati dall'orchestratore per chiudere cancelli e rilievi. Hanno scritto (esecutore, Sonnet): Correzioni mirate ip-sensors `a87c32d2b`. Hanno rivisto (Opus): Rilettura correzioni sensori e catalogo `a9cce2e92`.

## Fase 5 — pannelli USB

| Compiti (workflow) | Crate | Autori (Sonnet) | Revisori (Opus), giri | Correttori (Sonnet) |
|---|---|---|---|---|
| 5.1 (`wf_a9a10747-6df`) | `ip-frame` | `a18df3a40` | 3: `aa4841374`, `a31d8d454`, `a84af8566` | `ab30a2b61`, `ac80dea5b` |
| 5.3, 5.4, 5.5, 5.6, 5.7, 5.8 (`wf_a9a10747-6df`) | `ip-panels` | `a32333c7c`, `a2b26a748`, `a3eea9532`, `af74689f7`, `af038b463`, `a26ca6f9f` | 6: `a5900b8c0`, `a2f10fdec`, `a71d16194`, `aef07f3cd`, `a068bc556`, `a3c54a436` | `a38d3f3eb`, `a64e5603f`, `acde07871`, `a6d7a58b4` |
| 5.2, 5.9 (`wf_a9a10747-6df`) | `ip-transport` | `a09e5ed32`, `aa71b085e` | 6: `ab9390628`, `a66da92fc`, `a382d8cf7`, `a8e4c8b01`, `a54dab1d1`, `a3af3de67` | `a40ec0d45`, `a19847873`, `a5d140610`, `afe6e4413` |

Agenti lanciati dall'orchestratore per chiudere cancelli e rilievi. Hanno scritto (esecutore, Sonnet): Turing seriale: sessione chiusa al taglio `aa88ec13d`; MS9132: identità del ponte `a71ef57ba`. Hanno rivisto (Opus): Revisione taglio seriale `afda77b5f`; Revisione identità ponti MS9132 `ae5330d9f`.

## Fase 6 — plugin

| Compiti (workflow) | Crate | Autori (Sonnet) | Revisori (Opus), giri | Correttori (Sonnet) |
|---|---|---|---|---|
| 6.1, 6.2, 6.3, 6.4, 6.5 (`wf_54a2ba17-b9f`) | `ip-plugins` | `ad160da03`, `aa70f2715`, `a86ab6722`, `a22284184`, `a05b28571` | 6: `a6eee7708`, `ac0302f64`, `a69c54d4b`, `a359122a6`, `add103153`, `a6ade1389` | `a0dbe22e5`, `a289e4ce6`, `a8806f6f4`, `a2b44f627` |

Agenti lanciati dall'orchestratore per chiudere cancelli e rilievi. Hanno scritto (esecutore, Sonnet): Catalogo plugin: stato per .hub `ad5d88218`. Hanno rivisto (Opus): Rilettura correzioni sensori e catalogo `a9cce2e92`.

## Fase 7 — editor e pagine

| Compiti (workflow) | Crate | Autori (Sonnet) | Revisori (Opus), giri | Correttori (Sonnet) |
|---|---|---|---|---|
| 10.2, 10.3, 10.4, 10.5 (`wf_2df74897-b1d`) | `ip-app`, `ip-ui` | `a75f97f8b`, `aeefa6e6a`, `aec419ec3`, `a83760798` | 5: `ac306194d`, `adc4cb4e4`, `aa8f64628`, `ae1abb8e9`, `a0817ce2d` | `a9cff9e6a`, `ae5e44397`, `ae4e22273` |
| 7.1, 7.2 (`wf_6f170e40-a31`) | `ip-editor` | `a33f96594`, `aa05da241` | 3: `af23c12b6`, `ab237adb6`, `a482e1d16` | `a57f58037`, `a7f044832` |
| 7.3, 7.4, 7.5, 7.6 (`wf_d0c3835f-3ec`) | `ip-ui` | `a3e434374`, `af8e3fcab`, `a31431547`, `a9aa044de` | 6: `a418b44f0`, `a08478732`, `ad5fc8fc5`, `a6dfff3a0`, `a54ce9cb7`, `a583077be` | `a2ed71930`, `a9791b342`, `a2411803a`, `aa52eca5f` |

Agenti lanciati dall'orchestratore per chiudere cancelli e rilievi. Hanno scritto (esecutore, Sonnet): Editor: frecce durante il trascinamento `acd408f79`; Interfaccia: un solo campo numerico `a72073710`; Campo numerico secondo giro `ac5ab1654`; Correzioni campo numerico `aa3d2aee5`; Cattura dei tasti globali `a80b97474`; Tasti globali secondo giro `a507f7177`; Correzioni dopo corsia collegamento `ae0720cec`. Hanno rivisto (Opus): Revisione frecce nel trascinamento `ae81fbc43`; Revisione campo numerico unico `a03eb7433`; Rilettura correzioni campo numerico `ad40fa4a4`; Rilettura cattura tasti globali `a5d706a37`; Rilettura finale cattura tasti `a18e94279`; Rilettura correzioni collegamento `ae11ee9c9`.

## Fase 8 — pagina web, sistema, pacchetto

| Compiti (workflow) | Crate | Autori (Sonnet) | Revisori (Opus), giri | Correttori (Sonnet) |
|---|---|---|---|---|
| 8.3b (`wf_50219a1a-cd7`) | `ip-app` | `a3f6958a5` | 2: `a608c9e91`, `aa6fd4543` | `a977bfbc2` |
| 8.3a, 8.3c, 8.3d (`wf_50219a1a-cd7`) | `ip-app`, `ip-ui` | `a2e56b81e`, `a840a13ec`, `ab779b9c8` | 2: `a6a938351`, `a77c48a93` | `afec05c19` |
| 8.1 (`wf_6f170e40-a31`) | `ip-web` | `a995fbeed` | 3: `a013a594e`, `a6c6ae635`, `a24efe51f` | `a543fb337`, `a4da6e4d2` |
| S.2, S.4 (`wf_7941191f-b2d`) | `ip-app`, `ip-platform` | `af1d24735`, `aa0192487` | 5: `ae39f04e9`, `a8c141be4`, `a5f56285f`, `ad08fec74`, `a82970f36` | `a76dc2e09`, `abd6cd8d4`, `afe9c8cd8` |
| S.1 (`wf_7941191f-b2d`) | `ip-platform` | `ab491f26b` | 4: `aab70a54a`, `ac09fc74b`, `ad08fec74`, `a82970f36` | `a45254620`, `afe9c8cd8` |
| S.3 (`wf_7941191f-b2d`) | `ip-store` | `ad3ce8da9` | 2: `ad08fec74`, `a82970f36` | `afe9c8cd8` |
| 8.2 (`wf_995b7e2d-d05`) | `ip-platform` | `a9e3f8eff` | 2: `a4c89c1b4`, `a0da8ae67` | `a00012267` |

Agenti lanciati dall'orchestratore per chiudere cancelli e rilievi. Hanno scritto (esecutore, Sonnet): Server web: arresto e Host `a34e35467`; Sicurezza avvio e apertura `a03cf9bcf`; Correzioni finali corsia sicurezza `a93e8e185`; Giro di chiusura codice `adfaa0f31`; Giro di chiusura pacchetto `ae051412a`. Hanno rivisto (Opus): Revisione server web: arresto e Host `a8c487d8d`; Revisione sicurezza ip-platform `a674712d5`; Rilettura sicurezza delle correzioni `a0d5cf656`; Rilettura giro di chiusura `aee836b1c`; Rilettura ultimi cinque commit `a367257f5`.

## Fase 9 — video

| Compiti (workflow) | Crate | Autori (Sonnet) | Revisori (Opus), giri | Correttori (Sonnet) |
|---|---|---|---|---|
| 10.1 (`wf_1a218af2-272`) | `ip-dotnet`, `ip-render` | `a02427845` | 1: `ab75f771d` | — |
| 9.1 (`wf_6f170e40-a31`) | `ip-video` | `aa4fa9ade` | 3: `aeed2f146`, `a0d00f359`, `ab5214264` | `aa08fa1bd`, `a595e302b` |

Agenti lanciati dall'orchestratore per chiudere cancelli e rilievi. Hanno scritto (esecutore, Sonnet): Video: regressione, arresto, percorsi di rete `adb638bc0`; Minori video e misura `aa69efdec`. Hanno rivisto (Opus): Revisione video e percorsi `a3df6163a`.

## Registro delle funzioni

Il giudizio delle 815 voci di `inventario.csv` è di revisori Opus di sola lettura, diversi da chi ha scritto il codice (agenti «Registro …» e «Ripasso …» della sessione).
