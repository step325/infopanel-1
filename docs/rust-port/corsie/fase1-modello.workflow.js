export const meta = {
  name: 'fase1-modello-rust',
  description: 'Fase 1 della riscrittura in Rust: ip-dotnet, ip-model, ip-store, un compito alla volta, con revisione e correzioni per crate',
  phases: [
    { title: 'Sviluppo', detail: 'un compito alla volta, test prima del codice', model: 'sonnet' },
    { title: 'Revisione', detail: 'confronto avverso con analisi, C# e .NET vero', model: 'opus' },
    { title: 'Correzioni', detail: 'correzione dei rilievi confermati', model: 'sonnet' },
  ],
}

const R = '/home/step325/Projects/infopanelrust'
const D = R + '/docs/rust-port/analisi'

const REGOLE = `
CONTESTO
Riscrittura in Rust di InfoPanel (C#/WPF). Lavori sul ramo git «rust» del repo ${R}: come prima cosa fai cd lì e leggi la sezione «Riscrittura in Rust» in cima a CLAUDE.md e il file docs/rust-port/PIANO.md. Il C# nelle cartelle InfoPanel* è riferimento in sola lettura. I documenti di analisi in ${D}/ descrivono il comportamento con riferimenti file:riga al C#: se un documento e il C# si contraddicono vince il C#, e lo scrivi tra le deviazioni.

REGOLE DI LAVORO
- Test prima del codice: scrivi il test, guardalo fallire, poi il minimo per farlo passare, poi riordina.
- Massimo 200 righe per file e 50 per funzione, tre livelli di annidamento. Niente unwrap/expect/panic fuori dai test (clippy li rifiuta), errori con thiserror e «?». Niente unsafe. Commento di documentazione su ogni elemento pubblico; nomi e commenti del codice in inglese.
- Il PC ha poca RAM: una sola compilazione alla volta, sempre «-p <crate> -j 4», mai su tutto il workspace. Nessun comando in background. Non lanciare sub-agent.
- Librerie: prima di usarne una guarda la documentazione aggiornata con context7 (strumenti da caricare con ToolSearch) e dopo averla aggiunta esegui «cargo audit». Feature minime. Le versioni si dichiarano in [workspace.dependencies] del Cargo.toml alla radice.
- .NET vero come oracolo: su questo PC c'è l'SDK .NET 8 («dotnet»). Quando serve sapere cosa scrive .NET (un numero, una data, un XML di XmlSerializer) non dedurlo: scrivi un piccolo programma console sotto tools/oracle/<nome>/ (net8.0, senza WPF), eseguilo, e usa il suo risultato come valore atteso. Il progetto dell'oracolo va committato, così il valore è riproducibile. Una sola «dotnet build» alla volta. Nei test distingui nel nome o in un commento ciò che è osservato (oracolo, file di prova) da ciò che è dedotto dalla lettura del codice.
- Controllo finale obbligatorio: «tests/run_all_tests.sh <crate>» deve finire con «TUTTO VERDE». Riporta le ultime righe vere del suo output. Se non riesci a renderlo verde, dillo: non dichiarare verde ciò che non lo è.
- Commit: solo i tuoi file, con percorsi espliciti (mai «git add -A»), messaggio in inglese in stile convenzionale, senza firme né Co-Authored-By. Non fare push. Non modificare il C#, i documenti di analisi, né i file di crates/ip-model/tests/data arrivati dal port Linux.

DECISIONI GIÀ PRESE
- Lettura tollerante, scrittura fedele: un file scritto da .NET, letto e riscritto senza modifiche, deve tornare identico byte per byte.
- Ciò che il Rust non conosce si conserva: elementi XML sconosciuti, valori di enum sconosciuti, tipi xsi:type sconosciuti vengono tenuti così come sono e riscritti nello stesso punto.
- Per l'intervallo di aggiornamento delle immagini si leggono entrambi i nomi (RefreshInterval e RefreshIntervalSeconds) e si scrive quello di Windows, salvo quando si sta riscrivendo senza modifiche un file che usava l'altro.
- I numeri mostrati all'utente seguono la lingua del sistema come nel C#; i numeri dentro l'XML usano sempre le regole invarianti di .NET.
`

