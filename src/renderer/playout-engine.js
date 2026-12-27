import { io } from 'socket.io-client';
import * as animeModule from 'animejs';
import $ from 'jquery';
import { buildCss, boxImageVarCss, fillModeOf, isTransparent } from './css-utils.js';
import { setupBoxImage, releaseBoxImage, BOX_IMAGE_CANVAS_CSS } from './box-image-canvas.js';

window['$'] = window['jQuery'] = $;

const isDev = typeof window !== 'undefined' && (window.location.hostname === 'localhost' || window.location.hostname === '127.0.0.1');

// Robust Anime.js 4.x resolution
const animate = animeModule.animate || animeModule.default?.animate || (typeof animeModule.default === 'function' ? animeModule.default : null);
const stagger = animeModule.stagger || animeModule.default?.stagger;

window['anime'] = animate; 

let ipc = null;
if (typeof window !== 'undefined' && window['process'] && window['process'].versions?.electron) {
    try { 
        const r = window['require'];
        if (r) ipc = r('electron').ipcRenderer;
    } catch (e) {}
}

let currentMode = 'h5';
let currentDesign = null;
// nur in der Vorschau (Gestaltung, Animation, Bearbeiten-Fenster): Beispiel-Logo, solange die Gestaltung kein eigenes hat
let previewSampleLogo = null;
const logoOf = () => (currentDesign && currentDesign.logo) || previewSampleLogo || null;
let currentAnimation = { type: 'fade', duration: 750, easing: 'easeInOutCirc' };
let activeLowerthirds = [];
let hidingLowerthirds = []; // Elements currently fading out
let pendingIds = new Set(); // Bauchbinden, die gerade eingeblendet werden (Schlüssel aus keyOf)
// Eine Bauchbinde erkennen: an der festen Kennung (uid), sonst an der Nummer. Die Nummer ändert sich beim Umsortieren –
// ON AIR darf dann nicht neu einblenden.
const keyOf = (item) => (item && item.uid ? 'u:' + item.uid : 'i:' + (item ? item.id : ''));
let latestRequestId = 0; // To cancel older requests during switchDelay
let instanceCounter = 0; // macht die id jedes eingeblendeten Elements eindeutig

// Bewegungskurven: gespeichert sind Namen wie "easeOutCubic" (oder ältere wie "in-out-circ").
// anime.js 4 erwartet den Parameter "ease" mit Namen wie "outCubic" - mit dem alten Parameter "easing"
// wurde die eingestellte Kurve bisher gar nicht benutzt.
const EASE_NAMES = animeModule.eases || animeModule.default?.eases || {};
function convertEasing(easing) {
    if (!easing || typeof easing !== 'string') return 'outQuad';
    let name = easing.trim();
    if (/^ease[A-Z]/.test(name)) name = name.charAt(4).toLowerCase() + name.slice(5);
    else if (name.includes('-')) name = name.split('-').map((part, i) => (i ? part.charAt(0).toUpperCase() + part.slice(1) : part)).join('');
    return (name in EASE_NAMES) ? name : 'outQuad';
}

// Ein Text (Name oder Titel) in Wörter oder Buchstaben zerlegen, damit sie nacheinander animiert werden können.
// Der ursprüngliche Inhalt bleibt im Element gespeichert; Zeilenumbrüche (<br>) bleiben erhalten.
// moves: der Effekt bewegt die Teile (fahren, zoomen) - dann müssen sie Blöcke sein (inline-block). Sonst bleiben
// Buchstaben normaler Text: Als Blöcke verlören sie die Unterschneidung, der Name würde breiter als in der Gestaltung.
function splitParts(el, mode, moves = true) {
    const key = mode + (moves || mode !== 'chars' ? '' : '-text');
    if (el.dataset.bbSplit === key) return Array.from(el.querySelectorAll('.bb-part'));
    if (el.dataset.bbOrig !== undefined) el.innerHTML = el.dataset.bbOrig;
    else el.dataset.bbOrig = el.innerHTML;
    const part = (text) => {
        const span = document.createElement('span');
        span.className = 'bb-part';
        if (moves || mode !== 'chars') span.style.display = 'inline-block';
        span.textContent = text;
        return span;
    };
    const walk = (node) => {
        Array.from(node.childNodes).forEach((child) => {
            if (child.nodeType === 3) {
                const frag = document.createDocumentFragment();
                child.textContent.split(/(\s+)/).forEach((token) => {
                    if (!token) return;
                    if (/^\s+$/.test(token)) { frag.appendChild(document.createTextNode(token)); return; }
                    if (mode === 'chars' && !moves) {
                        // Buchstaben als normaler Text: Die Zeile bricht ohnehin nicht mitten im Wort um
                        Array.from(token).forEach((ch) => frag.appendChild(part(ch)));
                    } else if (mode === 'chars') {
                        // ein Wort bleibt zusammen, damit die Zeile nicht mitten im Wort umbricht
                        const word = document.createElement('span');
                        word.className = 'bb-word';
                        word.style.display = 'inline-block';
                        word.style.whiteSpace = 'nowrap';
                        Array.from(token).forEach((ch) => word.appendChild(part(ch)));
                        frag.appendChild(word);
                    } else {
                        frag.appendChild(part(token));
                    }
                });
                child.replaceWith(frag);
            } else if (child.nodeType === 1 && child.tagName !== 'BR') {
                walk(child);
            }
        });
    };
    walk(el);
    el.dataset.bbSplit = key;
    return Array.from(el.querySelectorAll('.bb-part'));
}

const ORIGINS = { left: 'left center', center: 'center center', right: 'right center' };
// transform ohne Wirkung, wie anime.js ihn am Ende stehen lässt: translateX(0vw), translateY(0px) scale(1) …
const IDENTITY_TF = /^\s*((translate[XY]?|translate3d)\(\s*-?0(\.0+)?[a-z%]*(\s*,\s*-?0(\.0+)?[a-z%]*)*\s*\)|scale[XY]?\(\s*1(\.0+)?\s*\)|rotate\(\s*-?0(\.0+)?[a-z]*\s*\)|\s)+$/;

// "Vom Bildrand": Fahr-Effekt, der knapp außerhalb des Bildes beginnt (bzw. endet).
// Erkannt am Klartext des Schritts (fx) oder an älteren Werten wie translateX ['-100vw', '0vw'].
function edgeSlideOf(step) {
    if (step.fx && step.fx.kind === 'slide') {
        if (!step.fx.edge) return null;
        const dir = step.fx.dir;
        return { dir, axis: (dir === 'left' || dir === 'right') ? 'translateX' : 'translateY' };
    }
    const p = step.properties || {};
    const keys = Object.keys(p).filter((k) => k !== 'opacity');
    if (keys.length !== 1 || (keys[0] !== 'translateX' && keys[0] !== 'translateY') || !Array.isArray(p[keys[0]])) return null;
    const [a, b] = p[keys[0]].map((v) => String(v).trim());
    const off = parseFloat(a) !== 0 ? a : b;
    const n = parseFloat(off);
    const unit = off.replace(/^-?[\d.]+/, '');
    if (!(Math.abs(n) >= 100 && unit === (keys[0] === 'translateX' ? 'vw' : 'vh'))) return null;
    const dir = keys[0] === 'translateX' ? (n < 0 ? 'left' : 'right') : (n < 0 ? 'top' : 'bottom');
    return { dir, axis: keys[0] };
}

