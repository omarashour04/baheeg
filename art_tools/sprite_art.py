"""sprite_art.py - draws the smooth cartoon desktop buddy (needs Pillow, only to BUILD the art).

The character is a small skeleton (slim, tall proportions) drawn with thick cartoon outlines
and rendered with anti-aliasing. build_sprites.py renders every outfit / animation / size into
PNG sheets in the art folder; the app itself just loads those PNGs (no Pillow needed to run).
"""
import json
import math
import os

from PIL import Image, ImageChops, ImageDraw

# ---- design space: everything is measured in "units" on a 200 x 240 frame ----------------
FW, FH = 300, 300          # padded frame: arms/props never touch the edge
FXD = (50.0, 20.0)       # offset of the old 200x280 design coordinates (fx / ball) inside the padded frame
GROUND = 288.0          # y of the floor under the soles
CX = FW / 2
SS = 3                  # supersampling factor
OW = 2.3                # outline thickness (units)

THIGH, SHIN, FOOT_H = 52.0, 50.0, 9.0
TORSO, NECK = 62.0, 4.0
UARM, FARM, HAND = 36.0, 33.0, 6.0
SHOULDER_HALF, HIP_HALF = 17.0, 9.0
HSC = 1.16               # head scale


# ---------------------------------------------------------------- colour helpers
def hex_rgb(h):
    h = h.lstrip("#")
    return tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))


def rgb_hex(c):
    return "#%02x%02x%02x" % tuple(max(0, min(255, int(round(v)))) for v in c)


def shade(h, f):
    r, g, b = hex_rgb(h)
    if f <= 1:
        return rgb_hex((r * f, g * f, b * f))
    f -= 1
    return rgb_hex((r + (255 - r) * f, g + (255 - g) * f, b + (255 - b) * f))


def mix(a, b, t=0.5):
    a, b = hex_rgb(a), hex_rgb(b)
    return rgb_hex(tuple(a[i] * (1 - t) + b[i] * t for i in range(3)))


DEFAULT_CHARACTER = {
    "name": "Buddy", "skin": "#d9a67a", "hair": "#35200f", "hair_style": "messy", "stubble": True,
    "glasses": "octagon", "glasses_color": "#5a4b40", "eyes": "#2a1a12", "outline": "#1d1420",
    "shirt": "#92b4e6", "shirt_detail": "button_shirt", "accent": "#ffffff", "pants": "#1c1d24",
    "baggy": False, "sleeves": "short", "hood": False, "hat": "none", "hat_color": "#2f6fe0",
    "watch": False, "shoe_upper": "#f2f2f2", "shoe_sole": "#26262c", "shoe_accent": "#26262c",
}


def _read(path):
    if path and os.path.exists(path):
        with open(path, "r", encoding="utf-8") as f:
            return json.load(f)
    return {}


def outfit_names(path=None):
    return list(_read(path).get("outfits", {"Default": {}}).keys())


def default_outfit(path=None):
    d = _read(path)
    names = list(d.get("outfits", {}).keys())
    return d.get("default_outfit") or (names[0] if names else "Default")


def character_name(path=None):
    return _read(path).get("name", "Buddy")


def load_character(path=None, outfit=None):
    data = _read(path)
    ch = dict(DEFAULT_CHARACTER)
    ch.update({k: v for k, v in data.get("base", {}).items() if not k.startswith("_")})
    if outfit in data.get("outfits", {}):
        o = data["outfits"][outfit]
        pieces = data.get("pieces", {})
        for slot, key in (("top", "tops"), ("bottom", "bottoms"), ("shoes", "shoes")):     # mix-and-match pieces
            if slot in o:
                ch.update({k: v for k, v in pieces.get(key, {}).get(o[slot], {}).items() if not k.startswith("_")})
        ch.update({k: v for k, v in o.items() if k not in ("top", "bottom", "shoes")})
    ch["name"] = data.get("name", ch["name"])
    d = ch.setdefault
    d("skin_shade", shade(ch["skin"], 0.82))
    d("skin_dark", shade(ch["skin"], 0.66))
    d("hair_shade", shade(ch["hair"], 0.62))
    d("hair_light", mix(ch["hair"], "#9a6a43", 0.38))
    d("shirt_shade", shade(ch["shirt"], 0.78))
    d("shirt_light", shade(ch["shirt"], 1.22))
    d("pants_shade", shade(ch["pants"], 0.7))
    d("pants_light", shade(ch["pants"], 1.5))
    d("mouth", "#8f4538")
    d("stubble_color", mix(ch["skin"], ch["hair"], 0.30))
    d("brow", shade(ch["hair"], 0.8))
    return ch


# ---------------------------------------------------------------- tiny vector canvas
def rot(p, c, ang_deg):
    a = math.radians(ang_deg)
    x, y = p[0] - c[0], p[1] - c[1]
    return (c[0] + x * math.cos(a) - y * math.sin(a), c[1] + x * math.sin(a) + y * math.cos(a))


def add(a, b):
    return (a[0] + b[0], a[1] + b[1])


def sub(a, b):
    return (a[0] - b[0], a[1] - b[1])


def mul(a, s):
    return (a[0] * s, a[1] * s)


def lerp(a, b, t):
    return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)


def ell_pts(cx, cy, rx, ry, rot_deg=0, n=30):
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        pts.append((cx + rx * math.cos(t), cy + ry * math.sin(t)))
    if rot_deg:
        pts = [rot(p, (cx, cy), rot_deg) for p in pts]
    return pts


class Canvas:
    def __init__(self, scale, size=None, origin=(0, 0)):
        self.k = scale * SS
        w, h = size or (int(FW * self.k), int(FH * self.k))
        self.im = Image.new("RGBA", (w, h), (0, 0, 0, 0))
        self.d = ImageDraw.Draw(self.im)
        self.ox, self.oy = origin
        self.sy = 0.0                       # vertical shift in units (ground snap)
        self.ol = "#1d1420"
        self.pass_ = 0                      # 0 normal, 1 = outlines only, 2 = fills only (used to merge shapes)

    def P(self, p):
        return ((p[0]) * self.k - self.ox, (p[1] + self.sy) * self.k - self.oy)

    def poly(self, pts, fill, ol=True, ow=OW):
        P = [self.P(p) for p in pts]
        if self.pass_ == 1:
            if ol:
                self.d.polygon(P, fill=self.ol)
                self.d.line(P + [P[0]], fill=self.ol, width=max(1, int(2 * ow * self.k)), joint="curve")
            return
        if self.pass_ == 2:
            if fill:
                self.d.polygon(P, fill=fill)
            return
        if ol:
            self.d.polygon(P, fill=self.ol)
            self.d.line(P + [P[0]], fill=self.ol, width=max(1, int(2 * ow * self.k)), joint="curve")
        if fill:
            self.d.polygon(P, fill=fill)

    def ellipse(self, cx, cy, rx, ry, fill, rot_deg=0, ol=True, ow=OW):
        self.poly(ell_pts(cx, cy, rx, ry, rot_deg), fill, ol, ow)

    def circle(self, c, r, fill, ol=True, ow=OW):
        self.ellipse(c[0], c[1], r, r, fill, 0, ol, ow)

    def _cap(self, a, b, ra, rb, col):
        dx, dy = b[0] - a[0], b[1] - a[1]
        L = math.hypot(dx, dy) or 1e-6
        nx, ny = -dy / L, dx / L
        self.d.polygon([self.P((a[0] + nx * ra, a[1] + ny * ra)), self.P((b[0] + nx * rb, b[1] + ny * rb)),
                        self.P((b[0] - nx * rb, b[1] - ny * rb)), self.P((a[0] - nx * ra, a[1] - ny * ra))], fill=col)
        for c, r in ((a, ra), (b, rb)):
            x, y = self.P(c)
            self.d.ellipse([x - r * self.k, y - r * self.k, x + r * self.k, y + r * self.k], fill=col)

    def capsule(self, a, b, ra, rb, fill, ol=True):
        if ol and self.pass_ != 2:
            self._cap(a, b, ra + OW, rb + OW, self.ol)
        if self.pass_ != 1:
            self._cap(a, b, ra, rb, fill)

    def line(self, pts, width, col, round_caps=True):
        if self.pass_ == 1:
            return
        P = [self.P(p) for p in pts]
        self.d.line(P, fill=col, width=max(1, int(width * self.k)), joint="curve")
        if round_caps:
            r = width * self.k / 2
            for x, y in (P[0], P[-1]):
                self.d.ellipse([x - r, y - r, x + r, y + r], fill=col)

    def clipped(self, mask_pts, fn):
        """Draw with fn(sub_canvas) but only inside the polygon mask_pts."""
        if self.pass_ == 1:
            return
        P = [self.P(p) for p in mask_pts]
        x0 = int(max(0, min(p[0] for p in P) - 2))
        y0 = int(max(0, min(p[1] for p in P) - 2))
        x1 = int(min(self.im.width, max(p[0] for p in P) + 2))
        y1 = int(min(self.im.height, max(p[1] for p in P) + 2))
        if x1 <= x0 or y1 <= y0:
            return
        sc = Canvas.__new__(Canvas)
        sc.k, sc.sy, sc.ol = self.k, self.sy, self.ol
        sc.pass_ = 0
        sc.ox, sc.oy = self.ox + x0, self.oy + y0
        sc.im = Image.new("RGBA", (x1 - x0, y1 - y0), (0, 0, 0, 0))
        sc.d = ImageDraw.Draw(sc.im)
        fn(sc)
        mask = Image.new("L", sc.im.size, 0)
        ImageDraw.Draw(mask).polygon([(p[0] - x0, p[1] - y0) for p in P], fill=255)
        mask = ImageChops.multiply(mask, sc.im.split()[3])
        self.im.paste(sc.im, (x0, y0), mask)


