import numpy as np,runpy,subprocess,sys
e=runpy.run_path(sys.argv[1]); fx=np.fromfile(sys.argv[2]+'.fx.f32',np.float32).reshape(-1,2)
mu=np.frombuffer(subprocess.run(['ffmpeg','-v','error','-i',e['music'],'-f','f32le','-ac','2','-'],stdout=subprocess.PIPE).stdout,np.float32).reshape(-1,2)
db=lambda x:20*np.log10(np.sqrt((x**2).mean())+1e-9)
for p,s in zip(e['pos'],e['shots']):
    a,b=p*800,(p+s['frames'])*800
    print(p,s['clip'],'fx %.0f/%.2f mu %.0f'%(db(fx[a:b]),abs(fx[a:b]).max(),db(mu[a:b])),end=' | ')