// Weg in Pixeln, damit das sichtbare Element gerade eben außerhalb des Bildes liegt.
// Bei der ganzen Bauchbinde zählt die Box (die Bauchbinde selbst ist so breit wie das Bild).
// extra: Teile neben der Box, die mit der Box fahren (Logo bzw. Akzentlinie außen)
function edgeDistance(dir, el, root, extra) {
    const content = el === root ? (root.querySelector('.bauchbinde-box') || root) : el;
    let r = content.getBoundingClientRect();
    // Teile, die über die Box hinausragen (z. B. das runde Bild bei „Gast“), müssen mit aus dem Bild
    if (content.classList.contains('bauchbinde-box')) r = unionRect([r, ...overhangRects(content)]);
    // Logo und Akzentlinie neben der Box müssen mit aus dem Bild (bei der ganzen Bauchbinde alle, bei der Box die mitfahrenden)
    const others = el === root ? Array.from(root.querySelectorAll('.logo-outer, .accent-outer')) : (extra || []);
    others.forEach((outer) => {
        if (!isShown(outer)) return;
        const o = outer.getBoundingClientRect();
        if (!o.width && !o.height) return;
        r = { left: Math.min(r.left, o.left), right: Math.max(r.right, o.right), top: Math.min(r.top, o.top), bottom: Math.max(r.bottom, o.bottom) };
    });
    const W = window.innerWidth, H = window.innerHeight, margin = 4;
    if (dir === 'left') return -(Math.max(0, r.right) + margin);
    if (dir === 'right') return Math.max(0, W - r.left) + margin;
    if (dir === 'top') return -(Math.max(0, r.bottom) + margin);
    return Math.max(0, H - r.top) + margin;
}

// "Aufdecken" (clipPath mit inset): Quer zur Richtung reicht der Ausschnitt über das Element hinaus, damit
// Überstehendes nicht abgeschnitten wird - Unterlängen der Schrift oder ein Schild, das auf der Kante der Box sitzt.
// Die bewegte Kante läuft unverändert von 100 % bis 0 %, das Tempo der Bewegung bleibt also gleich.
// Antwort: { pair, opens } - opens: am Ende ist alles aufgedeckt (dann wird der Ausschnitt danach ganz entfernt).
const INSET_RE = /^inset\(\s*(-?[\d.]+)%\s+(-?[\d.]+)%\s+(-?[\d.]+)%\s+(-?[\d.]+)%\s*\)$/;
const CLIP_OVER = 60;
function widenClip(pair) {
    if (!Array.isArray(pair) || pair.length !== 2) return null;
    const a = INSET_RE.exec(String(pair[0]).trim()), b = INSET_RE.exec(String(pair[1]).trim());
    if (!a || !b) return null;
    const from = a.slice(1).map(Number), to = b.slice(1).map(Number);
    const isOpen = (v) => v.every((n) => n === 0);
    const opens = isOpen(to);
    if (!opens && !isOpen(from)) return null;                       // eigene Zwischenwerte bleiben, wie sie sind
    const hidden = opens ? from : to;
    const moving = hidden.findIndex((n) => n !== 0);
    if (moving < 0 || hidden.filter((n) => n !== 0).length !== 1) return { pair, opens };
    const wide = (v) => 'inset(' + v.map((n, i) => ((i % 2) === (moving % 2) ? n : -CLIP_OVER) + '%').join(' ') + ')';
    return { pair: [wide(from), wide(to)], opens };
}

// ---------- Box und Teile, die zu ihr gehören ----------
// Box ohne eigene Fläche, aber Name und/oder Titel mit Hinterlegung („Schild“)? Antwort: die Zeilen mit Hinterlegung
// (z. B. ['h1', 'h2']) oder []. Entschieden aus der Gestaltung, nicht am Bild.
const visibleBorder = (o) => !!o && !!o.borderStyle && o.borderStyle !== 'none' && Number(o.borderWidth) > 0 && !isTransparent(o.borderColor);
function platesOf(design) {
    if (!design || !design.white) return [];
    if (fillModeOf(design.white, 'color') !== 'none' || visibleBorder(design.white)) return [];   // die Box zeigt selbst etwas
    return ['h1', 'h2'].filter((k) => !!design[k] && (fillModeOf(design[k], 'backgroundColor') !== 'none' || visibleBorder(design[k])));
}
const hasContent = (el) => !!el && ((el.textContent || '').trim() !== '' || !!el.querySelector('img'));
// Schrift einer Zeile ohne ihre Hinterlegung bewegen: Inhalt in eine Hülle legen (bleibt danach stehen)
function inkOf(el) {
    const only = el.childNodes.length === 1 ? el.firstChild : null;
    if (only && only.nodeType === 1 && only.classList.contains('bb-ink')) return only;
    const ink = document.createElement('span');
    ink.className = 'bb-ink';
    ink.style.display = 'inline-block';
    while (el.firstChild) ink.appendChild(el.firstChild);
    el.appendChild(ink);
    return ink;
}
const unionRect = (rects) => rects.reduce((u, r) => ({
    left: Math.min(u.left, r.left), top: Math.min(u.top, r.top), right: Math.max(u.right, r.right), bottom: Math.max(u.bottom, r.bottom)
}));
// Sitzt ein Teil direkt an der Box (ohne Abstand, auch leicht überlappend)?
const touchesBox = (r, b) => r.width > 0 && r.height > 0
    && Math.max(0, r.left - b.right, b.left - r.right, r.top - b.bottom, b.top - r.bottom) <= 2;
const hasScale = (props) => ['scale', 'scaleX', 'scaleY'].some((k) => k in props);

// Teile in der Box, die sichtbar über sie hinausragen (nur ohne Abschneiden, overflow: visible) - als Rechtecke
function overhangRects(box) {
    if (!box) return [];
    const cs = getComputedStyle(box);
    if (cs.overflowX !== 'visible' || cs.overflowY !== 'visible') return [];
    const b = box.getBoundingClientRect();
    return Array.from(box.querySelectorAll('img, .accent, h1, h2'))
        .filter((el) => isShown(el))
        .map((el) => el.getBoundingClientRect())
        .filter((r) => r.width > 0 && r.height > 0 && (r.left < b.left - 1 || r.right > b.right + 1 || r.top < b.top - 1 || r.bottom > b.bottom + 1));
}

// Aufdecken der Box samt Teilen daneben (Logo bzw. Akzentlinie außen): Eine gemeinsame Kante läuft über alles.
// Sonst würde jedes Teil für sich aufgedeckt – Stücke an der falschen Stelle, Lücken dazwischen.
// pair: Ausschnitt der Box [von, bis] wie aus widenClip. Antwort: { p0, p1, apply(p) } oder null (dann wie bisher)
// extra: weitere Rechtecke, über die die Kante laufen muss (Teile, die über die Box hinausragen)
function sharedReveal(pair, els, extra = []) {
    const a = INSET_RE.exec(String(pair[0]).trim()), b = INSET_RE.exec(String(pair[1]).trim());
    if (!a || !b) return null;
    const from = a.slice(1).map(Number), to = b.slice(1).map(Number);
    const moving = [0, 1, 2, 3].filter((i) => from[i] !== to[i]);
    if (moving.length !== 1) return null;
    const m = moving[0], opp = (m + 2) % 4;
    if (from[opp] !== 0 || to[opp] !== 0) return null;
    const items = els.map((el) => ({ el, r: el.getBoundingClientRect() })).filter((it) => it.r.width > 0 && it.r.height > 0);
    if (!items.length) return null;
    const U = unionRect(items.map((it) => it.r).concat(extra));
    const W = U.right - U.left, H = U.bottom - U.top;
    // p = sichtbarer Anteil (0 = nichts, 1 = alles); die Kante läuft über die gemeinsame Fläche U
    const insetFor = (r, p) => {
        const v = [-CLIP_OVER, -CLIP_OVER, -CLIP_OVER, -CLIP_OVER];
        let lead, trail;
        if (m === 1) { const x = U.left + p * W; lead = (r.right - x) / r.width; trail = (U.left - r.left) / r.width; }
        else if (m === 3) { const x = U.right - p * W; lead = (x - r.left) / r.width; trail = (r.right - U.right) / r.width; }
        else if (m === 0) { const y = U.bottom - p * H; lead = (y - r.top) / r.height; trail = (r.bottom - U.bottom) / r.height; }
        else { const y = U.top + p * H; lead = (r.bottom - y) / r.height; trail = (U.top - r.top) / r.height; }
        v[m] = Math.min(lead, 1 - trail) * 100;      // ganz zugedeckt: leerer Ausschnitt
        v[opp] = trail * 100;
        return 'inset(' + v.map((n) => (Math.round(n * 1000) / 1000) + '%').join(' ') + ')';
    };
    return {
        p0: 1 - from[m] / 100,
        p1: 1 - to[m] / 100,
        apply: (p) => items.forEach((it) => { it.el.style.clipPath = insetFor(it.r, p); })
    };
}