const COMPITI = [
  {
    id: '1.1', crate: 'ip-dotnet', effort: 'high',
    titolo: 'Numeri come .NET: conversioni XML, formati, arrotondamenti, lingue',
    fonti: `${D}/01-modello-elementi.md §3.3, §3.9 e «Trappole di traduzione»; ${D}/03-disegno.md e ${D}/04-sensori.md nelle parti su formati dei valori, unità, scala automatica e arrotondamenti (cerca «ToString», «format», «arrotond», «Math.Round»). Poi fai tu l'inventario nel C#: tutte le stringhe di formato numerico che l'app usa davvero (rg 'ToString\\("' e 'string.Format' in InfoPanel/Models, InfoPanel/Drawing, InfoPanel/Utils, InfoPanel/Extensions).`,
    cosa: `Nel crate ip-dotnet:
(a) modulo per le conversioni che XmlSerializer applica ai tipi semplici, in scrittura e in lettura: bool, interi, float e double (forma più corta che torna uguale, notazione con esponente, INF, -INF, NaN, zero negativo), Guid, e le regole di tolleranza in lettura (spazi, maiuscole dove .NET le accetta);
(b) modulo per double.ToString(formato, lingua) limitato ai formati che l'inventario trova, più quelli standard F, N e i modelli personalizzati con 0, # e separatori se un utente può scriverli in un campo dell'app; attenzione all'arrotondamento dei casi esattamente a metà, che in .NET non segue la stessa regola di format! di Rust;
(c) Math.Round nelle varianti usate (al pari più vicino, con cifre decimali) e le conversioni a intero con troncamento usate dal C#, con i casi di NaN e infinito;
(d) tipo Culture con separatore decimale, separatore e dimensione dei gruppi, segno negativo; pronte: invariante, en-US, it-IT, de-DE, fr-FR; costruibile a mano per le altre.
Ogni tabella di valori attesi viene dall'oracolo .NET.`,
  },
  {
    id: '1.2', crate: 'ip-dotnet', effort: 'high',
    titolo: 'Date e ore come .NET: modelli di formato personalizzati e nomi per lingua',
    fonti: `${D}/01-modello-elementi.md: paragrafi su ClockDisplayItem e CalendarDisplayItem in §3.4, §3.6 (un formato non valido fa scartare il file), §3.9, e nella sezione 9 le lacune su Uppercase e sui formati vuoti o di un solo carattere; ${D}/03-disegno.md dove parla di orologio e calendario. Nel C#: InfoPanel/Models/ClockDisplayItem.cs e CalendarDisplayItem.cs e i punti che chiamano DateTime.ToString.`,
    cosa: `Nel crate ip-dotnet, modulo per DateTime.ToString(formato, lingua): tutti gli elementi dei modelli personalizzati di .NET (d, dd, ddd, dddd, M…MMMM, y…yyyyy, H, HH, h, hh, m, mm, s, ss, f…fffffff, F…, t, tt, g, K, z…, «:» e «/» secondo la lingua, testo tra apici, barra rovesciata, percento) e i formati standard di una sola lettera; nomi di giorni, mesi e AM/PM per invariante, en-US, it-IT, de-DE, fr-FR presi dall'oracolo; una funzione che dice se un formato è valido esattamente quando .NET non lancia FormatException. Il tipo di data in ingresso è una struttura semplice del crate (anno, mese, giorno, ora, minuto, secondo, frazione, giorno della settimana, scostamento dal fuso): nessuna lettura dell'orologio di sistema qui. Evita dipendenze pesanti. Valori attesi dall'oracolo .NET, compresi i casi limite.`,
  },
  {
    id: '1.3', crate: 'ip-model', effort: 'high',
    titolo: 'XML come XmlSerializer, base degli elementi e famiglia del testo',
    fonti: `${D}/01-modello-elementi.md §3.1, §3.2, §3.3, §3.4 (DisplayItem base, TextDisplayItem, SensorDisplayItem, ClockDisplayItem, CalendarDisplayItem, TableSensorDisplayItem), §3.6, §3.7, §3.8, «Regole per non rompere i file», sezione 9; ${D}/02-configurazione-persistenza.md §3.2 e §3.6. C#: InfoPanel/Models/ (i file di quei tipi, ISensorItem.cs, Enums/). File di prova: crates/ip-model/tests/data/displayitems.xml.`,
    cosa: `Nel crate ip-model (dipende da ip-dotnet):
(a) lettore e scrittore XML con quick-xml a eventi che riproducono l'uscita di XmlSerializer così come la configura l'app: dichiarazione, BOM dove c'è, rientri, fine riga, attributi xmlns:xsi e xmlns:xsd nell'ordine di .NET, xsi:type, xsi:nil, elementi vuoti, caratteri protetti nel testo e negli attributi come li protegge .NET;
(b) il tipo DisplayItem (enum con una variante per tipo concreto, più una variante opaca che conserva intatto un elemento di tipo sconosciuto) e la parte comune a tutti gli elementi; campi sconosciuti conservati nell'ordine in cui erano;
(c) i tipi Text, Sensor, Clock, Calendar, TableSensor con ogni proprietà nell'ordine di scrittura, tipo e valore predefinito del documento; enum con variante per i valori sconosciuti; i colori restano il testo letto;
(d) funzioni pubbliche per leggere e scrivere la lista degli elementi di un profilo.
Sono dati puri: niente stato dell'interfaccia, niente lettura di sensori.
Test: displayitems.xml letto e riscritto identico byte per byte (i tipi non ancora tradotti passano dalla variante opaca); per ogni tipo tradotto un file generato dall'oracolo con valori predefiniti e uno con valori non predefiniti. Per l'oracolo prova a usare il progetto ${R}/.reference/InfoPanel-linux/src/InfoPanel.Core (stessi modelli, senza WPF) come riferimento di progetto di un piccolo programma console; se non si compila in tempi ragionevoli, scrivi nell'oracolo classi minime con gli stessi attributi XML e dichiaralo nei test. Le differenze tra modello Linux e modello Windows sono nel §5 del documento 01: il Rust segue Windows e legge anche Linux.`,
  },
  {
    id: '1.4', crate: 'ip-model', effort: 'high',
    titolo: 'Elementi immagine e indicatore a lancetta',
    fonti: `${D}/01-modello-elementi.md §3.4 (ImageDisplayItem, HttpImageDisplayItem, SensorImageDisplayItem, GaugeDisplayItem), §3.6, §5, sezione 9 (Scale del gauge copiato nelle immagini, testo plugin-image://, HttpUrl). C#: i file omonimi in InfoPanel/Models/.`,
    cosa: `Aggiungi a ip-model i tipi Image, HttpImage, SensorImage e Gauge (con la lista delle sue immagini), seguendo esattamente lo schema già presente nel crate per ordine, predefiniti, enum tolleranti e campi sconosciuti. Sostituisci la variante opaca per questi tipi. Test: file dell'oracolo con valori predefiniti e non predefiniti per ogni tipo, lettura dei due nomi dell'intervallo di aggiornamento, e displayitems.xml ancora identico byte per byte.`,
  },
  {
    id: '1.5', crate: 'ip-model', effort: 'high',
    titolo: 'Grafici, forme, gruppi, guide ed effetti della lettura',
    fonti: `${D}/01-modello-elementi.md §3.4 (ChartDisplayItem, GraphDisplayItem, BarDisplayItem, DonutDisplayItem, ShapeDisplayItem, GroupDisplayItem, GuideDisplayItem), §3.6 (effetti dei setter durante la lettura), §3.10 solo per la struttura dei gruppi, §5 (soglie e autoscala assenti su Linux), sezione 9. C#: i file omonimi in InfoPanel/Models/.`,
    cosa: `Aggiungi a ip-model i tipi Graph, Bar, Donut (con la parte comune dei grafici, soglie comprese, vuote e piene), Shape, Group (che contiene altri elementi) e Guide. Riproduci gli effetti che i setter del C# hanno durante la lettura (per esempio Radius della ciambella che impone larghezza e altezza) come funzione esplicita di normalizzazione, separata dalla lettura fedele, così un file riscritto senza modifiche resta identico. Dopo questo compito nessun tipo del C# Windows deve più passare dalla variante opaca. Test: oracolo per ogni tipo, un file con un elemento di ogni tipo e un gruppo annidato letto e riscritto identico, displayitems.xml identico.`,
  },
  {
    id: '1.6', crate: 'ip-model', effort: 'high',
    titolo: 'Profili e impostazioni: profiles.xml e settings.xml',
    fonti: `${D}/01-modello-elementi.md §3.5; ${D}/02-configurazione-persistenza.md §3.2, §3.3, §3.5, §3.20, §6.4 e sezione 9 (BOM diverso tra i file, proprietà esplicite prima di quelle generate, IsSelected nei profili, forma di TargetWindow e HotkeyBindings, nomi dell'enum Key). C#: InfoPanel/Models/Profile.cs, Settings.cs, HotkeyBinding.cs, ConfigModel.cs nei punti di lettura e scrittura. File di prova: crates/ip-model/tests/data/profiles.xml e settings.xml.`,
    cosa: `Aggiungi a ip-model: Profile e la lista dei profili (profiles.xml e Profile.xml dell'archivio), e Settings con tutti i campi di §3.3 esclusi i dispositivi dei pannelli (che per ora restano conservati come elementi sconosciuti), compresi i tasti rapidi. Tasti e modificatori restano il testo letto, con una funzione a parte per interpretarli. Test: profiles.xml e settings.xml letti e riscritti identici byte per byte; file dell'oracolo con valori non predefiniti, in particolare un tasto rapido con due modificatori e un profilo con TargetWindow, per fissare la forma che .NET scrive davvero.`,
  },
  {
    id: '1.7', crate: 'ip-model', effort: 'high',
    titolo: 'Configurazione dei pannelli USB dentro settings.xml',
    fonti: `${D}/02-configurazione-persistenza.md §3.4 e sezione 9; per gli enum dei modelli le tabelle dei modelli in ${D}/05-pannelli-beada-turing.md, 06-pannelli-thermalright-thermaltake.md, 07-pannelli-jonsbo-lianli-jl-vmax.md. C#: InfoPanel/Models/*PanelDevice.cs, i file *ModelDatabase* e gli enum dei modelli nelle cartelle *Panel/, Settings.cs.`,
    cosa: `Aggiungi a ip-model la configurazione salvata delle otto famiglie di pannelli (Beada, Turing, Thermalright, Thermaltake, Jonsbo, Lian Li, JL, VMAX): ogni campo con nome XML, tipo e predefinito, enum dei modelli con variante per i valori sconosciuti (un modello che esiste solo nel port Linux deve essere letto e riscritto uguale), enum della rotazione usata qui. Solo dati: nessun protocollo. Da questo compito settings.xml non deve più avere parti conservate come sconosciute, salvo quelle davvero ignote al C# Windows. Test: oracolo con un dispositivo per famiglia, settings.xml ancora identico byte per byte.`,
  },
  {
    id: '1.8', crate: 'ip-store', effort: 'high',
    titolo: 'File su disco: cartelle, scritture atomiche, primo avvio, importazione ed esportazione',
    fonti: `${D}/02-configurazione-persistenza.md §3.1, §3.7, §3.8, §3.15, §3.16, §6 e sezione 9; ${D}/01-modello-elementi.md §3.2, §3.12 e i rischi sulla cancellazione dei profili; docs/rust-port/PIANO.md (cartella dati propria, copia al primo avvio). C#: InfoPanel/Models/ConfigModel.cs, SharedModel.cs nei punti di importazione ed esportazione, InfoPanel/Utils/FileUtil.cs. Port Linux: ${R}/.reference/InfoPanel-linux/src/InfoPanel.Core/Persistence (ProfileTransfer.cs e l'algoritmo «nessun elemento perso»).`,
    cosa: `Nel crate ip-store (dipende da ip-model):
(a) disposizione dei file con radice passata dall'esterno (i test usano cartelle temporanee) e una funzione separata che trova la cartella predefinita su Windows e su Linux; la cartella dati del programma Rust ha un nome proprio, diverso da quella del C#;
(b) lettura e scrittura di impostazioni, lista dei profili ed elementi di un profilo; ogni scrittura è atomica (file temporaneo nella stessa cartella, poi sostituzione) e tiene una copia della versione precedente;
(c) primo avvio: se la cartella propria non esiste e quella del programma C# sì, la copia; la cartella del C# non viene mai scritta né ripulita;
(d) pulizia dei file orfani sicura: mai cancellare nulla dopo una lettura fallita o con una lista di profili vuota; un file illeggibile viene messo da parte con un nome che lo dice, non eliminato;
(e) migrazioni di versione delle impostazioni descritte nel documento;
(f) importazione ed esportazione dell'archivio .infopanel: nomi con barra rovesciata e diritta, maiuscole dell'estensione, voci di sola cartella, file mancanti, e rifiuto di ogni percorso che esce dalla cartella di destinazione;
(g) copia degli asset di un profilo.
Annulla/ripeti e copia automatica dell'editor NON fanno parte di questo compito. Test con cartelle temporanee per ogni punto, compresi i casi di file corrotti e di archivio malevolo.`,
  },
]

