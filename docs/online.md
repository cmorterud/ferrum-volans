# Online

Two people at two copies of the game, in a duel or side by side in a battle. Back to the [README](../README.md).

One of you **hosts** and the other **joins**. You need the same build of the game on both computers, and a way from one to the other.

## Play a friend

1. **Get the same build.** Both of you open **Online** in the menu. It says there which build each has, such as "the build of 30 December 2026
   (1a27f5d)". A Mac and a Windows PC can play each other.
2. **Make a way between you**, once:
   - *In the same house* there is one already.
   - *Over the internet* the easiest is [Tailscale](https://tailscale.com), a private network that is free for the two of you. Both
     install it and sign in. Then the host [shares their computer](https://tailscale.com/docs/features/sharing): on Tailscale's page **Machines**, the
     menu next to it, **Share**, **Copy share link**. The friend opens that link and accepts.
   - *Without Tailscale* the host's router has to pass UDP port 41150 on to the host's computer, and the friend types the host's
     public address.
3. **The host** picks **Host**, then **Copy address**, and sends that to the friend. With Tailscale on, the first of the addresses is the one from there.
4. **The friend** picks **Join**, pastes the address and presses Enter.
5. The fight begins by itself once both are there. If the host is in another window by then, it waits until they click into the game.

**Your name**, **Mech**, **Fight** and **Place** are on the same page. Each brings their own mech. The fight and the place are the host's.

Both see a count of three. In a duel the first to destroy the other three times wins, and a new match begins a few seconds later. **Main
menu** on the page behind Esc leaves. The host then waits again, and the friend is on the page to join, where one press leads back.

### When it doesn't work

| It says | What to do |
| --- | --- |
| **Other version** | Both read who has the older build. That one has to get the newer |
| **No game waits on it** | The address is right. The host has to pick **Host** first. The other copy keeps trying |
| **No answer so far** | Look at the address once more. Is Tailscale on, on both sides? Does a firewall ask or block? |
| **This computer has no way there** | The two of you aren't in the same network. On a Mac also look at System Settings, Privacy & Security, Local Network: the game has to be allowed |
| **Something waits there already** | The game is open twice on this computer |

If Windows or macOS asks whether the game may take connections, or find devices on your local network, allow it. If the friend is on Windows, it is
easier if the one on the Mac hosts, as Windows blocks more of what comes in.

A computer that was shared may have another address on the friend's side. If the one that the game shows doesn't answer, take the one
that the friend's own Tailscale shows for it.

## A battle together

With **Battle together** under **Fight**, the two of you are on the same side of a [battle](battles.md), against an army that only bots fly.

- There are three full mechs and fifteen light ones on each side. Your friend has the place of one of the bots next to you, and their
  name stands over their mark. The bots on the other side fly ready-made mechs and the mixed army.
- **Easy, normal and hard** are on the same page, for the host to pick. They set how well the bots play and how many of them turn to you.
- Each of you is aimed at [as if you were the only one there](battles.md#a-battle): it goes by how deep among the enemy you are yourself. Flying close to
  your friend doesn't bring their enemies down on you.
- What isn't aimed at either of you goes to the others on your side, and so they fall more often. Your side can lose 12 of 100 more for
  that.
- There are [relays to take and siege guns](battles.md#relays-and-siege-guns) to break and to guard, unless the host has turned **Goals** off under **More options** in **Free play**.
  Both of you count at a relay, so one can hold what the other has just taken, or both can go for a gun at once.
- You win or lose together. The next battle begins eight seconds after that, with other bots, until one of you leaves.
- It can be fought wherever battles can. No rival turns up in it, and it can't be watched again.

## Try it alone

`scripts/online_duel.sh` builds the game and opens two windows. The first is yours. A bot flies the mech in the second, through
the same connection that another person would have. Put them next to each other, and click into yours.

```bash
scripts/online_duel.sh          # as if both were in one room
scripts/online_duel.sh 80       # as if messages took 80 ms there and back
scripts/online_duel.sh 150 20 3 # 150 ms, up to 20 ms more for some messages, and 3 of 100 get lost each way
scripts/online_duel.sh battle 80 # a battle side by side with the bot's window
```

Keep both windows in sight: a system may slow down a window that is covered. Clicking into the bot's window leaves your mech
standing in yours, just as Esc does. The fight goes on meanwhile.

## On the command line

`--host` and `--join ADDRESS` open the game on the page that waits or looks for the other one.

| Option | |
| --- | --- |
| `--host`, `--join ADDRESS` | Who waits and who comes. The address can have a port after a colon |
| `--port PORT` | Another port than 41150, for the host |
| `--arena` | For the host, in place of what is picked in the menu |
| `--battle`, `--battle-of 4x30` | With `--host`, a battle together, and how many full and light mechs each side has. Up to 6x60 |
| `--level LEVEL` | How hard that battle is |
| `--mech DESIGN`, `--name NAME` | What you fly, and what the other one reads |
| `--delay TICKS` | How many sixtieths of a second later than you press them your keys count. 2, unless you say otherwise. More of it means fewer corrections on a long way |
| `--flown` | A bot flies this copy's mech, as well as `--level` says |
| `--lag MS`, `--jitter MS`, `--loss PERCENT` | Makes the connection worse than it is, for trying it out. One of the two is enough |
| `--window WIDTHxHEIGHT` | How large the window is at the start |

## What is different

- **Nobody can stop time.** Esc shows the menu, and your mech stands there meanwhile.
- **[Commit](fighting.md#commit) doesn't slow time down.** You still see the line and what each weapon would do, but the fight goes on at full
  speed, you have 1.6 seconds, and your mech hangs there with nobody at the controls until you fire. It takes the other pilot to go
  on as they are, so they can still spoil it. Finishing cuts aren't slowed down either.
- Near misses, grabs, head-on clashes, lost arms and breaking the place are on for both, whatever your own settings say.

## How long the way may be

The two copies send each other nothing but what is pressed. Each goes on without waiting, and takes it that the other pilot keeps
doing what they last did. When it turns out otherwise it goes back and plays the last moments again, and the other mech is somewhere
else than it was shown. This is how far off that is, between two bots, with 2 of 100 messages lost
(`cargo run --release -p mech-net --example lines`):

| There and back | Off by, 95 of 100 times less than | 99 of 100 times less than | Corrections over 1 m, a minute |
| ---: | ---: | ---: | ---: |
| up to 30 ms | 0 | 0 | 0 |
| 60 ms | 0.0 m | 0.1 m | 7 |
| 100 ms | 0.1 m | 0.6 m | 15 |
| 150 ms | 0.4 m | 2.9 m | 40 |
| 200 ms | 1.2 m | 7.6 m | 66 |
| 250 ms | 2.8 m | 11.8 m | 95 |
| 300 ms | 5.9 m | 17.4 m | 116 |

A mech is about 18 m tall. Up to 100 ms there should be hardly anything to see, up to 150 ms the other mech twitches now and then, and
from 200 ms on it jumps about once a second. Nobody ever waited for the other below 300 ms. How that feels, only people can say.

In a battle of three full mechs and fifteen light ones a side it is much the same for your friend's mech
(`cargo run --release -p mech-net --example battle_lines`):

| There and back | Off by, 95 of 100 times less than | 99 of 100 times less than | Corrections over 1 m, a minute |
| ---: | ---: | ---: | ---: |
| up to 30 ms | 0 | 0 | 0 |
| 60 ms | 0.0 m | 0.1 m | 9 |
| 100 ms | 0.1 m | 2.1 m | 19 |
| 150 ms | 0.5 m | 4.2 m | 44 |
| 200 ms | 1.6 m | 10.5 m | 68 |
| 250 ms | 3.4 m | 12.8 m | 99 |
| 300 ms | 6.4 m | 18.6 m | 122 |

It matters less there, as nobody shoots at their friend. The bots are worked out from the same keys on both sides, so they are hardly ever
corrected: the full ones less than twice a minute each, and the light ones never in those runs.

Playing a moment again costs more in a battle, as everybody in it has to be worked out again. On a processor in the cloud a frame spent
1.3 ms on all of the fight in 99 of 100 cases at 100 ms, and 2.6 ms at 200 ms. The worst there can be, going back a whole quarter of a second, took
a little over 7 ms, and 12 ms with the glacier's weather. Battles much larger than the usual one can stutter on a long way.

The log has a line about it every ten seconds: the ping, how much was played again, and how often the other mech was corrected.

## What it isn't yet

- There is no server that brings people together. One of you has to know where the other one is.
- Nobody has tried it between two computers yet, only between two copies on one.
- Whoever changes their copy of the game can see through walls and have it aim for them. They can't change what happens: both copies
  work out the whole fight, and stop when they no longer agree.
- What is sent isn't encrypted. It holds the names and mechs of both, and what they press.
- It only knows addresses of four numbers (IPv4).
