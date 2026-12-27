"""Models the hardware on the screens (keys, knobs, arm, plates) and renders it
with real light, so that nothing has to be faked with gradients.

    python tools/render_parts.py LIGHT.hdr WALNUT.jpg [part ...]

LIGHT and WALNUT are CC0 files from Poly Haven (docs/CREDITS.md). Pictures go
to crates/corvio-app/assets/parts in neutral grey; the app colours them by
theme. All of it takes about 5 minutes. Set BLENDER if it is not found.
"""
import math
import os
import sys

try:
    import bpy
    LIGHT, WALNUT, OUT, *ONLY = sys.argv[sys.argv.index("--") + 1:]
except ImportError:
    bpy = None
TAU = math.tau


def scene(wide, tall, span, tilt=0.0, samples=96, up=0.0):
    """An empty scene seen from above. `span` is how much fits along the longer side."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    s.cycles.samples = samples
    s.cycles.use_denoising = True
    s.render.film_transparent = True
    s.render.resolution_x, s.render.resolution_y = wide, tall
    s.view_settings.view_transform = "Standard"
    s.render.image_settings.color_mode = "RGBA"
    s.render.threads_mode, s.render.threads = "FIXED", 6
    cam = bpy.data.cameras.new("cam")
    cam.type = "ORTHO"
    cam.ortho_scale = span
    o = bpy.data.objects.new("cam", cam)
    a = math.radians(tilt)
    o.location = (0, -20 * math.sin(a) + up, 20 * math.cos(a))
    o.rotation_euler = (a, 0, 0)
    s.collection.objects.link(o)
    s.camera = o
    w = bpy.data.worlds.new("w")
    s.world = w
    w.use_nodes = True
    n, l = w.node_tree.nodes, w.node_tree.links
    env = n.new("ShaderNodeTexEnvironment")
    env.image = bpy.data.images.load(LIGHT)
    turn = n.new("ShaderNodeMapping")
    turn.inputs["Rotation"].default_value = (0, 0, math.radians(20))
    at = n.new("ShaderNodeTexCoord")
    l.new(at.outputs["Generated"], turn.inputs["Vector"])
    l.new(turn.outputs["Vector"], env.inputs["Vector"])
    l.new(env.outputs["Color"], n["Background"].inputs["Color"])
    n["Background"].inputs["Strength"].default_value = 0.55
    # A long soft lamp above the panel, a little to the left.
    lamp(( -3, 7, 8), 5.0, 900)
    return s


def lamp(at, size, power):
    d = bpy.data.lights.new("lamp", "AREA")
    d.size, d.energy = size, power
    o = bpy.data.objects.new("lamp", d)
    o.location = at
    from mathutils import Vector
    o.rotation_euler = (-Vector(at)).to_track_quat("-Z", "Y").to_euler()
    bpy.context.scene.collection.objects.link(o)


def stuff(grey, metal=1.0, rough=0.3, brush=None, spun=0.0, bump=0.0, coat=0.0):
    """Metal or plastic. `brush`: fine lines along x. `spun`: turned on a lathe."""
    m = bpy.data.materials.new("m")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    b = n["Principled BSDF"]
    c = grey if isinstance(grey, tuple) else (grey,) * 3
    b.inputs["Base Color"].default_value = (*c, 1)
    b.inputs["Metallic"].default_value = metal
    b.inputs["Roughness"].default_value = rough
    b.inputs["Coat Weight"].default_value = coat
    b.inputs["Coat Roughness"].default_value = 0.08
    if spun:
        b.inputs["Anisotropic"].default_value = spun
        t = n.new("ShaderNodeTangent")
        t.direction_type, t.axis = "RADIAL", "Z"
        l.new(t.outputs["Tangent"], b.inputs["Tangent"])
    if brush or bump:
        at = n.new("ShaderNodeTexCoord")
        size = n.new("ShaderNodeMapping")
        size.inputs["Scale"].default_value = brush or (30, 30, 30)
        noise = n.new("ShaderNodeTexNoise")
        noise.inputs["Scale"].default_value = 6
        noise.inputs["Detail"].default_value = 6
        l.new(at.outputs["Object"], size.inputs["Vector"])
        l.new(size.outputs["Vector"], noise.inputs["Vector"])
        h = n.new("ShaderNodeBump")
        h.inputs["Strength"].default_value = bump or 0.12
        h.inputs["Distance"].default_value = 0.02
        l.new(noise.outputs["Fac"], h.inputs["Height"])
        l.new(h.outputs["Normal"], b.inputs["Normal"])
    return m


def put(name, verts, faces, mat, smooth=True):
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.update()
    if smooth:
        me.polygons.foreach_set("use_smooth", [True] * len(me.polygons))
    o = bpy.data.objects.new(name, me)
    bpy.context.scene.collection.objects.link(o)
    me.materials.append(mat)
    if smooth:
        me.set_sharp_from_angle(angle=math.radians(35))
    return o


def lathe(points, mat, teeth=0, deep=0.0, n=240, name="turned"):
    """Turn a profile of (radius, height, toothed) around the middle."""
    n = teeth * 8 if teeth else n
    v, f = [], []
    for r, z, *cut in points:
        for k in range(n):
            a = k / n * TAU
            by = 1 - deep * (0.5 + 0.5 * math.cos(a * teeth)) ** 2 if cut and cut[0] else 1
            v.append((r * by * math.cos(a), r * by * math.sin(a), z))
    for i in range(len(points) - 1):
        for k in range(n):
            j = (k + 1) % n
            f.append((i * n + k, i * n + j, (i + 1) * n + j, (i + 1) * n + k))
    return put(name, v, f, mat)


def box(size, at, mat, bevel=0.05, turn=0.0):
    x, y, z = (s / 2 for s in size)
    v = [(a * x, b * y, c * z) for a in (-1, 1) for b in (-1, 1) for c in (-1, 1)]
    f = [(0, 1, 3, 2), (4, 6, 7, 5), (0, 4, 5, 1), (2, 3, 7, 6), (0, 2, 6, 4), (1, 5, 7, 3)]
    o = put("box", v, f, mat, False)
    o.location, o.rotation_euler = at, (0, 0, turn)
    if bevel:
        b = o.modifiers.new("b", "BEVEL")
        b.width, b.segments, b.limit_method = bevel, 6, "NONE"
        o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))
        o.modifiers.new("n", "WEIGHTED_NORMAL").keep_sharp = False
    return o


def tube(way, r, mat):
    c = bpy.data.curves.new("tube", "CURVE")
    c.dimensions, c.bevel_depth, c.bevel_resolution, c.resolution_u = "3D", r, 8, 24
    s = c.splines.new("BEZIER")
    s.bezier_points.add(len(way) - 1)
    for p, at in zip(s.bezier_points, way):
        p.co = at
        p.handle_left_type = p.handle_right_type = "AUTO"
    o = bpy.data.objects.new("tube", c)
    bpy.context.scene.collection.objects.link(o)
    c.materials.append(mat)
    return o


def shoot(name):
    bpy.context.scene.render.filepath = os.path.join(os.path.abspath(OUT), name + ".png")
    bpy.ops.render.render(write_still=True)


# ---- the parts ------------------------------------------------------------------

def ring():
    """What a round key sits in: a chamfered collar with a dark gap."""
    scene(224, 224, 2.12)
    lathe([(1.0, 0), (1.0, .10), (.965, .16), (.90, .165), (.845, .06), (.84, -.3)],
          stuff(.30, 1, .26, spun=.6))
    lathe([(.85, -.25), (0.001, -.25)], stuff(.004, 0, .9))
    shoot("ring")


def cap(down):
    """A dished cap of anodised metal."""
    scene(224, 224, 2.12)
    z = -.10 if down else .12
    p = [(.80, z - .4), (.80, z), (.792, z + .03), (.775, z + .048), (.75, z + .052)]
    p += [(.75 * k / 14, z + .052 - .075 * (1 - (k / 14) ** 2)) for k in range(13, 0, -1)]
    p += [(.001, z - .023)]
    # Seen through a collar, which throws its shadow on a pressed one.
    hide = lathe([(1.0, 0), (1.0, .10), (.965, .16), (.90, .165), (.845, .06), (.84, -.3)],
                 stuff(.3, 1, .3))
    hide.is_holdout = True
    lathe(p, stuff(.80, 1, .30, spun=.75))
    shoot("cap_down" if down else "cap")


def knob(name, frames, body, top, teeth, tall, mark):
    # `body` and `top` are made once the scene is there.
    """A knob in all its positions, from a low seat: 2.5D."""
    s = scene(144, 144, 2.36, tilt=24, samples=48, up=.12)
    body, top = stuff(**body), stuff(**top)
    k = 1.0
    side = [(k, 0, 1), (k, tall * .86, 1), (k * .965, tall * .93), (k * .90, tall * .95)]
    lathe([(k * 1.06, -.02), (k * 1.06, .05), (k * 1.0, .07)], stuff(.05, 0, .5))
    turn = [lathe(side, body, teeth, .055)]
    rim = tall * .95
    lathe([(k * .90, rim), (k * .885, rim + .05), (k * .86, rim + .06), (k * .60, rim + .035),
           (k * .3, rim + .02), (.001, rim + .015)], top)
    if mark == "line":
        turn.append(box((.075, .40, .03), (0, .60, rim + .055), stuff(1.0, 0, .4), .012))
        turn[-1].data.transform(__import__("mathutils").Matrix.Translation((0, .60, 0)))
        turn[-1].location = (0, 0, rim + .05)
    else:
        dot = lathe([(.085, .0), (.08, .012), (.001, .012)], stuff(.01, 0, .3), n=48)
        dot.data.transform(__import__("mathutils").Matrix.Translation((0, .66, 0)))
        dot.location = (0, 0, rim + .04)
        turn.append(dot)
    for i in range(frames):
        a = math.radians(135 - 270 * i / (frames - 1))
        for o in turn:
            o.rotation_euler = (0, 0, a)
        shoot(f"{name}_{i:02}")


def fader_cap():
    scene(88, 56, 2.2 * 88 / 80)
    m = stuff(.42, 1, .33, brush=(.6, 40, 1))
    o = box((2.0, 1.16, .5), (0, 0, 0), m, .10)
    # Two slopes down to the line in the middle.
    box((2.02, .10, .2), (0, 0, .22), stuff(.02, 0, .6), .02)
    for y in (.17, .27, .37, -.17, -.27, -.37):
        box((1.72, .035, .1), (0, y, .215), stuff(.10, 1, .4), .01)
    box((1.86, .045, .1), (0, 0, .28), stuff(1.0, 0, .4), .008)
    shoot("fader_cap")


def key(down):
    """A key cap for text: nine-sliced by the app, so its middle is plain."""
    scene(96, 64, 3.0)
    z = -.06 if down else .10
    box((3.0, 2.0, .3), (0, 0, -.32), stuff(.006, 0, .8), .14)
    box((2.90, 1.90, .4), (0, 0, z - .2), stuff(.42, 0, .42, bump=.05), .13)
    shoot("key_down" if down else "key")


def slab():
    """The panel at the bottom: a bar of brushed metal."""
    scene(512, 104, 5.12)
    box((5.08, 1.0, .5), (0, 0, 0), stuff(.85, 1, .34, brush=(.35, 60, 1), bump=.10), .07)
    shoot("slab")


def glass():
    """The frame of a display and the shade inside it; the middle is empty."""
    scene(256, 128, 2.56)
    m = stuff(.05, 0, .35)
    w, h, b = 1.27, .63, .055
    # A frame with a slope inwards.
    v, f = [], []
    for x, y, z in ((w, h, 0), (w, h, .05), (w - .012, h - .012, .062), (w - .03, h - .03, .055),
                    (w - b, h - b, -.06)):
        v += [(-x, -y, z), (x, -y, z), (x, y, z), (-x, y, z)]
    for i in range(4):
        for k in range(4):
            j = (k + 1) % 4
            f.append((i * 4 + k, i * 4 + j, (i + 1) * 4 + j, (i + 1) * 4 + k))
    put("frame", v, f, m, False)
    shoot("glass")


def arm():
    """The arm from above, its hinge in the middle of the picture at the top."""
    # 1 unit is a tenth of its length from hinge to needle.
    s = scene(280, 1000, 14, up=-4.6)
    al = stuff(.78, 1, .20)
    dark = stuff(.035, 1, .35)
    black = stuff(.012, 0, .3, coat=.6)
    tube([(0, 1.6, 1.0), (0, -1.0, 1.0), (.10, -3.2, 1.0), (-.30, -6.0, .9), (-.52, -8.2, .75)], .20, al)
    # The weight at the back.
    o = lathe([(.001, -.72), (.58, -.72), (.66, -.64, 1), (.66, .20, 1), (.60, .27), (.44, .30),
               (.44, .72), (.38, .78), (.001, .78)], stuff(.40, 1, .28), 40, .05)
    o.rotation_euler, o.location = (math.radians(90), 0, 0), (0, 1.65, 1.0)
    # The bearing it turns in.
    lathe([(.92, .9), (.92, 1.22), (.84, 1.30), (.54, 1.32), (.50, 1.40), (.001, 1.40)], dark)
    box((2.1, .50, .40), (0, 0, 1.22), stuff(.55, 1, .25), .06)
    lathe([(.25, 1.4), (.25, 1.50), (.18, 1.55), (.001, 1.55)], al, n=64)
    # Collar, shell and cartridge at the other end.
    a = math.radians(-9)
    box((.56, .60, .5), (-.56, -8.35, .74), stuff(.6, 1, .2), .08, a)
    box((1.10, 1.75, .2), (-.74, -9.45, .78), black, .12, a)
    for x in (-1.02, -.46):
        lathe([(.12, .88), (.12, .94), (.09, .96), (.001, .96)], al, n=32).location = (x, -9.25, 0)
    box((.80, .70, .3), (-.86, -10.2, .60), stuff((.80, .36, .06), 0, .3, coat=.5), .08, a)
    tube([(-.20, -9.2, .78), (.25, -9.4, .82), (.50, -9.95, .95)], .075, al)
    shoot("arm")


def base():
    """What the arm stands on."""
    scene(256, 256, 2.12)
    lathe([(1.0, 0), (1.0, .10), (.95, .16), (.80, .17), (.77, .13), (.74, .17), (.60, .175),
           (.58, .30), (.54, .34), (.001, .34)], stuff(.16, 1, .28, spun=.7))
    shoot("base")


def platter():
    """The rim of the turning plate, seen around the record."""
    scene(1024, 1024, 2.04, samples=64)
    lathe([(1.0, -.05), (1.0, .02), (.992, .034), (.975, .036), (.968, .02), (.955, .02),
           (.95, .0), (.90, .0)], stuff(.55, 1, .22, spun=.8), n=720)
    shoot("platter")


def spine():
    """The back of a box of records, standing between the covers."""
    scene(80, 400, 4.0)
    v, f = [], []
    n, w, h = 24, .385, 1.98
    for i in range(n + 1):
        a = (i / n - .5) * math.pi * .86
        x, z = math.sin(a) / math.sin(math.pi * .43) * w, math.cos(a) * .26
        v += [(x, -h, z), (x, h, z)]
    f = [(2 * i, 2 * i + 2, 2 * i + 3, 2 * i + 1) for i in range(n)]
    put("spine", v, f, stuff(.50, 0, .55, brush=(20, 20, 20), bump=.5, coat=.12))
    # Bands pressed into the cloth.
    for y in (1.72, 1.62, -1.62, -1.72):
        t = []
        for i in range(n + 1):
            a = (i / n - .5) * math.pi * .86
            t.append((math.sin(a) / math.sin(math.pi * .43) * w, y, math.cos(a) * .26 + .004))
        tube(t, .014, stuff(.85, 1, .3))
    shoot("spine")


def board():
    """The shelf's edge, of walnut."""
    scene(1024, 48, 10.24)
    m = stuff(.3, 0, .45, coat=.25)
    n, l = m.node_tree.nodes, m.node_tree.links
    t, at, size = (n.new(x) for x in ("ShaderNodeTexImage", "ShaderNodeTexCoord", "ShaderNodeMapping"))
    t.image = bpy.data.images.load(WALNUT)
    size.inputs["Scale"].default_value = (.22, .16, 1)
    size.inputs["Rotation"].default_value = (0, 0, 0)
    l.new(at.outputs["Object"], size.inputs["Vector"])
    l.new(size.outputs["Vector"], t.inputs["Vector"])
    dye = n.new("ShaderNodeGamma")
    dye.inputs["Gamma"].default_value = 2.6
    l.new(t.outputs["Color"], dye.inputs["Color"])
    l.new(dye.outputs["Color"], n["Principled BSDF"].inputs["Base Color"])
    box((10.2, .42, .4), (0, 0, 0), m, .05)
    shoot("board")


