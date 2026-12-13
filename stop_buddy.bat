@echo off
REM Stops the buddy until the next login (or until you double-click run_buddy.bat again).
cd /d "%~dp0"
if exist "%~dp0python_path.txt" (
  set "PYX="
  for /f "usebackq skip=1 delims=" %%P in ("%~dp0python_path.txt") do if not defined PYX set "PYX=%%P"
  if defined PYX if exist "%PYX%" ( "%PYX%" supervisor.py --stop & goto :eof )
)
where python >nul 2>nul && ( python supervisor.py --stop & goto :eof )
where py >nul 2>nul && ( py -3 supervisor.py --stop & goto :eof )
for %%D in ("%LOCALAPPDATA%\Programs\Python\Python312" "%LOCALAPPDATA%\Programs\Python\Python311" "%USERPROFILE%\anaconda3" "%USERPROFILE%\miniconda3") do if exist "%%~D\python.exe" ( "%%~D\python.exe" supervisor.py --stop & goto :eof )
echo Could not find Python.
