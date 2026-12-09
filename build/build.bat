@echo off
rem ============================================================
rem  Seppia Desktop - one-shot release build
rem  output: build\bin\seppia-desktop.exe
rem  cache : build\target (Rust cache, safe to delete and rebuild)
rem  prereq: Rust (stable, MSVC) + Node.js >= 20
rem  NOTE  : keep this file pure ASCII (cmd.exe mis-parses UTF-8
rem          multibyte chars in batch files on GBK consoles)
rem ============================================================
setlocal
cd /d "%~dp0.."
set "ROOT=%CD%"

echo [1/3] frontend build...
cd /d "%ROOT%\frontend"
call npm run build
if errorlevel 1 goto :fail

echo [2/3] cargo release build (cache %ROOT%\build\target)...
cd /d "%ROOT%\src-tauri"
set "CARGO_TARGET_DIR=%ROOT%\build\target"
cargo build --release
if errorlevel 1 goto :fail

echo [3/3] copy artifact...
if not exist "%ROOT%\build\bin" mkdir "%ROOT%\build\bin"
copy /y "%CARGO_TARGET_DIR%\release\seppia-desktop.exe" "%ROOT%\build\bin\" >nul
if errorlevel 1 goto :fail

echo.
echo BUILD OK: %ROOT%\build\bin\seppia-desktop.exe
exit /b 0

:fail
echo.
echo BUILD FAILED - see errors above.
exit /b 1