ALL = {
    "ring": ring,
    "cap": lambda: (cap(False), cap(True)),
    "knob": lambda: knob("knob", 46, dict(grey=.10, metal=0, rough=.42), dict(grey=.13, rough=.30, spun=.6), 30, .62, "line"),
    "volume": lambda: knob("volume", 46, dict(grey=.46, rough=.28), dict(grey=.50, rough=.27, spun=.85), 60, .74, "dot"),
    "fader": fader_cap,
    "key": lambda: (key(False), key(True)),
    "slab": slab,
    "glass": glass,
    "arm": arm,
    "base": base,
    "platter": platter,
    "spine": spine,
    "board": board,
}

STRIP = ("knob", "volume")


def main():
    """Outside Blender: start it for each part and lay the knobs out in sheets."""
    import subprocess
    import tempfile
    from concurrent.futures import ThreadPoolExecutor

    from PIL import Image

    light, walnut, *only = sys.argv[1:]
    here = os.path.dirname(os.path.abspath(__file__))
    out = os.path.join(here, "../crates/corvio-app/assets/parts")
    os.makedirs(out, exist_ok=True)
    blender = os.environ.get("BLENDER", "C:/Program Files/Blender Foundation/Blender 4.5/blender.exe")
    with tempfile.TemporaryDirectory() as tmp:
        def go(name):
            to = tmp if name in STRIP else out
            line = [blender, "-b", "--factory-startup", "--python-exit-code", "1", "-P",
                    os.path.abspath(__file__), "--", light, walnut, to, name]
            done = subprocess.run(line, capture_output=True, text=True)
            print(name, "ok" if done.returncode == 0 else done.stdout[-1500:], flush=True)

        with ThreadPoolExecutor(2) as pool:
            list(pool.map(go, only or ALL))
        # Colours can only darken a picture, so what gets a bright one is made paler.
        paler = (("cap", 1.7, .62), ("cap_down", 1.7, .62), ("key", 1.35, 1),
                 ("key_down", 1.35, 1), ("slab", 1.3, .35))
        for name, by, bend in paler:
            if name.split("_")[0] in (only or ALL):
                file = os.path.join(out, name + ".png")
                *rgb, a = Image.open(file).split()
                rgb = [c.point(lambda x: round(255 * min(1, x / 255 * by) ** bend)) for c in rgb]
                Image.merge("RGBA", (*rgb, a)).save(file, optimize=True)
        for name in STRIP:
            files = sorted(f for f in os.listdir(tmp) if f.startswith(name))
            if files:
                pics = [Image.open(os.path.join(tmp, f)) for f in files]
                w, h = pics[0].size
                sheet = Image.new("RGBA", (w * 8, h * -(-len(pics) // 8)))
                for i, pic in enumerate(pics):
                    sheet.paste(pic, (i % 8 * w, i // 8 * h))
                sheet.save(os.path.join(out, name + ".png"), optimize=True)


if __name__ == "__main__" and bpy:
    for name in ONLY or ALL:
        ALL[name]()
elif __name__ == "__main__":
    main()
