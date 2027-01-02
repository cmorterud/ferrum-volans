# Drawing

What a frame may cost, how a freeze comes about, and what goes wrong with materials, shaders and effects. Back to the [guide](README.md).
How to time it is in [Development](../development.md#frame-times).

The aim is 60 frames a second on a laptop, in the worst moment of a fight, with nothing that stops for longer than a blink. Look at p99 and the
slowest frame, not at the average.

## What costs time

**Pixels cost, triangles hardly do.** A frame is as dear as the number of times it paints the screen, so models for far off gain
nothing. In order of what to watch:

- **See-through layers** that fill the screen or lie over each other. `fx.rs` thins smoke and fire out once they cover the screen five times. Give
  a new effect its sprites through `Fx`, and it takes part in that. A large blast is better made of solid skins with holes in them, as in
  `fireball.rs`.
- **Lights that cast shadows.** Keep to one sun. Blasts and shots light what is around them through the few lights that are there for
  that.
- **Another pass over the whole screen.** Paint haze into the sky, or use the distance fog.
- **A ground that reads many pictures.** The ground fills half of the screen. Never lay one sheet of it under another: the card paints
  the lower one too, and nobody sees it. Without that, and with coarser ground far off, a frame in Hearthside got a tenth shorter.
- **Triangles thinner than a dot of the screen**, on ground that is seen from the side. Each is painted as if it were four dots wide.
- **`discard` and alpha masks on large surfaces.** They keep a card from skipping what is hidden, on Apple's above all. Where a shader has to, it is in
  `@if(MAY_DISCARD)`, so that it is only there for what needs it.

What is cheap: anything still that shares a material, once it is joined into few meshes. Anything that moves by a formula, when
its shader moves it: snow, sparks and traffic are one mesh each. Anything painted on the sky.

An arena costs no more than the colony, in the five moments of `--profile`. A mech has about 60 moving pieces. One sky for each arena,
and no reflection probes: `plain_sky.rs` counts on it.

On the processor's side, a mesh that is made anew in every frame needs a `KeepsRoom` of the same layout beside it, or
Bevy throws a buffer of several megabytes away each time.

## Freezes

**A graphics card needs a step prepared for every kind of paint on every kind of shape, and that is only asked for when such a thing is first
drawn.** In the middle of a fight that is a freeze, or a thing that shows up late.

- While a place loads, `rehearse.rs` draws one of everything, too small to see. A new `MaterialPlugin::<X>` needs `all::<X>` there.
  A test says so.
- What isn't there yet when the arena is put up, such as scraps or a second paint for something, needs `rehearse::once`.
- The log names whatever still comes late: `prepared in the middle of a game`. Look for that line after a scripted run of what is new:

```bash
cargo run --release -- --arena forge --no-window 480x270 --autotest 15 --every 15 --only-shots --shots out 2>&1 | grep "middle of a game"
```

`screenshot-to-screen` is always among them. That is the taking of the pictures.

The other kind of freeze is work of our own:

- Putting a mech together takes too long for one frame. `needed` in `art.rs` lists every mech that a fight may still bring, and
  `Workshop::foresee` works them out as it begins. Whatever brings or changes a mech in a fight has to be in that list.
- What takes long to work out for a place goes through `Workshop::later`, on another thread. The flight there has to stay smooth.
- What is made ready must stay in use. Something hidden and never drawn isn't ready.

A freeze in a measurement is only real if it comes back at the same tick. Rented and shared machines stop now and then by themselves.

## Materials

- Reuse those in `surfaces.rs`. A new one costs a shader, a rehearsal and a look on three systems.
- The model files only have names. What a name looks like is decided in the code. Pieces that differ only in flat paint are joined.
- The surfaces of mechs and scenery are "bindless": all materials of a kind are in one table. They take pictures and numbers, but no
  storage buffers. Not every card has the same room for such tables, so try a new one on Windows too, with the
  [builds](../development.md#builds-for-somebody-else).
- Two places can share one file of models and mean different paints by the same names. `places::paint` goes by which pictures are loaded, and
  the order of its questions matters.
- See-through meshes that vanish one at a time want `NoAutomaticBatching`, or the wrong one goes.
- A mesh made with `RenderAssetUsages::RENDER_WORLD` alone can't be read any more once it has been handed over.

## Shaders

- They are WESL. **A mistake in one doesn't stop the game.** What it paints is black or missing, and the log says `failed to process shader`. `from`
  is a reserved word there.
- A picture out of a bindless table is read right where it is taken from the table, as `dot_at` in `mantle.wesl` does. Handed on to a function
  it crashed NVIDIA's driver while the game loaded, in every arena. Nothing on a machine without such a card shows that, so after a change to
  paint that all mechs share, run "GPU profile" before it is merged.
- `pow` of a number a hair below 0 is not a number, and one such pixel spreads through the glow over the whole picture. Take `max(x, 0.0)`.
- Noise made of `fract(sin(x))` looks different on every card. Take the ones that are there, which read a picture or use only
  products.
- What only adds light gives out an alpha of 0. One that covers what is behind it stays below 1 if anything is to be seen through it.

## Effects

- Smoke, fire and sparks fade out close to the ground, at y = 0, so that no hard edge shows. Where there is no ground there, or a lower
  one, they would vanish: `Fx::bottomless`.
- What falls or drifts asks whether the place is weightless.
- Marks on ice need the shape of the ice (`ice::Face`), since what is drawn isn't the block that the simulation has.
- A tick has events, and a frame may have none, one or several ticks. Take them from `Happened`, never from `World::events` in a frame.
- Light that flares for a single frame looks like a fault. Let it go over a few.

## How a mech moves

The simulation says where a mech is and what it does. How that looks is worked out here, in steps of 1/60 s:

1. `Act::read` in `mech-app/src/art.rs` turns the state of a mech into weights from 0 to 1, a `Drive`: how much it skates, brakes, lands.
2. `Mech::want` in `mech-art/src/mech.rs` mixes the stances by those weights. A stance is a table of angles, such as `SKATE` or `LAND`.
3. Every joint is a spring toward that (`Mech::step`). Heavy parts answer slowly and go a little too far, which is most of the weight.
4. Two legs go through `mech-art/src/two.rs`: feet stay where they are put down until they take a step, the hips turn to where it
   slides, and the body hangs back from every push. Four legs have `four.rs`. The arm with the blade follows `blade.rs`.

So a stance doesn't have to have its feet at the same height or in the right place. `heft`, `hip_turn`, `footing` and `blade_body` in
[F2](../development.md#tune-it) turn those down or off, to compare.

## Cameras

- The picture is drawn to an image, which may be smaller than the window, and a second camera lays it under the readouts. So
  leave `resolution::Backdrop` alone, and ask for the camera with `ChaseCamera`, not for any `Camera3d`: the flight to a place has one too.
- Nothing may stand between a camera and what it shows. `clear_view` in `camera.rs` finds out.

## Other systems

- `vendor/bevy_render` is Bevy's own with a few changes for macOS and Windows. [Why, and what to do when Bevy is updated](../../vendor/README.md).
- Whatever touches threads, the window or how the card is spoken to needs a real start in a window on a Mac. None of the checks opens one.
  The "Builds" workflow does.
