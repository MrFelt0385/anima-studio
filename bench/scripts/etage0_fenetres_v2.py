import json, re, numpy as np
from pathlib import Path
from collections import defaultdict
H=Path(__file__).resolve().parent
D=json.loads((H/"longmemeval_s_cleaned.json").read_text())
EMB=np.load(H/"retrieval_sessions_e5.npy"); IDX=json.loads((H/"retrieval_sessions_index.json").read_text())
from sentence_transformers import SentenceTransformer
M=SentenceTransformer("intfloat/multilingual-e5-small",device="cpu",local_files_only=True)
QE=np.asarray(M.encode(["query: "+q["question"] for q in D],batch_size=64,normalize_embeddings=True,show_progress_bar=False),float)
qs={}
for i,(qi,si) in enumerate(IDX): qs.setdefault(qi,[i,i])[1]=i+1
src=(H/"bench_v14.py").read_text(); pre=src.split('print("LME 500')[0]
g={"__file__":str(H/"bench_v14.py"),"__name__":"v14"}; exec(compile(pre,"v14","exec"),g)
bm25_idx=g["bm25_idx"]; prep_lme=g["prep_lme"]; tok=g["tok"]
NUM=re.compile(r"\d+")
WS=(0,1,2,3,5,100)
hit={w:0 for w in WS}; nq=0; chars={w:[] for w in WS}; frac={w:[] for w in WS}
for qi,q in enumerate(D):
    lines,docs,df,n,avgdl=prep_lme(q)
    sids=q["haystack_session_ids"]; gold=set(q["answer_session_ids"])
    ii=bm25_idx(docs,df,n,avgdl,q["question"],30,expand=5)
    ls=[]
    for si,s in enumerate(q["haystack_sessions"]): ls+=[sids[si]]*len(s)
    bm={}
    for pos,i in enumerate(ii):
        if i<len(ls): bm.setdefault(ls[i],float(len(ii)-pos))
    bma={s:bm.get(s,0.0) for s in sids}
    sims=EMB[slice(*qs[qi])]@QE[qi]
    dn={sids[j]:float(sims[j]) for j in range(min(len(sids),len(sims)))}
    norm=lambda d:{k:(x-min(d.values()))/(max(d.values())-min(d.values())+1e-9) for k,x in d.items()}
    nb,nd=norm(bma),norm(dn)
    sc={s:nb[s]+0.5*nd[s] for s in sids}
    top=sorted(sids,key=lambda s:-sc[s])[:5]
    gs=[s for s in top if s in gold]
    if not gs: continue
    ans=str(q.get("answer") or "")
    at=set(tok(ans))|set(NUM.findall(ans))
    starts={}; a=0
    for si,s in enumerate(q["haystack_sessions"]): starts[sids[si]]=a; a+=len(s)
    anchor={}
    for i in ii:
        if i<len(ls):
            sd=ls[i]
            if sd not in anchor: anchor[sd]=i
    nq+=1
    for w in WS:
        ok=False; tot=0
        for s in gs:
            si=sids.index(s); turns=q["haystack_sessions"][si]
            if s in anchor and turns:
                loc=max(0,min(anchor[s]-starts[s],len(turns)-1))
                lo,hi=max(0,loc-w),min(len(turns),loc+w+1)
            else: lo,hi=0,len(turns)
            txt="\n".join((t.get("content") or "") for t in turns[lo:hi])
            tot+=len(txt)
            if at & (set(tok(txt))|set(NUM.findall(txt))): ok=True
        if ok: hit[w]+=1
        chars[w].append(tot)
        # ratio chars fenêtre/texte intégral des mêmes sessions
        full=sum(len(t.get("content") or "") for s in gs for t in q["haystack_sessions"][sids.index(s)])
        frac[w].append(tot/max(1,full))
print("n=",nq)
for w in WS:
    print(f"±{w}: couv {hit[w]/nq:.3f} · chars médian {int(np.median(chars[w]))} · part du texte intégral {np.median(frac[w]):.2f}")