// Alle Schritte einer Phase (Einblenden oder Ausblenden) gleichzeitig starten; jeder wartet seine eigene Verzögerung ab
// design: Gestaltung der Bauchbinde
async function runSteps(root, steps, fallbackDuration, design) {
    steps = steps || [];
    const BOX_SELECTORS = ['.bauchbinde-box', '.white', '.bb-box'];
    const ROOT_SELECTORS = ['.bauchbinde', '.bauchbinde-instance'];
    const box = root.querySelector('.bauchbinde-box');
    const hasBoxStep = !!box && steps.some((st) => BOX_SELECTORS.includes(st.selector));
    const hasRootStep = steps.some((st) => ROOT_SELECTORS.includes(st.selector));

    // erst alle Ziele und Wege bestimmen (bevor ein Schritt etwas verschiebt), dann starten
    // Logo und Akzentlinie außerhalb der Box: bewegen sich mit der Box, solange keine Zeile sie selbst animiert.
    // Eine Akzentlinie außen direkt an der Box (schräge oder gezackte Kante, z. B. „Flanke“, „Schräge“, „Zacken“) gehört
    // zur Form der Box: Sie bewegt sich immer mit der Box, ein eigener Effekt für die Akzentlinie gilt dann nicht.
    const boxRect = box ? box.getBoundingClientRect() : null;
    const accentOuter = root.querySelector('.accent-outer');
    const edgeAccent = (hasBoxStep && isShown(accentOuter) && touchesBox(accentOuter.getBoundingClientRect(), boxRect)) ? accentOuter : null;
    const followers = ['.logo', '.accent']
        .map((sel) => ({ sel, el: root.querySelector(sel + '-outer') }))
        .filter((f) => isShown(f.el) && (f.el === edgeAccent || !steps.some((st) => st.selector === f.sel)))
        .map((f) => f.el);

    // Box ohne eigene Fläche, Name und Titel mit Hinterlegung (z. B. „Zweiteiler“, „Farbband“, „Marker“): Die Hinterlegungen
    // sind dann die sichtbare Box. Sie kommen und gehen mit der Box; der Effekt für „Name und Titel“ bewegt nur die Schrift.
    // (Sonst käme bei „Erst die Box, dann der Text“ alles auf einmal - die Box selbst zeigt ja nichts.)
    let inkTargets = null;
    const plates = (box && (hasBoxStep || hasRootStep) && steps.some((st) => st.selector === '.text')) ? platesOf(design) : [];
    if (plates.length) {
        inkTargets = Array.from(root.querySelectorAll('.text > h1, .text > h2'))
            .map((h) => (plates.includes(h.tagName.toLowerCase()) ? (hasContent(h) ? inkOf(h) : null) : h))
            .filter(Boolean);
    }

    // Akzentlinie in der Box mit eigenem Schritt, während die Box selbst auf- oder zugedeckt wird: Der Ausschnitt der
    // Box schnitte die Linie mit ab (sie erschiene erst mit der Box, schon fertig gezeichnet). Für die Dauer der Phase
    // zeichnet deshalb eine Kopie der Linie außerhalb der Box (gleiche Lage, Farbe, Ecken); danach übernimmt wieder die echte.
    // Die Kopie liegt in einer Hülle in Form der Box (gleiche Größe, Ecken und Rahmenbreite): Sie schneidet die Kopie
    // ab wie die Box die echte Linie. Sonst stünde die Kopie an runden Ecken eckig über die Box hinaus (z. B. „Kapsel“, „Facette“).
    // Nur nötig, wenn die Linie zu sehen sein soll, solange die Box noch (bzw. schon) zugedeckt ist: beim Einblenden beginnt
    // ihr Schritt vor dem der Box (z. B. „Akzentlinie zuerst“), beim Ausblenden endet er nach ihm. Kommt die Linie nach
    // der Box (z. B. „Gestaffelt“), deckt die Box sie mit auf - sonst stünde eine Linie rechts oder unten über die ganze
    // Breite schon da, bevor die Box dort aufgedeckt ist.
    const innerAccent = root.querySelector('.bauchbinde-box > .accent');
    // (hat die Akzentlinie mehrere Effekte, zählt der früheste Start bzw. das späteste Ende)
    const accentSteps = steps.filter((st) => st.selector === '.accent');
    const boxClipStep = steps.find((st) => BOX_SELECTORS.includes(st.selector) && st.properties && st.properties.clipPath);
    const stepEnd = (st) => (st.delay || 0) + (st.duration || fallbackDuration);
    const accentAhead = !!accentSteps.length && !!boxClipStep && ((widenClip(boxClipStep.properties.clipPath) || { opens: true }).opens
        ? Math.min(...accentSteps.map((st) => st.delay || 0)) < (boxClipStep.delay || 0)
        : Math.max(...accentSteps.map(stepEnd)) > stepEnd(boxClipStep));
    let accentProxy = null, accentMask = null;
    if (accentAhead && isShown(innerAccent) && !isShown(root.querySelector('.accent-outer'))) {
        const cs = getComputedStyle(innerAccent);
        const ar = innerAccent.getBoundingClientRect();
        const bs = getComputedStyle(box);
        const br = box.getBoundingClientRect();
        accentMask = document.createElement('div');
        accentMask.className = 'accent-proxy';
        accentMask.style.cssText = 'position:absolute;display:block;margin:0;padding:0;pointer-events:none;z-index:3;box-sizing:border-box;'
            + 'background:none;border-style:solid;border-color:transparent;'
            + 'border-width:' + [bs.borderTopWidth, bs.borderRightWidth, bs.borderBottomWidth, bs.borderLeftWidth].join(' ') + ';'
            + 'border-radius:' + bs.borderRadius + ';overflow:' + (bs.overflowX === 'visible' && bs.overflowY === 'visible' ? 'visible' : 'hidden') + ';'
            + 'width:' + br.width + 'px;height:' + br.height + 'px;left:0;top:0;';
        accentProxy = document.createElement('div');
        accentProxy.style.cssText = 'position:absolute;display:block;margin:0;pointer-events:none;box-sizing:border-box;'
            + 'background:' + cs.background + ';border-radius:' + cs.borderRadius + ';'
            + 'width:' + ar.width + 'px;height:' + ar.height + 'px;left:0;top:0;';
        ['clipPath', 'opacity', 'transform'].forEach((k) => { if (innerAccent.style[k]) accentProxy.style[k] = innerAccent.style[k]; });
        accentMask.appendChild(accentProxy);
        box.after(accentMask);
        const op = accentMask.offsetParent || document.body;
        const pr = op.getBoundingClientRect();
        accentMask.style.left = (br.left - pr.left - op.clientLeft) + 'px';
        accentMask.style.top = (br.top - pr.top - op.clientTop) + 'px';
        const mr = accentMask.getBoundingClientRect();
        accentProxy.style.left = (ar.left - mr.left - accentMask.clientLeft) + 'px';
        accentProxy.style.top = (ar.top - mr.top - accentMask.clientTop) + 'px';
        innerAccent.style.visibility = 'hidden';
    }

    const plan = steps.map((step) => {
        let selector = step.selector;
        if (selector === '.white' || selector === '.bb-box') selector = '.bauchbinde-box';
        let targetEl = ROOT_SELECTORS.includes(selector) ? root : root.querySelector(selector);
        // ein Logo bzw. eine Akzentlinie außerhalb der Box ist .logo-outer bzw. .accent-outer
        if (selector === '.logo' || selector === '.accent') {
            const outer = root.querySelector(selector + '-outer');
            if (isShown(outer)) targetEl = outer;
        }
        if (selector === '.accent' && edgeAccent && targetEl === edgeAccent) return null;   // fährt mit der Box
        if (selector === '.accent' && accentProxy) targetEl = accentProxy;
        if (!targetEl) return null;
        let properties = step.properties || {};
        // Akzentlinie aufdecken: immer entlang der Linie – senkrechte Linie von oben/unten, waagerechte von links/rechts
        if (selector === '.accent' && properties.clipPath) properties = { ...properties, clipPath: alongLine(properties.clipPath, targetEl) };
        const edge = edgeSlideOf(step);
        if (edge) {
            const d = Math.round(edgeDistance(edge.dir, targetEl, root, selector === '.bauchbinde-box' ? followers : null));
            const orig = properties[edge.axis];
            const showing = Array.isArray(orig) ? parseFloat(orig[0]) !== 0 : true;   // [weg, 0] = hereinfahren
            properties = { ...properties, [edge.axis]: showing ? [d + 'px', '0px'] : ['0px', d + 'px'] };
        }
        let clipOpens = false;
        const clip = widenClip(properties.clipPath);
        if (clip) {
            properties = { ...properties, clipPath: clip.pair };
            clipOpens = clip.opens;
        }
        let targets = targetEl;
        let reveal = null, origins = null, fadeGroup = null;
        // Aufdecken der Box, aus der etwas herausragt (z. B. das runde Bild bei „Gast“): Die Kante läuft auch über den
        // Überstand - sonst schnitte der Ausschnitt ihn ab, bis er am Ende entfernt wird (und er spränge dann ins Bild)
        const over = (selector === '.bauchbinde-box' && clip) ? overhangRects(targetEl) : [];
        if (over.length && !followers.length) {
            reveal = sharedReveal(clip.pair, [targetEl], over);
            if (reveal) {
                properties = { ...properties };
                delete properties.clipPath;
            }
        }
        if (selector === '.bauchbinde-box' && followers.length) {
            targets = [targetEl, ...followers];
            // Überblenden: Box und Kante daneben (Akzentlinie außen ohne Abstand, z. B. „Schräge“) gemeinsam über ihr
            // Elternteil. Einzeln überblendet läge die schmale Überlappung doppelt - sie schimmerte als Strich durch.
            if ('opacity' in properties && edgeAccent && followers.includes(edgeAccent) && edgeAccent.parentElement === targetEl.parentElement) {
                fadeGroup = { el: targetEl.parentElement, opacity: properties.opacity, skip: [targetEl, edgeAccent] };
                properties = { ...properties };
                delete properties.opacity;
            }
            // Aufdecken: eine gemeinsame Kante über Box und Teile daneben
            if (clip) {
                reveal = sharedReveal(clip.pair, targets, over);
                if (reveal) {
                    properties = { ...properties };
                    delete properties.clipPath;
                }
            }
            // Zoomen: alles um denselben Punkt der Box, sonst rutschen die Teile von der Box weg
            if (hasScale(properties) && boxRect) {
                const fx = { left: 0, center: 0.5, right: 1 }[step.origin] ?? 0.5;
                const px = boxRect.left + fx * boxRect.width, py = boxRect.top + boxRect.height / 2;
                origins = targets.map((t) => {
                    if (t === targetEl) return ORIGINS[step.origin] || '';
                    const r = t.getBoundingClientRect();
                    return (px - r.left) + 'px ' + (py - r.top) + 'px';
                });
            }
        }
        if (selector === '.text' && inkTargets) targets = inkTargets.length ? inkTargets : null;
        if (!targets) return null;
        return { step, selector, targetEl, targets, properties, clipOpens, reveal, origins, fadeGroup };
    }).filter(Boolean);

    // Mehrere Effekte auf demselben Teil (ältere Animationen):
    // Verschiedene Arten (fahren, überblenden, zoomen, aufdecken) laufen einfach nebeneinander. Ändern zwei Effekte
    // dasselbe (z. B. zweimal die Deckkraft), bräche anime.js den früheren ab - er meldete sich nie fertig und die
    // Bauchbinde bliebe stehen. Solche Effekte laufen deshalb ohne gegenseitiges Abbrechen (composition 'none'), und
    // der früheste wird zuletzt angelegt: Sein Startwert gilt, bis er beginnt (nacheinander gesetzt geht es so auf).
    const isSplit = (pl) => (pl.step.split === 'words' || pl.step.split === 'chars') && (pl.selector === 'h1' || pl.selector === 'h2');
    const propKeys = (pl) => Object.keys(pl.properties).concat(pl.reveal ? ['clipPath'] : [], pl.fadeGroup ? ['opacity'] : []);
    const seen = new Map();
    plan.forEach((pl) => {
        propKeys(pl).forEach((k) => {
            const list = seen.get(pl.targetEl) || [];
            seen.set(pl.targetEl, list);
            const key = (isSplit(pl) ? 'parts:' : '') + k;
            const other = list.find((o) => o.key === key);
            if (other) { pl.shared = true; other.pl.shared = true; }
            list.push({ key, pl });
        });
    });
    if (plan.some((pl) => pl.shared)) {
        const order = plan.map((pl, i) => i).sort((a, b) => ((plan[b].step.delay || 0) - (plan[a].step.delay || 0)) || (a - b));
        const sorted = order.map((i) => plan[i]);
        plan.length = 0;
        sorted.forEach((pl) => plan.push(pl));
    }
    // Text aufteilen: je Zeile nur einmal. Brauchen zwei Effekte Wörter und Buchstaben, wird in Buchstaben geteilt -
    // die Wörter sind dann die Hüllen um ihre Buchstaben.
    const splitInfo = new Map();
    plan.filter(isSplit).forEach((pl) => {
        const info = splitInfo.get(pl.targetEl) || { modes: new Set(), moves: false };
        info.modes.add(pl.step.split);
        if (Object.keys(pl.properties).some((k) => /^(translate|scale|rotate|skew|perspective)/.test(k))) info.moves = true;
        splitInfo.set(pl.targetEl, info);
    });
    const partsOf = (el, mode) => {
        const info = splitInfo.get(el);
        if (!info || info.modes.size < 2) return splitParts(el, mode, info ? info.moves : true);
        const chars = splitParts(el, 'chars', true);
        return mode === 'chars' ? chars : Array.from(el.querySelectorAll('.bb-word'));
    };
    // Sicherheit für solche Effekte: Meldet sich einer nicht fertig, gilt er kurz nach seinem Ende trotzdem als fertig
    const finished = (run, ms, shared) => (shared ? Promise.race([Promise.resolve(run), new Promise((resolve) => setTimeout(resolve, ms + 250))]) : run);

    const promises = plan.map(async ({ step, selector, targetEl, targets, properties, clipOpens, reveal, origins, fadeGroup, shared }) => {
        let delay = step.delay || 0;
        let lastStart = delay;      // Start des letzten Teils (bei „Wort für Wort“ später als der erste)
        if ((step.split === 'words' || step.split === 'chars') && (selector === 'h1' || selector === 'h2') && stagger) {
            const parts = partsOf(targetEl, step.split);
            if (parts.length) {
                targets = parts;
                const gap = Number(step.stagger) || (step.split === 'chars' ? 30 : 70);
                delay = stagger(gap, { start: step.delay || 0 });
                lastStart += gap * (parts.length - 1);
            }
        }
        const list = Array.isArray(targets) ? targets : [targets];
        if (origins) list.forEach((t, i) => { t.style.transformOrigin = origins[i] || ''; });
        else if (step.origin && ORIGINS[step.origin]) list.forEach((t) => { t.style.transformOrigin = ORIGINS[step.origin]; });
        const duration = step.duration || fallbackDuration;
        const ease = convertEasing(step.easing);
        const timing = shared ? { duration, delay, ease, composition: 'none' } : { duration, delay, ease };
        const runs = [];
        const run = (t, props) => runs.push(finished(animate(t, { ...props, ...timing }), lastStart + duration, shared));
        if (Object.keys(properties).length) run(targets, transformProperties(properties));
        if (fadeGroup) {
            const fade = transformProperties({ opacity: fadeGroup.opacity });
            run(fadeGroup.el, fade);
            const rest = list.filter((t) => !fadeGroup.skip.includes(t));
            if (rest.length) run(rest, fade);
        }
        if (reveal) {
            // Startzustand sofort setzen (auch während der Verzögerung), dann die gemeinsame Kante laufen lassen
            const edgeState = { p: reveal.p0 };
            reveal.apply(reveal.p0);
            runs.push(animate(edgeState, { p: [reveal.p0, reveal.p1], duration, delay, ease, onUpdate: () => reveal.apply(edgeState.p) })
                .then(() => reveal.apply(reveal.p1)));
        }
        await Promise.all(runs);
        // ganz aufgedeckt: Ausschnitt entfernen, sonst bliebe Überstehendes an der bewegten Kante abgeschnitten
        if (clipOpens) list.forEach((t) => { t.style.clipPath = ''; });
        // Bewegung zu Ende (Verschiebung 0, Größe 1): transform entfernen. Ein Element mit transform liegt sonst über
        // seinen Nachbarn - bei überlappenden Schildern (z. B. „Treppe“) wechselte die Reihenfolge gegenüber der Gestaltung.
        list.forEach((t) => { if (IDENTITY_TF.test(t.style.transform)) t.style.transform = ''; });
    });
    if (accentProxy) {
        // Sobald Linie und Box fertig sind: Endzustand an die echte Linie übergeben (eingeblendet: sichtbar, ausgeblendet:
        // wie die Kopie zugedeckt/weg). Nicht erst am Ende aller Schritte - die Kopie liegt über dem Inhalt der Box.
        const own = plan.map((pl, i) => ((pl.targetEl === accentProxy || pl.selector === '.bauchbinde-box') ? promises[i] : null)).filter(Boolean);
        promises.push(Promise.all(own).then(() => {
            ['clipPath', 'opacity'].forEach((k) => { innerAccent.style[k] = accentProxy.style[k]; });
            innerAccent.style.visibility = '';
            accentMask.remove();
        }));
    }
    await Promise.all(promises);
}

