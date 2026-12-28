import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
plan('clash2','--arena tether --ace penitent --joust --nerve --blades',
 [film('a',60,330)],
 [cam(1,134,"60 | b0:10,4,22 | b0:0,13,-10 | 42 | 0.6","134 | b0:9,3,19 | b0:0,13,-10 | 46 | 1"),
  cam(134,400,"134 | w:44,6,-12 | w:0,12,-31 | 58 | 0.8","192 | w:34,5,-16 | w:0,12,-31 | 54 | 1","262 | w:27,4,-20 | w:0,14,-31 | 50 | 1","330 | w:40,8,-10 | w:0,14,-31 | 56 | 1")],
 [step(0,"none","u1"),step(0,"none","u0",who=1),step(66,"burn","u1"),step(66,"burn","u0",who=1),step(150,"none","u1"),step(150,"none","u0",who=1)],
 [put(0,[0,0,260],66,yaw=0),put(1,[0,0,-260],66,yaw=180)])
