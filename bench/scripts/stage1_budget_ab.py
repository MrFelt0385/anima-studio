#!/usr/bin/env python3
"""Stage 1 — budget A/B (paid reader, 100 questions): does a smaller context change the answers?

Question (Engram's allocation law): the reader's context is capped at 80 000 chars; the
bullet lists are fixed, the rest goes to session text. Arm "half" halves the cap
(ANIMA_MAX_CHARS=40000), so the reader gets the same memory list and half the reading
text. Same protocol and sample as stage1_gate_ab (first 100 of the stratified seed
20261229), reader deepseek-v4.1-flash-1214, same judge.

Usage: python3 stage1_budget_ab.py [--n 100] [--cap 40000] [--workers 8]
"""
import argparse
import importlib.util
import json
import os
import subprocess
import tempfile
import threading
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent

spec = importlib.util.spec_from_file_location("s1", HERE / "stage1_gate_ab.py")
s1 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(s1)
s0 = s1.s0

ANIMA = s0.ANIMA
_ctx_lock = threading.Lock()


def ctx_cap(qi, cap):
    """The v82 core_ctx with an optional ANIMA_MAX_CHARS (None = default 80 000)."""
    q = s0.D[qi]
    home = tempfile.mkdtemp(prefix="bud_")
    env = dict(os.environ, ANIMA_HOME=home)
    if cap:
        env["ANIMA_MAX_CHARS"] = str(cap)
    rows = []
    for sid, date, sess in zip(q["haystack_session_ids"], q["haystack_dates"], q["haystack_sessions"]):
        tours = [{"role": t.get("role", "user"), "texte": (t.get("content") or "")} for t in sess]
        rows.append(json.dumps({"id": sid, "date": date[:10].replace("/", "-"), "titre": "", "tours": tours}, ensure_ascii=False))
    f = Path(home) / "s.jsonl"
    f.write_text("\n".join(rows))
    subprocess.run([ANIMA, "session", "import", str(f)], env=env, capture_output=True, timeout=120)
    occs = s0.OCC.get(qi) or []
    if occs:
        of = Path(home) / "o.jsonl"
        of.write_text("\n".join(json.dumps(o, ensure_ascii=False) for o in occs))
        subprocess.run([ANIMA, "registre", "import", str(of)], env=env, capture_output=True, timeout=120)
    qd = q.get("question_date", "").split(" ")[0].replace("/", "-")
    p = subprocess.run([ANIMA, "contexte", q["question"], "--large", "--today", qd],
                       env=env, capture_output=True, text=True, timeout=120)
    return p.stdout


def run_one(qi, cap):
    q = s0.D[qi]
    ctx_full = ctx_cap(qi, None)
    ctx_half = ctx_cap(qi, cap)
    r_full = s1.run_arm(ctx_full, q, "full")
    r_half = s1.run_arm(ctx_half, q, "half")
    return {"qi": qi, "type": q["question_type"], "question": q["question"], "gold": str(q.get("answer") or ""),
            "full": r_full, "half": r_half,
            "chars_full": len(ctx_full), "chars_half": len(ctx_half),
            "pct_cut": round(100 * (len(ctx_full) - len(ctx_half)) / max(1, len(ctx_full)), 1)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--n", type=int, default=100)
    ap.add_argument("--cap", type=int, default=40000)
    ap.add_argument("--workers", type=int, default=8)
    ap.add_argument("--out", default=str(Path(__file__).resolve().parent.parent / "logs/stage1_budget_ab.jsonl"))
    a = ap.parse_args()
    s0.D, s0.OCC = s0.load()
    idx = s1.sample_indices(a.n)
    print("sample:", len(idx), "types:", {t: sum(1 for i in idx if s0.D[i]["question_type"] == t) for t in sorted({s0.D[i]["question_type"] for i in idx})}, flush=True)
    t0 = time.time(); rows = []
    with ThreadPoolExecutor(max_workers=a.workers) as ex, open(a.out, "w") as f:
        for k, r in enumerate(ex.map(lambda i: run_one(i, a.cap), idx), 1):
            rows.append(r); f.write(json.dumps(r) + "\n"); f.flush()
            if k % 10 == 0:
                f_ = sum(x["full"]["j"] for x in rows); h_ = sum(x["half"]["j"] for x in rows)
                print(f"{k}/{len(idx)} {time.time()-t0:.0f}s  full {f_}/{k}  half {h_}/{k}  cost {s1.USAGE['cost']:.3f}$", flush=True)
    n = len(rows)
    f_ = sum(x["full"]["j"] for x in rows); h_ = sum(x["half"]["j"] for x in rows)
    fo = sum(1 for x in rows if x["full"]["j"] == 1 and x["half"]["j"] == 0)
    ho = sum(1 for x in rows if x["full"]["j"] == 0 and x["half"]["j"] == 1)
    print(f"\nRESULT n={n}  full={f_}/{n} ({f_/n:.3f})  half={h_}/{n} ({h_/n:.3f})  full-only={fo}  half-only={ho}")
    for t in sorted(set(x["type"] for x in rows)):
        rr = [x for x in rows if x["type"] == t]
        print(f"  {t:26s} full {sum(x['full']['j'] for x in rr)}/{len(rr)}  half {sum(x['half']['j'] for x in rr)}/{len(rr)}")
    print("chars: full median", sorted(x["chars_full"] for x in rows)[n // 2], "half median", sorted(x["chars_half"] for x in rows)[n // 2], "cut median %", round(sum(x["pct_cut"] for x in rows) / n, 1))
    print("usage:", s1.USAGE)


if __name__ == "__main__":
    main()
