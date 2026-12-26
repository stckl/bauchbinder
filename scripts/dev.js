#!/usr/bin/env node
/**
 * Startet Bauchbinder als Testversion direkt aus dem Quellcode.
 *
 * Ablauf: erst den Vite-Entwicklungsserver (Port 3000) starten, warten bis er
 * erreichbar ist, dann die Electron-App öffnen. Wird die App geschlossen,
 * wird auch der Vite-Server wieder beendet.
 *
 * Aufruf: node scripts/dev.js   (oder: npm run dev:app)
 */
const { spawn } = require('child_process');
const http = require('http');
const path = require('path');

const root = path.join(__dirname, '..');
const DEV_URL = 'http://localhost:3000/index.html';
const WAIT_TIMEOUT_MS = 60000;

let vite = null;
let electron = null;
let shuttingDown = false;

function shutdown(code) {
  if (shuttingDown) return;
  shuttingDown = true;
  if (electron && electron.exitCode === null) electron.kill();
  if (vite && vite.exitCode === null) vite.kill();
  process.exit(code);
}

function waitForVite() {
  const started = Date.now();
  return new Promise((resolve, reject) => {
    const attempt = () => {
      if (shuttingDown) return;
      const req = http.get(DEV_URL, (res) => {
        res.resume();
        resolve();
      });
      req.on('error', () => {
        if (Date.now() - started > WAIT_TIMEOUT_MS) {
          reject(new Error('Der Vite-Server ist nach 60 Sekunden nicht erreichbar.'));
        } else {
          setTimeout(attempt, 300);
        }
      });
      req.setTimeout(2000, () => req.destroy());
    };
    attempt();
  });
}

let viteBin;
let electronBin;
try {
  viteBin = path.join(path.dirname(require.resolve('vite/package.json', { paths: [root] })), 'bin', 'vite.js');
  electronBin = require(require.resolve('electron', { paths: [root] }));
} catch (err) {
  console.error('\nFEHLER: Die Abhängigkeiten fehlen. Bitte zuerst im Projektordner "npm install" ausführen.\n(' + err.message + ')');
  process.exit(1);
}

console.log('[Bauchbinder] Starte Vite-Server ...');
vite = spawn(process.execPath, [viteBin], { cwd: root, stdio: 'inherit' });
vite.on('exit', (code) => {
  if (shuttingDown) return;
  console.error('\nFEHLER: Der Vite-Server wurde unerwartet beendet (Code ' + code + ').');
  console.error('Häufigste Ursache: Port 3000 ist schon belegt, z.B. weil die Testversion bereits läuft.');
  shutdown(1);
});

waitForVite()
  .then(() => {
    console.log('[Bauchbinder] Vite läuft, starte App ...');
    // ELECTRON_RUN_AS_NODE würde Electron als reines Node starten -> sicherheitshalber entfernen
    const env = Object.assign({}, process.env);
    delete env.ELECTRON_RUN_AS_NODE;
    electron = spawn(electronBin, ['.'].concat(process.argv.slice(2)), { cwd: root, stdio: 'inherit', env });
    electron.on('exit', (code) => {
      console.log('[Bauchbinder] App beendet.');
      shutdown(code || 0);
    });
  })
  .catch((err) => {
    console.error('\nFEHLER: ' + err.message);
    shutdown(1);
  });

process.on('SIGINT', () => shutdown(0));
process.on('SIGTERM', () => shutdown(0));
