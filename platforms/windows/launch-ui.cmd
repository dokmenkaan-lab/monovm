@echo off
start "" /B "%~dp0monovm.exe" ui 127.0.0.1:7420
timeout /t 1 /nobreak >nul
start "" "http://127.0.0.1:7420"
