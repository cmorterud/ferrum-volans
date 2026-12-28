import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
plan('clash','--arena tether --ace penitent --joust --nerve --blades',
 [film('a',60,330)],
 [cam(1,134,"60 | b0:10,4,22 | b0:0,13,-10 | 42 | 0.6","134 | b0:9,3,19 | b0:0,13,-10 | 46 | 1"),
  cam(134,400,"134 | w:46,6,16 | w:0,12,0 | 56 | 0.8","200 | w:34,5,12 | w:0,13,0 | 48 | 1","330 | w:28,5,10 | w:0,14,0 | 46 | 1")],
 [step(0,"none","u1"),step(0,"none","u0",who=1),step(66,"burn","u1"),step(66,"burn","u0",who=1),step(150,"none","u1"),step(150,"none","u0",who=1)],
 [put(0,[0,0,260],66,yaw=0),put(1,[0,0,-260],66,yaw=180)])
plan('launch','--arena colony --rival juggernaut',
 [film('a',20,240)],
 [cam(1,96,"20 | b0:8,5,17 | b0:1,12,0 | 36 | 0.4","96 | b0:6,4,14 | b0:0,12,0 | 38 | 1"),
  cam(96,300,"96 | w:-13,4,150 | p0:0,11,0 | 50 | 1",turn=0.3)],
 [step(0,"none","0,0"),step(36,"burn","0,0"),step(120,"none","0,0")],
 [put(0,[0,0,330],36,yaw=0),put(1,[400,0,-940],400)])
plan('open','--mission umbra --level normal',
 [film('a',1,330)],
 [cam(1,400,"1 | w:150,960,4260 | w:-200,900,0 | 44 | 0","330 | w:90,930,4080 | w:-160,900,0 | 40 | 0",linear=True)],
 [step(0,"none","0,0")])