// Aufdecken einer Akzentlinie quer zur Linie (z. B. "von oben" bei einer waagerechten Linie) auf die Längsrichtung drehen
function alongLine(pair, el) {
    if (!Array.isArray(pair) || pair.length !== 2 || !el) return pair;
    const r = el.getBoundingClientRect();
    if (!r.width || !r.height) return pair;
    const vertical = r.height > r.width;
    const parse = (v) => { const m = INSET_RE.exec(String(v).trim()); return m ? m.slice(1).map(Number) : null; };
    const a = parse(pair[0]), b = parse(pair[1]);
    if (!a || !b) return pair;
    const hidden = a.some((n) => n !== 0) ? a : b;
    const moving = hidden.findIndex((n) => n !== 0);
    if (moving < 0 || hidden.filter((n) => n !== 0).length !== 1) return pair;
    const movesVertically = moving === 0 || moving === 2;     // oben/unten-Kante bewegt sich
    if (movesVertically === vertical) return pair;
    const map = { 0: 3, 2: 1, 1: 2, 3: 0 };                   // oben↔links, unten↔rechts
    const turn = (v) => { const o = [0, 0, 0, 0]; v.forEach((n, i) => { if (n !== 0) o[map[i]] = n; }); return 'inset(' + o.map((n) => n + '%').join(' ') + ')'; };
    return [turn(a), turn(b)];
}


