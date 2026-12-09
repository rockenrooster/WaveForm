@echo off
rem Double-click me. Creates the Python environment on first run, then opens the song menu.
setlocal
cd /d "%~dp0"
title StaticTrapeze Visualizer

rem A venv breaks if the folder is moved, so test it instead of trusting that it exists.
".venv\Scripts\python.exe" -c "import moderngl, numpy, PIL" >nul 2>&1
if errorlevel 1 (
    echo Setting up the Python environment, one time only...
    if exist ".venv" rmdir /s /q ".venv"
    py -3.14 -m venv .venv 2>nul || py -3 -m venv .venv || goto :fail
    ".venv\Scripts\python.exe" -m pip install --disable-pip-version-check -q -r requirements.txt || goto :fail
)

".venv\Scripts\python.exe" -m stviz %*
if errorlevel 1 goto :fail
echo.
pause
exit /b 0

:fail
echo.
echo Something went wrong - see the message above.
pause
exit /b 1
