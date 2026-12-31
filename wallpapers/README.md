# Wallpapers

Two sets, made to go with the [desktop buddy](../README.md) and usable without it. Both keep a flat strip at the bottom for him to walk on.

![Corniche view](thumb.png)

## Live wallpaper: Alexandria

Seven animated views with real weather and daylight, written in Rust. It has its own folder, with install steps: [alexandria_live_wallpaper](../alexandria_live_wallpaper/README.md).

## Still wallpapers (`stills/`)

A script that draws seven pixel-art wallpapers: dawn hills, seaside, pyramids at sunset and at night, a city at dusk and at night, and a cosy room.

```
pip install pillow
python make_wallpapers.py out
```

They are written to `out` in 1080p, 1440p and 4K. To have the buddy change them by time of day, copy the `wp_*.png` files from one size folder into `Pictures\RetroWallpapers`.
