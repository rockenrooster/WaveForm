@echo off
rem Double-click me: opens the song menu (waveform-engine make).
setlocal
cd /d "%~dp0"
title StaticTrapeze Visualizer

rem The engine: a development folder's own build, or the one beside the app.
set "ENGINE=engine\target\release\waveform-engine.exe"
if not exist "%ENGINE%" set "ENGINE=waveform-engine.exe"
if not exist "%ENGINE%" (
    echo The engine is not built yet: run  .\build.ps1 -ExeOnly  in PowerShell.
    goto :fail
)

"%ENGINE%" make %*
if errorlevel 1 goto :fail
echo.
pause
exit /b 0

:fail
echo.
echo Something went wrong - see the message above.
pause
exit /b 1
