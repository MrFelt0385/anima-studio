#!/usr/bin/env python3
"""Banc « compaction + note de session » — 5 bras, questions LongMemEval appariées.

Le banc compaction réelle (bench_compaction_real.py) a montré : résumé seul 0,670,
résumé + paquet de réveil 0,880. Ici on ajoute la note de session (phase 3) et on
départage le CONTENU de l'EFFET DE POSITION :

  A — résumé seul                          (référence basse)
  B — résumé + paquet de réveil             (référence haute)
  C — résumé + paquet + NOTE DE SESSION     (ce que Hermès réinjecte après compaction)
  D — résumé + note seule                   (la note peut-elle tenir lieu de paquet ?)
  E — résumé + paquet + PLACEBO             (même format, même longueur, même position)

La note est construite SANS appel LLM, de façon déterministe, à partir du journal
d'observations (compress) — même esprit que observation_session() d'ANIMA — puis
passée par session_note_block(budget 200 tokens) : c'est le même bloc que celui
réinjecté par le plugin.
"""
import json, math, re, sys, time, importlib.util
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
src = (HERE / "bench_compaction_real.py").read_text()
pre = src.split("N = int(sys.argv[1])")[0]
g = {"__file__": str(HERE / "bench_compaction_real.py"), "__name__": "bcr"}
exec(compile(pre, "bcr", "exec"), g)

raw_ask = g["raw_ask"]; ask = g["ask"]; D = g["D"]; JP = g["JP"]
compact = g["compact"]; flat = g["flat"]; compress = g["compress"]
SYS_COMPACT = g["SYS_COMPACT"]; judge = g["judge"]
recent_lme = g["recent_lme"]; fulcrum = g["fulcrum"]
prep_lme = g["prep_lme"]; bm = g["bm"]

# --- même bloc de note que le plugin (trim 200 tokens = 800 car.) ---
_ml_path = Path.home() / ".hermes/profiles/anima-test/plugins/anima-memory/memory_logic.py"
_spec = importlib.util.spec_from_file_location("anima_memory_logic", _ml_path)
ML = importlib.util.module_from_spec(_spec); _spec.loader.exec_module(ML)
note_block = ML.session_note_block


def build_note(q, obs):
    """Note de session déterministe (aucun appel LLM), ≤ 12 lignes : ce que le
    journal d'observations retient du fil (🔴 puis 🟡, ordre chronologique) +
    la dernière demande de l'utilisateur + la reprise suggérée."""
    cl = compact(obs, q)
    body = [l.strip() for l in cl.split("\n") if l.strip() and not l.strip().startswith("###")]
    red = [l for l in body if "🔴" in l][-4:]
    yel = [l for l in body if "🟡" in l][-2:]
    keep = set(red) | set(yel)
    pick = [l for l in body if l in keep]
    # dernière demande utilisateur de la dernière session
    last_user = ""
    try:
        sess = q["haystack_sessions"][-1]
        for t in reversed(sess):
            if t.get("role") == "user" and (t.get("content") or "").strip():
                last_user = re.sub(r"\s+", " ", t["content"].strip())[:160]
                break
    except Exception:
        pass
    out = ["## Observations"] + ["- " + l for l in pick[-5:]]
    if last_user:
        out += ["## Tâche en cours", "Dernière demande : " + last_user]
        out += ["## Reprise suggérée", "Répondre à la dernière demande à partir du fil ci-dessus."]
    return "\n".join(out)


def placebo_block(nb):
    """Contrôle : même en-tête, même longueur, même position ; contenu neutre."""
    base = ["## NOTE DE SESSION (observations — le fil avant compaction)",
            "## Observations",
            "- 🟡 Repère : les notes servent de points fixes ; elles ne remplacent pas le contexte.",
            "- 🟢 Les dates se lisent en jours avant la question (J-N).",
            "- 🟢 Les lignes sont présentées de la plus ancienne à la plus récente.",
            "- 🟡 Une information sans date n'est pas une information datée.",
            "- 🟢 Le lecteur répond à la question posée à partir du contexte fourni.",
            "- 🟢 Lorsque le contexte ne porte pas la réponse, le lecteur reste prudent.",
            "## Tâche en cours",
            "Tenir compte des repères ci-dessus.",
            "## Reprise suggérée",
            "Poursuivre la lecture."]
    txt = "\n".join(base)
    L = max(1, len(nb))
    while len(txt) < L:
        txt += "\n" + base[-1]
    return txt[:L].rsplit("\n", 1)[0] if len(txt) > L else txt


