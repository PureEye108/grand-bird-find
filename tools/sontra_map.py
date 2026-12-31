#!/usr/bin/env python3
"""Packs the real map of Son Tra (heights: AWS Terrain Tiles, roads and coast: OpenStreetMap, places: survey of 2024)
into two small files for the program. 10 m in the world = 1 m in the program, heights 7 to 1."""
# sontra_map.py <data folder of the realistic version> <assets/map> <sontra_ways.json>
import json,sys,heapq,math
import numpy as np
from scipy import ndimage as nd
from PIL import Image,ImageDraw
src=sys.argv[1]; out=sys.argv[2]
CX,CZ,S=8300.,4350.,10.
g=json.load(open(src+'/geo.json')); sites=json.load(open(src+'/bird_data.json'))['sites']
import base64,io
im=np.asarray(Image.open(io.BytesIO(base64.b64decode(open(src+'/h.b64').read()))).convert('RGB')).astype(int)
H=(im[...,0]*256+im[...,1])/50-20; D=im[...,2]*2
G=lambda X,Z:((X-CX)/S,(Z-CZ)/S)
# --- roads
nodes={};adj={}
def nid(x,z):
    k=(round(x),round(z)); nodes.setdefault(k,(x,z)); adj.setdefault(k,{}); return k
for r in g['roads']:
    p=[(r[k],r[k+1]) for k in range(2,len(r)-1,2)]
    for a,b in zip(p,p[1:]):
        # cut long pieces, so that crossings are found
        n=max(1,int(math.dist(a,b)//25)); q=[(a[0]+(b[0]-a[0])*i/n,a[1]+(b[1]-a[1])*i/n) for i in range(n+1)]
        for u,v in zip(q,q[1:]):
            i,j=nid(*u),nid(*v)
            if i==j: continue
            w=math.dist(u,v)*(1 if r[0]>=6 else 1.15 if r[0]>=5 else 1.4 if r[0]>=3 else 2.5)
            adj[i][j]=min(adj[i].get(j,9e9),w); adj[j][i]=min(adj[j].get(i,9e9),w)
K=list(nodes); A=np.array([nodes[k] for k in K])
from scipy.spatial import cKDTree
for i,j in cKDTree(A).query_pairs(70):
    a,b=K[i],K[j]; d=math.dist(nodes[a],nodes[b])*3+4
    if d<adj[a].get(b,9e9): adj[a][b]=d; adj[b][a]=d
def near(q): return K[int(((A-np.array(q)*1000)**2).sum(1).argmin())]
def path(w):
    o=[]
    for s,e in zip(w,w[1:]):
        s,e=near(s),near(e); dist={s:0};fr={};h=[(0,s)]
        while h:
            d,c=heapq.heappop(h)
            if c==e: break
            if d>dist[c]: continue
            for n,x in adj[c].items():
                if d+x<dist.get(n,9e9): dist[n]=d+x; fr[n]=c; heapq.heappush(h,(d+x,n))
        if e not in dist: raise SystemExit(f'no way {s} {e}')
        q=[e]
        while q[-1]!=s: q.append(fr[q[-1]])
        o+=[nodes[k] for k in q[::-1]]
    return o
def snap(p,done):
    # an end near another road is joined to it
    for e in (0,-1):
        b=min(((math.dist(q,p[e]),tuple(q)) for r in done for q in r),default=(99,None))
        if 0.1<b[0]<28: p=np.vstack([[b[1]],p] if e==0 else [p,[b[1]]])
    return p
def smooth(p,sig=3.0,step=2.5):
    p=np.array([G(*q) for q in p]); d=np.r_[0,np.cumsum(np.hypot(*np.diff(p,axis=0).T))]; k=np.r_[True,np.diff(d)>1e-6]; p,d=p[k],d[k]
    t=np.linspace(0,d[-1],max(2,round(d[-1]))+1); q=np.stack([np.interp(t,d,p[:,i]) for i in (0,1)],1)
    # soft corners: a scooter must get round
    for _ in range(3):
        w=nd.gaussian_filter1d(q,sig*0.9,axis=0,mode='nearest'); w[0],w[-1]=q[0],q[-1]; q=w
    d=np.r_[0,np.cumsum(np.hypot(*np.diff(q,axis=0).T))]; t=np.linspace(0,d[-1],max(2,round(d[-1]/step))+1)
    return np.stack([np.interp(t,d,q[:,i]) for i in (0,1)],1)
R=json.load(open(sys.argv[3]))
roads=[]
for n,w in R['roads']: roads.append((n,snap(smooth(path(w)),[r[1] for r in roads])))
# --- height and distance from the coast (+ land, - sea), one value every 5 m of the program
land=D>0
lab,n=nd.label(land); size=nd.sum(land,lab,range(1,n+1)); land=np.isin(lab,[i+1 for i in range(n) if size[i]>400])
sd=nd.distance_transform_edt(land)-nd.distance_transform_edt(~land); sd=np.where(sd>0,sd-.5,sd+.5)*2.5
sd=nd.gaussian_filter(sd,.7)
h=nd.gaussian_filter(np.where(land,np.maximum(H,0),0),.9)/7
NX,NZ,ST=289,145,5.0
xs=(np.arange(NX)*ST-720)*S+CX; zs=(np.arange(NZ)*ST-360)*S+CZ
zz,xx=np.meshgrid(zs/25-.5,xs/25-.5,indexing='ij')
sm=lambda a,m:nd.map_coordinates(a,[zz,xx],order=1,mode=m)
h5=sm(h,'nearest'); s5=sm(sd,'nearest')
def at5(a,p): return nd.map_coordinates(a,[[(p[1]+360)/ST],[(p[0]+720)/ST]],order=1,mode='nearest')[0]
def shore(w,L):
    w=np.array([G(a*1000,b*1000) for a,b in w]); o=[]
    for a,b in zip(w,w[1:]):
        for t in np.linspace(0,1,max(2,int(math.dist(a,b)/4)),endpoint=False):
            p=a+(b-a)*t
            for _ in range(60):
                gx=(at5(s5,p+[2,0])-at5(s5,p-[2,0]))/4; gz=(at5(s5,p+[0,2])-at5(s5,p-[0,2]))/4; e=L-at5(s5,p); q=np.hypot(gx,gz)+.05
                p=p+np.array([gx,gz])/q*np.clip(e,-1.5,1.5)*.6
            o.append(p)
    return [(p[0]*S+CX,p[1]*S+CZ) for p in o]
trails=[]
for t in R['trails']:
    n,k,w=t[:3]; pts=path(w) if k=='osm' else shore(w,t[3]) if k in('sand','rock') else [(a*1000,b*1000) for a,b in w]
    p=smooth(pts,2.6 if k in('sand','rock') else 2.2)
    trails.append((n+('*' if k=='sand' else ''),snap(p,[r[1] for r in roads+trails])))
# --- streams: water runs down the real hills
f=np.where(land,nd.gaussian_filter(np.where(land,H,-5),1.2),-10.)
# fill the hollows so that every stream reaches the sea
fill=np.full(f.shape,1e9); hq=[]
for i,j in zip(*np.where(~land)): fill[i,j]=f[i,j]; heapq.heappush(hq,(f[i,j],i,j))
fr=np.zeros(f.shape+(2,),int)-1; order=[]
while hq:
    v,i,j=heapq.heappop(hq)
    if v>fill[i,j]: continue
    order.append((i,j))
    for a in(-1,0,1):
        for b in(-1,0,1):
            u,w=i+a,j+b
            if (a or b) and 0<=u<f.shape[0] and 0<=w<f.shape[1]:
                t=max(f[u,w],v+.001)
                if t<fill[u,w]: fill[u,w]=t; fr[u,w]=(i,j); heapq.heappush(hq,(t,u,w))
acc=np.ones(f.shape)*land
seen=set()
for i,j in order[::-1]:
    if (i,j) in seen: continue
    seen.add((i,j)); a,b=fr[i,j]
    if a>=0 and land[i,j]: acc[a,b]+=acc[i,j]
up={}
for i in range(f.shape[0]):
    for j in range(f.shape[1]):
        a,b=fr[i,j]
        if a>=0 and land[i,j]: up.setdefault((a,b),[]).append((i,j))
mouths=sorted([(acc[i,j],i,j) for i,j in zip(*np.where(~land)) if acc[i,j]>60 and 1050<i*25 and j*25>1500 and not (i*25>6200 and j*25<7300)],reverse=True)
streams=[]
for v,i,j in mouths[:R['streams']]:
    q=[(i,j)]
    while True:
        c=[(acc[k],k) for k in up.get(q[-1],[])]
        if not c or max(c)[0]<22: break
        q.append(max(c)[1])
    p=smooth([((b+.5)*25,(a+.5)*25) for a,b in q],2.5)
    print('stream',round(v),'mouth',p[0].round(),'length',round(len(p)*2.5)); streams.append(('',p))
# --- pack
q=lambda a:np.clip(np.round(a),-32768,32767).astype('<i2').tobytes()
b=q(h5*100)+np.clip(np.round(s5*2),-127,127).astype(np.int8).tobytes()
open(out+'/sontra.bin','wb').write(b)
t=[]
for k,l in (('R',roads),('T',trails),('S',streams)):
    for n,p in l: t.append(f"{k}|{n}|"+' '.join(f'{x:.1f},{z:.1f}' for x,z in p))
for l in R['sand']: t.append('B||'+' '.join('%.1f,%.1f'%G(a*1000,b*1000) for a,b in l))
for s in sites: x,z=G(s['x'],s['z']); t.append(f"P|{s['en']}|{s['vi']}|{x:.1f},{z:.1f}")
open(out+'/sontra.txt','w').write('\n'.join(t)+'\n')
print('bytes',len(b),len('\n'.join(t).encode()),'top',h5.max(),'roads m',[(n,round(len(p)*2.5)) for n,p in roads],'trails',[(n,round(len(p)*2.5)) for n,p in trails])
# --- picture to look at
Z=2; I=Image.new('RGB',(1440*Z,720*Z)); a=np.asarray(Image.fromarray(h5.astype('f4')).resize((1440*Z,720*Z),1)); c=np.asarray(Image.fromarray(s5.astype('f4')).resize((1440*Z,720*Z),1))
sh=(np.gradient(a)[0]+np.gradient(a)[1])*160; o=np.stack([70+a*.8-sh,130+a*.8-sh,70+a*.4-sh],-1); o[c<0]=(120,190,230); I=Image.fromarray(o.clip(0,255).astype('u1')); d=ImageDraw.Draw(I)
for l,col,w in((streams,(60,120,255),3),(roads,(255,255,255),5*Z),(trails,(255,220,90),2*Z)):
    for n,p in l: d.line([((x+720)*Z,(z+360)*Z) for x,z in p],fill=col,width=w); d.text(((p[0][0]+720)*Z,(p[0][1]+360)*Z),n,fill=(255,0,0))
for s in sites: x,z=G(s['x'],s['z']); x,z=(x+720)*Z,(z+360)*Z; d.ellipse((x-6,z-6,x+6,z+6),fill=(220,30,30)); d.text((x+8,z-6),str(s['n'])+' '+s['en'],fill=(0,0,0))
for x in range(0,1440,100): d.line((x*Z,0,x*Z,1440),fill=(0,0,0)); d.text((x*Z+2,2),str(x-720),fill=(160,0,0))
for z in range(60,720,100): d.line((0,z*Z,2880,z*Z),fill=(0,0,0)); d.text((2,z*Z),str(z-360),fill=(160,0,0))
I.resize((1920,960),1).save('/tmp/st.png')