function transformCssColors(css) {
    if (!css) return '';
    return css;
}

// CSS einer Gestaltung aus ihren Einstellungen. Fehlen die Einstellungen (alte Daten), gilt unifiedCss unverändert.
function cssOfDesign(data) {
    const stored = typeof data.unifiedCss === 'string' ? data.unifiedCss : '';
    return (data.white && data.h1) ? buildCss(data) : stored;
}

function updateCSS(data) {
    if (!data) return;
    console.log("[ENGINE] updateCSS - Logo:", !!data.logo, "CSS-Len:", data.unifiedCss?.length);
    currentDesign = data;
    queueMicrotask(flushPendingStatus);   // nach dem Einsetzen der Gestaltung unten
    
    let fontCss = '';

    // Das Aussehen entsteht hier aus der Gestaltung – es genügt, die Gestaltung als Daten zu schicken.
    const transformedCss = transformCssColors(cssOfDesign(data));
    let extraCss = '';
    // Bild als Box (steht nicht im CSS, sondern kommt hier als Variable dazu)
    extraCss += boxImageVarCss(data);

    $('#custom-styles').remove();
    const style = document.createElement('style');
    style.id = 'custom-styles';
    // Die Akzentlinie ist immer im Aufbau enthalten und wird erst durch die Gestaltung sichtbar
    const baseCss = ".bauchbinde { position: absolute; width: 100%; display: flex; }\n" +
                    ".accent, .accent-outer { display: none; position: absolute; pointer-events: none; }\n" +
                    ".bauchbinde-group, .bauchbinde-frame { display: contents; }\n" +
                    // Logo neben der Box liegt immer über der Box, auch während einer Animation (gilt auch für
                    // Gestaltungen, deren CSS noch aus einer älteren Version stammt)
                    ".logo-outer { z-index: 1; }\n" +
                    // Bild als Box: zeichnet die Ausgabe selbst (Zeichenfläche, box-image-canvas.js) - dann ohne das CSS-Bild
                    BOX_IMAGE_CANVAS_CSS;
    style.innerHTML = fontCss + "\n" + baseCss + transformedCss + "\n" + extraCss;
    document.head.appendChild(style);
    reportPreviewBox();

    // LIVE UPDATE for Logo if something is showing
    activeLowerthirds.forEach(lt => {
        boxImageFor(lt.el[0], currentDesign);
        if (lt.showGlobalLogo === false) return;
        setLogo(lt.el, logoOf());
    });
}

