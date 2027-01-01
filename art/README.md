# Art

The mech, the colony and the look of the fight. Everything here is original and made by script,
except the pictures of Earth.

- `blender/` builds the models and draws the textures.
- `../crates/mech-assets` holds the results, models and pictures.
- `../crates/mech-art` draws them: places, damage, effects and poses. The game uses it. Materials with shaders of their own are in `../crates/mech-paints`.
- `viewer/` shows them outside a fight, for judging the look.

## See it

    cargo run --release -p art-viewer

| Key | Shows |
| --- | --- |
| 1 to 5 | standing, hovering, boosting, charging, full barrage |
| Space | the charged launch, start to finish |
| [ and ] | less and more battle damage |

Drag to look round. The frame rate and the slowest 1% of frames are in the corner.

It can also draw without a window, which works on a machine with no graphics card, slowly:

    cargo run --release -p art-viewer -- shot hero hero.png
    cargo run --release -p art-viewer -- clip frames/
    cargo run --release -p art-viewer -- range pictures/

`range` fires every weapon at a mech, a wall and the deck and saves pictures of the hits and of the
scars they leave. Add a scene's name, such as `deck` or `rotary`, for only that one.
`ice` and `ice-wall` are only drawn by name, because they are in another place.

Shots of the wrecked ship: shipfall, shipfall-start, shipfall-through, shipfall-over. Shots of the city in the drum: drum, drum-street, drum-hole, drum-below. Of the glacier: glacier-start, glacier-edge, glacier-below, glacier-over. Shots of the mech: hero, back, boost, charge, barrage, vista, wear, duel, great, great-left, great-above, great-behind, great-carried, launch1, launch2, launch3, land.
Rows of mechs in different paint or with different marks: patterns, finishes, weathers, parts, marks, wins. The name of a pattern shows only that one, from closer.
What can be bolted on, and cloaks: extras, extras-1 to extras-4 for one alone, cloaks, burning. On other parts: fit-heads, fit-torsos, fit-arms, fit-legs, fit-engines. With `-back` at the end they are seen from behind. `-cloak`, `-half` and `-tails` behind a shot of the mech hang a cloak on it, such as `boost-cloak`.
Shots of places that are only ideas so far: tether, forge, cloud. Their shapes aren't kept here, so build them first, in `blender`:

    python export.py ../viewer/assets ideas

## Change it

Colors are in `crates/mech-art/src/surfaces.rs`. The three paints that a mech is recognized by are at the top,
and changing them needs no Blender.

