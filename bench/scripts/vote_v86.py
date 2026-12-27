#!/usr/bin/env python3
"""v86 — T5 stage 1 : self-consistency (vote best-of-3) sur 120 questions
= les 75 échecs du v82 + 45 réussites tirées au sort (graine 0).
Même contexte, mêmes prompts ; seule la réponse est échantillonnée 3 fois
(température 0.6) puis un voteur choisit la réponse majoritaire.
"""
import importlib.util, json, random, sqlite3, sys, urllib.request
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v82", HERE / "bench_v82_core_obs.py")
v82 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v82)
D, ask, m, v59, v42 = v82.D, v82.ask, v82.m, v82.v59, v82.v42
V = v42.V
_lock = v42._lock
USAGE = v42.USAGE


def askt(system, user, mt=70, temp=0.6):
    msgs = ([{"role": "system", "content": system}] if system else []) + [{"role": "user", "content": user}]
    payload = {"model": V.MODEL, "temperature": temp, "max_tokens": mt,
               "reasoning": {"enabled": False}, "messages": msgs}
    req = urllib.request.Request(V.BASE + "/chat/completions", data=json.dumps(payload).encode(),
                                 headers={"Content-Type": "application/json",
                                          "Authorization": "Bearer " + V.KEY})
    for a in (1, 2):
        try:
            r = json.load(urllib.request.urlopen(req, timeout=180, context=V.CTX))
            u = r.get("usage") or {}
            with _lock:
                USAGE["prompt"] += u.get("prompt_tokens", 0)
                USAGE["completion"] += u.get("completion_tokens", 0)
                USAGE["cost"] += u.get("cost", 0) or 0.0
                USAGE["calls"] += 1
            return (r["choices"][0]["message"].get("content") or "").strip()
        except Exception:
            if a == 2:
                return ""


VOTE_SYS = ("You are given a question and three independently written answers (1, 2, 3). "
            "Which answer is best supported by the majority of the three? "
            "Reply with one digit only: 1, 2 or 3.")


def run_one(qi):
    q = D[qi]
    ctx = v82.core_ctx(q, qi)
    tbl = ask(v59.SYS_TABLE, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 500)
    ans3 = [askt(v59.SYS_ANSWER, f"EVIDENCE TABLE:\n{tbl}\n\nCONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70, 0.6)
            for _ in range(3)]
    v = ask(VOTE_SYS, f"Question: {q['question']}\n\n1) {ans3[0]}\n\n2) {ans3[1]}\n\n3) {ans3[2]}", 3)
    pick = next((i for i in (0, 1, 2) if str(i + 1) in (v or "")), 0)
    ans = ans3[pick]
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "j_v82": V82[qi], "ans3": [a[:300] for a in ans3],
            "vote_brut": str(v)[:20], "pick": pick, "ans": str(ans)[:300], "j": j,
            "juge_brut": str(o)[:80]}


V82 = {}
for _l in open(HERE / "logs_core_v82.jsonl"):
    _d = json.loads(_l); V82[_d["qi"]] = _d["j"]


def main():
    fail = sorted(i for i, j in V82.items() if not j)
    ok = sorted(i for i, j in V82.items() if j)
    rnd = random.Random(0); rnd.shuffle(ok)
    QIS = fail + sorted(ok[:45])
    print(f"échantillon: {len(fail)} échecs + 45 réussites = {len(QIS)}", flush=True)
    out = open(HERE / "logs_core_v86_vote.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, QIS), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            if i % 10 == 0:
                print(f"{i}/{len(QIS)} — vote {sum(x['j'] for x in res)}/{len(res)}· v82 même échantillon {sum(x['j_v82'] for x in res)}/{len(res)}", flush=True)
    out.close()
    perdu = sum(1 for x in res if x["j_v82"] == 1 and x["j"] == 0)
    gagne = sum(1 for x in res if x["j_v82"] == 0 and x["j"] == 1)
    print(f"v86 VOTE (best-of-3) : {sum(x['j'] for x in res)}/{len(res)} = {sum(x['j'] for x in res)/len(res):.3f}"
          f" | v82 même échantillon : {sum(x['j_v82'] for x in res)}/{len(res)} = {sum(x['j_v82'] for x in res)/len(res):.3f}")
    print(f"  gagnées {gagne}, perdues {perdu}, net {gagne - perdu}")
    by = {}
    for x in res:
        d = by.setdefault(x["type"], [0, 0, 0]); d[0] += x["j"]; d[1] += x["j_v82"]; d[2] += 1
    for k, (a, b, n) in sorted(by.items()):
        print(f"  {k:26s} vote {a}/{n} = {a/n:.3f} | v82 {b}/{n} = {b/n:.3f}")
    print("coût :", round(USAGE.get("cost", 0), 4), "$")


if __name__ == "__main__":
    main()
