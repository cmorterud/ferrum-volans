"""cut.py EDL OUT [scale W H] : joins the filmed clips to the music.
EDL (python): shots = [dict(clip='plan/film', at=frame in clip, beats=N, ...)]; 1 beat = 25 frames of 1/60 s."""
import sys,subprocess,re,os,json,runpy
import numpy as np
from PIL import Image,ImageDraw,ImageFont
edl=runpy.run_path(sys.argv[1]); out=sys.argv[2]
W,H=(int(sys.argv[3]),int(sys.argv[4])) if len(sys.argv)>4 else (1920,1080)
FILM=edl.get('FILM','/tmp/reel/film'); BEAT=25; FPS=60; SR=48000; SPF=SR//FPS
FONTS='/home/user/ferrum-volans/crates/mech-app/assets/fonts/'
only=os.environ.get('ONLY') # "a:b" shot range, picture only
shots=edl['shots']
def sh(c,**k): return subprocess.run(c,check=True,**k)
def start_of(plan,film,tape):
    """The frame of the sound that goes with this film's first picture. The tape also runs while the game loads, so it is lined up from its end: the game stops 12 frames after its last film."""
    t=open(f'/home/user/ferrum-volans/scripts/film/plans/{plan}.toml').read()
    films=re.findall(r'name="(\w+)", from=(\d+), to=(\d+)',t)
    return round(len(tape)/SPF)-max(int(f[2]) for f in films)-12+next(int(f[1]) for f in films if f[0]==film)
t=0
for s in shots:
    s['len']=int(s.get('frames') or round(s['beats']*BEAT)); s['t0']=t; t+=s['len']
    if s.get('clip') and not os.path.exists(f"{FILM}/{s['clip']}.mp4"): print('missing',s['clip']); s['clip']=None
total=t
# --- words
def font(name,size): return ImageFont.truetype(FONTS+name+'.ttf',max(1,int(size*H/1080)))
def words(text,f,track):
    d=ImageDraw.Draw(Image.new('L',(8,8))); track*=H/1080
    w=sum(d.textlength(c,font=f)+track for c in text)-track; asc,desc=f.getmetrics()
    pad=int(24*H/1080); im=Image.new('L',(int(w)+2*pad,asc+desc+2*pad),0); d=ImageDraw.Draw(im); x=pad
    for c in text: d.text((x,pad),c,font=f,fill=255); x+=d.textlength(c,font=f)+track
    return im
