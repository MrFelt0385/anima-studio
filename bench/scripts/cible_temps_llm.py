#!/usr/bin/env python3
"""Test ciblé avec lecteur : les questions temporelles CADRÉES par le traducteur
(24 sur 133), même pipeline que v68 (table de preuves, réponse, juge).
Compare chaque j au log v68 (base, avant l'algèbre du temps)."""
import importlib.util, json, subprocess, tempfile, shutil, os, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v59", HERE / "bench_v59_recall.py")
v59 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v59)
m = v59.m; ask = v59.ask
ANIMA = "/Users/francoisbernabe/Projects/anima-studio/target/debug/anima"
D = json.load(open(HERE / "longmemeval_s_cleaned.json"))
BASE = {json.loads(l)["question"]: json.loads(l).get("j") for l in open(HERE / "logs_core_v68.jsonl") if l.strip()}


def cadrees():
    idx = []
    for i, d in enumerate(D):
        if d.get("question_type") != "temporal-reasoning":
            continue
        q = d["question"].replace("\n", " ")
        date = d["question_date"][:10].replace("/", "-")
        out = subprocess.run([ANIMA, "temps", q, "--le", date], capture_output=True, text=True).stdout.strip()
        if "aucune expression" not in out:
            idx.append(i)
    return idx


def core_ctx(q):
    home = tempfile.mkdtemp(prefix="cible_llm_")
    env = dict(os.environ, ANIMA_HOME=home)
    try:
        rows = []
        for sid, date, sess in zip(q["haystack_session_ids"], q["haystack_dates"], q["haystack_sessions"]):
            tours = [{"role": t.get("role", "user"), "texte": (t.get("content") or "")} for t in sess]
            rows.append(json.dumps({"id": sid, "date": date[:10].replace("/", "-"), "titre": "", "tours": tours}, ensure_ascii=False))
        f = Path(home) / "s.jsonl"
        f.write_text("\n".join(rows))
        subprocess.run([ANIMA, "session", "import", str(f)], env=env, capture_output=True, timeout=120)
        qd = q.get("question_date", "").split(" ")[0].replace("/", "-")
        p = subprocess.run([ANIMA, "contexte", q["question"], "--large", "--today", qd], env=env, capture_output=True, timeout=120)
        return p.stdout.decode()
    finally:
        shutil.rmtree(home, ignore_errors=True)


def run_one(i):
    q = D[i]
    ctx = core_ctx(q)
    tbl = ask(v59.SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(v59.SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": i, "question": q["question"], "j": j, "j_base": BASE.get(q["question"]),
            "ans": str(ans)[:200], "ctx_len": len(ctx), "juge": str(o)[:60]}


def main():
    idx = cadrees()
    print("cadrées :", len(idx), flush=True)
    out = open(HERE / "cible_temps_llm_res.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=6) as ex:
        for i, r in enumerate(ex.map(run_one, idx), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            print(f"{i}/{len(idx)} j={r['j']} (base {r['j_base']}) {r['question'][:70]}", flush=True)
    out.close()
    ok = sum(x["j"] for x in res)
    okb = sum(x["j_base"] or 0 for x in res)
    print(f"CIBLE cadrées : feat {ok}/{len(res)} = {ok/len(res):.3f} | base {okb}/{len(res)} = {okb/len(res):.3f}")
    print("gains:", [(x["question"][:60], x["j_base"], x["j"]) for x in res if x["j"] == 1 and x["j_base"] == 0])
    print("pertes:", [(x["question"][:60], x["j_base"], x["j"]) for x in res if x["j"] == 0 and x["j_base"] == 1])


if __name__ == "__main__":
    main()
