# Settings

What the picture costs, and what to do if the game crashes. Back to the [README](../README.md).

## Graphics

**Graphics** in the settings is one choice for how much the picture costs, and sets the four lines under it:

| | Sharpness | Shadows | Edges | Extra light |
| --- | --- | --- | --- | --- |
| **Low** | coarse, up to 1280x720 | simple | quick | off |
| **Medium** | fastest, up to 1600x900 | good | smooth | on |
| **High** | balanced, up to 1920x1200 | full | smooth | on |
| **Best** | every pixel of the screen | finest | smooth | on |

The first time, it goes by your graphics card: Low for one that is a part of the processor, but High for a Mac or a card of its own.
Change any of the four and it says `Your own mix`. Extra light is the light of blasts and shots on what is around them, rays of
light, and the smear of speed. No choice shows less of the fight. On all but every pixel, the picture also gets smaller for a moment while
the card can't keep up.

`cargo run --release -- --graphics low` starts with one of them, whatever is saved.

## If it crashes

The game leaves a report in `crashes/`, a text file named after its day: what went wrong, the version, the processor's kind and the
graphics card, what was being played, and the last 250 lines of the log. Nothing is ever sent. The names of the user and the
computer are taken out, in the paths of files too. If the program is gone from one moment to the next, as when a driver
crashes, the next start writes the report from `logs/last-run.log`. Neither folder is in the repository.

`cargo run --release -- --crash 10` crashes after ten seconds, to see one. The code is in `crates/mech-app/src/report.rs`.
