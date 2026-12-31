# adds the birds of the six world places: python3 tools/gen_world.py  (needs /home/claude/world)
import json,sys,os,re,subprocess
W='/home/claude/world/'; sys.path.insert(0,W); H=os.path.dirname(os.path.abspath(__file__))+'/../'
from birds import B,DAY,AM,ALL,NIGHT
from fetch import NEW
from PIL import Image,ImageOps,ImageFilter
G=json.load(open(W+'gbif.json')); M=json.load(open(W+'meta.json')); I=json.load(open(W+'iucn.json'))
PL=['india','kenya','costa','may','japan','daintree']
# birds that were in the program already and have good numbers of records there too, in a habitat that exists there
OLD={'india':['bulbul','magpie','wtk','shrike','ruby','sandp','btbe'],'kenya':['sandp'],'costa':[],'may':[],'japan':[],'daintree':['sandp','eagle']}
ALSO={'india':['pelican']}
MN='Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split()
def months(p,i):
    c=[x if x>2 else 0 for x in G[p]['sp'][i]]; al=G[p]['all']; top=max(al)
    e=[x/max(a,.02*top,20) for x,a in zip(c,al)]; m=max(e); e=[x/m for x in e]
    # where almost nobody goes in winter there is no estimate for those months
    if p!='may': e=[.6*e[k]+.2*e[k-1]+.2*e[(k+1)%12] for k in range(12)]
    m=max(e); e=[0 if x/m<.05 else x/m for x in e]; on=[x>.05 for x in e]
    if all(on): en,vi='All year','Quanh năm'
    else:
        sp=[(k,next(j for j in range(12) if not on[(k+j+1)%12])) for k in range(12) if on[k] and not on[k-1]]
        en='Seen '+', '.join(('from ' if j else 'in ')+MN[k]+(' to '+MN[(k+j)%12] if j else '') for k,j in sp); vi='Có ghi nhận: tháng '+', '.join(str(k+1)+(' đến '+str((k+j)%12+1) if j else '') for k,j in sp)
    return [round(x**.5,2) for x in e],en,vi
q=lambda s:json.dumps(s or '',ensure_ascii=False); f=lambda a:'['+', '.join(str(float(x)) for x in a)+']'
HT={str(DAY):('all day','cả ngày'),str(AM):('morning and afternoon','sáng và chiều'),str(ALL):('day and night','ngày và đêm'),str(NIGHT):('from dusk to dawn','từ chập tối đến rạng sáng')}
IU={'LEAST_CONCERN':('Least Concern','Ít lo ngại'),'NEAR_THREATENED':('Near Threatened','Sắp bị đe dọa'),'VULNERABLE':('Vulnerable','Sẽ nguy cấp'),'ENDANGERED':('Endangered','Nguy cấp'),None:('','')}
def who(u):
    from fetch import get
    o=get('https://api.inaturalist.org/v1/observations/'+u.split('/')[-1])['results'][0]['user']; return o.get('name') or o['login']
def by(p): 
    a=re.sub(r'^\(c\)\s*','',p['by']); a=re.sub(r',?\s*(some|no) rights reserved.*','',a).strip(' ,') or who(p['obs']); return f"© {a} ({'CC0' if p['lic']=='cc0' else 'CC BY'}), iNaturalist"
def photo(i,n):
    m=ImageOps.exif_transpose(Image.open(f'{W}ph/{i}_{n}.jpg')).convert('RGB'); w,h=m.size
    # 3:2, around the bird when a box is known
    bx=BOX.get(i)
    if bx: m=m.crop([int(bx[0]*w),int(bx[1]*h),int(bx[2]*w),int(bx[3]*h)]); w,h=m.size
    if w/h>1.5: d=int((w-h*1.5)/2); m=m.crop((d,0,w-d,h))
    elif w/h<1.5:
        # tall picture: the whole photo in the middle, soft copy of it at the sides
        W_=int(h*1.5); g=m.resize((W_,int(h*W_/w))); y=(g.height-h)//2; g=g.crop((0,y,W_,y+h)).filter(ImageFilter.GaussianBlur(h/22)); g.paste(m,((W_-w)//2,0)); m=g
    m.resize((1024,683),Image.LANCZOS).save(H+f'assets/photos/{i}.jpg',quality=80,optimize=True)
BOX={}; TOP={}
exec(open(W+'crop.py').read()) if os.path.exists(W+'crop.py') else None
def call(i):
    p=f'{W}pick/{i}.ogg'; return os.path.exists(p) and (subprocess.run(['cp',p,H+f'assets/calls/{i}.ogg']),True)[1]
