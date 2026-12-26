#!/usr/bin/env python3
"""Étape 2 « étoiles » — construire le LEDGER d'ingestion pour l'échantillon s42 (120 q).

Un appel LLM par tranche de 60 000 caractères (même découpage que m.compress), schéma :
entity | attribute | value | event_date | kind | quote | session_date

Sortie : diag_etoiles/ledger/q<qi>.txt   (une ligne par fait, plusieurs lignes par entité)
Usage : python3 ledger_build.py [N]   (N = nombre de questions à traiter, défaut : toutes)
"""
import importlib.util, json, sys, time
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v42", HERE / "bench_v42_e10.py")
v42 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v42)
m = v42.m
ask = v42.ask

OUT = HERE / "diag_etoiles" / "ledger"

SYS_LEDGER = (
    "You read a transcript of sessions between a user and an assistant. Each line looks like: "
    "'YYYY-MM-DD role: text'.\n"
    "Build a structured LEDGER: one line per fact, pipe-separated, with 7 fields:\n"
    "entity | attribute | value | event_date | kind | quote | session_date\n"
    "- entity: short lowercase slug of the thing the fact is about (user, plants, keurig, job, sister, trip_miami...)\n"
    "- attribute: what is said about it (count, item, name, color, taste, status, date, plan...)\n"
    "- value: the value, short (digits for numbers)\n"
    "- event_date: YYYY-MM-DD when the fact happened/took effect (resolve relative words like 'yesterday' "
    "against the date at the start of the line); write '-' if unknown\n"
    "- kind: one of fait | etat | evenement | gout | plan\n"
    "- quote: verbatim words copied from the text (<= 15 words)\n"
    "- session_date: YYYY-MM-DD at the start of the line\n"
    "Rules: ONE LINE PER MENTION — if the same thing is mentioned in several lines, write several lines (do not merge). "
    "List EVERY quantitative or enumerable mention (counts of items: each item is one line with attribute 'item'; "
    "a number of X: attribute 'count', value the number). "
    "List every taste/preference of the user (kind gout). For a change of state, write BOTH the old and the new line. "
    "Never invent; the quote must be copied from the text. Max 200 lines. "
    "Output ONLY the lines, no header, no commentary."
)

SAMPLE = [json.loads(l)["qi"] for l in (HERE / "bench_v44_A.jsonl").read_text().splitlines() if l.strip()]


def build_one(qi):
    q = m.D[qi]
    txt = m.flat(q)
    chunks = [txt[i:i + 60000] for i in range(0, len(txt), 60000)] or [""]
    parts = [ask(SYS_LEDGER, c, 1800) for c in chunks]
    out = "\n".join(p for p in parts if p)
    (OUT / f"q{qi}.txt").write_text(out)
    return qi, len(out), out.count("\n")


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    todo = [qi for qi in SAMPLE if not (OUT / f"q{qi}.txt").exists()]
    n = int(sys.argv[1]) if len(sys.argv) > 1 else len(todo)
    todo = todo[:n]
    print(f"ledger : {len(SAMPLE)-len(todo)} déjà là, {len(todo)} à faire", flush=True)
    t0 = time.time()
    with ThreadPoolExecutor(max_workers=4) as ex:
        for i, (qi, nchar, nl) in enumerate(ex.map(build_one, todo), 1):
            if i % 10 == 0 or i == len(todo):
                print(f"{i}/{len(todo)} qi={qi} {nchar} car. {nl} lignes · {time.time()-t0:.0f}s · "
                      f"{v42.USAGE['cost']:.2f} $", flush=True)
    print("fini", flush=True)


if __name__ == "__main__":
    main()
