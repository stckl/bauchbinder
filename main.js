const { app, BrowserWindow, globalShortcut, ipcMain: ipc, screen, Menu } = require('electron')
// Name des Programms (Menü, Fenster, Meldungen). Der Ordner für Einstellungen und den letzten Stand bleibt, wo er war.
const APP_NAME = 'Bauchbinder Free';
{
  const userDataDir = app.getPath('userData');
  app.setName(APP_NAME);
  app.setPath('userData', userDataDir);
}
const isDev = !app.isPackaged
require('@electron/remote/main').initialize()
const path = require('path')
const url = require('url')
const express = require('express');
const expressapp = express();
const http = require('http').Server(expressapp);
const io = require('socket.io')(http, {
  cors: { origin: "*", methods: ["GET", "POST"] }
});
const fs = require('fs');
const { dialog } = require('electron');

// ---------- Projektdatei per Doppelklick / „Öffnen mit“ (.bbr, auch .json) ----------
// macOS meldet die Datei über "open-file" (auch vor "ready"), Windows/Linux geben sie beim Start mit.
// Läuft Bauchbinder schon, reicht ein zweiter Start die Datei an das laufende Programm weiter und beendet sich.
const isProjectFile = (p) => typeof p === 'string' && /\.(bbr|json)$/i.test(p) && fs.existsSync(p);
const projectFileFromArgs = (argv) => (argv || []).slice(1).find(isProjectFile) || null;
let pendingProjectFile = projectFileFromArgs(process.argv);
let projectFileReceiver = false;   // die Oberfläche hat sich gemeldet und nimmt Dateien an
const openProjectFile = (p) => {
  if (!isProjectFile(p)) return;
  if (!projectFileReceiver || !win || win.isDestroyed()) { pendingProjectFile = p; return; }
  if (win.isMinimized()) win.restore();
  win.show(); win.focus();
  win.webContents.send('bb-menu-file', { action: 'openpath', path: p });
};
app.on('open-file', (event, p) => { event.preventDefault(); openProjectFile(p); });
// Nur bei einer Datei: läuft schon ein Bauchbinder, bekommt er die Datei, dieser Start endet hier
if (!app.requestSingleInstanceLock({ projectFile: pendingProjectFile }) && pendingProjectFile) {
  app.quit();
  return;
}
app.on('second-instance', (event, argv, cwd, extra) => {
  const p = (extra && extra.projectFile) || projectFileFromArgs(argv);
  if (p) openProjectFile(p);
  else if (win && !win.isDestroyed()) { if (win.isMinimized()) win.restore(); win.show(); win.focus(); }
});
ipc.handle('project-file-pending', () => {
  projectFileReceiver = true;
  const p = pendingProjectFile;
  pendingProjectFile = null;
  return p;
});
// Keine Töne: Windows spielt bei Meldungsfenstern mit Standard-Symbol (Info, Frage, Warnung, Fehler) den passenden
// Systemklang ab. Deshalb laufen alle Meldungen der App ohne diesen Typ (type 'none') und zeigen stattdessen das
// Bauchbinder-Symbol – dann bleibt Windows still. Gilt auch für showErrorBox.
(() => {
  let icon = null;
  const silent = (o) => {
    const opts = Object.assign({}, o, { type: 'none' });
    if (!opts.icon) {
      try { if (!icon) icon = require('electron').nativeImage.createFromPath(path.join(__dirname, 'assets/icons/64x64.png')); if (!icon.isEmpty()) opts.icon = icon; } catch (e) { /* ohne Symbol */ }
    }
    return opts;
  };
  for (const name of ['showMessageBox', 'showMessageBoxSync']) {
    const orig = dialog[name].bind(dialog);
    dialog[name] = (a, b) => (b !== undefined || (a && typeof a.isDestroyed === 'function')) ? orig(a, silent(b)) : orig(silent(a));
  }
  dialog.showErrorBox = (title, content) => dialog.showMessageBoxSync({ title: APP_NAME, message: String(title || ''), detail: String(content || ''), buttons: ['OK'] });
})();
const winston = require('winston');
const { createProxyMiddleware } = require('http-proxy-middleware');

const logger = winston.createLogger({
  level: 'info',
  format: winston.format.combine(
    winston.format.timestamp(),
    winston.format.json()
  ),
  transports: [
    new winston.transports.File({ filename: 'debug.log' }),
    new winston.transports.Console()
  ]
});


let win, winEditor;
let data = [{ name: 'Max Mustermann', title: 'Beispiel-Titel für Bauchbinde', image: null }];
let activeLowerThirdId = null;
let activeLowerThirdData = null;

