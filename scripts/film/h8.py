import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
K=[(-26,74,270),(30,84,220),(-14,90,150),(40,72,90),(-40,86,20),(10,80,-50),(-34,92,-120),(34,82,-190),(-20,76,-260),(20,86,-330)]
fire=[]
for i in range(26):
    t=60+10*i; z=440-190*(t-36)/60
    u=THEIRS[next((k for k in range(10) if K[k][2]<z-50),9)]
    fire+=[step(t,"boost right",f"u{u}",forward=1),step(t+4,"boost",f"u{u}",forward=1)]
way=[(36,80,[10,0,-190]),(80,120,[-50,5,-200]),(120,165,[60,0,-200]),(165,210,[-60,-3,-210]),(210,260,[50,3,-210]),(260,330,[-30,0,-210])]
plan('skipjack4','--mech skipjack --arena headlong --battle-of 1x10 --enemies skate --nerve',
 [film('a',30,310)],
 [cam(1,112,"30 | b0:13,6,-24 | b0:0,13,-2 | 40 | 0.5","112 | p0:12,6,-26 | p0:0,12,0 | 46 | 1"),
  cam(112,212,"112 | p0:26,8,-12 | p0:-2,11,-8 | 50 | 1","212 | p0:20,6,-20 | p0:0,11,-4 | 50 | 1"),
  cam(212,400,"212 | p0:-15,8,24 | p0:4,12,-50 | 58 | 1","310 | p0:-9,7,22 | p0:4,13,-50 | 60 | 1")],
 [step(0,"none","0,0"),step(34,"boost","0,0",forward=1)]+fire,
 [put(0,[0,64,440],34,yaw=0),put(1,[0,0,-940],400)]+[dict(t=a,until=b-1,who=0,speed=v) for a,b,v in way]+away(OURS,400,z=900)+[put(THEIRS[i],list(K[i]),100+26*i,yaw=180) for i in range(10)])
