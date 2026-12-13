@echo off
where pythonw >nul 2>&1 && (set "PYW=pythonw" & set "PY=python") || (set "PYW=%USERPROFILE%\anaconda3\pythonw.exe" & set "PY=%USERPROFILE%\anaconda3\python.exe")
