# baheeg (Rust)

The desktop buddy without Python: one small `.exe`, same sprite art, same control API (port 47832), same settings
(`%APPDATA%\OmarBuddy\settings.json`).

    cargo build --release          # -> target\release\baheeg.exe

Needs the sprite sheets in `..\art\Small` (built by the Python tools `build_sprites.py` and `split_sheets.py`).

Flags: `--ensure` (start only if not running and not quit), `--stop`, `--install-autostart`, `--uninstall-autostart`.
Env (testing): `BAHEEG_TEST=1` runs with no visible window and no single-instance lock, `BAHEEG_PORT` moves the API port.

Music: only the speaker loudness meter is read; nothing is recorded or sent.
