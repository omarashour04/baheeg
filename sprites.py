"""sprites.py - loads the pre-rendered smooth sprite sheets (plain tkinter, no Pillow needed).

The art is drawn by sprite_art.py / build_sprites.py into  art/<Size>/<outfit>.png  plus art/meta.json.
Sheet layout: one row per animation, one column per frame, all facing right.
Left-facing frames are mirrored on the fly.
"""
import json
import os

SIZES = {"Small": 150}      # frame height in pixels (before DPI step-up)
ORDER = ["Small"]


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


def slug(outfit):
    return outfit.lower().replace(" ", "_")


def pick_size(art_root, name, dpi=1.0):
    """Folder for a size name; on very high-DPI screens use the next size up."""
    i = 0
    for j in (i,):
        meta = os.path.join(art_root, ORDER[j], "meta.json")
        if os.path.exists(meta):
            return ORDER[j], _read(meta)
    raise FileNotFoundError("no sprite art in %s - run build_sprites.py" % art_root)


def load_sheet(tk, art_root, size_name, outfit, group="core"):
    """One small per-group sheet (art/<Size>/<outfit>@<group>.png): fast to decode."""
    d = os.path.join(art_root, size_name)
    path = os.path.join(d, "%s@%s.png" % (slug(outfit), group))
    if not os.path.exists(path):          # outfit added later: fall back to the first outfit found
        names = sorted(f for f in os.listdir(d) if f.endswith("@%s.png" % group))
        path = os.path.join(d, names[0])
    return tk.PhotoImage(file=path)


def cut_frame(tk, sheet, meta, anim, index, mirror):
    """Returns (image, offset_x, offset_y): where to draw the cropped frame inside the full frame."""
    _, _, w, h, ox, oy = meta["anims"][anim]["rects"][index]
    x, y = meta["gpos"][anim][index]
    img = tk.PhotoImage()
    img.tk.call(img, "copy", sheet, "-from", x, y, x + w, y + h)
    if mirror:
        flipped = tk.PhotoImage()
        flipped.tk.call(flipped, "copy", img, "-subsample", -1, 1)
        return flipped, meta["frame_w"] - ox - w, oy
    return img, ox, oy


def load_umbrella(tk, art_root, size_name):
    path = os.path.join(art_root, size_name, "umbrella.png")
    return tk.PhotoImage(file=path) if os.path.exists(path) else None


def cut_umbrella(tk, sheet, meta, row, index):
    fs = meta["umbrella"]["frame"]
    img = tk.PhotoImage()
    img.tk.call(img, "copy", sheet, "-from", index * fs, row * fs, (index + 1) * fs, (row + 1) * fs)
    return img
