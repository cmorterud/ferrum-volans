"""Builds the models and writes them as glTF for Bevy.

python export.py <out dir> [mech] [colony] [arena] [props] [stakes] [parts] [great] [blade] [trestle] [ammonite] [hermit] [thumbsplitter] [man_o_war] [fiddler] [wrecklight] [volans] [penitent] [verdict] [vigil] [cinder] [marshal] [seawall] [cloudburst] [skipjack] [marlin] [groundswell] [crosscurrent] [carapace] [moving] [shipfall] [drum] [refinery] [headlong] [forge] [tether] [drift] [cape] [keep] [gravamen] [candlemas] [bulkhead] [spaceport] [outskirts] [halyard] [umbra] [cantonment] [moorings] [hearthside] [keelrest] [bolt_ons] [light] [land] [flyers]
Colors in the vertices carry what a texture would: shading in the corners, worn plate edges and
small differences between plates. Their alpha is how much damage a plate stands before it breaks
off, halved, so 1 is never. The surface textures repeat, so they stay sharp close up.
"""

import math
import random
import sys
import time
from pathlib import Path

import bpy
from mathutils import noise as mnoise

import kit

PAINT = {kit.SLOT[s] for s in ("armor", "accent", "bone", "dark", "hull", "hull_dark", "trim", "frame", "ship", "ship_dark", "ship_trim",
                                "soot", "soot_dark", "brick", "fleet", "fleet_dark", "fleet_trim", "husk", "husk_trim",
                                "keep", "keep_dark", "keep_pale", "keep_trim",
                                "grave", "grave_dark", "grave_pale", "grave_trim",
                                "candle", "candle_dark", "candle_deck", "candle_trim",
                                "candle_box_a", "candle_box_b", "candle_box_c", "candle_box_d",
                                "rocket", "rocket_dark", "rocket_band", "site", "site_dark", "site_trim",
                                "warden", "warden_dark", "warden_band",
                                "tread", "tread_dark", "tread_pale", "tread_trim",
                                "yard", "yard_dark", "yard_pale", "yard_trim",
                                "gnomon", "gnomon_dark", "gnomon_brass",
                                "camp", "camp_dark", "camp_trim", "haul", "haul_dark", "haul_band", "shell", "shell_dark",
                                "hearth", "hearth_dark", "hearth_pale", "hearth_trim",
                                "abyss", "abyss_dark", "abyss_belly", "abyss_trim", "wreck", "rest", "rest_dark", "rest_trim", "mine", "mine_trim")}
PAINT |= {i for name, i in kit.SLOT.items() if "@" in name}
BASE = 0.62  # the brightness of a clean plate, which leaves room above it for bare edges


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def placeholders():
    """Bevy picks the real material by name."""
    return {name: bpy.data.materials.new(name) for name in kit.SLOTS}


def occlusion(parts, reach, samples):
    """How open to the sky each face corner is, with every part in its rest place."""
    out = {}
    groups = parts if isinstance(parts[0], list) else [parts]
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.samples = samples
    world = bpy.data.worlds.new("w")
    scene.world = world
    world.light_settings.distance = reach
    for group in groups:
        v, f, at = [], [], []
        for p in group:
            solid = [i for i in range(len(p.f)) if p.m[i] != kit.SLOT["decal"]]
            at.append((p, solid))
            b = len(v)
            v += p.v
            f += [tuple(b + j for j in p.f[i]) for i in solid]
        me = bpy.data.meshes.new("ao")
        me.from_pydata(v, [], f)
        me.materials.append(bpy.data.materials.new("ao"))
        me.color_attributes.new("ao", "FLOAT_COLOR", "CORNER")
        ob = bpy.data.objects.new("ao", me)
        scene.collection.objects.link(ob)
        bpy.context.view_layer.objects.active = ob
        ob.select_set(True)
        bpy.ops.object.bake(type="AO", target="VERTEX_COLORS")
        col = [0.0] * (len(me.loops) * 4)
        me.color_attributes["ao"].data.foreach_get("color", col)
        k = 0
        for p, solid in at:
            mine = {}
            for i in solid:
                n = len(p.f[i])
                mine[i] = [col[(k + j) * 4] for j in range(n)]
                k += n
            out[p.name] = mine
        bpy.data.objects.remove(ob)
        bpy.data.meshes.remove(me)
    return out


