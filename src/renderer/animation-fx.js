// Effekte der Animation in verständlicher Form.
//
// Ein Schritt der Animation sieht für die Ausgabe so aus:
//   { selector, properties: { opacity: [0, 1], translateX: ['-5vw', '0vw'] }, duration, delay, easing, origin?, split?, stagger? }
// Für die Oberfläche bekommt er zusätzlich eine Beschreibung in Klartext (fx), zum Beispiel
//   { kind: 'slide', dir: 'left', edge: false, distance: 5, fade: true }
// Aus fx werden die Werte für die Ausgabe erzeugt (applyFx). Ältere Schritte ohne fx werden erkannt (fxFromStep);
// was sich nicht erkennen lässt, bleibt als "Eigener Effekt" mit seinen Rohwerten erhalten.

import { plainText } from './text-utils.js';

const clone = (v) => JSON.parse(JSON.stringify(v));

// ---------- Was bewegt sich? ----------
export const TARGETS = [
    { value: '.bauchbinde-instance', label: 'Ganze Bauchbinde', note: 'alles zusammen' },
    { value: '.bauchbinde-box', label: 'Box', note: 'Fläche mit Inhalt' },
    { value: '.text', label: 'Name und Titel', note: 'beide Zeilen zusammen' },
    { value: 'h1', label: 'Name', note: 'erste Zeile' },
    { value: 'h2', label: 'Titel', note: 'zweite Zeile' },
    { value: '.logo', label: 'Logo', note: 'aus der Gestaltung' },
    { value: '.image', label: 'Bild', note: 'Bild der Bauchbinde' },
    { value: '.accent', label: 'Akzentlinie', note: 'farbiger Streifen' }
];
// ältere Schreibweisen aus früheren Versionen
const LEGACY_SELECTORS = { '.bauchbinde': '.bauchbinde-instance', '.bb-box': '.bauchbinde-box', '.white': '.bauchbinde-box' };
export const normalizeSelector = (s) => LEGACY_SELECTORS[s] || s;
export const targetLabel = (s) => (TARGETS.find((t) => t.value === normalizeSelector(s)) || { label: s || '?' }).label;
export const isRootTarget = (s) => normalizeSelector(s) === '.bauchbinde-instance';
export const isTextLine = (s) => s === 'h1' || s === 'h2';

// ---------- Wie? ----------
export const KINDS = [
    { value: 'fade', label: 'Überblenden', show: 'wird sichtbar', hide: 'wird unsichtbar',
      icon: '<circle cx="12" cy="12" r="7"/><path d="M12 5a7 7 0 010 14z" fill="currentColor" stroke="none"/>' },
    { value: 'slide', label: 'Fahren', show: 'fährt herein', hide: 'fährt hinaus',
      icon: '<rect x="12" y="8" width="8" height="8" rx="1.5"/><path d="M3 12h6M6.5 9.5 9 12l-2.5 2.5"/>' },
    { value: 'reveal', label: 'Aufdecken', show: 'wird aufgedeckt', hide: 'wird zugedeckt',
      icon: '<rect x="4" y="7" width="16" height="10" rx="1.5"/><path d="M4 7h7v10H4z" fill="currentColor" stroke="none"/><path d="M11 5v14"/>' },
    { value: 'zoom', label: 'Zoomen', show: 'wächst', hide: 'schrumpft',
      icon: '<rect x="8.5" y="9.5" width="7" height="5" rx="1"/><path d="M4 8V4h4M20 8V4h-4M4 16v4h4M20 16v4h-4"/>' },
    { value: 'custom', label: 'Eigener Effekt', show: 'eigener Effekt', hide: 'eigener Effekt',
      icon: '<path d="M4 7h16M4 12h16M4 17h16"/><circle cx="9" cy="7" r="2" fill="currentColor"/><circle cx="15" cy="12" r="2" fill="currentColor"/><circle cx="7" cy="17" r="2" fill="currentColor"/>' }
];

export const DIRECTIONS = ['left', 'right', 'top', 'bottom'];
const DIR_WORDS = {
    show: { left: 'von links', right: 'von rechts', top: 'von oben', bottom: 'von unten' },
    hide: { left: 'nach links', right: 'nach rechts', top: 'nach oben', bottom: 'nach unten' }
};
export const dirLabel = (dir, phase) => {
    const w = (DIR_WORDS[phase] || DIR_WORDS.show)[dir] || dir;
    return w.charAt(0).toUpperCase() + w.slice(1);
};
export const DIR_ICONS = {
    left: '<path d="M19 12H5M11 6l-6 6 6 6"/>',
    right: '<path d="M5 12h14M13 6l6 6-6 6"/>',
    top: '<path d="M12 19V5M6 11l6-6 6 6"/>',
    bottom: '<path d="M12 5v14M6 13l6 6 6-6"/>'
};

