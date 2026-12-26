#!/usr/bin/env python3
"""Test ciblé : l'expansion de requête (termes ajoutés par le LLM) fait-elle entrer la
réponse dans le contexte ? Mesure déterministe (mot le plus long de la réponse
présent dans le contexte), sur les 24 questions temporellent cadrées."""
import json, re, os, subprocess, tempfile, shutil
import cible_temps_llm as c

STOP = set("the a an of to and in on at for with by my your our their his her it its is was were did do does not no you i me from that this what which who where when how about after before last week month year ago".split())

SYS = ("You expand a search query over a personal memory journal (English conversations between "
       "a user and an assistant). Reply with ONE line: 8 to 12 single words or short fragments, "
       "comma separated, that the user could have written when talking about this question "
       "(synonyms, objects, places, verbs). No explanation, no numbering.")

def cle(q):
    ans = str(q.get("answer") or "")
    mots = [w.lower().strip(".'") for w in re.findall(r"[A-Za-zÀ-ÿ0-9][A-Za-zÀ-ÿ0-9']+", ans)]
    cands = [w for w in mots if w not in STOP and len(w) >= 5] or [w for w in mots if w not in STOP]
    return max(cands, key=len) if cands else ""

def ctx(q, question):
    home = tempfile.mkdtemp(); env = dict(os.environ, ANIMA_HOME=home)
    try:
        rows = []
        for sid, date, sess in zip(q["haystack_session_ids"], q["haystack_dates"], q["haystack_sessions"]):
            tours = [{"role": t.get("role", "user"), "texte": (t.get("content") or "")} for t in sess]
            rows.append(json.dumps({"id": sid, "date": date[:10].replace("/", "-"), "titre": "", "tours": tours}, ensure_ascii=False))
        open(home + "/s.jsonl", "w").write("\n".join(rows))
        A = "/Users/francoisbernabe/Projects/anima-studio/target/debug/anima"
        subprocess.run([A, "session", "import", home + "/s.jsonl"], env=env, capture_output=True)
        qd = q["question_date"][:10].replace("/", "-")
        return subprocess.run([A, "contexte", question, "--large", "--today", qd],
                              env=env, capture_output=True, text=True).stdout
    finally:
        shutil.rmtree(home, ignore_errors=True)

def main():
    idx = c.cadrees()
    base_ok = 0; exp_ok = 0; n = 0
    for i in idx:
        q = c.D[i]
        k = cle(q)
        if not k: continue
        n += 1
        t0 = ctx(q, q["question"])
        ex = c.ask(SYS, "Question: " + q["question"], 80).strip().replace("\n", " ")
        terms = [w.strip(" .,;") for w in ex.split(",") if w.strip()]
        question = q["question"] + " " + " ".join(terms)
        t1 = ctx(q, question)
        o0 = k in t0.lower(); o1 = k in t1.lower()
        base_ok += o0; exp_ok += o1
        if o0 != o1:
            print(("+ " if o1 else "- "), k, "|", q["question"][:70], "| expansion:", ex[:110])
    print(f"présence du mot-clé : sans expansion {base_ok}/{n} · avec expansion {exp_ok}/{n}")

if __name__ == "__main__":
    main()
