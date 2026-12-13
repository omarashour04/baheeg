@echo off
REM Double-click me to start your desktop buddy (supervisor.py keeps him alive).
setlocal
cd /d "%~dp0"

if exist "%~dp0python_path.txt" (
  set "PYW="
  for /f "usebackq delims=" %%P in ("%~dp0python_path.txt") do if not defined PYW set "PYW=%%P"
  if defined PYW if exist "%PYW%" ( start "" "%PYW%" "%~dp0supervisor.py" & exit /b 0 )
)

where pythonw >nul 2>nul
if %errorlevel%==0 ( start "" pythonw "%~dp0supervisor.py" & exit /b 0 )

where pyw >nul 2>nul
if %errorlevel%==0 ( start "" pyw "%~dp0supervisor.py" & exit /b 0 )

for %%D in ("%LOCALAPPDATA%\Programs\Python\Python312" "%LOCALAPPDATA%\Programs\Python\Python311" "%USERPROFILE%\anaconda3" "%USERPROFILE%\miniconda3" "%LOCALAPPDATA%\anaconda3" "%LOCALAPPDATA%\miniconda3" "C:\ProgramData\anaconda3" "C:\ProgramData\miniconda3") do (
  if exist "%%~D\pythonw.exe" (
    set "PATH=%%~D;%%~D\Library\bin;%%~D\Scripts;%PATH%"
    start "" "%%~D\pythonw.exe" "%~dp0supervisor.py"
    exit /b 0
  )
)

echo Could not find Python. Install it from https://www.python.org/downloads/ (tick "Add to PATH"),
echo or run:  python supervisor.py
pause