Shapes are in `blender/mech.py`, `blender/colony.py`, `blender/arena.py`, `blender/props.py`, `blender/parts.py` (with `arsenal.py`, `plumbline.py` and `portcullis.py`), `blender/great.py`, `blender/blade.py`, `blender/trestle.py`, `blender/ammonite.py`, `blender/hermit.py`, `blender/thumbsplitter.py`, `blender/man_o_war.py`, `blender/fiddler.py`, `blender/wrecklight.py`, `blender/volans.py`, `blender/penitent.py`, `blender/verdict.py`, `blender/vigil.py`, `blender/cinder.py` and `blender/commander.py` (for Marshal: Python has a module of that name already) (with `plates.py`), `blender/seawall.py` (with `cannons.py`, the ends of the ready-made mechs' guns), `blender/cloudburst.py`, `blender/skipjack.py`, `blender/marlin.py`, `blender/groundswell.py`, `blender/crosscurrent.py`, `blender/carapace.py`, `blender/moving.py` (the parts that move, whose motion is in `crates/mech-art/src/moving.rs`), `blender/bolt_ons.py`, `blender/light_mechs.py` and `blender/land.py` (the many small ones of a battle, whose motion is in `crates/mech-app/src/light.rs`), `blender/flyers.py` (those that fly, whose motion is in `crates/mech-app/src/light/flyers.rs`, built from the few plates in `blender/plain.py`), `blender/shipfall.py`, `blender/drum.py`, `blender/refinery.py`, `blender/forge.py`, `blender/tether.py`, `blender/headlong.py`, `blender/drift.py`, `blender/cape.py` (with `keep.py`), `blender/gravamen.py`, `blender/candlemas.py`, `blender/bulkhead.py`, `blender/spaceport.py`, `blender/outskirts.py` (with `ostinato.py`, the fortress that walks) and `blender/halyard.py`, `blender/umbra.py` and `blender/hearthside.py`. Blender itself comes as a Python package
(Python 3.13, `pip install bpy numpy pillow`), so nothing else has to be installed:

    cd blender
    python export.py ../../crates/mech-assets/assets/models mech colony arena props parts great blade trestle ammonite hermit thumbsplitter man_o_war fiddler wrecklight volans penitent verdict vigil cinder marshal seawall cloudburst skipjack marlin groundswell crosscurrent carapace shipfall drum refinery forge tether headlong drift cape keep gravamen candlemas bulkhead spaceport outskirts halyard umbra hearthside bolt_ons light land flyers
    python textures.py ../../crates/mech-assets/assets/textures
    python marks.py ../../crates/mech-assets/assets/textures
    python place_textures.py ../../crates/mech-assets/assets/textures
    python drum_textures.py ../../crates/mech-assets/assets/textures
    python cloud_textures.py ../../crates/mech-assets/assets/textures   # also needs scipy
    python drift_textures.py ../../crates/mech-assets/assets/textures   # and so does this
    python dusk.py ../../crates/mech-assets/assets/textures
    python frozen_sea.py ../../crates/mech-assets/assets/textures
    python storm.py ../../crates/mech-assets/assets/textures
    python gravamen_textures.py ../../crates/mech-assets/assets/textures   # also needs scipy
    python candlemas_textures.py ../../crates/mech-assets/assets/textures   # also needs scipy
    python dawn.py ../../crates/mech-assets/assets/textures
    python halyard_textures.py ../../crates/mech-assets/assets/textures   # also needs scipy

The arenas' blocks are read from `crates/mech-sim/src/arena.rs` and `crates/mech-sim/src/places`, and a test fails
when one of them has no model yet. Ice has none: `crates/mech-art/src/ice.rs` breaks it into shape when the
game starts, and so new blocks of ice need no Blender. The glacier is all made that way, with the help of
`crates/mech-art/src/glacier.rs`: its ground, thin ice, icicles and mountains.

A signature mech, such as Ammonite, has its pieces in a file of its own. It is named in `APART` in
`crates/mech-art/src/kit.rs` with the items in it, and loaded beside the game the first time somebody wears one of those.
`cargo run --release -p art-viewer -- shot ammonite out.png` draws it.

The model files are large, so commit them only when a shape has really changed.

## How it fits together

- 1 unit is 1 meter, y is up and the mech faces -z with its origin between the feet. It is 17 m tall.
- The model files hold only material names. `surfaces.rs` decides what each one looks like.
- Color on the points holds shading in the corners, worn edges and tint. Its alpha is half the damage
  that a plate can take before it breaks off; 1 means never.
- The mech is 60 rigid parts. Poses are in `crates/mech-art/src/mech.rs`; every joint is a spring, and the heavy
  parts have slower ones, which is what makes it look heavy.
- What is bolted on is fixed to whatever it touches first (`extras.rs`), so it needs no changes for new parts, but look at
  it on them. Pieces that don't swing are merged into the part that they sit on and cost no draw of their own.
- A cloak (`cloak.rs`) is a net of points with a pull between neighbors, moved once a frame, and drawn as one mesh.
  What burnt away is left out by its shader, `cloth.wesl`.
- Every flame, missile trail, spark and puff of smoke is drawn in one go from one list (`fx.rs`).

## Pictures of Earth

`earth_day.jpg` and `earth_clouds.jpg` are made from Blue Marble images by NASA Earth Observatory.
They were taken from archive.org (VE-IMG-7107 and VE-IMG-2432). To rebuild them, give both to `textures.py`
after the output folder.
