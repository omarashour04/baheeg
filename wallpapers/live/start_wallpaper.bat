@echo off
call "%~dp0_find_python.bat"
start "" "%PYW%" "%~dp0live_wallpaper.py"
