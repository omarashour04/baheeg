#!/usr/bin/env python3
"""Procedural 90s pixel-art wallpapers. Native 320x180, nearest-neighbour upscaled.
Usage: make_wallpapers.py OUTDIR
Layout rules: left ~18% calm (desktop icons), bottom band y>=150 is a flat walkable strip."""
import math, random, sys, os
from PIL import Image, ImageDraw

W, H = 320, 180
GROUND_Y = 152  # top of the flat walkable strip

BAYER = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]


def hexc(s):
    s = s.lstrip('#')
    return tuple(int(s[i:i + 2], 16) for i in (0, 2, 4))


def new():
    img = Image.new('RGB', (W, H))
    return img, ImageDraw.Draw(img)


def px(img, x, y, c):
    if 0 <= x < W and 0 <= y < H:
        img.putpixel((int(x), int(y)), c)


def sky(img, stops, y0, y1):
    stops = [hexc(s) for s in stops]
    n = len(stops) - 1
    for y in range(y0, y1):
        t = (y - y0) / max(1, (y1 - y0 - 1)) * n
        i = min(int(t), n - 1)
        f = t - i
        for x in range(W):
            c = stops[i + 1] if f > (BAYER[y % 4][x % 4] + 0.5) / 16 else stops[i]
            img.putpixel((x, y), c)


