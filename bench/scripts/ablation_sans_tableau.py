#!/usr/bin/env python3
"""V2.3 ablation — le même lecteur (v42, contexte E1-10) SANS la passe « tableau de preuves ».
Compare avec v57 (avec tableau) sur les 500. Écrit bench_v57_full.sans_tableau.jsonl.
"""
import importlib.util, json, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v42", HERE / "bench_v42_e10.py")
v42 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v42)
m = v42.m
ask = v42.ask
OBSFULL = HERE / "diag_full" / "obs"


def run(args):
    q, obs_raw = args
    qi = m.QINDEX[id(q)]
    ctx, _, _ = v42.build_ctx(q, obs_raw)
    ans = ask(v42.SYS_T2, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "j": j, "ans": str(ans)[:200],
            "gold": str(q.get("answer") or "")[:200], "ctx_len": len(ctx), "sans_tableau": True}


def main():
    qis = list(range(len(m.D)))
    obs = {qi: (OBSFULL / f"q{qi}.txt").read_text() for qi in qis}
    out = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run, [(m.D[qi], obs[qi]) for qi in qis]), 1):
            out.append(r)
            if i % 25 == 0:
                print(f"sans tableau … {i}/{len(qis)} acc {sum(x['j'] for x in out)/len(out):.3f}", flush=True)
    with open(HERE / "bench_v57_full.sans_tableau.jsonl", "w") as f:
        for r in out:
            f.write(json.dumps(r, ensure_ascii=False) + "\n")
    j = sum(r["j"] for r in out)
    print(f"SANS TABLEAU : {j}/{len(out)} = {j/len(out):.3f} | coût {v42.USAGE['cost']:.3f} $", flush=True)


if __name__ == "__main__":
    main()
