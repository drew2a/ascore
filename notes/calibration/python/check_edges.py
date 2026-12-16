"""Independent check: reads imports with CPython's ast, resolves them by its own code, and compares
explicit edges and parent-package edges with the dump of the trial binary. Nothing from the trees is run."""
import ast,os,sys,tomllib,warnings,collections
from multiprocessing import Pool
warnings.simplefilter("ignore");sys.setrecursionlimit(5000)
STD=set(sys.stdlib_module_names)|{"distutils","imp","asynchat","asyncore","smtpd","lib2to3"};LINKS=len(sys.argv)>2;S="/private/tmp/claude-501/s/239376084781/scratchpad/";LABEL=sys.argv[1]
def tc(t): return isinstance(t,ast.Name) and t.id=="TYPE_CHECKING" or isinstance(t,ast.Attribute) and t.attr=="TYPE_CHECKING" and isinstance(t.value,ast.Name)
def imports(tree):
    out=[]
    def go(n,typ,fn):
        if isinstance(n,ast.Import): out.extend((0,a.name,None,typ,fn) for a in n.names)
        elif isinstance(n,ast.ImportFrom): out.extend((n.level,n.module or "",a.name,typ,fn) for a in n.names)
        elif isinstance(n,ast.If) and tc(n.test):
            for c in n.body: go(c,True,fn)
            for c in n.orelse: go(c,typ,fn)
        elif isinstance(n,ast.expr): pass
        else:
            f=fn or isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef))
            for c in ast.iter_child_nodes(n): go(c,typ,f)
    go(tree,False,False);return out
def bound(body,names):
    for n in body:
        if isinstance(n,(ast.FunctionDef,ast.AsyncFunctionDef,ast.ClassDef)):names.add(n.name)
        elif isinstance(n,ast.Assign):names.update(t.id for t in n.targets if isinstance(t,ast.Name))
        elif isinstance(n,ast.AnnAssign) and isinstance(n.target,ast.Name):names.add(n.target.id)
        elif isinstance(n,ast.Import):names.update(a.asname or a.name.split(".")[0] for a in n.names)
        elif isinstance(n,ast.ImportFrom):names.update(a.asname or a.name for a in n.names)
        elif isinstance(n,ast.If):bound(n.body,names);bound(n.orelse,names)
        elif isinstance(n,ast.Try):
            bound(n.body,names);bound(n.orelse,names)
            for h in n.handlers:bound(h.body,names)