const DEV_SCHEMA = {
  type: 'object',
  properties: {
    verde: { type: 'boolean', description: 'true solo se tests/run_all_tests.sh <crate> è finito con TUTTO VERDE' },
    output_controlli: { type: 'string', description: 'le ultime 15 righe vere del runner' },
    commit: { type: 'string', description: 'sha breve del commit, o vuoto' },
    righe_codice: { type: 'number' },
    righe_test: { type: 'number' },
    sintesi: { type: 'string', description: 'cosa è stato fatto, massimo 8 righe' },
    osservato_vs_dedotto: { type: 'string', description: "cosa è stato confermato dall'oracolo .NET e cosa resta dedotto" },
    deviazioni: { type: 'array', items: { type: 'string' }, description: 'punti in cui il documento era sbagliato o il compito è stato ristretto' },
    dubbi: { type: 'array', items: { type: 'string' } },
  },
  required: ['verde', 'output_controlli', 'commit', 'righe_codice', 'righe_test', 'sintesi', 'osservato_vs_dedotto', 'deviazioni', 'dubbi'],
}

const REV_SCHEMA = {
  type: 'object',
  properties: {
    verde: { type: 'boolean', description: 'esito del runner eseguito dal revisore' },
    giudizio: { type: 'string', description: 'massimo 6 righe' },
    rilievi: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          id: { type: 'string' },
          gravita: { type: 'string', enum: ['bloccante', 'importante', 'minore'] },
          dove: { type: 'string', description: 'file:riga' },
          problema: { type: 'string' },
          prova: { type: 'string', description: "ingresso concreto e uscita attesa contro ottenuta, o riferimento al C#/oracolo" },
          correzione: { type: 'string' },
        },
        required: ['id', 'gravita', 'dove', 'problema', 'prova', 'correzione'],
      },
    },
  },
  required: ['verde', 'giudizio', 'rilievi'],
}

