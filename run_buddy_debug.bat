@echo off
REM Same as run_buddy.bat but keeps a window open so you can see error messages.
cd /d "%~dp0"
python app.py
pause
