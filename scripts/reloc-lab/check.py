"""check.py: sanity of the bench — clock, frame fit, the gyro's hint, the truth's own cost."""
import sys, math, numpy as np, time
from core import *
tot = dict(st=0, best=0, any=0, single_best=0)
for name in cases():
    t=time.time(); c = Case(name)
    S = c.stops()
    # hint error
    he=[]; 
    for s in S:
        g=c.truth(s["t0"])
        if g: he.append(math.degrees(wrap(c.carried(s["odom"])[2]-g[2])))
    row=f"{name:18s} fit {c.fit_cm:4.1f} cm stops {len(S):3d} resets {len(c.resets)} hint err med {np.median(he) if he else float('nan'):+5.1f} max|{max(map(abs,he)) if he else 0:4.1f}|"
    nb=nr=na=0; tc=[]
    for k,s in enumerate(S):
        g=c.truth(s["t0"])
        if g is None: continue
        P=composite(S,k,3)[:,:2]
        if len(P)<15 or span_deg(P)<60: continue
        h=c.carried(s["odom"])[2]
        yaws=h+np.radians(np.arange(-8,9,2))
        C=c.field.cost(P,yaws)
        B=basins(C,yaws,c)
        e=[math.hypot(b[0]-g[0],b[1]-g[1]) for b in B]
        nb+=1; nr+= e[0]<RIGHT_M; na+= any(x<RIGHT_M for x in e)
        i,j=c.cell_of(g[0],g[1]); 
        if 0<=i<c.h and 0<=j<c.w: tc.append((C[:,max(0,i-2):i+3,max(0,j-2):j+3].min(), B[0][3]))
    tot["st"]+=nb; tot["best"]+=nr; tot["any"]+=na
    tc=np.array(tc) if tc else np.zeros((1,2))
    print(row+f" | composites {nb:3d} best right {nr:3d} any5 {na:3d} | cost at truth med {np.median(tc[:,0]):.3f} best {np.median(tc[:,1]):.3f} | {time.time()-t:.0f}s", flush=True)
print(tot)
