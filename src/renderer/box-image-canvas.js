// ---------- Bild als Box (PNG) auf einer Zeichenfläche ----------
// Das CSS (css-utils, buildCss: border-image an ::before/::after) zeichnet die neun Teile des Bildes einzeln. In
// verkleinerten oder vergrößerten Ansichten (Vorschau, „Nah dran“, Vorschaubilder, Bildschirm-Skalierung) liegen ihre
// Grenzen zwischen zwei Pixeln - dort blieben feine Linien stehen (links/rechts verdeckt sie der weiche Übergang,
// oben/unten nicht). Darum wird das Bild auf eine Zeichenfläche hinter dem Inhalt der Box gezeichnet: gleiche
// Aufteilung, gleiche Größen und gleicher weicher Übergang wie im CSS, aber die Teile liegen Pixel an Pixel.
// Solange die Zeichenfläche zeichnet, hat die Box die Klasse bb-boximg-on und das CSS-Bild bleibt aus (BOX_IMAGE_CANVAS_CSS).
// Benutzt von der Ausgabe (playout-engine.js) und den Vorschaubildern (DesignThumb.vue).
import { boxImageOf, boxImageSlices, boxImageSoft } from './css-utils.js';

export const BOX_IMAGE_CANVAS_CSS = '.bauchbinde-box.bb-boximg-on::before, .bauchbinde-box.bb-boximg-on::after { display: none !important; }\n';

const cache = new Map();          // Bildquelle -> Promise<geladenes Bild | null>
function loadPicture(src) {
    if (!cache.has(src)) {
        cache.set(src, new Promise((res) => {
            const pic = new Image();
            pic.onload = () => Promise.resolve(pic.decode ? pic.decode().catch(() => {}) : null).then(() => res(pic));
            pic.onerror = () => res(null);
            pic.src = src;
        }));
        if (cache.size > 6) cache.delete(cache.keys().next().value);   // nur die letzten Bilder behalten
    }
    return cache.get(src);
}

// Zeichenfläche der Box anlegen, zeichnen und bei jeder Größenänderung der Box neu zeichnen - oder entfernen, wenn die
// Gestaltung kein Bild als Box hat. Antwort: Promise, erfüllt sobald gezeichnet (oder nichts zu tun ist).
// opts.unit: Pixel je „vh“ des CSS (Standard: 1 % der Fensterhöhe; Vorschaubilder rechnen mit ihrer Bühne)
// opts.res: Auflösung im Verhältnis zu den Bildschirmpunkten (Standard 1; in Fenstern der App, die die Ausgabe
//           als Vorschau zeigen, 2 - die Vorschau wird oft vergrößert)
export function setupBoxImage(box, design, opts = {}) {
    if (!box) return Promise.resolve();
    const img = boxImageOf(design && design.white);
    const state = box.__bbBoxImg || (box.__bbBoxImg = { token: 0, ro: null, pic: null, design: null, canvas: null, opts: null });
    const token = ++state.token;
    if (!img) {
        releaseBoxImage(box);
        return Promise.resolve();
    }
    state.design = design;
    state.opts = opts;
    return loadPicture(img.src).then((pic) => {
        if (token !== state.token || !box.isConnected) return;
        if (!pic) { box.classList.remove('bb-boximg-on'); return; }   // nicht ladbar: beim CSS-Bild bleiben
        state.pic = pic;
        if (!state.canvas) {
            const canvas = document.createElement('canvas');
            // ohne Zeichenfläche (sehr alte Umgebung, Testumgebung): beim CSS-Bild bleiben
            if (!canvas.getContext || !canvas.getContext('2d')) return;
            canvas.className = 'bb-boximg';
            canvas.style.cssText = 'position:absolute;left:0;top:0;width:100%;height:100%;z-index:-1;pointer-events:none;display:block;margin:0;padding:0;border:0;';
            box.insertBefore(canvas, box.firstChild);
            state.canvas = canvas;
        }
        if (!drawBoxImage(box, state)) return;
        box.classList.add('bb-boximg-on');
        if (!state.ro && typeof ResizeObserver !== 'undefined') {
            state.ro = new ResizeObserver(() => { if (state.pic && state.canvas && !drawBoxImage(box, state)) box.classList.remove('bb-boximg-on'); });
            state.ro.observe(box);
        }
    });
}

// Zeichenfläche entfernen (Gestaltung ohne Bild als Box, Bauchbinde wird entfernt)
export function releaseBoxImage(box) {
    const state = box && box.__bbBoxImg;
    if (!state) return;
    state.token++;
    if (state.ro) { state.ro.disconnect(); state.ro = null; }
    if (state.canvas) state.canvas.remove();
    state.canvas = null;
    state.pic = null;
    box.classList.remove('bb-boximg-on');
}

// Antwort: true = gezeichnet (oder Box gerade ohne Größe), false = ging nicht (dann zeigt das CSS das Bild)
function drawBoxImage(box, state) {
    try {
        paint(box, state);
        return true;
    } catch (e) {
        console.warn('[Bild als Box] Zeichnen nicht möglich:', e && e.message);
        return false;
    }
}

