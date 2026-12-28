import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
W=[(-22+11*(i%5),0,-60-26*(i//5)) for i in range(10)]
plan('foes1','--arena tether --battle-of 1x10 --enemies drummer,stoker,lancer --nerve',
 [film('a',20,260)],
 [cam(1,130,"20 | w:9,3,-26 | w:-2,11,-70 | 44 | 0.6","130 | w:5,3,-22 | w:-2,11,-60 | 44 | 1"),
  cam(130,400,"130 | p13:12,5,20 | p13:-4,9,-10 | 48 | 0.9","260 | p13:9,5,17 | p13:-4,9,-10 | 48 | 0.9")],
 [step(0,"none","0,0")],
 [put(0,[0,0,130],400,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400,z=900)+[put(THEIRS[i],list(W[i]),12,yaw=180) for i in range(10)])
X=[(-30,30,-60),(0,22,-80),(28,34,-70),(-14,46,-110),(16,50,-100),(-44,18,-120),(44,20,-120),(0,36,-140),(-26,60,-150),(28,62,-150)]
plan('foes2','--arena drift --battle-of 1x10 --enemies skate,garfish,grouper --nerve',
 [film('a',20,260)],
 [cam(1,130,"20 | w:6,24,-8 | w:0,30,-80 | 50 | 0.6","130 | w:2,26,4 | w:0,30,-80 | 50 | 1"),
  cam(130,400,"130 | p14:14,5,22 | p14:-3,6,-10 | 48 | 0.9","260 | p14:-12,5,20 | p14:-3,6,-10 | 48 | 0.9")],
 [step(0,"none","0,0")],
 [put(0,[0,12,160],400,yaw=0),put(1,[0,0,-940],400)]+away(OURS,400,z=900)+[put(THEIRS[i],list(X[i]),12,yaw=180) for i in range(10)])