export const defaultFx = (kind, selector) => {
    if (kind === 'slide') return { kind, dir: 'left', edge: isRootTarget(selector), distance: 5, fade: !isRootTarget(selector) };
    if (kind === 'reveal') return { kind, dir: 'left', fade: false };
    if (kind === 'zoom') return { kind, scale: 80, origin: 'center', fade: true };
    if (kind === 'custom') return { kind };
    return { kind: 'fade' };
};

// ---------- Bewegungsart (Kurve) ----------
// gespeichert wird der Name im bisherigen Format (easeOutCubic ...), die Ausgabe übersetzt ihn für anime.js 4
const back = 1.70158;
const bounceOut = (t) => {
    const n1 = 7.5625, d1 = 2.75;
    if (t < 1 / d1) return n1 * t * t;
    if (t < 2 / d1) return n1 * (t -= 1.5 / d1) * t + 0.75;
    if (t < 2.5 / d1) return n1 * (t -= 2.25 / d1) * t + 0.9375;
    return n1 * (t -= 2.625 / d1) * t + 0.984375;
};
export const EASES = [
    { value: 'easeOutCubic', label: 'Abbremsend', note: 'Schnell los, kommt sanft an. Gut zum Einblenden.', fn: (t) => 1 - Math.pow(1 - t, 3) },
    { value: 'easeInCubic', label: 'Beschleunigend', note: 'Startet sanft und wird schneller. Gut zum Ausblenden.', fn: (t) => t * t * t },
    { value: 'easeInOutSine', label: 'Ganz ruhig', note: 'Sehr weich los und sehr weich ankommen – die ruhigste Bewegung, gut für lange Wege.', fn: (t) => -(Math.cos(Math.PI * t) - 1) / 2 },
    { value: 'easeInOutCubic', label: 'Sanft', note: 'Sanft los und sanft ankommen.', fn: (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2) },
    { value: 'easeInOutCirc', label: 'Sanft, betont', note: 'Wie „Sanft“, aber mit viel Tempo in der Mitte.', fn: (t) => (t < 0.5 ? (1 - Math.sqrt(1 - Math.pow(2 * t, 2))) / 2 : (Math.sqrt(1 - Math.pow(-2 * t + 2, 2)) + 1) / 2) },
    { value: 'linear', label: 'Gleichmäßig', note: 'Immer gleich schnell, eher technisch.', fn: (t) => t },
    { value: 'easeOutExpo', label: 'Weich auslaufend', note: 'Sehr schnell da, läuft lange und ruhig aus.', fn: (t) => (t === 1 ? 1 : 1 - Math.pow(2, -10 * t)) },
    { value: 'easeOutBack', label: 'Mit Überschwung', note: 'Schießt kurz übers Ziel hinaus und federt zurück.', fn: (t) => 1 + (back + 1) * Math.pow(t - 1, 3) + back * Math.pow(t - 1, 2) },
    { value: 'easeInBack', label: 'Mit Anlauf', note: 'Holt kurz aus, bevor es losgeht.', fn: (t) => (back + 1) * t * t * t - back * t * t },
    { value: 'easeOutElastic', label: 'Federnd', note: 'Schwingt am Ziel wie eine Feder nach.', fn: (t) => (t === 0 ? 0 : t === 1 ? 1 : Math.pow(2, -10 * t) * Math.sin((t * 10 - 0.75) * ((2 * Math.PI) / 3)) + 1) },
    { value: 'easeOutBounce', label: 'Aufprallend', note: 'Prallt am Ziel ein paar Mal ab.', fn: bounceOut }
];
export const easeLabel = (v) => (EASES.find((e) => e.value === v) || { label: v || 'Standard' }).label;

// kleine Kurve als SVG-Pfad (Breite 40, Höhe 28, Platz für Über- und Unterschwinger)
export const easePath = (fn) => {
    const pts = [];
    for (let i = 0; i <= 32; i++) {
        const t = i / 32;
        const y = fn(t);
        pts.push((2 + t * 36).toFixed(1) + ',' + (23 - y * 18).toFixed(1));
    }
    return 'M' + pts.join(' L');
};

