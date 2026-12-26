#!/usr/bin/env python3
"""v43 — confirmation E1-10 sur un échantillon NEUF (seed 7, 20 par type = 120 questions).

Deux étapes :
 1. si diag_v43/obs/q<qi>.txt manque : calcule l'observation (compress LLM du haystack)
    et l'écrit (coût ~2,4 $ pour 120 questions).
 2. pour chaque variante ("base" = SEL5+T ; "trio" = + pièces datées + numéros de jour +
    prompt lecteur v2) : n passages, écrit bench_v43_<variante>_<tag>.jsonl.

Usage :
  python3 bench_v43_confirm.py obs            # construit les observations (si absentes)
  python3 bench_v43_confirm.py base A 3       # 3 passages de la baseline
  python3 bench_v43_confirm.py trio A 3       # 3 passages du trio E1-10
"""
import importlib.util, json, sys, random
from pathlib import Path
from collections import defaultdict
from concurrent.futures import ThreadPoolExecutor

HERE = Path(__file__).resolve().parent


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, HERE / path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod


v42 = load("v42", "bench_v42_e10.py")
m = v42.m   # un seul exemplaire du module : QINDEX est indexé par id(q)


def base_ctx(q, obs_raw):
    """Le contexte SEL5+T d'origine (copie de build_ctx de v39, même module m)."""
    lines, docs, df, n, avgdl = m.prep_lme(q)
    ii = m.bm25_idx(docs, df, n, avgdl, q["question"], 30, expand=5)
    sids = q["haystack_session_ids"]
    line_sess = []
    for si, s in enumerate(q["haystack_sessions"]):
        line_sess += [sids[si]] * len(s)
    top_sids = m.select_sids(q, ii, line_sess, w=0.5, k=5)
    top = m.sessions_block(q, top_sids)
    obs = m.compact(obs_raw, q)[:3056]
    rec, _ = m.recent_lme(q)
    olines = [l for l in obs.split("\n") if l.strip()]
    rappel = "\n".join(olines[-3:]) if olines else ""
    ctx = ("## THEME — OBSERVATIONS (dates, priorite, J-N)\n" + obs
           + "\n\n## LE LEVIER — REPERES DE TEMPS\n" + m.fulcrum(q)
           + "\n\n## VOIX FINE — SESSIONS RECENTES (texte exact, roles)\n" + rec
           + "\n\n## ECHOS — SESSIONS RETROUVEES (texte integral, roles)\n" + top
           + "\n\n## COLONNES D'ANGLE — les 3 derniers reperes (rappel)\n" + rappel)
    return ctx

OBS_DIR = HERE / "diag_v43" / "obs"
SEED = 7
PER_TYPE = 20


def sample_qis():
    by = defaultdict(list)
    for qi, q in enumerate(m.D):
        by[q["question_type"]].append(qi)
    rng = random.Random(SEED)
    s = []
    for t in sorted(by):
        s += rng.sample(by[t], min(PER_TYPE, len(by[t])))
    s.sort()
    return s


def ensure_obs(qis):
    OBS_DIR.mkdir(parents=True, exist_ok=True)
    todo = [qi for qi in qis if not (OBS_DIR / f"q{qi}.txt").exists()]
    print(f"obs : {len(qis) - len(todo)} déjà là, {len(todo)} à calculer", flush=True)

    def one(qi):
        q = m.D[qi]
        try:
            o = m.compress(m.flat(q))
        except Exception as e:
            return qi, 0, str(e)[:100]
        (OBS_DIR / f"q{qi}.txt").write_text(o or "")
        return qi, len(o or ""), ""

    with ThreadPoolExecutor(max_workers=4) as ex:
        for i, (qi, n, err) in enumerate(ex.map(one, todo), 1):
            if i % 10 == 0 or err:
                print(f"obs {i}/{len(todo)} qi={qi} len={n} {err}", flush=True)


def run(args):
    q, obs_raw, variant = args
    qi = m.QINDEX[id(q)]
    if variant == "base":
        ctx = base_ctx(q, obs_raw)
        syscode = m.SYS_T
    else:
        ctx, _, _ = v42.build_ctx(q, obs_raw)
        syscode = v42.SYS_T2
    ans = v42.ask(syscode, f"CONTEXT:\n{ctx}\n\nQuestion: {q['question']}", 70)
    jprompt = m.JP.prompt_for(q["question_type"], q["question"], str(q.get("answer") or ""), ans)
    o = v42.ask("", jprompt, 5)
    j = 1 if ("yes" in o.lower() and "no" not in o.lower()) else 0
    return {"qi": qi, "type": q["question_type"], "j": j, "juge_brut": str(o)[:100],
            "ans": str(ans)[:200], "gold": str(q.get("answer") or "")[:200],
            "ctx_len": len(ctx), "variant": variant, "seed": SEED}


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "obs"
    qis = sample_qis()
    if mode == "obs":
        print("échantillon seed", SEED, ":", len(qis), "questions")
        ensure_obs(qis)
        return
    tag = sys.argv[2] if len(sys.argv) > 2 else "A"
    n_passes = int(sys.argv[3]) if len(sys.argv) > 3 else 1
    ensure_obs(qis)
    obs = {qi: (OBS_DIR / f"q{qi}.txt").read_text() for qi in qis}
    for p in range(n_passes):
        before = v42.USAGE["cost"]
        out = []
        with ThreadPoolExecutor(max_workers=8) as ex:
            for i, r in enumerate(ex.map(run, [(m.D[qi], obs[qi], mode) for qi in qis]), 1):
                out.append(r)
                if i % 30 == 0:
                    print(f"{mode} pass {p + 1} … {i}/{len(qis)}", flush=True)
        with open(HERE / f"bench_v43_{mode}_{tag}.jsonl", "w") as f:
            for r in out:
                f.write(json.dumps(r, ensure_ascii=False) + "\n")
        j = sum(r["j"] for r in out)
        print(f"{mode} pass {p + 1} : {j}/{len(out)} = {j / len(out):.3f} | coût {v42.USAGE['cost'] - before:.3f} $", flush=True)


if __name__ == "__main__":
    main()
