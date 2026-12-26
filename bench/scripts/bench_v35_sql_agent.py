#!/usr/bin/env python3
"""LongMemEval S — expérience E2 : le lecteur écrit ses propres requêtes (SQL/FTS)
sur le journal brut, en boucle, au lieu de recevoir un contexte figé.

Idée (Hatchery, « The bitter lesson for agent memory, part 2 ») : déléguer la
récupération au modèle au moment de la question.

Bras comparé : SEL5+T (bench_v34_s_sel5_t, 0.817 = 98/120 sur l'échantillon 20/type seed 42).
Même lecteur (raw_ask, même modèle), même juge (JP.prompt_for), mêmes questions.

Usage : python3 bench_v35_sql_agent.py [per_type] [seed]   (défaut 20 42)
Écrit bench_v35_sql_agent_resultats.json
"""
import json, re, sys, random, sqlite3
from collections import defaultdict
from pathlib import Path
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent
src = (HERE / "bench_v14.py").read_text()
pre = src.split('print("LME 500')[0]
g = {"__file__": str(HERE / "bench_v14.py"), "__name__": "v14"}
exec(compile(pre, "v14", "exec"), g)
raw_ask = g["raw_ask"]; JP = g["JP"]

D = json.loads((HERE / "longmemeval_s_cleaned.json").read_text())

MAX_ROUNDS = 3       # requêtes SQL max avant de forcer FINAL
MAX_ROWS = 15
CELL = 400           # caractères par cellule renvoyée au modèle

SYS = (
    "You answer a question about a user's past conversations. The conversations are in a SQLite "
    "database that you can query.\n"
    "Tables:\n"
    "  lines(sid TEXT, date TEXT, role TEXT, content TEXT) — one row per message.\n"
    "  lines_fts — FTS5 full-text index over lines. Example: SELECT sid, date, role, content FROM "
    "lines_fts WHERE lines_fts MATCH 'term1 OR term2' ORDER BY rank LIMIT 15\n"
    "  sessions(sid, date, text) — one row per session; text = all its messages joined by newlines.\n"
    "Only SELECT statements are executed (LIKE works too; FTS5 syntax: phrases in double quotes, OR, "
    "AND, prefix*). Dates are ISO YYYY-MM-DD.\n"
    "Reply with exactly one line, either:\n"
    "SQL: <one SELECT statement>\n"
    "or\n"
    "FINAL: <your answer, one short sentence>\n"
    "Answer rules: statements the user made about themselves are authoritative facts. When facts "
    "conflict, the most recent one by date/time wins. For time questions: the question date is "
    "given; compute the difference from the row dates step by step (days; weeks = days/7; "
    "months = days/30) and say the number."
)


def build_db(q):
    conn = sqlite3.connect(":memory:")
    conn.execute("CREATE TABLE lines (sid TEXT, date TEXT, role TEXT, content TEXT)")
    conn.execute("CREATE VIRTUAL TABLE lines_fts USING fts5(sid UNINDEXED, date UNINDEXED, role UNINDEXED, content)")
    rows = []
    for sess, date, sid in zip(q["haystack_sessions"], q["haystack_dates"], q["haystack_session_ids"]):
        d = str(date).replace("/", "-")
        for t in sess:
            content = (t.get("content") or "").strip()
            if not content:
                continue
            rows.append((sid, d, t.get("role", "?"), content))
    conn.executemany("INSERT INTO lines VALUES (?,?,?,?)", rows)
    conn.executemany("INSERT INTO lines_fts (sid, date, role, content) VALUES (?,?,?,?)", rows)
    conn.execute(
        "CREATE VIEW sessions AS SELECT sid, date, GROUP_CONCAT(role || ': ' || content, char(10)) AS text "
        "FROM lines GROUP BY sid"
    )
    conn.execute("PRAGMA query_only = ON")
    return conn


