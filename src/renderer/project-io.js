// Projekt als Datei speichern und öffnen.
// Eine Datei kann alle drei Teile enthalten (Bauchbinden, Gestaltung, Animation) oder nur einige davon -
// zum Beispiel nur den "Look" (Gestaltung + Animation), um ihn in ein anderes Projekt zu übernehmen.
// Ältere Projektdateien (ohne Kennzeichnung) enthalten immer alle drei Teile und lassen sich weiter öffnen.
import { reactive, ref, watch } from 'vue';
import { state, activeIndex, groupList } from './store.js';
import { normalizeDesign } from './design-model.js';
import { tr } from './i18n.js';

const isElectron = typeof window !== 'undefined' && window.process && window.process.versions?.electron;
const req = (name) => (isElectron ? window.require(name) : null);
const ipc = isElectron ? req('electron').ipcRenderer : null;
const isMainWindow = typeof window !== 'undefined' && !new URLSearchParams(window.location.search).get('window');
const clone = (v) => JSON.parse(JSON.stringify(v));

export const PARTS = [
    { id: 'lowerthirds', label: 'Bauchbinden', note: 'Namen, Titel und Bilder' },
    { id: 'design', label: 'Gestaltung', note: 'Aussehen und Logo' },
    { id: 'animation', label: 'Animation', note: 'Ein- und Ausblenden, Wechsel zur nächsten Bauchbinde' }
];
export const ALL_PARTS = PARTS.map((p) => p.id);
export const partLabel = (id) => (PARTS.find((p) => p.id === id) || { label: id }).label;
export const partsText = (ids) => {
    const list = PARTS.filter((p) => ids.includes(p.id)).map((p) => p.label);
    if (list.length === PARTS.length) return 'Ganzes Projekt';
    return list.join(' + ') || 'nichts';
};

// ---------- Aktuelle Projektdatei ----------
const STORE_KEY = 'bb-project';
const RECENT_KEY = 'bb-recent';
const readJson = (key, fallback) => { try { return JSON.parse(localStorage.getItem(key)) || fallback; } catch (e) { return fallback; } };
const writeJson = (key, value) => { try { localStorage.setItem(key, JSON.stringify(value)); } catch (e) { /* nur eine Bequemlichkeit */ } };

const saved = readJson(STORE_KEY, {});
// path: Datei, zu der der aktuelle Stand gehört (nur wenn sie das ganze Projekt enthält)
export const project = reactive({
    path: saved.path || '',
    name: saved.name || '',
    savedAt: saved.savedAt || null,
    dirty: !!saved.dirty
});
export const recentFiles = ref(readJson(RECENT_KEY, []));

const persist = () => { if (isMainWindow) writeJson(STORE_KEY, { path: project.path, name: project.name, savedAt: project.savedAt, dirty: project.dirty }); };
const baseName = (p) => String(p).split(/[\\/]/).pop();
const fx = (n) => (n === 1 ? '1 Effekt' : n + ' Effekten');

const remember = (filePath, parts) => {
    const list = recentFiles.value.filter((r) => r.path !== filePath);
    list.unshift({ path: filePath, name: baseName(filePath), parts, at: new Date().toISOString() });
    recentFiles.value = list.slice(0, 6);
    writeJson(RECENT_KEY, recentFiles.value);
};
export const forgetRecent = (filePath) => {
    recentFiles.value = recentFiles.value.filter((r) => r.path !== filePath);
    writeJson(RECENT_KEY, recentFiles.value);
};

// Änderungen seit dem letzten Speichern in die Datei erkennen.
// Beim Start und direkt nach dem Öffnen kommen die Daten erst an - das zählt nicht als Änderung.
let quietUntil = Date.now() + 2500;
const quiet = (ms = 1200) => { quietUntil = Date.now() + ms; };
if (isMainWindow) {
    watch(() => [state.lowerthirds, state.design, state.animation], () => {
        if (Date.now() < quietUntil || !project.path || project.dirty) return;
        project.dirty = true;
        persist();
    }, { deep: true });
}

// ---------- Speichern ----------
const buildFile = (parts) => {
    const file = { format: 'bauchbinder', version: 2, savedAt: new Date().toISOString(), parts: ALL_PARTS.filter((p) => parts.includes(p)) };
    if (parts.includes('lowerthirds')) { file.lowerthirds = clone(state.lowerthirds); file.groups = [...groupList.value]; }
    if (parts.includes('design')) file.design = clone(state.design);
    if (parts.includes('animation')) file.animation = clone(state.animation);
    return file;
};


