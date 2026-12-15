import json, collections, statistics as st
S="scratch"
recs=collections.defaultdict(dict)
for l in open(S+"/calib/reports.jsonl"):
    r=json.loads(l); recs[(r["set"],r["case"])][r["side"]]=r
W0=dict(acyclicity=.20,modularity=.16,coupling=.16,fan_out=.12,depth=.08,main_sequence=.08)
def total(rec,W,w_lat):
    s=wt=0
    for m,w in W.items():
        v=rec["v4"]["metrics"][m]["score"]
        if v is None or w==0: continue
        if m=="acyclicity": v=(1-w_lat)*v+w_lat*rec["v3"]["metrics"][m]["score"]
        s+=v*w; wt+=w
    return round(s/wt*10000) if wt else None
def ev(name,W,w_lat):
    out=[name.ljust(28)]
    for s in "AB":
        ds=[total(p["after"],W,w_lat)-total(p["before"],W,w_lat) for (ss,c),p in recs.items() if ss==s]
        out.append(f"{s} {sum(d>0 for d in ds):2d}/{sum(d==0 for d in ds):2d}/{sum(d<0 for d in ds):2d} med {st.median(ds):+5.1f}")
    k={c:total(p["after"],W,w_lat)-total(p["before"],W,w_lat) for (ss,c),p in recs.items() if ss=="K"}
    out.append(" ".join(f"{c[:5]}{d:+d}" for c,d in sorted(k.items())))
    print(" | ".join(out))
for wl in (0,.25,.5,1):
    ev(f"current, latent {wl}",W0,wl)
    ev(f"no depth, latent {wl}",dict(W0,depth=0),wl)
print("-- leave one out (latent 0.5)")
for m in W0: ev("without "+m,dict(W0,**{m:0}),.5)
print("-- no depth + one more out (latent 0.5)")
for m in W0:
    if m!="depth": ev("no depth, without "+m,dict(W0,depth=0,**{m:0}),.5)
