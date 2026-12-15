import json, collections, statistics as st
S="scratch"
recs=collections.defaultdict(dict)
for l in open(S+"/calib/reports.jsonl"):
    r=json.loads(l); recs[(r["set"],r["case"])][r["side"]]=r
M=["acyclicity","modularity","coupling","fan_out","depth","main_sequence"]
def sc(rep,m): return rep["metrics"][m]["score"]
def sign(x,eps=1e-9): return "+" if x>eps else "-" if x<-eps else "0"
print("pairs", collections.Counter(k[0] for k in recs))
for b in ("v3","v4"):
    print("==",b,"sub-metric direction per set (up/same/down), median delta")
    for s in "ABCK":
        for m in M:
            ds=[]
            for (ss,c),p in recs.items():
                if ss!=s or len(p)<2: continue
                x,y=sc(p["before"][b],m),sc(p["after"][b],m)
                if x is None or y is None: continue
                ds.append(y-x)
            cnt=collections.Counter(sign(d) for d in ds)
            print(f"  {s} {m:14s} {cnt['+']:3d}/{cnt['0']:3d}/{cnt['-']:3d}  med {st.median(ds):+.4f} mean {st.mean(ds):+.4f}")
