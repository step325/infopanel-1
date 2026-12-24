#!/usr/bin/env python3
"""Mappa dei collegamenti (formato v1): controlla che ogni valore di una «cosa centrale»
compaia in tutti i suoi consumatori. Solo libreria standard, Python >= 3.11."""
import argparse
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from collegamenti_nucleo import MappaRotta, carica, compila, espandi, leggi, trova_mappa, valori  # noqa: E402


def glob_regex(pattern):
    """Glob con ** -> regex sul percorso relativo (per riconoscere un file senza scandire il repo)."""
    out, i = "", 0
    while i < len(pattern):
        if pattern.startswith("**/", i):
            out, i = out + "(?:.*/)?", i + 3
        elif pattern.startswith("**", i):
            out, i = out + ".*", i + 2
        else:
            ch = pattern[i]
            out += "[^/]*" if ch == "*" else "[^/]" if ch == "?" else re.escape(ch)
            i += 1
    return re.compile(out + r"\Z")


def e_glob(percorso):
    return any(ch in percorso for ch in "*?[")


def testo_consumatore(radice, cid, cons):
    if not e_glob(cons["file"]):
        return leggi(radice, cons["file"], f"{cid} · {cons['nome']}")
    file_ = [p for p in radice.glob(cons["file"]) if p.is_file()]
    if not file_:
        raise MappaRotta(f"{cid} · {cons['nome']}: il glob «{cons['file']}» non trova nessun file")
    return "\n".join(p.read_text(encoding="utf-8", errors="replace") for p in file_)


def controlla_consumatore(radice, c, cons, vals):
    cid, nome = c["id"], cons.get("nome", cons.get("file", "?"))
    cons = {**cons, "nome": nome}
    ecc = cons.get("eccezioni", {})
    for orfano in (v for v in ecc if v not in vals):
        raise MappaRotta(f"{cid} · {nome}: l'eccezione «{orfano}» non è più un valore della fonte "
                         f"(toglila da [concetto.consumatore.eccezioni])")
    testo = testo_consumatore(radice, cid, cons)
    manca = []
    for v in (x for x in vals if x not in ecc):
        cerca = espandi(cons.get("cerca", "{valore}"), v)
        if cons.get("regex"):
            ok = compila(cerca, f"{cid} · {nome}").search(testo)
        else:
            ok = cerca in testo
        if not ok:
            manca.append((v, cerca))
    return manca


def verifica(radice, concetti):
    """Ritorna le righe dei mancanti (vuoto = tutto torna)."""
    righe = []
    for c in concetti:
        vals = valori(radice, c)
        for cons in c.get("consumatore", []):
            for v, cerca in controlla_consumatore(radice, c, cons, vals):
                righe.append(
                    f"MANCA  concetto «{c['id']}» · valore «{v}» · consumatore «{cons['nome']}» · "
                    f"file {cons['file']}\n       aggiungi «{cerca}» in quel file, oppure dichiara "
                    f"l'eccezione: [concetto.consumatore.eccezioni] {v} = \"motivo\" (nella mappa)")
    return righe


def tocca(radice, rel, c):
    """Ruolo del file rispetto al concetto: 'fonte', 'consumatore' o None."""
    if c.get("fonte", {}).get("file") == rel:
        return "fonte"
    for cons in c.get("consumatore", []):
        if cons["file"] == rel or (e_glob(cons["file"]) and glob_regex(cons["file"]).match(rel)):
            return "consumatore"
    return None


def promemoria(radice, concetti, file_):
    p = Path(file_)
    p = (p if p.is_absolute() else Path.cwd() / p).resolve()
    try:
        rel = p.relative_to(radice.resolve()).as_posix()
    except ValueError:
        return []
    blocchi = []
    for c in concetti:
        ruolo = tocca(radice, rel, c)
        if not ruolo:
            continue
        try:
            vals = ", ".join(valori(radice, c))
        except MappaRotta as e:
            vals = f"(non leggibili: {e})"
        elenco = "\n".join(f"  - {k['nome']}: {k['file']}" for k in c.get("consumatore", []))
        blocchi.append(f"Collegamenti [{c['id']}], hai toccato la {ruolo}: {c.get('quando', c.get('descrizione', ''))}.\n"
                       f"Valori: {vals}\nDa controllare:\n{elenco}")
    return blocchi


def main(argv=None):
    comune = argparse.ArgumentParser(add_help=False)
    comune.add_argument("--mappa", help="percorso di collegamenti.toml (default: risale dalla cartella corrente)")
    ap = argparse.ArgumentParser(description=__doc__)
    sub = ap.add_subparsers(dest="cmd", required=True)
    sub.add_parser("verifica", parents=[comune])
    sub.add_parser("promemoria", parents=[comune]).add_argument("file")
    sub.add_parser("valori", parents=[comune]).add_argument("id")
    a = ap.parse_args(argv)
    try:
        mappa = trova_mappa(a.mappa, Path.cwd())
        radice, concetti = mappa.parent, carica(mappa)
        if a.cmd == "promemoria":
            blocchi = promemoria(radice, concetti, a.file)
            if blocchi:
                print("\n\n".join(blocchi))
            return 0
        if a.cmd == "valori":
            c = next((c for c in concetti if c.get("id") == a.id), None)
            if c is None:
                raise MappaRotta(f"concetto «{a.id}» non presente nella mappa")
            print("\n".join(valori(radice, c)))
            return 0
        righe = verifica(radice, concetti)
    except MappaRotta as e:
        print(f"MAPPA ROTTA: {e}", file=sys.stderr)
        return 2
    print("\n".join(righe) if righe else f"Collegamenti ok ({len(concetti)} concetti).")
    return 1 if righe else 0


if __name__ == "__main__":
    sys.exit(main())
