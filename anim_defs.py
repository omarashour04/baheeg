"""anim_defs.py - every animation of the buddy, built from keyframes that are tweened (smooth in-betweens).

Pose angles: legs/arms are measured from "straight down"; legs: + = forward (right, he faces right).
Arms: + = outward for each side (use sw_arm() when you mean 'forward/back').  fx / ball coordinates use the
old 200x280 design space (sprite_art shifts them into the padded frame).
"""
import math

import sprite_art as sa
from sprite_art import pose, add, sub, THIGH, SHIN, TORSO

NUM = ("dx", "dy", "lean", "head", "turn", "nod", "lift")
TUP = ("legL", "legR", "armL", "armR")


def smooth(t):
    return t * t * (3 - 2 * t)


def lerp_pose(a, b, t):
    p = dict(a if t < 0.5 else b)
    for k in NUM:
        p[k] = a[k] + (b[k] - a[k]) * t
    for k in TUP:
        p[k] = tuple(x + (y - x) * t for x, y in zip(a[k], b[k]))
    for k in ("handL", "handR"):
        if a[k] is not None and b[k] is not None:
            p[k] = tuple(x + (y - x) * t for x, y in zip(a[k], b[k]))
    return p


def seq(keys, ms, loop=True):
    """keys: [(pose, frames_to_next), ...]. Returns [(pose, ms)] with eased in-betweens."""
    out = []
    n = len(keys)
    for i, (pa, cnt) in enumerate(keys):
        last = i == n - 1
        if last and not loop:
            out.append((pa, ms))
            break
        pb = keys[(i + 1) % n][0]
        for k in range(cnt):
            out.append((lerp_pose(pa, pb, smooth(k / cnt)) if k else dict(pa), ms))
    return out


def proc(n, fn, ms):
    """n procedurally computed frames; fn(phase 0..1, index) -> pose."""
    return [(fn(i / n, i), ms) for i in range(n)]


def S(t):
    return math.sin(2 * math.pi * t)


def C(t):
    return math.cos(2 * math.pi * t)


def crouch(c, sp=4.0, f=0.0):
    """leg angles for bending the knees by c degrees (knees forward, feet stay under the hips)."""
    return dict(legL=(c - sp + f, -c * 1.04 - sp * 0.3), legR=(c + sp + f, -c * 1.04 + sp * 0.3))


def stand(c=0.0, sp=3.0):
    return crouch(c, sp)


def fwd(side, f, bend=0.0):
    """arm swinging forward (+x) by f degrees with the forearm bent forward by `bend`."""
    return (side * f, side * (f + bend))


REST = dict(armL=(6, 8), armR=(6, 8))

# ------------------------------------------------------------------ walk
def walk_pose(ph, **kw):
    th = 2 * math.pi * ph

    def leg(t):
        thigh = 27 * math.sin(t)
        swing = max(0.0, math.cos(t))
        return (thigh, thigh - (7 + 52 * swing ** 1.4))

    f = 20 * math.sin(th)                    # right arm forward when the LEFT leg is forward
    fR, fL = -f, f
    bR, bL = 6 + 10 * max(0, fR / 20), 6 + 10 * max(0, fL / 20)
    d = dict(turn=0.9, lean=5, nod=-0.9 * abs(math.cos(th)), head=-1.5 + 1.5 * math.sin(th * 2),
             legR=leg(th), legL=leg(th + math.pi), armR=fwd(1, fR, bR), armL=fwd(-1, fL, bL), mouth="smile")
    d.update(kw)
    return pose(**d)


WALK_N = 8


def walk_frames(**kw):
    return proc(WALK_N, lambda t, i: walk_pose(t, **kw), 90)


# ------------------------------------------------------------------ idle / look
def idle_pose(t, i):
    eyes = "blink" if i == 9 else ("half" if i in (8, 10) else "open")
    return pose(head=1.4 * S(t), nod=0.8 * S(t + 0.25), lean=0.7 * S(t), eyes=eyes,
                armL=(7 + 1.8 * S(t + 0.4), 10 + 3 * S(t + 0.5)), armR=(7 + 1.8 * S(t + 0.9), 10 + 3 * S(t + 1.0)),
                legL=(-3 - 0.8 * S(t), -1), legR=(3 - 0.8 * S(t), 1), mouth="smile")


