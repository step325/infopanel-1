"""Nucleo del motore collegamenti: lettura della mappa, valori della fonte, segnaposto."""
import re
import tomllib
from pathlib import Path


class MappaRotta(Exception):
    """Errore della mappa o dei file che nomina (exit 2)."""


def trova_mappa(esplicita, partenza):
    """Risale da `partenza` fino alla radice git cercando collegamenti.toml."""
    if esplicita:
        p = Path(esplicita).resolve()
        if not p.is_file():
            raise MappaRotta(f"mappa non trovata: {p}")
        return p
    cartella = partenza.resolve()
    for d in [cartella, *cartella.parents]:
        if (d / "collegamenti.toml").is_file():
            return d / "collegamenti.toml"
        if (d / ".git").exists():
            break
    raise MappaRotta("collegamenti.toml non trovato risalendo fino alla radice git (usa --mappa)")


def carica(percorso):
    try:
        dati = tomllib.loads(percorso.read_text(encoding="utf-8"))
    except (tomllib.TOMLDecodeError, OSError) as e:
        raise MappaRotta(f"{percorso}: TOML non leggibile: {e}") from e
    if dati.get("versione") != 1:
        raise MappaRotta(f"{percorso}: versione della mappa non supportata (serve versione = 1)")
    return dati.get("concetto", [])


def compila(testo, contesto):
    try:
        return re.compile(testo)
    except re.error as e:
        raise MappaRotta(f"{contesto}: regex non valida «{testo}»: {e}") from e


def leggi(radice, rel, contesto):
    p = radice / rel
    if not p.is_file():
        raise MappaRotta(f"{contesto}: file non trovato: {rel}")
    return p.read_text(encoding="utf-8", errors="replace")


def valori(radice, c):
    """Valori del concetto: elenco fisso o letti dalla fonte (blocco inizio/fine + regex)."""
    f, cid = c.get("fonte", {}), c["id"]
    if "valori" in f:
        trovati = list(f["valori"])
    else:
        if "file" not in f or "regex" not in f:
            raise MappaRotta(f"{cid}: la fonte vuole 'valori' oppure 'file' e 'regex'")
        righe = leggi(radice, f["file"], f"{cid} (fonte)").splitlines()
        if "inizio" in f:
            ini = compila(f["inizio"], f"{cid} (inizio)")
            via = next((i for i, r in enumerate(righe) if ini.search(r)), None)
            if via is None:
                raise MappaRotta(f"{cid}: riga di inizio «{f['inizio']}» non trovata in {f['file']}")
            righe = righe[via + 1:]
        if "fine" in f:
            fin = compila(f["fine"], f"{cid} (fine)")
            fine = next((i for i, r in enumerate(righe) if fin.search(r)), len(righe))
            righe = righe[:fine]
        rx = compila(f["regex"], f"{cid} (regex)")
        trovati = [m.group(1) for r in righe for m in rx.finditer(r)]
    esclusi = set(f.get("escludi", []))
    unici = list(dict.fromkeys(v for v in trovati if v not in esclusi))
    if not unici:
        raise MappaRotta(f"{cid}: la fonte non ha dato nessun valore (regex o blocco da rivedere)")
    return unici


def camel(v, maiuscola):
    parti = v.split("_")
    testa = parti[0].capitalize() if maiuscola else parti[0]
    return testa + "".join(p.capitalize() for p in parti[1:])


def espandi(modello, v):
    for chiave, val in (("{valore_camel}", camel(v, False)), ("{Valore_camel}", camel(v, True)),
                        ("{VALORE}", v.upper()), ("{valore}", v)):
        modello = modello.replace(chiave, val)
    return modello
