// Sprache der Oberfläche (Deutsch / Englisch).
//
// Die Oberfläche ist auf Deutsch geschrieben. Bei Englisch übersetzt dieses Modul die angezeigten Texte direkt
// in der Seite: Texte, Tooltips (title), aria-label, Platzhalter. Neue Texte erscheinen ganz normal und werden
// sofort mitübersetzt (MutationObserver). Fehlt ein Text im Wörterbuch (i18n-en.js), bleibt er deutsch.
// Was Nutzer eingeben (Namen, Titel, Dateinamen), steht in Elementen mit data-no-i18n und wird nie übersetzt.
// Die Wahl liegt im Hauptprozess (gilt für alle Fenster und wird gesichert).
import { ref } from 'vue';
import { EN, EN_PATTERNS } from './i18n-en.js';

export const LANGS = [
    { code: 'de', label: 'Deutsch' },
    { code: 'en', label: 'English' }
];
export const lang = ref('de');

const ipc = (() => {
    try { return window.process && window.process.versions && window.process.versions.electron ? window.require('electron').ipcRenderer : null; } catch (e) { return null; }
})();

// ---------- Übersetzen eines Texts ----------
const norm = (s) => String(s).replace(/[\s ]+/g, ' ').trim();
const escRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
// Muster vorbereiten: die mit dem meisten festen Text zuerst (genauere Treffer vor allgemeinen)
const PATTERNS = EN_PATTERNS.map(([de, en]) => {
    const order = [];
    let fixed = 0;
    const src = de.split(/(\{\d+\})/).map((part) => {
        const m = part.match(/^\{(\d+)\}$/);
        if (m) { order.push(+m[1]); return '([\\s\\S]*?)'; }
        fixed += part.length;
        return escRe(part);
    }).join('');
    return { re: new RegExp('^' + src + '$'), order, en, fixed };
}).sort((a, b) => b.fixed - a.fixed);

