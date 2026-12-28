import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
G=[(-60+13*i,0,300-14*(i%3)) for i in range(10)]
plan('cloudburst2','--mech cloudburst --arena forge --battle-of 1x10 --enemies drummer,lancer --nerve',
 [film('a',40,330)],
 [cam(1,120,"40 | b0:-3,3,-34 | b0:0,13,0 | 40 | 0.5","120 | b0:4,4,-28 | b0:0,14,0 | 42 | 1"),
  cam(120,200,"120 | b0:20,5,-10 | b0:3,14,-14 | 44 | 0.9","200 | b0:24,7,-2 | b0:3,15,-18 | 44 | 0.9"),
  cam(200,400,"200 | b0:-14,8,26 | b0:0,10,-60 | 52 | 1","330 | b0:-16,10,30 | b0:0,8,-60 | 50 | 1")],
 [step(0,"none","0,0"),step(50,"left","w:0,10,290"),step(150,"left right","w:-40,10,290")]+[step(170+10*i,"left right",f"w:{-40+9*i},10,290") for i in range(10)]+[step(280,"none","w:40,10,290")],
 [put(0,[0,0,440],400,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400,z=900)+[put(THEIRS[i],list(G[i]),180,yaw=180) for i in range(10)])
X=[(-46,20,150),(-22,34,140),(0,16,130),(24,36,140),(48,18,150),(-34,2,160),(34,0,160),(-10,48,170),(12,4,170),(0,30,185)]
plan('crosscurrent2','--mech crosscurrent --arena drift --battle-of 1x10 --enemies garfish,garfish,grouper --nerve',
 [film('a',30,330)],
 [cam(1,140,"30 | b0:-5,6,-36 | b0:0,14,0 | 40 | 0.5","140 | b0:6,8,-30 | b0:0,14,0 | 40 | 0.7"),
  cam(140,400,"140 | b0:19,11,30 | b0:0,16,-70 | 50 | 0.9","330 | b0:22,13,36 | b0:0,16,-70 | 48 | 0.9")],
 [step(0,"none","0,0"),step(60,"left","0,0"),step(64,"none","0,0"),step(84,"right","0,0"),step(88,"none","0,0"),step(170,"left right","w:0,26,140"),step(230,"none","w:0,26,140")],
 [put(0,[0,12,300],400,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400,z=900)+[put(THEIRS[i],list(X[i]),188,yaw=180) for i in range(10)])
K=[(-30,34,230),(26,40,215),(-8,52,190),(40,30,170),(-44,46,160),(4,36,120),(-24,56,100),(30,48,80),(-50,32,40),(12,40,20)]
fire=[]
for i in range(26):
    t=70+9*i; u=THEIRS[min(i//3,9)]
    fire+=[step(t,"boost left" if t>90 else "left",f"u{u}"),step(t+3,"boost" if t>90 else "none",f"u{u}")]
plan('skipjack2','--mech skipjack --arena headlong --battle-of 1x10 --enemies skate --nerve',
 [film('a',30,320)],
 [cam(1,150,"30 | b0:12,5,-26 | b0:0,13,0 | 40 | 0.5","90 | b0:14,6,-24 | b0:0,13,-2 | 42 | 0.7","150 | b0:16,7,-26 | b0:0,12,0 | 46 | 1",turn=0.6),
  cam(150,400,"150 | v0:-15,8,24 | v0:0,12,-50 | 56 | 1","320 | v0:-11,7,22 | v0:0,12,-50 | 58 | 1",turn=0.6)],
 [step(0,"none","0,0"),step(40,"hover","0,0")]+fire,
 [put(0,[0,24,440],62,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400,z=900)+[put(THEIRS[i],list(K[i]),110+18*i,yaw=180) for i in range(10)])
