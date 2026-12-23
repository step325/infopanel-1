#!/usr/bin/env python3
"""Registro delle funzioni inventariate nei documenti di analisi.

Uso:
  tools/inventario.py estrai   crea docs/rust-port/inventario.csv (non sovrascrive gli stati già messi)
  tools/inventario.py stato    conta le funzioni per zona e per stato; esce con 1 se restano «da-fare»
"""
import csv
import re
import sys
from pathlib import Path

RADICE = Path(__file__).resolve().parent.parent
ANALISI = RADICE / "docs" / "rust-port" / "analisi"
REGISTRO = RADICE / "docs" / "rust-port" / "inventario.csv"
CAMPI = ["zona", "id", "funzione", "stato", "nota"]
STATI = {"da-fare", "fatta", "rimandata", "solo-windows"}


def righe_inventario(testo):
    """Restituisce le coppie (id, funzione) della sezione 4 di un documento."""
    dentro = False
    for riga in testo.splitlines():
        if riga.startswith("## "):
            dentro = riga.startswith("## 4.")
            continue
        if not dentro or not riga.startswith("|"):
            continue
        celle = [c.strip() for c in riga.strip().strip("|").split("|")]
        if len(celle) < 2 or celle[0] in ("ID", "#", "") or set(celle[0]) <= set("-: "):
            continue
        ident = celle[0].strip("`* ")
        if not re.match(r"^[A-Za-z0-9]+[-.][A-Za-z0-9.-]+$", ident):
            continue
        yield ident, celle[1]


def estrai():
    """Unisce gli inventari dei documenti al registro, conservando stati e note esistenti."""
    vecchie = {}
    if REGISTRO.exists():
        with REGISTRO.open(newline="", encoding="utf-8") as f:
            vecchie = {(r["zona"], r["id"]): r for r in csv.DictReader(f, delimiter=";")}
    righe = []
    for doc in sorted(ANALISI.glob("[0-9][0-9]-*.md")):
        zona = doc.name[:2]
        for ident, funzione in righe_inventario(doc.read_text(encoding="utf-8")):
            prima = vecchie.get((zona, ident), {})
            righe.append({
                "zona": zona, "id": ident, "funzione": funzione,
                "stato": prima.get("stato", "da-fare"), "nota": prima.get("nota", ""),
            })
    with REGISTRO.open("w", newline="", encoding="utf-8") as f:
        scrittore = csv.DictWriter(f, CAMPI, delimiter=";", lineterminator="\n")
        scrittore.writeheader()
        scrittore.writerows(righe)
    sys.stdout.write(f"{len(righe)} funzioni in {REGISTRO.relative_to(RADICE)}\n")


def stato():
    """Stampa i conteggi e segnala stati non validi o funzioni ancora da fare."""
    with REGISTRO.open(newline="", encoding="utf-8") as f:
        righe = list(csv.DictReader(f, delimiter=";"))
    non_validi = [r for r in righe if r["stato"] not in STATI]
    senza_nota = [r for r in righe if r["stato"] in ("rimandata", "solo-windows") and not r["nota"].strip()]
    zone = sorted({r["zona"] for r in righe})
    ordine = sorted(STATI)
    sys.stdout.write("zona  " + "  ".join(f"{s:>12}" for s in ordine) + "\n")
    for zona in zone:
        conti = [sum(1 for r in righe if r["zona"] == zona and r["stato"] == s) for s in ordine]
        sys.stdout.write(f"{zona:>4}  " + "  ".join(f"{c:>12}" for c in conti) + "\n")
    totali = [sum(1 for r in righe if r["stato"] == s) for s in ordine]
    sys.stdout.write(" tot  " + "  ".join(f"{c:>12}" for c in totali) + f"   ({len(righe)} funzioni)\n")
    for r in non_validi:
        sys.stdout.write(f"STATO NON VALIDO {r['zona']}/{r['id']}: {r['stato']}\n")
    for r in senza_nota:
        sys.stdout.write(f"MANCA IL MOTIVO {r['zona']}/{r['id']} ({r['stato']})\n")
    da_fare = sum(1 for r in righe if r["stato"] == "da-fare")
    return 1 if (non_validi or senza_nota or da_fare) else 0


if __name__ == "__main__":
    comando = sys.argv[1] if len(sys.argv) > 1 else ""
    if comando == "estrai":
        estrai()
    elif comando == "stato":
        sys.exit(stato())
    else:
        sys.stdout.write(__doc__)
        sys.exit(2)