let lastDesign = {
  white: { 
    width: 10, left: 5, bottom: 7, height: 1, fixedWidth: false, fixedHeight: false,
    color: 'rgba(255,255,255,0.8)', 
    paddingTop: 2.6, paddingRight: 5, paddingBottom: 2.6, paddingLeft: 5, borderradius: 0, 
    divalign: 0, textalign: 0, overflow: 'hidden', textOverflow: 'visible',
    flexAlign: 'center', flexJustify: 'center', flexGap: 2, imageHeight: true, imageManualHeight: 10
  },
  container: {
    left: { enabled: false, value: 0 },
    right: { enabled: false, value: 0 },
    top: { enabled: false, value: 0 },
    bottom: { enabled: true, value: 7 },
    width: { enabled: false, value: 100 },
    height: { enabled: false, value: 100 }
  },
  layoutOrder: [
    { id: '.logo', name: 'Bild (Global)', alignSelf: 'auto' },
    { id: '.image', name: 'Bild (Bauchbinde)', alignSelf: 'auto' },
    { id: '.text', name: 'Text', alignSelf: 'auto' }
  ],
  logoStyle: { height: 10, width: 0, radius: 0, opacity: 1, marginLeft: 0, marginRight: 0, position: 'static', x: 0, y: 0, fitHeight: false },
  imageStyle: { height: 10, width: 0, radius: 0, opacity: 1, marginLeft: 0, marginRight: 0, position: 'static', x: 0, y: 0, fitHeight: false },
  h1: { fontfamily: 'Helvetica, Arial, sans-serif', fontsize: 5, italic: false, color: '#000000' },
  h2: { fontfamily: 'Helvetica, Arial, sans-serif', fontsize: 3.7, italic: false, color: '#000000' },
  unifiedCss: `.bauchbinde {
  display: flex;
  width: 100%;
  left: 0;
  right: 0;
  bottom: 7vh;
  justify-content: flex-start;
}

.bauchbinde-box {
  min-width: 10vw;
  min-height: 1vh;
  margin: 0 5vw;
  background: rgba(255,255,255,0.8);
  border-radius: 0px;
  padding: 2.6vh 5vh 2.6vh 5vh;
  text-align: left;
  overflow: hidden;
  align-items: center;
  justify-content: center;
  gap: 2vh;
}

.logo {
  height: 10vh;
  width: auto;
  border-radius: 0px;
  opacity: 1;
  margin-left: 0vh;
  margin-right: 0vh;
}

.image {
  height: 10vh;
  width: auto;
  border-radius: 0px;
  opacity: 1;
  margin-left: 0vh;
  margin-right: 0vh;
}

.logo { order: 1; align-self: auto; }
.image { order: 2; align-self: auto; }
.text { order: 3; align-self: auto; }

.text {
  overflow: visible;
}

h1 {
  font-family: Helvetica, Arial, sans-serif;
  font-size: 5vh;
  line-height: 5vh;
  color: #000000;
  font-weight: normal;
  font-style: normal;
  text-transform: none;
  font-variant: normal;
}

h2 {
  font-family: Helvetica, Arial, sans-serif;
  font-size: 3.7vh;
  line-height: 3.7vh;
  color: #000000;
  font-weight: normal;
  font-style: normal;
  text-transform: none;
  font-variant: normal;
}
`,
  logo: null
};

let lastAnimation = {
  type: 'structured',
  duration: 1000,
  easing: 'easeInOutCirc',
  code: '',
  show: [{ selector: '.bauchbinde-box', properties: { opacity: [0, 1] }, duration: 1000, delay: 0, easing: 'easeInOutCirc' }],
  hide: [{ selector: '.bauchbinde-box', properties: { opacity: [1, 0] }, duration: 750, delay: 0, easing: 'easeInOutCirc' }]
};

// ============ Stand automatisch behalten ============
// Bauchbinden, Gestaltung und Animation werden bei jeder Änderung in den Benutzerordner der App
// geschrieben und beim nächsten Start wieder geladen. Die Datei ist wie eine Projektdatei aufgebaut
// und lässt sich deshalb auch über "Öffnen" laden.
const cloneState = (v) => JSON.parse(JSON.stringify(v));
const DEFAULT_STATE = cloneState({ lowerthirds: data, design: lastDesign, animation: lastAnimation });
const stateFile = () => path.join(app.getPath('userData'), 'letzter-stand.json');
let stateSaveTimer = null;
const stateInfo = { savedAt: null, error: null };

function saveStateNow() {
  clearTimeout(stateSaveTimer);
  stateSaveTimer = null;
  try {
    const file = stateFile();
    const savedAt = new Date().toISOString();
    fs.mkdirSync(path.dirname(file), { recursive: true });
    // erst in eine Nebendatei schreiben, dann umbenennen: so bleibt nie eine halbe Datei zurück
    fs.writeFileSync(file + '.tmp', JSON.stringify({ format: 'bauchbinder-stand', savedAt, lowerthirds: data, design: lastDesign, animation: lastAnimation, uiLang, playout: { autoHide: autoHideSeconds, autoHideLast }, groups: groupList }));
    fs.renameSync(file + '.tmp', file);
    stateInfo.savedAt = savedAt;
    stateInfo.error = null;
  } catch (err) {
    stateInfo.error = 'Automatisches Sichern fehlgeschlagen: ' + err.message;
    logger.error(stateInfo.error);
  }
  if (win) win.webContents.send('state-info', stateInfo);
}

function scheduleStateSave() {
  clearTimeout(stateSaveTimer);
  stateSaveTimer = setTimeout(saveStateNow, 1500);
}


function loadSavedState() {
  const file = stateFile();
  if (!fs.existsSync(file)) return;
  try {
    const saved = JSON.parse(fs.readFileSync(file, 'utf8'));
    if (!Array.isArray(saved.lowerthirds) || !saved.design || typeof saved.design.unifiedCss !== 'string' || !saved.animation) {
      throw new Error('Die Datei hat nicht den erwarteten Aufbau.');
    }
    data = saved.lowerthirds;
    lastDesign = saved.design;
    lastAnimation = saved.animation;
    if (saved.uiLang === 'de' || saved.uiLang === 'en') uiLang = saved.uiLang;
    if (saved.playout) {
      autoHideSeconds = Math.max(0, Math.min(3600, Math.round(Number(saved.playout.autoHide) || 0)));
      autoHideLast = Math.max(1, Math.min(3600, Math.round(Number(saved.playout.autoHideLast) || autoHideSeconds || 8)));
    }
    groupList = Array.isArray(saved.groups) ? saved.groups.map(cleanGroupName).filter(Boolean) : [];
    ensureUids(data);
    syncGroups();
    stateInfo.savedAt = saved.savedAt || null;
  } catch (err) {
    // Eine beschädigte Datei wird nicht überschrieben, sondern aufgehoben; die App startet mit dem Anfangszustand
    const keep = file.replace(/\.json$/, '') + '.defekt-' + Date.now() + '.json';
    let kept = true;
    try { fs.renameSync(file, keep); } catch (e) { kept = false; }
    stateInfo.error = 'Der letzte Stand konnte nicht geladen werden (' + err.message + '). '
      + (kept ? 'Die Datei wurde aufgehoben: ' + keep : 'Die Datei liegt noch hier und wird beim nächsten Sichern überschrieben: ' + file);
    logger.error(stateInfo.error);
  }
}