LOOK = [(pose(), 3), (pose(eyes="look", turn=1.0, head=5, lean=1), 3), (pose(eyes="look", turn=1.0, head=6, nod=0.8), 3),
        (pose(eyes="look", turn=0.2, head=0), 3), (pose(eyes="look", turn=-0.9, head=-5, lean=-1), 3),
        (pose(eyes="look", turn=-0.9, head=-5), 2), (pose(eyes="blink", turn=-0.4, head=-2), 1)]

# ------------------------------------------------------------------ sit / sleep
SIT = dict(legL=(-76, 62), legR=(76, -62), dy=88)


def sit_pose(t, i):
    eyes = "blink" if i == 5 else ("look" if 7 <= i <= 9 else "open")
    return pose(armL=(24 + S(t), 40), armR=(24 + S(t + 0.3), 40), eyes=eyes, turn=0.9 if eyes == "look" else 0.35,
                head=1.5 * S(t), nod=0.6 * S(t), mouth="smile", **SIT)


def sit_tea_frames():
    low = pose(handL=(-26, 28), eyes="open", mouth="smile", **SIT)
    cup_up = pose(handL=(-10, 5), eyes="closed", mouth="flat", head=-6, nod=-1, **SIT)
    sip = pose(handL=(-9, 3), eyes="happy", mouth="smile", head=-8, nod=-1, **SIT)
    frames = seq([(low, 3), (cup_up, 3), (sip, 4), (cup_up, 2), (low, 2)], 150)
    return [(dict(p, props=[("tea", i // 2)]), ms) for i, (p, ms) in enumerate(frames)]


def sleep_pose(t, i):
    z = i / 10
    fx = [("z", 140, 74 - 14 * z)] if i < 5 else [("z", 140, 74 - 14 * z), ("Z", 160, 54 - 10 * (z - 0.5) * 2)]
    return pose(lean=8.5 + 1.0 * S(t), head=19 + 3 * S(t), eyes="closed", mouth="o" if S(t) > 0 else "flat",
                armL=(24, 40), armR=(24, 40), turn=0.2, fx=fx, **SIT)


# ------------------------------------------------------------------ dance (4 beats, 16 frames)
def dk(c, lean, head, dx, aL, aR, mouth="open", notes=()):
    return pose(lean=lean, head=head, dx=dx, armL=aL, armR=aR, eyes="happy", mouth=mouth, turn=0.55, fx=list(notes),
                **crouch(c))


DANCE = seq([
    (dk(24, 4, 7, -6, (30, 55), (150, 168), notes=[("note", 160, 50)]), 2),
    (dk(4, 0, 0, 0, (90, 100), (90, 100), "grin"), 2),
    (dk(24, -4, -7, 6, (150, 168), (30, 55), notes=[("note", 40, 40)]), 2),
    (dk(4, 0, 0, 0, (90, 100), (90, 100), "grin"), 2),
    (dk(26, 6, 5, -4, (110, 150), (110, 150), notes=[("note", 156, 34)]), 2),
    (dk(2, -3, -5, 0, (168, 172), (168, 172), "grin", [("note", 48, 30)]), 2),
    (dk(26, 3, 4, 4, (60, 110), (60, 110)), 2),
    (dk(6, 0, 0, 0, (95, 105), (95, 105), "grin", [("note", 150, 56)]), 2),
], 110)

# ------------------------------------------------------------------ more dance moves (each loops in 1.6 s)
def dance_disco(t, i):
    sw = S(t)
    a = 125 + 55 * sw
    b = 125 - 55 * sw
    return pose(lean=4 * sw, head=-6 * sw, dx=6 * sw, eyes="happy", mouth="grin", turn=0.55,
                armR=(a, a + 12), armL=(b, b + 12), fx=[("note", 156, 40 - 6 * sw)] if sw > 0.3 else [],
                **crouch(11 + 7 * abs(C(t * 2))))


def dance_bounce(t, i):
    b = S(t * 2)
    pump = 105 + 55 * S(t * 2 + 0.25)
    return pose(lean=2 * S(t), head=5 * b, eyes="happy", mouth="open" if b > 0 else "grin", turn=0.55,
                armL=(pump, pump + 15), armR=(pump, pump + 15), brows="up",
                fx=[("note", 44, 36 - 8 * b)] if b > 0.4 else [], **crouch(16 + 14 * b))


def dance_sway(t, i):
    sw = S(t)
    return pose(lean=8 * sw, head=-9 * sw, dx=11 * sw, eyes="closed" if abs(sw) < 0.25 else "happy", mouth="smile",
                turn=0.5, armL=(150 + 12 * sw, 172), armR=(150 - 12 * sw, 172),
                fx=[("heart", 150, 52 - 10 * sw)] if sw > 0.6 else [], **crouch(7 + 4 * abs(sw)))


def dance_kick(t, i):
    sw = S(t)
    k, k2 = max(0.0, sw), max(0.0, -sw)
    return pose(lean=-3 * sw, head=4 * sw, dx=3 * sw, eyes="happy", mouth="grin", turn=0.55,
                armL=(70 + 50 * k, 90 + 50 * k), armR=(70 + 50 * k2, 90 + 50 * k2),
                legR=(8 + 48 * k, 4 + 18 * k), legL=(8 + 48 * k2, 4 + 18 * k2))

# ------------------------------------------------------------------ misc loops
def wave_pose(t, i):
    return pose(armR=(138 + 7 * S(t * 0.5), 170 + 28 * S(t)), eyes="happy", mouth="open" if S(t) > 0 else "grin", brows="up",
                turn=0.5, lean=1.2 * S(t * 0.5), head=3 * S(t * 0.5 + 0.2), armL=(8 + 2 * S(t), 12))


def talk_keys():
    ms = ["open", "smile", "o", "smile"]
    keys = []
    arms = [(40, 70), (30, 60), (50, 90), (30, 60)]
    for k in range(4):
        keys.append((pose(mouth=ms[k], armR=arms[k], brows="up" if k % 2 == 0 else "normal", head=2 * (-1) ** k,
                          lean=1 - 0.5 * k % 2), 2))
    return seq(keys, 85)


def love_pose(t, i):
    fx = [("heart", 150 + 5 * S(t), 56 - 24 * t), ("heart", 44 - 4 * S(t + .3), 80 - 26 * ((t + 0.5) % 1))]
    return pose(eyes="happy", mouth="grin" if i % 2 == 0 else "smile", armL=(115 + 4 * S(t), 150), armR=(115 + 4 * S(t + .2), 150),
                head=5 * S(t), lean=1.5 * S(t), fx=fx, **crouch(2 + 2 * C(t * 2)))


def dizzy_pose(t, i):
    a = 2 * math.pi * t
    stars = [("star", 100 + 36 * math.cos(a), 46 + 9 * math.sin(a)), ("star", 100 + 36 * math.cos(a + math.pi), 46 + 9 * math.sin(a + math.pi))]
    return pose(eyes="dizzy", mouth="o", head=15 * math.sin(a), lean=7 * math.sin(a), dx=4 * math.sin(a + 1),
                armL=(60 + 14 * math.cos(a), 70), armR=(60 - 14 * math.cos(a), 70),
                legL=(-14 - 6 * math.sin(a), -8), legR=(12 - 6 * math.sin(a), 6), fx=stars)


def guitar_pose(t, i):
    k = (i // 2) % 2
    return pose(props=[("guitar", k)], eyes="happy", mouth="open" if k else "grin", head=-5 + 3 * S(t * 2), lean=-2 + 0.8 * S(t * 2),
                turn=0.6, legR=(8 + 5 * max(0, S(t * 2)), 1), fx=[("note", 30 + 6 * S(t), 56 - 32 * ((t * 2) % 1))])


def pushup_loop(t, i):
    h = 74 + 20 * math.cos(2 * math.pi * t)
    low = h < 62
    return pushup_pose_(h, eyes="closed" if low else "look", mouth="o" if low else "smile",
                        fx=[("drop", 20, 122)] if h < 58 else [])


def pushup_pose_(h, **extra):
    L = THIGH + SHIN + TORSO
    beta = math.asin(max(-0.99, min(0.99, h / L)))
    th = math.degrees(math.atan2(-math.cos(beta), math.sin(beta)))
    phi = 90 - math.degrees(beta)
    return pose(legL=(th, th), legR=(th, th), lean=phi, handL=(-2, h + 2), handR=(2, h + 2),
                head=-phi * 0.9, dy=40, turn=0.9, **extra)


# kick: wind up, strike (frame 6 ~ contact), ball flies in an arc, follow through
def kick_frames():
    ball0 = (150, 256)
    stand_ = pose(armL=(60, 50), armR=(-20, -8), props=[("ball", ball0)])
    wind = pose(legR=(-30, -62), legL=(-4, -3), armL=(70, 60), armR=(-35, -25), lean=5, props=[("ball", ball0)], eyes="look")
    plant = pose(legR=(-38, -78), legL=(-2, 0), armL=(85, 75), armR=(-40, -30), lean=7, props=[("ball", ball0)], eyes="look")
    strike = pose(legR=(68, 12), legL=(-4, -2), armL=(90, 80), armR=(-35, -25), lean=-6, props=[("ball", (150, 250))],
                  mouth="open", eyes="wide")
    follow = pose(legR=(82, 30), legL=(-6, -2), armL=(100, 95), armR=(-25, -15), lean=-9, props=[("ball", (170, 190))],
                  mouth="open", eyes="wide")
    fl = [
        (stand_, 2), (wind, 2), (plant, 2), (strike, 1),
    ]
    out = seq(fl, 70, loop=False)[:-1] if False else None
    frames = []
    seq_keys = [(stand_, 2), (wind, 2), (plant, 2), (strike, 2), (follow, 2)]
    base = seq(seq_keys, 80, loop=False)
    # ball positions along the way (after the strike index)
    arc = [(150, 256), (150, 256), (150, 256), (150, 256), (150, 256), (150, 256), (156, 244), (172, 214),
           (184, 170), (190, 128), (192, 96)]
    for i, (p, ms) in enumerate(base):
        b = arc[min(i, len(arc) - 1)]
        q = dict(p, props=[("ball", b)])
        frames.append((q, ms))
    cheer_keys = [(pose(armL=(100, 110), armR=(-10, 0), props=[("ball", (192, 80))], eyes="look", turn=0.9, mouth="open"), 2),
                  (pose(armL=(165, 170), armR=(165, 170), props=[("ball", (194, 62))], eyes="look", turn=0.9, mouth="open"), 2),
                  (pose(armL=(168, 172), armR=(168, 172), eyes="happy", mouth="grin", fx=[("star", 150, 36)], **crouch(4)), 1)]
    last = frames[-1][0]
    ext = seq([(dict(last, props=[("ball", (190, 110))]), 1)] + cheer_keys, 90, loop=False)
    return frames + ext


def phone_pose(t, i):
    return pose(handR=(22, 46 - 1.2 * S(t)), props=[("phone", i // 2)], eyes="down" if i % 7 else "blink", head=10 + 1.4 * S(t),
                turn=0.6, nod=2 + 0.8 * S(t * 2), mouth="grin" if (i // 2) % 4 == 2 else "smile", lean=2,
                legL=(-3, -1 + S(t) * 0.5), legR=(3, 1))


def coffee_frames():
    low = pose(handR=(24, 28), props=[("mug", 0)], eyes="open", mouth="smile", head=-1)
    up = pose(handR=(14, 6), props=[("mug", 1)], eyes="closed", mouth="flat", head=-7, nod=-1, lean=-1)
    sip = pose(handR=(13, 4), props=[("mug", 1)], eyes="happy", mouth="smile", head=-9, nod=-1.5, lean=-2)
    ahh = pose(handR=(24, 28), props=[("mug", 0)], eyes="happy", mouth="grin", head=2)
    return seq([(low, 2), (up, 4), (sip, 3), (up, 2), (ahh, 3)], 150)


def yawn_frames():
    n0 = pose(eyes="open", mouth="smile")
    pre = pose(eyes="blink", mouth="flat", head=-2)
    up1 = pose(armL=(100, 130), armR=(100, 130), eyes="closed", mouth="open", lean=-3, head=-6, brows="up")
    up2 = pose(armL=(160, 170), armR=(160, 170), eyes="closed", mouth="open", lean=-6, head=-11, brows="up", nod=-1)
    rel = pose(armL=(60, 70), armR=(60, 70), eyes="closed", mouth="smile", lean=2, head=4)
    return seq([(n0, 1), (pre, 2), (up1, 3), (up2, 5), (up2, 1), (rel, 3)], 130, loop=False)


def cheer_frames():
    base = dict(eyes="happy", mouth="grin", brows="up")
    crch = pose(armL=(40, 20), armR=(40, 20), **crouch(26), **base)
    push = pose(armL=(150, 165), armR=(150, 165), lift=-6, **crouch(6), **base)
    top = pose(armL=(168, 172), armR=(168, 172), lift=-16, legL=(-14, -26), legR=(14, -10), fx=[("star", 160, 26), ("star", 40, 60)], **base)
    top2 = pose(armL=(172, 168), armR=(172, 168), lift=-9, legL=(-12, -16), legR=(12, -6), fx=[("star", 40, 34), ("star", 162, 56)], **base)
    land = pose(armL=(130, 150), armR=(130, 150), **crouch(16), **base)
    return seq([(crch, 2), (push, 2), (top, 2), (top2, 1), (land, 2)], 90)


def climb_pose(t, i):
    a = 2 * math.pi * t
    s = math.sin(a)
    def arm(v):  # v in -1..1: 1 = reaching high
        return (140 + 30 * v, 160 + 16 * v)
    def leg(v):  # v in 0..1 knee lifted
        return (6 + 42 * v, -4 - 14 * v)
    return pose(armR=arm(s), armL=arm(-s), legR=leg(max(0, s)), legL=leg(max(0, -s)), eyes="look", mouth="o", turn=1.0,
                lean=2 + 1.5 * s, head=-3)


def hang_pose(t, i):
    return pose(ground=False, legL=(-8 + 7 * S(t), -4 + 12 * S(t)), legR=(10 - 7 * S(t), 6 - 12 * S(t)), armL=(175, 178), armR=(175, 178),
                eyes="blink" if i == 3 else "look", mouth="o", turn=1.0, lean=2 * S(t))


def drag_pose(t, i):
    return pose(ground=False, legL=(-8 + 9 * S(t), -4 + 12 * S(t)), legR=(10 - 9 * S(t), 6 - 12 * S(t)), armL=(172, 176), armR=(172, 176),
                eyes="wide", mouth="o", brows="worried", lean=2.5 * S(t), fx=[("drop", 150, 50 + 6 * S(t))])


def fall_pose(t, i):
    return pose(ground=False, legL=(-20 + 8 * S(t), -6), legR=(24 - 8 * S(t), 12), armL=(135 + 22 * S(t + .5), 150 + 10 * S(t)),
                armR=(135 + 22 * S(t), 150 + 10 * S(t + .5)), eyes="wide", mouth="open", brows="worried", lean=3 * S(t))


def peek_frames():
    keys = [(pose(eyes="look", turn=1.0, head=6), 3), (pose(eyes="open", mouth="grin", turn=1.0, head=4, brows="up"), 3),
            (pose(armR=(130, 168), eyes="happy", mouth="grin", turn=1.0, head=6), 3)]
    sw = [pose(armR=(135, 168 + 28 * x), eyes="happy", mouth="grin", turn=1.0, head=6) for x in (0, 1, 0, -1)]
    return seq(keys, 85, loop=False) + [(p, 85) for p in sw] + [(sw[0], 85)]


# ---- moods
def happy_pose(t, i):
    b = abs(S(t * 2))
    return pose(eyes="happy", mouth="grin" if b > 0.5 else "smile", brows="up", armL=(22 + 6 * S(t), 40), armR=(22 + 6 * S(t + .5), 40),
                head=5 * S(t), lean=1.2 * S(t), fx=[("heart", 150, 56 - 18 * t)] if t < 0.5 else [("sparkle", 54, 50 - 8 * (t - .5))],
                **crouch(3 * b))


def excited_frames():
    base = dict(eyes="happy", brows="up")
    d = pose(armL=(30, 50), armR=(30, 50), mouth="grin", **crouch(22), **base)
    u = pose(armL=(100, 120), armR=(100, 120), lift=-8, mouth="laugh", fx=[("star", 158, 30), ("sparkle", 40, 54)], **crouch(4), **base)
    t = pose(armL=(155, 165), armR=(155, 165), lift=-14, legL=(-14, -22), legR=(14, -8), mouth="laugh",
             fx=[("star", 40, 34), ("sparkle", 160, 40)], **base)
    return seq([(d, 2), (u, 2), (t, 2), (u, 2)], 85)


def sad_pose(t, i):
    a = S(t)
    fx = []
    if 3 <= i <= 7:
        fx = [("tear", 119, 66 + 14 * (i - 3))]
    return pose(eyes="closed" if i in (3, 4, 5) else ("blink" if i == 7 else "down"), mouth="frown", brows="sad", head=14 + 2 * a, lean=5 + a,
                armL=(6, 4), armR=(6, 4), nod=1.5 + a, fx=fx, **crouch(2 + a))


def cry_pose(t, i):
    a = 2 * math.pi * t * 2
    j = math.sin(a)
    ty = 70 + 40 * ((t * 2) % 1)
    return pose(eyes="closed", mouth="yell", brows="sad", head=10 + 2 * j, lean=4 + 1.5 * j, dx=1.2 * j, handL=(-16, -30 + 1.5 * j),
                handR=(16, -30 - 1.5 * j), fx=[("tear", 82, ty), ("tear", 118, ty + 6)] + ([("drop", 150, 40)] if i % 4 == 2 else []))


def angry_pose(t, i):
    a = 2 * math.pi * t * 2
    s = math.sin(a)
    st = max(0, s)
    return pose(eyes="open", mouth="yell", brows="angry", head=3 * s, lean=3.5, dx=1.6 * s, handL=(-17, 36), handR=(17, 36),
                legL=(-5 - 14 * max(0, -s), -3 - 18 * max(0, -s)), legR=(5 + 14 * st, 3 - 18 * st),
                fx=[("anger", 138 + 8 * st, 30 - 4 * st)] + ([("sweat", 56, 44)] if i % 4 == 3 else []))


def bored_pose(t, i):
    a = S(t)
    e = ["half", "half", "half", "half", "closed", "closed", "half", "half", "half", "half"][i % 10]
    return pose(eyes=e, mouth="o" if i in (6, 7) else "flat", brows="sad", head=6 * a, lean=-2.5 + 1.2 * a, dx=2 * a, turn=0.4,
                armL=(10 + a, 10), armR=(12 - a, 12), fx=[("sweat", 150, 46)] if i == 8 else [])


def laugh_pose(t, i):
    a = 2 * math.pi * t * 2
    s = math.sin(a)
    return pose(eyes="happy", mouth="laugh", brows="up", lean=-7.5 - 2.2 * s, head=-8 - 2.5 * s, handL=(-9, 33 + s), handR=(9, 33 + s),
                fx=[("tear", 128, 66)] if i % 4 == 2 else ([("star", 150, 40)] if i % 4 == 0 else []), **crouch(4 + 3 * s))


def sleepy_pose(t, i):
    drop = [0, 1, 2, 3, 4, 5, 1, 0, 0, 2][i % 10]
    e = "half" if drop < 3 else "closed"
    fx = [("z", 140, 40)] if drop >= 4 else []
    return pose(eyes=e if i != 7 else "open", mouth="o" if i == 7 else "flat", brows="up" if i == 7 else "normal", head=4 + drop * 2.6 - (6 if i == 7 else 0),
                lean=2 + drop, nod=drop * 0.7, armL=(8, 10), armR=(8, 10), fx=fx + ([("Z", 156, 22)] if drop == 5 else []))


# ---- umbrella
def umb(p, tilt=0, inside=False, two=False):
    d = dict(p)
    d["props"] = [("umbrella", (tilt, inside, two))]
    return d


def rain_fx(ph):
    return [("rain", 150, 70 + 12 * ph), ("rain", 156, 108 + 12 * ((ph + 1) % 3)), ("rain", 48, 80 + 12 * ((ph + 2) % 3))]


def umb_idle_pose(t, i):
    p = idle_pose(t, i)
    p["fx"] = rain_fx(i % 3)
    return umb(p)


def umb_walk_frames():
    out = []
    for i, (p, ms) in enumerate(walk_frames()):
        p = dict(p, fx=rain_fx(i % 3))
        out.append((umb(p), ms))
    return out


def umb_gust_frames():
    def g(lean, tilt, ins, wy):
        return umb(pose(lean=lean, eyes="wide", mouth="o", brows="worried", turn=0.9, legL=(-14, -8), legR=(10, 4),
                        fx=[("wind", 120, wy)]), tilt, ins)
    ks = [(g(-6, -6, False, 40), 2), (g(-10, 12, False, 52), 2), (g(-12, 18, False, 60), 2), (g(-8, -14, True, 50), 2)]
    return seq(ks, 80, loop=False)


def umb_grab_frames():
    a = umb(pose(lean=-13, eyes="wide", mouth="open", brows="worried", turn=0.8, legL=(-18, -12), legR=(14, 8),
                 fx=[("wind", 124, 44), ("!", 40, 60)]), 22, True, True)
    b = umb(pose(lean=-15, eyes="dizzy", mouth="open", brows="worried", turn=0.8, legL=(-20, -14), legR=(16, 10),
                 fx=[("wind", 130, 62)]), -20, True, True)
    return seq([(a, 2), (b, 2)], 65)


def umb_wet_frames():
    def w(h, l, d1, d2):
        return pose(eyes="closed", mouth="flat", brows="worried", head=h, lean=l, fx=[("drop", 150 + d1, 70 + d2), ("drop", 50, 90 - d2)])
    return seq([(w(8, 2, 0, 0), 2), (w(-8, -2, 6, 12), 2), (w(8, 2, 2, 24), 2), (w(-8, -2, 6, 8), 2)], 80)


# ---- outfit-change puff: IN = 330 ms total, OUT = 450 ms total (the app swaps the outfit between them)
def poof_in_frames():
    fr = []
    ks = [("cloud30", 0.30, 0.0), ("cloud50", 0.55, 0.0), ("cloud72", 0.8, 0.0), ("cloud100", 1.0, 0.0), ("cloud125", 1.0, 0.0), ("cloud125", 1.0, 0.0)]
    for i, (c, _, _) in enumerate(ks):
        p = pose(turn=1.0 - 0.15 * i, eyes="happy" if i < 3 else "closed", mouth="grin", armL=(40 + 8 * i, 60), armR=(40 + 8 * i, 60),
                 fx=([("sparkle", 56, 60)] if i < 2 else []) + [(c, 100, 150)])
        fr.append((p, 55))
    return fr


def poof_out_frames():
    fr = []
    sizes = [125, 108, 88, 66, 46, 30, 0, 0]
    for i, c in enumerate(sizes):
        fx = []
        if c:
            fx.append(("cloud%d" % c, 100, 150))
        if i >= 4:
            fx += [("sparkle", 150 - 4 * i, 70 + 8 * (i - 4)), ("sparkle", 52 + 3 * i, 120 - 6 * (i - 4))]
        p = pose(turn=0.0 + 0.1 * i, eyes="closed" if i < 4 else "happy", mouth="grin", brows="up" if i > 4 else "normal",
                 armL=(30 + 3 * i, 50), armR=(30 + 3 * i, 50), fx=fx)
        fr.append((p, 56))
    return fr


# ------------------------------------------------------------------ the table
ANIMATIONS = {}
ANIMATIONS["idle"] = proc(12, idle_pose, 160)
ANIMATIONS["look"] = seq(LOOK, 100, loop=False)
ANIMATIONS["walk"] = walk_frames()
ANIMATIONS["wave"] = proc(12, wave_pose, 62)
ANIMATIONS["jump"] = [  # frame 0 = anticipation crouch (app holds it ~0.18 s), frame 1 = airborne
    (pose(armL=(-30, -18), armR=(-30, -18), lean=9, eyes="closed", mouth="flat", **crouch(28)), 140),
    (pose(ground=False, legL=(-8, -22), legR=(14, -6), armL=(150, 170), armR=(150, 170), eyes="happy", mouth="open", brows="up", lift=-6), 140)]
ANIMATIONS["land"] = seq([(pose(armL=(45, 30), armR=(45, 30), eyes="closed", mouth="flat", lean=6, **crouch(30)), 1),
                          (pose(armL=(30, 20), armR=(30, 20), eyes="closed", mouth="flat", lean=3, **crouch(16)), 1),
                          (pose(armL=(15, 12), armR=(15, 12), eyes="open", mouth="smile", **crouch(5)), 1)], 70, loop=False)
ANIMATIONS["dance"] = DANCE
ANIMATIONS["dance_disco"] = proc(16, dance_disco, 100)
ANIMATIONS["dance_bounce"] = proc(16, dance_bounce, 100)
ANIMATIONS["dance_sway"] = proc(16, dance_sway, 100)
ANIMATIONS["dance_kick"] = proc(16, dance_kick, 100)
ANIMATIONS["sleep"] = proc(10, sleep_pose, 300)
ANIMATIONS["sit"] = proc(12, sit_pose, 260)
ANIMATIONS["sit_down"] = seq([(pose(), 2), (pose(lean=10, dy=22, **crouch(42)), 3),
                              (sit_pose(0, 0), 1)], 80, loop=False)
ANIMATIONS["sit_up"] = list(reversed(ANIMATIONS["sit_down"]))
ANIMATIONS["sit_tea"] = sit_tea_frames()
for name in ("sit", "sit_down", "sit_up", "sit_tea"):
    ANIMATIONS["umb_" + name] = [
        (dict(p, props=[*p["props"], ("umbrella", (0, False, False))]), ms)
        for p, ms in ANIMATIONS[name]
    ]
ANIMATIONS["drag"] = proc(6, drag_pose, 90)
ANIMATIONS["fall"] = proc(6, fall_pose, 80)
ANIMATIONS["talk"] = talk_keys()
ANIMATIONS["love"] = proc(8, love_pose, 170)
ANIMATIONS["surprised"] = seq([(pose(), 1), (pose(eyes="wide", mouth="o", brows="up", armL=(70, 90), armR=(70, 90), lean=-9, head=-4,
                                                   legL=(-10, -6), legR=(10, 4), fx=[("!", 150, 50)]), 2),
                               (pose(eyes="wide", mouth="o", brows="up", armL=(60, 76), armR=(60, 76), lean=-6, legL=(-9, -5),
                                     legR=(9, 5), fx=[("!", 150, 50)]), 1),
                               (pose(eyes="wide", mouth="o", brows="up", armL=(62, 78), armR=(62, 78), lean=-6.5, legL=(-9, -5),
                                     legR=(9, 5), fx=[("!", 150, 50)]), 3)], 90, loop=False)
ANIMATIONS["dizzy"] = proc(12, dizzy_pose, 110)
ANIMATIONS["guitar"] = proc(8, guitar_pose, 110)
ANIMATIONS["pushup"] = proc(8, pushup_loop, 106)
ANIMATIONS["kick"] = kick_frames()
ANIMATIONS["phone"] = proc(12, phone_pose, 150)
ANIMATIONS["coffee"] = coffee_frames()
ANIMATIONS["yawn"] = yawn_frames()
ANIMATIONS["cheer"] = cheer_frames()
ANIMATIONS["climb"] = proc(8, climb_pose, 90)
ANIMATIONS["hang"] = proc(6, hang_pose, 120)
ANIMATIONS["peek"] = peek_frames()
ANIMATIONS["happy"] = proc(8, happy_pose, 130)
ANIMATIONS["excited"] = excited_frames()
ANIMATIONS["sad"] = proc(10, sad_pose, 280)
ANIMATIONS["cry"] = proc(8, cry_pose, 105)
ANIMATIONS["angry"] = proc(8, angry_pose, 95)
ANIMATIONS["bored"] = proc(10, bored_pose, 280)
ANIMATIONS["laugh"] = proc(8, laugh_pose, 80)
ANIMATIONS["sleepy"] = proc(10, sleepy_pose, 280)
ANIMATIONS["poof_in"] = poof_in_frames()
ANIMATIONS["poof_out"] = poof_out_frames()
ANIMATIONS["umb_idle"] = proc(12, umb_idle_pose, 160)
ANIMATIONS["umb_walk"] = umb_walk_frames()
ANIMATIONS["umb_gust"] = umb_gust_frames()
ANIMATIONS["umb_grab"] = umb_grab_frames()
ANIMATIONS["umb_oops"] = [  # frame 1 is held by the app after the umbrella is gone
    (pose(eyes="wide", mouth="open", brows="up", armL=(120, 150), armR=(150, 168), lean=-6, legL=(-10, -6), legR=(8, 4), fx=[("!", 150, 80)]), 450),
    (pose(eyes="wide", mouth="o", brows="worried", armL=(30, 40), armR=(158, 172), lean=6, turn=1.0, legL=(-6, -2), legR=(12, 6)), 450)]
ANIMATIONS["umb_wet"] = umb_wet_frames()
