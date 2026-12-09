@echo off
rem ============================================================
rem  Seppia Desktop - Chinese NSIS installer build
rem  output: installer\Seppia-win-desktop_v0.1b_x64-setup.exe
rem  note  : reuses the release cache in build\target
rem          (run build\build.bat first)
rem  wizard: welcome -> license (CC BY-NC-SA 4.0 full text)
rem          -> third-party credits -> install path -> install
rem          -> finish  (auto zh/en by OS language, per-user install)
rem  NOTE  : keep this file pure ASCII (cmd.exe mis-parses UTF-8
rem          multibyte chars in batch files on GBK consoles)
rem ============================================================
setlocal
cd /d "%~dp0.."
set "ROOT=%CD%"

echo [1/3] frontend build (fresh dist)...
cd /d "%ROOT%\frontend"
call npm run build
if errorlevel 1 goto :fail

echo [2/3] tauri build --bundles nsis (cache %ROOT%\build\target)...
set "CARGO_TARGET_DIR=%ROOT%\build\target"
cd /d "%ROOT%\src-tauri"
call ..\frontend\node_modules\.bin\tauri.cmd build --bundles nsis
if errorlevel 1 goto :fail
if not exist "%CARGO_TARGET_DIR%/release/bundle/nsis/*.exe" goto :fail

echo [3/3] copy installer to installer\ (renamed to Seppia-win-desktop_v0.1b_x64-setup.exe)...
cd /d "%CARGO_TARGET_DIR%/release/bundle/nsis"
del /q Seppia_*.exe >nul 2>&1
copy /y "Seppia-win-desktop_0.1.0_x64-setup.exe" "%ROOT%\installer\Seppia-win-desktop_v0.1b_x64-setup.exe" >nul
if errorlevel 1 goto :fail

echo.
echo INSTALLER READY: %ROOT%\installer\
exit /b 0

:fail
echo.
echo PACKAGING FAILED - see errors above.
exit /b 1
