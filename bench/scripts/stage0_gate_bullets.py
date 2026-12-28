#!/usr/bin/env python3
"""Engram test 1 — stage 0 (no LLM, no key): weak-support bullet lines in the 500.

For each LongMemEval-S question, rebuild the v82 core context (`anima contexte --large
--today`, same import as bench_v82_core_obs.core_ctx), then look at the bullet lines the
context serves (OBSERVATIONS, LIGNES RETENUES, REGISTRE DES DATES):

  support(line) = number of distinct question words (>= 3 letters, stop words removed,
                  accents folded, lowercase) found in the line.

  weak   = support <= 1
  gated  = the same context with weak bullets removed (session blocks untouched)

Question asked: how much text would a gate on weak bullets cut, and would it cost a
gold answer string? Writes one JSON line per question (--out) and prints the summary.

Usage:
  python3 bench/scripts/stage0_gate_bullets.py [--n 500] [--out /tmp/gate500.jsonl] \
      [--data ~/Projects/memoire-anima/bench-publics/longmemeval_s_cleaned.json]
"""
import argparse, json, os, re, shutil, subprocess, sys, tempfile, time, unicodedata
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
ANIMA = str(Path.home() / "Projects/anima-studio/target/release/anima")
DATA = Path.home() / "Projects/memoire-anima/bench-publics/longmemeval_s_cleaned.json"
OCCP = HERE.parent / "logs/occ_v68.jsonl"

STOP = set("""a an the and or but if of to in on at for with from by is are was were be been being am do does did
have has had will would can could should may might this that these those it its he she they them his her their
you your i me my we our as so not no up out about into over after before what when where who whom which how why
kind sort just also very much many more most some any all each every
my me mine myself yourself himself herself itself ourselves themselves""".split())


def fold(s):
    s = unicodedata.normalize("NFD", s)
    return "".join(c for c in s if unicodedata.category(c) != "Mn").lower()


def toks(s):
    return [w for w in re.findall(r"[a-z0-9]+", fold(s)) if len(w) >= 3 and w not in STOP]


def norm(s):
    return " ".join(re.findall(r"[a-z0-9]+", fold(s)))


def load():
    D = json.load(open(DATA))
    OCC = {}
    for l in open(OCCP):
        d = json.loads(l)
        OCC[d["qi"]] = d.get("occ") or []
    return D, OCC


D, OCC = [], {}


def core_ctx(qi):
    q = D[qi]
    home = tempfile.mkdtemp(prefix="gate_")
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
        p = subprocess.run([ANIMA, "contexte", q["question"], "--large", "--today", qd], env=env, capture_output=True, timeout=120)
        return p.stdout.decode()
    finally:
        shutil.rmtree(home, ignore_errors=True)


SECTIONS = ("OBSERVATIONS", "LIGNES", "REGISTRE")


def parse(ctx):
    """Return (bullets by section, session ids on the SESSION headers)."""
    lines = ctx.splitlines()
    sec, bullets, sess = None, {}, []
    for l in lines:
        if l.startswith("### "):
            sec = l[4:].split(" ")[0].upper()
            continue
        if l.startswith("- ") and sec in SECTIONS:
            bullets.setdefault(sec, []).append(l)
    for l in lines:
        if l.startswith("### SESSION"):
            m = re.search(r"\[([^\]]+)\]\s*$", l.strip())
            if m:
                sess.append(m.group(1).strip())
    return bullets, sess


def one(qi):
    q = D[qi]
    ctx = core_ctx(qi)
    qt = toks(q["question"])
    bullets, sess = parse(ctx)
    per_sec, out_b = {}, []
    for sec, ls in bullets.items():
        d = per_sec.setdefault(sec, {"n": 0, "s0": 0, "s1": 0, "s2": 0, "chars": 0})
        for l in ls:
            s = len(set(qt) & set(toks(l)))
            out_b.append((sec, s, l))
            d["n"] += 1; d["chars"] += len(l) + 1
            d["s0" if s == 0 else "s1" if s == 1 else "s2"] += 1

    ng = norm(str(q.get("answer") or ""))
    nctx = norm(ctx)
    gold_in_ctx = bool(ng) and ng in nctx
    gold_in_bullets = bool(ng) and any(ng in norm(l) for _, _, l in out_b)
    strong_hit = bool(ng) and any(ng in norm(l) for _, s, l in out_b if s >= 2)
    gold_only_weak = bool(ng) and gold_in_bullets and not strong_hit

    weak = [b for b in out_b if b[1] <= 1]
    weak_chars = sum(len(b[2]) for b in weak)
    keep, sec = [], None
    for l in ctx.splitlines(keepends=True):
        if l.startswith("### "):
            sec = l[4:].split(" ")[0].upper()
        elif l.startswith("- ") and sec in SECTIONS and len(set(qt) & set(toks(l))) <= 1:
            continue
        keep.append(l)
    gated = "".join(keep)
    ans_sess = set(q.get("answer_session_ids") or [])
    return {
        "qi": qi, "type": q["question_type"], "q": q["question"], "gold": ng[:80],
        "ctx_len": len(ctx), "n_sessions": len(sess),
        "per_sec": per_sec, "n_bullets": len(out_b),
        "weak": len(weak), "weak_chars": weak_chars,
        "gated_len": len(gated),
        "pct_saved": round(100 * (len(ctx) - len(gated)) / max(1, len(ctx)), 2),
        "gold_in_ctx": gold_in_ctx, "gold_in_bullets": gold_in_bullets,
        "gold_only_weak": gold_only_weak,
        "gold_after_gate": bool(ng) and ng in norm(gated),
        "sess_hit": (len(ans_sess & set(sess)) > 0) if ans_sess else None,
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--n", type=int, default=500)
    ap.add_argument("--out", default=str(Path(tempfile.gettempdir()) / "gate500.jsonl"))
    ap.add_argument("--data", default=str(DATA))
    a = ap.parse_args()
    global D, OCC
    D, OCC = load()
    t0 = time.time()
    rows = []
    with ThreadPoolExecutor(max_workers=8) as ex, open(a.out, "w") as f:
        for i, r in enumerate(ex.map(one, range(min(a.n, len(D)))), 1):
            rows.append(r)
            f.write(json.dumps(r, ensure_ascii=False) + "\n"); f.flush()
            if i % 100 == 0:
                print(f"{i}/{len(rows)} ({time.time()-t0:.0f}s)", flush=True)
    import statistics as st
    tb = sum(r["n_bullets"] for r in rows); tw = sum(r["weak"] for r in rows)
    print(f"n={len(rows)} bullets={tb} weak={tw} ({tw/tb:.3f}) "
          f"saved_med={st.median(r['pct_saved'] for r in rows):.1f}% "
          f"gold_ctx={sum(r['gold_in_ctx'] for r in rows)} "
          f"gold_bullets={sum(r['gold_in_bullets'] for r in rows)} "
          f"only_weak={sum(r['gold_only_weak'] for r in rows)} "
          f"after_gate={sum(r['gold_after_gate'] for r in rows)} "
          f"sess_hit={sum(bool(r['sess_hit']) for r in rows)}/{sum(r['sess_hit'] is not None for r in rows)}")
    print(f"jsonl -> {a.out}  ({time.time()-t0:.0f}s)")


if __name__ == "__main__":
    main()