const cache = new Map();
const hasLetters = (s) => /[A-Za-zÄÖÜäöüß]/.test(s);
// Ergebnis: { en, bad } - bad zählt Teile mit Buchstaben, für die es keine Übersetzung gibt.
// Von mehreren passenden Mustern gewinnt das mit den wenigsten offenen Teilen, dann das genaueste.
function lookupScored(text, depth) {
    const n = norm(text);
    if (!n) return null;
    if (Object.prototype.hasOwnProperty.call(EN, n)) return { en: EN[n], bad: 0 };
    if (depth > 3) return null;
    let best = null;
    for (const p of PATTERNS) {
        if (best && best.bad === 0 && best.fixed > p.fixed) break;   // besser wird es nicht mehr
        const m = p.re.exec(n);
        if (!m) continue;
        let bad = 0;
        const en = p.en.replace(/\{(\d+)\}/g, (all, k, offset) => {
            const value = (m[p.order.indexOf(+k) + 1] || '').trim();
            if (!value) return '';
            const inner = lookupScored(value, depth + 1);
            if (!inner) { if (hasLetters(value)) bad += 1; return value; }
            bad += inner.bad;
            // mitten im Satz klein weiter: "Set Distance …" -> "Set distance …" (nicht bei Abkürzungen wie PGM)
            let t = inner.en;
            if (offset > 0 && /^[A-ZÄÖÜ][a-zäöüß]/.test(t) && !/[.:!?“„"‘(·]\s*$/.test(p.en.slice(0, offset))) t = t.charAt(0).toLowerCase() + t.slice(1);
            return t;
        });
        if (!best || bad < best.bad || (bad === best.bad && p.fixed > best.fixed)) best = { en, bad, fixed: p.fixed };
    }
    return best ? { en: best.en, bad: best.bad } : null;
}
function lookup(text, depth) {
    const r = lookupScored(text, depth);
    return r ? r.en : null;
}
// Übersetzt einen ganzen Text (oder gibt ihn unverändert zurück). Leerzeichen am Rand bleiben erhalten.
export function tr(text) {
    if (lang.value !== 'en' || text == null) return text;
    const s = String(text);
    let res = cache.get(s);
    if (res === undefined) {
        const en = lookup(s, 0);
        res = en == null ? null : (s.match(/^\s*/)[0] + en + s.match(/\s*$/)[0]);
        cache.set(s, res);
    }
    return res == null ? s : res;
}
// Dialogtexte: Absätze (\n\n) einzeln übersetzen, sonst den ganzen Text
export function trDialog(text) {
    if (lang.value !== 'en' || text == null) return text;
    const s = String(text);
    const parts = s.split(/\n\n/);
    if (parts.length > 1) {
        const out = parts.map((p) => lookup(p, 0));
        if (out.every((p) => p != null)) return out.join('\n\n');
    }
    const whole = lookup(s, 0);
    if (whole != null) return whole;
    return parts.map((p) => tr(p)).join('\n\n');
}

// ---------- In der Seite übersetzen ----------
const ATTRS = ['title', 'aria-label', 'placeholder', 'alt', 'aria-valuetext'];
const SKIP_TAGS = new Set(['SCRIPT', 'STYLE', 'TEXTAREA', 'CODE', 'PRE', 'NOSCRIPT']);
const SKIP_SEL = '[data-no-i18n], .cm-editor, [contenteditable="true"]';
const textRec = new WeakMap();   // Textknoten -> { de, en }
const attrRec = new WeakMap();   // Element -> { attr: { de, en } }

const skipped = (el) => !el || SKIP_TAGS.has(el.tagName) || !!el.closest(SKIP_SEL);

function doText(node) {
    const cur = node.nodeValue;
    if (!cur || !/[A-Za-zÄÖÜäöüß]/.test(cur)) return;
    const rec = textRec.get(node);
    if (rec && cur === rec.en) return;            // steht schon auf Englisch
    if (skipped(node.parentElement)) return;
    const en = tr(cur);
    if (en === cur) { textRec.delete(node); return; }
    textRec.set(node, { de: cur, en });
    node.nodeValue = en;
}
function doAttr(el, name) {
    const cur = el.getAttribute(name);
    if (!cur || !/[A-Za-zÄÖÜäöüß]/.test(cur)) return;
    let recs = attrRec.get(el);
    if (recs && recs[name] && recs[name].en === cur) return;
    if (skipped(el)) return;
    const en = tr(cur);
    if (en === cur) { if (recs) delete recs[name]; return; }
    if (!recs) { recs = {}; attrRec.set(el, recs); }
    recs[name] = { de: cur, en };
    el.setAttribute(name, en);
}
function doTree(root) {
    if (!root) return;
    if (root.nodeType === 3) { doText(root); return; }
    if (root.nodeType !== 1 && root.nodeType !== 11) return;
    if (root.nodeType === 1) {
        if (skipped(root)) return;
        for (const a of ATTRS) if (root.hasAttribute(a)) doAttr(root, a);
    }
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT, {
        acceptNode: (n) => (n.nodeType === 1 && (SKIP_TAGS.has(n.tagName) || n.matches(SKIP_SEL)) ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT)
    });
    let n = walker.nextNode();
    while (n) {
        if (n.nodeType === 3) doText(n);
        else for (const a of ATTRS) if (n.hasAttribute(a)) doAttr(n, a);
        n = walker.nextNode();
    }
}
// zurück auf Deutsch: alles, was übersetzt wurde, wieder in den Ursprungstext
function undoTree(root) {
    const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT | NodeFilter.SHOW_TEXT);
    let n = walker.currentNode;
    while (n) {
        if (n.nodeType === 3) {
            const rec = textRec.get(n);
            if (rec && n.nodeValue === rec.en) n.nodeValue = rec.de;
            textRec.delete(n);
        } else if (n.nodeType === 1) {
            const recs = attrRec.get(n);
            if (recs) for (const [a, r] of Object.entries(recs)) if (n.getAttribute(a) === r.en) n.setAttribute(a, r.de);
            attrRec.delete(n);
        }
        n = walker.nextNode();
    }
}

let observer = null;
function startObserver() {
    if (observer) return;
    observer = new MutationObserver((list) => {
        for (const m of list) {
            if (m.type === 'childList') m.addedNodes.forEach((n) => doTree(n));
            else if (m.type === 'characterData') doText(m.target);
            else if (m.type === 'attributes') doAttr(m.target, m.attributeName);
        }
    });
    observer.observe(document.documentElement, { subtree: true, childList: true, characterData: true, attributes: true, attributeFilter: ATTRS });
    doTree(document.body || document.documentElement);
}
function stopObserver() {
    if (observer) { observer.disconnect(); observer = null; }
}

function apply(code) {
    const next = code === 'en' ? 'en' : 'de';
    if (next === lang.value && (next === 'de' || observer)) return;
    lang.value = next;
    cache.clear();
    document.documentElement.lang = next;
    if (next === 'en') startObserver();
    else { stopObserver(); undoTree(document.documentElement); }
}

// Beim Start (vor dem Aufbau der Oberfläche) aufrufen
export function initI18n() {
    let code = 'de';
    if (ipc) {
        try { code = ipc.sendSync('ui-lang-get') || 'de'; } catch (e) { /* ältere Hauptdatei: Deutsch */ }
        ipc.on('ui-lang', (event, c) => apply(c));
    }
    if (code === 'en') {
        lang.value = 'en';
        document.documentElement.lang = 'en';
        // die Oberfläche wird gleich aufgebaut - der Beobachter übersetzt sie, bevor sie zu sehen ist
        if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', startObserver, { once: true });
        else startObserver();
    }
}

// Sprache wählen (gilt für alle Fenster und bleibt gespeichert)
export function setLang(code) {
    if (ipc) ipc.send('ui-lang-set', code);
    else apply(code);
}
