import json, numpy as np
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
bm25_idx=g["bm25_idx"]; prep_lme=g["prep_lme"]
norm=lambda d:{k:(x-min(d.values()))/(max(d.values())-min(d.values())+1e-9) for k,x in d.items()}
res=defaultdict(lambda:[0,0])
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
    sl=slice(*qs[qi]); mat=EMB[sl]
    sims=mat@QE[qi]
    dn={sids[j]:float(sims[j]) for j in range(min(len(sids),len(sims)))}
    nb,nd=norm(bma),norm(dn)
    sc={s:nb.get(s,0.0)+0.5*nd.get(s,0.0) for s in sids}
    order=sorted(sids,key=lambda s:-sc[s])
    t1=order[0]; i1=sids.index(t1)
    v=mat[i1]
    sim1=mat@v
    others=[s for s in sids if s!=t1]
    dorder=[t1]+sorted(others,key=lambda s:-sim1[sids.index(s)])
    for k in (3,5):
        res[(k,'base')][1]+=1; res[(k,'base')][0]+=1 if all(x in order[:k] for x in gold) else 0
        res[(k,'denseN')][1]+=1; res[(k,'denseN')][0]+=1 if all(x in dorder[:k] for x in gold) else 0
for k in (3,5):
    print(f"k={k} base {res[(k,'base')][0]/res[(k,'base')][1]:.3f} · top1+voisins denses {res[(k,'denseN')][0]/res[(k,'denseN')][1]:.3f}")
