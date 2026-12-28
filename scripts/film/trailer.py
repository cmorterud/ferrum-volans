# What trailer.sh films and in which order cut.py joins it: S(plan, film, first tick, frames). A bar of the music is 100 frames,
# a beat 25. Ticks are of a scripted run, so a change to the simulation can move what they show: look at the scene again.
import os,re,sys
PLANS=os.path.join(os.path.dirname(os.path.abspath(__file__)),'plans')
WORK=os.environ.get('TRAILER_WORK','target/trailer'); FILM=WORK+'/film'; music=WORK+'/music/trailer-music.wav'
def S(plan,film,tick,frames,**k):
    t=open(f'{PLANS}/{plan}.toml').read()
    m=re.search(rf'name="{film}", from=(\d+)',t)
    return dict(clip=f'{plan}/{film}',at=tick-int(m[1]),frames=frames,plan=plan,**k)
fx_gain=.8; crf=20
shots=[
# 0: the dead fleet, then eight who have not stopped
S('open','a',2,300,fi=60),
S('g-volans','a',100,100),
S('g-hush','a',10,50),S('g-odile','a',66,50),S('g-merrin','a',110,50),S('g-anneke','a',88,50),
S('g-patience','a',60,50),S('g-penitent','a',84,50),S('g-marrow','a',112,75),
# 775: the lift, the engines
S('f-rearguard','c',9300,125),
S('launch','a',21,88,tail=3),
S('launch','a',109,12,gain=0),
# 1000: go
S('launch','a',121,50),
S('m-land','a',430,75),S('m-land','a',790,75),S('m-peri','a',170,50),S('f-breakaway','a',290,50),
# 1300: the enemy, then the seven
S('foes1','a',50,75),S('foes2','a',125,75),
S('seawall3','a',36,75),S('seawall3','a',126,100),
S('groundswell2','a',114,75),S('groundswell2','b',197,125),
S('carapace2','a',84,100),S('carapace2','a',225,100),
S('skipjack3','a',40,75),S('skipjack5','a',480,75),S('skipjack5','a',735,50),
S('cloudburst3','a',50,75),S('cloudburst3','a',132,125),
S('crosscurrent3','a',64,75),S('crosscurrent3','a',169,100),
S('marlin3','a',106,150),
# 2750: everything is larger than you
S('m-rear','a',157,75),S('m-after','a',233,75),S('f-blowout','a',712,75),S('f-aftershock','b',3325,50),
S('f-liftoff','a',1930,50),S('f-liftoff','c',3212,50),S('f-flashover','a',172,50),S('f-flashover','b',890,50),
S('f-rearguard','b',6372,50),S('f-perigee','b',760,50),S('f-breakaway','b',3600,50),S('f-freefall','a',440,62),
S('clash2','a',60,75),S('clash2','a',180,76,tail=3),S('clash2','a',256,12,gain=0),
# 3600: they give way
S('clash2','a',268,25),
S('f-landfall','a',5713,125),S('f-landfall','a',5965,75),
S('f-aftershock','d',8290,125),
S('f-umbra','c',9211,50),S('f-umbra','c',9492,50),
S('f-perigee','c',6110,100),
S('f-freefall','c',7188,50),
# 4200: last light. The last pass meets at tick 4380, on the third hit
S('f-last-light','b',2475,100),
S('f-last-light','c',2830,50),S('f-last-light','d',3170,50),S('f-last-light','d',3330,50),S('f-last-light','e',3660,50),
S('f-last-light','f',3950,108),
S('f-last-light','g',4188,180,tail=3),S('f-last-light','g',4368,12,gain=0),
S('f-last-light','g',4380,600,fo=60),
]
pos=[];t=0
for s in shots: pos.append(t); t+=s['frames']
total=t
assert {1000,3600,4800}<=set(pos) and t==5400,(pos,t)
def start(plan,n=0): return [p for p,s in zip(pos,shots) if s['plan']==plan][n]
def low(text,a,b,**k): return dict(lines=[(text,'SairaCondensed-Medium',66,5,.5,.80,'m')],**{'from':a,'to':b},fi=12,fo=14,**k)
cards=[low('The war ended nine days ago.',90,235), low('Eight pilots have not stopped.',start('g-volans')+20,start('g-volans')+190),
 low('You are the last one with permission.',start('f-rearguard')+8,start('f-rearguard')+118), low('Use it well.',start('launch')+20,start('launch')+80)]
for n,p in (('SEAWALL','seawall3'),('GROUNDSWELL','groundswell2'),('CARAPACE','carapace2'),('SKIPJACK','skipjack3'),('CLOUDBURST','cloudburst3'),('CROSSCURRENT','crosscurrent3'),('MARLIN','marlin3')):
    cards.append(dict(lines=[(n,'SairaStencilOne-Regular',60,6,.06,.87,'l')],**{'from':start(p)+3,'to':start(p)+72},fi=5,fo=10))
E=pos[-1]
cards.append(dict(lines=[('FERRUM VOLANS','SairaStencilOne-Regular',180,14,.5,.77,'m')],**{'from':E+60,'to':E+590},fi=30,fo=55,shade=150))
if __name__=='__main__' and sys.argv[1:]==['plans']:
    print(*dict.fromkeys(s['plan'] for s in shots))
elif __name__=='__main__':
    for p,s in zip(pos,shots): print(p,s['clip'],s['at'],s['frames'])
    print(total)
