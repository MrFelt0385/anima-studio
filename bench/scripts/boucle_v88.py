#!/usr/bin/env python3
"""v88 — T6 : boucle outillée (planner–reader) sur les 75 échecs du v82.

Même contexte v82, même table, même réponse, même juge. En plus : un planificateur
peut appeler jusqu'à 2 outils pendant au plus 2 tours (chercher / compter / date)
avant que la table et la réponse soient recomposées avec leurs résultats.
Écrit logs_core_v88_boucle.jsonl.
"""
import importlib.util, json, subprocess, tempfile, shutil, os, sys
from pathlib import Path
from datetime import date
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v82", HERE / "bench_v82_core_obs.py")
v82 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v82)
D, ask, m, v59, v42, ANIMA, OCC = v82.D, v82.ask, v82.m, v82.v59, v82.v42, v82.ANIMA, v82.OCC

SYS_PLAN = (
    "You are the planner of a memory reader. You see a CONTEXT and a first EVIDENCE TABLE for a question.\n"
    "You may call at most two tools before the final answer:\n"
    "  chercher <words> — search the memory again with other words; returns a targeted context;\n"
    "  compter <word> — count the context lines that mention the word, with their dates;\n"
    "  date <YYYY-MM-DD> <YYYY-MM-DD> — exact number of days between two dates.\n"
    "Reply with one line per call: TOOL: chercher <words>\n"
    "If the table is enough to answer, reply exactly: FINAL.\n"
    "No other text."
)


def make_home(q, qi):
    home = tempfile.mkdtemp(prefix="v88_")
    env = dict(os.environ, ANIMA_HOME=home)
    rows = []
    for sid, d, sess in zip(q["haystack_session_ids"], q["haystack_dates"], q["haystack_sessions"]):
        tours = [{"role": t.get("role", "user"), "texte": (t.get("content") or "")} for t in sess]
        rows.append(json.dumps({"id": sid, "date": d[:10].replace("/", "-"), "titre": "", "tours": tours}, ensure_ascii=False))
    f = Path(home) / "s.jsonl"
    f.write_text("\n".join(rows))
    subprocess.run([ANIMA, "session", "import", str(f)], env=env, capture_output=True, timeout=120)
    occs = OCC.get(qi) or []
    if occs:
        of = Path(home) / "o.jsonl"
        of.write_text("\n".join(json.dumps(o, ensure_ascii=False) for o in occs))
        subprocess.run([ANIMA, "registre", "import", str(of)], env=env, capture_output=True, timeout=120)
    qd = q.get("question_date", "").split(" ")[0].replace("/", "-")
    return home, env, qd


def ctx_de(env, requete, qd):
    p = subprocess.run([ANIMA, "contexte", requete, "--large", "--today", qd], env=env, capture_output=True, timeout=120)
    return p.stdout.decode()


def outil(ligne, env, qd, ctx0):
    corps = ligne.split(":", 1)[1].strip()
    nom, _, arg = corps.partition(" ")
    nom = nom.lower(); arg = arg.strip()
    try:
        if nom == "chercher" and arg:
            c = ctx_de(env, arg, qd)
            return f"[chercher {arg}] ({len(c)} chars)\n" + c[:6000]
        if nom == "compter" and arg:
            lignes = [l for l in ctx0.splitlines() if arg.lower() in l.lower()]
            return f"[compter {arg}] {len(lignes)} lignes:\n" + "\n".join(lignes[:20])
        if nom == "date":
            ds = [x for x in arg.replace(",", " ").split() if len(x) >= 8][:2]
            d1 = date.fromisoformat(ds[0][:10]); d2 = date.fromisoformat(ds[1][:10])
            return f"[date {ds[0]} {ds[1]}] {abs((d2 - d1).days)} jours"
        return f"[outil inconnu: {corps[:80]}]"
    except Exception as e:
        return f"[outil en erreur: {str(e)[:80]}]"


def run_one(qi):
    q = D[qi]
    home, env, qd = make_home(q, qi)
    try:
        ctx = ctx_de(env, q["question"], qd)
        tbl = ask(v59.SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
        outils = ""
        plans = []
        n_appels = 0
        for tour in range(2):
            plan = ask(SYS_PLAN,
                       f"CONTEXT:\n{ctx}\n\nEVIDENCE TABLE:\n{tbl}\n\nTOOL RESULTS:\n{outils or 'none'}\n\nQuestion: {q['question']}", 200)
            plans.append(plan[:200])
            appels = [l.strip() for l in plan.splitlines() if l.strip().upper().startswith("TOOL:")]
            if not appels:
                break
            for a in appels[:2]:
                outils += outil(a, env, qd, ctx) + "\n\n"
                n_appels += 1
        if outils:
            tbl = ask(v59.SYS_TABLE, f"CONTEXT:\n{ctx}\n\nTOOL RESULTS:\n{outils}\n\nQuestion: {q['question']}", 500)
            ans = ask(v59.SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nTOOL RESULTS:\n{outils}\n\nQuestion: {q['question']}", 70)
        else:
            ans = ask(v59.SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
        jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
        o = ask("", jp, 5)
        j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
        return {"qi": qi, "type": q["question_type"], "question": q["question"], "gold": str(q.get("answer") or ""),
                "ans": str(ans)[:300], "j": j, "juge_brut": str(o)[:80], "ctx_len": len(ctx),
                "plans": plans, "nb_outils": n_appels, "outils": outils[:800]}
    finally:
        shutil.rmtree(home, ignore_errors=True)


def main():
    V82 = {r["qi"]: r["j"] for r in (json.loads(l) for l in open(HERE / "logs_core_v82.jsonl"))}
    QIS = sorted(i for i, j in V82.items() if not j)
    print(f"échantillon: {len(QIS)} échecs du v82", flush=True)
    out = open(HERE / "logs_core_v88_boucle.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, QIS), 1):
            r["j_v82"] = V82[r["qi"]]
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            if i % 10 == 0:
                print(f"{i}/{len(QIS)} — boucle {sum(x['j'] for x in res)}/{len(res)} (v82 : 0/{len(res)})", flush=True)
    out.close()
    ok = sum(x["j"] for x in res)
    avec = [x for x in res if x["nb_outils"] > 0]
    print(f"v88 BOUCLE OUTILLÉE sur échecs v82 : {ok}/{len(res)} = {ok/len(res):.3f} | outils appelés: {len(avec)}/{len(res)}")
    print("coût :", round(v42.USAGE.get("cost", 0), 4), "$")


if __name__ == "__main__":
    main()
