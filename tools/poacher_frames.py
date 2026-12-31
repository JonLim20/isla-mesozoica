# Builds the pictures of the Poacher, but for walking and lying (tools/poacher_moves.py: run that first), out of Dr. Lim's sheet and painting of him (31 Dec 2026), with the same movements as the spy.
#   python3 tools/poacher_frames.py [folder for pictures and a clip to look at]
# Reads assets/sprites/source/poacher.png and poacher_concept.png, and the spy's own rifle, revolver and scanner from assets/sprites/spy_ui.png:
# the guns on the Poacher's sheet are other ones, and Jon wants them to be the spy's. Writes in assets/sprites:
#   poacher_arms.png   his other bodies, 144 x 136 with his hip at (72, 84), 11 to a row and two rows to each way he faces: revolver, the same
#                      kicking, scanner, revolver with scanner, the same kicking, bow lowered, crouched shot, aim, full draw, strafing shot, then
#                      (second row) none; six of a stroke of the machete, and five of the heavy blow
#   poacher.png        3 columns (down, right, up) of stills: (empty), reloading, swimming, climbing; then the ways he lies when he has fallen
#   poacher_kata.png   his kata, whole figures, 144 x 136 with his hip at (72, 84): see KATA below
#   poacher_bed.png    asleep under his hides, 48 x 72; poacher_ui.png: his portrait, 170 x 170
#   poacher_whole.png  the whole painting of him, for the front screen, 440 high
import sys
from poacher_cut import *

# ---- legs (walking is in tools/poacher_moves.py; here he stands)

LEG_DOWN = (Cut(SHEET, (436, 664, 492, 778), [[(438, 668), (470, 668), (474, 700), (482, 730), (492, 768), (488, 778), (464, 778), (456, 740), (446, 715), (436, 690)]]), (454, 670), (478, 770))
LEG_UP = (Cut(SHEET, (664, 294, 712, 384), [[(684, 296), (708, 300), (710, 320), (704, 345), (694, 384), (666, 384), (664, 350), (674, 345), (674, 330)]]), (696, 290), (682, 376))
THIGH = (Cut(SHEET, (734, 662, 776, 722), [[(738, 664), (764, 672), (770, 690), (774, 718), (746, 718), (744, 700), (736, 690)]]), (750, 668), (762, 708))
SHIN = (Cut(SHEET, (742, 704, 788, 762), [[(745, 706), (772, 706), (772, 736), (788, 748), (788, 760), (762, 760), (748, 750)]]), (760, 708), (760, 752))
HIPS = {'down': 41, 'side': 32, 'up': 41}
HIP_Y = 40.0
walk = Image.open(D + 'poacher_walk.png').convert('RGBA')

# ---- his other bodies

GF = Cut(SHEET, (640, 510, 790, 720), [rect(640, 510, 790, 658), [(700, 655), (741, 655), (740, 692), (719, 718), (702, 692)], [(668, 660), (702, 655), (698, 690), (668, 690)], [(736, 655), (768, 655), (768, 680), (738, 676)]],
         [[(768, 580), (790, 580), (790, 613), (784, 612), (781, 603), (772, 598), (768, 590)], [(640, 655), (682, 655), (668, 690), (640, 690)]], least=30)
GF_HIP = (720, 668)
BF_KEEP = [rect(50, 510, 184, 658), [(108, 655), (147, 655), (146, 690), (127, 716), (110, 692)], [(80, 655), (112, 655), (102, 684), (80, 690)], [(144, 655), (178, 655), (180, 690), (146, 680)], rect(184, 590, 246, 644)]
BF = Cut(SHEET, (50, 510, 250, 720), BF_KEEP, [[(150, 510), (184, 510), (184, 560), (152, 568)], [(184, 590), (205, 590), (212, 600), (188, 596)], [(214, 590), (246, 590), (246, 611), (220, 611)]], least=30)
BF_HIP = (127, 668)
HIP = (HX, HY)
S_SHOULDER = off(HIP, (-3.5, -14.0))


def fig(cut, hip, turn=0.0):
    return put(cut, hip, HIP, turn, size=A)


def radio_up(frm, to, dim=1.0, flip=1.0):
    return [put(RADIO, (372, 420), off(to, (0.3, 1.5)), R(8) * flip, flip, 1.0, dim, A), arm(frm, to, dim)]


