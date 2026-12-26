// Hilfen für die Liste der Bauchbinden: feste Kennung je Bauchbinde, sparsames Kopieren, Suche.
import { toRaw } from 'vue';

// Jede Bauchbinde bekommt eine feste Kennung (uid). Damit bleiben ON AIR, Vorschau, Auswahl und Rückgängig
// bei derselben Bauchbinde, auch wenn die Liste umsortiert, kopiert oder vom Hauptprozess neu geschickt wird.
export const newUid = () => 'bb' + Date.now().toString(36) + Math.random().toString(36).slice(2, 8);

// Fehlende oder doppelte Kennungen ergänzen (z. B. alte Projekte, zweimal importierte Datei). true = geändert
export function ensureUids(list) {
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

// Tiefe Kopie, die lange Texte (z. B. Bilder als Daten-URL) nicht verdoppelt: Zeichenketten werden geteilt
export function cloneDeep(value) {
    const v = toRaw(value);
    if (Array.isArray(v)) return v.map(cloneDeep);
    if (v && typeof v === 'object') {
        const out = {};
        for (const k of Object.keys(v)) out[k] = cloneDeep(v[k]);
        return out;
    }
    return v;
}
export const cloneList = (list) => (Array.isArray(list) ? list.map(cloneDeep) : []);

// Kopie einer Bauchbinde mit neuer Kennung
export function duplicateItem(item) {
    const copy = cloneDeep(item);
    copy.uid = newUid();
    return copy;
}

// Fingerabdruck einer Liste ohne Kennungen (für "hat sich etwas geändert?"). Bilder zählen nur mit Länge.
export function listSignature(list) {
    return JSON.stringify(toRaw(list), (k, v) => {
        if (k === 'uid') return undefined;
        if (typeof v === 'string' && v.length > 200) return v.length + ':' + v.slice(0, 40) + v.slice(-40);
        return v;
    });
}

// Suche: Groß/klein und Akzente egal ("Müller" findet "muller")
export const foldText = (s) => String(s || '').toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '').replace(/ß/g, 'ss');

export const groupOf = (item) => String((item && item.group) || '').trim();
