@echo off
setlocal
title Suspect Native - Step 2: Fix NVIDIA Shader Heap (Run as Administrator)
set "SUSPECT_NATIVE_ROOT=%~dp0"
if "%SUSPECT_NATIVE_ROOT:~-1%"=="\" set "SUSPECT_NATIVE_ROOT=%SUSPECT_NATIVE_ROOT:~0,-1%"

net session >nul 2>&1
if errorlevel 1 (
    echo ====================================================================
    echo  ERROR: Please right-click this file and choose:
    echo         "Run as administrator"
    echo ====================================================================
    echo.
    pause
    exit /b 1
)

echo ====================================================================
echo  STEP 2: Set NVIDIA Driver Shader Heap for suspect-native.exe (prevents 0x887A0005)
echo ====================================================================
echo.
echo  suspect-native.exe also sets 2048 MiB by itself at a start when the heap is
echo  below 1024 MiB. Use this file to set it before that, or to pick 1024.
echo.
echo  Choose your GPU VRAM size:
echo    [1] 2048 MiB - 12 GB+ VRAM (RTX 3060 12GB, 4070/4080/4090, 5070/5080/5090)
echo    [2] 1024 MiB -  8-10 GB VRAM (RTX 3070, 3080 10GB, 4060/4060 Ti 8GB)
echo.
choice /c 12 /n /m "Press 1 or 2: "
if errorlevel 2 (
    set "HEAP_MB=1024"
) else (
    set "HEAP_MB=2048"
)

echo.
if exist "%SUSPECT_NATIVE_ROOT%\suspect-native.exe" goto :have_suspect
echo ERROR: suspect-native.exe not found in:
echo   %SUSPECT_NATIVE_ROOT%
echo Put this .bat file in the same folder as suspect-native.exe.
pause
exit /b 1
:have_suspect
echo Applying NVIDIA profile (%HEAP_MB% MiB) to "%SUSPECT_NATIVE_ROOT%\suspect-native.exe"...
"%SUSPECT_NATIVE_ROOT%\suspect-native.exe" nv-profile --mb %HEAP_MB%
echo.
echo Verifying current status:
"%SUSPECT_NATIVE_ROOT%\suspect-native.exe" nv-profile
echo.
echo Done! Now launch one of the Play .bat files normally (NOT as administrator).
echo.
pause