def grip(p, i):
    return p.hold[i] / 2 if p.breaks else 1.0


def paint_vertices(p, ob, ao, grain):
    """Writes the corner colors."""
    attr = ob.data.color_attributes.new("Color", "FLOAT_COLOR", "CORNER")
    out = []
    for i, f in enumerate(p.f):
        if p.m[i] == kit.SLOT["decal"]:
            out += [1.0, 1.0, 1.0, grip(p, i)] * len(f)
            continue
        shade = ao[i]
        # Corners of one face shade alike unless they are really in different light.
        t = (0.9 + 0.2 * p.t[i]) if p.breaks else (0.8 + 0.4 * p.t[i])
        for j, c in zip(f, shade):
            v = BASE * t
            if i in p.edge and p.m[i] in PAINT:
                w = mnoise.noise(p.v[j] * grain) * 0.5 + 0.5
                v = BASE * (1.0 + 0.6 * max(0.0, min(1.0, (w - 0.32) * 2.2)))
            v = min(1.0, v) * (0.16 + 0.84 * c ** 1.2)
            out += [v, v, v, grip(p, i)]
    attr.data.foreach_set("color", out)
    ob.data.color_attributes.active_color = attr


def export(parts, path, reach, samples, grain, apart=False, groups=None, mech=()):
    """`apart` parts are separate models that never touch, and do not lose plates. `groups` are parts
    that are only seen together. Parents that are not in `parts` are taken from `mech` as empty nodes."""
    t = time.time()
    for p in parts:
        p.breaks = not apart
    ao = occlusion(groups or ([[p] for p in parts] if apart else parts), reach, samples)
    mats = placeholders()
    obs = {}
    for p in parts:
        ob = p.build(mats)
        paint_vertices(p, ob, ao[p.name], grain)
        obs[p.name] = ob
    pivots = {p.name: p.pivot for p in parts}
    for p in mech:
        if p.name not in obs and any(p.name == q.parent for q in parts):
            obs[p.name] = bpy.data.objects.new(p.name, None)
            obs[p.name].location = pivots[p.name] = p.pivot
            bpy.context.scene.collection.objects.link(obs[p.name])
    for p in parts:
        ob = obs[p.name]
        ob.location = p.pivot - (pivots[p.parent] if p.parent else kit.V(0, 0, 0))
        if p.parent:
            ob.parent = obs[p.parent]
    bpy.ops.export_scene.gltf(filepath=str(path), export_format="GLB", export_yup=True, export_apply=False,
                              export_normals=True, export_texcoords=True, export_tangents=False, export_animations=False,
                              export_vertex_color="ACTIVE", export_all_vertex_colors=False,
                              export_materials="EXPORT", export_image_format="NONE")
    print(f"{path}: {len(parts)} parts, {sum(p.tris() for p in parts)} triangles, {path.stat().st_size / 1e6:.1f} MB, {time.time() - t:.0f} s")
    for p in sorted(parts, key=lambda p: -p.tris())[:6]:
        print("   ", p.name, p.tris())


