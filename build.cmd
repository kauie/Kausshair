@echo off
setlocal
cd /d "%~dp0"
if not exist build mkdir build
where zig >nul 2>nul
if errorlevel 1 goto mingw
zig rc /fo build\settings.res settings.rc || exit /b 1
zig cc -target x86_64-windows-gnu -Os -s -municode "-Wl,--subsystem,windows" kausshair.c build\settings.res -o build\Kausshair.exe -lcomctl32 -lcomdlg32 -lgdi32 -lshell32 -ldwmapi -ladvapi32
exit /b %errorlevel%
:mingw
windres settings.rc -O coff -o build\settings.o || exit /b 1
gcc -Os -s -municode -mwindows kausshair.c build\settings.o -o build\Kausshair.exe -lcomctl32 -lcomdlg32 -lgdi32 -lshell32 -ldwmapi -ladvapi32 -lm
exit /b %errorlevel%
