#!/usr/bin/env python3
"""v68 — ingestion seule (le remède v63), sans lecture ni juge.

Pour chaque question : une passe d'extraction par session (6 à 30 lignes, assistant inclus),
dédupe, et l'on écrit les occurrences dans occ_v68.jsonl (une ligne par question).
Coût attendu ~0,9 $. S'arrête de lui-même vers 0,85 $ de dépense.
"""
import importlib.util, json
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v63", HERE / "bench_v63_ingest.py")
v63 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v63)
m = v63.m

OUT = HERE / "occ_v68.jsonl"


def one(qi):
    q = m.D[qi]
    sess = v63.sessions_of(q)
    occ = []
    for s in sess:
        try:
            occ += v63.extract_one(s)
        except Exception:
            pass
    seen, uniq = set(), []
    for o in occ:
        k = (o.get("date"), str(o.get("quoi", "")).lower())
        if k in seen:
            continue
        seen.add(k); uniq.append(o)
    return {"qi": qi, "n_sess": len(sess), "occ": uniq}


if __name__ == "__main__":
    done = set()
    if OUT.exists():
        for l in open(OUT):
            try:
                done.add(json.loads(l)["qi"])
            except Exception:
                pass
    out = open(OUT, "a")
    todo = [i for i in range(len(m.D)) if i not in done]
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(one, todo), 1):
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            cost = v63.v42.USAGE.get("cost", 0)
            if i % 25 == 0:
                print(f"{i}/{len(todo)} — coût {cost:.3f} $", flush=True)
            if cost > 2.5:
                print("plafond de dépense atteint, arrêt.", flush=True)
                break
    out.close()
    print("terminé :", len(done) + i if todo else 0, "questions")