function paint(box, state) {
    const white = state.design && state.design.white;
    const img = boxImageOf(white), pic = state.pic, canvas = state.canvas, opts = state.opts || {};
    if (!img || !pic || !canvas) return;
    const W = box.clientWidth, H = box.clientHeight;
    if (!(W > 0 && H > 0)) return;
    const res = opts.res || ((typeof window !== 'undefined' && window.parent !== window) ? 2 : 1);
    const R = (window.devicePixelRatio || 1) * res;
    const cw = Math.max(1, Math.round(W * R)), ch = Math.max(1, Math.round(H * R));
    if (canvas.width !== cw || canvas.height !== ch) { canvas.width = cw; canvas.height = ch; }
    // Maße wie im CSS (buildCss): „Höhe“ der Box (sonst 10 % der Bildhöhe) = ganze Höhe der Grafik
    const sl = boxImageSlices(img);
    const refH = Number(white.height) > 0 ? Number(white.height) : 10;
    const unit = opts.unit || (window.innerHeight / 100);
    const k = (refH * unit) / sl.h;                               // CSS-Pixel je Bildpunkt
    const bwNum = (px) => Math.round(px * (refH / sl.h) * 1000) / 1000;
    let soft = boxImageSoft(img, sl);
    if (soft && white.fixedWidth && (Number(white.width) || 10) * (16 / 9) < bwNum(sl.l + sl.r + soft.l + soft.r + soft.pl + soft.pr)) soft = null;
    const sx = pic.naturalWidth / sl.w, sy = pic.naturalHeight / sl.h;   // falls das Bild andere Pixelmaße hat
    // neun Teile wie border-image (stretch): Ränder l/r/t/b in Bildpunkten; passen sie nicht in die Box, werden alle
    // gleich verkleinert. Grenzen auf ganze Pixel der Fläche gerundet - die Teile stoßen ohne Lücke aneinander.
    const nine = (cx, l, r, t, b, fill) => {
        let BL = l * k, BR = r * k, BT = t * k, BB = b * k;
        const f = Math.min(1, BL + BR > W ? W / (BL + BR) : 1, BT + BB > H ? H / (BT + BB) : 1);
        BL *= f; BR *= f; BT *= f; BB *= f;
        const xs = [0, Math.round(BL * R), Math.round((W - BR) * R), cw], ys = [0, Math.round(BT * R), Math.round((H - BB) * R), ch];
        const us = [0, l, sl.w - r, sl.w], vs = [0, t, sl.h - b, sl.h];
        cx.imageSmoothingEnabled = true;
        cx.imageSmoothingQuality = 'high';
        for (let j = 0; j < 3; j++) {
            for (let i = 0; i < 3; i++) {
                if (!fill && i === 1 && j === 1) continue;
                const dw = xs[i + 1] - xs[i], dh = ys[j + 1] - ys[j], sw = us[i + 1] - us[i], sh = vs[j + 1] - vs[j];
                if (dw > 0 && dh > 0 && sw > 0 && sh > 0) cx.drawImage(pic, us[i] * sx, vs[j] * sy, sw * sx, sh * sy, xs[i], ys[j], dw, dh);
            }
        }
    };
    const ctx = canvas.getContext('2d');
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.globalCompositeOperation = 'source-over';
    ctx.clearRect(0, 0, cw, ch);
    if (!soft) { nine(ctx, sl.l, sl.r, sl.t, sl.b, true); return; }
    // Weicher Übergang links/rechts wie im CSS: gestreckte Mitte (alle Teile) und breitere feste Seiten (ohne Mitte),
    // gegenläufig ausgeblendet und addiert ('lighter' = plus-lighter) - zusammen überall genau das Bild
    const layer = (sideOn, l, r, fill) => {
        const c = document.createElement('canvas');
        c.width = cw; c.height = ch;
        const cx = c.getContext('2d');
        nine(cx, l, r, sl.t, sl.b, fill);
        const g = cx.createLinearGradient(0, 0, cw, 0);
        const stop = (x, cover) => g.addColorStop(Math.min(1, Math.max(0, x / cw)), (cover === sideOn) ? 'rgba(0,0,0,1)' : 'rgba(0,0,0,0)');
        if (soft.l) { stop((sl.l + soft.ml) * k * R, true); stop((sl.l + soft.l) * k * R, false); } else stop(0, false);
        if (soft.r) { stop(cw - (sl.r + soft.r) * k * R, false); stop(cw - (sl.r + soft.mr) * k * R, true); } else stop(cw, false);
        cx.globalCompositeOperation = 'destination-in';
        cx.fillStyle = g;
        cx.fillRect(0, 0, cw, ch);
        return c;
    };
    ctx.drawImage(layer(false, sl.l, sl.r, true), 0, 0);
    ctx.globalCompositeOperation = 'lighter';
    ctx.drawImage(layer(true, sl.l + soft.l + soft.pl, sl.r + soft.r + soft.pr, false), 0, 0);
    ctx.globalCompositeOperation = 'source-over';
}