// Nur in der Vorschau: der Oberfläche melden, wo die Box im Bild liegt.
// Damit kann die Vorschau auf Wunsch nah an die Bauchbinde heranfahren ("Nah dran").
// Gemessen wird die Lage im Aufbau der Seite - laufende Animationen (Verschieben, Skalieren) verfälschen sie nicht.
let previewBoxPending = false;
// Editor: Teil eines SVG markieren (`sub`: Selektor wie #stern / .punkt, oder @n = n-tes Formelement)
function markSvgPart(id, sub) {
    document.querySelectorAll('.bb-free [data-el="' + id + '"]').forEach((svg) => {
        let hits = [];
        if (sub.startsWith('@')) hits = [svgPartNodes(svg)[Number(sub.slice(1))]].filter(Boolean);
        else { try { hits = [...svg.querySelectorAll(sub)]; } catch (e) {} }
        hits.forEach((h) => h.classList.add('bb-part-sel'));
    });
}
function reportPreviewBox() {
    // nur, wenn die Seite in einem Fenster der App steckt (nicht in OBS oder einer anderen Ausgabe);
    // im eingebauten Renderer der App meldet sie über window.bbHost
    if ((window.parent === window && !window.bbHost) || previewBoxPending) return;
    previewBoxPending = true;
    // setTimeout statt requestAnimationFrame: Liegt die Box außerhalb des Bildes, schiebt "Nah dran" das ganze
    // Vorschaufenster aus dem sichtbaren Bereich - Chromium hält für solche Fenster requestAnimationFrame an,
    // die Vorschau bekäme die neue Lage dann nie mehr gemeldet.
    setTimeout(() => {
        previewBoxPending = false;
        const lt = activeLowerthirds[activeLowerthirds.length - 1];
        // freie Gestaltung: die äußerste Gruppe des Objektbaums (mit Schatten/Kontur der Form steckt sie in einer Hülle)
        const box = lt ? (lt.el.find('.bauchbinde-box')[0] || lt.el.children('[data-el],[data-wrap]')[0]) : null;
        // Gerade keine Bauchbinde im Bild (z. B. beim Testen zwischen Aus- und Einblenden): nichts melden - die Vorschau
        // bleibt, wo sie ist. Sonst sprang „Nah dran“ kurz auf das ganze Bild und gleich wieder zurück.
        if (!box || !(box.offsetWidth > 0)) return;
        let rect = null;
        if (box && box.offsetWidth > 0) {
            let x = 0, y = 0;
            for (let node = box; node && node.id !== 'bauchbinde-container'; node = node.offsetParent) {
                x += node.offsetLeft;
                y += node.offsetTop;
            }
            rect = { x, y, w: box.offsetWidth, h: box.offsetHeight };
            // Logo und Akzentlinie neben der Box gehören bei "Nah dran" mit ins Bild
            lt.el.find('.logo-outer, .accent-outer').each((_, outer) => {
            if (!(isShown(outer) && outer.offsetWidth > 0)) return;
            {
                let ox = 0, oy = 0;
                for (let node = outer; node && node.id !== 'bauchbinde-container'; node = node.offsetParent) { ox += node.offsetLeft; oy += node.offsetTop; }
                const x2 = Math.max(rect.x + rect.w, ox + outer.offsetWidth), y2 = Math.max(rect.y + rect.h, oy + outer.offsetHeight);
                rect.x = Math.min(rect.x, ox); rect.y = Math.min(rect.y, oy);
                rect.w = x2 - rect.x; rect.h = y2 - rect.y;
            }
            });

            // Wo in der Box die Schrift steht (für Balken über die ganze Bildbreite: dann fährt die Vorschau an den Text heran)
            const b = box.getBoundingClientRect();
            const range = document.createRange();
            const lines = [lt.el.find('h1')[0], lt.el.find('h2')[0]].filter(Boolean)
                .map((node) => { range.selectNodeContents(node); return range.getBoundingClientRect(); })
                .filter((r) => r.width > 0);
            if (lines.length && b.width > 0) {
                const scale = box.offsetWidth / b.width;   // gleicht eine laufende Skalierung aus
                const left = Math.min(...lines.map((r) => r.left));
                const right = Math.max(...lines.map((r) => r.right));
                rect.textX = x + (left - b.left) * scale;
                rect.textW = (right - left) * scale;
            }
        }
        const report = { bbPreviewBox: rect, frame: { w: window.innerWidth, h: window.innerHeight } };
        if (window.bbHost) window.bbHost('box' + JSON.stringify(report));
        else window.parent.postMessage(report, '*');
    }, 16);
}

// Logo einer Bauchbinde setzen oder entfernen. Es gibt zwei Elemente: .logo in der Box und .logo-outer
// neben der Box (für "Über/Unter/Links/Rechts neben der Box") - welches man sieht, entscheidet das CSS.
function setLogo($root, src) {
    if (!src) { $root.find('.logo, .logo-outer').remove(); return; }
    const $inner = $root.find('.bauchbinde-box .logo');
    if ($inner.length) $inner.attr('src', src);
    else $root.find('.bauchbinde-box').prepend('<img src="' + src + '" class="logo">');
    const $outer = $root.find('.logo-outer');
    if ($outer.length) $outer.attr('src', src);
    else $root.find('.bauchbinde-group').prepend('<img src="' + src + '" class="logo-outer">');
}
const isShown = (node) => !!node && getComputedStyle(node).display !== 'none';

const animOf = () => currentAnimation;

function updateJS(data) {
    if (!data) return;
    console.log("[ENGINE] updateJS - hide duration:", data.hide?.[0]?.duration, "show duration:", data.show?.[0]?.duration);
    currentAnimation = data;
    animationLoaded = true;
    flushPendingStatus();
}

// Stand, der vor Gestaltung und Animation kam (Ausgang startet, während schon eine Bauchbinde läuft)
let pendingStatus = null;
let animationLoaded = false;
function flushPendingStatus() {
    if (!pendingStatus || !currentDesign || !animationLoaded) return;
    const s = pendingStatus;
    pendingStatus = null;
    handleStatusUpdate(s);
}

function handleStatusUpdate(arg) {
    // Only used for initial state sync, not for live updates
    // Live updates come via show-lowerthird/hide-lowerthird events
    if (arg && arg.activeItem && (!currentDesign || !animationLoaded)) {
        pendingStatus = arg;   // erst zeigen, wenn Gestaltung und Animation da sind
        return;
    }
    if (arg && arg.activeId === null) pendingStatus = null;
    if (arg && arg.activeItem) {
        // Only play if not already showing this item
        const existing = activeLowerthirds.find(lt => lt.key === keyOf(arg.activeItem));
        if (existing) existing.idFromStatus = arg.activeItem.id;   // nur die Nummer hat sich geändert
        else if (!pendingIds.has(keyOf(arg.activeItem))) {
            playLowerthird(arg.activeItem);
        }
    } else if (arg && arg.activeId === null && activeLowerthirds.length > 0) {
        fadeOutAll();
    }
}

function transformProperties(props) {
    return { ...props };
}

