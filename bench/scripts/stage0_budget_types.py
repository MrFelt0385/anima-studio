#!/usr/bin/env python3
"""Stage 0 — the budget by question type: does coverage need more or fewer sessions/lines?

Engram allocates 20-25% of a fixed budget to static memory, 75-80% to computation, and
its optimum is a U. Here the same question for ANIMA: the --large context takes two
knobs, the number of sessions kept (ks, default 20) and of lines kept (kl, default 80).
We scale both (0.5x, 1x, 1.5x) on the 500 and measure, per type, how much text the
reader gets and whether the context still carries the gold (answer string, gold session).

Free: no model call. Run from anywhere:
    python3 bench/scripts/stage0_budget_types.py [--n 500] [--out /tmp/budget500.jsonl]
"""
import json, os, re, random, subprocess, sys, tempfile, time
import unicodedata
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
ANIMA = str(Path.home() / "Projects/anima-studio/target/release/anima")
DATA = Path.home() / "Projects/memoire-anima/bench-publics/longmemeval_s_cleaned.json"
OCCP = HERE.parent / "logs/occ_v68.jsonl"
SCALES = [("0.5", 10, 40), ("1.0", 20, 80), ("1.5", 30, 120)]

D, OCC = [], {}


def load():
    global D, OCC
    D = json.load(open(DATA))
    OCC = {}
    for l in open(OCCP):
        d = json.loads(l)
        OCC[d["qi"]] = d.get("occ") or []


def fold(s):
    s = unicodedata.normalize("NFD", s)
    return "".join(c for c in s if unicodedata.category(c) != "Mn").lower()


def norm(s):
    return " ".join(re.findall(r"[a-z0-9]+", fold(s)))


def ctx_q(qi, ks, kl):
    q = D[qi]
    home = tempfile.mkdtemp(prefix="bud_")
    env = dict(os.environ, ANIMA_HOME=home)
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
    p = subprocess.run([ANIMA, "contexte", q["question"], "--large", "--sessions", str(ks), "--k", str(kl), "--today", qd],
                       env=env, capture_output=True, text=True, timeout=120)
    return p.stdout


def one(qi):
    q = D[qi]
    out = {"qi": qi, "type": q["question_type"]}
    gold = str(q.get("answer") or "")
    ng = norm(gold)
    sess_ids = [s.lower() for s in (q.get("answer_session_ids") or [])]
    for sc, ks, kl in SCALES:
        ctx = ctx_q(qi, ks, kl)
        nctx = norm(ctx)
        out[sc] = {
            "len": len(ctx),
            "nsess": len(re.findall(r"^### SESSION ", ctx, re.M)),
            "nbul": sum(1 for l in ctx.splitlines() if l.startswith("- ")),
            "gold": bool(ng) and ng in nctx,
            "sess": any(s in ctx.lower() for s in sess_ids) if sess_ids else None,
        }
    return out


def main():
    import argparse
    ap = argparse.ArgumentParser()
    ap.add_argument("--n", type=int, default=500)
    ap.add_argument("--out", default=str(Path(tempfile.gettempdir()) / "budget500.jsonl"))
    a = ap.parse_args()
    load()
    random.seed(20261229)
    idx = list(range(len(D))); random.shuffle(idx); idx = idx[:a.n]
    t0 = time.time(); rows = []
    with ThreadPoolExecutor(max_workers=8) as ex, open(a.out, "w") as f:
        for k, r in enumerate(ex.map(one, idx), 1):
            rows.append(r); f.write(json.dumps(r) + "\n")
            if k % 50 == 0:
                print(f"{k}/{len(idx)} ({time.time()-t0:.0f}s)", flush=True)
    types = sorted(set(r["type"] for r in rows))
    print("\nper type — median ctx chars (gold share / session share)")
    for t in types:
        rr = [r for r in rows if r["type"] == t]
        line = f"{t:26s} n={len(rr):3d}"
        for sc, _, _ in SCALES:
            rows_ = [r[sc] for r in rr]
            med = sorted(x["len"] for x in rows_)[len(rows_) // 2]
            gold = sum(x["gold"] for x in rows_) / len(rows_)
            sess = sum(bool(x["sess"]) for x in rows_) / len(rows_)
            line += f" | {sc}x {med//1000}kc gold {gold:.2f} sess {sess:.2f}"
        print(line)
    print("\nall")
    for sc, _, _ in SCALES:
        rows_ = [r[sc] for r in rows]
        med = sorted(x["len"] for x in rows_)[len(rows_) // 2]
        print(f"  {sc}x  len_med {med//1000}kc  gold {sum(x['gold'] for x in rows_)/len(rows_):.3f}  sess {sum(bool(x['sess']) for x in rows_)/len(rows_):.3f}  nsess_med {sorted(x['nsess'] for x in rows_)[len(rows_)//2]}  nbul_med {sorted(x['nbul'] for x in rows_)[len(rows_)//2]}")
    print(f"jsonl -> {a.out} ({time.time()-t0:.0f}s)")


if __name__ == "__main__":
    main()
