export const meta = {
  name: 'fase-rust',
  description: 'Corsia di sviluppo della riscrittura in Rust: compiti in sequenza, revisione e correzioni per gruppo (parametri in args)',
  phases: [
    { title: 'Sviluppo', detail: 'un compito alla volta, test prima del codice', model: 'sonnet' },
    { title: 'Revisione', detail: 'confronto avverso con analisi e C#', model: 'opus' },
    { title: 'Correzioni', detail: 'correzione dei rilievi confermati', model: 'sonnet' },
  ],
}

// args: { radice, riferimenti, corsia, regole_extra, compiti: [{id, crate, effort, titolo, fonti, cosa}], gruppi: [{crate, ids}] }
const A = args
const R = A.radice
const D = R + '/docs/rust-port/analisi'
const COMPITI = A.compiti

const REGOLE = `
CONTESTO
Riscrittura in Rust di InfoPanel (C#/WPF). Corsia «${A.corsia}». Lavori SOLO dentro ${R}, che è una copia di lavoro git con un suo ramo: come prima cosa fai cd lì, controlla con «git branch --show-current», e leggi la sezione «Riscrittura in Rust» in cima a CLAUDE.md e docs/rust-port/PIANO.md. Non entrare e non scrivere in altre copie di lavoro del repo. Il C# nelle cartelle InfoPanel* è riferimento in sola lettura. I documenti di analisi in ${D}/ descrivono il comportamento con riferimenti file:riga al C#: se un documento e il C# si contraddicono vince il C#, e lo scrivi tra le deviazioni. ${A.riferimenti}

REGOLE DI LAVORO
- Test prima del codice: scrivi il test, guardalo fallire, poi il minimo per farlo passare, poi riordina.
- Massimo 200 righe per file e 50 per funzione, tre livelli di annidamento. Niente unwrap/expect/panic fuori dai test (clippy li rifiuta), errori con thiserror e «?». Niente unsafe, salvo dove il compito lo autorizza in modo esplicito. Commento di documentazione su ogni elemento pubblico; nomi e commenti del codice in inglese.
- Il PC ha poca RAM e altre corsie stanno lavorando: una sola compilazione alla volta, sempre «-p <crate> -j 4», mai su tutto il workspace. Nessun comando in background. Non lanciare sub-agent.
- Librerie: prima di usarne una guarda la documentazione aggiornata con context7 (strumenti da caricare con ToolSearch) e dopo averla aggiunta esegui «cargo audit». Feature minime. Le versioni si dichiarano in [workspace.dependencies] del Cargo.toml alla radice della tua copia di lavoro.
- Il C# vero come oracolo: su questo PC c'è l'SDK .NET 8 («dotnet»). Quando serve un valore atteso (byte di un pacchetto, somma di controllo, blocco cifrato, testo formattato) non calcolarlo a mano: scrivi un piccolo programma console sotto tools/oracle/<nome>/ (net8.0, senza WPF), copiaci la funzione C# originale così com'è, eseguilo e usa il risultato. Il progetto dell'oracolo va committato. Una sola «dotnet build» alla volta. Nei test distingui nel nome o in un commento ciò che è osservato dall'oracolo da ciò che è dedotto dalla lettura.
- Controllo finale obbligatorio: «tests/run_all_tests.sh <crate>» deve finire con «TUTTO VERDE». Riporta le ultime righe vere del suo output. Se non riesci a renderlo verde, dillo: non dichiarare verde ciò che non lo è.
- Commit: solo i tuoi file, con percorsi espliciti (mai «git add -A»), messaggio in inglese in stile convenzionale, senza firme né Co-Authored-By. Non fare push. Non modificare il C# né i documenti di analisi.
${A.regole_extra}
`

