# Make your own buddy

Almost everything about the character is in one file, `character.json`. Fork or clone the repo, edit it, rebuild the art, and he is you.

First get him running by following [Install](README.md#install). Rebuilding the art also needs [Python 3](https://www.python.org/downloads/) (tick "Add to PATH" when installing).

## 1. Edit `character.json`

### Name and city

```json
"name": "Sara",
"city": {"name": "Cairo", "lat": 30.0444, "lon": 31.2357},
```

The name appears in greetings and at the top of the menu. The city drives the weather and rain mode. Find your latitude and longitude on any map. These two need only a restart, not a rebuild.

If `%APPDATA%\OmarBuddy\character.json` exists, he reads that file in place of the one in the repo. The art scripts always read the one in the repo.

### Your face (`base`)

| Key | Values |
|---|---|
| `skin` | colour, such as `"#f1c7a5"` or `"#8d5a3b"` |
| `hair` | colour |
| `hair_style` | `"messy"`, `"long"` or `"bald"` |
| `eyes` | colour |
| `glasses` | `"octagon"`, `"round"` or `"none"` |
| `glasses_color` | colour |
| `stubble` | `true` or `false` |
| `outline` | colour of the cartoon outline |
| `hat` | `"none"` or `"cap"` (with `hat_color`) |

Any of these can also be set inside one outfit, for example glasses only with your hoodie.

## 2. Add or change outfits

Each entry under `outfits` is one item in the menu:

```json
"Purple Hoodie": {
  "shirt": "#6b4fa0",
  "shirt_detail": "hoodie",
  "accent": "#f2f2f2",
  "sleeves": "long",
  "pants": "#2c2f3d"
}
```

| Key | Values |
|---|---|
| `shirt`, `accent`, `pants` | colours |
| `shirt_detail` | `"button_shirt"`, `"hoodie"`, `"trim"`, `"stripe"`, `"puffer"`, `"ferrari"` (racing jacket with lettering), or `"plain"` |
| `sleeves` | `"short"` or `"long"` |
| `baggy`, `watch`, `hood`, `jeans`, `pleats` | `true` or `false` |
| `pants_stripe`, `cuff` | colours |
| `shoe_upper`, `shoe_sole`, `shoe_accent` | colours |

You can also mix and match: define tops, bottoms and shoes once under `pieces`, then write `{"top": "White Shirt", "bottom": "Blue Jeans", "shoes": "White Shoes"}`.

Also set:

- `default_outfit`: what he wears the first time. After that he keeps the outfit you last picked.
- `rain_outfit`: what he puts on when it rains.

Delete any outfit you do not want, and point the two names above at outfits that exist.

## 3. Rebuild the art

Stop the buddy first (`rust\target\release\baheeg.exe --stop`), then in the repo folder:

```
pip install -r art_tools/requirements-build.txt
python art_tools/build_sprites.py
python art_tools/split_sheets.py
```

Run both scripts, in that order. It takes a few minutes. Then start him again.

If you added or renamed an outfit, it shows in the Outfit menu once the art is built.

If you build in a copy of the folder while he is running elsewhere, copy the new files from `art/Small` across in this order: all `*@*.png`, `thumbs.png`, `thumbs.json`, `umbrella.png`, and `meta.json` last. Then restart him.

## 4. Make him talk like you

- `rust/src/phrases.json`: every line, grouped by situation (`click`, `dance`, `rain_start` and so on). Edit them freely and keep the group names. `{name}` in a line becomes your buddy's name. Keep any `%d` or `%s` placeholders.
- `rust/src/data.json`: jokes and what he says about particular programs.
- After editing either, run `cargo build --release` again.
- To add lines without building, put them in `%APPDATA%\OmarBuddy\my_phrases.txt` or in a `phrases.txt` in the repo folder, one `category: text` per line. A line without a category is said when he is idle. Restart him afterwards.
- A few short messages (weather descriptions, some reminders and greetings) are written directly in `rust/src/main.rs`.

The built-in lines are in Franco-Arabic and mention Alexandria and the sea, so change those if you live elsewhere.

## 5. Going further

For a new hairstyle, hat or shirt design, edit `art_tools/sprite_art.py`: `draw_hair_front` and `draw_hair_back`, `draw_cap`, `draw_torso`. The umbrella colours are `UMB_RED` and `UMB_BLK`. New animations go in `art_tools/anim_defs.py`. Rebuild the art afterwards.
