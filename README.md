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
- [Rust](https://rustup.rs/), to build him.
- Python 3 with Pillow is needed only to redraw the art.

## Run

```
git clone https://github.com/omarashour04/baheeg.git
cd baheeg/rust
cargo build --release
target\release\baheeg.exe
```

No window opens; he just appears.

To start him with Windows, run `target\release\baheeg.exe --install-autostart`, or use right-click, Settings, "Start with Windows". This adds a registry `Run` entry and a scheduled task, `OmarBuddyWatchdog`, that brings him back within 5 minutes if he crashes.

## Stop

- Right-click him, then Quit, or run `baheeg.exe --stop`. He stays away until your next login or the next start.
- To remove him: `baheeg.exe --uninstall-autostart`, then `baheeg.exe --stop`, then delete the folder and `%APPDATA%\OmarBuddy`.

## Control API

Listens on `http://127.0.0.1:47832` (your computer only).

| Request | What it does |
|---|---|
| `GET /status` | What he is doing: outfit, visibility, mute, rain, pomodoro, available actions |
| `GET /weather` (`?refresh=1`) | The last weather reading |
| `POST /cmd` `{"cmd": ..., "value": ...}` | Sends a command |

Commands: `show hide toggle quit start outfit mute pomodoro timer say do follow windows talk reminders ground wallpaper weather recenter autostart`

```
{"cmd": "outfit",   "value": "Ferrari Jacket"}
{"cmd": "do",       "value": "dance"}
{"cmd": "pomodoro", "value": "25/5"}
{"cmd": "say",      "value": "Hello!"}
```

## Optional extras

"Ride the tram" works with the [live Alexandria wallpaper](wallpapers/README.md). Without it he simply finds no tram.

## Files

| File | Purpose |
|---|---|
| `character.json` | **Your buddy**: name, look, outfits, city |
| `rust/src/phrases.json`, `rust/src/data.json` | What he says: lines, jokes, app comments |
| `rust/src/` | The buddy: movement, menu, behaviours, weather, sounds, control API |
| `art_tools/` | Draws the character, defines the animations and builds the PNGs |
| `art/Small/` | The built art the app loads |

Your settings and your own lines are kept in `%APPDATA%\OmarBuddy`. The name "OmarBuddy" is also used for that folder and the startup entries; it is internal and you can leave it.

## License

[MIT](LICENSE). Copy it, change it and share it; keep the copyright notice.
