<template>
  <div ref="host" class="bb-thumb" aria-hidden="true"></div>
</template>

<script setup>
// Kleines Vorschaubild einer Gestaltung (für die Vorlagen).
// Die Bauchbinde wird mit demselben CSS wie in der Ausgabe aufgebaut, in voller Größe (1920x1080)
// gerechnet und dann so verkleinert und verschoben, dass die Box gut lesbar im Bild sitzt.
// Ein abgeschirmter Bereich (Shadow DOM) sorgt dafür, dass die Oberfläche der App das Bild nicht beeinflusst.
import { ref, watch, onMounted, onBeforeUnmount } from 'vue';
import { buildCss, boxImageVarCss } from '../css-utils.js';
import { setupBoxImage, releaseBoxImage, BOX_IMAGE_CANVAS_CSS } from '../box-image-canvas.js';
import { normalizeDesign } from '../design-model.js';
import { SAMPLE_PHOTO } from '../sample-media.js';

const props = defineProps({
    design: { type: Object, required: true },
    logo: { type: String, default: '' },
    photo: { type: Boolean, default: false },   // Beispiel-Foto zeigen (Vorlagen für Bauchbinden mit Bild)
    name: { type: String, default: 'Max Mustermann' },
    title: { type: String, default: 'Beispiel-Titel' }
});


const BASE_CSS = `
:host { display: block; }
.stage { position: absolute; left: 0; top: 0; width: 1920px; height: 1080px; transform-origin: 0 0; container-type: size; }
.bauchbinde { position: absolute; width: 100%; left: 0; display: flex; }
.bauchbinde-box { display: inline-flex; flex-direction: row; flex-wrap: nowrap; align-items: center; justify-content: center; }
.bauchbinde-box img, .logo-outer { object-fit: contain; flex-shrink: 0; }
.text { flex-grow: 1; flex-shrink: 1; min-width: 0; }
h1, h2 { margin: 0; padding: 0; }
.accent, .accent-outer { display: none; position: absolute; pointer-events: none; }
.bauchbinde-group, .bauchbinde-frame { display: contents; }
`;

const host = ref(null);
let shadow = null;
let stage = null;
let resizeObserver = null;
let thumbBox = null;   // Box des aktuellen Bildes (Bild als Box wird auf eine Zeichenfläche gezeichnet)

const el = (tag, className, text) => {
    const node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
};

const build = () => {
    if (!shadow) return;
    const design = normalizeDesign(JSON.parse(JSON.stringify({ ...props.design, logo: undefined, unifiedCss: undefined })));
    const style = document.createElement('style');
    style.textContent = BASE_CSS + BOX_IMAGE_CANVAS_CSS + buildCss(design, { unitW: 'cqw', unitH: 'cqh' }) + boxImageVarCss(design);

    stage = el('div', 'stage');
    const root = el('div', 'bauchbinde');
    const group = el('div', 'bauchbinde-group');   // wie in der Ausgabe: hält ein Logo neben der Box
    const frame = el('div', 'bauchbinde-frame');   // Bezug für eine Akzentlinie außen neben der Box
    const box = el('div', 'bauchbinde-box');
    box.appendChild(el('div', 'accent'));
    if (props.logo) {
        ['logo-outer', 'logo'].forEach((cls) => {
            const img = el('img', cls);
            img.src = props.logo;
            img.alt = '';
            img.addEventListener('load', fit);
            (cls === 'logo' ? box : group).appendChild(img);
        });
    }
    if (props.photo) {
        const img = el('img', 'image');
        img.src = SAMPLE_PHOTO;
        img.alt = '';
        img.addEventListener('load', fit);
        box.appendChild(img);
    }
    const text = el('div', 'text');
    text.appendChild(el('h1', '', props.name));
    text.appendChild(el('h2', '', props.title));
    box.appendChild(text);
    frame.appendChild(box);
    frame.appendChild(el('div', 'accent-outer'));
    group.appendChild(frame);
    root.appendChild(group);
    stage.appendChild(root);

    shadow.replaceChildren(style, stage);
    fit();
    // Bild als Box: auf einer Zeichenfläche statt mit dem CSS-Bild - verkleinert blieben sonst feine Linien zwischen den
    // Bildteilen stehen. Bühne 1080 px hoch: 1 % der Höhe = 10,8 px; das Vorschaubild ist klein, halbe Auflösung genügt.
    if (thumbBox) releaseBoxImage(thumbBox);
    thumbBox = box;
    setupBoxImage(box, design, { unit: 10.8, res: 0.5 });
};

