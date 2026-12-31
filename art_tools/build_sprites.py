"""build_sprites.py - renders every outfit / animation / size into PNG sheets in the 'art' folder.

Needs Pillow once, to build:   pip install pillow     then     python art_tools/build_sprites.py
(The app itself only reads the finished PNGs.)  Usage: python build_sprites.py [Size ...]
"""
import json
import os
import sys

import sprite_art as art

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))  # the repo folder
CJ = os.path.join(HERE, "character.json")
OUT = os.path.join(HERE, "art")


def make_thumbs(d, cell=(58, 84)):
    """art/<Size>/thumbs.png: one idle-pose card picture per outfit (for the menu) + thumbs.json order."""
    from PIL import Image
    names = art.outfit_names(CJ)
    strip = Image.new("RGBA", (cell[0] * len(names), cell[1]), (0, 0, 0, 0))
    for i, outfit in enumerate(names):
        ch = art.load_character(CJ, outfit)
        im = art.render_figure(ch, art.ANIMATIONS["idle"][0][0], 0.6)
        bb = im.getchannel("A").getbbox()
        im = im.crop(bb)
        k = min((cell[0] - 4) / im.width, (cell[1] - 2) / im.height)
        im = im.resize((max(1, int(im.width * k)), max(1, int(im.height * k))), Image.LANCZOS)
        strip.alpha_composite(im, (i * cell[0] + (cell[0] - im.width) // 2, cell[1] - im.height))
    strip.save(os.path.join(d, "thumbs.png"), optimize=True)
    with open(os.path.join(d, "thumbs.json"), "w", encoding="utf-8") as f:
        json.dump({"cell": list(cell), "names": names}, f)


def main():
    sizes = [s for s in art.SIZES if len(sys.argv) < 2 or s.lower() in [a.lower() for a in sys.argv[1:]]]
    for size in sizes:
        d = os.path.join(OUT, size)
        os.makedirs(d, exist_ok=True)
        meta = None
        boxes = {}
        for outfit in art.outfit_names(CJ):               # pass 1: one shared atlas layout for every outfit
            art.frame_boxes(art.load_character(CJ, outfit), art.SIZES[size], boxes)
        pos, asize = art.layout(boxes)
        for outfit in art.outfit_names(CJ):
            ch = art.load_character(CJ, outfit)
            sheet, meta = art.render_sheet(ch, art.SIZES[size], boxes, pos, asize)
            sheet.save(os.path.join(d, outfit.lower().replace(" ", "_") + ".png"), optimize=True)
            print("built", size, outfit, flush=True)
        make_thumbs(d)
        usheet, umeta = art.render_umbrella_sheet(art.SIZES[size])
        usheet.save(os.path.join(d, "umbrella.png"), optimize=True)
        meta["umbrella"] = umeta
        with open(os.path.join(d, "meta.json"), "w", encoding="utf-8") as f:
            json.dump(meta, f)


if __name__ == "__main__":
    main()
