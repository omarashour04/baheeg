# Alexandria live wallpaper

An animated Alexandria behind the desktop icons, with real weather and daylight. Native Rust.

## Install

First install Git and Rust, as in the [main README](../README.md#install). Then:

```
git clone https://github.com/omarashour04/baheeg.git
cd baheeg\alexandria_live_wallpaper\rust
cargo build --release
.\target\release\alexandria.exe --install
```

It starts now and at every login. Other commands:

```
.\target\release\alexandria.exe              # start without adding it to startup
.\target\release\alexandria.exe --stop       # quit and restore the desktop
.\target\release\alexandria.exe --uninstall  # remove from startup
.\target\release\alexandria.exe --status
```

The tray icon picks the view, pauses and toggles the weather text. Settings: `%APPDATA%\AlexandriaWallpaper\settings.json`.

Needs Windows 10 or 11 and [Rust](https://rustup.rs/) to build.
