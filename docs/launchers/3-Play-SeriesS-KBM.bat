@echo off
setlocal
title Suspect Native - Series S (Keyboard + Mouse)
set "SUSPECT_NATIVE_ROOT=%~dp0"
if "%SUSPECT_NATIVE_ROOT:~-1%"=="\" set "SUSPECT_NATIVE_ROOT=%SUSPECT_NATIVE_ROOT:~0,-1%"

if exist "%SUSPECT_NATIVE_ROOT%\suspect-native.exe" goto :have_suspect
echo ERROR: suspect-native.exe not found in:
echo   %SUSPECT_NATIVE_ROOT%
echo Put this .bat file in the same folder as suspect-native.exe.
pause
exit /b 1
:have_suspect

rem The game beside suspect-native.exe first (suspect-native.exe in the game folder), else the folder in game-dir.txt.
set "SUSPECT_NATIVE_GAME_EXE=%SUSPECT_NATIVE_ROOT%\game_scarlett_master.exe"
if exist "%SUSPECT_NATIVE_GAME_EXE%" goto :have_game
if exist "%SUSPECT_NATIVE_ROOT%\game-dir.txt" goto :read_game_dir
echo ERROR: game_scarlett_master.exe is not beside suspect-native.exe, and there is no game-dir.txt.
echo Put suspect-native.exe and these .bat files into the game folder,
echo or run 1-Select-Game-Folder.bat to choose the game folder.
pause
exit /b 1

:read_game_dir
rem game-dir.txt is UTF-8 (written by 1-Select-Game-Folder.bat): read it with code page 65001, then restore.
set "SUSPECT_NATIVE_OLD_CP="
for /f "tokens=2 delims=:." %%c in ('chcp') do set /a "SUSPECT_NATIVE_OLD_CP=%%c"
chcp 65001 >nul
set /p "SUSPECT_NATIVE_GAME_DIR="<"%SUSPECT_NATIVE_ROOT%\game-dir.txt"
if defined SUSPECT_NATIVE_OLD_CP chcp %SUSPECT_NATIVE_OLD_CP% >nul
set "SUSPECT_NATIVE_GAME_DIR=%SUSPECT_NATIVE_GAME_DIR:"=%"
if "%SUSPECT_NATIVE_GAME_DIR:~-1%"=="\" set "SUSPECT_NATIVE_GAME_DIR=%SUSPECT_NATIVE_GAME_DIR:~0,-1%"
set "SUSPECT_NATIVE_GAME_EXE=%SUSPECT_NATIVE_GAME_DIR%\game_scarlett_master.exe"
if exist "%SUSPECT_NATIVE_GAME_EXE%" goto :have_game
echo ERROR: game_scarlett_master.exe not found at:
echo   %SUSPECT_NATIVE_GAME_EXE%
echo Please re-run 1-Select-Game-Folder.bat and pick the correct folder.
pause
exit /b 1

:have_game
set "SUSPECT_NATIVE_CONTROLS=mnk"
set "SUSPECT_NATIVE_PROMPTS=keys"
set "SUSPECT_NATIVE_MOUSE_CAMERA=direct"
set "SUSPECT_NATIVE_KEYBOARD_DRIVING=1"
set "SUSPECT_NATIVE_VEHICLE_AUTO_CENTER=0"
set "SUSPECT_NATIVE_DISPLAY_MODE=borderless"
set "SUSPECT_NATIVE_PRELOAD_THREADS=high"

echo Starting Suspect Native (Series S, Keyboard + Mouse)...
echo Game:     %SUSPECT_NATIVE_GAME_EXE%
echo Mode:     Keyboard + Mouse (PC key prompts, direct 1:1 mouse, keyboard driving)
echo In-game:  F1 = Settings, F3 = Stats panel, F7 = 1st-Person, Alt+Enter = Fullscreen
echo Settings, saves and logs stay in the Suspect Native folder (suspect-native.exe config shows where).
echo.

"%SUSPECT_NATIVE_ROOT%\suspect-native.exe" run "%SUSPECT_NATIVE_GAME_EXE%" --console series-s --execute
set "RC=%ERRORLEVEL%"
if "%RC%"=="0" exit /b 0
echo.
echo Suspect Native ended with code %RC%. Bundling the logs for a bug report:
"%SUSPECT_NATIVE_ROOT%\suspect-native.exe" zip-logs
echo Attach the zip named above to your report. Review it for personal information first.
pause
exit /b %RC%
