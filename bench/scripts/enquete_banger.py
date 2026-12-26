#!/usr/bin/env python3
"""Enquête « banger » — les 10 modèles forts (provider Nous) sur ANIMA Studio.

Deux questions (celles posées à Grok le 25/12) :
  1. qu'est-ce qu'il manque à ANIMA Studio pour en faire un banger ?
  2. que serait-il intéressant ou innovant d'ajouter à ANIMA Studio ?

Un passage par modèle. Logs : enquete_banger/logs/. Usage : python3 enquete_banger.py [slug]
"""
import json, ssl, sys, time, threading, urllib.request
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
OUT = HERE / "enquete_banger"
LOGS = OUT / "logs"
LOGS.mkdir(parents=True, exist_ok=True)

AUTH = json.loads((Path.home() / ".hermes/auth.json").read_text())
_NOUS = AUTH["providers"]["nous"]
KEY = _NOUS.get("agent_key") or _NOUS.get("access_token")
BASE = (_NOUS.get("inference_base_url") or "https://inference-api.nousresearch.com/v1").rstrip("/")
CTX = ssl.create_default_context(); CTX.check_hostname = False; CTX.verify_mode = ssl.CERT_NONE

MODELS = [
    "openai/gpt-6-astra-pro",
    "anthropic/claude-opus-5.6",
    "google/gemini-4-carbon",
    "x-ai/grok-4.7",
    "moonshotai/kimi-k3:US",
    "qwen/qwen4-max",
    "z-ai/glm-5.4",
    "anthropic/claude-sonnet-5.6",
    "openai/gpt-6.3-astra",
    "deepseek/deepseek-v4.1-flash-1214",
]

PROMPT = """Tu es l'un des dix modèles les plus forts du monde. On te demande ton avis franc et concret sur un projet open source qui vient d'être publié aujourd'hui.

## LE PROJET — ANIMA Studio
- Moteur de mémoire local et mono-utilisateur, écrit en Rust, licence MIT, dépôt public github.com/MrFelt0385/anima-studio. Le CŒUR est déterministe, zéro LLM : aucune clé API n'est nécessaire pour qu'il tourne.
- Le journal est la seule vérité : chaque fait, preuve, remplacement ou rejet est un événement ajouté à un journal chaîné par hash ; rien n'est jamais modifié ni supprimé (une correction est un nouvel événement). Les index SQLite FTS5 sont jetables et reconstruits depuis le journal.
- Faits datés, avec statut (vivant / supplanté / écarté / dormant), provenance, chaînes de supplantation.
- Sujets (topics) en Markdown dans un vault Obsidian : but, prochain pas, échéance, ancres verbatim, sous-buts. Modifiables à la main, versionnables.
- Paquet de réveil (« wake », plafond 1000 tokens) affiché au début d'une session ; mini-paquet par tour quand le message touche un sujet.
- Recherche BM25 sur FTS5 (mots + 4-grammes de caractères, sans stemming par langue).
- CLI `anima` (wake, jours, dossier…), app desktop Tauri (macOS d'abord), plugin Hermes fin en Python. 86 tests Rust verts.
- Aujourd'hui : version alpha, mono-utilisateur, macOS d'abord.

## LE BANC
- LongMemEval-S, 500 questions sur tout l'historique, lecteur deepseek-v4.1-flash (0,13 $/Mtok), juge = même modèle avec le prompt officiel.
- Score : 407/500 = 81,4 %. Par type : single-session-user 98,6 % · assistant 98,2 % · knowledge-update 88,5 % · temporel 77,4 % · préférence 70,0 % · multi-session 67,7 %.
- Contexte complet donné tel quel (GPT-4o) : 60,2 %. Systèmes publiés : Zep 90,2 % (gpt-5.4) mais 71,2 % avec GPT-4o ; Mastra 94,9 % (gpt-5-mini) ; Mem0 94,4 % ; supermemory 94,0 % ; ContextStream 96,8 % (Opus 5.5). Oracle (le bon contexte) : 85,8 %.
- Ce qui a payé : faire écrire au lecteur son TABLEAU DE PREUVES (une ligne par mention : date | citation verbatim | valeur | statut) avant de répondre → +6,9 puis +6,1 pts. 20+ autres idées testées (routage par type, k=8, passe de vérification, ledger d'ingestion, dates relatives…) : neutres ou négatives. Tout est publié dans docs/RESEARCH.md.
- Diffusion : article et post X publiés aujourd'hui ; 0 étoile GitHub, 0 vue pour l'instant.

## CONTRAINTES
- Le cœur reste déterministe et sans LLM ; le lecteur reste un petit modèle flash (pas de modèle frontier).
- Local, mono-utilisateur, gratuit si possible ; les fichiers sont la vérité.
- Un cycle de banc : 120 questions × 3 passages ≈ 1 $, puis confirmation sur 120 questions neuves.

## TES DEUX QUESTIONS (réponds en français, dans cet ordre)
1. D'après toi, qu'est-ce qu'il manque à ANIMA Studio pour en faire un banger ?
2. Que serait-il intéressant ou innovant d'ajouter à ANIMA Studio ?

Sois concret et franc. Pour chaque point : le mécanisme, pourquoi ça compte, ce que ça changerait mesurablement (points de score, étoiles, adoption), et son coût (jours de dev, dollars). Distingue ce qui manque pour l'adoption (produit, distribution, preuves d'usage) de ce qui manque techniquement. 700 à 1000 mots. Ne ménage pas le projet : on veut la vérité utile, pas un compliment."""

