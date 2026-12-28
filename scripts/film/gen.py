"""Writes the plans. Each hero: args, cams, puts."""
import json
P='/tmp/reel/plans/'
def v(x): return json.dumps(x)
def plan(name,args,films,cams=(),steps=(),puts=(),full=(0,),slow=(),seed=900):
    o=[f"#args {args}",f"full = {v(list(full))}",f"seed = {seed}"]
    row=lambda d:"{ "+", ".join(f"{k}={v(x) if not isinstance(x,bool) else str(x).lower()}" for k,x in d.items())+" }"
    for n,l in(("film",films),("step",steps),("put",puts),("slow",slow)):
        if l:o.append(f"{n} = [ "+",\n ".join(map(row,l))+" ]")
    for c in cams:
        o.append("[[cam]]")
        for k,x in c.items():o.append(f"{k} = {v(x) if not isinstance(x,bool) else str(x).lower()}")
    open(P+name+'.toml','w').write("\n".join(o)+"\n")
def film(n,a,b): return dict(name=n,**{"from":a,"to":b})
def cam(a,b,*keys,**k): return dict(**{"from":a,"to":b},**k,keys=list(keys))
def step(t,do,aim="",who=0,**k): return dict(t=t,do=do,aim=aim,who=who,**k)
def put(who,at,until,t=1,**k): return dict(t=t,until=until,who=who,at=at,**k)
def away(units,until,y=0,z=960): return [put(u,[(-1)**u*(300+30*u),y,z],until) for u in units]
OURS=range(2,12); THEIRS=range(12,22)
