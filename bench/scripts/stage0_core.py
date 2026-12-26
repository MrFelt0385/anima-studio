#!/usr/bin/env python3
"""Stage 0 — le cœur seul, aucun LLM : le contexte large retrouve-t-il la bonne session ?

Pour chaque question : les 53 sessions du haystack entrent dans le journal (ANIMA_HOME
temporaire), puis `anima contexte "<question>" --large`. On regarde si la session-réponse
est dans les 12 retenues. Coût : 0 $.
"""
import json, subprocess, tempfile, shutil, os, sys
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
ANIMA = str(Path.home() / "Projects/anima-studio/target/release/anima")
D = json.load(open(HERE / "longmemeval_s_cleaned.json"))
N = int(sys.argv[1]) if len(sys.argv) > 1 else len(D)


def run_one(qi):
    q = D[qi]
    home = tempfile.mkdtemp(prefix="s0_")
    env = dict(os.environ, ANIMA_HOME=home)
    try:
        rows = []
        for sid, date, sess in zip(q["haystack_session_ids"], q["haystack_dates"], q["haystack_sessions"]):
            tours = [{"role": t.get("role", "user"), "texte": (t.get("content") or "")} for t in sess]
            rows.append(json.dumps({"id": sid, "date": date[:10].replace("/", "-"), "titre": "", "tours": tours}, ensure_ascii=False))
        f = Path(home) / "s.jsonl"
        f.write_text("\n".join(rows))
        imp = subprocess.run([ANIMA, "session", "import", str(f)], env=env, capture_output=True, timeout=120)
        if imp.returncode != 0:
            return {"qi": qi, "type": q["question_type"], "hit": False, "err": imp.stderr.decode()[:120]}
        p = subprocess.run([ANIMA, "contexte", q["question"], "--large"], env=env, capture_output=True, timeout=120)
        txt = p.stdout.decode()
        hit = any(sid in txt for sid in q["answer_session_ids"])
        return {"qi": qi, "type": q["question_type"], "hit": hit, "chars": len(txt)}
    finally:
        shutil.rmtree(home, ignore_errors=True)


def main():
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, range(N)), 1):
            res.append(r)
            if i % 50 == 0:
                print(f"{i}/{N} — rappel session-réponse {sum(x['hit'] for x in res)}/{len(res)} = {sum(x['hit'] for x in res)/len(res):.3f}", flush=True)
    ok = sum(x["hit"] for x in res)
    by = {}
    for x in res:
        d = by.setdefault(x["type"], [0, 0]); d[0] += x["hit"]; d[1] += 1
    for k, (a, b) in sorted(by.items()):
        print(f"  {k:26s} {a}/{b} = {a/b:.3f}")
    errs = [x for x in res if x.get("err")]
    if errs:
        print("erreurs :", len(errs), errs[0])
    print(f"STAGE 0 CŒUR — la session-réponse est dans le contexte large : {ok}/{N} = {ok/N:.3f}")
    Path(HERE / "stage0_core.json").write_text(json.dumps(res))


if __name__ == "__main__":
    main()
