# Collaudo di InfoPanel in Rust

Grazie di provarlo. Questo foglio dice, passo per passo, che cosa fare, che cosa devi vedere e che cosa annotare. Il programma è in inglese: le parole in grassetto sono quelle che vedi sullo schermo. I codici fra parentesi servono a noi: ignorali.

## Che cosa serve

- Un PC con Windows 10 o 11 a 64 bit, con un utente amministratore.
- Il file `infopanel-rs-windows-x64.zip`. Non serve installare .NET: è già dentro, insieme alle DLL di Visual C++.
- Facoltativi, per le parti che li riguardano: HWiNFO, PawnIO, ffmpeg, un pannello USB, un secondo monitor, un telefono sulla stessa rete.
- Se hai già l'InfoPanel originale, meglio: proviamo anche la copia dei tuoi dati.

## Quanto tempo ci vuole

Il giro base (passi 1-18, 41-46) circa un'ora. Sensori, pannelli USB e plugin: un'altra ora, secondo quello che hai. I passi di sicurezza in fondo sono facoltativi, circa 20 minuti. Si può fare a pezzi: non serve tutto in una volta.

## Come annotare

In fondo c'è la tabella passo / esito / note. Come esito scrivi `ok`, `no` oppure `saltato`. Se è `no`, scrivi nelle note che cosa è successo, manda uno screenshot e i log (vedi il LEGGIMI, «mandarci i log»). Un passo che non capisci è anche quello un risultato: scrivilo.

## Installazione e primo avvio

Attenzione: se farai anche il passo facoltativo S7, fallo adesso, prima del passo 1.

### 1. Scompattare
Fai: tasto destro sullo zip, «Estrai tutto», per esempio nella cartella Download. Chiudi l'InfoPanel originale se è aperto.
Vedi: una sola cartella `infopanel-rs` con dentro `infopanel-rs.exe`, `LEGGIMI.txt` e le altre.
Annota: se l'antivirus toglie o blocca qualcosa.

### 2. Primo avvio
Fai: doppio clic su `infopanel-rs.exe` (senza clic destro).
Vedi: l'avviso di Windows su un programma non firmato («Ulteriori informazioni», «Esegui comunque»), poi la richiesta di conferma da amministratore; dopo «Sì» si aprono la finestra del programma e i profili attivi sul desktop; una finestra nera può comparire per un attimo e chiudersi da sola. Nella barra delle applicazioni e sul file `infopanel-rs.exe` c'è l'icona di InfoPanel. Se sul PC manca il driver PawnIO compare anche la domanda «PawniO is not installed»: per ora rispondi **Cancel** (ci torniamo al passo 21).
Annota: se manca la richiesta di conferma, se compare un errore su una DLL mancante, se resta aperta una finestra nera, se l'icona è un'altra, quanti secondi ci mette. (UI-02, 11-39, 12-40, 11-44)

