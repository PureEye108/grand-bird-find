# makes src/data.rs from the checked bird data. Run: python3 tools/gen.py DATA_FOLDER GBIF_JSON
import json,sys,os,shutil
D,G=sys.argv[1],json.load(open(sys.argv[2])); H=os.path.dirname(os.path.abspath(__file__))+'/../'
g=json.load(open(D+'/bird_data.json')); b2={b['id']:b for b in json.load(open(D+'/birds2.json'))['birds']}
S=[b for b in g['birds']]+[b2['rtrogon'],b2['hbf']]
MN='Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec'.split()
# species of the beach and river and of the mountain forest: only with public records there AND the right habitat
BEACH='wtk bulbul magpie shrike gwag brt ruby pond sandp btbe'.split()
BACHMA='wtk magpie drongo crimson malkoha treepie shrike gwag brt rtrogon hbf douc squirrel'.split()
def months(place,b):
    c=G[place]['sp'][b['id']]; al=G[place]['all']
    if b.get('animal'): return b['p'],'All year','Quanh năm'
    e=[x/max(a,60) for x,a in zip(c,al)]; m=max(e); e=[x/m for x in e]
    e=[.6*e[i]+.2*e[i-1]+.2*e[(i+1)%12] for i in range(12)]; m=max(e); e=[0 if x/m<.04 else x/m for x in e]
    on=[x>.12 for x in e]
    if all(on): en,vi='All year','Quanh năm'
    else:
        sp=[(i,next(j for j in range(12) if not on[(i+j+1)%12])) for i in range(12) if on[i] and not on[i-1]]
        en='Seen '+', '.join(('from ' if j else 'in ')+MN[i]+(' to '+MN[(i+j)%12] if j else '') for i,j in sp)
        vi='Có ghi nhận: tháng '+', '.join(str(i+1)+(' đến '+str((i+j)%12+1) if j else '') for i,j in sp)
    return [round(x**.5,2) for x in e],en,vi
SVI={'douc':'đầu và thân 55-63 cm, đuôi trắng dài','loris':'khoảng 20 cm, nhẹ hơn nửa ký'}
SVI.update(json.load(open(H+'tools/size_vi.json')))
q=lambda s:json.dumps(s or '',ensure_ascii=False)
out=['//! Made by tools/gen.py from "bird data.zip". Do not edit by hand.','pub struct Sp { pub id: &\'static str, pub animal: bool, pub sci: &\'static str, pub name: [&\'static str; 2], pub cm: f32, pub size: [&\'static str; 2], pub coin: i32, pub away: f32,',
'    pub per: &\'static [&\'static str], pub hours: &\'static [[f32; 2]], pub hourt: [&\'static str; 2], pub look: [&\'static str; 2], pub find: [&\'static str; 2], pub fact: [&\'static str; 2], pub iucn: [&\'static str; 2],',
'    pub credit: &\'static str, pub call_by: &\'static str, pub link: &\'static str,',
'    /// chance per month in: forest road, beach and river, Bach Ma','    pub month: [[f32; 12]; 3], pub when: [[&\'static str; 2]; 3], pub alt: [[&\'static str; 4]; 3], pub photo: &\'static [u8], pub call: &\'static [u8] }']
out.append(f"pub static SPECIES: [Sp; {len(S)}] = [")
for b in S:
    i=b['id']; P=[]; W=[]
    P.append(b['p'] if i in [x['id'] for x in g['birds']] else [0]*12); W.append([b.get('when') or '',b.get('whenv') or ''] if any(P[0]) else ['',''])
    for pl,lst in(('beach',BEACH),('bachma',BACHMA)):
        if i in lst:
            p,e,v=months(pl,b); P.append(p); W.append([e or b.get('when',''),v or b.get('whenv','')])
        else: P.append([0]*12); W.append(['',''])
    call=D+f'/calls/S_Call_{i}.ogg'; has=os.path.exists(call)
    shutil.copy(D+f'/photos/{i}.jpg',H+f'assets/photos/{i}.jpg')
    if has: shutil.copy(call,H+f'assets/calls/{i}.ogg')
    f=lambda a:'['+', '.join(f'{float(x)}' for x in a)+']'
    al='['+', '.join('['+', '.join(q(t) for t in a)+']' for a in b['alt'])+']'
    out.append(f"    Sp {{ id: {q(i)}, animal: {str(bool(b.get('animal'))).lower()}, sci: {q(b['sci'])}, name: [{q(b['en'])}, {q(b['vi'])}], cm: {float(b['cm'])}, size: [{q(b['size'])}, {q(SVI.get(i,b['size']))}], coin: {b['coin']}, away: {float(b['al'])},\n"
      f"        per: &[{', '.join(q(x) for x in b['per'])}], hours: &[{', '.join(f(h) for h in b['hours'])}], hourt: [{q(b['hourt'])}, {q(b['hourtv'])}],\n        look: [{q(b['look'])}, {q(b['lookv'])}],\n        find: [{q(b['find'])}, {q(b['findv'])}],\n        fact: [{q(b.get('fact'))}, {q(b.get('factv'))}], iucn: [{q(b['iucn'])}, {q(b['iucnv'])}],\n"
      f"        credit: {q(b['credit'])}, call_by: {q(b['call'] if has else '')}, link: {q(b['link'])},\n        month: [{', '.join(f(x) for x in P)}],\n        when: [{', '.join('['+q(a)+', '+q(c)+']' for a,c in W)}],\n        alt: {al},\n        photo: include_bytes!(\"../assets/photos/{i}.jpg\"), call: {'include_bytes!(\"../assets/calls/'+i+'.ogg\")' if has else '&[]'} }},")
out.append('];')
sh=json.load(open(D+'/shop.json'))
out.append("pub struct Lens { pub name: &'static str, pub mm0: f32, pub mm1: f32, pub f: f32, pub usd: f32 }\npub struct Bino { pub name: &'static str, pub mag: f32, pub field: f32, pub usd: f32 }")
out.append(f"pub static LENSES: [Lens; {len(sh['lens'])}] = ["+', '.join(f"Lens {{ name: {q(l['brand']+' '+l['name'])}, mm0: {float(l['mm0'])}, mm1: {float(l['mm1'])}, f: {float(l['f'])}, usd: {float(l['usd'])} }}" for l in sh['lens'])+'];')
out.append(f"pub static BINOS: [Bino; {len(sh['bino'])}] = ["+', '.join(f"Bino {{ name: {q(l['brand']+' '+l['name'])}, mag: {float(l['mag'])}, field: {float(l['field'])}, usd: {float(l['usd'])} }}" for l in sh['bino'])+'];')
open(H+'src/data.rs','w').write('\n'.join(out)+'\n')
print(len(S),'species; no call:',[b['id'] for b in S if not os.path.exists(D+f"/calls/S_Call_{b['id']}.ogg")],[ (b['id'],W) for b in S if b['id'] in('rtrogon','hbf') for W in [months('bachma',b)]])
for n in ('beach','bachma'): print(n,[(b['id'],months(n,b)[0]) for b in S if b['id'] in (BEACH if n=='beach' else BACHMA)])