// zum Ausblenden passende Kurve: was beim Einblenden abbremst, beschleunigt beim Ausblenden
const EASE_MIRROR = {
    easeInOutSine: 'easeInOutSine', easeOutSine: 'easeInSine', easeInSine: 'easeOutSine', easeOutQuart: 'easeInQuart', easeInQuart: 'easeOutQuart',
    easeOutCubic: 'easeInCubic', easeInCubic: 'easeOutCubic', easeOutExpo: 'easeInCubic', easeOutBack: 'easeInBack', easeInBack: 'easeOutBack',
    easeOutElastic: 'easeInCubic', easeOutBounce: 'easeInCubic', easeOutQuad: 'easeInQuad', easeInQuad: 'easeOutQuad', easeOutCirc: 'easeInCirc', easeInCirc: 'easeOutCirc'
};
export const mirrorEase = (e) => EASE_MIRROR[e] || e || 'easeInCubic';

// ---------- Werte für die Ausgabe ----------
const ON = { opacity: 1, translateX: '0vw', translateY: '0vh', scale: 1, clipPath: 'inset(0% 0% 0% 0%)' };
const HIDDEN_INSET = {
    left: 'inset(0% 100% 0% 0%)',    // sichtbarer Teil wächst von links nach rechts
    right: 'inset(0% 0% 0% 100%)',
    top: 'inset(0% 0% 100% 0%)',
    bottom: 'inset(100% 0% 0% 0%)'
};
const ORIGINS = { left: 'left center', center: 'center center', right: 'right center' };

const clampNum = (v, lo, hi, d) => {
    const n = parseFloat(v);
    return Number.isFinite(n) ? Math.min(hi, Math.max(lo, n)) : d;
};

// Zustand "nicht im Bild" eines Effekts
const offState = (fx) => {
    const off = {};
    if (fx.kind === 'fade') off.opacity = 0;
    if (fx.kind === 'slide') {
        const dir = DIRECTIONS.includes(fx.dir) ? fx.dir : 'left';
        const horizontal = dir === 'left' || dir === 'right';
        const sign = dir === 'left' || dir === 'top' ? -1 : 1;
        const mag = fx.edge ? 100 : clampNum(fx.distance, 0, 100, 5);
        off[horizontal ? 'translateX' : 'translateY'] = (sign * mag) + (horizontal ? 'vw' : 'vh');
    }
    if (fx.kind === 'reveal') off.clipPath = HIDDEN_INSET[fx.dir] || HIDDEN_INSET.left;
    if (fx.kind === 'zoom') off.scale = clampNum(fx.scale, 0, 500, 80) / 100;
    if (fx.fade && fx.kind !== 'fade') off.opacity = 0;
    return off;
};

// Schreibt die Werte für die Ausgabe aus der Klartext-Beschreibung (eigene Effekte bleiben unverändert)
export const applyFx = (step, phase) => {
    const fx = step.fx;
    if (!fx || fx.kind === 'custom') return step;
    const off = offState(fx);
    const props = {};
    Object.keys(off).forEach((k) => { props[k] = phase === 'hide' ? [ON[k], off[k]] : [off[k], ON[k]]; });
    step.properties = props;
    if (fx.kind === 'zoom') step.origin = ORIGINS[fx.origin] ? fx.origin : 'center';
    else delete step.origin;
    if (!isTextLine(normalizeSelector(step.selector))) { delete step.split; delete step.stagger; }
    return step;
};

// ---------- Ältere Schritte erkennen ----------
const num = (v) => parseFloat(v);
const unitOf = (v) => String(v).trim().replace(/^-?[\d.]+/, '');