def revolver(way, kick, radio=False):
    if way == 'side':
        turn = R(-4 * kick)
        f = ray(HIP, math.atan2(607 - 668, 775 - 720) + turn, math.hypot(55, 61) * BIG)
        far = radio_up(off(HIP, (5, -14)), off(HIP, (14, -25)), 0.85) if radio else []
        return far + [fig(GF, GF_HIP, turn), gun((f[0] + 0.5, f[1] - 0.5), R(-3 - 22 * kick))]
    l, r = off(HIP, LEFT), off(HIP, RIGHT)
    if way == 'down':
        f = off(HIP, (-2.0, -3.5 - 1.5 * kick))
        other = radio_up(off(l, (1, 3)), off(l, (4.5, -5)), 0.95) if radio else [arm(off(l, (1, 2.5)), off(f, (1.5, 0.5)), 0.9)]
        return torso() + other + [gun(f, R(72 - 18 * kick)), arm(off(r, (-1, 2.5)), f)]
    f = off(HIP, (12, -23 - 1.5 * kick))
    other = radio_up(off(r, (0, 1)), off(HIP, (-13, -23)), 0.95, -1.0) if radio else [hangs(off(HIP, (-6, -16)), R(6), -1.0, 0.9)]
    return other + [gun(f, R(-88 + 14 * kick)), arm(off(l, (0, 0.5)), f, 0.95)] + behind()


def scanner(way):
    l, r = off(HIP, LEFT), off(HIP, RIGHT)
    if way == 'side':
        return torso(lean=R(3), sx=0.9) + radio_up(off(HIP, (-3, -13.5)), off(HIP, (11, -14)))
    if way == 'down':
        return [hangs(off(r, (-1, 0)), 0, -1.0)] + torso() + radio_up(off(l, (1, 3)), off(HIP, (6, -11)), 1.0)
    return [hangs(off(HIP, (-6, -16)), R(6), -1.0, 0.9)] + radio_up(off(l, (0, 0.5)), off(HIP, (13, -22)), 0.95) + behind()


def archer(way, k):
    """k: 0 lowered, 1 a crouched shot, 2 aim, 3 full draw, 4 on the move."""
    pull = [0, 15, 14, 18, 15][k]
    l, r = off(HIP, LEFT), off(HIP, RIGHT)
    if way == 'side':
        if k == 0:
            g = off(HIP, (13, -6))
            return [arm(off(HIP, (4, -14)), g, 0.8)] + torso(lean=R(4), sx=0.9) + bow(g, R(38), 0, True) + [arm(off(HIP, (-5, -13.5)), off(HIP, (6.5, -9.5)))]
        # (his own drawing, with the string and the arrow over it again: they are thin)
        turn = R([0, 6, 2, -2, 4][k])
        spot = lambda p: ray(HIP, math.atan2(p[1] - 668, p[0] - 127) + turn, math.hypot(p[0] - 127, p[1] - 668) * BIG)
        g = spot((232, 624))
        return bow(g, turn + R(11), 18 + pull * 0.35)[:2] + [fig(BF, BF_HIP, turn)] + [bow(g, turn + R(11), 22)[2], put(POINT, (244, 617), off(g, (2.5, -0.6)), turn, 1.1, 1.1, size=A)]
    if way == 'down':
        if k == 0:
            g = off(HIP, (8, -2))
            return torso() + [hangs(off(r, (-1, 0)), 0, -1.0)] + bow(g, R(60), 0, False) + [arm(off(l, (1, 2)), g)]
        g = off(HIP, (7.5, -4.5))
        way_to = R(66)
        back = ray(g, way_to + math.pi, pull * 0.72)
        return torso() + bow(g, way_to, pull * 0.72, True, 0.92) + [arm(off(l, (1, 1.5)), g, 0.95), arm(off(r, (-3.5, 1)), back)]
    g = off(HIP, (7, -31) if k else (13, -10))
    if k == 0:
        return bow(g, R(-50), 0, False) + [arm(off(l, (0, 1)), g, 0.95), hangs(off(HIP, (-6, -16)), R(6), -1.0, 0.9)] + behind(bare=True)
    return bow(g, R(-84), pull * 0.7, True) + [arm(off(l, (-1, -1)), g, 0.95), arm(off(HIP, (-9, -14)), off(HIP, (-14, -21)), 0.95)] + behind(bare=True)