const DEV_SCHEMA = {
  type: 'object',
  properties: {
    verde: { type: 'boolean', description: 'true solo se tests/run_all_tests.sh <crate> è finito con TUTTO VERDE' },
    output_controlli: { type: 'string', description: 'le ultime 15 righe vere del runner' },
    commit: { type: 'string', description: 'sha breve del commit, o vuoto' },
    righe_codice: { type: 'number' },
    righe_test: { type: 'number' },
    sintesi: { type: 'string', description: 'cosa è stato fatto, massimo 8 righe' },
    osservato_vs_dedotto: { type: 'string', description: "cosa è stato confermato dall'oracolo e cosa resta dedotto" },
    funzioni_inventario: { type: 'string', description: "ID dell'inventario dei documenti di analisi coperti da questo compito, e quelli lasciati fuori con il motivo" },
    deviazioni: { type: 'array', items: { type: 'string' }, description: 'punti in cui il documento era sbagliato o il compito è stato ristretto' },
    dubbi: { type: 'array', items: { type: 'string' } },
  },
  required: ['verde', 'output_controlli', 'commit', 'righe_codice', 'righe_test', 'sintesi', 'osservato_vs_dedotto', 'funzioni_inventario', 'deviazioni', 'dubbi'],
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
          prova: { type: 'string', description: 'ingresso concreto e uscita attesa contro ottenuta, o riferimento al C#/oracolo' },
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
COMPITO: revisione del lavoro fatto nel crate ${crate} dai compiti ${ids.join(', ')}, scritti da altri agenti. Concentrati sui file di quei compiti. Non modificare e non committare nulla: produci rilievi.

${deltaDa ? `È una ripassata: guarda soprattutto ciò che è cambiato da ${deltaDa} («git diff ${deltaDa} -- crates/${crate} tools/oracle») e cerca regressioni introdotte dalle correzioni.` : `Leggi il codice e i test, e i paragrafi dei documenti di analisi che i compiti citano:
${COMPITI.filter(c => ids.includes(c.id)).map(c => `- ${c.id} ${c.titolo}: ${c.fonti}`).join('\n')}`}

COSA CERCARE, in ordine di importanza
1. Infedeltà al C#: un ingresso per cui il Rust produce byte, testo o comportamento diversi. Non fermarti alla lettura: costruisci l'ingresso e provalo, con un test temporaneo o con l'oracolo in tools/oracle/ (puoi aggiungere casi ed eseguirlo, ma alla fine rimetti tutto com'era con «git checkout» e togliendo i tuoi file temporanei).
2. Perdita di dati o stati da cui non si esce: errori ingoiati, attese senza scadenza, risorse non chiuse, sequenze lasciate a metà.
3. Test che non provano ciò che dicono, valori attesi dedotti spacciati per osservati, casi limite assenti.
4. Parti del compito non fatte, e funzioni dell'inventario dichiarate coperte che non lo sono.
5. Violazioni delle regole del codice e difetti di progettazione che peseranno sulle fasi successive.
Esegui «tests/run_all_tests.sh ${crate}» e riporta l'esito.
Gravità: bloccante = dati persi, dispositivo che può restare bloccato, o uscita che il programma originale o l'hardware non accetterebbero; importante = comportamento diverso dall'originale visibile all'utente o parte del compito mancante; minore = il resto. Ogni rilievo deve avere una prova concreta: senza prova non scriverlo.`

const promptFix = (crate, rilievi) => `${REGOLE}
COMPITO: correggere i rilievi della revisione sul crate ${crate}.

RILIEVI
${JSON.stringify(rilievi, null, 1)}

Per ogni rilievo: prima verifica che sia vero riproducendo la prova (sul C#, sui documenti o con l'oracolo). Se è vero, scrivi il test che fallisce e poi correggi. Se non è vero, respingilo spiegando perché. I rilievi bloccanti e importanti vanno tutti trattati; quelli minori solo se la correzione è breve e sicura. Alla fine runner verde, commit, resoconto strutturato.`

async function sviluppa(t) {
  const r = await agent(promptDev(t, null), { label: `dev:${t.id} ${t.crate}`, phase: 'Sviluppo', model: 'sonnet', effort: t.effort || 'high', schema: DEV_SCHEMA })
  if (r && r.verde) return { compito: t.id, tentativi: 1, esito: r }
  log(`Compito ${t.id}: primo tentativo non verde, riprovo con più ragionamento`)
  const r2 = await agent(promptDev(t, r || { nota: 'nessun resoconto' }), { label: `dev:${t.id} ripresa`, phase: 'Sviluppo', model: 'sonnet', effort: 'xhigh', schema: DEV_SCHEMA })
  return { compito: t.id, tentativi: 2, esito: r2 || r }
}

async function revisiona(crate, ids) {
  const giri = []
  let deltaDa = null
  for (let giro = 1; giro <= 3; giro++) {
    const rev = await agent(promptRev(crate, ids, deltaDa), { label: `revisione:${crate} ${ids[0]}-${ids[ids.length - 1]} giro ${giro}`, phase: 'Revisione', model: 'opus', effort: 'high', schema: REV_SCHEMA })
    if (!rev) { giri.push({ giro, errore: 'revisore senza risposta' }); break }
    const gravi = rev.rilievi.filter(x => x.gravita !== 'minore')
    log(`Revisione ${crate} (${ids.join(', ')}) giro ${giro}: ${gravi.length} rilievi gravi, ${rev.rilievi.length - gravi.length} minori, runner ${rev.verde ? 'verde' : 'ROSSO'}`)
    if (!gravi.length && rev.verde) { giri.push({ giro, revisione: rev, passa: true }); return { crate, ids, passa: true, giri } }
    if (giro === 3) { giri.push({ giro, revisione: rev, passa: false }); break }
    const fix = await agent(promptFix(crate, rev.rilievi), { label: `correzioni:${crate} giro ${giro}`, phase: 'Correzioni', model: 'sonnet', effort: 'high', schema: FIX_SCHEMA })
    giri.push({ giro, revisione: rev, correzioni: fix })
    if (!fix || !fix.commit) break
    deltaDa = fix.commit + '~1'
  }
  return { crate, ids, passa: false, giri }
}

const sviluppo = []
const revisioni = []
let fermato = null

for (const g of A.gruppi) {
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
  if (!rev.passa) {
    const chiave = `${g.crate}:${g.ids.join(',')}`
    if ((A.accettati || []).includes(chiave)) { log(`Revisione di ${chiave} accettata dall'orchestratore con rilievi aperti`); continue }
    fermato = `revisione di ${g.crate} (${g.ids.join(', ')}) non superata dopo ${rev.giri.length} giri`
    break
  }
}

if (fermato) log(`FERMATO: ${fermato}`)
return { corsia: A.corsia, fermato, sviluppo, revisioni }