export const fxFromStep = (step, phase) => {
    if (step && step.fx && KINDS.some((k) => k.value === step.fx.kind)) return clone(step.fx);
    const p = (step && step.properties) || {};
    const keys = Object.keys(p);
    if (!keys.length || keys.some((k) => !Array.isArray(p[k]) || p[k].length !== 2)) return { kind: 'custom' };
    const offIdx = phase === 'hide' ? 1 : 0;
    const off = (k) => p[k][offIdx];
    const on = (k) => p[k][1 - offIdx];

    let fade = false;
    if (keys.includes('opacity')) {
        if (num(off('opacity')) === 0 && num(on('opacity')) === 1) fade = true;
        else return { kind: 'custom' };
    }
    const rest = keys.filter((k) => k !== 'opacity');
    if (rest.length === 0) return fade ? { kind: 'fade' } : { kind: 'custom' };
    if (rest.length > 1) return { kind: 'custom' };
    const k = rest[0];

    if (k === 'translateX' || k === 'translateY') {
        if (num(on(k)) !== 0) return { kind: 'custom' };
        const v = off(k);
        const n = num(v);
        const u = unitOf(v);
        const horizontal = k === 'translateX';
        if (!Number.isFinite(n) || n === 0 || u !== (horizontal ? 'vw' : 'vh')) return { kind: 'custom' };
        const dir = horizontal ? (n < 0 ? 'left' : 'right') : (n < 0 ? 'top' : 'bottom');
        const edge = Math.abs(n) >= 100;
        return { kind: 'slide', dir, edge, distance: edge ? 5 : Math.abs(n), fade };
    }
    if (k === 'scale') {
        if (num(on(k)) !== 1 || !Number.isFinite(num(off(k)))) return { kind: 'custom' };
        return { kind: 'zoom', scale: Math.round(num(off(k)) * 100), origin: step.origin && ORIGINS[step.origin] ? step.origin : 'center', fade };
    }
    if (k === 'clipPath') {
        const dir = Object.keys(HIDDEN_INSET).find((d) => HIDDEN_INSET[d] === String(off(k)).trim());
        if (dir && String(on(k)).trim() === ON.clipPath) return { kind: 'reveal', dir, fade };
    }
    return { kind: 'custom' };
};

// ---------- Klartext für die Liste ----------
const PROP_WORDS = {
    opacity: 'Deckkraft', translateX: 'waagerecht', translateY: 'senkrecht', translateZ: 'Tiefe', scale: 'Größe',
    rotate: 'Drehung', rotateX: 'Drehung X', rotateY: 'Drehung Y', rotateZ: 'Drehung', clipPath: 'Ausschnitt',
    left: 'Position links', top: 'Position oben', backgroundColor: 'Hintergrundfarbe', color: 'Schriftfarbe',
    borderWidth: 'Rahmendicke', borderColor: 'Rahmenfarbe', borderRadius: 'Ecken', fontSize: 'Schriftgröße', fontWeight: 'Schriftstärke'
};
export const propLabel = (k) => PROP_WORDS[k] || k;

export const describeFx = (step, phase) => {
    const fx = fxFromStep(step, phase);
    const kind = KINDS.find((k) => k.value === fx.kind) || KINDS[0];
    let text = kind[phase === 'hide' ? 'hide' : 'show'];
    if (fx.kind === 'slide') {
        const way = (DIR_WORDS[phase] || DIR_WORDS.show)[fx.dir] || '';
        text = 'fährt ' + way + (phase === 'hide' ? ' hinaus' : ' herein')
            + (fx.edge ? (phase === 'hide' ? ', bis aus dem Bild' : ', vom Bildrand') : ', ein kurzes Stück (' + String(fx.distance).replace('.', ',') + ' %)');
    } else if (fx.kind === 'reveal') {
        text = (phase === 'hide' ? 'wird ' + DIR_WORDS.hide[fx.dir] + ' zugedeckt' : 'wird ' + DIR_WORDS.show[fx.dir] + ' aufgedeckt');
    } else if (fx.kind === 'zoom') {
        text = phase === 'hide' ? 'schrumpft auf ' + fx.scale + ' %' : 'wächst von ' + fx.scale + ' % auf volle Größe';
    } else if (fx.kind === 'custom') {
        const keys = Object.keys(step.properties || {});
        text = keys.length ? 'eigener Effekt: ' + keys.map(propLabel).join(', ') : 'kein Effekt eingestellt';
    }
    if (fx.fade && fx.kind !== 'fade' && fx.kind !== 'custom') text += ', mit Überblenden';
    if (step.split === 'words') text += ' · Wort für Wort';
    if (step.split === 'chars') text += ' · Buchstabe für Buchstabe';
    return text;
};

