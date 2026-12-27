@echo off
setlocal
cd /d "%~dp0"
if not exist build mkdir build
where zig >nul 2>nul
if errorlevel 1 goto mingw
zig rc /fo build\settings.res settings.rc || exit /b 1
zig cc -target x86_64-windows-gnu -O2 test_recoil.c -o build\test_recoil.exe -lm || exit /b 1
build\test_recoil.exe || exit /b 1
zig cc -target x86_64-windows-gnu -O2 test_settings.c -o build\test_settings.exe -lcomctl32 -lcomdlg32 -lgdi32 -lshell32 -ldwmapi -ladvapi32 -lm || exit /b 1
build\test_settings.exe || exit /b 1
zig cc -target x86_64-windows-gnu -O2 test_dialog.c build\settings.res -o build\test_dialog.exe -lcomctl32 -lcomdlg32 -lgdi32 -lshell32 -ldwmapi -ladvapi32 -lm || exit /b 1
build\test_dialog.exe || exit /b 1
echo Tests passed.
exit /b 0
:mingw
windres settings.rc -O coff -o build\settings.o || exit /b 1
gcc -O2 test_recoil.c -o build\test_recoil.exe -lm || exit /b 1
build\test_recoil.exe || exit /b 1
gcc -O2 test_settings.c -o build\test_settings.exe -lcomctl32 -lcomdlg32 -lgdi32 -lshell32 -ldwmapi -ladvapi32 -lm || exit /b 1
build\test_settings.exe || exit /b 1
gcc -O2 test_dialog.c build\settings.o -o build\test_dialog.exe -lcomctl32 -lcomdlg32 -lgdi32 -lshell32 -ldwmapi -ladvapi32 -lm || exit /b 1
build\test_dialog.exe || exit /b 1
echo Tests passed.
