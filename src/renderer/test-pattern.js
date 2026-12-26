// Testbild auf den Ausgängen (siehe main.js "test-pattern"). Gemeinsamer Zustand für Seite "Ausgabe" und obere Leiste.
import { reactive } from 'vue';

const ipc = (typeof window !== 'undefined' && window.require) ? window.require('electron').ipcRenderer : null;

export const testPattern = reactive({ pgm: false });

if (ipc) {
    try { Object.assign(testPattern, ipc.sendSync('test-pattern-get') || {}); } catch (e) { /* ältere Hauptdatei */ }
    ipc.on('test-pattern', (event, arg) => { if (arg) Object.assign(testPattern, arg); });
}

export const setTestPattern = (target, on) => {
    testPattern[target] = on;   // sofort zeigen, der Hauptprozess bestätigt
    if (ipc) ipc.send('test-pattern', { target, on });
};
