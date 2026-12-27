#!/usr/bin/env python3
"""Diagnostic gratuit des échecs restants après v72 (bras standard, contexte actuel).

Pour chaque question encore échouée (j=0 dans remedes_v72_base_res.jsonl) :
reconstruit le contexte du moteur (anima contexte --large --today) et mesure la
présence des mots significatifs de la réponse gold dans le contexte.

Sortie : diag_echecs_v72.jsonl + résumé par type.
"""
import json, re, sys, unicodedata
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import remedes_v72 as R

D = R.D
STOP = set("""the a an and or of to in on for with at by from is are was were be been being that this these those
it its as but if then than so not no you your i my me we our they their he she his her them us about into over
after before more most some any how many much did do does have has had what which who whom where when why can could
would should will just also very really there here""".split())


def words(s):
    s = unicodedata.normalize("NFKD", str(s)).encode("ascii", "ignore").decode().lower()
    return [w for w in re.findall(r"[a-z0-9]+", s) if len(w) >= 4 and w not in STOP]


BASE = [json.loads(l) for l in open(HERE / "remedes_v72_base_res.jsonl") if l.strip()]
ECH = [r["qi"] for r in BASE if not r["j"]]
print("échecs restants :", len(ECH))


def diag(qi):
    q = D[qi]
    ctx = R.ctx_of(q)
    ctxl = ctx.lower()
    g = words(q.get("answer") or "")
    # mot-clé : le mot le plus long du gold (le plus discriminant)
    g = sorted(set(g), key=len, reverse=True)
    present = [w for w in g if w in ctxl]
    return {"qi": qi, "type": q["question_type"], "question": q["question"],
            "gold": str(q.get("answer") or "")[:200], "ctx_len": len(ctx),
            "mots": len(g), "presents": len(present),
            "missing_longest": [w for w in g[:5] if w not in ctxl],
            "present_any": bool(present)}


out = []
with ThreadPoolExecutor(max_workers=6) as ex:
    for i, r in enumerate(ex.map(diag, ECH)):
        out.append(r)
        if (i + 1) % 10 == 0:
            print("...", i + 1, flush=True)

with open(HERE / "diag_echecs_v72.jsonl", "w") as f:
    for r in out:
        f.write(json.dumps(r, ensure_ascii=False) + "\n")

par = defaultdict(lambda: [0, 0, 0])
for r in out:
    a = par[r["type"]]
    a[0] += 1
    a[1] += int(r["present_any"])
    a[2] += r["presents"] / max(1, r["mots"])
for t, (n, pres, ratio) in sorted(par.items(), key=lambda x: -x[1][0]):
    print(f"{t:28} n={n:3}  gold-mots-presents={pres:3} ({pres/n:.0%})  ratio-mots={ratio/n:.2f}")
print("total presents :", sum(r["present_any"] for r in out), "/", len(out))