# ---------------------------------------------------------------- the figure
def dirv(a_deg, side):
    """direction for an arm/leg angle measured from 'straight down'; side=-1 left (outward -x), +1 right."""
    a = math.radians(a_deg)
    return (side * math.sin(a), math.cos(a))


def ik2(J, T, L1, L2, out_side):
    """two-bone IK: returns (elbow, wrist) reaching T (clamped); the elbow bends outwards/down."""
    dx, dy = T[0] - J[0], T[1] - J[1]
    full = math.hypot(dx, dy) or 1e-6
    d = max(1e-3, min(full, (L1 + L2) * 0.999))
    base = math.atan2(dy, dx)
    cos_a = (L1 * L1 + d * d - L2 * L2) / (2 * L1 * d)
    a = math.acos(max(-1, min(1, cos_a)))
    best = None
    for s in (1, -1):
        ang = base + s * a
        e = (J[0] + L1 * math.cos(ang), J[1] + L1 * math.sin(ang))
        score = (e[0] - J[0]) * out_side + (e[1] - J[1]) * 0.35
        if best is None or score > best[0]:
            best = (score, e)
    w = (J[0] + dx * d / full, J[1] + dy * d / full)
    return best[1], w


POSE_DEFAULT = dict(
    dx=0.0, dy=0.0, lean=0.0, legL=(-3, -1), legR=(3, 1), armL=(6, 8), armR=(6, 8),
    handL=None, handR=None, head=0.0, turn=0.35, nod=0.0, eyes="open", mouth="smile", brows="normal",
    props=(), fx=(), ground=True, lift=0.0,
)


def pose(**kw):
    p = dict(POSE_DEFAULT)
    p.update(kw)
    return p


def solve(p):
    """Skeleton joint positions (unit space, before the ground snap)."""
    J = {}
    hy = GROUND - (THIGH + SHIN + FOOT_H) + p["dy"]
    H = (CX + p["dx"], hy)
    J["H"] = H
    lean = p["lean"]
    u = (math.sin(math.radians(lean)), -math.cos(math.radians(lean)))
    r = (math.cos(math.radians(lean)), math.sin(math.radians(lean)))
    J["u"], J["r"] = u, r
    S = add(H, mul(u, TORSO))
    J["S"] = S
    for name, side in (("L", -1), ("R", 1)):
        hip = add(H, (HIP_HALF * side, 0))
        t1, t2 = p["leg" + name]
        knee = add(hip, mul((math.sin(math.radians(t1)), math.cos(math.radians(t1))), THIGH))
        ank = add(knee, mul((math.sin(math.radians(t2)), math.cos(math.radians(t2))), SHIN))
        J["hip" + name], J["knee" + name], J["ank" + name] = hip, knee, ank
        J["shin_ang" + name] = t2
    psi = lean * 0.5 + p["head"]
    base = add(S, mul(u, NECK))
    hu = (math.sin(math.radians(psi)), -math.cos(math.radians(psi)))
    HC = add(add(base, mul(hu, 22.5)), (0, p["nod"]))
    J["HC"], J["psi"], J["neck0"] = HC, psi, base
    for name, side in (("L", -1), ("R", 1)):
        sh = add(S, mul(r, SHOULDER_HALF * side))
        J["sh" + name] = sh
        tgt = p["hand" + name]
        if tgt is not None:
            e, w = ik2(sh, add(S, tgt), UARM, FARM, side)
        else:
            a1, a2 = p["arm" + name]
            e = add(sh, mul(dirv(a1, side), UARM))
            w = add(e, mul(dirv(a2, side), FARM))
        fv = sub(w, e)
        fl = math.hypot(*fv) or 1
        J["el" + name], J["wr" + name], J["hand" + name] = e, w, add(w, mul(fv, HAND / fl))
    return J


def shoe_local(side, ang, ank, pts):
    r_ = max(-22.0, min(22.0, ang * 0.4))
    return [rot((ank[0] + side * x, ank[1] + y), ank, side * r_) for x, y in pts]


SHOE = [(-7, -4), (5, -6), (13, -3), (19, 3), (20, 8), (-7, 9.5)]
SOLE = [(-7, 6), (20, 6.2), (20, 8), (-7, 9.5)]
TOECAP = [(11, -4), (13, -3), (19, 3), (20, 6), (10, 6)]


# ---------------------------------------------------------------- drawing parts
def draw_leg(cv, ch, J, side, name):
    ank, knee, hip = J["ank" + name], J["knee" + name], J["hip" + name]
    ang = J["shin_ang" + name]
    w = ch.get("leg_w") or (11.0 if ch["baggy"] else 9.5)
    hem = lerp(knee, ank, 0.95)
    cv.capsule(hip, knee, w, w - 0.5, ch["pants"])
    cv.capsule(knee, hem, w - 0.5, w + (1.2 if ch["baggy"] else 0.4), ch["pants"])
    if ch["baggy"]:
        a = lerp(hip, knee, 0.15)
        b = lerp(knee, hem, 0.8)
        cv.line([add(a, (-2 * side, 0)), add(b, (-2 * side, 0))], 1.3, ch["pants_light"])
    if ch.get("jeans"):                                              # stitched seams + faded knees
        a = add(lerp(hip, knee, 0.1), (side * (w - 2.4), 0))
        b = add(lerp(knee, hem, 0.94), (side * (w - 2.0), 0))
        cv.line([a, lerp(a, b, 0.5), b], 0.9, ch["pants_light"], round_caps=False)
        for k_ in (knee,):
            cv.poly(ell_pts(k_[0], k_[1], 5.5, 7.5), mix(ch["pants"], "#ffffff", 0.14), ol=False)
    if ch.get("pleats"):                                             # double pleats at the top of each leg
        for dx in (-3.8, 3.8):
            p0 = add(lerp(hip, knee, 0.02), (dx, 0))
            p1 = add(lerp(hip, knee, 0.5), (dx * 1.15, 0))
            cv.line([p0, p1], 1.2, ch["pants_shade"], round_caps=False)
    if ch.get("cuff"):
        c = lerp(knee, hem, 0.93)
        cv.line([add(c, (-(w + 0.6), 0)), add(c, (w + 0.6, 0))], 5.0, ch["cuff"], round_caps=False)
    if ch.get("pants_stripe"):
        a = add(lerp(hip, knee, 0.1), (side * (w - 3.0), 0))
        b = add(lerp(knee, hem, 0.92), (side * (w - 2.6), 0))
        cv.line([a, lerp(a, b, 0.5), b], 3.0, ch["pants_stripe"], round_caps=False)
        cv.line([add(a, (side * -1.9, 0)), add(lerp(a, b, 0.5), (side * -1.9, 0)), add(b, (side * -1.9, 0))], 0.9,
                "#ffffff", round_caps=False)
    cv.poly(shoe_local(side, ang, ank, SHOE), ch["shoe_upper"])
    cv.poly(shoe_local(side, ang, ank, SOLE), ch["shoe_sole"], ol=False)
    cv.poly(shoe_local(side, ang, ank, TOECAP), ch["shoe_accent"], ol=False)
    cv.line(shoe_local(side, ang, ank, [(2, -2.5), (8, -1.5)]), 1.0, "#8a8a95")


