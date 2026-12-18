@echo off
setlocal
cd /d "%~dp0"
if exist axiom.exe goto run
set "MSYS=C:\msys64"
if exist "%MSYS%\usr\bin\bash.exe" goto build
where winget >nul 2>nul || goto fail
winget install --id MSYS2.MSYS2 -e --accept-package-agreements --accept-source-agreements
if not exist "%MSYS%\usr\bin\bash.exe" goto fail
:build
set MSYSTEM=UCRT64
set CHERE_INVOKING=1
"%MSYS%\usr\bin\bash.exe" -lc "bash ./build.sh"
if errorlevel 1 goto fail
if not exist axiom.exe goto fail
:run
axiom.exe
exit /b %errorlevel%
:fail
echo Build failed. Install MSYS2 at C:\msys64 or check the build output.
pause
exit /b 1