const writeFile = (filePath, parts) => {
    const fs = req('fs');
    const tmp = filePath + '.tmp';
    fs.writeFileSync(tmp, JSON.stringify(buildFile(parts)));
    fs.renameSync(tmp, filePath);
    remember(filePath, parts);
    if (parts.length === ALL_PARTS.length) {
        project.path = filePath;
        project.name = baseName(filePath);
        project.savedAt = new Date().toISOString();
        project.dirty = false;
        persist();
    }
};

// Eigene Endung für Projektdateien (Doppelklick öffnet Bauchbinder). Inhalt: JSON. Ältere .json-Dateien lassen sich weiter öffnen.
export const PROJECT_EXT = 'bbr';
const SUFFIX = { 'lowerthirds': 'Bauchbinden', 'design': 'Gestaltung', 'animation': 'Animation', 'design,animation': 'Look', 'lowerthirds,design': 'Bauchbinden+Gestaltung', 'lowerthirds,animation': 'Bauchbinden+Animation' };
export const suggestName = (parts) => {
    const ordered = ALL_PARTS.filter((p) => parts.includes(p));
    const stem = (project.name || 'Bauchbinder').replace(/\.(bbr|json)$/i, '').replace(/_(Bauchbinden|Gestaltung|Animation|Look)(\+\w+)?$/i, '');
    if (ordered.length === ALL_PARTS.length) return (project.name ? stem : 'Bauchbinder-Projekt') + '.' + PROJECT_EXT;
    return stem + '_' + SUFFIX[ordered.join(',')] + '.' + PROJECT_EXT;
};

// Fragt nach dem Speicherort und schreibt die gewählten Teile. Ergebnis: Dateipfad oder null (abgebrochen)
export async function saveAs(parts) {
    if (!isElectron || !parts.length) return null;
    const { dialog } = req('@electron/remote');
    const path = req('path');
    const dir = project.path ? path.dirname(project.path) : '';
    const res = await dialog.showSaveDialog({
        title: tr('Speichern: ' + partsText(parts)),
        defaultPath: dir ? path.join(dir, suggestName(parts)) : suggestName(parts),
        filters: [{ name: tr('Bauchbinder-Projekt (*.bbr)'), extensions: [PROJECT_EXT] }]
    });
    if (res.canceled || !res.filePath) return null;
    writeFile(res.filePath, parts);
    return res.filePath;
}

// Speichert das ganze Projekt wieder in die aktuelle Datei
export const canQuickSave = () => !!project.path;
export function quickSave() {
    if (!project.path) return false;
    writeFile(project.path, ALL_PARTS);
    return true;
}

// ---------- Öffnen ----------
export async function chooseFile() {
    if (!isElectron) return null;
    const { dialog } = req('@electron/remote');
    const res = await dialog.showOpenDialog({
        title: tr('Bauchbinder-Datei öffnen'),
        filters: [{ name: tr('Bauchbinder-Datei (*.bbr, *.json)'), extensions: [PROJECT_EXT, 'json'] }, { name: tr('Alle Dateien'), extensions: ['*'] }],
        properties: ['openFile']
    });
    return (!res.canceled && res.filePaths.length) ? res.filePaths[0] : null;
}

