#!/usr/bin/env python3
"""docteur_llm — le lecteur LLM du memory doctor.

Le moteur ANIMA reste sans LLM. Ce runner lit sur l'entrée standard le dossier JSON que
`anima docteur --dossier` imprime (les faits vivants, la carte des sujets), demande à un
modèle de repérer les conflits implicites et les doublons sémantiques, et écrit les
ordonnances JSON sur la sortie standard. Rien n'est appliqué ici : on relit avec

    anima docteur --propositions propositions.json        (affichage)
    anima docteur --propositions propositions.json --appliquer L1

Le modèle et l'URL se règlent par variables d'environnement : DOCTEUR_MODEL,
DOCTEUR_BASE, DOCTEUR_KEY (par défaut : la configuration du provider « nous » dans
~/.hermes/auth.json, comme les bancs).
"""
import json
import os
import ssl
import sys
import urllib.request
from pathlib import Path

PROMPT = """Tu es le memory doctor d'ANIMA (la mémoire d'un agent). Voici le dossier JSON des
faits vivants d'une mémoire : chaque fait a un id (F-...), un sujet, une date, une source,
un texte. Les sujets ont leur cible et leur prochain pas.

Cherche UNIQUEMENT :
1. conflit implicite : un fait plus récent rend un fait plus ancien faux ou obsolète, sans
   le contredire explicitement (changement d'avis, de matériel, de situation, date passée) ;
2. doublon sémantique : deux faits qui disent la même chose avec d'autres mots ;
3. incohérence nette : deux faits du même sujet qui ne peuvent pas être vrais ensemble.

Pour chaque problème, écris une ordonnance JSON :
{"genre": "conflit"|"doublon"|"incoherence",
 "constat": "une phrase courte, cite les ids",
 "soin": {"type": "ecarter", "fait": "F-...", "motif": "..."}}
  ou {"type": "fusionner", "garde": "F-...", "ancien": "F-..."}  (garde = le fait à conserver)
  ou {"type": "a_la_main", "geste": "..."}                      (si rien d'automatique n'est sûr)

Règles : ne propose d'écarter un fait que si un autre fait vivant le rend faux ; ne propose de
fusionner que si les deux disent la même chose ; cite uniquement des ids présents dans le
dossier ; ne invente rien ; ne propose rien quand tout est cohérent.
Réponds en JSON strict, sans texte autour : {"ordonnances": [...]} (ou {"ordonnances": []})."""


def config():
    auth_path = Path.home() / ".hermes" / "auth.json"
    nous = {}
    if auth_path.exists():
        try:
            nous = json.loads(auth_path.read_text()).get("providers", {}).get("nous", {})
        except Exception:
            nous = {}
    key = os.environ.get("DOCTEUR_KEY") or nous.get("agent_key") or nous.get("access_token") or ""
    base = (os.environ.get("DOCTEUR_BASE")
            or nous.get("inference_base_url")
            or "https://inference-api.nousresearch.com/v1").rstrip("/")
    model = os.environ.get("DOCTEUR_MODEL") or "deepseek/deepseek-v4.1-flash-1214"
    return key, base, model


def main():
    dossier = sys.stdin.read()
    if not dossier.strip():
        sys.exit("docteur_llm : dossier JSON attendu sur l'entrée standard (anima docteur --dossier)")
    json.loads(dossier)  # refuse un dossier qui n'est pas du JSON
    key, base, model = config()
    if not key:
        sys.exit("docteur_llm : pas de clé (DOCTEUR_KEY ou ~/.hermes/auth.json)")
    payload = {
        "model": model,
        "temperature": 0,
        "reasoning": {"enabled": False},
        "messages": [
            {"role": "system", "content": PROMPT},
            {"role": "user", "content": "DOSSIER:\n" + dossier},
        ],
        "max_tokens": 2000,
    }
    ctx = ssl.create_default_context()
    ctx.check_hostname = False
    ctx.verify_mode = ssl.CERT_NONE
    req = urllib.request.Request(
        base + "/chat/completions",
        data=json.dumps(payload).encode(),
        headers={"Content-Type": "application/json", "Authorization": "Bearer " + key},
    )
    try:
        r = json.load(urllib.request.urlopen(req, timeout=240, context=ctx))
    except Exception as e:  # noqa: BLE001
        sys.exit(f"docteur_llm : appel modèle impossible — {e}")
    out = (r["choices"][0]["message"].get("content") or "").strip()
    print(out)


if __name__ == "__main__":
    main()