expressapp.set('port', process.env.PORT || 5001);

// Disable caching in dev mode
if (isDev) {
    expressapp.use((req, res, next) => {
        res.header('Cache-Control', 'private, no-cache, no-store, must-revalidate');
        res.header('Expires', '-1');
        res.header('Pragma', 'no-cache');
        next();
    });
}

// 1. Root Route: Always serve Playout
expressapp.get('/', (req, res, next) => {
    if (isDev) {
        req.url = '/bauchbinde_h5.html';
        next();
    } else {
        const prodPath = path.join(__dirname, 'dist/bauchbinde_h5.html');
        if (fs.existsSync(prodPath)) {
            res.sendFile(prodPath);
        } else {
            res.status(404).send('Playout files not found.');
        }
    }
});

// 1a. Luma-Key: dieselbe Ausgabeseite auf schwarzem Hintergrund – für den Luma-Key am Mischer
//     (Browser im Vollbild auf dem Ausgang zum Mischer, oder als Quelle in vMix/OBS)
expressapp.get('/luma', (req, res, next) => {
    if (req.originalUrl.split('?')[0].endsWith('/')) return res.redirect('/luma');
    if (isDev) {
        req.url = '/bauchbinde_h5.html';
        next();
    } else {
        const prodPath = path.join(__dirname, 'dist/bauchbinde_h5.html');
        if (fs.existsSync(prodPath)) res.sendFile(prodPath);
        else res.status(404).send('Playout files not found.');
    }
});


// 2. Custom CSS & API Routes
expressapp.get('/custom.css', (req, res) => {
  res.header("Content-Type", "text/css");
  res.send(lastDesign.unifiedCss || '');
});

// Companion und andere Steuerungen dürfen die Schnittstelle von außen lesen (CORS)
expressapp.use('/v1', (req, res, next) => {
  res.header('Access-Control-Allow-Origin', '*');
  res.header('Access-Control-Allow-Methods', 'GET, POST, OPTIONS');
  res.header('Access-Control-Allow-Headers', 'Content-Type');
  if (req.method === 'OPTIONS') return res.sendStatus(204);
  next();
});

expressapp.get('/v1/list', (req, res) => {
  const animating = Array.from(animatingTimeouts.keys());
  const list = data ? data.map((item, index) => {
    const isAnimating = animating.includes(index);
    let animType = null;
    if (isAnimating) {
        // We need to store the type in animatingTimeouts too if we want to expose it
        // For now, let's just use a simple list
    }
    // uid = feste Kennung: bleibt beim Umsortieren, Umbenennen und nach Neustart gleich (Kopien bekommen eine neue)
    return { id: index + 1, uid: item.uid || null, name: item.name, title: item.title, group: item.group || '' };
  }) : [];
  
  // Create a map of currently animating indices and their types
  const animatingMap = {};
  // I need to store the type when I start animating
  res.json({ 
    activeId: activeLowerThirdId, 
    activeUid: activeLowerThirdId && data && data[activeLowerThirdId - 1] ? data[activeLowerThirdId - 1].uid || null : null,
    autoHideLeft: activeLowerThirdId && autoHideAt ? Math.max(0, Math.ceil((autoHideAt - Date.now()) / 1000)) : null,   // Sekunden bis zum automatischen Ausblenden
    groups: groupList,   // alle Gruppen, auch leere
    list: list,
    animating: Object.fromEntries(animatingTypes || new Map())
  });
});

expressapp.post('/v1/show/:id', (req, res) => {
  showLowerThirdByID(req.params.id);
  res.send("ok");
});

expressapp.post('/v1/hide', (req, res) => {
  hideLowerThird();
  res.send("ok");
});

// Alles sofort und ohne Animation aus dem Bild nehmen
expressapp.post('/v1/cut', (req, res) => {
  cancelLowerThird();
  res.send("ok");
});


// 3. Dev Proxy (HIGH PRIORITY in Dev)
if (isDev) {
    expressapp.use(createProxyMiddleware({
        target: 'http://localhost:3000',
        ws: true,
        logLevel: 'silent',
        changeOrigin: true
    }));
}

// 4. Static Files (ONLY Production)
expressapp.use(express.static(path.join(__dirname, 'dist/')));


// Sprache der Oberfläche: 'de' oder 'en'. Ohne gespeicherte Wahl nach der Sprache des Systems.
let uiLang = null;
const currentLang = () => uiLang || ((app.isReady() && /^de/i.test(app.getLocale())) ? 'de' : (app.isReady() ? 'en' : 'de'));
ipc.on('ui-lang-get', (event) => { event.returnValue = currentLang(); });
ipc.on('ui-lang-set', (event, code) => {
  uiLang = code === 'en' ? 'en' : 'de';
  scheduleStateSave();
  if (app.isReady()) setupAppMenu();   // About-Infos in der neuen Sprache
  for (const w of BrowserWindow.getAllWindows()) if (!w.isDestroyed()) w.webContents.send('ui-lang', uiLang);
  io.emit('ui-lang', uiLang);   // Ausgabeseiten: Beschriftung des Testbilds
});


io.on('connection', (socket) => {
    console.log('[Socket.io] Client connected');
    socket.emit('status-update', { activeId: activeLowerThirdId, activeItem: activeLowerThirdData });
    socket.on('request-state', () => {
      console.log('[Socket.io] request-state received, sending CSS length:', lastDesign.unifiedCss?.length);
      socket.emit('update-css', lastDesign);
      socket.emit('update-js', lastAnimation);
      socket.emit('status-update', statusNow());
      socket.emit('test-pattern', testPattern);
      socket.emit('ui-lang', currentLang());
    });
});