// Ausschnitt wählen: Der Name ist in jedem Vorschaubild etwa gleich groß, die Box sitzt mittig.
// Passt die Box so nicht ins Bild (z. B. ein Balken über die ganze Breite), rückt der Text in die Mitte
// und die Box wird an den Seiten angeschnitten.
const fit = () => {
    if (!stage || !host.value) return;
    const width = host.value.clientWidth;
    const height = host.value.clientHeight;
    if (!width || !height) return;
    const box = stage.querySelector('.bauchbinde-box');
    const h1 = stage.querySelector('h1');
    const h2 = stage.querySelector('h2');
    if (!box || !h1) return;

    stage.style.transform = 'none';
    const origin = stage.getBoundingClientRect();
    const boxRect = box.getBoundingClientRect();
    if (!boxRect.width || !boxRect.height) return;
    // sichtbare Teile außerhalb der Box (Logo, Akzentlinie daneben) gehören mit ins Bild
    const shown = (node) => node && getComputedStyle(node).display !== 'none' && node.getBoundingClientRect().width > 0;
    const outside = [...stage.querySelectorAll('.logo-outer, .accent-outer')].filter(shown).map((n) => n.getBoundingClientRect());
    const b = outside.reduce((u, r) => {
        const left = Math.min(u.left, r.left), top = Math.min(u.top, r.top), right = Math.max(u.right, r.right), bottom = Math.max(u.bottom, r.bottom);
        return { left, top, right, bottom, width: right - left, height: bottom - top };
    }, { left: boxRect.left, top: boxRect.top, right: boxRect.right, bottom: boxRect.bottom, width: boxRect.width, height: boxRect.height });

    // tatsächliche Ausdehnung der Schrift (nicht der Zeilen, die oft die ganze Box füllen) - samt Logo, damit es nie abgeschnitten wird
    const range = document.createRange();
    const rects = [h1, h2].filter(Boolean).map((node) => { range.selectNodeContents(node); return range.getBoundingClientRect(); }).filter((r) => r.width > 0);
    [...stage.querySelectorAll('img.logo, img.logo-outer, img.image, .accent')].filter(shown).forEach((img) => rects.push(img.getBoundingClientRect()));
    const left = Math.min(...rects.map((r) => r.left), b.right);
    const right = Math.max(...rects.map((r) => r.right), b.left);

    const fontPx = parseFloat(getComputedStyle(h1).fontSize) || 54;
    let scale = Math.min((width * 0.085) / fontPx, (height * 0.84) / b.height);
    let cx = b.left - origin.left + b.width / 2;
    const fullFit = (width * 0.94) / b.width;
    if (b.width * scale > width * 0.94 && fullFit >= scale * 0.55) {
        // Box passt mit etwas kleinerer Schrift ganz ins Bild: lieber ganz zeigen (z. B. ein Verlauf, der rechts ausläuft)
        scale = fullFit;
    } else if (rects.length && b.width * scale > width * 0.94) {
        // Die Box ist breiter als das Vorschaubild: möglichst die Kante zeigen, an der der Text sitzt
        // (dort liegen Akzentlinie und Innenabstand). Dafür darf das Bild etwas kleiner werden.
        const spanLeft = right - b.left;      // linke Boxkante bis Textende
        const spanRight = b.right - left;     // Textanfang bis rechte Boxkante
        const span = Math.min(spanLeft, spanRight);
        const needed = (width * 0.94) / span;
        if (needed < scale && needed >= scale * 0.8) scale = needed;
        const visible = width / scale;        // sichtbare Breite, in Pixeln der Ausgabe
        if (span <= visible * 0.94 + 1) {
            // sitzt die Box am Bildrand, bleibt sie auch im Vorschaubild am Rand
            if (spanLeft <= spanRight) cx = b.left - origin.left - Math.min(visible * 0.03, Math.max(0, b.left - origin.left)) + visible / 2;
            else cx = b.right - origin.left + Math.min(visible * 0.03, Math.max(0, origin.right - b.right)) - visible / 2;
        } else {
            cx = (left + right) / 2 - origin.left;
        }
    }
    // Logo und Text müssen immer ganz zu sehen sein: sonst etwas kleiner und auf sie ausgerichtet
    if (rects.length) {
        const contentW = right - left;
        if (contentW * scale > width * 0.94) {
            scale = (width * 0.94) / contentW;
            cx = (left + right) / 2 - origin.left;
        } else {
            const half = width / scale / 2;
            const lo = left - origin.left - width * 0.03 / scale, hi = right - origin.left + width * 0.03 / scale;
            if (cx - half > lo) cx = lo + half;
            if (cx + half < hi) cx = hi - half;
        }
    }
    const cy = b.top - origin.top + b.height / 2;
    stage.style.transform = `translate(${Math.round(width / 2 - cx * scale)}px, ${Math.round(height / 2 - cy * scale)}px) scale(${scale})`;
};

onMounted(() => {
    shadow = host.value.attachShadow({ mode: 'open' });
    build();
    if (typeof ResizeObserver !== 'undefined') {
        resizeObserver = new ResizeObserver(fit);
        resizeObserver.observe(host.value);
    }
    // nachgeladene Schriften ändern die Größe der Box
    if (document.fonts && document.fonts.addEventListener) document.fonts.addEventListener('loadingdone', fit);
});

onBeforeUnmount(() => {
    if (resizeObserver) resizeObserver.disconnect();
    if (thumbBox) releaseBoxImage(thumbBox);
    if (document.fonts && document.fonts.removeEventListener) document.fonts.removeEventListener('loadingdone', fit);
});

watch(() => [props.design, props.logo, props.photo, props.name, props.title], build);
</script>