_lock = threading.Lock()
STAMP = time.strftime("%Y%m%d-%H%M%S")


def chat(model, messages, max_tokens, temperature=0.7):
    base = {"model": model, "temperature": temperature, "messages": messages, "max_tokens": max_tokens}
    variants = [{**base, "reasoning": {"enabled": False}}, base, {**base, "reasoning_effort": "low"}]
    out = ("", None, None)
    last = None
    for payload in variants:
        try:
            req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                         headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
            r = json.load(urllib.request.urlopen(req, timeout=600, context=CTX))
            content = r["choices"][0]["message"].get("content") or ""
            out = (content, r.get("usage"), None)
            if content.strip():
                return out
        except Exception as e:
            last = f"{type(e).__name__}: {e}"
            time.sleep(1.5)
    if not out[0]:
        try:
            big = {**base, "max_tokens": max(3000, max_tokens * 2)}
            req = urllib.request.Request(BASE + "/chat/completions", data=json.dumps(big).encode(),
                                         headers={"Content-Type": "application/json", "Authorization": "Bearer " + KEY})
            r = json.load(urllib.request.urlopen(req, timeout=600, context=CTX))
            out = (r["choices"][0]["message"].get("content") or "", r.get("usage"), None)
            last = None
        except Exception as e:
            last = f"{type(e).__name__}: {e}"
    return out[0], out[1], last


def slug(m):
    return m.replace("/", "_").replace(":", "_")


def run_one(model):
    t0 = time.time()
    content, usage, err = chat(model, [{"role": "user", "content": PROMPT}], 4000)
    rec = {"model": model, "ts": STAMP, "prompt": PROMPT, "content": content, "usage": usage, "error": err}
    (LOGS / f"{slug(model)}.json").write_text(json.dumps(rec, ensure_ascii=False, indent=1))
    with _lock:
        with open(OUT / "index.jsonl", "a") as f:
            f.write(json.dumps({"model": model, "chars": len(content), "usage": usage, "error": err,
                                "seconds": round(time.time() - t0, 1)}) + "\n")
    print(f"… {model} {len(content)} car. {round(time.time()-t0,1)}s coût {(usage or {}).get('cost')}", flush=True)


def main():
    (OUT / "PROMPT.txt").write_text(PROMPT)
    todo = MODELS
    if len(sys.argv) > 1:
        todo = [m for m in MODELS if sys.argv[1] in m]
    print(f"{len(todo)} modèles — prompt {len(PROMPT)} car.", flush=True)
    with ThreadPoolExecutor(max_workers=5) as ex:
        list(ex.map(run_one, todo))
    rows = [json.loads(l) for l in (OUT / "index.jsonl").read_text().splitlines()]
    tot = sum((r.get("usage") or {}).get("cost", 0) or 0 for r in rows)
    print(f"terminé : {len(rows)} lignes, coût cumulé {tot:.3f} $", flush=True)


if __name__ == "__main__":
    main()
