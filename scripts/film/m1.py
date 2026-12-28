import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
plan('m-land','--mission landfall --level normal',
 [film('a',240,960)],
 [cam(1,420,"1 | v0:9,4,-30 | v0:0,9,4 | 48 | 1",turn=0.5),
  cam(420,600,"420 | v0:-30,7,-6 | v0:0,9,-12 | 56 | 1",turn=0.5),
  cam(600,780,"600 | v0:5,3,26 | v0:0,12,-60 | 62 | 1","780 | v0:-6,5,24 | v0:0,12,-60 | 62 | 1",turn=0.5),
  cam(780,1000,"780 | v0:-12,2,-34 | v0:0,9,10 | 50 | 1",turn=0.5)],
 [step(0,"own")],full=())
plan('m-rear','--mission rearguard --level normal',
 [film('a',1,420)],
 [cam(1,150,"1 | b0:12,3,-34 | b0:-6,11,20 | 46 | 0.5","150 | b0:12,4,-30 | b0:-6,11,20 | 46 | 0.8"),
  cam(150,280,"150 | b0:-16,5,18 | b0:4,10,-60 | 58 | 1"),
  cam(280,460,"280 | v0:16,5,-28 | v0:0,10,14 | 54 | 1",turn=0.5)],
 [step(0,"own")],full=())
plan('m-after','--mission aftershock --level normal',
 [film('a',1,600)],
 [cam(1,220,"1 | b0:7,3,24 | b0:0,60,-400 | 50 | 0.6","220 | b0:5,3,20 | b0:0,80,-400 | 50 | 1")],
 [step(0,"own")],full=())
