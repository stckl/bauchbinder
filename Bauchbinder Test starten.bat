@echo off
chcp 65001 >nul
title Bauchbinder - Testversion
cd /d "%~dp0"

where node >nul 2>nul
if errorlevel 1 (
  echo.
  echo FEHLER: Node.js wurde nicht gefunden.
  echo Bitte Node.js ^(LTS^) von https://nodejs.org installieren und danach erneut starten.
  echo.
  pause
  exit /b 1
)

if not exist "node_modules\electron\dist\electron.exe" (
  echo Abhaengigkeiten werden installiert ^(nur beim ersten Mal, dauert ein paar Minuten^) ...
  call npm install
  if errorlevel 1 (
    echo.
    echo FEHLER: "npm install" ist fehlgeschlagen. Bitte die Meldungen oben an Claude weitergeben.
    echo.
    pause
    exit /b 1
  )
)

echo.
echo Bauchbinder wird als Testversion gestartet.
echo Dieses Fenster bitte offen lassen - es schliesst sich, wenn die App beendet wird.
echo.
node scripts\dev.js
if errorlevel 1 (
  echo.
  echo Die Testversion wurde mit einem Fehler beendet. Bitte die Meldungen oben an Claude weitergeben.
  echo.
  pause
)
