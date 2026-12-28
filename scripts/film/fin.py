import sys; sys.path.insert(0,'/tmp/reel')
from gen import *
def game(name,args,*films):
    s=[l for l in open(P+f'scout-{name}.toml') if not l.startswith(('film','every'))]
    assert s[0].startswith('#args')
    row=", ".join(f'{{ name="{n}", from={a}, to={b} }}' for n,a,b in films)
    open(P+f'f-{name}.toml','w').write("".join(s)+f"film = [ {row} ]\n")
game('umbra','',('a',430,700),('b',8120,8430),('c',9190,9720))
game('last-light','',('a',140,330),('b',2380,2640),('c',2690,2920),('d',3120,3400),('e',3650,3740),('f',3930,4060),('g',4140,5400))
game('landfall','',('a',5560,6060))
game('rearguard','',('a',2300,2560),('b',6260,6500),('c',9230,9600))
game('perigee','',('a',1,220),('b',690,910),('c',5540,6330))
game('liftoff','',('a',1850,2080),('b',2840,3130),('c',3210,3300),('d',4830,5080),('e',6000,6240),('f',7880,8200))
game('aftershock','',('a',1300,1560),('b',3240,3460),('c',3900,4200),('d',8190,8760))
game('breakaway','',('a',250,460),('b',3580,3720),('c',4560,4900))
game('flashover','',('a',100,350),('b',860,1120),('c',3130,3300),('d',3500,4080))
game('blowout','',('a',680,960))
game('freefall','',('a',300,620),('b',2380,2560),('c',6880,7300))
for a,(f,t) in dict(marrow=(70,215),odile=(55,160),hush=(1,110),anneke=(80,160),merrin=(70,190),patience=(1,165),volans=(90,215),penitent=(50,190)).items():
    s=[l for l in open(P+f'ace-{a}.toml') if not l.startswith(('film','every'))]
    open(P+f'g-{a}.toml','w').write("".join(s)+f'film = [ {{ name="a", from={f}, to={t} }} ]\n')
