#!/usr/bin/env python3
"""v89 — T8 / #27 : A/B de l'expansion par entités dans le contexte large.

Même home, même question, même lecteur, même juge ; deux contextes :
  A = anima contexte --large                (expansion par entités, défaut)
  B = anima contexte --large --sans-liens   (sans expansion)
Sous-ensemble : les 133 questions multi-session. Écrit logs_core_v89_ab.jsonl.
"""
import importlib.util, json, subprocess, tempfile, shutil, os, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v82", HERE / "bench_v82_core_obs.py")
v82 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v82)
D, ask, m, v59, v42, ANIMA, OCC = v82.D, v82.ask, v82.m, v82.v59, v82.v42, v82.ANIMA, v82.OCC


def ctx_de(q, qi, flag=None):
    home = tempfile.mkdtemp(prefix="v89_")
    env = dict(os.environ, ANIMA_HOME=home)
    try:
        rows = []
        for sid, date, sess in zip(q["haystack_session_ids"], q["haystack_dates"], q["haystack_sessions"]):
            tours = [{"role": t.get("role", "user"), "texte": (t.get("content") or "")} for t in sess]
            rows.append(json.dumps({"id": sid, "date": date[:10].replace("/", "-"), "titre": "", "tours": tours}, ensure_ascii=False))
        f = Path(home) / "s.jsonl"
        f.write_text("\n".join(rows))
        subprocess.run([ANIMA, "session", "import", str(f)], env=env, capture_output=True, timeout=120)
        occs = OCC.get(qi) or []
        if occs:
            of = Path(home) / "o.jsonl"
            of.write_text("\n".join(json.dumps(o, ensure_ascii=False) for o in occs))
            subprocess.run([ANIMA, "registre", "import", str(of)], env=env, capture_output=True, timeout=120)
        qd = q.get("question_date", "").split(" ")[0].replace("/", "-")
        args = [ANIMA, "contexte", q["question"], "--large", "--today", qd] + ([flag] if flag else [])
        p = subprocess.run(args, env=env, capture_output=True, timeout=120)
        return p.stdout.decode()
    finally:
        shutil.rmtree(home, ignore_errors=True)


def lecture(q, ctx):
    tbl = ask(v59.SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(v59.SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    return ans, (1 if ("yes" in o.lower() and "no" not in o.lower()) else 0)


def run_one(qi):
    q = D[qi]
    ca = ctx_de(q, qi)
    cb = ctx_de(q, qi, "--sans-liens")
    aa, ja = lecture(q, ca)
    ab, jb = lecture(q, cb)
    return {"qi": qi, "type": q["question_type"], "j_avec": ja, "j_sans": jb,
            "len_avec": len(ca), "len_sans": len(cb),
            "ans_avec": str(aa)[:200], "ans_sans": str(ab)[:200]}


def main():
    QIS = [i for i, q in enumerate(D) if q["question_type"] == "multi-session"]
    print(f"multi-session : {len(QIS)} questions", flush=True)
    out = open(HERE / "logs_core_v89_ab.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, QIS), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            if i % 15 == 0:
                print(f"{i}/{len(QIS)} — avec {sum(x['j_avec'] for x in res)} · sans {sum(x['j_sans'] for x in res)}", flush=True)
    out.close()
    a = sum(x["j_avec"] for x in res); b = sum(x["j_sans"] for x in res)
    print(f"v89 A/B : avec expansion {a}/{len(res)} = {a/len(res):.3f} · sans {b}/{len(res)} = {b/len(res):.3f}")
    print("coût :", round(v42.USAGE.get("cost", 0), 4), "$")


if __name__ == "__main__":
    main()