def draw_pelvis(cv, ch, J):
    H = J["H"]
    cv.poly([add(H, (-HIP_HALF - 10, -4)), add(H, (HIP_HALF + 10, -4)), add(H, (HIP_HALF + 11, 12)),
             add(H, (-HIP_HALF - 11, 12))], ch["pants"])


def torso_pts(J, hem_w, shoulder_w=18.0, drop=5.0, hem_drop=7.0):
    S, H, u, r = J["S"], J["H"], J["u"], J["r"]
    P1 = add(add(S, mul(r, -shoulder_w)), mul(u, -drop))
    P2 = add(add(S, mul(r, shoulder_w)), mul(u, -drop))
    N1 = add(add(S, mul(r, -7)), mul(u, 2))
    N2 = add(add(S, mul(r, 7)), mul(u, 2))
    HL = add(add(H, mul(r, -hem_w)), mul(u, -hem_drop))
    HR = add(add(H, mul(r, hem_w)), mul(u, -hem_drop))
    ML = add(lerp(P1, HL, 0.55), mul(r, 1.5))
    MR = add(lerp(P2, HR, 0.55), mul(r, -1.5))
    return [N1, P1, ML, HL, HR, MR, P2, N2]


def draw_torso(cv, ch, J):
    S, H, u, r = J["S"], J["H"], J["u"], J["r"]
    detail = ch["shirt_detail"]
    pts = torso_pts(J, 19.0 if ch["shirt_detail"] in ("ferrari", "puffer") else (17.5 if ch["baggy"] else 16.0))
    cv.poly(pts, ch["shirt"])
    cv.clipped(pts, lambda c: c.poly([add(S, mul(r, 8)), add(S, mul(r, 30)), add(H, mul(r, 30)), add(H, mul(r, 10))],
                                     ch["shirt_shade"], ol=False))

    def A(a, b):                    # a across, b down from the shoulder centre
        return add(add(S, mul(r, a)), mul(u, -b))

    if detail == "button_shirt":
        cv.poly([A(-6.5, 0), A(6.5, 0), A(1, 17), A(-1, 17)], ch["skin_shade"], ol=False)          # open collar V
        cv.poly([A(-7.5, -1), A(-1.5, 17), A(-11.5, 11)], ch["shirt_light"], ow=1.4)
        cv.poly([A(7.5, -1), A(1.5, 17), A(11.5, 11)], ch["shirt_light"], ow=1.4)
        cv.line([A(0, 17), A(0, 62)], 1.3, ch["shirt_shade"])
        for yy in (28, 41, 54):
            cv.circle(A(0, yy), 1.3, ch["shirt_light"], ol=False)
    elif detail == "hoodie":
        cv.poly([A(-13, -1), A(13, -1), A(15, 8), A(0, 14), A(-15, 8)], ch["shirt_shade"], ow=1.6)   # bunched hood
        cv.poly([A(-4, 11), A(4, 11), A(3, 14), A(-3, 14)], ch["skin_shade"], ol=False)
        for sx in (-1, 1):
            cv.line([A(4.5 * sx, 12), A(5.5 * sx, 34)], 1.6, ch["accent"])
            cv.circle(A(5.5 * sx, 35.5), 1.5, ch["accent"], ow=1.0)
        cv.poly([A(-13, 40), A(13, 40), A(16, 58), A(-16, 58)], ch["shirt_shade"], ow=1.4)          # pouch
    elif detail == "trim":
        cv.poly([A(-8.5, -1), A(8.5, -1), A(6, 8), A(0, 11), A(-6, 8)], ch["accent"], ow=1.4)
        cv.poly([A(-5.5, 0), A(5.5, 0), A(4, 6), A(0, 8), A(-4, 6)], ch["skin_shade"], ol=False)
    elif detail == "ferrari":
        draw_ferrari_front(cv, ch, J, A)
    elif detail == "puffer":
        draw_puffer_front(cv, ch, J, A)
    elif detail == "stripe":
        cv.poly([A(-9, -1), A(-1, 3), A(-1, 14), A(-11, 9)], ch["shirt_shade"], ow=1.4)            # collar
        cv.poly([A(9, -1), A(1, 3), A(1, 14), A(11, 9)], ch["shirt_shade"], ow=1.4)
        cv.line([A(0, 3), A(0, 62)], 1.4, ch["shirt_light"])
        for yy in (24, 30):
            cv.line([A(-19, yy), A(19, yy)], 3.0, ch["accent"], round_caps=False)
    else:
        cv.poly([A(-7, -1), A(7, -1), A(0, 8)], ch["skin_shade"], ol=False)


FONT_PATHS = ["/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf", "C:/Windows/Fonts/timesbd.ttf",
              "C:/Windows/Fonts/georgiab.ttf"]


def _font(size):
    from PIL import ImageFont
    for p in FONT_PATHS:
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def stamp_text(cv, text, cx, cy, height_u, color, angle=0.0, spread=0.0):
    """Draw text centred at design point (cx, cy), glyph cap-height ~height_u units, rotated by angle degrees."""
    px = max(8, int(height_u * cv.k * 1.35))
    f = _font(px)
    box = f.getbbox(text)
    w, h = box[2] - box[0] + 6, box[3] - box[1] + 6
    t = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    ImageDraw.Draw(t).text((3 - box[0], 3 - box[1]), text, font=f, fill=color)
    if angle:
        t = t.rotate(-angle, expand=True, resample=Image.BICUBIC)
    X, Y = cv.P((cx, cy))
    cv.im.alpha_composite(t, (int(X - t.width / 2), int(Y - t.height / 2))) if (
        0 <= X - t.width / 2 and 0 <= Y - t.height / 2 and X + t.width / 2 < cv.im.width
        and Y + t.height / 2 < cv.im.height) else None


def draw_ferrari_front(cv, ch, J, A):
    S, H, u, r = J["S"], J["H"], J["u"], J["r"]
    RED, BLK, WHT, YEL = ch["accent"], ch["shirt_shade"], "#ffffff", "#ffd23f"
    lean = math.degrees(math.atan2(r[1], r[0]))
    # stand-up collar
    cv.poly([A(-9.5, -3), A(-4, -1), A(-4, 7), A(-9.5, 5)], BLK, ow=1.4)
    cv.poly([A(9.5, -3), A(4, -1), A(4, 7), A(9.5, 5)], BLK, ow=1.4)
    cv.poly([A(-4, -1), A(4, -1), A(3.2, 5), A(-3.2, 5)], ch["skin_shade"], ol=False)
    # wide red chest band
    band = [A(-17.5, 18), A(17.5, 18), A(17.0, 33), A(-17.0, 33)]
    cv.clipped(torso_pts(J, 18.5), lambda c: (c.poly(band, RED, ol=False),
                                              c.line([A(-18, 17.6), A(18, 17.6)], 1.0, WHT, round_caps=False),
                                              c.line([A(-18, 33.4), A(18, 33.4)], 1.0, WHT, round_caps=False)))
    stamp_text(cv, "Fer", A(-7.2, 25.5)[0], A(-7.2, 25.5)[1], 6.0, "#16161a", lean)
    stamp_text(cv, "rari", A(7.8, 25.5)[0], A(7.8, 25.5)[1], 6.0, "#16161a", lean)
    # small sponsor patches (left chest): two white squares with a yellow / dark mark
    cv.poly([A(-15.5, 7), A(-9.2, 7), A(-9.2, 14), A(-15.5, 14)], WHT, ow=0.7)
    cv.circle(A(-12.4, 10.5), 2.0, "#ffd23f", ol=False)
    cv.poly([A(-8.7, 7), A(-2.4, 7), A(-2.4, 14), A(-8.7, 14)], WHT, ow=0.7)
    cv.poly([A(-7.4, 8.2), A(-3.7, 8.2), A(-3.7, 12.0), A(-5.5, 13.2), A(-7.4, 12.0)], "#4b2e14", ol=False)
    # Scuderia shield patch (right chest)
    cv.poly([A(4.2, 6), A(15.5, 6), A(15.5, 11), A(11.5, 15), A(4.2, 15)], WHT, ow=0.7)
    cv.poly([A(4.2, 6), A(9.2, 6), A(9.2, 13), A(4.2, 13)], YEL, ol=False)
    cv.line([A(9.5, 13), A(15, 9.5)], 1.2, RED)
    # zip
    cv.line([A(0, 5), A(0, 66)], 1.1, "#8d8d99", round_caps=False)
    # ribbed hem
    cv.poly([A(-18.6, 60), A(18.6, 60), A(17.8, 68), A(-17.8, 68)], mix(BLK, "#000000", 0.25), ow=1.2)
    for xx in range(-15, 17, 5):
        cv.line([A(xx, 61), A(xx, 67)], 0.7, "#34343c", round_caps=False)
    # white piping over the shoulders
    cv.line([A(-4.2, 1), A(-13, -0.5), A(-17.5, 3.5)], 1.2, WHT)
    cv.line([A(4.2, 1), A(13, -0.5), A(17.5, 3.5)], 1.2, WHT)


