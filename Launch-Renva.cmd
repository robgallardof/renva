@echo off
setlocal
set "BIN=%~dp0target\release\renva.exe"
if not exist "%BIN%" (
  echo Renva release binary not found at "%BIN%".
  echo Run "pnpm run tauri build --no-bundle" first.
  pause
  exit /b 1
)
start "" "%BIN%"
