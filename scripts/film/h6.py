import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
# Skipjack races down the ship's deck under fire and picks the Skates off one by one
K=[(-34,44,150),(30,50,110),(-10,58,60),(44,40,20),(-50,52,-30),(8,46,-90),(-30,60,-140),(34,54,-190),(-60,46,-240),(14,50,-290)]
fire=[]
for i in range(24):
    t=70+10*i; u=THEIRS[min(i*10//24,9)]; r=[1,1,-1,-1][(i//2)%4]*0.6
    d="dash " if i%6==2 else "boost "
    fire+=[step(t,d+"right",f"u{u}",forward=1,right=r),step(t+4,d.strip(),f"u{u}",forward=1,right=r)]
plan('skipjack3','--mech skipjack --arena headlong --battle-of 1x10 --enemies skate --nerve',
 [film('a',30,310)],
 [cam(1,120,"30 | b0:13,6,-24 | b0:0,13,-2 | 40 | 0.5","120 | v0:15,7,-24 | p0:0,12,0 | 46 | 1",turn=0.4),
  cam(120,215,"120 | v0:17,4,-20 | v0:0,12,4 | 50 | 1","215 | v0:15,7,-24 | v0:0,12,4 | 52 | 1",turn=0.5),
  cam(215,400,"215 | v0:-12,9,24 | v0:0,14,-50 | 58 | 1","310 | v0:-10,8,22 | v0:0,14,-50 | 60 | 1",turn=0.5)],
 [step(0,"none","0,0"),step(34,"burn","0,2"),step(64,"boost","0,2",forward=1)]+fire,
 [put(0,[0,30,440],34,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400,z=900)+[put(THEIRS[i],list(K[i]),90+22*i,yaw=180) for i in range(10)])
