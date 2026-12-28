import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
F=lambda x: dict(until=x)
# 1 Seawall: a line of Lancers swept by the held beam
L=[(-60+14*i,2,-120-10*(i%3)) for i in range(10)]
plan('seawall2','--mech seawall --arena colony --battle-of 1x10 --enemies lancer --nerve --set light_rays=1',
 [film('a',36,130),film('b',130,240)],
 [cam(1,115,"36 | b0:13,3,-30 | b0:0,13,-6 | 36 | 0.5","115 | b0:15,4,-27 | b0:0,13,-6 | 36 | 0.7"),
  cam(115,260,"115 | w:-34,7,-84 | w:0,12,-20 | 52 | 0.9","240 | w:-50,8,-100 | w:-6,12,-20 | 52 | 0.9")],
 [step(0,"none","0,0"),step(55,"right","w:60,8,-120"),step(100,"right","w:40,8,-120"),step(112,"right","w:25,8,-120"),step(124,"right","w:10,8,-120"),step(136,"right","w:-5,8,-120"),step(148,"right","w:-20,8,-120"),step(160,"right","w:-35,8,-120"),step(172,"right","w:-50,8,-120"),step(200,"none","w:-50,8,-120")],
 [put(0,[0,2,30],400,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400)+[put(THEIRS[i],list(L[i]),100,yaw=180) for i in range(10)])
# 2 Groundswell in the avenue, Stokers in front of it
S=[(-26+13*(i%5),0,120-34*(i//5)) for i in range(10)]
plan('groundswell2','--mech groundswell --arena drum --battle-of 1x10 --enemies stoker --nerve --topples',
 [film('a',60,190),film('b',190,330),film('c',190,330)][:2],
 [cam(1,196,"60 | b0:12,5,-40 | b0:0,13,0 | 34 | 0.5","196 | b0:10,5,-32 | b0:0,14,0 | 34 | 1"),
  cam(196,400,"196 | w:44,9,70 | w:0,16,260 | 58 | 1","330 | w:54,14,40 | w:0,16,240 | 58 | 1")],
 [step(0,"none","0,0"),step(20,"right","0,0.5"),step(175,"none","0,0.5")],
 [put(0,[0,0,300],500,yaw=0),put(1,[0,0,-940],500)]+away(OURS,500)+[put(THEIRS[i],list(S[i]),200,yaw=180) for i in range(10)])
# 3 Carapace holds against ten Drummers
D=[(-70+15*i,0,-60-12*(i%2)) for i in range(10)]
plan('carapace2','--mech carapace --arena shipfall --battle-of 1x10 --enemies drummer --nerve',
 [film('a',60,420)],
 [cam(1,190,"60 | b0:-13,4,-34 | b0:-2,12,0 | 40 | 0.5","190 | b0:-22,5,-24 | b0:-1,12,-3 | 42 | 0.7"),
  cam(190,500,"190 | b0:17,7,22 | b0:-3,12,-22 | 50 | 0.8","420 | b0:22,8,14 | b0:-3,12,-22 | 50 | 0.8")],
 [step(0,"none","0,0"),step(84,"left","0,0"),step(300,"left right","0,0")],
 [put(0,[0,0,60],500,yaw=0),put(1,[0,0,-940],500)]+away(OURS,500)+[put(THEIRS[i],list(D[i]),500,yaw=180) for i in range(10)])
# 7 Marlin under the black hole
plan('marlin2','--mech marlin --arena frozen-sea --rival juggernaut --nerve',
 [film('a',60,300)],
 [cam(1,185,"60 | b0:9,3,24 | b0:1,15,-30 | 44 | 0.5","185 | b0:13,4,18 | b0:1,15,-30 | 40 | 0.6"),
  cam(185,400,"185 | l1-0:-16,4,-26 | p1:0,13,0 | 46 | 0.8","300 | l1-0:-18,6,-30 | p1:0,13,0 | 46 | 0.8")],
 [step(0,"none","u1"),step(20,"left","u1"),step(130,"left right","u1"),step(200,"none","u1"),step(0,"none","u0",who=1)],
 [put(0,[0,0,260],400,yaw=0),put(1,[-10,0,-60],184,yaw=180),dict(t=150,until=150,who=1,armor=60)])
plan('seawall3','--mech seawall --arena colony --battle-of 1x10 --enemies lancer --nerve',
 [film('a',30,270)],
 [cam(1,120,"30 | b0:13,4,-30 | b0:0,12,-2 | 38 | 0.5","110 | b0:16,5,-20 | b0:0,13,-10 | 42 | 0.6"),
  cam(120,300,"120 | w:22,9,56 | w:-2,9,-60 | 50 | 0.8","270 | w:16,8,48 | w:-14,9,-60 | 48 | 0.8")],
 [step(0,"none","0,0"),step(50,"right","0,0"),step(112,"right","w:50,8,-90")]+[step(118+7*i,"right",f"w:{44-9*i},8,-90") for i in range(12)]+[step(215,"none","w:-60,8,-90")],
 [put(0,[0,2,30],400,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400)+[put(THEIRS[i],[-56+12*i,2,-84-12*(i%3)],115,yaw=180) for i in range(10)])