def build_ctx_with(q, obs2):
    """Même paquet de réveil que build_ctx(q), mais à partir de l'obs déjà calculé
    (pas de second appel compress)."""
    lines, docs, df, n, avgdl = prep_lme(q)
    ii = bm(docs, df, n, avgdl, q["question"], 6, expand=5)
    top = "\n".join(lines[i] for i in ii)
    obs = compact(obs2, q)[:3056]
    rec, _ = recent_lme(q)
    ful = fulcrum(q)
    olines = [l for l in obs.split("\n") if l.strip()]
    rappel = "\n".join(olines[-3:]) if olines else ""
    return ("## THEME — OBSERVATIONS (dates, priorite, J-N)\n" + obs
            + "\n\n## LE LEVIER — REPERES DE TEMPS\n" + ful
            + "\n\n## VOIX FINE — SESSIONS RECENTES (texte exact, roles)\n" + rec
            + "\n\n## ECHOS — lignes brutes\n" + top
            + "\n\n## COLONNES D'ANGLE — les 3 derniers reperes (rappel)\n" + rappel)


def run(q):
    text = flat(q)
    summary = raw_ask(SYS_COMPACT, text[:60000], 500)
    only = "## RESUME DE LA CONVERSATION (apres compaction)\n" + summary
    obs = compress(text)
    nb = note_block(build_note(q, obs))          # ≤ 200 tokens
    plac = placebo_block(nb)
    paquet = build_ctx_with(q, obs)
    ctxs = {
        "A": only,
        "B": only + "\n\n" + paquet,
        "C": only + "\n\n" + paquet + "\n\n" + nb,
        "D": only + "\n\n" + nb,
        "E": only + "\n\n" + paquet + "\n\n" + plac,
    }
    arms = {}
    for arm, cx in ctxs.items():
        ans = ask(cx, q["question"])
        arms[arm] = judge(q, ans)
    return {"id": str(q.get("question_id") or ""), "type": q["question_type"],
            "arms": arms, "note_len": len(nb), "plac_len": len(plac),
            "sumlen": len(summary)}


def mcnemar(b, c_):
    disc = b + c_
    if not disc:
        return 1.0
    return sum(math.comb(disc, k) for k in range(0, min(b, c_) + 1)) / (2 ** disc) * 2


if __name__ == "__main__":
    N = int(sys.argv[1]) if len(sys.argv) > 1 else 100
    SAMPLE = D[::5][:N]
    outp = HERE / "resultats" / f"bench_compaction_note_{N}.jsonl"
    outp.parent.mkdir(exist_ok=True)
    t0 = time.time()
    print(f"Banc compaction + note de session — {len(SAMPLE)} questions · 5 bras", flush=True)
    out = []
    with ThreadPoolExecutor(max_workers=10) as ex:
        for i, r in enumerate(ex.map(run, SAMPLE), 1):
            out.append(r)
            with open(outp, "a", encoding="utf-8") as f:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
            if i % 10 == 0:
                print(f"… {i}/{len(SAMPLE)} ({time.time()-t0:.0f}s)", flush=True)
    arms = ["A", "B", "C", "D", "E"]
    n = len(out)
    print("=== Taux par bras ===")
    for a in arms:
        k = sum(r["arms"][a] for r in out)
        print(f"  {a} : {k/n:.3f} ({k}/{n})")
    print("=== Par type ===")
    per = {}
    for r in out:
        per.setdefault(r["type"], []).append(r)
    for t in sorted(per):
        rs = per[t]; nn = len(rs)
        row = " · ".join(f"{a} {sum(x['arms'][a] for x in rs)/nn:.2f}" for a in arms)
        print(f"  {t:26s} n={nn:3d} · {row}")
    print("=== Comparaisons appariées (McNemar exact) ===")
    for x, y in (("C", "B"), ("D", "A"), ("C", "E"), ("B", "A"), ("C", "D")):
        bp = sum(1 for r in out if r["arms"][x] == 1 and r["arms"][y] == 0)
        cm = sum(1 for r in out if r["arms"][x] == 0 and r["arms"][y] == 1)
        p = mcnemar(bp, cm)
        print(f"  {x} vs {y} : {x} seul gagne +{bp} / {y} seul gagne +{cm} · McNemar p = {p:.4f}")
    print(f"  longueur moyenne note : {sum(r['note_len'] for r in out)/n:.0f} car. · placebo : {sum(r['plac_len'] for r in out)/n:.0f} car.")
    print(f"  durée : {time.time()-t0:.0f}s")
    (HERE / "resultats" / f"bench_compaction_note_{N}_sortie.json").write_text(
        json.dumps({"n": n, "arms": arms,
                    "taux": {a: sum(r["arms"][a] for r in out)/n for a in arms},
                    "par_type": {t: {a: sum(x["arms"][a] for x in rs)/len(rs) for a in arms} for t, rs in per.items()}},
                   ensure_ascii=False, indent=1))