http.on('error', (err) => {
    if (err.code === 'EADDRINUSE') {
        const port = expressapp.get('port');
        console.error(`[express.js] Port ${port} ist bereits belegt!`);

        // Show error dialog when app is ready
        const showError = () => {
            dialog.showErrorBox(
                'Port bereits belegt',
                `Der Port ${port} wird bereits verwendet.\n\n` +
                `Mögliche Ursachen:\n` +
                `• Eine andere Instanz von Bauchbinder läuft bereits\n` +
                `• Ein anderes Programm verwendet Port ${port}\n\n` +
                `Bitte schließe die andere Anwendung und versuche es erneut.`
            );
            app.exit(1);
        };

        if (app.isReady()) {
            showError();
        } else {
            app.on('ready', showError);
        }
    } else {
        console.error('[express.js] Server error:', err);
    }
});

http.listen(expressapp.get('port'), () => {
    console.log('[express.js] listening on *:' + expressapp.get('port'));
});

function sendToWindows(channel, arg) {
  if (win) win.webContents.send(channel, arg);
  // Fenster „Bauchbinde bearbeiten“: braucht nur, was ON AIR ist (Streifen „ON AIR“ oben)
  if (channel === 'status-update' && winEditor && !winEditor.isDestroyed()) winEditor.webContents.send(channel, arg);
}


// Programm-Symbol für alle Fenster – sonst zeigt Windows dort das Electron-Symbol.
const APP_ICON = path.join(__dirname, 'assets/icons/1024x1024.png');

function createWindow () {
  projectFileReceiver = false;   // die neue Oberfläche meldet sich, sobald sie Dateien annehmen kann
  // Neue Oberfläche (Navigation links, Einstellungen und Vorschau nebeneinander) braucht mehr Platz als die alte.
  // Auf kleineren Bildschirmen wird die Startgröße auf den verfügbaren Platz begrenzt.
  const workArea = screen.getPrimaryDisplay().workAreaSize;
  const width = Math.min(1440, workArea.width);
  win = new BrowserWindow({
    width: width, height: Math.min(900, workArea.height), minWidth: 640, minHeight: 480,
    icon: APP_ICON,
    webPreferences: { nodeIntegration: true, contextIsolation: false }
  })
  require("@electron/remote/main").enable(win.webContents)
  if (isDev) {
    win.loadURL('http://localhost:3000/index.html');
    // Die Entwicklerkonsole öffnet sich nicht mehr von selbst (sie nimmt der Testversion viel Platz weg).
    // Bei Bedarf: Menü "View > Toggle Developer Tools" oder mit BAUCHBINDER_DEVTOOLS=1 starten.
    if (process.env.BAUCHBINDER_DEVTOOLS) win.webContents.openDevTools();
  } else {
    win.loadURL(url.format({ pathname: path.join(__dirname, 'dist/index.html'), protocol: 'file:', slashes: true }));
  }
  let quitAsking = false;
  win.on('close', async e => {
    e.preventDefault();
    if (quitAsking) return; // Rückfrage ist schon offen
    quitAsking = true;
    // cancelId 1: Schließen der Rückfrage mit X oder Esc zählt als „Nein“ – das Programm bleibt offen
    const en = currentLang() === 'en';
    const { response } = await dialog.showMessageBox(win, {
      type: 'question', title: APP_NAME, message: en ? 'Do you really want to quit ' + APP_NAME + '?' : 'Willst du ' + APP_NAME + ' wirklich beenden?',
      buttons: en ? ['Yes', 'No'] : ['Ja', 'Nein'], defaultId: 0, cancelId: 1, noLink: true,
    });
    quitAsking = false;
    if (response === 0) {
      win.destroy();
      app.quit();
    }
  });
  win.on('closed', () => { win = null; });
}


function createEditorWin(id = null, presetGroup = '') {
  if (winEditor) {
    winEditor.focus();
    return;
  }
  // Mit eigenem Styling zeigt das Fenster dieselben Einstellungen wie die Seite "Gestaltung" samt Vorschau
  const editorArea = screen.getPrimaryDisplay().workAreaSize;
  winEditor = new BrowserWindow({
    icon: APP_ICON,
    width: Math.min(1280, editorArea.width), height: Math.min(860, editorArea.height), minWidth: 720, minHeight: 520,
    parent: win,
    backgroundColor: '#0F1113',
    webPreferences: { nodeIntegration: true, contextIsolation: false }
  });
  require("@electron/remote/main").enable(winEditor.webContents);
  const editorUrl = isDev 
    ? 'http://localhost:3000/index.html?window=entry' 
    : url.format({ pathname: path.join(__dirname, 'dist/index.html'), protocol: 'file:', slashes: true, query: { window: 'entry' } });
  winEditor.loadURL(editorUrl);
  winEditor.removeMenu();
  ipc.once('editor-ready', () => {
    winEditor.webContents.send('setup-editor', { 
      id: id, 
      entry: id !== null ? data[id] : null,
      globalDesign: lastDesign,
      globalAnimation: lastAnimation,
      // alle Gruppen (auch leere, mit Anzahl) zur Auswahl im Feld "Gruppe"; neue Bauchbinde ggf. gleich in einer Gruppe
      groups: [...groupList],
      groupCounts: groupCountsOf(data),
      presetGroup: id === null ? cleanGroupName(presetGroup) : '',
      autoHide: autoHideSeconds,
      activeUid: activeLowerThirdData && activeLowerThirdData.uid ? activeLowerThirdData.uid : null
    });
  });
  // Windows: Schließt das Bearbeiten-Fenster direkt nach einer Rückfrage (z. B. „wirklich löschen?“), holt Windows
  // sonst ein anderes Programm nach vorn und Bauchbinder verschwindet (wirkt wie minimiert). Deshalb das Hauptfenster
  // vor dem Schließen aktivieren und danach sicherheitshalber wieder herholen.
  let mainWasMinimized = false;
  winEditor.on('close', () => {
    if (!win || win.isDestroyed()) return;
    mainWasMinimized = win.isMinimized();
    if (!mainWasMinimized) win.focus();
  });
  winEditor.on('closed', () => {
    winEditor = null;
    if (!win || win.isDestroyed() || mainWasMinimized) return;
    setTimeout(() => {
      if (!win || win.isDestroyed()) return;
      if (win.isMinimized()) win.restore();
      win.show();
      win.focus();
    }, 60);
  });
}