def run_sql(conn, sql):
    sql = sql.strip().strip("`").strip()
    body = sql.rstrip(";").rstrip()
    if ";" in body:
        return None, "one statement at a time"
    if not re.match(r"(?is)^(select|with)\b", sql):
        return None, "only SELECT statements are accepted"
    try:
        cur = conn.execute(sql)
        cols = [d[0] for d in cur.description]
        rows = cur.fetchmany(MAX_ROWS + 1)
    except Exception as e:  # noqa: BLE001
        return None, f"SQL error: {e}"
    more = len(rows) > MAX_ROWS
    rows = rows[:MAX_ROWS]
    out = " | ".join(cols) + "\n" + "\n".join(
        " | ".join(str(c)[:CELL].replace("\n", " ") for c in r) for r in rows
    )
    if more:
        out += "\n... (more rows)"
    return out, None


def answer_one(args):
    q, qi = args
    conn = build_db(q)
    qd = q.get("question_date") or ""
    hist = ""
    ans = ""
    for rnd in range(MAX_ROUNDS + 1):
        user = f"Question date: {qd}\nQuestion: {q['question']}\n"
        if hist:
            user += "\n" + hist + "\n"
        if rnd == MAX_ROUNDS:
            user += "\nNo more queries: reply FINAL: <answer>."
        rep = raw_ask(SYS, user, 120).strip()
        m = re.search(r"FINAL\s*:\s*(.*)", rep, re.S | re.I)
        if m:
            ans = m.group(1).strip()
            break
        m = re.search(r"SQL\s*:\s*(.*)", rep, re.S | re.I)
        if not m:
            ans = rep
            break
        sql = m.group(1).strip().split("\n")[0].strip()
        out, err = run_sql(conn, sql)
        hist += f"\nSQL: {sql}\n"
        hist += f"RESULT:\n{out}\n" if err is None else f"ERROR: {err}\n"
    if not ans:
        ans = raw_ask(SYS, f"Question date: {qd}\nQuestion: {q['question']}\nAnswer in one short sentence.", 60)
    o = raw_ask("", JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans), 5)
    return {
        "qi": qi,
        "type": q["question_type"],
        "j": 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0,
        "n_sql": hist.count("SQL:"),
        "ans": ans[:160],
    }


def main():
    per_type = int(sys.argv[1]) if len(sys.argv) > 1 else 20
    seed = int(sys.argv[2]) if len(sys.argv) > 2 else 42
    by = defaultdict(list)
    for qi, q in enumerate(D):
        by[q["question_type"]].append(qi)
    rng = random.Random(seed)
    picked = []
    for t in sorted(by):
        picked += rng.sample(by[t], min(per_type, len(by[t])))
    picked.sort()
    sample = [(D[i], i) for i in picked]
    print(f"Échantillon apparié : {len(sample)} questions ({per_type}/type, seed {seed})", flush=True)
    out = []
    with ThreadPoolExecutor(max_workers=8) as ex:
        for i, r in enumerate(ex.map(answer_one, sample), 1):
            out.append(r)
            if i % 10 == 0:
                print(f"… {i}/{len(sample)}", flush=True)
    per = defaultdict(list)
    for r in out:
        per[r["type"]].append(r["j"])
    lines = [f"=== ANIMA v35-SQL-AGENT — LongMemEval S — échantillon {len(sample)} ({per_type}/type, seed {seed}) ==="]
    for c in sorted(per):
        lines.append(f"  {c:28s} {sum(per[c])/len(per[c]):.2f} (n={len(per[c])})")
    glob = sum(r["j"] for r in out) / len(out)
    lines.append(f"  GLOBAL : {glob:.3f} ({sum(r['j'] for r in out)}/{len(out)})")
    lines.append(f"  SQL/appel : {sum(r['n_sql'] for r in out)/len(out):.1f}")
    txt = "\n".join(lines)
    (HERE / "bench_v35_sql_agent_resultats.json").write_text(
        json.dumps({"n": len(sample), "per_type": per_type, "seed": seed, "global": glob, "rows": out}, ensure_ascii=False)
    )
    print(txt)


if __name__ == "__main__":
    main()