def cut_down(way, u, heavy=False):
    """A stroke of the machete, u from 0 (raised) to 1 (through). The heavy blow comes from right over his head, both hands on it."""
    e = u * u * (3 - 2 * u)
    l, r = off(HIP, LEFT), off(HIP, RIGHT)
    if way == 'side':
        a = R((-150 if heavy else -112) + (205 if heavy else 172) * e)
        s = off(HIP, (-2.5 + 3 * e, -15 + 2 * e))
        f = ray(s, a, 15.5 if heavy else 16.5)
        lean = R((-12 if heavy else -7) + (26 if heavy else 15) * e)
        far = [arm(off(HIP, (4, -15)), off(f, (0.5, 1.5)) if heavy else off(HIP, (12 - 16 * e, -10)), 0.75)]
        return far + torso(lean=lean, sx=0.92) + [blade(f, a + R(-55 + 70 * e), 1.0), arm(s, f)]
    if way == 'down':
        a = R((-110 if heavy else 205) + (190 if heavy else -165) * e)
        s = off(r, (0, 1))
        f = ray(s, a, 15.5)
        turn = 1.0 if heavy else -1.0
        far = arm(off(l, (1, 2)), off(f, (1, 1)) if heavy else off(l, (8, 3 + 4 * e)), 0.92)
        return [far] * (not heavy) + torso(lean=R(-4 + 8 * e) * -turn) + [far] * heavy + [blade(f, a + R(-50 + 60 * e) * turn), arm(s, f)]
    a = R(20 - 190 * e) if not heavy else R(-60 - 60 * e)
    s = off(l, (0, 0))
    f = ray(s, a, 16)
    return [blade(f, a - R(-50 + 60 * e)), arm(s, f, 0.95), arm(off(HIP, (-9, -14)), off(f, (-1, 1)) if heavy else off(HIP, (-19, -9 - 6 * e)), 0.92)] + behind(bare=False)


arms = Image.new('RGBA', (AW * 11, AH * 6))
for r, way in enumerate(WAYS):
    first = [revolver(way, 0), revolver(way, 1), scanner(way), revolver(way, 0, True), revolver(way, 1, True)] + [archer(way, k) for k in range(5)]
    second = [cut_down(way, k / 5) for k in range(6)] + [cut_down(way, k / 4, True) for k in range(5)]
    for y, row in ((r * 2, first), (r * 2 + 1, second)):
        for c, layers in enumerate(row):
            arms.paste(stack(layers, A), (c * AW, y * AH))
arms.save(D + 'poacher_arms.png', optimize=True)

# ---- stills


def middle(cut):
    y, x = np.nonzero(cut.a[..., 3])
    return cut.x0 + (x.min() + x.max() + 1) / 2, cut.y0 + (y.min() + y.max() + 1) / 2


def whole(cut, turn=0.0, **how):
    return put(cut, middle(cut), (CW / 2, CH / 2), turn, **how)


def small(x0, y0, x1, y1):
    return Cut(SMALL, (x0, y0, x1, y1), least=6)


def reloads(way):
    """The muzzle up, his other hand at the magazine."""
    C = (CW, CH)
    hip = (HIPS[way], HIP_Y)
    legs = [walk.crop((N * CW, WAYS.index(way) * CH, (N + 1) * CW, (WAYS.index(way) + 1) * CH)).resize((CW * K, CH * K), Image.Resampling.BICUBIC)]
    a = np.array(legs[0]).astype(np.float32)
    a[..., :3] *= a[..., 3:] / 255
    legs = [Image.fromarray(a.round().astype(np.uint8))]
    if way == 'up':
        return legs + [arm(off(hip, (6.5, -14)), off(hip, (14, -8)), 1.0, C), arm(off(hip, (-7, -14)), off(hip, (-13, -7)), 0.95, C)] + behind(hip, size=C)
    g = off(hip, (3, -9) if way == 'side' else (-1, -7))
    return legs + torso(hip, R(3), 0.92 if way == 'side' else 1.0, size=C) + [rifle(g, R(-38), C), arm(off(hip, (6, -13)), off(g, (6.5, 3.0)), 0.85, C), arm(off(hip, (-6, -13)), off(g, (0.5, 1)), 1.0, C)]


CLIMBS = Cut(SHEET, (636, 118, 800, 384), least=200)
SWIMS = Cut(SHEET, (895, 172, 1118, 348), least=60)
FALLS = Cut(SHEET, (878, 572, 1140, 758), least=60)
FALLS_BARE = Cut(SHEET, (878, 572, 1140, 758), drop=[[(1000, 758), (984, 736), (1040, 690), (1044, 676), (1070, 684), (1140, 676), (1140, 758)]], least=60)
STILLS = [
    [[], [], []],
    [reloads(w) for w in WAYS],
    [[whole(small(888, 403, 938, 440))], [whole(SWIMS)], [whole(small(1022, 393, 1062, 442))]],
    [[whole(CLIMBS)], [whole(CLIMBS, sx=0.94, sy=0.96)], [whole(CLIMBS, sx=-1.0)]],
    [[whole(FALLS)], [whole(FALLS_BARE, R(38))], [whole(FALLS_BARE, R(-52))]],
    [[whole(small(885, 798, 940, 845))], [whole(small(947, 800, 1008, 842))], [whole(small(1012, 797, 1058, 846))]],
]
still = Image.new('RGBA', (CW * 3, CH * len(STILLS)))
for r, row in enumerate(STILLS):
    for c, layers in enumerate(row):
        if layers:
            still.paste(stack(layers), (c * CW, r * CH))