const animatingTimeouts = new Map();
const animatingTypes = new Map();

function getAnimationDuration(steps) {
  if (!steps || !steps.length) return 750;
  return Math.max(...steps.map(s => (s.duration || 750) + (s.delay || 0)));
}

function startAnimating(index, duration, type = 'show') {
  // Clear existing timeout for this index if any
  if (animatingTimeouts.has(index)) {
    clearTimeout(animatingTimeouts.get(index));
  }

  animatingTypes.set(index, type);
  sendToWindows('animating-add', { index, type });
  io.emit('animating-add', { index, type });

  const timeout = setTimeout(() => {
    sendToWindows('animating-remove', index);
    io.emit('animating-remove', index);
    animatingTimeouts.delete(index);
    animatingTypes.delete(index);
  }, duration + 50);

  animatingTimeouts.set(index, timeout);
}

// ---------- Feste Kennung je Bauchbinde (uid) ----------
// ON AIR und Vorschau bleiben bei derselben Bauchbinde, auch wenn die Liste umsortiert oder gekürzt wird.
const newUid = () => 'bb' + Date.now().toString(36) + Math.random().toString(36).slice(2, 8);
function ensureUids(list) {
  if (!Array.isArray(list)) return false;
  const seen = new Set();
  let changed = false;
  for (const it of list) {
    if (!it || typeof it !== 'object') continue;
    if (!it.uid || seen.has(it.uid)) { it.uid = newUid(); changed = true; }
    seen.add(it.uid);
  }
  return changed;
}
const statusNow = () => ({ activeId: activeLowerThirdId, activeItem: activeLowerThirdData, autoHideAt });
function broadcastStatus(extra) {
  const status = Object.assign(statusNow(), extra || {});
  sendToWindows('status-update', status);
  io.emit('status-update', status);
}
// Nach einer Änderung der Liste: neue Nummer der Bauchbinde, die ON AIR ist. Ist sie nicht mehr in der Liste, wird sie ausgeblendet.
function remapActive() {
  if (!activeLowerThirdData || !activeLowerThirdData.uid || !Array.isArray(data)) return false;
  const idx = data.findIndex((it) => it && it.uid === activeLowerThirdData.uid);
  if (idx < 0) { hideLowerThird(); return true; }
  if (idx + 1 === activeLowerThirdId) return false;
  activeLowerThirdId = idx + 1;
  activeLowerThirdData.id = idx + 1;
  broadcastStatus();
  return true;
}

// ---------- Ablauf: automatisch ausblenden ----------
let autoHideSeconds = 0;      // 0 = aus; gilt für alle Bauchbinden ohne eigene Standzeit
let autoHideLast = 8;         // zuletzt eingestellte Sekunden - steht wieder da, wenn man das Ausblenden einschaltet
let autoHideTimer = null;
let autoHideAt = null;        // Zeitpunkt (ms), zu dem die aktuelle Bauchbinde von selbst ausblendet
const autoHideFor = (item) => {
  if (item && item.useOwnAutoHide) return Math.max(0, Math.min(3600, Number(item.autoHide) || 0));
  return autoHideSeconds;
};
function clearAutoHide() {
  if (autoHideTimer) clearTimeout(autoHideTimer);
  autoHideTimer = null;
  autoHideAt = null;
}
function scheduleAutoHide(item) {
  clearAutoHide();
  const sec = autoHideFor(item);
  if (!(sec > 0)) return;
  const uid = item && item.uid;
  autoHideAt = Date.now() + sec * 1000;
  autoHideTimer = setTimeout(() => {
    autoHideTimer = null;
    autoHideAt = null;
    if (activeLowerThirdData && (!uid || activeLowerThirdData.uid === uid)) hideLowerThird();
  }, sec * 1000);
}
const playoutSettings = () => ({ autoHide: autoHideSeconds, autoHideLast });
ipc.handle('playout-settings-get', () => playoutSettings());
ipc.on('playout-settings-set', (event, v) => {
  if (v && v.autoHide !== undefined) {
    autoHideSeconds = Math.max(0, Math.min(3600, Math.round(Number(v.autoHide) || 0)));
    if (autoHideSeconds > 0) autoHideLast = autoHideSeconds;
    // läuft gerade eine Bauchbinde ohne eigene Standzeit: neue Zeit gilt ab jetzt
    if (activeLowerThirdData && !activeLowerThirdData.useOwnAutoHide) { scheduleAutoHide(activeLowerThirdData); broadcastStatus(); }
  }
  scheduleStateSave();
  for (const w of BrowserWindow.getAllWindows()) if (!w.isDestroyed()) w.webContents.send('playout-settings', playoutSettings());
});


function showLowerThird(arg) {
  activeLowerThirdData = JSON.parse(JSON.stringify(arg));
  activeLowerThirdId = arg.id || null;
  scheduleAutoHide(activeLowerThirdData);
  const status = statusNow();

  // Start animating for show animation
  const animatingId = arg.id ? arg.id - 1 : -1;
  if (animatingId >= 0) {
    const duration = getAnimationDuration(lastAnimation?.show);
    startAnimating(animatingId, duration, 'show');
  }

  sendToWindows('show-lowerthird', activeLowerThirdData);
  io.emit('show-lowerthird', activeLowerThirdData);
  sendToWindows('status-update', status);
  io.emit('status-update', status);

}

function showLowerThirdByID(arg) {
  let id = Number.parseInt(arg);
  if(id >= 1 && data && data.length >= id) {
    const item = JSON.parse(JSON.stringify(data[id-1]));
    item.id = id;
    showLowerThird(item);
  }
}

