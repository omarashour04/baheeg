@echo off
rem Starts the live wallpaper automatically at every Windows login, and starts it now.
call "%~dp0_find_python.bat"
"%PY%" "%~dp0live_wallpaper.py" --install
start "" "%PYW%" "%~dp0live_wallpaper.py"
echo Done. The wallpaper will start by itself at every login.
pause
