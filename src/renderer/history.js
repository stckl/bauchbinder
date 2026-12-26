// Rückgängig / Wiederholen für die Liste der Bauchbinden (Strg+Z, Strg+Y).
// Merkt sich jeden Stand der Liste – egal ob er in der Übersicht, im Bearbeiten-Fenster, beim Import oder
// beim Öffnen einer Datei entstanden ist. Gestaltung und Animation gehören nicht dazu.
import { ref, watch } from 'vue';
import { state, liveUid } from './store.js';
import { cloneList, listSignature } from './list-utils.js';

const MAX = 50;
const undoStack = [];
const redoStack = [];
let current = null;          // { sig, list }
let restoring = false;
let timer = null;
let sendToMain = () => {};

export const canUndo = ref(false);
export const canRedo = ref(false);
export const lastAction = ref(null);   // { kind: 'undo'|'redo', label, at } für den kurzen Hinweis

const refresh = () => { canUndo.value = undoStack.length > 0; canRedo.value = redoStack.length > 0; };

// Was hat sich zwischen zwei Ständen geändert? (für den Hinweis "Rückgängig: …")
function describe(before, after) {
    const a = new Map(before.map((it) => [it.uid, it]));
    const b = new Map(after.map((it) => [it.uid, it]));
    const removed = before.filter((it) => !b.has(it.uid)).length;
    const added = after.filter((it) => !a.has(it.uid)).length;
    if (removed && !added) return removed === 1 ? '1 Bauchbinde gelöscht' : removed + ' Bauchbinden gelöscht';
    if (added && !removed) return added === 1 ? '1 Bauchbinde hinzugefügt' : added + ' Bauchbinden hinzugefügt';
    if (added || removed) return 'Liste ersetzt';
    const sameOrder = before.every((it, i) => after[i] && after[i].uid === it.uid);
    return sameOrder ? 'Bauchbinde bearbeitet' : 'Reihenfolge geändert';
}

function record() {
    timer = null;
    const sig = listSignature(state.lowerthirds);
    if (restoring) { restoring = false; current = { sig, list: cloneList(state.lowerthirds) }; return; }
    // gleicher Inhalt (z. B. dieselbe Liste noch einmal geschickt): kein neuer Schritt, aber die Kennungen auffrischen
    if (current && sig === current.sig) { current.list = cloneList(state.lowerthirds); return; }
    const next = { sig, list: cloneList(state.lowerthirds) };
    if (current) {
        current.label = describe(current.list, next.list);   // beschreibt den Schritt von current nach next
        undoStack.push(current);
        if (undoStack.length > MAX) undoStack.shift();
        redoStack.length = 0;
    }
    current = next;
    refresh();
}

function restore(snap) {
    restoring = true;
    clearTimeout(timer); timer = null;
    state.lowerthirds = cloneList(snap.list);
    sendToMain();
    // der Beobachter unten übernimmt den Stand als "aktuell", ohne einen neuen Schritt anzulegen
    timer = setTimeout(record, 0);
}

// Fehlt die Bauchbinde, die gerade ON AIR ist, im Stand, zu dem es zurückgeht? Dann blendet sie aus - vorher fragen.
const hasUid = (list, uid) => list.some((it) => it && it.uid === uid);
function okToLoseLive(snap, question) {
    const uid = liveUid.value;
    if (!uid || hasUid(snap.list, uid) || !hasUid(state.lowerthirds, uid)) return true;
    return window.confirm('Die Bauchbinde, die gerade ON AIR ist, ist in diesem Stand nicht enthalten und wird ausgeblendet.\n\n' + question);
}

export function undo() {
    if (timer) { clearTimeout(timer); record(); }   // eine gerade laufende Änderung erst abschließen
    if (!undoStack.length) return false;
    if (!okToLoseLive(undoStack[undoStack.length - 1], 'Trotzdem rückgängig machen?')) return false;
    const prev = undoStack.pop();
    const label = prev.label || '';
    redoStack.push({ ...current, label });
    restore(prev);
    lastAction.value = { kind: 'undo', label, at: Date.now() };
    refresh();
    return true;
}

export function redo() {
    if (!redoStack.length) return false;
    if (!okToLoseLive(redoStack[redoStack.length - 1], 'Trotzdem wiederholen?')) return false;
    const next = redoStack.pop();
    undoStack.push({ ...current, label: next.label });
    restore(next);
    lastAction.value = { kind: 'redo', label: next.label || '', at: Date.now() };
    refresh();
    return true;
}

// Nur im Hauptfenster aufrufen. send: schickt die Liste an den Hauptprozess.
export function initHistory(send) {
    sendToMain = send || sendToMain;
    current = { sig: listSignature(state.lowerthirds), list: cloneList(state.lowerthirds) };
    watch(() => state.lowerthirds, () => {
        clearTimeout(timer);
        // mehrere schnelle Änderungen (z. B. Ziehen) werden ein Schritt
        timer = setTimeout(record, restoring ? 0 : 350);
    }, { deep: true });
}