still.save(D + 'poacher.png', optimize=True)

# ---- the kata: 12 whole figures, facing right. The game turns them to where he goes and draws the light on the blade

THIGH_LONG, SHIN_LONG = 10.8, 10.6


def stands(hip, near, far, flip=1.0):
    """His legs seen from the side: thigh and knee of each, in degrees (forwards is less than 0)."""
    out = []
    for (t, k), dx, dim in ((far, 1.6, 0.72), (near, -1.0, 1.0)):
        cut, a, b = THIGH
        up, knee = laid(THIGH, off(hip, (dx, 0.5)), R(t), dim, THIGH_LONG)
        out += [laid(SHIN, knee, R(t + k), dim, SHIN_LONG)[0], up]
    return out


def laid(piece, at, angle, dim, long):
    cut, a, b = piece
    rest = math.atan2(b[0] - a[0], b[1] - a[1])
    end = (at[0] - math.sin(angle) * long, at[1] + math.cos(angle) * long)
    return put(cut, a, at, angle + rest, 1.0, long / (math.hypot(b[0] - a[0], b[1] - a[1]) * BIG), dim, A), end


def strikes(hip, lean, reach, edge, near, far, other=None, far_reach=15.5):
    """Side on: the arm along `reach` and the machete along `edge` (degrees). other: where his free hand points; None: on the hilt too."""
    l = R(lean)
    s = off(hip, (-3 * math.cos(l) + 14.5 * math.sin(l), -14.5 * math.cos(l) - 3 * math.sin(l)))
    e = off(s, (6 * math.cos(l), 6 * math.sin(l)))
    f = ray(s, R(reach), far_reach)
    o = off(f, (0.5, 1.5)) if other is None else ray(e, R(other), 14)
    return stands(hip, near, far) + [arm(e, o, 0.8)] + torso(hip, l, 0.93) + [blade(f, R(edge), 1.12), arm(s, f)]


def turns(hip, back, reach, edge, other, spread=9.0):
    """Head on or from behind, in the spin: both arms out."""
    leg, a, b = LEG_UP if back else LEG_DOWN
    rest = math.atan2(b[0] - a[0], b[1] - a[1])
    legs = [put(leg, a, off(hip, (m * 4.4, 1)), m * R(-spread) + rest * (-m if back else m), -m if back else m, 1.1 if back else 0.95, 1.0, A) for m in (-1, 1)]
    m = 1 if back else -1
    s, o = off(hip, (m * 7.2, -14.5)), off(hip, (-m * 7.2, -14.5))
    f = ray(s, R(reach), 15.5)
    held = [blade(f, R(edge), 1.12), arm(s, f), arm(o, ray(o, R(other), 14), 0.95)]
    return legs + (held + behind(hip) if back else torso(hip) + held)


