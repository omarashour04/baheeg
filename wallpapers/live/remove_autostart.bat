@echo off
call "%~dp0_find_python.bat"
"%PY%" "%~dp0live_wallpaper.py" --uninstall
"%PY%" "%~dp0live_wallpaper.py" --stop
pause
