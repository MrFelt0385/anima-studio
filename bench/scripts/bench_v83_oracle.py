#!/usr/bin/env python3
"""v83 — ORACLE du protocole actuel : seules les sessions GOLD (answer_session_ids) entrent dans le journal, même lecteur, même table de preuves, mêmes prompts que v82. Écrit logs_core_v83_oracle.jsonl.

Pour chaque question : les 53 sessions du haystack entrent dans le journal (ANIMA_HOME
temporaire) → `anima contexte "<question>" --large` → tableau de preuves → réponse → juge.
Mêmes prompts et même juge que v61. Écrit logs_core_v83_oracle.jsonl. Les occurrences du registre (logs v62) nourrissent le bloc OBSERVATIONS.
"""
import importlib.util, json, subprocess, tempfile, shutil, os, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v59", HERE / "bench_v59_recall.py")
v59 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v59)
m = v59.m
ask = v59.ask
v42 = v59.v42
ANIMA = str(Path.home() / "Projects/anima-studio/target/release/anima")
D = json.load(open(HERE / "longmemeval_s_cleaned.json"))


OCC = {}
for _l in open(HERE / "occ_local_qwen35.jsonl"):
    _d = json.loads(_l)
    OCC[_d["qi"]] = _d.get("occ") or []


def core_ctx(q, qi):
    home = tempfile.mkdtemp(prefix="v65_")
    env = dict(os.environ, ANIMA_HOME=home)
    try:
        rows = []
        gold = set(q.get("answer_session_ids") or q.get("answer_session_id") or [])
        if isinstance(gold, str): gold = {gold}
        for sid, date, sess in zip(q["haystack_session_ids"], q["haystack_dates"], q["haystack_sessions"]):
            if sid not in gold:
                continue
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
        p = subprocess.run([ANIMA, "contexte", q["question"], "--large", "--today", qd], env=env, capture_output=True, timeout=120)
        return p.stdout.decode()
    finally:
        shutil.rmtree(home, ignore_errors=True)


def run_one(qi):
    q = D[qi]
    ctx = core_ctx(q, qi)
    tbl = ask(v59.SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(v59.SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "question": q["question"], "gold": str(q.get("answer") or ""),
            "ans": str(ans)[:300], "j": j, "juge_brut": str(o)[:80], "ctx_len": len(ctx)}


def main():
    n = int(sys.argv[1]) if len(sys.argv) > 1 else len(D)
    out = open(HERE / "logs_core_v83_oracle.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, range(n)), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            if i % 25 == 0:
                print(f"{i}/{n} — {sum(x['j'] for x in res)}/{len(res)} = {sum(x['j'] for x in res)/len(res):.3f}", flush=True)
    out.close()
    ok = sum(x["j"] for x in res)
    by = {}
    for x in res:
        d = by.setdefault(x["type"], [0, 0]); d[0] += x["j"]; d[1] += 1
    for k, (a, b) in sorted(by.items()):
        print(f"  {k:26s} {a}/{b} = {a/b:.3f}")
    print(f"v83 ORACLE (sessions gold seules, protocole v82) : {ok}/{n} = {ok/n:.3f} (banc v61 : 430/500 = 0.860)")
    print("coût :", round(v42.USAGE.get("cost", 0), 4), "$")


if __name__ == "__main__":
    main()