H = lambda x, y: (HX + x, HY + y)
KATA = [
    strikes(H(-3, 7), 16, 150, 195, (-62, 100), (-78, 84), -20),          # coiled, the blade behind him
    strikes(H(2, 5), 22, 95, 165, (38, 22), (-58, 48), -160),             # off the mark
    strikes(H(4, 4), 12, -8, -14, (40, 16), (-52, 44), 175),              # across
    strikes(H(4, 2), -6, -66, -92, (30, 14), (-40, 32), 150),             # and up
    turns(H(3, 1), False, 178, 172, -4, 14),                              # round: from the front
    turns(H(2, 0), True, -6, 6, 186, 14),                                 # from behind
    turns(H(2, 1), False, 160, 128, -20, 18),                             # and again
    strikes(H(2, -13), -16, -118, -162, (-70, 104), (-38, 88)),           # he leaps
    strikes(H(5, -15), 4, -72, -84, (-30, 82), (-72, 96)),                # over them
    strikes(H(7, 4), 30, 8, 30, (44, 14), (-66, 58)),                     # and comes down on it
    strikes(H(7, 8), 38, 34, 24, (52, 34), (-76, 74)),                    # low, the blade in the ground
    strikes(H(2, 2), 4, 58, -18, (24, 10), (-30, 24), -168),              # up again, ready
]
kata = Image.new('RGBA', (AW * 6, AH * 2))
for k, layers in enumerate(KATA):
    kata.paste(stack(layers, A), (k % 6 * AW, k // 6 * AH))
kata.save(D + 'poacher_kata.png', optimize=True)

# ---- asleep: the spy's bag made over into hides, his blade by his side

bed = np.array(Image.open(D + 'spy_bed.png').convert('RGBA')).astype(np.float32)
grey = bed[..., :3].mean(-1, keepdims=True)
y, x = np.mgrid[0:72, 0:48]
patch = (np.sin(x * 0.9 + np.sin(y * 0.31) * 2) + np.sin(y * 0.55 + x * 0.2) > 0.75)[..., None]
bed[..., :3] = (grey * np.where(patch, (0.92, 0.70, 0.48), (1.38, 1.08, 0.74))).clip(0, 255)
hair = np.random.default_rng(5)
bed = Image.fromarray(bed.round().astype(np.uint8))
pen = ImageDraw.Draw(bed)
pen.rectangle((15, 8, 32, 25), fill=(112, 84, 58, 255))
for k in range(60):
    # (fur at the edge turned down)
    u = 10 + hair.random() * 28
    v = 27.5 + hair.random() * 3
    light = 0.7 + hair.random() * 0.45
    pen.line((u, v, u + hair.random() * 2 - 1, v + 2.5), fill=tuple(int(q * light) for q in (178, 156, 122)) + (255,))
face = Cut(ART, (370, 85, 670, 300), [[(380, 85), (600, 85), (665, 150), (640, 262), (600, 290), (500, 280), (478, 240), (470, 215), (420, 215), (376, 190)]], least=400, scale=0.093)
for lid in ([(518, 178), (552, 178), (556, 192), (518, 190)], [(580, 180), (602, 178), (604, 190), (582, 192)]):
    shut = Image.fromarray(face.a.astype(np.uint8))
    d = ImageDraw.Draw(shut)
    p = [(a - face.x0, b - face.y0) for a, b in lid]
    d.polygon(p, fill=(196, 132, 100, 255))
    d.line([p[3], p[2]], fill=(52, 34, 28, 255), width=4)
    face.a = np.array(shut).astype(np.float32)
bed.alpha_composite(stack([put(face, (545, 180), (24, 17), 0, size=bed.size)], bed.size).crop((0, 0, 48, 28)))
bed.alpha_composite(stack([put(BLADE, BLADE_GRIP, (43.6, 28), R(-90) - math.atan2(BLADE_TIP[1] - BLADE_GRIP[1], BLADE_TIP[0] - BLADE_GRIP[0]) + R(180), size=bed.size)], bed.size))
bed.save(D + 'poacher_bed.png', optimize=True)

# ---- his portrait
ui = Image.fromarray(ART[88:318, 420:650].astype(np.uint8)).resize((170, 170), Image.Resampling.LANCZOS)
ui.save(D + 'poacher_ui.png', optimize=True)
# (his painting, for the front screen)
art = Image.fromarray(ART.astype(np.uint8))
art = art.crop(art.getbbox())
art.resize((round(art.width * 440 / art.height), 440), Image.Resampling.LANCZOS).save(D + 'poacher_whole.png', optimize=True)

if len(sys.argv) > 1:
    out = sys.argv[1].rstrip('/')
    GRASS = (112, 140, 84, 255)
    g = Image.new('RGBA', arms.size, GRASS)
    for r in range(6):
        for c in range(11):
            y = r // 2
            g.alpha_composite(walk.crop((16 * 84, y * 68, 17 * 84, y * 68 + 68)), (c * AW + HX - HIPS[WAYS[y]], r * AH + HY - 40))
    g.alpha_composite(arms)
    g.convert('RGB').save(out + '/arms.png')
    for name, im in (('stills', still), ('kata', kata)):
        g = Image.new('RGBA', im.size, GRASS)
        g.alpha_composite(im)
        g.convert('RGB').resize((im.width * 2, im.height * 2), Image.Resampling.BICUBIC).save(f'{out}/{name}.png')
    g = Image.new('RGBA', (48 + 170, 170), GRASS)
    g.alpha_composite(bed)
    g.alpha_composite(ui, (48, 0))
    g.convert('RGB').resize((872, 680), Image.Resampling.BICUBIC).save(out + '/bed.png')
