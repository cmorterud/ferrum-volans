# Online duels

A duel of two people at two copies of the game. Back to the [README](../README.md).

This is a prototype. It needs both copies to be the same version, and a way for one to reach the other.

## Try it alone

`scripts/online_duel.sh` builds the game and opens two windows. The first is yours. A bot flies the mech in the second, through
the same connection that another person would have. Put them next to each other, and click into yours.

```bash
scripts/online_duel.sh          # as if both were in one room
scripts/online_duel.sh 80       # as if messages took 80 ms there and back
scripts/online_duel.sh 150 20 3 # 150 ms, up to 20 ms more for some messages, and 3 of 100 get lost each way
```

Keep both windows in sight: a system may slow down a window that is covered. Clicking into the bot's window leaves your mech
standing in yours, just as Esc does. The fight goes on meanwhile.

## Play somebody

One of you hosts:

```bash
cargo run --release -- --host
```

The title says at its upper right what the other one has to type, such as:

```bash
cargo run --release -- --join 192.168.1.20
```

- In the same house that is all. macOS or Windows may ask the host whether the game may take connections.
- Over the internet the host's router has to pass UDP port 41150 on to the host's computer, and the guest types the
  host's public address. A private network such as a VPN between the two works without that. There is no server that
  brings people together.
- Each of you flies the mech that is picked under **Free play**. The host's place counts there, and the host's **Blade strikes** in
  the settings.
- Both see a count of three. The first to destroy the other three times wins, and a new match begins a few seconds later. **Main menu**
  on the page behind Esc leaves. The host then waits for somebody again, and a guest presses J at the title to come back.

| Option | |
| --- | --- |
| `--host`, `--join ADDRESS` | Who waits and who comes. The address can have a port after a colon |
| `--port PORT` | Another port than 41150, for the host |
| `--arena`, `--parry`, `--heavy` | For the host, in place of what is picked in the menu |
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

The log has a line about it every ten seconds: the ping, how much was played again, and how often the other mech was corrected.

## What it isn't yet

- Whoever changes their copy of the game can see through walls and have it aim for them. They can't change what happens: both copies
  work out the whole fight, and stop when they no longer agree.
- What is sent isn't encrypted. It holds the names and mechs of both, and what they press.
- It only knows addresses of four numbers (IPv4).
