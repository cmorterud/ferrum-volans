# Art

The mech, the colony and the look of the fight. Everything here is original and made by script,
except the pictures of Earth.

- `blender/` builds the models and draws the textures.
- `viewer/` shows them in Bevy, with the materials, damage, effects and poses.

## See it

    cd viewer
    cargo run --release

| Key | Shows |
| --- | --- |
| 1 to 5 | standing, hovering, boosting, charging, full barrage |
| Space | the charged launch, start to finish |
| [ and ] | less and more battle damage |

Drag to look round. The frame rate and the slowest 1% of frames are in the corner.

It can also draw without a window, which works on a machine with no graphics card, slowly:

    cargo run --release -- shot hero hero.png
    cargo run --release -- clip frames/

Shots: hero, back, boost, charge, barrage, vista, wear, duel, launch1, launch2, launch3, land.

## Change it

Colors are in `viewer/src/surfaces.rs`. The three paints that a mech is recognized by are at the top,
and changing them needs no Blender.

Shapes are in `blender/mech.py` and `blender/colony.py`. Blender itself comes as a Python package
(Python 3.13, `pip install bpy numpy pillow`), so nothing else has to be installed:

    cd blender
    python export.py ../viewer/assets/models mech colony
    python textures.py ../viewer/assets/textures

The model files are large, so commit them only when a shape has really changed.

## How it fits together

- 1 unit is 1 meter, y is up and the mech faces -z with its origin between the feet. It is 17 m tall.
- The model files hold only material names. `surfaces.rs` decides what each one looks like.
- Color on the points holds shading in the corners, worn edges and tint. Its alpha is half the damage
  that a plate can take before it breaks off; 1 means never.
- The mech is 60 rigid parts. Poses are in `viewer/src/mech.rs`; every joint is a spring, and the heavy
  parts have slower ones, which is what makes it look heavy.
- Every flame, missile trail, spark and puff of smoke is drawn in one go from one list (`fx.rs`).

## Pictures of Earth

`earth_day.jpg` and `earth_clouds.jpg` are made from Blue Marble images by NASA Earth Observatory.
They were taken from archive.org (VE-IMG-7107 and VE-IMG-2432). To rebuild them, give both to `textures.py`
after the output folder.
