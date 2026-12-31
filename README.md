# baheeg: a desktop buddy that looks like you

A small cartoon character who lives on your Windows desktop. He wanders along the taskbar, naps, plays guitar, does push-ups, hops onto your windows, tells jokes and reminds you to drink water. When it rains in your city he puts on a jacket and opens an umbrella.

He ships looking like Omar and speaking Franco-Arabic (Egyptian Arabic in Latin letters). **You can turn him into yourself: see [MAKE_YOUR_OWN.md](MAKE_YOUR_OWN.md).**

**Wallpapers to go with him** (an animated Alexandria and seven pixel-art stills): see [the live wallpaper](alexandria_live_wallpaper/README.md) and [wallpapers/](wallpapers/README.md).

## Features

- Walks, sits, sleeps, dances, climbs the screen edges, peeks, rides on top of windows. You can drag and throw him.
- 14 outfits, picked from the right-click menu.
- Speech bubbles, jokes, moods, and comments on the app you are using (it reads the program name only, never window titles).
- Pomodoro, timer, water and break reminders, weather.
- Rain mode from live [Open-Meteo](https://open-meteo.com/) data, including gusts that steal the umbrella.
- 8-bit sound effects, and a local control API.

## Install

You need Windows 10 or 11. There is no ready-made download yet, so you build him once on your own PC.

1. Install [Git](https://git-scm.com/download/win).
2. Install [Rust](https://rustup.rs/). When it asks for the Visual Studio C++ Build Tools, let it install them (the "Desktop development with C++" part).
3. Open a new PowerShell window in the folder where you want him to live, and run:

```
git clone https://github.com/omarashour04/baheeg.git
cd baheeg\rust
cargo build --release
.\target\release\baheeg.exe
```

He appears on your taskbar. No window opens.

4. To start him with Windows:

```
.\target\release\baheeg.exe --install-autostart
```

This adds a registry `Run` entry and a scheduled task, `OmarBuddyWatchdog`, that brings him back within 5 minutes if he crashes. Right-click, Settings, "Start with Windows" does the same.

### The live wallpaper (optional)

From the `baheeg` folder:

```
cd alexandria_live_wallpaper\rust
cargo build --release
.\target\release\alexandria.exe --install
```

It starts now and at every login. Keep the clone's folder named `baheeg`, so the wallpaper can find him.

### Update

Stop what is running, then pull and build again:

```
cd baheeg
rust\target\release\baheeg.exe --stop
alexandria_live_wallpaper\rust\target\release\alexandria.exe --stop
git pull
```

Then run the `cargo build --release` steps above and start them again. Skip the wallpaper line if you do not use it.

## Stop

- Right-click him, then Quit, or run `baheeg.exe --stop`. He stays away until your next login or the next start.
- To remove him: `baheeg.exe --uninstall-autostart`, then `baheeg.exe --stop`, then delete the folder and `%APPDATA%\OmarBuddy`.
- To remove the wallpaper: `alexandria.exe --uninstall`, then `alexandria.exe --stop`.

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

"Ride the tram" works with the [live Alexandria wallpaper](alexandria_live_wallpaper/README.md). Without it he simply finds no tram.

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
