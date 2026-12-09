@echo off
rem Double-click this: it makes what an update of Kislap in the Microsoft Store needs,
rem and opens the page of the four steps. It is store\update.ps1 with -Open.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0update.ps1" -Open
echo.
pause