function hideLowerThird() {
  clearAutoHide();
  const animatingId = activeLowerThirdId ? activeLowerThirdId - 1 : -1;
  const oldActiveId = activeLowerThirdId; // Keep for status update

  // Start animating for hide animation
  if (animatingId >= 0) {
    const duration = getAnimationDuration(lastAnimation?.hide);
    startAnimating(animatingId, duration, 'hide');
  }

  activeLowerThirdId = null;
  activeLowerThirdData = null;

  
  sendToWindows('hide-lowerthird', null);
  io.emit('hide-lowerthird', null);
  
  // Send status update with oldActiveId so UI knows which one is fading
  io.emit('status-update', { activeId: null, fadingId: oldActiveId });
  sendToWindows('status-update', { activeId: null, fadingId: oldActiveId });

}

function cancelLowerThird() {
  clearAutoHide();
  // Clear all animating timeouts and send remove for each
  animatingTimeouts.forEach((timeout, index) => {
    clearTimeout(timeout);
    sendToWindows('animating-remove', index);
    io.emit('animating-remove', index);
  });
  animatingTimeouts.clear();
  animatingTypes.clear();   // sonst meldet /v1/list die Animation ewig weiter

  activeLowerThirdId = null;
  activeLowerThirdData = null;
  sendToWindows('cancel-lowerthird', null);
  io.emit('cancel-lowerthird', null);
  io.emit('status-update', { activeId: activeLowerThirdId, activeItem: null });
  sendToWindows('status-update', { activeId: activeLowerThirdId, activeItem: null });

}

ipc.on('request-state', (event) => {
  if (data) event.sender.send('update-data', data);
  event.sender.send('groups', groupList);
  if (lastDesign) event.sender.send('update-css', lastDesign);
  if (lastAnimation) event.sender.send('update-js', lastAnimation);
  event.sender.send('status-update', statusNow());
  event.sender.send('playout-settings', playoutSettings());
  event.sender.send('state-info', stateInfo);
  event.sender.send('test-pattern', testPattern);
  event.sender.send('ui-lang', currentLang());
});

// Testbild auf allen Ausgängen (Browser-Quelle, Luma-Key).
// Wird nicht gespeichert - nach einem Neustart ist es aus.
let testPattern = { pgm: false };
ipc.on('test-pattern-get', (event) => { event.returnValue = testPattern; });
ipc.on('test-pattern', (event, arg) => {
  if (!arg || arg.target !== 'pgm') return;
  testPattern = { ...testPattern, [arg.target]: !!arg.on };
  io.emit('test-pattern', testPattern);
  sendToWindows('test-pattern', testPattern);
});

// Rückfragen der Fenster (siehe src/renderer/main.js): eigene Dialoge statt confirm/alert des Browsers,
// danach bekommt das Fenster die Tastatur sicher zurück.
// Der Dialog läuft asynchron: Das fragende Fenster wartet (sendSync) auf die Antwort, der Hauptprozess
// aber nicht – sonst stünden Webserver (Companion), Ausgaben und Socket still, solange
// der Dialog offen ist, und Companion zeigte OFFLINE.
ipc.on('bb-dialog', async (event, arg) => {
  // "choice": Auswahl zwischen mehreren Knöpfen (z. B. Vorlage mit oder ohne passende Animation); Antwort ist die Nummer des Knopfs
  const choiceBox = !!(arg && arg.kind === 'choice' && Array.isArray(arg.buttons) && arg.buttons.length);
  // nur für automatische Tests: BB_AUTO_CONFIRM=yes|no beantwortet ohne Dialog
  if (process.env.BB_AUTO_CONFIRM) {
    console.log('[DIALOG auto]', arg && arg.kind, String((arg && arg.message) || '').split('\n')[0]);
    // Auswahl: BB_AUTO_CHOICE nennt den Knopf (ohne Angabe der zweite, z. B. "nur das Aussehen")
    if (choiceBox) event.returnValue = Math.min(arg.buttons.length - 1, Math.max(0, parseInt(process.env.BB_AUTO_CHOICE || '1', 10) || 0));
    else event.returnValue = (arg && arg.kind === 'confirm') ? process.env.BB_AUTO_CONFIRM !== 'no' : true;
    return;
  }
  const win = BrowserWindow.fromWebContents(event.sender);
  const text = String((arg && arg.message) || '');
  const parts = text.split('\n\n');
  const confirmBox = arg && arg.kind === 'confirm';
  const cancelIndex = choiceBox ? (Number.isInteger(arg.cancelId) ? arg.cancelId : arg.buttons.length - 1) : (confirmBox ? 1 : 0);
  const options = {
    type: (confirmBox || choiceBox) ? 'question' : 'info',
    title: APP_NAME,
    message: parts[0],
    detail: parts.slice(1).join('\n\n') || undefined,
    buttons: choiceBox ? arg.buttons.map(String) : (confirmBox ? ['OK', currentLang() === 'en' ? 'Cancel' : 'Abbrechen'] : ['OK']),
    defaultId: choiceBox && Number.isInteger(arg.defaultId) ? arg.defaultId : 0,
    cancelId: cancelIndex,
    noLink: true
  };
  let response = cancelIndex;
  try {
    const r = win && !win.isDestroyed() ? await dialog.showMessageBox(win, options) : await dialog.showMessageBox(options);
    response = r.response;
  } catch (e) {
    console.error('[DIALOG]', e);
  }
  try {
    event.returnValue = choiceBox ? response : (confirmBox ? response === 0 : true);
  } catch (e) {
    return; // Fenster wurde inzwischen geschlossen
  }
  if (win && !win.isDestroyed()) {
    win.focus();
    event.sender.focus();
  }
});

ipc.on('update-data', (event, arg, extra) => {
  data = arg;
  if (syncGroups()) sendGroups();
  // ON AIR bleibt bei seiner Bauchbinde (feste Kennung); ältere Fenster schicken stattdessen die neue Nummer
  if (activeLowerThirdData && activeLowerThirdData.uid) { remapActive(); scheduleStateSave(); return; }
  // Reihenfolge geändert, während eine Bauchbinde ON AIR ist: ihre neue Nummer übernehmen
  if (extra && Number.isInteger(extra.activeIndex) && activeLowerThirdId !== null && activeLowerThirdId !== undefined) {
    const newId = extra.activeIndex >= 0 ? extra.activeIndex + 1 : null;
    if (newId !== activeLowerThirdId) {
      activeLowerThirdId = newId;
      if (activeLowerThirdData && newId) activeLowerThirdData.id = newId;
      const status = { activeId: activeLowerThirdId, activeItem: activeLowerThirdData };
      sendToWindows('status-update', status);
      io.emit('status-update', status);
    }
  }
  scheduleStateSave();
});

