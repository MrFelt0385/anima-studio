import json, time, urllib.request, importlib.util
spec=importlib.util.spec_from_file_location("ee","enquete_etoiles.py"); ee=importlib.util.module_from_spec(spec); spec.loader.exec_module(ee)

def chat9(model, messages, max_tokens=9000):
    payload={"model":model,"temperature":0.7,"messages":messages,"max_tokens":max_tokens,"reasoning":{"enabled":False}}
    req=urllib.request.Request(ee.BASE+"/chat/completions", data=json.dumps(payload).encode(),
        headers={"Content-Type":"application/json","Authorization":"Bearer "+ee.KEY})
    r=json.load(urllib.request.urlopen(req, timeout=900, context=ee.CTX))
    return r["choices"][0]["message"].get("content") or "", r.get("usage")

for model in ["anthropic/claude-opus-5.6","anthropic/claude-sonnet-5.6"]:
    for k in range(3):
        t0=time.time()
        c,u=chat9(model,[{"role":"user","content":ee.PROMPT}])
        (ee.LOGS/f"{ee.slug(model)}_s{k}_main.json").write_text(json.dumps({"model":model,"sample":k,"phase":"main","retry":2,"ts":ee.STAMP,"prompt":ee.PROMPT,"content":c,"usage":u,"error":None}, ensure_ascii=False, indent=1))
        f,u2="",None
        if c.strip():
            f,u2=chat9(model,[{"role":"user","content":ee.PROMPT},{"role":"assistant","content":c},{"role":"user","content":ee.FOLLOWUP}], 3000)
            (ee.LOGS/f"{ee.slug(model)}_s{k}_followup.json").write_text(json.dumps({"model":model,"sample":k,"phase":"followup","retry":2,"ts":ee.STAMP,"content":f,"usage":u2}, ensure_ascii=False, indent=1))
        print(model,k,len(c),len(f or ""),round(time.time()-t0,1),"s",(u or {}).get("cost"),flush=True)