if __name__ == "__main__":
    out = Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    what = sys.argv[2:] or [
        "mech", "colony", "arena", "props", "stakes", "parts", "great", "blade", "trestle", "ammonite", "hermit", "thumbsplitter", "man_o_war", "fiddler", "wrecklight", "volans", "penitent", "verdict", "vigil", "cinder", "marshal", "seawall", "cloudburst", "skipjack", "marlin", "groundswell", "crosscurrent", "carapace", "moving", "shipfall", "drum", "refinery", "forge",
        "tether", "headlong", "drift", "cape", "keep", "gravamen", "candlemas", "bulkhead", "spaceport", "outskirts", "halyard", "umbra", "cantonment", "moorings", "bolt_ons", "light", "land", "flyers",
    ]
    if "mech" in what:
        import mech
        reset()
        export(mech.build_parts(), out / "mech.glb", 1.6, 24, 1.1)
    if "colony" in what:
        import colony
        reset()
        export(colony.build_parts(), out / "colony.glb", 14.0, 16, 0.12, apart=True)
    if "arena" in what:
        import arena
        reset()
        export(arena.build_parts(), out / "arena.glb", 9.0, 12, 0.12, apart=True)
    if "props" in what:
        import props
        reset()
        export(props.build_parts(), out / "props.glb", 5.0, 16, 0.3, apart=True)
    if "stakes" in what:
        import stakes
        reset()
        export(stakes.build_parts(), out / "stakes.glb", 7.0, 16, 0.2, apart=True)
    if "parts" in what:
        import mech
        import parts
        reset()
        made = parts.build_parts()
        export(made, out / "parts.glb", 1.6, 24, 1.1, groups=parts.seen_together(made), mech=mech.build_parts())
    if "great" in what:
        import great
        import mech
        reset()
        export(great.build_parts(), out / "great.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "blade" in what:
        import blade
        import mech
        reset()
        made = blade.build_parts()
        export(made, out / "blade.glb", 1.6, 24, 1.1, groups=[[p] for p in made], mech=mech.build_parts())
    if "trestle" in what:
        import mech
        import trestle
        reset()
        export(trestle.build_parts(), out / "trestle.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "ammonite" in what:
        import ammonite
        import mech
        reset()
        export(ammonite.build_parts(), out / "ammonite.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "hermit" in what:
        import hermit
        import mech
        reset()
        export(hermit.build_parts(), out / "hermit.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "thumbsplitter" in what:
        import mech
        import thumbsplitter
        reset()
        export(thumbsplitter.build_parts(), out / "thumbsplitter.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "man_o_war" in what:
        import mech
        import man_o_war
        reset()
        export(man_o_war.build_parts(), out / "man_o_war.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "fiddler" in what:
        import mech
        import fiddler
        reset()
        export(fiddler.build_parts(), out / "fiddler.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "wrecklight" in what:
        import mech
        import wrecklight
        reset()
        export(wrecklight.build_parts(), out / "wrecklight.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "moving" in what:
        import mech
        import moving
        reset()
        made = moving.build_parts()
        export(made, out / "moving.glb", 1.6, 24, 1.1, groups=moving.seen_together(made), mech=mech.build_parts())
    if "volans" in what:
        import mech
        import volans
        reset()
        export(volans.build_parts(), out / "volans.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "penitent" in what:
        import mech
        import penitent
        reset()
        export(penitent.build_parts(), out / "penitent.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "verdict" in what:
        import mech
        import verdict
        reset()
        export(verdict.build_parts(), out / "verdict.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "vigil" in what:
        import mech
        import vigil
        reset()
        export(vigil.build_parts(), out / "vigil.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "cinder" in what:
        import cinder
        import mech
        reset()
        export(cinder.build_parts(), out / "cinder.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "marshal" in what:
        import commander
        import mech
        reset()
        export(commander.build_parts(), out / "marshal.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "marlin" in what:
        import marlin
        import mech
        reset()
        export(marlin.build_parts(), out / "marlin.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "groundswell" in what:
        import groundswell
        import mech
        reset()
        export(groundswell.build_parts(), out / "groundswell.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "seawall" in what:
        import mech
        import seawall
        reset()
        export(seawall.build_parts(), out / "seawall.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "crosscurrent" in what:
        import mech
        import crosscurrent
        reset()
        export(crosscurrent.build_parts(), out / "crosscurrent.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "carapace" in what:
        import mech
        import carapace
        reset()
        export(carapace.build_parts(), out / "carapace.glb", 1.6, 24, 1.1, mech=mech.build_parts())
    if "cloudburst" in what:
        import cloudburst
        import mech
        reset()
        made = cloudburst.build_parts()
        export(made, out / "cloudburst.glb", 1.6, 24, 1.1, groups=cloudburst.seen_together(made), mech=mech.build_parts())
    if "skipjack" in what:
        import skipjack
        import mech
        reset()
        made = skipjack.build_parts()
        export(made, out / "skipjack.glb", 1.6, 24, 1.1, groups=skipjack.seen_together(made), mech=mech.build_parts())
    if "shipfall" in what:
        import shipfall
        reset()
        export(shipfall.build_parts(), out / "shipfall.glb", 12.0, 12, 0.12, apart=True)
    if "headlong" in what:
        import headlong
        reset()
        export(headlong.build_parts(), out / "headlong.glb", 12.0, 12, 0.12, apart=True)
    if "drum" in what:
        import drum
        reset()
        export(drum.build_parts(), out / "drum.glb", 12.0, 12, 0.12, apart=True)
    if "refinery" in what:
        import refinery
        reset()
        export(refinery.build_parts(), out / "refinery.glb", 12.0, 12, 0.12, apart=True)
    if "forge" in what:
        import forge
        reset()
        export(forge.build_parts(), out / "forge.glb", 12.0, 12, 0.12, apart=True)
    if "tether" in what:
        import tether
        reset()
        export(tether.build_parts(), out / "tether.glb", 12.0, 12, 0.12, apart=True)
    if "drift" in what:
        import drift
        reset()
        export(drift.build_parts(), out / "drift.glb", 12.0, 12, 0.12, apart=True)
    if "bolt_ons" in what:
        import bolt_ons
        reset()
        made = bolt_ons.build_parts()
        export(made, out / "bolt_ons.glb", 1.2, 24, 1.1, groups=[[p] for p in made])
    if "light" in what:
        import light_mechs
        reset()
        made = light_mechs.build_parts()
        export(made, out / "light.glb", 1.6, 24, 1.1, groups=light_mechs.seen_together(made))
    if "land" in what:
        import land
        reset()
        made = land.build_parts()
        land.joints()
        export(made, out / "land.glb", 1.6, 24, 1.1, groups=land.seen_together(made))
    if "flyers" in what:
        import flyers
        reset()
        made = flyers.build_parts()
        export(made, out / "flyers.glb", 1.6, 24, 1.1, groups=flyers.seen_together(made))
    if "cape" in what:
        import cape
        reset()
        export(cape.build_parts(), out / "cape.glb", 14.0, 12, 0.12, apart=True)
    if "keep" in what:
        import keep
        reset()
        export(keep.build_parts(), out / "keep.glb", 14.0, 12, 0.12, apart=True)
    if "gravamen" in what:
        import gravamen
        reset()
        export(gravamen.build_parts(), out / "gravamen.glb", 16.0, 12, 0.08, apart=True)
    if "outskirts" in what:
        import ostinato
        import outskirts
        reset()
        export(ostinato.build_parts() + outskirts.build_parts(), out / "outskirts.glb", 14.0, 12, 0.1, apart=True)
    if "cantonment" in what:
        import cantonment
        reset()
        export(cantonment.build_parts(), out / "cantonment.glb", 14.0, 12, 0.12, apart=True)
    if "candlemas" in what:
        import candlemas
        reset()
        export(candlemas.build_parts(), out / "candlemas.glb", 18.0, 12, 0.08, apart=True)
    if "bulkhead" in what:
        import bulkhead
        reset()
        export(bulkhead.build_parts(), out / "bulkhead.glb", 14.0, 12, 0.10, apart=True)
    if "spaceport" in what:
        import spaceport
        reset()
        export(spaceport.build_parts(), out / "spaceport.glb", 14.0, 12, 0.1, apart=True)
    if "halyard" in what:
        import halyard
        reset()
        export(halyard.build_parts(), out / "halyard.glb", 16.0, 12, 0.08, apart=True)
    if "umbra" in what:
        import umbra
        reset()
        export(umbra.build_parts(), out / "umbra.glb", 24.0, 12, 0.06, apart=True)
    if "moorings" in what:
        import moorings
        reset()
        export(moorings.build_parts(), out / "moorings.glb", 14.0, 12, 0.1, apart=True)
    if "hearthside" in sys.argv[2:]:
        import hearthside
        reset()
        export(hearthside.build_parts(), out / "hearthside.glb", 12.0, 12, 0.1, apart=True)
    if "keelrest" in sys.argv[2:]:
        import keelrest
        reset()
        export(keelrest.build_parts(), out / "keelrest.glb", 12.0, 12, 0.1, apart=True)
    if "ideas" in sys.argv[2:]:
        import ideas
        reset()
        export(ideas.build_parts(), out / "ideas.glb", 14.0, 12, 0.12, apart=True)
