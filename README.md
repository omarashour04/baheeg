# baheeg: a desktop buddy that looks like you

A small cartoon character who lives on your Windows desktop. He wanders along the taskbar, naps, plays guitar, does push-ups, hops onto your windows, tells jokes and reminds you to drink water. When it rains in your city he puts on a jacket and opens an umbrella.

He ships looking like Omar and speaking Franco-Arabic (Egyptian Arabic in Latin letters). **You can turn him into yourself: see [MAKE_YOUR_OWN.md](MAKE_YOUR_OWN.md).**

**Wallpapers to go with him** (an animated Alexandria and seven pixel-art stills): see [wallpapers/](wallpapers/README.md).

## Features

- Walks, sits, sleeps, dances, climbs the screen edges, peeks, rides on top of windows. You can drag and throw him.
- 14 outfits, picked from the right-click menu.
- Speech bubbles, jokes, moods, and comments on the app you are using (it reads the program name only, never window titles).
- Pomodoro, timer, water and break reminders, weather.
- Rain mode from live [Open-Meteo](https://open-meteo.com/) data, including gusts that steal the umbrella.
- 8-bit sound effects, and a local control API.

## Requirements

- Windows 10 or 11.
- Python 3 with Tkinter (included in the python.org installer; tick "Add to PATH"). Developed on Python 3.12.
- No packages are needed to run him. Pillow is needed only to redraw the art.

## Run

```
git clone https://github.com/omarashour04/baheeg.git
cd baheeg
```

Then double-click `run_buddy.bat`. No window opens; he just appears.

**Note:** on first run he adds himself to your Windows startup (a registry `Run` entry) and creates a scheduled task, `OmarBuddyWatchdog`, that brings him back within 5 minutes if he crashes. To turn both off, use right-click, Settings, "Start with Windows", or run `python supervisor.py --uninstall`.

If something goes wrong, `run_buddy_debug.bat` keeps a console open with the error.

## Stop

- Right-click him, then Quit. He stays away until your next login or the next `run_buddy.bat`.
- Or double-click `stop_buddy.bat`.
- To remove him: `python supervisor.py --uninstall`, then `python supervisor.py --stop`, then delete the folder and `%APPDATA%\OmarBuddy`.

Other commands: `python supervisor.py --status`, `--install`.

## Control API

Listens on `http://127.0.0.1:47832` (your computer only).

| Request | What it does |
|---|---|
| `GET /status` | What he is doing: outfit, visibility, mute, rain, pomodoro, available actions |
| `GET /weather` (`?refresh=1`) | The last weather reading |
| `POST /cmd` `{"cmd": ..., "value": ...}` | Sends a command |

Commands: `show hide toggle quit start outfit mute pomodoro timer say do follow windows talk reminders ground wallpaper wallpaper_auto weather recenter autostart`

```
{"cmd": "outfit",   "value": "Ferrari Jacket"}
{"cmd": "do",       "value": "dance"}
{"cmd": "pomodoro", "value": "25/5"}
{"cmd": "say",      "value": "Hello!"}
```

## Optional extras

"Ride the tram" and the "Ground: wallpaper strip" option work with the [live Alexandria wallpaper](wallpapers/README.md). Without it he simply finds no tram. "Change wallpaper by time of day" uses images in `Pictures\RetroWallpapers`, named `wp_01_*.png` to `wp_07_*.png`; the [still wallpaper generator](wallpapers/README.md#still-wallpapers-stills) makes a set.

## Files

| File | Purpose |
|---|---|
| `character.json` | **Your buddy**: name, look, outfits, city |
| `phrases.py`, `nokat.py`, `app_react.py` | What he says: lines, jokes, app comments |
| `app.py` | The buddy: movement, menu, behaviours, weather, control API |
| `supervisor.py` | Keeps him running; start, stop, install, uninstall |
| `sprite_art.py`, `anim_defs.py` | Draws the character and defines the animations |
| `build_sprites.py`, `split_sheets.py` | Turn that drawing into the PNGs in `art/` |
| `sprites.py` | Loads the PNGs |
| `menu_ui.py`, `timer_ui.py`, `winutil.py`, `sounds.py`, `tram.py` | Menu, timer window, Windows helpers, sounds, tram feed |
| `art/Small/` | The built art the app loads |

Your settings and your own lines are kept in `%APPDATA%\OmarBuddy`. The name "OmarBuddy" is also used for that folder and the startup entries; it is internal and you can leave it.

## License

[MIT](LICENSE). Copy it, change it and share it; keep the copyright notice.