ipc.on('update-css', (event, arg) => {
  console.log('[IPC] update-css received, CSS length:', arg.unifiedCss?.length);
  lastDesign = arg;
  scheduleStateSave();
  sendToWindows('update-css', arg);
  io.emit('update-css', arg);
});

ipc.on('update-js', (event, arg) => {
  lastAnimation = arg;
  scheduleStateSave();
  sendToWindows('update-js', arg);
  io.emit('update-js', arg);
});

ipc.on('log-debug', (event, arg) => {
  logger.info('RENDERER DEBUG:', arg);
});

ipc.handle('download-to-base64', async (event, url) => {
  try {
    const response = await fetch(url);
    const buffer = await response.arrayBuffer();
    const base64 = Buffer.from(buffer).toString('base64');
    const contentType = response.headers.get('content-type') || 'font/woff2';
    return { data: base64, type: contentType };
  } catch (err) {
    logger.error('Download failed:', { url, error: err.message });
    return null;
  }
});


ipc.on('show-lowerthird', (event, arg) => showLowerThird(arg));
ipc.on('hide-lowerthird', () => hideLowerThird());
ipc.on('cancel-lowerthird', () => cancelLowerThird());
ipc.on('kill-playout', () => {
  sendToWindows('kill-playout', null);
  io.emit('kill-playout', null);
  activeLowerThirdId = null;
  activeLowerThirdData = null;
});
ipc.on('open-entry-editor', (event, id, opts) => createEditorWin(id, opts && opts.group));

// Gruppen bleiben zusammen: eine neue (oder in eine andere Gruppe gelegte) Bauchbinde kommt ans Ende ihrer Gruppe,
// gibt es die Gruppe noch nicht, ans Ende der Liste
const groupKeyOf = (it) => String((it && it.group) || '').trim();
// Gruppen gibt es auch ohne Bauchbinde (leer angelegt). groupList = alle Gruppen in ihrer Reihenfolge;
// Gruppen, die an Bauchbinden stehen, kommen von selbst dazu. Weg ist eine Gruppe nur, wenn sie gelöscht wird.
let groupList = [];
const cleanGroupName = (g) => String(g || '').trim().slice(0, 80);
function syncGroups() {
  let changed = false;
  for (const it of data || []) { const g = groupKeyOf(it); if (g && !groupList.includes(g)) { groupList.push(g); changed = true; } }
  return changed;
}
const sendGroups = () => sendToWindows('groups', groupList);
ipc.on('groups-set', (event, list) => {
  const seen = new Set();
  groupList = (Array.isArray(list) ? list : []).map(cleanGroupName).filter((g) => g && !seen.has(g) && seen.add(g));
  syncGroups();
  scheduleStateSave();
  sendGroups();
});
function groupCountsOf(list) {
  const out = {};
  for (const it of list || []) { const g = groupKeyOf(it); if (g) out[g] = (out[g] || 0) + 1; }
  return out;
}
function insertIntoGroup(list, item) {
  const g = groupKeyOf(item);
  let last = -1;
  for (let i = 0; i < list.length; i++) if (groupKeyOf(list[i]) === g) last = i;
  if (last >= 0) list.splice(last + 1, 0, item); else list.push(item);
}

ipc.on('save-entry', (event, arg) => {
  if (!data) data = [];
  const item = arg.entry;
  let wasLive = false;
  if (arg.id !== null && data[arg.id]) {
    // bearbeitet: die Bauchbinde behält ihre Kennung
    const prev = data[arg.id];
    if (prev.uid) item.uid = prev.uid;
    wasLive = (arg.id + 1) === activeLowerThirdId;
    if (groupKeyOf(prev) !== groupKeyOf(item)) { data.splice(arg.id, 1); insertIntoGroup(data, item); }
    else data[arg.id] = item;
  } else insertIntoGroup(data, item);
  ensureUids(data);
  if (syncGroups()) sendGroups();
  remapActive();   // ON AIR folgt der Kennung, falls sich Plätze verschoben haben
  scheduleStateSave();
  sendToWindows('update-data', data);

  // LIVE UPDATE: If this item is currently active, broadcast changes immediately
  if (wasLive && data.indexOf(item) >= 0) {
    const updatedItem = JSON.parse(JSON.stringify(item));
    updatedItem.id = data.indexOf(item) + 1;
    showLowerThird(updatedItem);
  }

  if (arg.close && winEditor) winEditor.close();
});


ipc.on('delete-entry', (event, id) => {
  if (id !== null && data && data[id]) {
    // wird die Bauchbinde gelöscht, die ON AIR ist, blendet sie aus; die übrigen behalten ihren Platz ON AIR
    if (activeLowerThirdData && data[id].uid && data[id].uid === activeLowerThirdData.uid) hideLowerThird();
    data.splice(id, 1);
    remapActive();
    scheduleStateSave();
    sendToWindows('update-data', data);
  }
  if (winEditor) winEditor.close();
});


// Neues Projekt: alles auf den Anfangszustand, Hauptfenster neu laden (wie ein frischer Start)
ipc.on('new-project', () => {
  groupList = [];
  cancelLowerThird();
  data = cloneState(DEFAULT_STATE.lowerthirds);
  lastDesign = cloneState(DEFAULT_STATE.design);
  lastAnimation = cloneState(DEFAULT_STATE.animation);
  sendToWindows('update-css', lastDesign);
  io.emit('update-css', lastDesign);
  sendToWindows('update-js', lastAnimation);
  io.emit('update-js', lastAnimation);
  if (winEditor) winEditor.close();
  saveStateNow();
  if (win) win.webContents.reload();
});