def draw_puffer_front(cv, ch, J, A):
    BLK = ch["shirt_shade"]
    cv.poly([A(-9.5, -3), A(-4, -1), A(-4, 7), A(-9.5, 5)], BLK, ow=1.4)          # stand-up collar
    cv.poly([A(9.5, -3), A(4, -1), A(4, 7), A(9.5, 5)], BLK, ow=1.4)
    cv.poly([A(-4, -1), A(4, -1), A(3.2, 5), A(-3.2, 5)], ch["skin_shade"], ol=False)
    for b in (15, 24, 33, 42, 51):                                                   # quilted baffles
        cv.line([A(-18.5, b), A(-9, b + 1.2), A(0, b + 1.6), A(9, b + 1.2), A(18.5, b)], 1.3, BLK)
    cv.line([A(0, 5), A(0, 66)], 1.2, "#c4c7ce", round_caps=False)                   # zip
    cv.poly([A(9.5, 20), A(15.5, 20), A(15.5, 24.5), A(9.5, 24.5)], ch["accent"], ow=0.7)   # small chest tag
    cv.poly([A(-18.6, 60), A(18.6, 60), A(17.8, 68), A(-17.8, 68)], mix(BLK, "#000000", 0.25), ow=1.2)   # rib hem
    for xx in range(-15, 17, 5):
        cv.line([A(xx, 61), A(xx, 67)], 0.7, mix(BLK, "#000000", 0.45), round_caps=False)


