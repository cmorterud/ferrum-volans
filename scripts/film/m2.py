import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
plan('m-free','--mission freefall --level normal --ace marrow',
 [film('a',1,500),film('b',2380,2900)],
 [cam(1,250,"1 | v0:12,6,-32 | p0:0,8,0 | 50 | 1",turn=0.5),
  cam(250,520,"250 | v0:-8,14,26 | v0:0,0,-80 | 60 | 1",turn=0.5)],
 [step(0,"own")],full=())
plan('m-peri','--mission perigee --level normal',
 [film('a',1,900)],
 [cam(1,200,"1 | b0:9,4,24 | b0:0,16,-60 | 50 | 0.6"),
  cam(500,900,"500 | v0:13,5,-30 | p0:0,9,0 | 50 | 1",turn=0.5)],
 [step(0,"own")],full=())