src=open(H+'src/data.rs').read()
base=src[:src.index('    // ---- world')]+src[src.index('    // ---- end world')+len('    // ---- end world\n'):] if '// ---- world' in src else src
# the old species: months in the new places
def ext(m):
    t=m.group(0); i=re.search(r'id: "(\w+)"',t)[1]; P=[];Wn=[]
    for p in PL:
        if i in OLD[p]: a,e,v=months(p,i); P.append(f(a)); Wn.append(f'[{q(e)}, {q(v)}]')
        else: P.append('NO'); Wn.append('["", ""]')
    def add(t,k,x):
        a=re.search(k+r': \[(.*)\],\n',t); l=a[1]
        parts=re.findall(r'\[[^\[\]]*\]|NO',l)[:3]
        return t.replace(a[0],f"{k}: [{', '.join(parts+x)}],\n",1)
    return add(add(t,'month',P),'when',Wn)
base=re.sub(r'    Sp \{ id:.*?include_bytes!\("\.\./assets/photos[^\n]*\n',ext,base,flags=re.S)
base=re.sub(r'pub month: \[\[f32; 12\]; \d+\], pub when: \[\[&\'static str; 2\]; \d+\]',"pub month: [[f32; 12]; 9], pub when: [[&'static str; 2]; 9]",base)
if 'const NO:' not in base: base=base.replace('pub static SPECIES',"const NO: [f32; 12] = [0.0; 12];\npub static SPECIES",1)
base=re.sub(r'(assets/calls/\w+\.ogg"\)|call: &\[\]) \},?\n(?=\];)',lambda m:m[1]+' },\n',base)
base=re.sub(r'/// chance per month in:.*','/// chance per month in: Son Tra, Da Nang, Bach Ma, India, Kenya, Costa Rica, Scotland, Japan, Australia',base)
out=[]; nc=[]
for i,(p,sci,en) in NEW.items():
    vi,cm,sz,szv,coin,al,per,home,hrs,lk,lkv,fd,fdv,ea,eav,kn,knv,n,alt=B[i]
    en=' '.join(w if w in('and',) else w[0].upper()+w[1:] for w in en.split()).replace('Crowned Crane','Crowned Crane'); en=re.sub(r'-(\w)',lambda m:'-'+m[1].lower(),en)
    photo(i,n); has=call(i)
    if not has: nc.append(i)
    P=[];Wn=[]
    for k in ['','','']+PL:
        if k==p or i in ALSO.get(k,[]): a,e,v=months(k,i); P.append(f(a)); Wn.append(f'[{q(e)}, {q(v)}]')
        else: P.append('NO'); Wn.append('["", ""]')
    iu=IU[I[i][1]]; h=HT[str(hrs)]; ca=json.load(open(W+'pick/who.json')).get(i) if has else None
    out.append(f"""    Sp {{ id: {q(i)}, animal: false, sci: {q(sci)}, name: [{q(en)}, {q(vi)}], cm: {float(cm)}, size: [{q(sz)}, {q(szv)}], coin: {coin}, away: {float(al)},
        per: &[{', '.join(q(x) for x in per)}], hours: &[{', '.join(f(x) for x in hrs)}], hourt: [{q(h[0])}, {q(h[1])}],
        look: [{q(lk)}, {q(lkv)}],
        find: [{q(fd)}, {q(fdv)}],
        fact: ["", ""], iucn: [{q(iu[0])}, {q(iu[1])}],
        credit: {q(by(M[i]['photos'][n]))}, call_by: {q(by(ca)) if ca else '""'}, link: {q('https://www.inaturalist.org/taxa/'+str(M[i]['tid']))},
        month: [{', '.join(P)}],
        when: [{', '.join(Wn)}],
        alt: [{', '.join('['+', '.join(q(t) for t in a)+']' for a in alt)}],
        photo: include_bytes!("../assets/photos/{i}.jpg"), call: {f'include_bytes!("../assets/calls/{i}.ogg")' if has else '&[]'} }},
""")
j=base.index('\n];',base.index('pub static SPECIES'))+1
base=base[:j]+'    // ---- world\n'+''.join(out)+'    // ---- end world\n'+base[j:]
N=base[:j].count('    Sp { id:')+len(out); base=re.sub(r'SPECIES: \[Sp; \d+\]',f'SPECIES: [Sp; {N}]',base); open(H+'src/data.rs','w').write(base)
# homes and food
hs=open(H+'src/hab.rs').read(); a=hs.index('pub static LIFE'); b=hs.index('\n];',a); life=hs[a:b]
life=life[:life.index('\n    // world')] if '// world' in life else life
life=re.sub(r'LIFE: \[Life; \d+\]',f'LIFE: [Life; {N}]',life)+'\n    // world'+''.join(f"\n    Life {{ id: {q(i)}, home: &[{', '.join(b[7])}], eats: [{q(b[13])}, {q(b[14])}], know: [{q(b[15])}, {q(b[16])}] }}," for i,b in B.items())
open(H+'src/hab.rs','w').write(hs[:a]+life+hs[b:])
print(N,'species; without a call:',nc)
for p in PL: print(p,[(i,months(p,i)[1]) for i in NEW if NEW[i][0]==p or i in ALSO.get(p,[])]+[(i,months(p,i)[1]) for i in OLD[p]])