def arm_dir_pts(a, b, t, off):
    """point at fraction t along a->b, pushed sideways by off units, plus unit direction."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    L = math.hypot(dx, dy) or 1.0
    ux, uy = dx / L, dy / L
    return (a[0] + dx * t - uy * off, a[1] + dy * t + ux * off), (ux, uy)


def jacket_sleeve_patches(cv, ch, J, side, name):
    sh, e = J["sh" + name], J["el" + name]
    c, (ux, uy) = arm_dir_pts(sh, e, 0.62, 0)
    px_, py_ = -uy, ux

    def Q(a, b):
        return (c[0] + ux * a + px_ * b, c[1] + uy * a + py_ * b)

    # yellow shield
    cv.poly([Q(-3.6, -3.6), Q(3.6, -3.6), Q(3.6, 0.8), Q(0, 4.6), Q(-3.6, 0.8)], "#ffd23f", ow=0.8)
    cv.poly(ell_pts(*Q(-0.2, -0.3), 1.2, 1.7), "#1d1420", ol=False)
    c2, _ = arm_dir_pts(sh, e, 0.28, 0)

    def Q2(a, b):
        return (c2[0] + ux * a + px_ * b, c2[1] + uy * a + py_ * b)

    cv.poly([Q2(-2.6, -3.8), Q2(2.6, -3.8), Q2(2.6, 3.8), Q2(-2.6, 3.8)], "#d8262c", ow=0.8)
    if side > 0:
        cv.line([Q2(-0.2, -2.2), Q2(-0.2, 2.2)], 1.0, "#ffffff", round_caps=False)


def draw_arm(cv, ch, J, side, name, part="all"):
    sh, e, w, hd = J["sh" + name], J["el" + name], J["wr" + name], J["hand" + name]
    long_sl = ch["sleeves"] == "long"
    skin = ch["skin"] if side < 0 else ch["skin_shade"]
    shirt = ch["shirt"] if side < 0 else mix(ch["shirt"], ch["shirt_shade"], 0.5)
    jacket = ch["shirt_detail"] in ("ferrari", "puffer")
    if part == "fore":              # forearm + hand with their own outline, drawn in front of the torso
        if long_sl:
            pf = 1.5 if jacket else 0.0
            cv.capsule(e, w, 6.0 + pf, 5.4 + pf * 0.6, shirt)
            if jacket:
                cv.capsule(lerp(e, w, 0.82), w, 5.0, 4.8, mix(ch["shirt_shade"], "#000000", 0.2))
            else:
                cv.line([lerp(e, w, 0.9), w], 3.4, ch["shirt_shade"], round_caps=False)
        else:
            cv.capsule(e, w, 4.5, 4.0, skin)
            if ch["watch"] and side > 0:
                a = lerp(e, w, 0.74)
                cv.line([a, lerp(e, w, 0.92)], 6.4, "#4b4f5e", round_caps=False)
                cv.circle(lerp(a, w, 0.35), 2.0, "#aab2c8", ow=0.8)
        cv.circle(hd, 4.9, skin)
        return
    if long_sl:
        pf = 1.5 if jacket else 0.0
        cv.capsule(sh, e, 6.6 + pf, 6.0 + pf, shirt)
        cv.capsule(e, w, 6.0 + pf, 5.4 + pf * 0.6, shirt)
        if jacket:
            if ch["shirt_detail"] == "ferrari":
                jacket_sleeve_patches(cv, ch, J, side, name)
            cv.capsule(lerp(e, w, 0.82), w, 5.0, 4.8, mix(ch["shirt_shade"], "#000000", 0.2))
        else:
            cv.line([lerp(e, w, 0.9), w], 3.4, ch["shirt_shade"], round_caps=False)
    else:
        cv.capsule(e, w, 4.5, 4.0, skin)
        if cv.pass_ != 1:
            cv.capsule(lerp(sh, e, 0.45), e, 4.8, 4.5, skin, ol=False)
        cv.capsule(sh, lerp(sh, e, 0.62), 7.4, 7.0, shirt)
    if part == "all":
        cv.circle(hd, 4.9, skin)
    if cv.pass_ == 2:                 # soft crease under the shoulder so the arm still reads against the body
        dx, dy = e[0] - sh[0], e[1] - sh[1]
        L = math.hypot(dx, dy) or 1.0
        nx, ny = -dy / L, dx / L
        if nx * side > 0:
            nx, ny = -nx, -ny           # normal pointing towards the body
        rr = (7.2 if not long_sl else (6.6 + (1.5 if jacket else 0)))
        a0 = (sh[0] + dx * 0.42 + nx * rr * 0.92, sh[1] + dy * 0.42 + ny * rr * 0.92)
        a1 = (e[0] + nx * rr * 0.85, e[1] + ny * rr * 0.85)
        col = mix(cv.ol, shirt, 0.25)
        cv.line([a0, a1], 1.25, col)


# ---- head ----------------------------------------------------------------------------------
def head_xf(J):
    HC, psi = J["HC"], J["psi"]
    return lambda x, y: rot((HC[0] + x * HSC, HC[1] + y * HSC), HC, psi)


def head_outline(n=34):
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        s = math.sin(t)
        pts.append((12.4 * math.cos(t) * (1 - 0.30 * max(0, s) ** 2), -1.0 + 15.2 * s))
    return pts


def draw_hair_back(cv, ch, J):
    hp = head_xf(J)
    if ch["hood"]:
        cv.poly([hp(x, y) for x, y in ell_pts(0, -1.5, 19.5, 21.5)], ch["shirt_shade"])
        cv.poly([hp(x, y) for x, y in ell_pts(0, -1.5, 16.5, 18.5)], mix(ch["shirt_shade"], "#000000", 0.35), ol=False)
        return
    if ch["hair_style"] == "bald":
        return
    if ch["hair_style"] == "long":                          # falls behind the ears to the shoulders
        cv.poly([hp(x, y) for x, y in [(-12, -16), (12, -16), (17, -4), (17.5, 18), (10, 21), (-10, 21),
                                       (-17.5, 18), (-17, -4)]], ch["hair_shade"])
    if ch["hat"] == "none":
        cv.poly([hp(x, y) for x, y in ell_pts(0, -6.5, 14.6, 13.5)], ch["hair"])


def eye_shape(cv, ch, hp, cx, cy, kind, turn):
    E = ch["eyes"]
    px = turn * 1.3
    if kind in ("open", "look", "wide", "down", "half"):
        rx, ry = (3.0, 3.0) if kind == "wide" else (2.4, 2.5)
        if kind == "half":
            ry = 2.0
        cv.poly([hp(cx + x, cy + y) for x, y in ell_pts(0, 0, rx, ry)], "#ffffff", ol=False)
        ex = px * (1.7 if kind == "look" else 1.0)
        ey = 0.9 if kind == "down" else 0
        cv.poly([hp(cx + ex + x, cy + ey + y) for x, y in ell_pts(0, 0, 1.5, 1.5)], E, ol=False)
        cv.poly([hp(cx + ex - 0.5 + x, cy + ey - 0.7 + y) for x, y in ell_pts(0, 0, 0.55, 0.55)], "#ffffff", ol=False)
        if kind == "half":
            cv.line([hp(cx - 3.4, cy - 1.8), hp(cx + 3.4, cy - 1.8)], 1.5, E)
    elif kind == "happy":
        cv.line([hp(cx - 3.2, cy + 1.3), hp(cx - 1.4, cy - 1.2), hp(cx + 1.4, cy - 1.2), hp(cx + 3.2, cy + 1.3)], 1.6, E)
    elif kind in ("closed", "blink"):
        cv.line([hp(cx - 3.2, cy + 0.4), hp(cx, cy + 1.4), hp(cx + 3.2, cy + 0.4)], 1.5, E)
    elif kind == "dizzy":
        for sgn in (1, -1):
            cv.line([hp(cx - 2.6, cy - 2.4 * sgn), hp(cx + 2.6, cy + 2.4 * sgn)], 1.4, E)


def draw_head(cv, ch, J, p):
    hp = head_xf(J)
    K, KS = ch["skin"], ch["skin_shade"]
    turn = p["turn"]
    tx = turn * 2.6                                       # features slide towards the facing side
    cv.capsule(J["neck0"], hp(0, 11), 5.2, 5.2, ch["skin_shade"])
    for sx in (-1, 1):
        cv.poly([hp(sx * 12.0 + x, 1.0 + y) for x, y in ell_pts(0, 0, 2.9, 4.4)], KS if sx > 0 else K)
    outline = head_outline()
    cv.poly([hp(x, y) for x, y in outline], K)
    hpts = [hp(x, y) for x, y in outline]
    if ch["stubble"]:
        cv.clipped(hpts, lambda c: c.poly([hp(-13, 1.5), hp(-8.5, 3.8), hp(-4.5, 6.2), hp(0, 6.6), hp(4.5, 6.2),
                                           hp(8.5, 3.8), hp(13, 1.5), hp(13, 18), hp(-13, 18)],
                                          ch["stubble_color"], ol=False))
    cv.clipped(hpts, lambda c: c.poly([hp(7, -16), hp(14, -16), hp(14, 18), hp(9, 18)], ch["skin_shade"], ol=False))
    for sx in (-1, 1):
        cv.poly([hp(sx * 8.0 + tx * 0.6 + x, 5.2 + y) for x, y in ell_pts(0, 0, 3.0, 1.8)],
                mix(K, "#ff6b6b", 0.22), ol=False)
    cv.line([hp(tx + 0.2, 1.6), hp(tx + 1.4, 5.0), hp(tx - 0.5, 5.6)], 1.15, ch["skin_dark"])
    m = p["mouth"]
    mx, my = tx * 0.9, 9.6
    M = ch["mouth"]
    if m == "smile":
        cv.line([hp(mx - 4.2, my - 0.8), hp(mx - 2.0, my + 0.9), hp(mx + 2.0, my + 0.9), hp(mx + 4.4, my - 1.2)], 1.5, M)
    elif m == "grin":
        cv.poly([hp(mx - 5.0, my - 1.4), hp(mx - 3, my + 2.2), hp(mx, my + 3.0), hp(mx + 3, my + 2.2), hp(mx + 5.2, my - 1.6)],
                "#ffffff", ow=1.1)
        cv.line([hp(mx - 4.5, my - 0.4), hp(mx + 4.5, my - 0.4)], 0.9, "#c9c9c9")
    elif m == "open":
        cv.poly([hp(mx + x, my + 1.6 + y) for x, y in ell_pts(0, 0, 3.7, 3.1)], M, ow=1.1)
        cv.poly([hp(mx + x, my + 3.0 + y) for x, y in ell_pts(0, 0, 2.1, 1.1)], "#d9606a", ol=False)
    elif m == "o":
        cv.poly([hp(mx + x, my + 1.8 + y) for x, y in ell_pts(0, 0, 2.2, 2.7)], M, ow=1.0)
    elif m == "flat":
        cv.line([hp(mx - 3.4, my + 0.6), hp(mx + 3.4, my + 0.6)], 1.4, M)
    elif m == "frown":
        cv.line([hp(mx - 4.0, my + 2.2), hp(mx - 1.8, my + 0.6), hp(mx + 1.8, my + 0.6), hp(mx + 4.0, my + 2.2)], 1.5, M)
    elif m == "laugh":
        cv.poly([hp(mx - 5.6, my - 1.8), hp(mx - 4.2, my + 3.4), hp(mx, my + 5.2), hp(mx + 4.2, my + 3.4), hp(mx + 5.8, my - 2.0)],
                M, ow=1.1)
        cv.poly([hp(mx + x, my + 4.0 + y) for x, y in ell_pts(0, 0, 2.6, 1.1)], "#d9606a", ol=False)
        cv.line([hp(mx - 5.0, my - 1.1), hp(mx + 5.0, my - 1.1)], 1.6, "#ffffff")
    elif m == "yell":
        cv.poly([hp(mx - 4.8, my - 0.6), hp(mx - 4.0, my + 4.0), hp(mx, my + 5.0), hp(mx + 4.0, my + 4.0), hp(mx + 4.8, my - 0.6)],
                M, ow=1.1)
        cv.line([hp(mx - 4.2, my + 0.2), hp(mx + 4.2, my + 0.2)], 1.5, "#ffffff")
    elif m == "smirk":
        cv.line([hp(mx - 3.4, my + 0.6), hp(mx, my + 1.0), hp(mx + 4.2, my - 1.4)], 1.5, M)
    g = ch["glasses"]
    ex, ey = 6.0, -1.8
    for sx in (-1, 1):
        eye_shape(cv, ch, hp, sx * ex + tx, ey, p["eyes"], turn)
    b = p["brows"]
    for sx in (-1, 1):
        yi = yo = -8.4
        if b == "up":
            yi = yo = -10.2
        elif b == "worried":
            yi, yo = -10.6, -8.0
        elif b == "sad":
            yi, yo = -11.4, -7.4
        elif b == "angry":
            yi, yo = -6.6, -9.4
        x1, x2 = sx * 2.3 + tx, sx * 10.0 + tx
        cv.poly([hp(x1, yi - 0.6), hp(x2, yo - 1.2), hp(x2, yo + 1.1), hp(x1, yi + 1.5)], ch["brow"], ol=False)
    if g in ("octagon", "round", "square"):
        GC = ch["glasses_color"]
        for sx in (-1, 1):
            cxl = sx * ex + tx
            if g == "round":
                pts = [hp(cxl + x, ey + y) for x, y in ell_pts(0, 0, 6.0, 5.8, n=26)]
            else:
                a, b2, c = 6.2, 5.4, 2.6
                pts = [hp(cxl + x, ey + y) for x, y in [(-a + c, -b2), (a - c, -b2), (a, -b2 + c), (a, b2 - c),
                                                      (a - c, b2), (-a + c, b2), (-a, b2 - c), (-a, -b2 + c)]]
            cv.line(pts + [pts[0]], 1.35, GC, round_caps=False)
            cv.line([hp(cxl - 3.8, ey - 2.4), hp(cxl - 1.2, ey - 4.2)], 0.9, "#ffffff")
        cv.line([hp(tx - 0.5, ey - 0.8), hp(tx + 0.5, ey - 0.8)], 1.3, GC)
        cv.line([hp(-12.2, ey - 0.8), hp(-12.0 + tx, ey - 0.8)], 1.1, GC)
        cv.line([hp(12.2, ey - 0.8), hp(12.0 + tx, ey - 0.8)], 1.1, GC)
    if ch["hood"]:
        rim = []
        edge = []
        for i in range(25):
            t = math.radians(200 + i * (140 / 24))
            rim.append(hp(16.4 * math.cos(t), -1.0 + 18.5 * math.sin(t)))
            edge.append(hp(14.6 * math.cos(t), -1.0 + 16.6 * math.sin(t)))
        cv.line(rim, 6.4, ch["shirt"])
        cv.line(edge, 1.1, ch["shirt_light"])
    draw_hair_front(cv, ch, hp, tx)
    if ch["hat"] == "cap":
        draw_cap(cv, ch, hp, tx)


def draw_hair_front(cv, ch, hp, tx):
    if ch["hair_style"] == "bald":
        return
    H_, HS, HL = ch["hair"], ch["hair_shade"], ch["hair_light"]
    t = tx * 0.5
    # straight, tousled fringe: a few sharp strands of different lengths, swept across the forehead
    fringe = [(13.4, -3.0), (12.8, -9.0), (9.8, -11.6), (7.4, -8.2), (4.6, -12.2), (1.8, -9.2), (-1.2, -12.8),
              (-4.4, -8.0), (-7.6, -11.8), (-10.6, -9.4), (-13.0, -9.0), (-13.4, -3.0)]
    if ch["hood"]:
        dome = [(-13.6, -4), (-14.0, -10), (-11, -16.5), (0, -19), (11, -16.5), (14.0, -10), (13.6, -4)]
        pts = [hp(x + t, y) for x, y in dome + fringe]
        cv.poly(pts, H_)
        cv.clipped(pts, lambda c: c.line([hp(-6 + t, -13.5), hp(-1, -15.8), hp(5, -14.6)], 1.4, HL))
        return
    top = [(-14.4, -11), (-14.8, -13), (-12.6, -19), (-7.5, -23), (-1.0, -24.6), (5.0, -24.0), (10.0, -21.0),
           (13.6, -16.0), (14.8, -12.0), (14.2, -11)]
    if ch["hat"] != "none":
        top = [(-14.4, -11), (-14.6, -12.5), (-12, -16), (0, -17.5), (12, -16), (14.6, -12.5), (14.2, -11)]
    tufts = [] if ch["hat"] != "none" else [[(-6.0, -23.2), (-2.5, -27.6), (1.5, -24.0)], [(3.0, -24.0), (8.5, -26.6), (9.5, -21.5)]]
    dome = [hp(x + t, y) for x, y in top]
    tuft_pts = [[hp(x + t, y) for x, y in tf] for tf in tufts]
    cv.poly(dome, None)
    for tp in tuft_pts:
        cv.poly(tp, None)
    cv.poly(dome, H_, ol=False)
    for tp in tuft_pts:
        cv.poly(tp, H_, ol=False)
    allpts = [hp(x + t, y) for x, y in [(-14.4, -14), (14.4, -14)] + fringe]
    cv.poly(allpts, H_, ol=False)
    cv.line([hp(x + t, y) for x, y in fringe], 2 * OW, cv.ol, round_caps=False)
    cv.poly(allpts, H_, ol=False)
    cv.clipped(dome, lambda c: c.poly([hp(3, -30), hp(20, -30), hp(20, -6), hp(8, -9), hp(6, -16)], HS, ol=False))
    cv.clipped(allpts, lambda c: c.poly([hp(3, -16), hp(16, -16), hp(16, -2), hp(9, -3), hp(5, -10)], HS, ol=False))
    # straight highlight strands
    cv.line([hp(-9 + t, -17), hp(-4.5, -21.5)], 1.3, HL)
    cv.line([hp(-2 + t, -20.5), hp(4, -22)], 1.3, HL)
    cv.line([hp(-3 + t, -11.5), hp(1, -10.5)], 1.1, HL)
    for sx in (-1, 1):                            # short sideburns
        cv.poly([hp(sx * 13.0, -6), hp(sx * 12.4, 3.0), hp(sx * 11.0, 3.0), hp(sx * 11.0, -6)], H_, ol=False)


def draw_cap(cv, ch, hp, tx):
    C = ch["hat_color"]
    CS, CL = shade(C, 0.72), shade(C, 1.3)
    dome = [(-14.6, -6.5), (-14.0, -13), (-10, -20), (-3, -24), (4, -24.2), (10.5, -20.5), (14.2, -13.5), (14.8, -6.5)]
    cv.poly([hp(x + tx * 0.4, y) for x, y in dome + [(0, -5.0)]], C)
    cv.poly([hp(x + tx * 0.4, y) for x, y in [(-14.6, -6.5), (14.8, -6.5), (14.8, -9.0), (-14.6, -9.0)]], CS, ol=False)
    cv.poly([hp(x + tx * 0.4, y) for x, y in [(4, -7.0), (22, -6.2), (24, -3.6), (12, -3.8), (2, -4.8)]], CS)
    cv.line([hp(-6, -21), hp(0, -22.8), hp(5, -21.8)], 1.7, CL)
    cv.circle(hp(1.0 + tx * 0.4, -15), 2.4, ch["accent"], ow=1.0)



# ---------------------------------------------------------------- umbrella
UMB_RED, UMB_BLK = "#d8262c", "#1e1e24"


def umbrella_parts(cx, cy, T, inside_out=False, radius=38.0, rise=22.0):
    """Canopy centred (rim middle) at (cx, cy); T maps design points to the final position."""
    parts = []
    n = 5
    ang = [math.pi * k / n for k in range(n + 1)]
    rim = [(cx + radius * math.cos(t), cy) for t in ang]
    sign = 1 if inside_out else -1              # inside out: the dome flips downwards
    tip = (cx, cy + sign * (rise + 3))
    dome = [(cx + radius * math.cos(t), cy + sign * rise * math.sin(t)) for t in [math.pi * i / 24 for i in range(25)]]
    edge = []
    for k in range(n):
        x0, x1 = rim[k][0], rim[k + 1][0]
        for j in range(1, 6):
            tt = j / 6.0
            edge.append((x0 + (x1 - x0) * tt, cy + 3.2 * math.sin(math.pi * tt) * (-sign)))
    outline = [T(p) for p in dome] + [T(p) for p in reversed(edge)]
    for k in range(n):
        if k % 2 == 1:
            pts = [tip, rim[k]] + [(cx + radius * math.cos(t), cy + sign * rise * math.sin(t))
                                   for t in [ang[k] + (ang[k + 1] - ang[k]) * i / 6 for i in range(7)]]
            parts.append((None, [T(p) for p in pts], UMB_BLK))
    ribs = [[T(tip), T(rim[k])] for k in range(n + 1)]
    return outline, parts, ribs, T(tip)


def paint_umbrella(cv, cx, cy, T, inside_out, shaft, radius=38.0, rise=22.0):
    outline, parts, ribs, tip = umbrella_parts(cx, cy, T, inside_out, radius, rise)
    cv.line(shaft, 2.8 + 2 * OW, cv.ol)
    cv.line(shaft, 2.8, "#3a3a44")
    cv.poly(outline, UMB_RED)
    for _, pts, col in parts:
        cv.clipped(outline, lambda c, pts=pts, col=col: c.poly(pts, col, ol=False))
    for rb in ribs:
        cv.line(rb, 0.8, "#7d1519", round_caps=False)
    cv.circle(tip, 1.9, "#ffd23f", ow=1.0)


def draw_umbrella(cv, hand, tilt_deg=0.0, inside_out=False, canopy_h=64.0):
    """Umbrella held at `hand`; the canopy sits above and slightly towards the head."""
    off = 17.0
    cx, cy = hand[0] - off, hand[1] - canopy_h
    axis = math.degrees(math.atan2(off, canopy_h))
    T = lambda p: rot(rot(p, (cx, cy), axis), hand, tilt_deg)
    low = rot((hand[0] + 0.5, hand[1] + 13), hand, tilt_deg)
    hk = rot((hand[0] + 5.0, hand[1] + 13), hand, tilt_deg)
    shaft = [T((cx, cy - 1)), rot(hand, hand, 0), low, hk]
    shaft = [T((cx, cy - 1)), hand, low, hk] if tilt_deg == 0 else [T((cx, cy - 1)), hand, low, hk]
    paint_umbrella(cv, cx, cy, T, inside_out, shaft)


def render_umbrella_frame(angle, inside_out, scale, size_u=96):
    """A loose umbrella for the flying/landing sprite, rotated by `angle` degrees."""
    cv = Canvas(scale, size=(int(size_u * scale * SS), int(size_u * scale * SS)))
    cv.ol = "#1d1420"
    c = (size_u / 2.0, size_u / 2.0)
    T = lambda p: rot(p, c, angle)
    cx, cy = c[0], c[1] - 4
    shaft = [T((cx, cy - 1)), T((cx, cy + 26)), T((cx + 5, cy + 26))]
    paint_umbrella(cv, cx, cy, T, inside_out, shaft, radius=36.0, rise=20.0)
    im = cv.im.resize((int(size_u * scale), int(size_u * scale)), Image.LANCZOS)
    r, g, b, a = im.split()
    a = a.point(lambda v: 255 if v >= 110 else 0)
    return Image.merge("RGBA", (r, g, b, a))


UMB_ANGLES = [i * 30 for i in range(12)]


def render_umbrella_sheet(height_px):
    scale = height_px / 300.0
    fs = int(96 * scale)
    sheet = Image.new("RGBA", (fs * len(UMB_ANGLES), fs * 2), (0, 0, 0, 0))
    for row, inside in enumerate((False, True)):
        for i, a in enumerate(UMB_ANGLES):
            sheet.paste(render_umbrella_frame(a, inside, scale), (i * fs, row * fs))
    return sheet, {"frame": fs, "cols": len(UMB_ANGLES)}


# ---- props & fx ----------------------------------------------------------------------------
GUITAR_ANG = math.radians(36)


def guitar_geometry(H):
    B = add(H, (-2, -22))
    d = (math.cos(GUITAR_ANG), -math.sin(GUITAR_ANG))
    nrm = (math.sin(GUITAR_ANG), math.cos(GUITAR_ANG))
    return B, d, nrm


def prop_guitar(cv, ch, J):
    B, d, nrm = guitar_geometry(J["H"])
    BODY, DARK, NECK_C = "#cf7a2a", "#8f4d1a", "#5e3519"
    deg = math.degrees(-GUITAR_ANG)
    low = add(B, mul(d, -2))
    cv.poly(ell_pts(low[0], low[1], 17, 14.5, deg), BODY)
    up = add(B, mul(d, 17))
    cv.poly(ell_pts(up[0], up[1], 12, 11, deg), BODY)
    cv.poly(ell_pts(B[0] + d[0] * 7, B[1] + d[1] * 7, 8, 8), BODY, ol=False)
    cv.clipped(ell_pts(low[0], low[1], 17, 14.5, deg),
               lambda c: c.poly(ell_pts(low[0] + 9, low[1] + 8, 15, 12), DARK, ol=False))
    cv.poly(ell_pts(B[0] + d[0] * 5, B[1] + d[1] * 5, 4.5, 4.5), "#2a1608", ol=False)
    neck_end = add(B, mul(d, 66))
    n0 = add(B, mul(d, 26))
    cv.capsule(n0, neck_end, 3.2, 3.0, NECK_C)
    cv.poly([add(neck_end, mul(d, 2)), add(add(neck_end, mul(d, 14)), mul(nrm, -4)),
             add(add(neck_end, mul(d, 14)), mul(nrm, 4.5)), add(neck_end, mul(nrm, 3.4))], "#3a2410")
    for t in (0.35, 0.6, 0.85):
        q = lerp(n0, neck_end, t)
        cv.line([add(q, mul(nrm, -3)), add(q, mul(nrm, 3))], 0.9, "#c9c9c9")
    bridge = add(B, mul(d, -6))
    cv.line([add(bridge, mul(nrm, -5)), add(bridge, mul(nrm, 5))], 1.8, "#e9d9b0")
    cv.line([add(J["S"], (-14, 4)), add(B, mul(d, -10))], 2.0, "#7a2e1c")


def prop_mug(cv, ch, hand, a):
    c = add(hand, (2, -9))
    cv.poly([add(c, (-7, -8)), add(c, (7, -8)), add(c, (6, 8)), add(c, (-6, 8))], "#f6f6f6")
    cv.poly([add(c, (-6.2, -7)), add(c, (6.2, -7)), add(c, (6.2, -5)), add(c, (-6.2, -5))], "#5a3318", ol=False)
    cv.line([add(c, (7.2, -4)), add(c, (11, -2)), add(c, (7, 3))], 2.0, "#f6f6f6")
    dx = 2 if a % 2 else -2
    for off in (-3, 2):
        cv.line([add(c, (off, -12)), add(c, (off + dx, -17)), add(c, (off - dx, -22))], 1.4, "#e8e8f0")


def prop_phone(cv, ch, hand, a):
    c = add(hand, (0, -12))
    cv.poly([add(c, (-7, -13)), add(c, (7, -13)), add(c, (7, 13)), add(c, (-7, 13))], "#2b303c")
    cv.poly([add(c, (-5.4, -10.5)), add(c, (5.4, -10.5)), add(c, (5.4, 10.5)), add(c, (-5.4, 10.5))], "#86d4ff", ol=False)
    for i in range(3):
        yy = -8 + ((i * 7 + a * 5) % 18)
        cv.line([add(c, (-3.8, yy)), add(c, (3.8, yy))], 1.5, "#ffffff", False)


def prop_ball(cv, pos):
    cv.circle(pos, 9, "#ffffff")
    cv.poly(ell_pts(pos[0], pos[1], 3.0, 3.0, n=5), "#2a2a30", ol=False)
    for i in range(5):
        t = math.radians(72 * i - 90)
        cv.line([(pos[0] + 3.6 * math.cos(t), pos[1] + 3.6 * math.sin(t)),
                 (pos[0] + 8.5 * math.cos(t), pos[1] + 8.5 * math.sin(t))], 1.1, "#2a2a30", False)


def fx_draw(cv, name, x, y):
    OL = cv.ol
    if name == "heart":
        pts = []
        for i in range(30):
            t = 2 * math.pi * i / 30
            pts.append((x + 0.55 * 16 * math.sin(t) ** 3,
                        y - 0.55 * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t))))
        cv.poly(pts, "#ff5c7a")
    elif name == "star":
        pts = []
        for i in range(10):
            rr = 9 if i % 2 == 0 else 4
            t = math.radians(-90 + i * 36)
            pts.append((x + rr * math.cos(t), y + rr * math.sin(t)))
        cv.poly(pts, "#ffe14d")
    elif name == "note":
        stem = [(x + 4, y + 10), (x + 4, y - 8), (x + 11, y - 4)]
        cv.line(stem, 3.4, OL)
        cv.line(stem, 1.4, "#ffd23f")
        cv.poly(ell_pts(x, y + 11, 5.2, 3.8, -20), "#ffd23f")
    elif name in ("z", "Z"):
        s = 7 if name == "z" else 10
        pts = [(x - s, y - s), (x + s, y - s), (x - s, y + s), (x + s, y + s)]
        cv.line(pts, 4.6, OL)
        cv.line(pts, 2.6, "#bfe3ff")
    elif name == "drop":
        cv.poly([(x, y - 9), (x + 5.5, y + 2), (x + 3, y + 7), (x - 3, y + 7), (x - 5.5, y + 2)], "#7fc8ff")
    elif name == "rain":
        cv.line([(x, y), (x - 2.2, y + 7.5)], 2.0, "#8fd0ff")
    elif name == "wind":
        cv.line([(x, y), (x - 26, y + 1), (x - 33, y - 5)], 2.4, "#ffffff")
        cv.line([(x + 6, y + 9), (x - 14, y + 9)], 2.0, "#e6f3ff")
    elif name.startswith("cloud"):
        k = float(name[5:] or 100) / 100.0
        for j in range(15):                       # fixed pseudo-random puffs filling an ellipse, biggest first
            a = j * 2.399963
            rr = math.sqrt((j + 0.5) / 15)
            px_, py_ = x + 40 * k * rr * math.cos(a), y + 100 * k * rr * math.sin(a)
            rad = (24 - j * 0.8) * k
            col = "#f1f1f6" if math.sin(a) < 0.3 else "#d9dbe8"
            cv.circle((px_, py_), max(1.5, rad), col, ow=OW * (0.6 + 0.4 * k))
    elif name.startswith("puff"):
        r = float(name[4:] or 20)
        for dx, dy, k in ((0, 0, 1.0), (-0.75, 0.25, 0.8), (0.75, 0.2, 0.82), (-0.35, -0.7, 0.75), (0.45, -0.65, 0.72),
                          (-0.3, 0.75, 0.7), (0.4, 0.8, 0.72)):
            cv.circle((x + dx * r, y + dy * r), r * k, "#f1f1f6")
        cv.circle((x - r * 0.25, y - r * 0.2), r * 0.45, "#ffffff")
    elif name == "tear":
        cv.poly([(x, y - 7), (x + 4, y + 1), (x + 2.2, y + 6), (x - 2.2, y + 6), (x - 4, y + 1)], "#8fd6ff")
    elif name == "anger":
        for dx, dy in ((-1, 1), (1, 1)):
            pass
        pts = [(x - 7, y - 2), (x - 2, y - 2), (x - 2, y - 7), (x + 2, y - 7), (x + 2, y - 2), (x + 7, y - 2),
               (x + 7, y + 2), (x + 2, y + 2), (x + 2, y + 7), (x - 2, y + 7), (x - 2, y + 2), (x - 7, y + 2)]
        cv.poly(pts, "#ff4a3d")
    elif name == "sparkle":
        pts = []
        for i in range(8):
            rr = 8 if i % 2 == 0 else 2.2
            t = math.radians(-90 + i * 45)
            pts.append((x + rr * math.cos(t), y + rr * math.sin(t)))
        cv.poly(pts, "#fff6a8")
    elif name == "sweat":
        cv.poly([(x, y - 8), (x + 4.5, y + 1), (x + 2.5, y + 6), (x - 2.5, y + 6), (x - 4.5, y + 1)], "#bfe9ff")
    elif name == "!":
        cv.poly([(x - 3.5, y - 11), (x + 3.5, y - 11), (x + 2, y + 3), (x - 2, y + 3)], "#ffd23f")
        cv.circle((x, y + 8), 2.8, "#ffd23f")


def render_figure(ch, p, scale):
    """Render one pose at `scale` pixels per unit (supersampled, then smoothed)."""
    cv = Canvas(scale)
    cv.ol = ch["outline"]
    J = solve(p)
    lowest = -1e9
    for name, side in (("L", -1), ("R", 1)):
        for q in shoe_local(side, J["shin_ang" + name], J["ank" + name], SHOE):
            lowest = max(lowest, q[1])
    cv.sy = (GROUND - (lowest + 1.0) + p["lift"]) if p["ground"] else p["lift"]

    props = dict(p["props"])
    if "guitar" in props:
        B, d, _ = guitar_geometry(J["H"])
        neck_hand = add(B, mul(d, 26 + 0.82 * 40))
        strum = add(add(B, mul(d, 2)), (0, 3 + 4 * (props["guitar"] % 2)))
        p = dict(p, handR=sub(neck_hand, J["S"]), handL=sub(strum, J["S"]))
        J = solve(p)

    umb = props.get("umbrella")
    if umb is not None:
        tilt, inside, two = umb
        hand = (J["S"][0] + 25, J["S"][1] + 10) if not two else (J["S"][0] + 14, J["S"][1] + 6)
        p = dict(p, handR=sub(hand, J["S"]))
        if two:
            p["handL"] = sub((hand[0] - 3, hand[1] + 7), J["S"])
        J = solve(p)

    draw_hair_back(cv, ch, J)
    order = (("L", -1), ("R", 1))
    if p["legL"][0] > p["legR"][0]:
        order = (("R", 1), ("L", -1))
    for name, side in order:
        draw_leg(cv, ch, J, side, name)
    draw_pelvis(cv, ch, J)
    cv.pass_ = 1                                   # merge torso + arms: outlines first ...
    draw_torso(cv, ch, J)
    draw_arm(cv, ch, J, -1, "L")
    draw_arm(cv, ch, J, 1, "R")
    cv.pass_ = 2                                   # ... then fills, so no seam at the shoulders
    draw_torso(cv, ch, J)
    cv.pass_ = 0
    if "guitar" in props:
        prop_guitar(cv, ch, J)
    if umb is not None:
        hnd = J["handR"]
        draw_umbrella(cv, (hnd[0] - 1, hnd[1] - 3), umb[0], umb[1])
    cv.pass_ = 2
    draw_arm(cv, ch, J, -1, "L", "upper")
    draw_arm(cv, ch, J, 1, "R", "upper")
    cv.pass_ = 0
    draw_arm(cv, ch, J, -1, "L", "fore")
    draw_arm(cv, ch, J, 1, "R", "fore")
    draw_head(cv, ch, J, p)
    if "phone" in props:
        prop_phone(cv, ch, J["handR"], props["phone"])
    if "mug" in props:
        prop_mug(cv, ch, J["handR"], props["mug"])
    if "tea" in props:
        prop_mug(cv, ch, J["handL"], props["tea"])
    cv.sy = 0.0
    if "ball" in props:
        bx, by = props["ball"]
        prop_ball(cv, (bx + FXD[0], by + FXD[1]))
    for name, x, y in p["fx"]:
        fx_draw(cv, name, x + FXD[0], y + FXD[1])

    im = cv.im.resize((int(FW * scale), int(FH * scale)), Image.LANCZOS)
    r, g, b, a = im.split()
    a = a.point(lambda v: 255 if v >= 110 else 0)          # hard edge: the window uses a colour key
    return Image.merge("RGBA", (r, g, b, a))



SIZES = {"Small": 161}      # px per 300-unit frame = 0.537 px/unit: the old "Small" figure height (~125px)


def frame_boxes(ch, height_px, boxes=None):
    """Pass 1: union of every frame's content box over all outfits (so every outfit shares ONE atlas layout)."""
    scale = height_px / FH
    fw, fh = int(FW * scale), int(FH * scale)
    boxes = boxes if boxes is not None else {}
    for name in ANIMATIONS:
        for i, (p, ms) in enumerate(ANIMATIONS[name]):
            bb = render_figure(ch, p, scale).getchannel("A").getbbox() or (0, 0, 1, 1)
            bb = (max(0, bb[0] - 1), max(0, bb[1] - 1), min(fw, bb[2] + 1), min(fh, bb[3] + 1))
            o = boxes.get((name, i))
            boxes[(name, i)] = bb if o is None else (min(o[0], bb[0]), min(o[1], bb[1]), max(o[2], bb[2]), max(o[3], bb[3]))
    return boxes


