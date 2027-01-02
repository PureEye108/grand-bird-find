# Writes src/more.rs (all texts in Chinese, Japanese, Korean) from tools/languages.tsv, and the small fonts from the big ones.
# python3 tools/languages.py [folder with NotoSansSC.ttf, MPLUSRounded1c-Medium.ttf, MPLUSRounded1c-Bold.ttf, Jua-Regular.ttf]
import json,sys,os
H=os.path.dirname(os.path.abspath(__file__))+'/../'
L=[l.rstrip('\n').split('\t') for l in open(H+'tools/languages.tsv',encoding='utf-8')][1:]
q=lambda s:json.dumps(s,ensure_ascii=False)
with open(H+'src/more.rs','w',encoding='utf-8') as f:
    f.write('//! Made by tools/languages.py from tools/languages.tsv. Do not edit by hand. English, then Chinese, Japanese, Korean; sorted by the English text.\n#[rustfmt::skip]\npub static MORE: &[(&str, [&str; 3])] = &[\n')
    for l in sorted(L,key=lambda l:l[0].encode()): assert len(l)==4,l; f.write(f'    ({q(l[0])}, [{q(l[1])}, {q(l[2])}, {q(l[3])}]),\n')
    f.write('];\n')
if len(sys.argv)>1:
    from fontTools import subset; from fontTools.ttLib import TTFont; from fontTools.varLib.instancer import instantiateVariableFont
    D=sys.argv[1]+'/'
    east=lambda s:{c for c in s if ord(c)>=0x2E80 or c in '\u2026\u201c\u201d\u2018\u2019'}
    used=[east(''.join(l[i] for l in L)) for i in(1,2,3)]
    names='中文日本語한국어'
    def lvl1(enc,rows): return {bytes([a,b]).decode(enc) for a in rows for b in range(0xA1,0xFF) if _ok(enc,a,b)}
    def _ok(enc,a,b):
        try: return len(bytes([a,b]).decode(enc))==1
        except UnicodeDecodeError: return False
    # letters for typing a name: the common ones of each country
    zh=lvl1('gb2312',range(0xB0,0xD8)); ja=lvl1('euc_jp',range(0xB0,0xD0))|{chr(c) for c in range(0x3041,0x3100)}; ko=lvl1('euc_kr',range(0xB0,0xC9))|{chr(c) for c in range(0x3131,0x3164)}
    marks=set('、。，！？：；（）「」『』“”‘’…～・ー％＝')
    def make(src,dst,chars,wght=None):
        f=TTFont(D+src)
        if wght: instantiateVariableFont(f,{'wght':wght},inplace=True)
        o=subset.Options(); o.layout_features=[]; o.hinting=False; o.name_IDs=[0,1,2,13,14]; o.notdef_outline=True; o.drop_tables+=['GSUB','GPOS','GDEF','BASE','vhea','vmtx','STAT','DSIG','VORG']
        s=subset.Subsetter(o); s.populate(unicodes=[ord(c) for c in chars|marks|set(names)]); s.subset(f); f.save(H+'assets/'+dst)
        miss=[c for c in chars if ord(c) not in f.getBestCmap()]; print(dst,len(f.getBestCmap()),os.path.getsize(H+'assets/'+dst)//1024,'KB','no glyph:',''.join(miss)[:60])
    make('NotoSansSC.ttf','zh500.ttf',used[0]|zh,500); make('NotoSansSC.ttf','zh700.ttf',used[0],700)
    make('MPLUSRounded1c-Medium.ttf','ja500.ttf',used[1]|ja); make('MPLUSRounded1c-Bold.ttf','ja700.ttf',used[1])
    make('Jua-Regular.ttf','ko.ttf',used[2]|ko)