// Liest eine Datei und sagt, was darin steckt. Wirft einen Fehler mit verständlichem Text.
export function readProjectFile(filePath) {
    const fs = req('fs');
    let data;
    try {
        data = JSON.parse(fs.readFileSync(filePath, 'utf8'));
    } catch (e) {
        throw new Error(e.code === 'ENOENT' ? 'Die Datei gibt es nicht mehr.' : 'Das ist keine gültige Bauchbinder-Datei (.bbr oder .json).');
    }
    if (!data || typeof data !== 'object' || Array.isArray(data)) throw new Error('Das ist keine gültige Bauchbinder-Datei (.bbr oder .json).');
    // Dateien aus Versionen vor 5.0 (ohne Kennzeichen) werden nicht geladen - die Seite zeigt dazu einen Hinweis mit OK
    if (data.format !== 'bauchbinder') {
        const looksLikeOld = Array.isArray(data.lowerthirds) || (data.design && typeof data.design === 'object') || (data.animation && typeof data.animation === 'object');
        if (!looksLikeOld) throw new Error('Das ist keine gültige Bauchbinder-Datei (.bbr oder .json).');
        const err = new Error('Diese Datei kann nicht geladen werden.\n\nSie stammt aus einer Bauchbinder-Version vor 5.0.');
        err.tooOld = true;
        throw err;
    }
    const parts = [];
    if (Array.isArray(data.lowerthirds)) parts.push('lowerthirds');
    if (data.design && typeof data.design === 'object') parts.push('design');
    if (data.animation && typeof data.animation === 'object') parts.push('animation');
    if (!parts.length) throw new Error('In dieser Datei stehen weder Bauchbinden noch Gestaltung noch Animation.');
    const info = {
        lowerthirds: parts.includes('lowerthirds') ? (data.lowerthirds.length === 1 ? '1 Bauchbinde' : data.lowerthirds.length + ' Bauchbinden') : '',
        design: parts.includes('design') ? ['Aussehen', data.design.logo ? 'Logo' : ''].filter(Boolean).join(', ') : '',
        animation: parts.includes('animation') ? ('Einblenden mit ' + fx((data.animation.show || []).length) + ', Ausblenden mit ' + fx((data.animation.hide || []).length)) : ''
    };
    // requires: Programm, das die Datei voll unterstützt (steht nur drin, wenn sie besondere Funktionen nutzt)
    const requires = typeof data.requires === 'string' ? data.requires.slice(0, 60) : '';
    return { path: filePath, name: baseName(filePath), data, parts, info, requires, savedAt: data.savedAt || null };
}

// Übernimmt die gewählten Teile aus einer gelesenen Datei. mode: 'replace' oder 'append' (nur Bauchbinden)
export function applyProjectFile(file, { parts, mode = 'replace' }) {
    const take = file.parts.filter((p) => parts.includes(p));
    if (!take.length) return;
    quiet();
    const data = file.data;
    if (take.includes('lowerthirds')) {
        if (mode === 'append') {
            state.lowerthirds.push(...clone(data.lowerthirds));
        } else {
            // was gerade im Bild ist, gehört zur alten Liste
            if (activeIndex.value >= 0 && ipc) { ipc.send('hide-lowerthird'); activeIndex.value = -1; }
            state.lowerthirds = clone(data.lowerthirds);
        }
        if (ipc) ipc.send('update-data', clone(state.lowerthirds));
        // Gruppen (auch leere) aus der Datei - erst nach der Liste schicken, sonst zählen die alten Gruppen mit
        const fileGroups = Array.isArray(data.groups) ? data.groups : [];
        const nextGroups = mode === 'append' ? [...groupList.value, ...fileGroups.filter((g) => !groupList.value.includes(g))] : fileGroups;
        groupList.value = [...nextGroups];
        if (ipc) ipc.send('groups-set', [...nextGroups]);
    }
    if (take.includes('design')) {
        const design = normalizeDesign(clone(data.design));
        Object.assign(state.design, design);
        if (ipc) ipc.send('update-css', clone(state.design));
    }
    if (take.includes('animation')) {
        Object.assign(state.animation, clone(data.animation));
        if (ipc) ipc.send('update-js', clone(state.animation));
    }
    remember(file.path, file.parts);
    const whole = file.parts.length === ALL_PARTS.length && take.length === ALL_PARTS.length && mode !== 'append';
    if (whole) {
        // das ganze Projekt kommt aus dieser Datei: sie ist ab jetzt die aktuelle Projektdatei
        project.path = file.path;
        project.name = file.name;
        project.savedAt = file.savedAt;
        project.dirty = false;
    } else if (project.path) {
        project.dirty = true;
    }
    persist();
}

// ---------- Neues Projekt ----------
export function newProject() {
    if (!confirm('Neues Projekt beginnen?\n\nBauchbinden, Gestaltung und Animation werden auf den Anfangszustand gesetzt. Was nicht als Datei gespeichert ist, geht verloren.')) return;
    project.path = ''; project.name = ''; project.savedAt = null; project.dirty = false;
    persist();
    if (ipc) ipc.send('new-project');
}
