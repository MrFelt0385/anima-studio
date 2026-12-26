#!/usr/bin/env python3
"""v62 — le banc branché sur le CŒUR d'Anima Studio.

Ingestion : passe d'extraction → occurrences (date, sujet, quoi, statut, citation)
→ `anima registre import` dans un ANIMA_HOME par question (journal réel).
Lecture : `anima registre --json` → texte du registre → lecteur → juge.
Écrit logs_core_v62.jsonl. Coût attendu ~2 $.
"""
import importlib.util, json, re, subprocess, tempfile, shutil, os
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("v59", HERE / "bench_v59_recall.py")
v59 = importlib.util.module_from_spec(spec); spec.loader.exec_module(v59)
m = v59.m
ask = v59.ask
v42 = v59.v42
ANIMA = str(Path.home() / "Projects/anima-studio/target/release/anima")

SYS_EXTRACT = (
    "You are the ingestion pass of a local memory engine. You receive dated conversation sessions "
    "between a user and an assistant. Extract EVERY concrete occurrence about the USER that a future "
    "question could ask about: things done (bought, visited, attended, finished...), states and facts, "
    "plans, preferences, numbers, dates. Skip small talk, the assistant's general advice and hypotheticals.\n"
    "Output ONLY JSON lines, one object per line, no markdown, no numbering:\n"
    '{"date":"YYYY-MM-DD","sujet":"short lowercase topic (1-3 words)","quoi":"short neutral statement '
    '<= 15 words","statut":"fait or plan","citation":"exact quote <= 25 words copied from the text"}\n'
    "Rules: date = the date of the session the quote comes from (the ### SESSION YYYY-MM-DD header); "
    "keep numbers, names and titles exactly as written; never invent; at least 3 lines, at most 60 lines."
)

SYS_ANSWER_CORE = (
    v42.SYS_T2
    + " A MEMORY REGISTRY prepared by a memory engine is provided: one line per occurrence "
      "— date | topic | what | status (fait=done, plan=planned) — sorted oldest to newest. "
      "Use ONLY the registry: filter the rows relevant to the question, count them when the question "
      "asks how many, take the most recent date when values conflict, copy the numbers as written. "
      "Answer in one short sentence."
)

_DATE = re.compile(r"\b\d{4}-\d{2}-\d{2}\b")


def extract_input(q, k=12, cap=55000):
    lines, docs, df, n, avgdl = m.prep_lme(q)
    ii = m.bm25_idx(docs, df, n, avgdl, q["question"], 80, expand=5)
    sids = q["haystack_session_ids"]
    line_sess = []
    for si, s in enumerate(q["haystack_sessions"]):
        line_sess += [sids[si]] * len(s)
    top_sids = m.select_sids(q, ii, line_sess, w=0.5, k=k)
    blocks = []
    for sid in top_sids:
        si = sids.index(sid)
        date = q["haystack_dates"][si][:10].replace("/", "-") if si < len(q["haystack_dates"]) else ""
        body = "\n".join(
            f"{t.get('role','?')}: {(t.get('content') or '')[:3500]}" for t in q["haystack_sessions"][si]
        )
        blocks.append(f"### SESSION {date} ({sid})\n{body}")
    blocks.sort(key=lambda b: b[12:22])
    out, tot = [], 0
    for b in blocks:
        if tot + len(b) > cap:
            break
        out.append(b); tot += len(b)
    return "\n\n".join(out)


def parse_occ(txt):
    occ = []
    for line in str(txt).splitlines():
        line = line.strip().strip("`")
        if line.startswith("- "):
            line = line[2:]
        i = line.find("{")
        if i < 0:
            continue
        try:
            o = json.loads(line[i:])
        except Exception:
            continue
        d = str(o.get("date", ""))
        dm = _DATE.search(d)
        if not dm or not o.get("quoi"):
            continue
        occ.append({
            "date": dm.group(0),
            "sujet": str(o.get("sujet", "general"))[:40] or "general",
            "quoi": str(o.get("quoi"))[:160],
            "statut": "plan" if str(o.get("statut", "")).lower().startswith("plan") else "fait",
            "citation": str(o.get("citation", ""))[:300],
            "source": "s:ingest",
        })
    return occ


def run_one(qi):
    q = m.D[qi]
    text = extract_input(q)
    raw = ask(SYS_EXTRACT, "SESSIONS:\n" + text, 1800)
    occ = parse_occ(raw)
    home = tempfile.mkdtemp(prefix="anima62_")
    env = dict(os.environ, ANIMA_HOME=home)
    reg_txt, count = "", 0
    try:
        jl = Path(home) / "occ.jsonl"
        jl.write_text("\n".join(json.dumps(o, ensure_ascii=False) for o in occ))
        subprocess.run([ANIMA, "registre", "import", str(jl)], env=env, capture_output=True, timeout=60)
        p = subprocess.run([ANIMA, "registre", "--json"], env=env, capture_output=True, timeout=60)
        data = json.loads(p.stdout.decode() or "{}")
        rows = sorted(data.get("occurrences", []), key=lambda o: (o.get("date", ""), o.get("repere", "")))
        count = len(rows)
        reg_txt = "\n".join(
            f"{o.get('date','')} | {o.get('sujet','')} | {o.get('quoi','')} | {o.get('statut','')}" for o in rows
        )
    finally:
        shutil.rmtree(home, ignore_errors=True)
    ans = ask(SYS_ANSWER_CORE,
              f"MEMORY REGISTRY ({count} occurrences):\n{reg_txt}\n\nQuestion: {q['question']}", 80)
    jp = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = ask("", jp, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "question": q["question"],
            "gold": str(q.get("answer") or ""), "ans": str(ans)[:300], "j": j,
            "juge_brut": str(o)[:80], "n_occ": count, "occ_json": json.dumps(occ, ensure_ascii=False)[:4000],
            "reg_txt": reg_txt[:3000]}


def main():
    out = open(HERE / "logs_core_v62.jsonl", "w")
    res = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(run_one, range(len(m.D))), 1):
            res.append(r)
            out.write(json.dumps(r, ensure_ascii=False) + "\n"); out.flush()
            if i % 25 == 0:
                print(f"{i}/500 — {sum(x['j'] for x in res)}/{len(res)} = {sum(x['j'] for x in res)/len(res):.3f}", flush=True)
    out.close()
    ok = sum(x["j"] for x in res)
    by = {}
    for x in res:
        d = by.setdefault(x["type"], [0, 0]); d[0] += x["j"]; d[1] += 1
    for k, (a, n) in sorted(by.items()):
        print(f"  {k:26s} {a}/{n} = {a/n:.3f}")
    print(f"V62 CŒUR : {ok}/500 = {ok/500:.3f} (banc v61 : 430/500 = 0.860)")
    print("occ moyennes :", round(sum(x["n_occ"] for x in res) / max(1, len(res)), 1))
    print("coût :", round(v42.USAGE.get("cost", 0), 4), "$")


if __name__ == "__main__":
    main()