const FIX_SCHEMA = {
  type: 'object',
  properties: {
    verde: { type: 'boolean' },
    output_controlli: { type: 'string' },
    commit: { type: 'string' },
    corretti: { type: 'array', items: { type: 'string' } },
    respinti: { type: 'array', items: { type: 'string' }, description: 'id e motivo per cui il rilievo non era vero' },
  },
  required: ['verde', 'output_controlli', 'commit', 'corretti', 'respinti'],
}

const promptDev = (t, precedente) => `${REGOLE}
IL TUO COMPITO: ${t.id} — ${t.titolo} (crate ${t.crate})

DA LEGGERE PRIMA
${t.fonti}
Guarda anche il codice già presente in crates/ (i compiti precedenti hanno fissato stile e schema: seguilo).

COSA COSTRUIRE
${t.cosa}
${precedente ? `
UN TENTATIVO PRECEDENTE NON HA CHIUSO IL COMPITO. Il suo resoconto: ${JSON.stringify(precedente).slice(0, 4000)}
Parti da «git status» e «git log -5»: tieni ciò che è buono, completa e rendi verde il runner.` : ''}
CONSEGNA
Runner verde, commit fatto, poi il resoconto strutturato. Nel resoconto sii preciso su ciò che NON hai fatto.`

const promptRev = (crate, ids, deltaDa) => `${REGOLE}
COMPITO: revisione del crate ${crate}, scritto da altri agenti nei compiti ${ids.join(', ')}. Non modificare e non committare nulla: produci rilievi.

${deltaDa ? `È una ripassata: guarda soprattutto ciò che è cambiato da ${deltaDa} («git diff ${deltaDa} -- crates/${crate} tools/oracle») e cerca regressioni introdotte dalle correzioni.` : `Leggi tutto il codice e i test del crate, e i paragrafi dei documenti di analisi che i compiti citano:
${COMPITI.filter(c => ids.includes(c.id)).map(c => `- ${c.id}: ${c.fonti}`).join('\n')}`}

COSA CERCARE, in ordine di importanza
1. Infedeltà a .NET o al C#: un ingresso per cui il Rust scrive o legge in modo diverso. Non fermarti alla lettura: costruisci l'ingresso e provalo, con un test temporaneo o con l'oracolo .NET in tools/oracle/ (puoi aggiungere casi all'oracolo ed eseguirlo, ma alla fine rimetti tutto com'era con «git checkout» e «git clean» sui tuoi file temporanei).
2. Perdita di dati: campi letti e non riscritti, elementi sconosciuti scartati, ordine cambiato, riscrittura non identica.
3. Test che non provano ciò che dicono, valori attesi dedotti spacciati per osservati, casi limite assenti (vuoto, nullo, negativo, NaN, lingua con la virgola, testo con caratteri da proteggere).
4. Parti del compito non fatte.
5. Violazioni delle regole del codice e difetti di progettazione che peseranno sulle fasi successive.
Esegui «tests/run_all_tests.sh ${crate}» e riporta l'esito.
Gravità: bloccante = dati persi o file che il C# non rileggerebbe; importante = comportamento diverso da .NET visibile all'utente o parte del compito mancante; minore = il resto. Ogni rilievo deve avere una prova concreta: senza prova non scriverlo.`