def job(t):
    root=S+"trees/"+t;nodes=set();E=set();P=set()
    for l in open(S+f"edges/{LABEL}/"+t):
        a=l.rstrip("\n").split("\t")
        if a[0]=="F":nodes.add(a[1])
        elif a[1].endswith((".py",".pyi")):(E if a[0]=="E" else P).add((a[1],a[2],a[3]))
    py={f for f in nodes if f.endswith((".py",".pyi"))};ims={};bad=set();bnd={}
    for f in py:
        try:
            m=ast.parse(open(root+"/"+f,"rb").read());ims[f]=imports(m);b=set();bound(m.body,b);bnd[f]=b
        except Exception:bad.add(f)
    # empty __init__.py are not nodes but packages all the same
    known=set(py)
    for d,ds,fs in os.walk(root):
        r=os.path.relpath(d,root);r="" if r=="." else r+"/"
        if "/." in "/"+r:ds[:]=[];continue
        if "__init__.py" in fs and r+"__init__.py" not in py:
            try:
                if not ast.parse(open(d+"/__init__.py","rb").read()).body:known.add(r+"__init__.py")
            except Exception:pass
    proj={"":"","src":""}
    for d,ds,fs in os.walk(root):
        r=os.path.relpath(d,root);r="" if r=="." else r
        if "/." in "/"+r or any(x in("tests","test","__tests__") for x in r.split("/")):continue
        if "pyproject.toml" in fs:
            n=lambda p:"" if os.path.normpath(p)=="." else os.path.normpath(p)
            proj.setdefault(n(r or "."),r);proj.setdefault(n(os.path.join(r,"src")),r)
            try:
                tl=tomllib.load(open(d+"/pyproject.toml","rb")).get("tool",{})
                w=tl.get("setuptools",{}).get("packages",{});w=w.get("find",{}).get("where",[]) if isinstance(w,dict) else []
                for x in list(w)+[p["from"] for p in tl.get("poetry",{}).get("packages",[]) if "from" in p]:proj.setdefault(n(os.path.join(r,x)),r)
            except Exception:pass
    j=lambda a,b:a+"/"+b if a and b else a or b
    real=os.path.realpath(root)
    # stubs left out of the graph still are modules
    for d,ds,fs in os.walk(root):
        r=os.path.relpath(d,root);r="" if r=="." else r+"/"
        for x in fs:
            if x.endswith(".pyi") and r+x[:-1] in known:known.add(r+x)
    def see(c):                                   # the file on disk behind a path, through links
        if c in known:return c
        if not LINKS or not os.path.exists(root+"/"+c):return None
        x=os.path.relpath(os.path.realpath(root+"/"+c),real);return x if x in known else None
    mod=lambda p:next((x for x in map(see,(p+".py",p+"/__init__.py",p+".pyi",p+"/__init__.pyi")) if x),None)
    ini=lambda d:next((x for x in map(see,(j(d,"__init__.py"),j(d,"__init__.pyi"))) if x),None)
    roots=set(proj);links=[]
    for d,ds,fs in os.walk(root):
        q=os.path.relpath(d,root);q="" if q=="." else q
        for x in list(ds):
            if x.startswith("."):ds.remove(x);continue
            if os.path.islink(d+"/"+x):
                to=os.path.relpath(os.path.realpath(d+"/"+x),real)
                if not to.startswith(".."):links.append((j(q,x),"" if to=="." else to))
    under=lambda d,p:d=="" or p.startswith(d+"/")
    good=[(l,t) for l,t in links if not under(t,l)]
    def places(p,used=frozenset()):
        yield p
        for x in good:
            if x not in used and under(x[1],p):yield from places(j(x[0],p[len(x[1]):].lstrip("/")),used|{x})
    def inside(d,p):return any(under(d,x) for x in places(p))
    def own(f):
        d=os.path.dirname(f);o=None
        while d and ini(d):o=(os.path.dirname(d),os.path.basename(d));d=os.path.dirname(d)
        return o
    proven=set()
    if LINKS:
        for f,L in ims.items():
            o=own(f)
            for lv,m,n,_,_ in L if o else ():
                if lv==0 and m.split(".")[0]==o[1] and (o[1] not in STD or not any(x.endswith(".py") and x.startswith(j(*o)+"/") for x in known)):
                    at=j(o[0],m.replace(".","/"))
                    if (n and n!="*" and mod(j(at,n)) not in (None,f)) or ("." in m and mod(at) not in (None,f) and (n in (None,"*") or bnd.get(mod(at),set())&{n,"*"})):proven.add(o)
    K={"Value":0,"Lazy":1,"Marked":3};e2={};p2={}
    def put(D,f,to,k):
        if to and to!=f and to in nodes:D[f,to]=min(D.get((f,to),9),k)
    def order(f):
        ins=sorted((r for r in roots if r=="" or f.startswith(r+"/")),key=lambda r:-len(r));return ins+sorted(roots-set(ins))
    for f,L in ims.items():
        d=os.path.dirname(f)
        # one name imported twice keeps its strongest kind
        G={}
        for lv,m,n,ty,fn in L:
            k=(lv,m,None if n=="*" else n);o=G.get(k);G[k]=(ty,fn or ty) if o is None else (o[0] and ty,o[1] and (fn or ty))
        for (lv,m,n),(ty,lz) in G.items():
            k=3 if ty else 1 if lz else 0;path=m.replace(".","/");hit=None
            if lv==0:
                t0=m.split(".")[0];R=order(f)+sorted((a for a,b in proven if b==t0 and inside(j(a,b),f)),key=lambda a:-len(a))
                base=None
                for r in R:
                    at=j(r,path);x=(n and mod(j(at,n))) or mod(at)
                    if x:hit=x;base=r;break
                if not hit:
                    segs=m.split(".")
                    base=None if t0 in STD else next((r for r in R if (r not in proj or under(proj[r],f)) and any(ini(j(r,"/".join(segs[:z]))) for z in range(1,len(segs)+1))),None)
                    if base is None:continue
            else:
                b=d.split("/") if d else []
                if lv-1>len(b):continue
                base="/".join(b[:len(b)-lv+1]);at=j(base,path);x=n and mod(j(at,n))
                if x:hit=x
                elif m:hit=mod(at)
                else:
                    i=ini(at);hit=i if i and n and (n in bnd.get(i,())) else None
            if hit:put(e2,f,hit,k)
            if f.endswith(".pyi"):continue
            at=base
            for part in [p for p in path.split("/") if p]+([n] if n else []):
                at=j(at,part);i=ini(at)
                if i and i.endswith(".py") and i!=hit and not inside(os.path.dirname(i),f):put(p2,f,i,k)
    N={v:k for k,v in K.items()}
    e2={(a,b,N[k]) for (a,b),k in e2.items()};p2={(a,b,N[k]) for (a,b),k in p2.items()}
    flt=lambda X:{x for x in X if x[0] not in bad and x[1] not in bad}
    E,P,e2,p2=map(flt,(E,P,e2,p2))
    return t,len(E),len(E-e2),len(e2-E),len(P),len(P-p2),len(p2-P),len(bad),sorted(E^e2)[:4],sorted(P^p2)[:4]
if __name__=="__main__":
    T=sorted(os.listdir(S+"trees"));tot=collections.Counter()
    with Pool(8) as p:
        for r in p.imap_unordered(job,T):
            for i in range(1,8):tot[i]+=r[i]
            if r[2]+r[3]+r[5]+r[6]:print(r[0],r[1:8],r[8][:2],r[9][:2])
    print("explicit",tot[1],"only binary",tot[2],"only ast",tot[3],"| parents",tot[4],"only binary",tot[5],"only ast",tot[6],"| unparsed files",tot[7])