def layer(card):
    """an image of the frame's size: alpha of the letters, alpha of a soft shade behind them"""
    from PIL import ImageFilter
    a=Image.new('L',(W,H),0)
    for (text,name,size,track,x,y,anchor) in card['lines']:
        im=words(text,font(name,size),track); px=int(x*W); py=int(y*H)
        px-={'m':im.width//2,'l':int(24*H/1080),'r':im.width-int(24*H/1080)}[anchor]; a.paste(255,(px,py-im.height//2),im)
    small=a.resize((W//4,H//4)).filter(ImageFilter.GaussianBlur(H/1080*7))
    shade=small.resize((W,H),Image.BILINEAR)
    return np.asarray(a),np.asarray(shade)
cards=[dict(c,layer=layer(c)) for c in edl.get('cards',[])]
def ramp(i,a,b,fi,fo):
    if i<a or i>=b: return 0.
    return float(min(1,(i-a+1)/max(fi,1),(b-i)/max(fo,1)))
def put_words(fr,i):
    for c in cards:
        k=ramp(i,c['from'],c['to'],c.get('fi',8),c.get('fo',12))
        if k<=0: continue
        a,shade=c['layer']; ys=np.where(shade.max(1)>0)[0]; y0,y1=ys[0],ys[-1]+1
        part=fr[y0:y1].astype(np.uint16); sk=int(k*c.get('shade',110)); ak=int(k*256)
        dark=(shade[y0:y1].astype(np.uint16)*sk>>8).clip(0,255)[...,None]
        part=part*(255-dark)//255
        al=(a[y0:y1].astype(np.uint16)*ak>>8).clip(0,255)[...,None]; col=np.array(c.get('color',(240,244,248)),np.uint16)
        fr[y0:y1]=(part*(255-al)+col*al)//255
def picture():
    rng=range(len(shots))
    if only: a,b=map(int,only.split(':')); rng=range(a,b)
    enc=subprocess.Popen(['ffmpeg','-v','error','-y','-f','rawvideo','-pix_fmt','rgb24','-s',f'{W}x{H}','-r','60','-i','-',
      '-vf','scale=out_color_matrix=bt709:out_range=tv','-colorspace','bt709','-color_primaries','bt709','-color_trc','bt709','-c:v','libx264','-preset',edl.get('preset','medium'),'-crf',str(edl.get('crf',16)),'-pix_fmt','yuv420p',out+'.v.mp4'],stdin=subprocess.PIPE)
    for n in rng:
        s=shots[n]; L=s['len']
        if not s.get('clip'): src=None
        else:
            plan,film=s['clip'].split('/'); every=s.get('every',1); sp=s.get('speed',1)
            vf=f"fps=60*{every}" if False else ''
            cmd=['ffmpeg','-v','error','-ss',f"{s['at']/60:.5f}",'-i',f'{FILM}/{plan}/{film}.mp4']
            z=s.get('zoom',1); f=[]
            if sp!=1: f.append(f'setpts=PTS/{sp},fps=60')
            if z!=1: f.append(f"crop=iw/{z}:ih/{z}:(iw-iw/{z})*{s.get('zx',.5)}:(ih-ih/{z})*{s.get('zy',.5)}")
            if s.get('flip'): f.append('hflip')
            f.append(f'scale={W}:{H}:flags=lanczos:in_color_matrix=bt709')
            src=subprocess.Popen(cmd+['-vf',','.join(f),'-frames:v',str(L),'-f','rawvideo','-pix_fmt','rgb24','-'],stdout=subprocess.PIPE)
        last=None; short=0
        for i in range(L):
            if src:
                b=src.stdout.read(W*H*3)
                if len(b)==W*H*3: last=np.frombuffer(b,np.uint8).reshape(H,W,3)
                else: short+=1
            fr=last.copy() if last is not None else np.zeros((H,W,3),np.uint8)
            k=1.
            if s.get('fi'): k=min(k,(i+1)/s['fi'])
            if s.get('fo'): k=min(k,(L-1-i)/s['fo'])
            k*=s.get('dim',1)
            if k<1: fr=(fr.astype(np.uint16)*int(max(k,0)*256)>>8).astype(np.uint8)
            fl=s.get('flash',0)
            if fl and i<fl:
                w=int(255*(1-i/fl)**2*s.get('flash_by',.8)); fr=(fr.astype(np.uint16)*(255-w)//255+w).astype(np.uint8)
            put_words(fr,s['t0']+i); enc.stdin.write(fr.tobytes())
        if src: src.stdout.close(); src.wait()
        if short: print(f"shot {n} {s['clip']} was {short} frames short")
    enc.stdin.close(); enc.wait()
def flac(path):
    r=subprocess.run(['ffmpeg','-v','error','-i',path,'-f','f32le','-ar',str(SR),'-ac','2','-'],check=True,stdout=subprocess.PIPE).stdout
    return np.frombuffer(r,np.float32).reshape(-1,2)
def sound():
    N=total*SPF; fx=np.zeros((N+SR*4,2),np.float32); tapes={}
    for s in shots:
        if not s.get('clip') or s.get('gain',1)==0: continue
        plan,film=s['clip'].split('/')
        if plan not in tapes: tapes[plan]=flac(f'{FILM}/{plan}/sound.flac')
        tape=tapes[plan]; k0=start_of(plan,film,tape)
        lead=int(s.get('lead',0)*SPF); tail=int(s.get('tail',12)*SPF)
        a=(k0+s['at'])*SPF-lead; n=s['len']*SPF+lead+tail; a0=max(a,0)
        x=tape[a0:a+n].copy(); p=s['t0']*SPF-lead+(a0-a)
        fin=min(len(x),max(lead,240)); x[:fin]*=np.linspace(0,1,fin)[:,None]**.7
        if tail and len(x)>tail: x[-tail:]*=np.linspace(1,0,tail)[:,None]**1.5
        x*=s.get('gain',1)
        if p<0: x=x[-p:]; p=0
        fx[p:p+len(x)]+=x
    fx=fx[:N]
    for e in edl.get('extra',[]): # extra sounds: (time frame, plan, tape frame, frames, gain)
        at,plan,k,n,g=e
        if plan not in tapes: tapes[plan]=flac(f'{FILM}/{plan}/sound.flac')
        x=tapes[plan][k*SPF:(k+n)*SPF]*g; x=x.copy(); f=min(len(x),2400); x[-f:]*=np.linspace(1,0,f)[:,None]
        p=at*SPF; m=min(len(x),N-p); fx[p:p+m]+=x[:m]
    mu=flac(edl['music'])[:N]; mu=np.pad(mu,((0,N-len(mu)),(0,0)))*edl.get('music_gain',1)
    # the music steps back under the loudest sounds
    blk=480; pw=np.sqrt((fx[:N//blk*blk].reshape(-1,blk,2)**2).mean((1,2)))
    env=np.zeros_like(pw); e=0
    for i,v in enumerate(pw): e=max(v,e*0.94); env[i]=e
    duck=1-edl.get('duck',.45)*np.clip((env-.08)/.22,0,1)
    duck=np.interp(np.arange(N),np.arange(len(duck))*blk+blk/2,np.convolve(duck,np.ones(5)/5,'same') if len(duck)>5 else duck).astype(np.float32)
    mix=mu*duck[:,None]+fx*edl.get('fx_gain',1)
    f=edl.get('end_fade',60)*SPF; mix[-f:]*=np.linspace(1,0,f)[:,None]
    fx.tofile(out+'.fx.f32'); mix.tofile(out+'.mix.f32')
    sh(['ffmpeg','-v','error','-y','-f','f32le','-ar',str(SR),'-ac','2','-i',out+'.mix.f32','-af',edl.get('master','acompressor=threshold=-16dB:ratio=2:attack=15:release=250:makeup=1.5,alimiter=limit=0.84:attack=3:release=80:level=false'),'-ar','48000',out+'.wav'])
print(f'{total} frames, {total/60:.2f} s')
import threading
if __name__=='__main__':
    if not os.environ.get('NOSOUND') and not only: sound()
    if not os.environ.get('NOPIC'): picture()
    if not only and not os.environ.get('NOPIC'):
        sh(['ffmpeg','-v','error','-y','-i',out+'.v.mp4','-i',out+'.wav','-c:v','copy','-c:a','aac','-b:a','256k','-movflags','+faststart',out])