async function playLowerthird(item, opts = {}) {
    if (!item || !animate) return;

    // Vorschau (opts.instant): ohne Animation direkt den Endzustand zeigen, vorher alles Alte entfernen
    if (opts.instant) cancelAll();

    // 1. Prevent duplicate calls for same ID (race condition between show-lowerthird and status-update)
    if (pendingIds.has(keyOf(item))) {
        console.log("[ENGINE] Skipping playLowerthird - ID already pending:", item.id);
        return;
    }

    // 2. LIVE UPDATE: Check if we are already showing this ID
    const existing = activeLowerthirds.find(lt => lt.key === keyOf(item));
    if (existing) {
        existing.idFromStatus = item.id;
        console.log("[ENGINE] Live update for item ID:", item.id);

        existing.el.find('h1').html(item.name || '');
        existing.el.find('h2').html(item.title || '');
        // eine frühere Aufteilung in Wörter/Buchstaben gehört zum alten Text
        existing.el.find('h1, h2').each((_, h) => { delete h.dataset.bbOrig; delete h.dataset.bbSplit; });
        existing.showGlobalLogo = item.showGlobalLogo !== false;
        boxImageFor(existing.el[0], currentDesign);

        setLogo(existing.el, item.showGlobalLogo === false ? null : logoOf());

        const $img = existing.el.find('.image');
        if (item.image) {
            if ($img.length) $img.attr('src', item.image);
            else existing.el.find('.text').before('<img src="' + item.image + '" class="image">');
        } else {
            $img.remove();
        }
        reportPreviewBox();
        return;
    }

    // 3. LEGITIMATE NEW REQUEST: Now we increment the ID and mark as pending
    const requestId = ++latestRequestId;
    pendingIds.add(keyOf(item));

    // der Wechsel richtet sich nach der Animation der Bauchbinde, die neu kommt
    const anim = animOf(item);
    const switchDelay = anim?.switchDelay || 0;
    
    // Capture what is active NOW
    const oldLowerthirds = [...activeLowerthirds];
    const hasActive = oldLowerthirds.length > 0;

    // Clear active list immediately so new one can be added later
    activeLowerthirds = [];

    // Negative delay: start fade-in first, then fade-out after |delay| ms
    if (hasActive && switchDelay < 0) {
        setTimeout(() => hideElements(oldLowerthirds), Math.abs(switchDelay));
    }

    // Positive delay: start fade-out first, then fade-in after delay ms
    if (hasActive && switchDelay >= 0) {
        hideElements(oldLowerthirds); // Don't await - run in parallel
        if (switchDelay > 0) {
            await new Promise(r => setTimeout(r, switchDelay));
            // CHECK: Was another *different* request made during the delay?
            if (requestId !== latestRequestId) {
                console.log("[ENGINE] Aborting request", requestId, "because newer request", latestRequestId, "exists");
                pendingIds.delete(keyOf(item));
                return; 
            }
        }
    }

    // SAFETY CHECK: If another trigger happened during switchDelay, 
    // activeLowerthirds might have entries again. Hide them too.
    if (activeLowerthirds.length > 0) {
        const survivors = [...activeLowerthirds];
        activeLowerthirds = [];
        hideElements(survivors);
    }

    try {
        console.log("[ENGINE] Rendering new instance");

        const id = "bb-" + Date.now() + "-" + (++instanceCounter);

        const logoSrc = (item.showGlobalLogo !== false && logoOf()) || '';
        let logoHtml = logoSrc ? '<img src="' + logoSrc + '" class="logo">' : '';
        const logoOuterHtml = logoSrc ? '<img src="' + logoSrc + '" class="logo-outer">' : '';
        let imageHtml = item.image ? '<img src="' + item.image + '" class="image">' : '';

        // .bauchbinde-group: hält Box und ein Logo außerhalb der Box zusammen (bei einem Logo in der Box unsichtbar)
        const html = '<div id="' + id + '" class="bauchbinde">' +
            '<div class="bauchbinde-group">' +
            logoOuterHtml +
            // .bauchbinde-frame: Bezug für eine Akzentlinie außen neben der Box (sonst unsichtbar)
            '<div class="bauchbinde-frame">' +
            '<div class="bauchbinde-box">' +
                '<div class="accent"></div>' +
                logoHtml +
                imageHtml +
                '<div class="text">' +
                    '<h1>' + (item.name || '') + '</h1>' +
                    '<h2>' + (item.title || '') + '</h2>' +
                '</div>' +
            '</div>' +
            '<div class="accent-outer"></div>' +
            '</div>' +
            '</div>' +
        '</div>';

        $('#bauchbinde-container').append(html);
        const el = $("#" + id);
        const boxImageDone = boxImageFor(el[0], currentDesign);

        // Add to active list BEFORE animation so stopAll() can find it
        const ltEntry = { id, idFromStatus: item.id, key: keyOf(item), el, showGlobalLogo: item.showGlobalLogo !== false };
        activeLowerthirds.push(ltEntry);
        reportPreviewBox();

        if (opts.instant) {
            // keine Animation: Element bleibt im Endzustand stehen
        } else if (anim && anim.type === 'structured' && anim.show) {
            // Logo und Bild bestimmen die Größe der Box, aus ihr werden die Wege der Animation berechnet (z. B. „vom
            // Bildrand“: ganz außerhalb des Bildes). Noch nicht geladen, wäre die Box zu schmal - sie stünde zu Beginn
            // schon ein Stück im Bild. Darum kurz warten (höchstens 400 ms); so lange bleibt die Bauchbinde unsichtbar.
            el[0].style.visibility = 'hidden';
            await imagesReady(el[0], 400, [boxImageDone]);
            if (!el[0].isConnected || !activeLowerthirds.includes(ltEntry)) return;   // inzwischen ausgeblendet/entfernt
            // runSteps setzt den Anfangszustand sofort (vor dem nächsten Bild) - erst dann wieder sichtbar machen
            const done = runSteps(el[0], anim.show, 750, currentDesign);
            el[0].style.visibility = '';
            await done;
        } else {
            await animate(el[0], { opacity: [0, 1], duration: 750, ease: 'outQuad' });
        }
    } catch (err) {
        console.error("[ENGINE] Animation error:", err);
    } finally {
        pendingIds.delete(keyOf(item));
    }
}

// Bilder (Logo, Bild) in einem neuen Element: fertig, sobald alle geladen sind (oder nicht geladen werden können),
// spätestens nach maxMs. more: weitere Arbeiten, auf die gewartet wird (z. B. das Bild der Box zeichnen)
function imagesReady(root, maxMs, more = []) {
    const pending = Array.from(root.querySelectorAll('img')).filter((img) => !img.complete);
    if (!pending.length && !more.length) return Promise.resolve();
    const loaded = Promise.all(pending.map((img) => new Promise((res) => {
        img.addEventListener('load', res, { once: true });
        img.addEventListener('error', res, { once: true });
    })).concat(more));
    return Promise.race([loaded, new Promise((res) => setTimeout(res, maxMs))]);
}

// Bild als Box (PNG): zeichnet die Ausgabe selbst auf eine Zeichenfläche in der Box (box-image-canvas.js) -
// sonst blieben in Vorschauen feine Linien an den Grenzen der Bildteile stehen
const boxImageFor = (root, design) => setupBoxImage(root && root.querySelector('.bauchbinde-box'), design);


// Element entfernen
function removeInstance(lt) {
    lt.el.find('.bauchbinde-box').each((_, box) => releaseBoxImage(box));
    lt.el.remove();
}

async function hideElements(elements, skipTracking = false) {
    // Add to hiding list so stopAll can find them
    if (!skipTracking) {
        hidingLowerthirds.push(...elements);
    }

    const hidePromises = elements.map(async (lt) => {
        try {
            const anim = currentAnimation;
            if (anim && anim.type === 'structured' && anim.hide && anim.hide.length > 0) {
                await runSteps(lt.el[0], anim.hide, 500, currentDesign);
            } else {
                await animate(lt.el[0], { opacity: 0, duration: 500, ease: 'outQuad' });
            }
        } catch (e) {
            console.error("[ENGINE] Hide animation error:", e);
        } finally {
            removeInstance(lt);
            if (lt.key) pendingIds.delete(lt.key);
            // Remove from hiding list
            const idx = hidingLowerthirds.indexOf(lt);
            if (idx !== -1) hidingLowerthirds.splice(idx, 1);
        }
    });
    await Promise.all(hidePromises);
}

async function fadeOutAll() {
    // Normal fade out with animation
    const currentActive = [...activeLowerthirds];
    activeLowerthirds = [];
    // Safety: Clear pending IDs if we are fading out all
    if (currentActive.length === 0) pendingIds.clear(); 
    await hideElements(currentActive);
}

function cancelAll() {
    // Immediately remove all elements without animation
    const allElements = [...activeLowerthirds, ...hidingLowerthirds];
    activeLowerthirds = [];
    hidingLowerthirds = [];
    pendingIds.clear();
    allElements.forEach(lt => removeInstance(lt));
}

export function initEngine(mode) {
    currentMode = mode;
    console.log("[ENGINE] init mode: " + mode + ", IPC: " + (!!ipc));

    const socket = io();
    // Vorschau-Modus (Seiten Gestaltung/Animation): übernimmt Gestaltung und Animation wie jede Ausgabe,
    // zeigt aber nur, was die Oberfläche ihr schickt - nie das Live-Geschehen, und nichts davon geht auf Sendung.
    const isPreview = mode === 'preview';

    const setupListeners = (bus, isIpc = false) => {
        const on = isIpc ? (ev, cb) => bus.on(ev, (e, d) => cb(d)) : (ev, cb) => bus.on(ev, cb);

        on('update-css', (d) => updateCSS(d));
        on('update-js', (d) => updateJS(d));
        on('ui-lang', (d) => setUiLang(d));
        if (isPreview) return;
        on('test-pattern', (d) => showTestPattern(!!(d && d.pgm)));
        on('show-lowerthird', (d) => playLowerthird(d));
        on('hide-lowerthird', () => fadeOutAll());
        on('cancel-lowerthird', () => cancelAll());
        on('status-update', (d) => handleStatusUpdate(d));
    };

    if (ipc) {
        setupListeners(ipc, true);
        ipc.on('kill-playout', () => { location.reload(); });
        ipc.send('request-state');
    } else {
        socket.on('connect', () => {
            console.log("[ENGINE] Socket connected, requesting state...");
            socket.emit('request-state');
        });
        setupListeners(socket, false);
    }

    if (isPreview) setupPreviewCommands();
}