### 3. I tuoi dati copiati
Fai: apri la pagina **Profiles** e confronta con l'originale.
Vedi: gli stessi profili, con le stesse immagini. L'originale non è cambiato. **Run on startup** (pagina **Settings**) è spento anche se nell'originale era acceso. Senza l'originale vedi un solo profilo, «Profile 1», con due scritte.
Annota: profili mancanti o disegnati in modo diverso (due screenshot, originale e nuovo, sono l'ideale).

### 4. Secondo avvio
Fai: con il programma aperto, riduci a icona la finestra e fai di nuovo doppio clic su `infopanel-rs.exe`.
Vedi: dopo la conferma torna la finestra già aperta; non ne compaiono due.
Annota: se compaiono due programmi o una domanda. (11-07)

### 5. Le pagine e la cartella dei dati
Fai: apri una per una le pagine del menu, ridimensiona la finestra; in **Settings**, in fondo, sotto **Application Data** premi **Open Folder**.
Vedi: tutte le pagine si aprono; il pulsante apre in Esplora file la cartella `infopanel-rs` dei tuoi dati.
Annota: pagine vuote, scritte tagliate o sfocate. (12-01, UI-111)

## Profili sul desktop

Per questi passi usa un profilo con lo sfondo in parte trasparente (in **Profiles**, **New Profile**, colore di sfondo con trasparenza al massimo, e **Active** acceso).

### 6. Trasparenza e clic
Fai: metti il profilo sopra un'altra finestra; clicca dove il profilo è vuoto.
Vedi: nessun bordo né titolo; dove è vuoto si vede sotto e il clic arriva alla finestra sotto; dove è semitrasparente si intravede il desktop; il contenuto si aggiorna.
Annota: rettangoli neri, clic che non passa, sfarfallio. (03-60, 10-01, 10-02, 12-04, 12-07)

### 7. Sempre sopra
Fai: accendi e spegni **Topmost** nel profilo; premi Alt+Tab.
Vedi: resta sopra le altre finestre solo con **Topmost** acceso; non compare mai in Alt+Tab né nella barra delle applicazioni.
Annota: il contrario. (10-06, 10-07, 12-05, 12-06)

### 8. Spostare
Fai: con **Drag** acceso, trascina il profilo col tasto sinistro, anche contro bordi e angoli e, se hai due monitor, dall'uno all'altro. Chiudi e riapri il programma.
Vedi: Windows non lo «aggancia» ai bordi; dopo il riavvio è dove l'hai lasciato.
Annota: salti o posizioni perse. (10-08, 10-10)

### 9. Ridimensionare
Fai: con **Resize** acceso, porta il mouse sul bordo (ultimi 10 punti) e tira dai quattro lati. Poi scrivi una larghezza più grande dello schermo, per esempio 3000.
Vedi: il puntatore cambia sul bordo e il profilo cambia misura; quello più grande dello schermo si apre alla misura chiesta.
Annota: la misura che ottieni. (10-09, 10-11)

### 10. Più profili insieme
Fai: accendi **Active** su due o tre profili.
Vedi: ognuno al suo posto con il suo contenuto; si spostano senza scatti anche se uno è pieno di grafici.
Annota: finestre bloccate o lente. (10-22, 10-23)

### 11. Monitor (se ne hai due)
Fai: nella scheda del profilo apri l'elenco **Display**, scegli l'altro monitor; premi **Reset window position** e poi **Fill screen**. Accendi **Strict window matching**, spegni o stacca quel monitor e riattaccalo; cambia la risoluzione.
Vedi: l'elenco mostra il nome commerciale di ogni monitor; la finestra va nell'angolo del monitor scelto; **Reset window position** la riporta sul principale; **Fill screen** copre tutto il monitor; con **Strict window matching** sparisce quando il monitor manca e torna quando ricompare.
Annota: nomi sbagliati, finestre finite fuori posto. (04-41, 10-05, 10-16, 10-17, 10-18, 10-19, 10-20, 10-21, UI-47)

### 12. Schermi con scala diversa
Fai: se hai due monitor con scale diverse (per esempio 100% e 150%), porta un profilo dall'uno all'altro e guarda anche la finestra del programma.
Vedi: il profilo resta della stessa misura in pixel e tutto è nitido.
Annota: sfocature o misure che cambiano; le scale che usi. (10-13, 11-40, 12-08, UI-03)

## Editor

### 13. Modificare un profilo
Fai: pagina **Design**, scegli il profilo, **+ Text** e **+ Shape**, spostali trascinando sulla tela e con le frecce, **Undo**, **Redo**, **Save**. Riavvia il programma.
Vedi: le modifiche restano dopo il riavvio.
Annota: cose che non si muovono o si salvano male. Non è un errore: un semplice clic su un elemento di un gruppo non lo toglie dal gruppo (l'originale sì).

### 13 bis. Campi numerici
Fai: in **Design** aggiungi due **+ Text** e seleziona il primo. Nella casella **Fixed Width** scrivi 300 e clicca subito altrove, sul secondo elemento dell'elenco; poi torna sul primo. In **Position X** usa le frecce su e giù della tastiera, poi i pulsanti + e - accanto alla casella, e tienine premuto uno per qualche secondo. Muovi il cursore **Rotation °**. Infine in **Profiles**, nella casella **Global Font Scale**, scrivi 50 e premi Tab; dopo aver guardato rimetti 1.
Vedi: il 300 è rimasto sul primo elemento e il secondo non è cambiato; ogni pressione cambia il numero di un passo e tenendo premuto continua da solo; il testo sulla tela segue; il cursore lo ruota; il 50 diventa 10, che è il massimo.
Annota: numeri persi, che saltano, finiti sull'elemento sbagliato o fuori dai limiti.

### 14. Modificare direttamente sul desktop
Fai: con la pagina **Design** aperta, premi la rotellina del mouse su un elemento del profilo sul desktop, poi trascinalo col tasto sinistro. Riprova con la finestra del programma ridotta a icona.
Vedi: l'elemento si seleziona e si sposta. Ridotta a icona va a scatti (circa 10 al secondo): è noto.
Annota: se gli scatti ti danno fastidio. (10-34, 10-37)

### 15. Elenco dei caratteri
Fai: con un profilo con testo acceso sul desktop, in **Profiles** apri **Default Font Family**, scorri e scegli un carattere. Prova anche `Bahnschrift` in grassetto su un testo.
Vedi: nessun blocco né chiusura; il testo resta visibile.
Annota: chiusure improvvise (manda il file `crash-`); differenze di larghezza con l'originale.

### 16. Video
Fai: senza ffmpeg, in **Design** premi **+ Image**, poi **Select Media** e scegli un video mp4. Poi chiudi, copia `ffmpeg.exe` e `ffprobe.exe` accanto a `infopanel-rs.exe` (vedi LEGGIMI) e riavvia.
Vedi: prima un segnaposto al posto del video, il resto funziona; dopo, il video gira in ciclo, senza audio.
Annota: il formato del file, se va a scatti, quanto lavora il processore. (11-45)

### 17. Un'immagine «cattiva»
Fai: con Blocco note crea un file `cattiva.svg` con dentro esattamente le righe qui sotto (copia tutto: sotto i 512 caratteri il programma, come l'originale, non lo riconosce), poi aggiungilo con **+ Image** e **Select Media**.

```
<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="1000">
<path d="M0 500C1000 0 0 0 1000 500" stroke="#fff" stroke-width="1000" stroke-dasharray="0.002" fill="none"/>
<path d="M0 500C1000 0 0 0 1000 500" stroke="#fff" stroke-width="1000" stroke-dasharray="0.002" fill="none"/>
<path d="M0 500C1000 0 0 0 1000 500" stroke="#fff" stroke-width="1000" stroke-dasharray="0.002" fill="none"/>
<path d="M0 500C1000 0 0 0 1000 500" stroke="#fff" stroke-width="1000" stroke-dasharray="0.002" fill="none"/>
<path d="M0 500C1000 0 0 0 1000 500" stroke="#fff" stroke-width="1000" stroke-dasharray="0.002" fill="none"/>
</svg>
```

Vedi: il programma resta aperto e risponde; l'immagine può non comparire; nessuna finestra di errore di Windows.
Annota: qualunque blocco o finestra di errore.

## Sensori

### 18. Elenco dei sensori da mandare
Fai: in un prompt aperto come amministratore, i comandi `--dump-sensors` e `--list-devices` del LEGGIMI.
Vedi: due file di testo in `C:\Utenti\Pubblica`.
Annota: mandaci i file (l'elenco dei dispositivi contiene numeri di serie: toglili se preferisci). (12-22)

### 19. HWiNFO
Fai: apri HWiNFO con «Shared Memory Support» accesa; in **Design** apri la scheda **HWiNFO** e aggiungi al profilo un valore. Poi chiudi HWiNFO, aspetta mezzo minuto e riaprilo. Spegni e riaccendi anche solo la memoria condivisa.
Vedi: compaiono i tuoi sensori e i valori si aggiornano; a HWiNFO chiuso si fermano o spariscono, poi ripartono da soli. I sensori dei profili copiati funzionano.
Annota: valori fermi, sensori che non si ritrovano. (04-01, 04-04, 12-29)

### 20. HWiNFO da un altro PC (solo se lo usi già)
Fai: collega in HWiNFO un PC remoto.
Vedi: entro pochi secondi compaiono anche i suoi sensori.
Annota: quanto ci mettono. (04-02)

### 21. LibreHardwareMonitor senza il driver
Fai: con PawnIO non installato, chiudi e riapri il programma. In **Settings** l'interruttore **Enable LibreHardwareMonitor** è già acceso (se l'avevi spento nell'originale, accendilo e riavvia).
Vedi: a ogni avvio la domanda su PawnIO; **Open download page** apre il sito ufficiale nel browser, **Cancel** la chiude.
Annota: se PawnIO c'era già ed è aggiornato la domanda non deve comparire; se è vecchio compare «PawniO is outdated»: annota la versione. (04-14, 04-16)

### 22. LibreHardwareMonitor con il driver
Fai: a programma aperto installa PawnIO dal sito ufficiale; in **Settings** premi **Check Status**.
Vedi: lo stato dice che è installato; nella scheda **Libre** della pagina **Design** compaiono temperature, ventole, tensioni e dischi veri, senza riavviare.
Annota: sensori che mancano rispetto all'originale. (04-08, 04-14, 04-17, 12-44)

### 23. Dischi e riaccensioni
Fai: spegni e riaccendi **Storage Monitoring**, cambia più volte **Storage Polling Interval**, spegni e riaccendi **Enable LibreHardwareMonitor**. Guarda Gestione attività, scheda Dettagli.
Vedi: c'è sempre al massimo un `InfoPanel.Sensors.Libre.exe` e i valori tornano.
Annota: processi doppi o valori persi; dopo quanto si aggiornano i dischi. (04-09, 04-12)

### 24. LibreHardwareMonitor aperto da te (l'altro modo)
Fai: apri il programma LibreHardwareMonitor, accendi «Options», «Remote Web Server», «Run», senza password; in InfoPanel accendi **Read an external LibreHardwareMonitor** con **Address of the external program** `127.0.0.1:8085`.
Vedi: l'aiutante sparisce da Gestione attività e i sensori arrivano dal programma esterno.
Annota: sensori che non tornano. (12-44)

## Pannelli USB (se ne hai)

Chiudi l'InfoPanel originale. Scrivi nelle note il modello del pannello.

### 25. Trovare il pannello
Fai: pagina **USB Panels**, accendi la famiglia giusta, premi **Discover Devices** due volte.
Vedi: il pannello compare una volta sola, con modello e posizione giusti (certi Thermalright si chiamano «Unknown» finché non li accendi); quelli già salvati dall'originale vengono ritrovati.
Annota: modello e porta (USB o COM) scritti dal programma, o che non compare. (05-03, 05-04, 05-05, 06-05, 06-07, 07-17, 07-18, 07-19, 07-20, 07-21, 07-22, 12-22)

### 26. Avviso del driver
Fai: solo se il pannello Thermalright non ha il driver WinUSB (non cambiare driver apposta): premi **Discover Devices**. Se hai un BeadaPanel, premi il collegamento **BeadaTools**.
Vedi: per una decina di secondi l'avviso «Wrong USB Driver» con il nome del driver e il consiglio di usare Zadig; il collegamento apre il sito di BeadaTools.
Annota: il nome del driver scritto. (06-09, 06-10, UI-76, UI-77)

### 27. Il pannello disegna
Fai: scegli il profilo, accendi **Enabled**; prova rotazione e luminosità. Lascialo acceso 10 minuti.
Vedi: il pannello mostra il profilo, dritto, con i colori giusti, e la scheda dice «Panel is running» con i fotogrammi al secondo.
Annota: fotogrammi al secondo, strisce, colori invertiti, blocchi. (06-38, 06-62, 07-37, 12-19, 12-20, 12-21, 12-23)

### 28. Sospensione
Fai: con il pannello acceso, sospendi il PC e risveglialo. Poi ripeti con la finestra di scelta file aperta (**Profiles**, **Import Profile**) e chiudila dopo il risveglio.
Vedi: il pannello si spegne e riparte da solo circa un secondo dopo il risveglio; nel secondo caso riparte quando chiudi la finestra di scelta.
Annota: pannello che resta spento o acceso. (11-05, UI-10, 05-24, 06-32, 07-05)

### 29. Spegnere il PC
Fai: con il pannello acceso, cambia un'impostazione e subito esci da Windows o spegni.
Vedi: il pannello si spegne, Windows non si lamenta del programma e al riavvio l'impostazione c'è.
Annota: il contrario. (11-06, UI-11, 05-25, 06-33, 07-06)

## Plugin

### 30. Quelli inclusi
Fai: pagina **Plugins**, controlla che l'interruttore **Enabled** sia acceso sui due inclusi (di solito lo è già: se è spento, accendilo); in **Design**, scheda **Plugins**, aggiungi un loro valore al profilo. In Gestione attività guarda i processi.
Vedi: compaiono CPU e memoria di ciascuno (simili a quelle di Gestione attività) e i valori; un `InfoPanel.Plugins.Host.exe` per ogni plugin acceso; nessuna finestra di console in più. Partono entro mezzo minuto. Non deve restare aperta nessuna finestra nera, nemmeno dopo aver ridotto il programma a icona vicino all'orologio.
Annota: «Failed», «Still starting...», valori mancanti. (P08-09, P08-10, P08-12, P08-42, 11-53, 12-25, UI-83)

### 31. I loro log
Fai: in un prompt da amministratore: `dir /s C:\ProgramData\infopanel-rs\hosts`. Non aprire quella cartella da Esplora file premendo «Continua»: ne cambierebbe i permessi.
Vedi: un file `plugin-host-...log` per ogni plugin acceso.
Annota: se mancano. (11-27)

### 32. Aggiungerne uno
Fai: scheda **Discover**, scegli un plugin che ti interessa e premi **Show releases**; aspetta che compaia l'ultima versione, poi premi **Install**. Poi premi **Open Plugins Folder**.
Vedi: il plugin compare fra i tuoi e parte; il pulsante apre `C:\ProgramData\infopanel-rs\plugins`.
Annota: quale plugin, errori. (P08-02, P08-57, UI-90)

### 33. Da un file ZIP, e aggiornamento
Fai: **Import Plugin** e scegli lo ZIP di un plugin (anche di quelli che usavi nell'originale). Se hai uno ZIP di una versione più nuova di un plugin acceso, importalo sopra.
Vedi: il plugin si installa e parte; con l'aggiornamento riparte nella versione nuova.
Annota: versioni e messaggi. (P08-43, P08-45)

### 34. Configurazione e Reload
Fai: su un plugin che ha **Open Config File**, premilo; cambia un valore, salva, premi **Reload**. Per un plugin aggiunto apri l'editor come amministratore.
Vedi: si apre il file nel programma associato; dopo **Reload** il plugin usa il valore nuovo.
Annota: se non si apre o non si salva. (P08-40, UI-86)

### 35. Immagini dei plugin (solo se uno le offre)
Fai: aggiungi al profilo l'immagine che il plugin offre nella scheda **Plugins** dell'editor; cambiane la misura più volte di seguito.
Vedi: l'immagine si muove, senza strappi e con i colori giusti, anche dopo i ridimensionamenti.
Annota: immagine ferma, nera o strappata. (P08-22, P08-23, P08-24, 12-28)

### 36. Chiusura forzata
Fai: con plugin, Libre e un video accesi, in Gestione attività termina `infopanel-rs.exe`.
Vedi: entro pochi secondi spariscono anche `InfoPanel.Plugins.Host.exe`, `InfoPanel.Sensors.Libre.exe`, `infopanel-svg.exe` e `ffmpeg.exe`.
Annota: quali restano. (P08-11, P08-28, 12-27)

## Tasti globali e profili per programma

### 37. Tasti del cronometro
Fai: aggiungi a un profilo il valore del cronometro (come al passo 30); pagina **Plugins**, plugin StopWatch acceso, sotto **Global hotkeys** clicca il riquadro di **Start** e premi per esempio Ctrl+Alt+S; fallo anche per **Stop** e **Reset**. Con un altro programma in primo piano, premi le combinazioni. Poi prova nel riquadro un tasto con AltGr, uno del tastierino, uno col tasto Windows e Alt+F4.
Vedi: il cronometro parte, si ferma e si azzera; il riquadro mostra la combinazione premuta davvero; Alt+F4 nel riquadro non chiude il programma.
Annota: combinazioni scritte diverse da quelle premute, la tua tastiera. (UI-79, UI-91, P08-36, 10-31, 12-33)

### 38. Tasti per i pannelli (se ne hai)
Fai: pagina **USB Panels**, in fondo **Global Hotkeys**: scegli combinazione, pannello e profilo, **Add**. Premila. Prova anche una combinazione già usata da un altro programma.
Vedi: il pannello cambia profilo; quella occupata risulta «(not registered)».
Annota: il contrario. (UI-78, 10-30, 10-33, 05-17, 06-29, 07-12)

### 39. Profilo per un programma
Fai: **Settings**, **Enable program-specific panels**; in un profilo con **Active** acceso scrivi `notepad` in **Trigger apps**. Apri Blocco note, poi un altro programma.
Vedi: il profilo compare solo con Blocco note in primo piano.
Annota: ritardi o mancata comparsa. (UI-62, 10-26)

## Pagina web

### 40. Dal telefono
Fai: in **Settings** scegli in **Listen IP** l'indirizzo del tuo PC nella rete di casa, **Listen Port** 8080, poi accendi **Enable webserver**. Dal telefono apri `http://INDIRIZZO:8080` (con i numeri, non col nome del PC).
Vedi: Windows può chiedere il permesso al firewall (consenti per le reti private); la pagina elenca i profili e toccandone uno lo vedi aggiornarsi.
Annota: gli indirizzi proposti, se ne manca uno. (11-17)

## Icona, chiusura, avvio con Windows

### 41. Icona vicino all'orologio
Fai: con **Minimize to tray** acceso, riduci a icona; clicca l'icona; tasto destro e prova le voci, fra cui **Open**. In Gestione attività riavvia «Esplora risorse». Poi accendi **Start minimised**, chiudi il programma e riaprilo; ripeti con **Minimize to tray** spento.
Vedi: la finestra sparisce e torna; il menu porta alle pagine; dopo il riavvio di Esplora l'icona ricompare. Con **Start minimised** il programma parte senza finestra: con **Minimize to tray** acceso c'è solo l'icona vicino all'orologio, con **Minimize to tray** spento è ridotto nella barra delle applicazioni.
Annota: icona che manca, finestra che non torna. Alla fine spegni **Start minimised**. (UI-21, UI-23, UI-25, UI-26, UI-27, UI-28, CFG-12, 12-32)

### 42. Chiusura
Fai: menu dell'icona, **Exit**. Poi riapri e chiudi con la X (con **Close to minimize** spento). Infine riapri, accendi **Close to minimize** e chiudi con la X.
Vedi: nei primi due casi spariscono finestra, profili e icona, e in Gestione attività non resta niente del programma; con **Close to minimize** acceso la X riduce soltanto la finestra e il programma resta aperto. Alla fine spegni **Close to minimize**.
Annota: processi rimasti.

### 43. Avvio con Windows
Fai: chiudi il programma con **Exit** dall'icona vicino all'orologio (deve sparire anche l'icona), COPIA la cartella `infopanel-rs` in `C:\Program Files`, avvialo da lì; in **Settings** accendi **Run on startup**, con **Startup delay (secs):** 30. Esci da Windows e rientra.
Vedi: l'interruttore resta acceso; dopo circa 30 secondi il programma parte da solo, senza chiedere conferma.
Annota: messaggio di rifiuto (copialo), richieste di conferma, tempo effettivo. (11-41, UI-16, UI-15, CFG-10, 12-35)

### 44. Cambi ripetuti
Fai: accendi e spegni subito **Run on startup** più volte, cambia il ritardo, lascialo acceso. Apri «Utilità di pianificazione» e cerca l'attività `infopanel-rs`.
Vedi: l'attività corrisponde all'ultima scelta (presente o no, con quel ritardo).
Annota: il contrario. Alla fine lascialo come preferisci.

### 45. Aggiornamenti
Fai: pagina **Updates**, **Check for updates**.
Vedi: per ora dice che non ci sono aggiornamenti (non abbiamo ancora pubblicato versioni), oppure che non riesce a controllare: annota quale dei due. La notifica con il rimando alla pagina si proverà con la prima pubblicazione.
Annota: errori di rete o notifiche inattese. (11-32, UI-100, 12-36)

### 46. I log
Fai: pagina **Logs**, **Open Folder**; apri l'ultimo file.
Vedi: le righe dall'avvio; nessuna password.
Annota: righe con «ERR» o «FTL» e file `crash-`: mandaceli. Cerca anche nel file le parole `does not refuse the junctions`: scrivi se la riga c'è o no (ci dice se il tuo Windows ha una protezione che il programma usa).

## Passi facoltativi di sicurezza (per chi se la sente)

«Prompt normale» vuol dire Prompt dei comandi aperto SENZA «Esegui come amministratore». Se uno di questi comandi riesce invece di dire «Accesso negato», scrivilo: è importante; poi annulla a mano quello che hai fatto.

### S1. Cartella sotto Program Files accettata
È il passo 43: scrivi nella tabella che **Run on startup** è rimasto acceso.

### S2. Cartella sul Desktop rifiutata
Fai: con l'avvio con Windows acceso dal passo 43, chiudi il programma, copia la cartella sul Desktop e avvia quella copia; poi prova ad accendere **Run on startup**.
Vedi: già all'avvio l'avviso «InfoPanel no longer starts with Windows», che dice che la cartella «is not in a folder of its own under Program Files» e di copiarla lì; l'interruttore è spento e l'attività è tolta. Se lo riaccendi compare lo stesso motivo e si rispegne. Dopo, riaccendilo dalla copia in Program Files.
Annota: i messaggi.

### S3. Permessi allargati
Fai: con l'avvio con Windows acceso, in `C:\Program Files\infopanel-rs`, Proprietà, Sicurezza, Modifica: a «Users» dai «Modifica». Riavvia il programma. Alla fine togli di nuovo il permesso.
Vedi: l'avviso «InfoPanel no longer starts with Windows», l'interruttore spento e l'attività sparita.
Annota: il messaggio.

### S4. Apertura con i diritti normali
Fai: premi **Open Folder** nella pagina **Logs** (o **Open Config File**), apri un file di testo dalla finestra comparsa; in Gestione attività, Dettagli, aggiungi la colonna «Con privilegi elevati».
Vedi: il programma che ha aperto il file ha «No».
Annota: il contrario.

### S5. Cartella dei plugin in esecuzione
Fai: dopo l'avvio di un plugin, in un prompt normale: `dir C:\ProgramData\infopanel-rs` e poi `echo prova > C:\ProgramData\infopanel-rs\hosts\prova.txt`.
Vedi: la cartella `hosts` esiste; la scrittura dà «Accesso negato».

### S6. Niente sostituzioni
Fai, in un prompt normale: `ren C:\ProgramData\infopanel-rs altro` e `reg add HKLM\SOFTWARE\infopanel-rs /v prova /d 1 /f`.
Vedi: «Accesso negato» per entrambi.

### S7. Cartella preparata da altri (da fare PRIMA del passo 1)
Solo se il programma non è mai stato avviato su questo PC. Fai, in un prompt normale: `mkdir C:\ProgramData\infopanel-rs`. Poi fai i passi 1-3 e apri la pagina **Plugins**.
Vedi: un avviso che la cartella non creata dal programma è stata messa da parte come `infopanel-rs.set-aside-1`; il programma funziona.
Annota: il messaggio.

### S8. Dopo un riavvio del PC
Fai: con un plugin acceso, riavvia il PC e riapri il programma. Poi premi **Reload** sul plugin e chiudi e riapri il programma.
Vedi: il plugin parte ogni volta, senza rifiuti per la cartella o per il proprietario dei file, e nessuna nuova cartella `set-aside` in `C:\ProgramData`.
Annota: il messaggio sulla scheda del plugin.

## Tabella degli esiti (da rimandarci)

PC: ______ Windows: ______ Monitor e scale: ______ Pannello: ______ Versione (ultima riga del LEGGIMI): ______

| Passo | Esito | Note |
|---|---|---|
| 1 | | |
| 2 | | |
| 3 | | |
| 4 | | |
| 5 | | |
| 6 | | |
| 7 | | |
| 8 | | |
| 9 | | |
| 10 | | |
| 11 | | |
| 12 | | |
| 13 | | |
| 13 bis | | |
| 14 | | |
| 15 | | |
| 16 | | |
| 17 | | |
| 18 | | |
| 19 | | |
| 20 | | |
| 21 | | |
| 22 | | |
| 23 | | |
| 24 | | |
| 25 | | |
| 26 | | |
| 27 | | |
| 28 | | |
| 29 | | |
| 30 | | |
| 31 | | |
| 32 | | |
| 33 | | |
| 34 | | |
| 35 | | |
| 36 | | |
| 37 | | |
| 38 | | |
| 39 | | |
| 40 | | |
| 41 | | |
| 42 | | |
| 43 | | |
| 44 | | |
| 45 | | |
| 46 | | |
| S1 | | |
| S2 | | |
| S3 | | |
| S4 | | |
| S5 | | |
| S6 | | |
| S7 | | |
| S8 | | |