const promptFix = (crate, rilievi) => `${REGOLE}
COMPITO: correggere i rilievi della revisione sul crate ${crate}.

RILIEVI
${JSON.stringify(rilievi, null, 1)}

Per ogni rilievo: prima verifica che sia vero riproducendo la prova (sul C#, sui documenti o con l'oracolo .NET). Se è vero, scrivi il test che fallisce e poi correggi. Se non è vero, respingilo spiegando perché. I rilievi bloccanti e importanti vanno tutti trattati; quelli minori solo se la correzione è breve e sicura. Alla fine runner verde, commit, resoconto strutturato.`

async function sviluppa(t) {
  let r = await agent(promptDev(t, null), { label: `dev:${t.id} ${t.crate}`, phase: 'Sviluppo', model: 'sonnet', effort: t.effort, schema: DEV_SCHEMA })
  if (r && r.verde) return { compito: t.id, tentativi: 1, esito: r }
  log(`Compito ${t.id}: primo tentativo non verde, riprovo con più ragionamento`)
  const r2 = await agent(promptDev(t, r || { nota: 'nessun resoconto' }), { label: `dev:${t.id} ripresa`, phase: 'Sviluppo', model: 'sonnet', effort: 'xhigh', schema: DEV_SCHEMA })
  return { compito: t.id, tentativi: 2, esito: r2 || r }
}