// ---------- Mehrere Effekte auf einem Teil ----------
// Was ein Effekt ändert (Deckkraft, waagerecht, senkrecht, Größe, Ausschnitt ...). Verschiedene Arten laufen auf
// demselben Teil problemlos zusammen; ändern zwei Effekte dasselbe, stören sie sich gegenseitig.
const changesOf = (step) => Object.keys((step && step.properties) || {});
const partKey = (step) => {
    const sel = normalizeSelector(step.selector);
    // "Wort für Wort" bewegt die einzelnen Wörter, nicht die Zeile als Ganzes - das ist ein anderes Ziel
    return sel + (isTextLine(sel) && step.split ? '/parts' : '');
};
// Nummern der Effekte, die sich mit einem anderen auf demselben Teil stören
export const clashingSteps = (steps) => {
    const hit = new Set();
    (steps || []).forEach((a, i) => {
        const keys = changesOf(a);
        (steps || []).forEach((b, j) => {
            if (j <= i || partKey(a) !== partKey(b)) return;
            if (changesOf(b).some((k) => keys.includes(k))) { hit.add(i); hit.add(j); }
        });
    });
    return hit;
};
// Ein weiterer Effekt für ein Teil, das schon Effekte hat: die erste Art, die sich mit den vorhandenen nicht stört
export const nextFxFor = (steps, selector) => {
    const sel = normalizeSelector(selector);
    const used = new Set();
    (steps || []).filter((st) => normalizeSelector(st.selector) === sel && !st.split).forEach((st) => changesOf(st).forEach((k) => used.add(k)));
    const root = isRootTarget(sel);
    if (!used.has('opacity')) return { kind: 'fade' };
    if (!used.has('translateX')) return { kind: 'slide', dir: 'left', edge: false, distance: 5, fade: false };
    if (!used.has('translateY')) return { kind: 'slide', dir: 'bottom', edge: false, distance: 5, fade: false };
    if (!root && !used.has('scale')) return { kind: 'zoom', scale: 80, origin: 'center', fade: false };
    if (!root && !used.has('clipPath')) return { kind: 'reveal', dir: 'left', fade: false };
    return { kind: 'fade' };
};

// ---------- Schritte bauen und spiegeln ----------
export const makeStep = (selector, fx, phase, opts = {}) => {
    const step = {
        selector,
        fx: clone(fx),
        properties: {},
        duration: opts.duration ?? (phase === 'hide' ? 400 : 600),
        delay: opts.delay ?? 0,
        easing: opts.easing ?? (phase === 'hide' ? 'easeInCubic' : 'easeOutCubic')
    };
    if (opts.split) { step.split = opts.split; step.stagger = opts.stagger ?? (opts.split === 'chars' ? 30 : 70); }
    return applyFx(step, phase);
};

export const stepEnd = (s) => (Number(s.delay) || 0) + (Number(s.duration) || 0);
export const phaseDuration = (steps) => Math.max(0, ...(steps || []).map(stepEnd));

// Bei "Wort für Wort" / "Buchstabe für Buchstabe" startet jeder Teil etwas später: gerechnet mit dem Text einer Bauchbinde
const partCountOf = (step, item) => {
    if (!step.split || !item) return 1;
    const text = plainText(item[normalizeSelector(step.selector) === 'h2' ? 'title' : 'name']);
    const n = step.split === 'chars' ? text.replace(/\s/g, '').length : text.split(/\s+/).filter(Boolean).length;
    return Math.max(1, n);
};
export const effectiveEnd = (step, item) => stepEnd(step) + (step.split ? (Number(step.stagger) || 0) * (partCountOf(step, item) - 1) : 0);
export const phaseTotalFor = (steps, item) => Math.max(0, ...(steps || []).map((s) => effectiveEnd(s, item)));

// Eine fertige Animation übernehmen (Ein- und Ausblenden); der Wechsel steht danach auf "Nacheinander":
// die neue Bauchbinde kommt, wenn die alte ganz weg ist.
export const applyAnimationPreset = (animation, preset, item) => {
    animation.type = 'structured';
    animation.show = clone(preset.show);
    animation.hide = clone(preset.hide);
    animation.switchDelay = phaseTotalFor(animation.hide, item);
    return animation;
};

// Ausblenden aus dem Einblenden: dieselben Effekte rückwärts, in umgekehrter Reihenfolge und etwas schneller (80 % der Zeit)
export const mirrorSteps = (showSteps, factor = 0.8) => {
    const total = phaseDuration(showSteps);
    return (showSteps || []).map((s) => {
        const fx = fxFromStep(s, 'show');
        const out = {
            selector: normalizeSelector(s.selector),
            properties: {},
            duration: Math.max(50, Math.round((Number(s.duration) || 0) * factor)),
            delay: Math.max(0, Math.round((total - stepEnd(s)) * factor)),
            easing: mirrorEase(s.easing)
        };
        if (s.split) { out.split = s.split; out.stagger = Math.round((Number(s.stagger) || 0) * factor); }
        if (fx.kind === 'custom') {
            Object.entries(s.properties || {}).forEach(([k, v]) => { out.properties[k] = Array.isArray(v) ? [v[1], v[0]] : v; });
            if (s.origin) out.origin = s.origin;
            out.fx = { kind: 'custom' };
            return out;
        }
        out.fx = fx;
        return applyFx(out, 'hide');
    }).sort((a, b) => a.delay - b.delay);
};