def layout(boxes):
    """Shelf-pack the union boxes. Returns ({(name,i): (x, y)}, (W, H))."""
    items = sorted(boxes.items(), key=lambda kv: (-(kv[1][3] - kv[1][1]), kv[0]))
    total = sum((b[2] - b[0]) * (b[3] - b[1]) for _, b in items)
    width = max(max(b[2] - b[0] for _, b in items), int((total * 1.15) ** 0.5))
    x = y = shelf = 0
    pos = {}
    for key, b in items:
        w, h = b[2] - b[0], b[3] - b[1]
        if x + w > width:
            x, y, shelf = 0, y + shelf, 0
        pos[key] = (x, y)
        x += w
        shelf = max(shelf, h)
    return pos, (width, y + shelf)


def render_sheet(ch, height_px, boxes, pos, size):
    """Renders one outfit into the shared atlas layout. Returns (image, meta)."""
    scale = height_px / FH
    fw, fh = int(FW * scale), int(FH * scale)
    meta = {"frame_w": fw, "frame_h": fh, "ground": int(round(GROUND * scale)),
            "body_w": int(round(64 * scale)), "anims": {}, "atlas": list(size)}
    atlas = Image.new("RGBA", size, (0, 0, 0, 0))
    for name in ANIMATIONS:
        meta["anims"][name] = {"ms": [ms for _, ms in ANIMATIONS[name]], "rects": [None] * len(ANIMATIONS[name])}
        for i, (p, ms) in enumerate(ANIMATIONS[name]):
            bb = boxes[(name, i)]
            im = render_figure(ch, p, scale).crop(bb)
            px, py = pos[(name, i)]
            atlas.paste(im, (px, py))
            meta["anims"][name]["rects"][i] = [px, py, im.width, im.height, bb[0], bb[1]]
    return atlas, meta


from anim_defs import ANIMATIONS  # noqa: E402  (animation tables live in anim_defs.py)
