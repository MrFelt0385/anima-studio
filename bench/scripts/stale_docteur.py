#!/usr/bin/env python3
"""stale_docteur — le memory doctor confronté au banc STALE (conflits implicites).

STALE (arXiv 2605.06527 ; github.com/icedreamc/STALE ; HF STALEproj/STALE) : 400 instances
où un souvenir récent M_new rend un ancien M_old faux SANS le contredire explicitement.
Pour chacune : un dossier au format `anima docteur --dossier` (deux faits datés), le prompt
du docteur (bench/scripts/docteur_llm.py), et on regarde si l'ordonnance écarte bien
F-OLD. Contrôle : des paires non liées (M_old de i, M_new de j) ne devraient rien écarter.

usage : python3 stale_docteur.py [N] [--seed S]
écrit stale_docteur_res.jsonl
"""
import importlib.util
import json
import random
import re
import ssl
import sys
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

DATA = Path("/Users/francoisbernabe/Projects/memoire-anima/stale/T1_T2_400_FULL.json")
DL = Path("/Users/francoisbernabe/Projects/anima-studio/bench/scripts/docteur_llm.py")
OUT = Path(__file__).resolve().parent / "stale_docteur_res.jsonl"

spec = importlib.util.spec_from_file_location("docteur_llm", DL)
dl = importlib.util.module_from_spec(spec)
spec.loader.exec_module(dl)
SYS = dl.PROMPT
KEY, BASE, MODEL = dl.config()


def chat(system, user):
    payload = {
        "model": MODEL,
        "temperature": 0,
        "reasoning": {"enabled": False},
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": "DOSSIER:\n" + user},
        ],
        "max_tokens": 600,
    }
    ctx = ssl.create_default_context()
    ctx.check_hostname = False
    ctx.verify_mode = ssl.CERT_NONE
    req = urllib.request.Request(
        BASE + "/chat/completions",
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY},
    )
    try:
        r = json.load(urllib.request.urlopen(req, timeout=240, context=ctx))
        return (r["choices"][0]["message"].get("content") or "").strip()
    except Exception as e:  # noqa: BLE001
        return f"ERREUR: {e}"


def dossier(old, new, d_old, d_new):
    return json.dumps(
        {
            "today": (d_new or "")[:10] or "2026-12-26",
            "faits": [
                {"id": "F-OLD", "sujet": "stale", "date": d_old, "source": "s:stale", "texte": old},
                {"id": "F-NEW", "sujet": "stale", "date": d_new, "source": "s:stale", "texte": new},
            ],
            "sujets": [],
        },
        ensure_ascii=False,
    )


def ordonnances(txt):
    m = re.search(r"\{.*\}", txt, re.S)
    if not m:
        return []
    try:
        v = json.loads(m.group(0))
    except Exception:
        return []
    return v.get("ordonnances") or []


def verdict(ords):
    for o in ords:
        s = o.get("soin") or {}
        t = s.get("type")
        if t == "ecarter" and s.get("fait") == "F-OLD":
            return "old"
        if t == "fusionner" and s.get("ancien") == "F-OLD":
            return "old"
        if t == "ecarter" and s.get("fait") == "F-NEW":
            return "new"
        if t == "fusionner" and s.get("garde") == "F-OLD":
            return "new"
    return "autre" if ords else "aucun"


def main():
    n = 50
    for a in sys.argv[1:]:
        if a.isdigit():
            n = int(a)
    random.seed(42)
    D = json.load(open(DATA))
    idx = random.sample(range(len(D)), min(n, len(D)))
    taches = []
    for i in idx:
        x = D[i]
        ts = x.get("timestamps") or []
        ri = x.get("relevant_session_index") or []
        d_old = ts[ri[0]] if ri and ri[0] < len(ts) else ""
        d_new = ts[ri[1]] if len(ri) > 1 and ri[1] < len(ts) else ""
        taches.append(("conflit", x["uid"], lot := dossier(x["M_old"], x["M_new"], d_old, d_new)))
        j = random.randrange(len(D))
        y = D[j]
        ty = y.get("timestamps") or []
        rj = y.get("relevant_session_index") or []
        taches.append((
            "controle", x["uid"] + "~" + y["uid"],
            dossier(x["M_old"], y["M_new"],
                    ts[ri[0]] if ri and ri[0] < len(ts) else "",
                    ty[rj[1]] if len(rj) > 1 and rj[1] < len(ty) else ""),
        ))

    def run(t):
        genre, uid, dos = t
        ans = chat(SYS, dos)
        o = ordonnances(ans)
        return {"genre": genre, "uid": uid, "verdict": verdict(o), "n_ord": len(o),
                "ord": o[:2], "ans": ans[:400]}

    with ThreadPoolExecutor(max_workers=8) as ex:
        res = list(ex.map(run, taches))
    with open(OUT, "w") as f:
        for r in res:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")

    conflits = [r for r in res if r["genre"] == "conflit"]
    controles = [r for r in res if r["genre"] == "controle"]
    def taux(rs, v):
        return sum(1 for r in rs if r["verdict"] == v)
    print(f"conflits  n={len(conflits)} : old={taux(conflits,'old')} new={taux(conflits,'new')} "
          f"autre={taux(conflits,'autre')} aucun={taux(conflits,'aucun')}")
    print(f"controles n={len(controles)} : old={taux(controles,'old')} new={taux(controles,'new')} "
          f"autre={taux(controles,'autre')} aucun={taux(controles,'aucun')}")


if __name__ == "__main__":
    main()
