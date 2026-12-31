"""split_sheets.py - run AFTER build_sprites.py.  Splits each big outfit sheet into small per-group sheets.

Why: Tk decodes a 3.4-megapixel PNG in one go (seconds, frozen window).  Small pieces (~0.4 MP) decode
in ~0.15 s each, so the buddy can appear after loading only the 'core' group and fetch the rest lazily.

Reads  art/<Size>/meta.json + art/<Size>/<outfit>.png   (shared atlas layout, one meta for all outfits)
Writes art/<Size>/<outfit>@<group>.png  and adds to meta.json:
    "agroup": {anim: group}, "groups": {group: {"atlas": [w, h]}}, "gpos": {anim: [[x, y], ...]}
The per-frame crop sizes and offsets stay in meta["anims"][anim]["rects"] ([x, y, w, h, ox, oy]).
Usage: python split_sheets.py [Size ...]
"""
import glob
import json
import math
import os
import sys

from PIL import Image

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))  # the repo folder
OUT = os.path.join(HERE, "art")
CORE = ["idle", "walk", "fall", "land", "jump", "drag"]            # ~0.28 MP: all that is needed to show him
SECOND = ["wave", "talk", "poof_in", "poof_out", "look", "sit", "surprised", "happy", "umb_idle", "umb_walk"]
MAX_PX = 420000


def pack(items):
    """items: [(key, w, h)] -> (positions {key: (x, y)}, (W, H)); deterministic from sizes only."""
    total = sum(w * h for _, w, h in items)
    width = max(max(w for _, w, _ in items), int(math.sqrt(total * 1.15)))
    order = sorted(items, key=lambda t: (-t[2], str(t[0])))
    x = y = shelf = 0
    pos = {}
    for key, w, h in order:
        if x + w > width:
            x, y, shelf = 0, y + shelf, 0
        pos[key] = (x, y)
        x += w
        shelf = max(shelf, h)
    return pos, (width, y + shelf)


def main():
    sizes = [d for d in sorted(os.listdir(OUT)) if os.path.isdir(os.path.join(OUT, d))
             and (len(sys.argv) < 2 or d.lower() in [a.lower() for a in sys.argv[1:]])]
    for size in sizes:
        d = os.path.join(OUT, size)
        mp = os.path.join(d, "meta.json")
        meta = json.load(open(mp, encoding="utf-8"))
        anims = meta["anims"]
        area = {n: sum(r[2] * r[3] for r in a["rects"]) for n, a in anims.items()}
        groups = {"core": [n for n in CORE if n in anims]}
        rest = [n for n in SECOND if n in anims] + sorted(n for n in anims if n not in groups["core"] and n not in SECOND)
        cur, cur_px, k = [], 0, 1
        for n in rest:
            if cur and cur_px + area[n] > MAX_PX:
                groups["g%d" % k] = cur
                cur, cur_px, k = [], 0, k + 1
            cur.append(n)
            cur_px += area[n]
        if cur:
            groups["g%d" % k] = cur
        layout, gmeta, agroup, gpos = {}, {}, {}, {}
        for g, names in groups.items():
            items = [((n, i), r[2], r[3]) for n in names for i, r in enumerate(anims[n]["rects"])]
            pos, size_wh = pack(items)
            layout[g] = (pos, size_wh)
            gmeta[g] = {"atlas": list(size_wh), "px": sum(w * h for _, w, h in items)}
            for n in names:
                agroup[n] = g
                gpos[n] = [list(pos[(n, i)]) for i in range(len(anims[n]["rects"]))]
        for f in sorted(glob.glob(os.path.join(d, "*.png"))):
            base = os.path.basename(f)
            if base in ("umbrella.png", "thumbs.png") or "@" in base:
                continue
            sheet = Image.open(f).convert("RGBA")
            slug = base[:-4]
            for g, names in groups.items():
                pos, (gw, gh) = layout[g]
                atlas = Image.new("RGBA", (gw, gh), (0, 0, 0, 0))
                for n in names:
                    for i, r in enumerate(anims[n]["rects"]):
                        atlas.paste(sheet.crop((r[0], r[1], r[0] + r[2], r[1] + r[3])), pos[(n, i)])
                atlas.save(os.path.join(d, "%s@%s.png" % (slug, g)))
            print("split", size, slug, flush=True)
        meta["groups"], meta["agroup"], meta["gpos"] = gmeta, agroup, gpos
        meta["group_order"] = list(groups)
        with open(mp, "w", encoding="utf-8") as fh:
            json.dump(meta, fh)
        print(size, {g: v["px"] for g, v in gmeta.items()})


if __name__ == "__main__":
    main()
