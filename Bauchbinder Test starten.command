#!/bin/bash
# Bauchbinder - Testversion auf dem Mac (Gegenstueck zu "Bauchbinder Test starten.bat")
# Hinweis: Diese Datei braucht Mac-Zeilenenden (LF), sonst startet sie nicht.
cd "$(dirname "$0")" || exit 1

if ! command -v node >/dev/null 2>&1; then
  echo
  echo "FEHLER: Node.js wurde nicht gefunden."
  echo "Bitte Node.js (LTS) von https://nodejs.org installieren und danach erneut starten."
  echo
  read -r -p "Enter zum Schliessen ..." _
  exit 1
fi

if [ ! -f "node_modules/electron/package.json" ]; then
  echo "Abhaengigkeiten werden installiert (nur beim ersten Mal, dauert ein paar Minuten) ..."
  if ! npm install; then
    echo
    echo "FEHLER: \"npm install\" ist fehlgeschlagen. Bitte die Meldungen oben an Claude weitergeben."
    echo
    read -r -p "Enter zum Schliessen ..." _
    exit 1
  fi
fi

# Electron nachbessern: Unter neueren Node.js-Versionen bricht das Auspacken von Electron
# manchmal still ab (dist halb leer, path.txt fehlt). Dann mit dem Mac-Werkzeug "ditto" auspacken.
if [ ! -f "node_modules/electron/path.txt" ] && [ -f "node_modules/electron/package.json" ]; then
  EV="$(node -p "require('./node_modules/electron/package.json').version")"
  EZ="$(find "$HOME/Library/Caches/electron" -name "electron-v$EV-darwin-$(uname -m).zip" 2>/dev/null | head -1)"
  if [ -z "$EZ" ]; then
    node node_modules/electron/install.js
    EZ="$(find "$HOME/Library/Caches/electron" -name "electron-v$EV-darwin-$(uname -m).zip" 2>/dev/null | head -1)"
  fi
  if [ -n "$EZ" ]; then
    echo "Electron wird ausgepackt ..."
    rm -rf node_modules/electron/dist && mkdir node_modules/electron/dist \
      && ditto -x -k "$EZ" node_modules/electron/dist \
      && printf 'Electron.app/Contents/MacOS/Electron' > node_modules/electron/path.txt
  fi
fi

echo
echo "Bauchbinder wird als Testversion gestartet."
echo "Dieses Fenster bitte offen lassen - es schliesst sich, wenn die App beendet wird."
echo
if ! node scripts/dev.js; then
  echo
  echo "Die Testversion wurde mit einem Fehler beendet. Bitte die Meldungen oben an Claude weitergeben."
  echo
  read -r -p "Enter zum Schliessen ..." _
fi
