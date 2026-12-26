#!/usr/bin/env python3
"""v61 — passe complète 500 questions avec le CONTEXTE ÉLARGI (v59), prompts v57.
Question : le gain des 19/81 récupérés tient-il sur les 500, sans casser les réussites ?
Écrit bench_v61_full_wide.jsonl. Coût attendu ~2,3 $.
"""
import importlib.util, json
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v59", HERE / "bench_v59_recall.py")
v59 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v59)
m = v59.m
ask = v59.ask
v42 = v59.v42
OBS = HERE / "diag_full" / "obs"


def run_one(qi):
    q = m.D[qi]
    obs = (OBS / f"q{qi}.txt").read_text()
    ctx = v59.build_ctx_wide(q, obs)
    tbl = ask(v59.SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans = ask(v59.SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "ans": str(ans)[:300], "j": j,
            "juge_brut": str(o)[:80], "ctx_len": len(ctx)}


def main():
    out = open(HERE / "bench_v61_full_wide.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, range(len(m.D))), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            if i % 50 == 0:
                print(f"{i}/500 — {sum(x['j'] for x in res)}/{len(res)} = {sum(x['j'] for x in res)/len(res):.3f}", flush=True)
    out.close()
    ok = sum(x["j"] for x in res)
    by = {}
    for x in res:
        d = by.setdefault(x["type"], [0, 0]); d[0] += x["j"]; d[1] += 1
    for k, (a, n) in sorted(by.items()):
        print(f"  {k:26s} {a}/{n} = {a/n:.3f}")
    print(f"v61 FULL WIDE : {ok}/500 = {ok/500:.3f} (v57: 407/500 = 0.814)")
    print("coût :", round(v42.USAGE.get("cost", 0), 4), "$")


if __name__ == "__main__":
    main()
