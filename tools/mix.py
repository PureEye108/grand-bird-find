# sound for the film: flute + nature + the logged sounds
import numpy as np,subprocess,sys,wave
D=sys.argv[1]; SR=44100
def load(p):
    r=subprocess.run(['ffmpeg','-v','error','-i',p,'-f','f32le','-ac','2','-ar',str(SR),'-'],capture_output=True).stdout; return np.frombuffer(r,np.float32).reshape(-1,2).copy()
dur=float(subprocess.run(['ffprobe','-v','error','-show_entries','format=duration','-of','csv=p=0',D+'/v.mp4'],capture_output=True,text=True).stdout)
N=int(dur*SR); out=np.zeros((N,2),np.float32); marks=[l.split() for l in open(D+'/marks.txt')]; F='/home/claude/gbf/assets/flute/'
seg=[(float(t),int(k)) for t,k in marks]+[(dur,None)]
def put(a,t,l,r):
    i=int(t*SR); n=min(len(a),N-i)
    if n>0: out[i:i+n]+=a[:n]*np.array([l,r],np.float32)
# flute: one piece per part, soft in and out. parts of the first place share one piece
parts=[]
for (t,k),(e,_) in zip(seg,seg[1:]):
    k=max(k,0)
    if parts and parts[-1][2]==k: parts[-1][1]=e
    else: parts.append([t,e,k])
for t,e,k in parts:
    a=load(F+{0:'1',1:'3',2:'2'}[k]+'.ogg'); n=int((e-t)*SR); a=a[int(4*SR):int(4*SR)+n]; f=int(1.6*SR); w=np.ones(len(a)); w[:f]=np.linspace(0,1,f); w[-f:]=np.linspace(1,0,f); put(a*w[:,None],t,.72,.72)
    b=load(f'{D}/s/nature{k}.wav'); b=np.tile(b,(int((e-t)/14)+2,1))[:n]; put(b*w[:len(b),None],t,.30,.30)
C={}
for l in open(D+'/sounds.txt'):
    p=l.split()
    if len(p)<4: continue
    t,n,L,R=float(p[0]),p[1],float(p[2]),float(p[3])
    if n not in C: x=load(f'{D}/s/{n}.wav'); C[n]=np.repeat(x.max(1,keepdims=True)*0+x[:,1:2],2,1)
    put(C[n],t,L,R)
print('peak',abs(out).max()); out*=min(1,.95/abs(out).max())
w=wave.open(D+'/a.wav','wb'); w.setnchannels(2); w.setsampwidth(2); w.setframerate(SR); w.writeframes((out*32000).astype('<i2').tobytes()); w.close()
subprocess.run(['ffmpeg','-y','-loglevel','error','-i',D+'/v.mp4','-i',D+'/a.wav','-c:v','copy','-c:a','aac','-b:a','192k','-movflags','+faststart',sys.argv[2]],check=True)