// Menüleiste: File (wie die Seite „Projekt“), Edit, View, Window, Help.
// - File: Neues Projekt, Öffnen, Speichern, Speichern unter – dieselben Abläufe wie in der App.
// - Edit › Undo/Redo: im Textfeld wie gewohnt, sonst Rückgängig/Wiederholen für die Liste der Bauchbinden.
//   Die Tastenkürzel daneben zeigt das Menü nur an - Strg+Z/Strg+Y erledigt die Seite selbst (sonst doppelt).
// - Window › Zoom: vergrößert das Fenster auf den ganzen Bildschirm bzw. wieder zurück (unter Windows sonst ohne Wirkung).
// - Help › About Bauchbinder: Infos als kleiner Text beim Drüberfahren, in der Sprache der Oberfläche.

function setupAppMenu() {
  const isMac = process.platform === 'darwin';
  const editAction = (action) => (item, focusedWindow) => {
    const w = focusedWindow || BrowserWindow.getFocusedWindow();
    if (w && !w.isDestroyed()) w.webContents.send('bb-menu-edit', action);
  };
  // Projekt-Befehle gehen immer an das Hauptfenster
  const fileAction = (action) => () => {
    if (!win || win.isDestroyed()) return;
    if (win.isMinimized()) win.restore();
    win.show(); win.focus();
    win.webContents.send('bb-menu-file', action);
  };
  const toggleZoom = (item, focusedWindow) => {
    const w = focusedWindow || BrowserWindow.getFocusedWindow();
    if (!w || w.isDestroyed()) return;
    if (w.isFullScreen()) { w.setFullScreen(false); return; }
    if (w.isMaximized()) w.unmaximize(); else w.maximize();
  };
  // Help › About Bauchbinder: kein Fenster mit OK - die Infos klappen beim Drüberfahren als kleiner Text auf
  const de = currentLang() === 'de';
  const aboutInfo = [
    { label: APP_NAME + ' ' + app.getVersion(), enabled: false },
    { type: 'separator' },
    ...(de
      ? [APP_NAME + ' ist von Simon & Stocke.']
      : [APP_NAME + ' is made by Simon & Stocke.']
    ).map((label) => ({ label, enabled: false }))
  ];
  const template = [
    ...(isMac ? [{ role: 'appMenu' }] : []),
    {
      label: 'File',
      submenu: [
        { label: 'New Project', accelerator: 'CmdOrCtrl+N', click: fileAction('new') },
        { label: 'Open…', accelerator: 'CmdOrCtrl+O', click: fileAction('open') },
        { type: 'separator' },
        { label: 'Save', accelerator: 'CmdOrCtrl+S', click: fileAction('save') },
        { label: 'Save As…', accelerator: 'Shift+CmdOrCtrl+S', click: fileAction('saveas') },
        { type: 'separator' },
        isMac ? { role: 'close' } : { role: 'quit' }
      ]
    },
    {
      label: 'Edit',
      submenu: [
        { label: 'Undo', accelerator: 'CmdOrCtrl+Z', registerAccelerator: false, click: editAction('undo') },
        { label: 'Redo', accelerator: isMac ? 'Shift+CmdOrCtrl+Z' : 'Ctrl+Y', registerAccelerator: false, click: editAction('redo') },
        { type: 'separator' },
        { role: 'cut' }, { role: 'copy' }, { role: 'paste' },
        ...(isMac ? [{ role: 'pasteAndMatchStyle' }, { role: 'delete' }, { role: 'selectAll' }] : [{ role: 'delete' }, { type: 'separator' }, { role: 'selectAll' }])
      ]
    },
    { role: 'viewMenu' },
    isMac ? { role: 'windowMenu' } : {
      label: 'Window',
      submenu: [
        { role: 'minimize' },
        { label: 'Zoom', click: toggleZoom },
        { role: 'close' }
      ]
    },
    { role: 'help', submenu: [{ label: 'About ' + APP_NAME, submenu: aboutInfo }] }
  ];
  const menu = Menu.buildFromTemplate(template);
  // Windows/Linux: setApplicationMenu setzt das Menü in JEDES offene Fenster.
  // Darum nur beim Start (noch ohne Fenster) als App-Menü; später (Sprache gewechselt) nur ins Hauptfenster.
  if (isMac || !BrowserWindow.getAllWindows().length) Menu.setApplicationMenu(menu);
  else if (win && !win.isDestroyed()) win.setMenu(menu);
}
// Im Textfeld: das normale Rückgängig/Wiederholen des Fensters
ipc.on('bb-native-edit', (event, action) => {
  if (action === 'undo') event.sender.undo();
  else if (action === 'redo') event.sender.redo();
});

app.on('ready', () => {
  loadSavedState();
  setupAppMenu();
  createWindow();
  for(let i=0; i<=9; i++) {
    globalShortcut.register(`Control+Alt+${i}`, () => {
      if(i===0) hideLowerThird(); else showLowerThirdByID(i);
    });
  }
  // Ablauf mit der Tastatur: alles sofort weg
  const extraKeys = {
    'Control+Alt+Backspace': () => cancelLowerThird()
  };
  for (const [key, fn] of Object.entries(extraKeys)) {
    try { if (!globalShortcut.register(key, fn)) console.log('[Tastenkürzel] schon belegt:', key); } catch (e) { console.log('[Tastenkürzel] nicht möglich:', key, e.message); }
  }
});

app.on('will-quit', async () => {
  globalShortcut.unregisterAll();
  // noch nicht geschriebene Änderungen jetzt sichern
  if (stateSaveTimer) saveStateNow();
  // Ansichts-Einstellungen der Fenster (z. B. zugeklappte Gruppen) sofort auf die Platte schreiben
  try { require('electron').session.defaultSession.flushStorageData(); } catch (e) { /* egal */ }
});
app.on('window-all-closed', () => { app.quit(); });
app.on('activate', () => { if (win === null) createWindow(); });