def stars(img, rng, count, ymax, colors=('#ffffff', '#cfd8ff', '#ffe9a8')):
    for _ in range(count):
        x, y = rng.randrange(W), rng.randrange(ymax)
        c = hexc(rng.choice(colors))
        px(img, x, y, c)
        if rng.random() < 0.12:
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                px(img, x + dx, y + dy, tuple(v * 2 // 3 for v in c))


def disc(d, cx, cy, r, c):
    d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=hexc(c))


def cloud(d, x, y, w, light, shade):
    L, S = hexc(light), hexc(shade)
    h = max(5, w // 4)
    bumps = [(0.25, 0.55, 0.28), (0.5, 0.4, 0.34), (0.75, 0.55, 0.26)]
    for fx, fy, fr in bumps:
        r = int(w * fr * 0.55)
        cx, cy = int(x + fx * w), int(y + fy * h)
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=L)
    d.rectangle([x + 2, y + int(h * 0.55), x + w - 2, y + int(h * 0.55) + h // 3], fill=L)
    d.line([x + 3, y + int(h * 0.55) + h // 3, x + w - 3, y + int(h * 0.55) + h // 3], fill=S)


def hills(img, base_y, amp, freq, phase, color, rng, floor=H):
    c = hexc(color)
    p2 = rng.random() * 6
    for x in range(W):
        y = base_y - amp * (0.6 * math.sin(x * freq + phase) + 0.4 * math.sin(x * freq * 2.3 + p2))
        for yy in range(int(y), floor):
            img.putpixel((x, yy), c)


def ground(img, rng, top, base, dark, light, speck=0.06):
    d = ImageDraw.Draw(img)
    d.rectangle([0, top, W, H], fill=hexc(base))
    d.line([0, top, W, top], fill=hexc(light))
    for y in range(top + 1, H):
        for x in range(W):
            r = rng.random()
            if r < speck:
                px(img, x, y, hexc(dark))
            elif r < speck * 1.5:
                px(img, x, y, hexc(light))


def pyramid(img, cx, base_y, w, h, light, dark, edge=None):
    L, D = hexc(light), hexc(dark)
    top = base_y - h
    for y in range(top, base_y):
        half = (w / 2) * (y - top) / h
        for x in range(int(cx - half), int(cx + half) + 1):
            c = L if x < cx else D
            # block-stone rows
            if (y - top) % 6 == 0 and 0 < (y - top):
                c = tuple(int(v * 0.9) for v in c)
            img.putpixel((x, y), c) if 0 <= x < W else None
    if edge:
        px(img, cx, top, hexc(edge))


def palm(img, x, base_y, h, lean, trunk, trunk2, f1, f2, rng):
    pts = []
    for i in range(h):
        t = i / h
        pts.append((x + lean * t * t, base_y - i))
    for i, (tx, ty) in enumerate(pts):
        c = hexc(trunk2 if (i // 3) % 2 else trunk)
        px(img, tx, ty, c); px(img, tx + 1, ty, c)
    tx, ty = pts[-1]
    for k, a in enumerate([-170, -140, -105, -75, -40, -10, 15, 165]):
        ang = math.radians(a)
        L = 22 + rng.randrange(6)
        for t in range(L):
            fx = tx + math.cos(ang) * t
            fy = ty + math.sin(ang) * t * 0.55 + (t * t) * 0.022
            col = hexc(f1 if t < L * 0.6 else f2)
            px(img, fx, fy, col); px(img, fx, fy + 1, col)
            if t % 3 == 0:
                px(img, fx, fy + 2, hexc(f2)); px(img, fx, fy - 1, hexc(f2))
    for dx, dy in ((0, 1), (2, 1), (1, 2)):
        px(img, tx + dx, ty + dy, hexc('#6b4423'))


def gull(img, x, y, c='#ffffff'):
    for dx, dy in ((-2, 0), (-1, -1), (0, 0), (1, -1), (2, 0)):
        px(img, x + dx, y + dy, hexc(c))


def save(img, outdir, name):
    img.save(os.path.join(outdir, '_native_' + name + '.png'))
    for tag, (w, h) in (('1920x1080', (1920, 1080)), ('2560x1440', (2560, 1440)), ('3840x2160', (3840, 2160))):
        d = os.path.join(outdir, tag)
        os.makedirs(d, exist_ok=True)
        img.resize((w, h), Image.NEAREST).save(os.path.join(d, name + '.png'), optimize=True)


# ------------------------------------------------------------------ scenes

def dawn_hills(outdir):
    rng = random.Random(1)
    img, d = new()
    sky(img, ['#2b2d6e', '#6b4a9e', '#d96aa0', '#ff9a7a', '#ffd08a', '#ffecb0'], 0, 140)
    stars(img, rng, 40, 45)
    disc(d, 238, 112, 17, '#fff2b8'); disc(d, 238, 112, 13, '#ffe27a')
    cloud(d, 60, 38, 50, '#ffc2c0', '#d88aa8'); cloud(d, 200, 24, 64, '#ffd0c0', '#e598aa')
    cloud(d, 140, 66, 38, '#ffe0c0', '#f0a8a8')
    hills(img, 112, 14, 0.018, 0.5, '#9a6ab0', rng)
    hills(img, 124, 12, 0.025, 2.0, '#6f4f98', rng)
    hills(img, 136, 10, 0.03, 4.0, '#4a3c80', rng)
    ground(img, rng, GROUND_Y, '#3b4f6a', '#2f405a', '#5a7390')
    d.rectangle([0, GROUND_Y + 1, W, GROUND_Y + 1], fill=hexc('#6f8aa6'))
    save(img, outdir, 'wp_01_dawn_hills')


def day_seaside(outdir):
    rng = random.Random(2)
    img, d = new()
    sky(img, ['#3f8fe0', '#62b0f0', '#9bd2fa', '#d4efff'], 0, 88)
    disc(d, 262, 28, 11, '#fff7c2'); disc(d, 262, 28, 8, '#fff09a')
    cloud(d, 40, 22, 56, '#ffffff', '#c3dcf2'); cloud(d, 150, 40, 44, '#ffffff', '#c3dcf2')
    cloud(d, 215, 12, 40, '#ffffff', '#c3dcf2'); cloud(d, 100, 8, 34, '#ffffff', '#c3dcf2')
    gull(img, 120, 52); gull(img, 130, 47); gull(img, 205, 58)
    # sea
    sea = [('#2f86c8', 88, 100), ('#2a78bb', 100, 112), ('#256aa8', 112, 124), ('#1f5e98', 124, 136)]
    for c, y0, y1 in sea:
        d.rectangle([0, y0, W, y1], fill=hexc(c))
    d.line([0, 88, W, 88], fill=hexc('#a5dcff'))
    for y in range(90, 136, 3):
        for _ in range(7):
            x = rng.randrange(W); ln = 2 + rng.randrange(4)
            d.line([x, y, x + ln, y], fill=hexc('#7fc6ef' if y < 112 else '#4c93cc'))
    # lighthouse on rock (right)
    d.polygon([(246, 118), (306, 118), (298, 100), (254, 100)], fill=hexc('#6b6f7a'))
    d.rectangle([262, 62, 284, 100], fill=hexc('#f4f1e8'))
    for y0 in (68, 82, 96):
        d.rectangle([262, y0 - 2, 284, y0 + 4], fill=hexc('#d9433b'))
    d.rectangle([260, 58, 286, 62], fill=hexc('#3c3f4a'))
    d.rectangle([265, 48, 281, 58], fill=hexc('#ffe27a')); d.rectangle([267, 50, 279, 56], fill=hexc('#fff7c2'))
    d.polygon([(263, 48), (283, 48), (273, 40)], fill=hexc('#d9433b'))
    d.rectangle([270, 70, 276, 76], fill=hexc('#2a4a6e'))
    d.line([262, 62, 262, 100], fill=hexc('#d6d1c0'))
    # beach
    d.rectangle([0, 136, W, H], fill=hexc('#f2d68f'))
    d.line([0, 136, W, 136], fill=hexc('#ffffff'))
    d.line([0, 137, W, 137], fill=hexc('#a5dcff'))
    for x in range(0, W, 2):
        px(img, x + (x // 2) % 3, 138, hexc('#ffffff'))
    # walkable boardwalk strip
    d.rectangle([0, GROUND_Y, W, H], fill=hexc('#b98a56'))
    d.line([0, GROUND_Y, W, GROUND_Y], fill=hexc('#dcb27a'))
    for x in range(0, W, 16):
        d.line([x, GROUND_Y + 1, x, H], fill=hexc('#8f6a3e'))
    for y in range(GROUND_Y + 9, H, 9):
        d.line([0, y, W, y], fill=hexc('#a37645'))
    for _ in range(260):
        px(img, rng.randrange(W), rng.randrange(139, GROUND_Y), hexc(rng.choice(['#e3c276', '#dcb86a'])))
    palm(img, 300, 150, 52, -10, '#8a5a2b', '#6b4423', '#2f9a3f', '#1f7a30', rng)
    # little shells
    px(img, 150, 144, hexc('#ffb0b0')); px(img, 151, 144, hexc('#ffb0b0')); px(img, 60, 146, hexc('#ffffff'))
    save(img, outdir, 'wp_02_day_seaside')


def pyramids(outdir, theme):
    rng = random.Random(3 if theme == 'sunset' else 4)
    img, d = new()
    if theme == 'sunset':
        sky(img, ['#3a2a6e', '#7a3f8f', '#c4508a', '#f2784b', '#ffb347', '#ffe08a'], 0, 120)
        stars(img, rng, 30, 35)
        disc(d, 118, 112, 24, '#ffd27a'); disc(d, 118, 112, 19, '#fff0a8')
        cloud(d, 200, 30, 70, '#ff9a7a', '#c4508a'); cloud(d, 40, 50, 50, '#ffb08a', '#d4608a')
        cloud(d, 260, 62, 40, '#ffb08a', '#d4608a')
        P = dict(light='#e08a4a', dark='#8f4a50', dune1='#c9703c', dune2='#a8523f', gnd='#8f4a3f',
                 gd='#7a3d38', gl='#b06050', sil='#3a1f3f')
    else:
        sky(img, ['#05071a', '#0a1034', '#141a4e', '#232a6a', '#3a3f86'], 0, 120)
        stars(img, rng, 170, 100)
        disc(d, 250, 34, 15, '#e8f0ff'); disc(d, 250, 34, 12, '#ffffff')
        for cx, cy in ((246, 31), (254, 38), (251, 28)):
            disc(d, cx, cy, 2, '#d0d8f0')
        cloud(d, 60, 56, 54, '#3a4488', '#2a3070')
        P = dict(light='#5a6aa8', dark='#2c3566', dune1='#2e3a78', dune2='#232c62', gnd='#1c2452',
                 gd='#161d44', gl='#2c3868', sil='#0a0f28')
    # far dunes
    hills(img, 118, 5, 0.02, 1.0, P['dune1'], rng)
    pyramid(img, 190, 126, 100, 66, P['light'], P['dark'])
    pyramid(img, 252, 126, 70, 46, P['light'], P['dark'])
    pyramid(img, 143, 126, 44, 28, P['light'], P['dark'])
    hills(img, 128, 6, 0.03, 3.0, P['dune2'], rng)
    hills(img, 140, 4, 0.025, 0.5, P['gnd'], rng)
    ground(img, rng, GROUND_Y, P['gnd'], P['gd'], P['gl'])
    # palms silhouette far right
    s = P['sil']
    palm(img, 304, 150, 50, -12, s, s, s, s, rng)
    palm(img, 285, 150, 34, -6, s, s, s, s, rng)
    # camel-less: tiny stone obelisk
    d.polygon([(212, 150), (216, 150), (215, 126), (213, 126)], fill=hexc(P['dark']))
    name = 'wp_03_sunset_pyramids' if theme == 'sunset' else 'wp_05_night_pyramids'
    save(img, outdir, name)


def city(outdir, theme):
    rng = random.Random(5 if theme == 'dusk' else 6)
    img, d = new()
    if theme == 'dusk':
        sky(img, ['#2a1b5e', '#5a2a86', '#a63f94', '#e8607a', '#ff9a6a', '#ffc27a'], 0, 125)
        stars(img, rng, 30, 40)
        disc(d, 80, 70, 10, '#ffe0e8')
        cloud(d, 170, 26, 60, '#d86a9a', '#8a3a8a'); cloud(d, 250, 58, 44, '#e8788a', '#a04a8a')
        far, near, win = '#6a2f7a', '#3a1f55', ['#ffd86a', '#ffb347']
        street, curb, line = '#2a2040', '#4a3a66', '#6a5a88'
    else:
        sky(img, ['#03040e', '#080b24', '#10173f', '#1b2257'], 0, 125)
        stars(img, rng, 130, 85)
        disc(d, 268, 30, 10, '#f4f1d0'); disc(d, 271, 28, 8, '#10173f')
        far, near, win = '#1b2257', '#0d1030', ['#ffd86a', '#7fe8ff', '#ff7fd0']
        street, curb, line = '#12142e', '#2a2f66', '#454c92'
    def skyline(base, color, hmin, hmax, wmin, wmax, lit, x0=0, lowleft=True):
        x = x0
        while x < W:
            w = rng.randrange(wmin, wmax)
            hh = rng.randrange(hmin, hmax)
            if lowleft and x < 58:
                hh = rng.randrange(hmin // 2, hmin)
            d.rectangle([x, base - hh, x + w, base], fill=hexc(color))
            if rng.random() < 0.3:
                d.rectangle([x + w // 2 - 1, base - hh - 8, x + w // 2, base - hh], fill=hexc(color))
            if lit:
                for wy in range(base - hh + 3, base - 3, 5):
                    for wx in range(x + 2, x + w - 2, 4):
                        if rng.random() < 0.38:
                            px(img, wx, wy, hexc(rng.choice(win)));
                            px(img, wx + 1, wy, hexc(rng.choice(win)))
            x += w + rng.randrange(0, 2)
    skyline(135, far, 30, 80, 12, 24, False)
    skyline(148, near, 26, 78, 14, 28, True)
    # sidewalk / street strip
    d.rectangle([0, GROUND_Y - 4, W, H], fill=hexc(curb))
    d.rectangle([0, GROUND_Y, W, H], fill=hexc(street))
    d.line([0, GROUND_Y - 4, W, GROUND_Y - 4], fill=hexc(line))
    d.line([0, GROUND_Y, W, GROUND_Y], fill=hexc(line))
    for x in range(4, W, 28):
        d.rectangle([x, 168, x + 12, 169], fill=hexc(line))
    # lamp posts (skip left zone)
    for lx in (100, 190, 280):
        d.line([lx, GROUND_Y - 4, lx, 118], fill=hexc('#0a0a1a'))
        d.rectangle([lx - 4, 116, lx + 4, 118], fill=hexc('#0a0a1a'))
        d.rectangle([lx - 3, 119, lx + 3, 120], fill=hexc('#ffe08a'))
        for dy, c in ((1, '#7a6a50'), (2, '#4a4030')):
            d.line([lx - 5 + dy, 121 + dy, lx + 5 - dy, 121 + dy], fill=hexc(c))
    # neon sign
    d.rectangle([228, 96, 258, 106], fill=hexc('#10102a'))
    d.rectangle([229, 97, 257, 105], outline=hexc('#ff4fa8'))
    for i in range(5):
        px(img, 232 + i * 5, 101, hexc('#7fe8ff')); px(img, 233 + i * 5, 101, hexc('#7fe8ff'))
    name = 'wp_04_dusk_city' if theme == 'dusk' else 'wp_06_night_city'
    save(img, outdir, name)


def cozy_room(outdir):
    rng = random.Random(7)
    img, d = new()
    # wallpaper: soft teal stripes
    for x in range(W):
        c = '#2f4f66' if (x // 8) % 2 == 0 else '#34566e'
        d.line([x, 0, x, H], fill=hexc(c))
    for y in range(6, GROUND_Y, 12):
        for x in range(4, W, 16):
            px(img, x, y, hexc('#3f6682'))
    # baseboard
    d.rectangle([0, GROUND_Y - 8, W, GROUND_Y - 2], fill=hexc('#e8dcc0'))
    d.line([0, GROUND_Y - 8, W, GROUND_Y - 8], fill=hexc('#fff6dc'))
    # floor strip (walkable)
    d.rectangle([0, GROUND_Y - 1, W, H], fill=hexc('#a8703c'))
    for y in range(GROUND_Y + 8, H, 8):
        d.line([0, y, W, y], fill=hexc('#8a5a2e'))
    for row, y0 in enumerate(range(GROUND_Y, H, 8)):
        off = (row * 23) % 40
        for x in range(off, W, 40):
            d.line([x, y0 + 1, x, y0 + 8], fill=hexc('#8a5a2e'))
    for _ in range(120):
        px(img, rng.randrange(W), rng.randrange(GROUND_Y, H), hexc(rng.choice(['#b98150', '#966332'])))
    d.line([0, GROUND_Y - 1, W, GROUND_Y - 1], fill=hexc('#c99a62'))
    # window with night view (centre-left of right half)
    wx, wy, ww, wh = 130, 28, 74, 70
    d.rectangle([wx - 4, wy - 4, wx + ww + 4, wy + wh + 4], fill=hexc('#e8dcc0'))
    sub = img.crop((wx, wy, wx + ww, wy + wh)); sd = ImageDraw.Draw(sub)
    skyimg = Image.new('RGB', (W, H)); sky(skyimg, ['#0a1034', '#1b2257', '#3a3f86', '#6a5aa0'], 0, wh)
    sub.paste(skyimg.crop((0, 0, ww, wh)), (0, 0))
    for _ in range(26):
        sub.putpixel((rng.randrange(ww), rng.randrange(0, 40)), (255, 255, 255))
    sd.ellipse([48, 8, 62, 22], fill=hexc('#f4f1d0')); sd.ellipse([52, 6, 64, 18], fill=hexc('#1b2257'))
    x = 0
    while x < ww:
        w2 = rng.randrange(8, 14); h2 = rng.randrange(14, 30)
        sd.rectangle([x, wh - h2, x + w2, wh], fill=hexc('#0d1030'))
        for wy2 in range(wh - h2 + 3, wh - 2, 4):
            for wx2 in range(x + 2, x + w2 - 1, 3):
                if rng.random() < 0.4: sub.putpixel((wx2, wy2), hexc('#ffd86a'))
        x += w2 + 1
    img.paste(sub, (wx, wy))
    d.line([wx + ww // 2, wy, wx + ww // 2, wy + wh], fill=hexc('#e8dcc0'), width=2)
    d.line([wx, wy + wh // 2, wx + ww, wy + wh // 2], fill=hexc('#e8dcc0'), width=2)
    d.rectangle([wx - 7, wy + wh + 4, wx + ww + 7, wy + wh + 7], fill=hexc('#d8c8a0'))
    # curtains
    d.polygon([(wx - 4, wy - 6), (wx + 14, wy - 6), (wx + 8, wy + wh + 4), (wx - 6, wy + wh + 4)], fill=hexc('#a63f4a'))
    d.polygon([(wx + ww + 4, wy - 6), (wx + ww - 14, wy - 6), (wx + ww - 8, wy + wh + 4), (wx + ww + 6, wy + wh + 4)], fill=hexc('#a63f4a'))
    d.rectangle([wx - 10, wy - 9, wx + ww + 10, wy - 6], fill=hexc('#6b4423'))
    # poster (pixel game) on wall right of window
    d.rectangle([232, 30, 262, 62], fill=hexc('#f4ecd0')); d.rectangle([234, 32, 260, 60], fill=hexc('#3a6ae0'))
    d.rectangle([234, 50, 260, 60], fill=hexc('#2f9a3f')); d.rectangle([244, 42, 250, 50], fill=hexc('#ffd86a'))
    d.rectangle([240, 36, 242, 38], fill=hexc('#ffffff'))
    # shelf with items (left of window; kept small)
    d.rectangle([84, 66, 118, 68], fill=hexc('#8a5a2e'))
    d.rectangle([90, 56, 96, 66], fill=hexc('#d9433b')); d.rectangle([98, 58, 103, 66], fill=hexc('#ffd86a'))
    d.rectangle([106, 54, 112, 66], fill=hexc('#2f9a3f'))
    # desk (right)
    d.rectangle([200, 112, 318, 116], fill=hexc('#8a5a2e')); d.line([200, 112, 318, 112], fill=hexc('#c99a62'))
    d.rectangle([204, 116, 208, GROUND_Y - 3], fill=hexc('#6b4423')); d.rectangle([310, 116, 314, GROUND_Y - 3], fill=hexc('#6b4423'))
    d.rectangle([208, 122, 306, 128], fill=hexc('#7a4f28'))
    # CRT monitor
    d.rectangle([236, 78, 284, 112], fill=hexc('#d8d0b8')); d.rectangle([236, 78, 284, 79], fill=hexc('#f4ecd0'))
    d.rectangle([241, 83, 279, 105], fill=hexc('#10243a')); d.rectangle([243, 85, 277, 103], fill=hexc('#1c4a7a'))
    d.rectangle([246, 88, 262, 91], fill=hexc('#7fe8ff')); d.rectangle([246, 94, 270, 95], fill=hexc('#3a8ac8'))
    d.rectangle([246, 98, 256, 99], fill=hexc('#3a8ac8')); px(img, 273, 100, hexc('#ffd86a'))
    px(img, 280, 108, hexc('#7fe85a'))
    d.rectangle([252, 112, 268, 113], fill=hexc('#b8b098'))
    # keyboard + mug
    d.rectangle([234, 108, 262, 111], fill=hexc('#b8b098'))
    d.rectangle([292, 102, 298, 111], fill=hexc('#f4ecd0')); d.rectangle([298, 104, 300, 108], fill=hexc('#f4ecd0'))
    d.rectangle([293, 103, 297, 104], fill=hexc('#6b3a1f'))
    # lamp with warm glow
    d.rectangle([212, 100, 214, 112], fill=hexc('#3c3f4a')); d.polygon([(206, 100), (220, 100), (216, 90), (210, 90)], fill=hexc('#ffd86a'))
    d.rectangle([209, 111, 217, 112], fill=hexc('#3c3f4a'))
    # plant in pot (far right floor)
    d.polygon([(290, 150), (306, 150), (303, 136), (293, 136)], fill=hexc('#c9703c'))
    d.rectangle([291, 134, 305, 137], fill=hexc('#e08a4a'))
    for a in (-60, -30, 0, 30, 60):
        ang = math.radians(a - 90)
        for t in range(18):
            px(img, 298 + math.cos(ang) * t, 134 + math.sin(ang) * t * 1.2 + t * t * 0.01 * (1 if a else 0),
               hexc('#2f9a3f' if t % 4 else '#1f7a30'))
    # warm lamp glow dither on wall
    for y in range(70, 128):
        for x in range(190, 240):
            dd = math.hypot(x - 213, y - 96) / 40
            if dd < 1 and (BAYER[y % 4][x % 4] / 16) > dd:
                c = img.getpixel((x, y))
                img.putpixel((x, y), tuple(min(255, int(v * 1.0 + 28)) if i < 2 else v for i, v in enumerate(c)))
    save(img, outdir, 'wp_07_cozy_room_night')


if __name__ == '__main__':
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    dawn_hills(out); day_seaside(out); pyramids(out, 'sunset'); city(out, 'dusk')
    pyramids(out, 'night'); city(out, 'night'); cozy_room(out)
    print('ok')
