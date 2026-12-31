@echo off
cd /d "%~dp0"
powershell.exe -NoProfile -Command "$ErrorActionPreference='Stop'; Add-AppxPackage -Register (Join-Path $PWD 'AppxManifest.xml'); Write-Host 'Registered. Open Glimmer from the Start menu.'"
pause