// ---------- Testbild ----------
// Deckt die ganze Ausgabe ab und sagt in großer Schrift, welcher Ausgang das ist
// (z. B. "BAUCHBINDER LUMA-KEY"), damit man am Mischer sieht, was wo ankommt.
// Farbbalken, Raster, Kreis, sichere Bereiche
// Sprache der Oberfläche (für die Beschriftung des Testbilds)
let uiLang = 'de';
let lastPattern = null;
function setUiLang(code) {
    const next = code === 'en' ? 'en' : 'de';
    if (next === uiLang) return;
    uiLang = next;
    if (lastPattern) { showTestPattern(false); showTestPattern(true); }
}
function showTestPattern(on) {
    lastPattern = on;
    let el = document.getElementById('bb-testbild');
    if (!on) { if (el) el.remove(); return; }
    const en = uiLang === 'en';
    const kind = document.body.classList.contains('luma') ? 'LUMA-KEY' : (en ? 'BROWSER SOURCE' : 'BROWSER-QUELLE');
    const signal = en ? 'OUTPUT' : 'AUSGABE';
    const isKey = false;
    const ink = isKey ? '#000' : '#fff';
    const bars = ['#C0C0C0', '#C0C000', '#00C0C0', '#00C000', '#C000C0', '#C00000', '#0000C0'];
    const bg = isKey ? '#fff' : 'linear-gradient(90deg,' + bars.map((c, i) => c + ' ' + (i * 100 / 7).toFixed(2) + '% ' + ((i + 1) * 100 / 7).toFixed(2) + '%').join(',') + ')';
    const grid = isKey ? 'rgba(0,0,0,0.35)' : 'rgba(255,255,255,0.35)';
    if (!el) {
        el = document.createElement('div');
        el.id = 'bb-testbild';
        document.body.insertBefore(el, document.body.firstChild);
        const container = document.getElementById('bauchbinde-container');
        if (container) { container.style.zIndex = '1'; }
    }
    // unter den Bauchbinden: eingeblendete Bauchbinden liegen sichtbar über dem Testbild
    el.setAttribute('style', 'position:fixed;inset:0;z-index:0;pointer-events:none;overflow:hidden;font-family:Inter,Helvetica,Arial,sans-serif;');
    el.innerHTML =
        '<div style="position:absolute;inset:0 0 25% 0;background:' + bg + ';"></div>' +
        '<div style="position:absolute;left:0;right:0;bottom:0;height:25%;background:' + (isKey ? '#fff' : 'linear-gradient(90deg,#000,#fff)') + ';"></div>' +
        '<div style="position:absolute;inset:0;background-image:linear-gradient(' + grid + ' 1px,transparent 1px),linear-gradient(90deg,' + grid + ' 1px,transparent 1px);background-size:5vw 5vw;background-position:center;"></div>' +
        // sichere Bereiche: Handlung 93 %, Titel 90 %
        '<div style="position:absolute;inset:3.5%;border:2px dashed ' + ink + ';opacity:0.7;"></div>' +
        '<div style="position:absolute;inset:5%;border:2px solid ' + ink + ';opacity:0.9;"></div>' +
        '<div style="position:absolute;left:50%;top:50%;width:62vh;height:62vh;transform:translate(-50%,-50%);border:3px solid ' + ink + ';border-radius:50%;"></div>' +
        '<div style="position:absolute;left:50%;top:0;bottom:0;width:2px;margin-left:-1px;background:' + ink + ';opacity:0.6;"></div>' +
        '<div style="position:absolute;top:50%;left:0;right:0;height:2px;margin-top:-1px;background:' + ink + ';opacity:0.6;"></div>' +
        '<div style="position:absolute;left:50%;top:50%;transform:translate(-50%,-50%);padding:2.2vh 3.4vh;background:' + (isKey ? '#fff' : '#000') + ';border:3px solid ' + ink + ';text-align:center;color:' + ink + ';white-space:nowrap;">' +
            '<div style="font-size:6.2vh;font-weight:800;letter-spacing:0.06em;line-height:1.1;">BAUCHBINDER ' + kind + '</div>' +
            '<div style="font-size:3.2vh;font-weight:600;letter-spacing:0.12em;margin-top:1.2vh;">' + signal + '</div>' +
            '<div class="bb-testbild-size" style="font-size:2.2vh;font-weight:500;letter-spacing:0.08em;margin-top:1vh;opacity:0.8;"></div>' +
        '</div>';
    const size = el.querySelector('.bb-testbild-size');
    if (size) size.textContent = window.innerWidth + ' × ' + window.innerHeight + ' PX';
}
window.addEventListener('resize', () => {
    const size = document.querySelector('#bb-testbild .bb-testbild-size');
    if (size) size.textContent = window.innerWidth + ' × ' + window.innerHeight + ' PX';
});

// Befehle der Oberfläche an die Vorschau (per postMessage vom umgebenden Fenster)
function setupPreviewCommands() {
    window.addEventListener('message', (event) => {
        if (event.source !== window.parent) return;
        previewCommand(event.data);
    });
    // nachgeladene Schriften ändern die Größe der Box
    if (document.fonts && document.fonts.addEventListener) document.fonts.addEventListener('loadingdone', reportPreviewBox);
    window.addEventListener('load', reportPreviewBox, true);
    if (window.parent && window.parent !== window) window.parent.postMessage({ bbPreviewReady: true }, '*');
}

let testRun = 0;
async function previewCommand(msg) {
    if (!msg || typeof msg !== 'object' || !msg.bbPreview) return;

    if (msg.bbPreview === 'set' && msg.item) {
        // Beispiel-Bauchbinde ohne Animation anzeigen
        testRun++;
        playLowerthird(msg.item, { instant: true });
    } else if (msg.bbPreview === 'test' && msg.item) {
        // Animation vorführen: ausblenden, kurze Pause, wieder einblenden
        const run = ++testRun;
        await fadeOutAll();
        await new Promise(r => setTimeout(r, 300));
        if (run === testRun) playLowerthird(msg.item);
    } else if (msg.bbPreview === 'show' && msg.item) {
        // Einblenden vorführen: immer von vorn, auch wenn schon etwas zu sehen ist
        testRun++;
        cancelAll();
        playLowerthird(msg.item);
    } else if (msg.bbPreview === 'hide') {
        testRun++;
        fadeOutAll();
    } else if (msg.bbPreview === 'cancel') {
        testRun++;
        cancelAll();
    } else if (msg.bbPreview === 'css' && typeof msg.css === 'string') {
        // Gestaltungs-Änderung sofort zeigen (die vollständige Gestaltung kommt kurz danach über den normalen Weg)
        updateCSS({ ...(currentDesign || {}), unifiedCss: msg.css });
    } else if (msg.bbPreview === 'design' && msg.design) {
        // ganze Gestaltung zeigen (z. B. Vorschaubild einer Vorlage)
        updateCSS(msg.design);
        reportPreviewBox();
    } else if (msg.bbPreview === 'js' && msg.animation) {
        updateJS(msg.animation);
    } else if (msg.bbPreview === 'sampleLogo') {
        // Beispiel-Logo ein/aus (wirkt nur, solange die Gestaltung kein eigenes Logo hat)
        previewSampleLogo = typeof msg.src === 'string' && msg.src.startsWith('data:image/') ? msg.src : null;
        activeLowerthirds.forEach((lt) => {
            if (lt.showGlobalLogo === false) return;
            setLogo(lt.el, logoOf());
        });
        reportPreviewBox();
    }
}