async function revisiona(crate, ids) {
  const giri = []
  let deltaDa = null
  for (let giro = 1; giro <= 3; giro++) {
    const rev = await agent(promptRev(crate, ids, deltaDa), { label: `revisione:${crate} giro ${giro}`, phase: 'Revisione', model: 'opus', effort: 'high', schema: REV_SCHEMA })
    if (!rev) { giri.push({ giro, errore: 'revisore senza risposta' }); break }
    const gravi = rev.rilievi.filter(x => x.gravita !== 'minore')
    log(`Revisione ${crate} giro ${giro}: ${gravi.length} rilievi gravi, ${rev.rilievi.length - gravi.length} minori, runner ${rev.verde ? 'verde' : 'ROSSO'}`)
    if (!gravi.length && rev.verde) { giri.push({ giro, revisione: rev, passa: true }); return { crate, passa: true, giri } }
    if (giro === 3) { giri.push({ giro, revisione: rev, passa: false }); break }
    const fix = await agent(promptFix(crate, rev.rilievi), { label: `correzioni:${crate} giro ${giro}`, phase: 'Correzioni', model: 'sonnet', effort: 'high', schema: FIX_SCHEMA })
    giri.push({ giro, revisione: rev, correzioni: fix })
    if (!fix || !fix.commit) break
    deltaDa = fix.commit + '~1'
  }
  return { crate, passa: false, giri }
}

const GRUPPI = [
  { crate: 'ip-dotnet', ids: ['1.1', '1.2'] },
  { crate: 'ip-model', ids: ['1.3', '1.4', '1.5', '1.6', '1.7'] },
  { crate: 'ip-store', ids: ['1.8'] },
]

const sviluppo = []
const revisioni = []
let fermato = null

for (const g of GRUPPI) {
  for (const id of g.ids) {
    const t = COMPITI.find(c => c.id === id)
    const s = await sviluppa(t)
    sviluppo.push(s)
    const e = s.esito
    log(`Compito ${id}: ${e && e.verde ? 'verde' : 'NON verde'}${e ? `, ${e.righe_codice} righe di codice, ${e.righe_test} di test, commit ${e.commit}` : ''}`)
    if (!e || !e.verde) { fermato = `compito ${id} non verde dopo ${s.tentativi} tentativi`; break }
  }
  if (fermato) break
  const rev = await revisiona(g.crate, g.ids)
  revisioni.push(rev)
  if (!rev.passa) { fermato = `revisione di ${g.crate} non superata dopo ${rev.giri.length} giri`; break }
}

if (fermato) log(`FERMATO: ${fermato}`)
return { fermato, sviluppo, revisioni }
