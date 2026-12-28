import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
for name,key in (('skipjack5',"1 | v0:14,6,-32 | p0:0,11,0 | 46 | 0.7"),('skipjack6',"1 | v0:-13,7,24 | v0:4,12,-60 | 58 | 0.9")):
    plan(name,'--mech skipjack --arena headlong --battle-of 1x10 --enemies skate --nerve',[film('a',200,800)],[cam(1,1200,key,turn=0.5)],[step(0,"bot")])
