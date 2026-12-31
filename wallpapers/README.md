# Wallpapers

Two sets, made to go with the [desktop buddy](../README.md) and usable without it. Both keep a flat strip at the bottom for him to walk on.

![Corniche view](live/thumb.png)

## Live wallpaper: Alexandria (`live/`)

**Lighter native version:** [alexandria_live_wallpaper](../alexandria_live_wallpaper/README.md), written in Rust with no browser. What follows is the older Python version.

Seven animated views: the Corniche harbour, Bibliotheca Alexandrina, the city from above, Qaitbay Citadel, Stanley Bridge, Montaza Palace and Raml Station. Weather, sunrise and sunset come from [Open-Meteo](https://open-meteo.com/) (no API key), with rain, storms, fog and night lights.

**Needs:** Windows 10 or 11, Python 3 (with Tkinter for the tray menu; no packages to install), and Microsoft Edge or Chrome.

| To | Do |
|---|---|
| Start now | `start_wallpaper.bat` |
| Start now and at every login | `install_autostart.bat` |
| Stop | `stop_wallpaper.bat`, or Quit in the tray menu |
| Remove from startup and stop | `remove_autostart.bat` |

It draws behind your desktop icons. The tray icon picks the view (or rotates through them), pauses it and toggles the weather text. It pauses by itself for fullscreen apps, a locked screen and battery saver. `install_autostart.bat` adds a registry `Run` entry and a scheduled task, `AlexandriaLiveWallpaperWatchdog`; settings are in `%APPDATA%\AlexandriaWallpaper` and the log is `%TEMP%\alexandria_wp.log`.

Without the runner, you can open `index.html` in a browser (keys: W weather, T fast day, H text, L live), or add it to [Lively Wallpaper](https://github.com/rocksdanister/lively).

### Change the city

Edit `let LAT=31.2001,LON=29.9187;` near the top of `live/index.html` (for Lively, also the two values in `LivelyProperties.json`). This moves the weather and sun times only; the scenery and the "Alexandria" labels stay. Keep your PC clock on that city's time. While the buddy is running, his city's rain and wind are used too (see `character.json`).

### Change the scenes

The Corniche harbour is drawn in `index.html`. The other six are one file each in `live/scenes/`, and each calls `registerScene({id, title, build, draw, lights})`. To add one, copy a scene file, give it a new `id`, add its `<script>` tag in `index.html`, and add it to `VIEW_LABELS` in `live_wallpaper.py` so it shows in the tray menu. Scenes are drawn at 1920x1080, with the walkable strip starting at y=912.

## Still wallpapers (`stills/`)

A script that draws seven pixel-art wallpapers: dawn hills, seaside, pyramids at sunset and at night, a city at dusk and at night, and a cosy room.

```
pip install pillow
python make_wallpapers.py out
```

They are written to `out` in 1080p, 1440p and 4K. To have the buddy change them by time of day, copy the `wp_*.png` files from one size folder into `Pictures\RetroWallpapers`.
