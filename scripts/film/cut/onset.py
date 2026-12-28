import numpy as np,subprocess,sys,re
def tape(p): return np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',f'/tmp/reel/film/{p}/sound.flac','-f','f32le','-ac','2','-'],stdout=subprocess.PIPE).stdout,np.float32).reshape(-1,2)
def bright(p,film):
    r=subprocess.run(['ffmpeg','-v','error','-i',f'/tmp/reel/film/{p}/{film}.mp4','-vf','scale=64:36','-f','rawvideo','-pix_fmt','gray','-'],stdout=subprocess.PIPE).stdout
    return np.frombuffer(r,np.uint8).reshape(-1,36*64).mean(1)
for p,film,a,b in [('seawall3','a',30,270),('marlin3','a',60,300),('crosscurrent3','a',30,270),('launch','a',20,240),('groundswell2','b',190,330)]:
    x=tape(p); n=len(x)/800; last=b+12
    e=np.array([np.sqrt((x[int(i*800):int((i+1)*800)]**2).mean()) for i in range(int(n))]); db=20*np.log10(e+1e-6)
    jump=db[2:]-np.maximum(db[1:-1],db[:-2]); top=[i+2 for i in np.argsort(-jump)[:6]]
    br=bright(p,film); d=np.diff(br); bt=[a+i+1 for i in np.argsort(-d)[:5]]
    print(p,'tape',n,'offset',n-last,'sound onsets tick',sorted(int(i-(n-last)) for i in top),'bright onsets',sorted(bt))
