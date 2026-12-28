import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
G=[(-44+10*i,0,352-13*(i%3)) for i in range(10)]
plan('cloudburst3','--mech cloudburst --arena forge --battle-of 1x10 --enemies drummer,lancer --nerve',
 [film('a',30,330)],
 [cam(1,130,"30 | b0:-9,4,-30 | b0:0,13,0 | 40 | 0.6","130 | b0:-3,3,-26 | b0:0,14,0 | 42 | 1.2"),
  cam(130,400,"130 | b0:-15,9,24 | b0:3,11,-60 | 54 | 1","330 | b0:-10,10,30 | b0:2,9,-60 | 50 | 1")],
 [step(0,"none","0,0"),step(40,"right","w:0,10,340"),step(132,"left right","w:-40,10,350")]+[step(140+10*i,"left right",f"w:{-40+7*i},10,346") for i in range(13)]+[step(290,"none","w:40,10,346")],
 [put(0,[0,0,440],400,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400,z=900)+[put(THEIRS[i],list(G[i]),160+6*i,yaw=180) for i in range(10)])
X=[(-46,20,170),(-22,34,150),(0,16,150),(24,36,150),(48,18,170),(-34,2,170),(34,0,170),(-10,48,180),(12,4,180),(0,30,190)]
plan('crosscurrent3','--mech crosscurrent --arena drift --battle-of 1x10 --enemies garfish,garfish,grouper --nerve',
 [film('a',30,270)],
 [cam(1,140,"30 | b0:25,5,-9 | b0:0,14,-8 | 46 | 0.5","140 | b0:24,9,3 | b0:0,14,-14 | 46 | 0.7"),
  cam(140,400,"140 | b0:19,11,30 | b0:0,16,-70 | 50 | 0.9","270 | b0:22,13,36 | b0:0,16,-70 | 48 | 0.9")],
 [step(0,"none","0,0"),step(60,"left","w:-22,34,150"),step(64,"none","0,0"),step(96,"right","w:24,36,150"),step(100,"none","0,0"),step(142,"left right","w:0,20,150"),step(230,"none","w:0,26,140")],
 [put(0,[0,12,300],400,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400,z=900)+[put(THEIRS[i],list(X[i]),170,yaw=180) for i in range(10)])
plan('marlin3','--mech marlin --arena frozen-sea --rival juggernaut --nerve',
 [film('a',60,300)],
 [cam(1,400,"60 | b0:9,3,24 | b0:1,15,-30 | 44 | 0.5","200 | b0:12,4,19 | b0:1,15,-30 | 40 | 0.6","300 | b0:15,4,20 | b0:1,15,-30 | 40 | 0.6")],
 [step(0,"none","u1"),step(20,"left","u1"),step(130,"left right","u1"),step(200,"none","u1"),step(0,"none","u0",who=1)],
 [put(0,[0,0,260],400,yaw=0),put(1,[24,0,130],184,yaw=180),dict(t=150,until=150,who=1,armor=60)])
