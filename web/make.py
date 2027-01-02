# Makes the web files: the page and the packed program.
# python3 web/make.py <wasm> <out folder> [flute folder on the server] [site] [test] [app]
import gzip,sys,os,json
wasm=open(sys.argv[1],'rb').read(); out=sys.argv[2]; a=sys.argv[3:]
site='site' in a; test='test' in a; app='app' in a; a=[x for x in a if x not in('site','test','app')]
os.makedirs(out,exist_ok=True); N='grand-bird-learning'
V=os.environ.get('SITE_VERSION','0.7.8'); gz=gzip.compress(wasm,9)
js=open('web/sound.js').read()+';var sf_ok=1;'+open('web/mq_js_bundle.js').read()
fl=[a[0].rstrip('/')+'/'+n for n in('1','3','2','4')] if a else []
glue=open('web/glue.js').read().replace('@KEY@','gbf_test' if test else 'gbf').replace('@APP@','true' if app else 'false').replace('@FLUTE@',json.dumps(fl)).replace('@VOICE@',json.dumps('voice/')).replace('@SIZE@',str(len(gz)))
T='Grand Bird Learning - Papercraft'; D='Interactive learning software about real birds of Vietnam, India, Kenya, Tanzania, Costa Rica, Scotland, Japan and Australia, in a small, cute 3D world. Walk quietly, listen, take a photo and say the name. Learn where each bird lives. English, Vietnamese, Chinese, Japanese and Korean. Free, no ads.'
head='<meta name="robots" content="noindex,nofollow">' if test else ''
if site:
    U='https://pureeye.art/learn/'+N
    if not test: head=f'<meta name="description" content="{D}"><link rel="canonical" href="{U}"><meta property="og:type" content="website"><meta property="og:url" content="{U}"><meta property="og:title" content="{T}"><meta property="og:description" content="{D}"><meta property="og:image" content="https://pureeye.art/learn/img/birdlearning.jpg"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="750"><meta name="twitter:card" content="summary_large_image"><link rel="manifest" href="birdlearning.json">'
    head+='<link rel="icon" href="img/birdlearning-192.png"><link rel="apple-touch-icon" href="img/birdlearning-180.png"><meta name="apple-mobile-web-app-title" content="Bird Learning">'
    if not test: glue=glue.replace('start().catch',f"window.GBF_KEEP='gbf-{V}';start().catch",1)
B=os.environ.get('BIN_DIR','')
page=open('web/page.html').read().replace('@TITLE@',T+(' · TEST' if test else '')).replace('@HEAD@',head).replace('@SRC@',B+N+'.bin?v='+V).replace('@JS@',js+';\n'+glue)
os.makedirs(os.path.join(out,B),exist_ok=True)
open(os.path.join(out,B,N+'.bin'),'wb').write(gz); open(os.path.join(out,N+'.html'),'w',encoding='utf-8').write(page)
print(out,len(gz)//1024,'KB packed')
