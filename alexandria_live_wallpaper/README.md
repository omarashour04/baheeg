# Alexandria live wallpaper

An animated Alexandria behind the desktop icons, with real weather and daylight. Native Rust.

    cd rust
    cargo build --release                      # -> target\release\alexandria.exe
    target\release\alexandria.exe --install    # start now and at every login
    target\release\alexandria.exe --stop       # quit and restore the desktop
    target\release\alexandria.exe --uninstall  # remove from startup
    target\release\alexandria.exe --status

The tray icon picks the view, pauses and toggles the weather text. Settings: `%APPDATA%\AlexandriaWallpaper\settings.json`.

Needs Windows 10 or 11 and [Rust](https://rustup.rs/) to build.
