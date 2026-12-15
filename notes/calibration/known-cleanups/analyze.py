import csv,glob,collections
rows=[r for f in sorted(glob.glob('results/*.csv')) for r in csv.DictReader(open(f))]
pred={'typescript':'acyclicity','cornerstone3d':'acyclicity','modeling-app':'acyclicity','metamask':'acyclicity','grafana':'acyclicity','blocksuite':'acyclicity','n8n':'modularity','excalidraw':'modularity','xterm':'acyclicity','playwright':'modularity'}
D=collections.defaultdict(dict)
for r in rows: D[(r['case'],r['scope'],r['binary'])][r['role']]=r
def f(x): return float(x) if x not in('',None) else float('nan')
def order(roles):
    pre=[f'month-{k}' for k in range(6,0,-1)]+['before']; post=['after']+[f'month+{k}' for k in range(1,7)]
    return [x for x in pre if x in roles],[x for x in post if x in roles]
out=[]
for (c,s,b),d in sorted(D.items()):
    if 'before' not in d or 'after' not in d: continue
    ds=int(d['after']['score'])-int(d['before']['score'])
    m=pred[c]; dm=f(d['after'][m])-f(d['before'][m])
    pre,post=order(d)
    def mx(seq): 
        v=[abs(int(d[a]['score'])-int(d[bb]['score'])) for a,bb in zip(seq,seq[1:])]; return max(v) if v else None
    mp,mq=mx(pre),mx(post)
    step=all(x is None or abs(ds)>x for x in (mp,mq))
    verdict='FLAT' if abs(ds)<25 else ('AGREES' if ds>0 else 'DISAGREES')
    if c=='typescript': verdict+='(pred fall)' 
    print(f"{c:13s} {s:14s} {b:3s} files {d['before']['files']}->{d['after']['files']} dS {ds:+5d} d{m[:3]} {dm:+.3f} fic {d['before']['files_in_cycles']}->{d['after']['files_in_cycles']} dA {f(d['after']['acyclicity'])-f(d['before']['acyclicity']):+.3f} dM {f(d['after']['modularity'])-f(d['before']['modularity']):+.3f} dC {f(d['after']['coupling'])-f(d['before']['coupling']):+.3f} dD {f(d['after']['depth'])-f(d['before']['depth']):+.3f} maxpre {mp} maxpost {mq} step {step} {verdict}")
