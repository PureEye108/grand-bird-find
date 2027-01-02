(function(){
const KEY='@KEY@';
const $=(i)=>document.getElementById(i);
const dec=(p,n)=>new TextDecoder().decode(new Uint8Array(wasm_memory.buffer,p,n).slice());
const get=(k)=>{try{return localStorage.getItem(KEY+':'+k)}catch(e){return null}},put=(k,v)=>{for(let i=0;i<40;i++){try{localStorage.setItem(KEY+':'+k,v);return}catch(e){if(k!=='save.txt')return;const q=Object.keys(localStorage).filter(x=>x.startsWith(KEY+':my_'));if(!q.length)return;localStorage.removeItem(q[0])}}};
const APP=@APP@;
let mem={};const LG=['en','vi','zh','ja','ko'];
function lang(){const m=/(^|\n)lang=(\d)/.exec(get('save.txt')||'');if(m)return +m[2];let q='';try{q={ja:'ja',ko:'ko','zh-TW':'zh'}[localStorage.getItem('site-mt')]||localStorage.getItem('site-lang')||''}catch(e){}if(q&&location.hostname.endsWith('pureeye.art'))return {vn:1,zh:2,cn:2,ja:3,jp:3,ko:4,kr:4}[q]||0;return LG.indexOf((navigator.language||'').toLowerCase().slice(0,2))>0?LG.indexOf((navigator.language||'').toLowerCase().slice(0,2)):0}
let L=lang(),fingers=matchMedia('(pointer:coarse)').matches&&!matchMedia('(any-pointer:fine)').matches,answer=null;
addEventListener('touchstart',()=>{fingers=true},{capture:true,passive:true});
addEventListener('pointermove',e=>{if(e.pointerType==='mouse'&&(e.movementX||e.movementY))fingers=false},true);
// as fine as the screen, but not more than 2 points and 1440 lines
window.GBF_DPR=()=>Math.max(.5,Math.min(window.devicePixelRatio||1,2,1440/Math.max(200,$('glcanvas').clientHeight)));
// ---- the flute: a file that plays while it loads
const M=@FLUTE@;let au=null,gain=null,ctx=null,piece=-1,over=false,want=false,old='';
function flute(n,v){
 if(!M.length)return 0;
 if(!au){au=new Audio();au.preload='auto';au.addEventListener('ended',()=>{over=true});au.addEventListener('error',()=>{setTimeout(()=>{if(piece>=0)over=true},20000)});
  try{ctx=new (window.AudioContext||window.webkitAudioContext)();gain=ctx.createGain();gain.gain.value=0;ctx.createMediaElementSource(au).connect(gain);gain.connect(ctx.destination)}catch(e){gain=null}}
 if(over){over=false;piece=-1;return 1}
 if(n!==piece){piece=n;const ogg=au.canPlayType('audio/ogg; codecs="vorbis"');const u=M[n]+(ogg?'.ogg':'.mp3');want=true;
  if(APP)fetch(u).then(r=>r.blob()).then(b=>{if(piece!==n)return;if(old)URL.revokeObjectURL(old);old=au.src=URL.createObjectURL(new Blob([b],{type:ogg?'audio/ogg':'audio/mpeg'}));go()}).catch(()=>{});else{au.src=u;go()}}
 if(gain)gain.gain.value=v;else au.volume=Math.min(1,v);
 return 0}
function go(){if(au&&want&&!document.hidden){const p=au.play();if(p)p.then(()=>{want=false}).catch(()=>{})}}
// ---- the voices: small mp3 files, each is fetched when it is needed
const VD=APP?'https://pureeye.art/learn/voice/':@VOICE@; // the phone apps take the voices from the website
let vo=null,vlen=0;const vold=new Map();
function voice(id,v){if(vo){vo.pause();vo=null}vlen=0;if(!id||!VD)return;const a=new Audio();vo=a;a.volume=Math.min(1,v);a.addEventListener('loadedmetadata',()=>{if(vo===a&&isFinite(a.duration))vlen=a.duration});
 const run=()=>{if(vo===a){const p=a.play();if(p)p.catch(()=>{})}};
 a.src=VD+id+'.mp3';run()}
document.addEventListener('visibilitychange',()=>{if(!vo)return;if(document.hidden)vo.pause();else if(!vo.ended){const p=vo.play();if(p)p.catch(()=>{})}});
window.GBF_VOICE=()=>vo&&{src:vo.src,t:vo.currentTime,len:vlen,v:vo.volume,err:vo.error&&vo.error.code};
for(const e of ['touchend','pointerup','mousedown','keydown'])addEventListener(e,go,true);
document.addEventListener('visibilitychange',()=>{if(!au)return;if(document.hidden){if(!au.paused){au.pause();want=true}}else go()});
window.GBF_FLUTE=()=>au&&{t:au.currentTime,paused:au.paused,src:au.src,v:gain?gain.gain.value:au.volume,state:ctx&&ctx.state};
miniquad_add_plugin({name:'gbf',version:1,register_plugin:function(o){const e=o.env;
 e.gbf_get=(k,kn,o,max)=>{k=dec(k,kn);if(max===0){const s=get(k);if(s===null)return -1;mem[k]=s.startsWith('data:image')?Uint8Array.from(atob(s.slice(s.indexOf(',')+1)),c=>c.charCodeAt(0)):new TextEncoder().encode(s);return mem[k].length}
  const b=mem[k];delete mem[k];new Uint8Array(wasm_memory.buffer,o,max).set(b.subarray(0,max));return b.length};
 e.gbf_put=(k,kn,v,n)=>put(dec(k,kn),dec(v,n));
 e.gbf_photo=(k,kn,v,w,h)=>{k=dec(k,kn);const c=document.createElement('canvas');c.width=w;c.height=h;c.getContext('2d').putImageData(new ImageData(new Uint8ClampedArray(wasm_memory.buffer,v,w*h*4).slice(),w,h),0,0);
  const d=document.createElement('canvas');d.width=540;d.height=360;const x=d.getContext('2d');x.imageSmoothingQuality='high';x.drawImage(c,0,0,540,360);put(k,d.toDataURL('image/jpeg',.7))};
 e.gbf_pixels=(o,w,h)=>{const f=gl.getParameter(gl.FRAMEBUFFER_BINDING);gl.bindFramebuffer(gl.FRAMEBUFFER,null);gl.readPixels(0,0,w,h,gl.RGBA,gl.UNSIGNED_BYTE,new Uint8Array(wasm_memory.buffer,o,w*h*4));gl.bindFramebuffer(gl.FRAMEBUFFER,f)};
 e.gbf_info=()=>(fingers?1:0)|(L<<3)|(document.pointerLockElement?4:0);
 e.gbf_open=(k,n)=>{const u=dec(k,n);if(/^https:\/\//.test(u))window.open(u,'_blank','noopener')};
 e.gbf_full=(v)=>{try{if(v){const p=document.documentElement.requestFullscreen();if(p)p.then(()=>screen.orientation&&screen.orientation.lock&&screen.orientation.lock('landscape').catch(()=>{})).catch(()=>{})}else if(document.fullscreenElement)document.exitFullscreen()}catch(e){}};
 e.gbf_do=(w)=>{if(w===0){$('wait').classList.add('gone');window.GBF_READY=performance.now();setTimeout(()=>$('glcanvas').focus(),50)}else if(APP){if(window.GBFApp)window.GBFApp.quit();else location.reload()}else if(document.referrer&&history.length>1)history.back();else location.href='../software/grand-bird-learning'};
 e.gbf_ask=(p,n)=>{answer=null;const i=$('askt');$('askl').textContent=['What is your name?','Bạn tên gì?','你叫什么名字？','お名前は？','이름이 무엇인가요?'][L];i.value=dec(p,n);$('ask').classList.add('on');setTimeout(()=>i.focus(),30)};
 e.gbf_answer=(o,max)=>{if(answer===null)return -1;const b=new TextEncoder().encode(answer).slice(0,max);new Uint8Array(wasm_memory.buffer,o,max).set(b);answer=null;return b.length};
 e.gbf_flute=flute;
 e.gbf_voice=(k,n,v)=>voice(dec(k,n),v);e.gbf_voice_len=()=>vlen;
},on_init:function(){}});
const W=[['The forest wakes up…','This browser cannot show 3D pictures (WebGL 2 is missing). Please try a newer Chrome, Edge, Firefox or Safari.','Please turn your phone sideways'],
 ['Khu rừng đang thức dậy…','Trình duyệt này chưa hiện được hình 3D (thiếu WebGL 2). Hãy thử bản mới của Chrome, Edge, Firefox hoặc Safari.','Hãy xoay ngang điện thoại'],
 ['森林正在醒来……','此浏览器无法显示 3D 画面（缺少 WebGL 2）。请使用较新的 Chrome、Edge、Firefox 或 Safari。','请把手机横过来'],
 ['森が目を覚まします……','このブラウザは3D表示（WebGL 2）に対応していません。新しいChrome、Edge、Firefox、Safariをお試しください。','スマートフォンを横向きにしてください'],
 ['숲이 깨어나고 있어요…','이 브라우저는 3D 화면(WebGL 2)을 보여 줄 수 없어요. 최신 Chrome, Edge, Firefox, Safari를 써 보세요.','휴대폰을 가로로 돌려 주세요']][L];
$('ask').addEventListener('submit',e=>{e.preventDefault();answer=$('askt').value;$('askt').blur();$('ask').classList.remove('on');$('glcanvas').focus()});
$('t4').textContent=W[0];$('turnt').textContent=W[2];document.documentElement.lang=['en','vi','zh-Hans','ja','ko'][L];
function fit(){const c=$('glcanvas'),q=getComputedStyle($('safe')),n=(k)=>parseFloat(q[k])||0;
 const t=n('paddingTop'),b=n('paddingBottom')*.5,l=n('paddingLeft'),r=n('paddingRight');
 c.style.left=l+'px';c.style.top=t+'px';c.style.width=(innerWidth-l-r)+'px';c.style.height=(innerHeight-t-b)+'px';
 $('turn').classList.toggle('on',innerHeight>innerWidth*1.05&&(fingers||innerWidth<700)&&!$('ask').classList.contains('on'))}
addEventListener('resize',fit);addEventListener('orientationchange',()=>setTimeout(()=>{fit();dispatchEvent(new Event('resize'))},250));fit();
document.addEventListener('contextmenu',e=>e.preventDefault());
document.addEventListener('gesturestart',e=>e.preventDefault());
$('glcanvas').addEventListener('touchmove',e=>e.preventDefault(),{passive:false});
// on the website: keep the program on the device, so that it opens without internet the next time (sw.js looks here, too)
async function got(src){
 const K=window.GBF_KEEP;if(!K||!window.caches)return fetch(src);
 try{if('serviceWorker' in navigator)navigator.serviceWorker.register('sw.js').catch(()=>{});
  const c=await caches.open(K);const h=await c.match(src);
  for(const k of await caches.keys())if(k.startsWith('gbf-')&&k!==K)caches.delete(k);
  c.add(location.pathname.replace(/\.html$/,'')).catch(()=>{});
  if(h)return h;
  const r=await fetch(src);if(r.ok)c.put(src,r.clone()).catch(()=>{});return r}catch(e){return fetch(src)}
}
async function start(){
 const t=document.createElement('canvas').getContext('webgl2');
 if(!t){$('t4').textContent=W[1];$('bar').style.display='none';return}
 const x=t.getExtension('WEBGL_lose_context');if(x)x.loseContext();
 const r=await got($('wait').dataset.src);if(!r.ok)throw new Error('The file did not load ('+r.status+')');
 const n=@SIZE@;const rd=r.body.getReader();const l=[];let g=0;for(;;){const {done,value}=await rd.read();if(done)break;l.push(value);g+=value.length;$('fill').style.width=Math.min(100,g/n*100)+'%'}
 const gz=new Uint8Array(g);let o=0;for(const v of l){gz.set(v,o);o+=v.length}
 // some servers unpack the file on the way
 let bytes=gz;
 if(gz[0]===0x1f&&gz[1]===0x8b)bytes=new Uint8Array(await new Response(new Blob([gz]).stream().pipeThrough(new DecompressionStream('gzip'))).arrayBuffer());
 load(URL.createObjectURL(new Blob([bytes],{type:'application/wasm'})));
}
start().catch(e=>{console.error(e);$('t4').textContent=String(e)});
})();
