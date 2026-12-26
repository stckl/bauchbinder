// Hausvorlagen: mitgelieferte Gestaltungen als Ausgangspunkt.
// Jede Vorlage beschreibt nur die Abweichungen vom Anfangszustand. Sie benutzen ausschließlich
// mitgelieferte oder überall vorhandene Schriften, damit sie auf jedem Computer gleich aussehen.
//
// Felder einer Vorlage:
//   id, name, note  - Kennung, Name und ein Satz Beschreibung
//   group           - Gruppe für den Filter über der Galerie (siehe HOUSE_GROUPS)
//   anim            - Kennung der fertigen Animation, die gut dazu passt (siehe animation-presets.js)
//   photo           - true: das Vorschaubild zeigt ein Beispiel-Foto (Vorlagen für Bauchbinden mit Bild)
//   design          - die Gestaltung selbst
import { designFrom } from './design-model.js';

export const HOUSE_GROUPS = [
    { id: 'schlicht', label: 'Schlicht' },
    { id: 'linie', label: 'Mit Linie' },
    { id: 'verlauf', label: 'Verlauf' },
    { id: 'form', label: 'Form & Muster' },
    { id: 'geteilt', label: 'Name & Titel getrennt' },
    { id: 'balken', label: 'Balken & News' },
    { id: 'logo', label: 'Logo & Foto' }
];

const INK = 'rgba(15, 17, 19, 1)';
const WHITE = 'rgba(255, 255, 255, 1)';
const AMBER = 'rgba(255, 176, 32, 1)';
const RED = 'rgba(229, 57, 53, 1)';
const CLEAR = 'rgba(0, 0, 0, 0)';

const noPadding = { paddingTop: 0, paddingRight: 0, paddingBottom: 0, paddingLeft: 0 };
// Reihenfolge in der Box (ohne Angabe: Logo, Bild, Text)
const ORDER_PHOTO_FIRST = [
    { id: '.image', name: 'Bild (Bauchbinde)', alignSelf: 'auto' },
    { id: '.text', name: 'Text', alignSelf: 'auto' },
    { id: '.logo', name: 'Bild (Global)', alignSelf: 'auto' }
];
const ORDER_TEXT_FIRST = [
    { id: '.text', name: 'Text', alignSelf: 'auto' },
    { id: '.logo', name: 'Bild (Global)', alignSelf: 'auto' },
    { id: '.image', name: 'Bild (Bauchbinde)', alignSelf: 'auto' }
];
// Größe von Logo und Bild passend zur Höhe des Textes (in % der Bildhöhe), damit die Box nicht unnötig hoch wird
// ---------- Hilfen für schräge Kanten (als Verlauf mit hartem Übergang) ----------
// Überlappung von Box und Akzentlinie außen (in % der Bildhöhe), damit dazwischen nie eine Haarlinie bleibt
const SEAM = -0.12;
// Breite des Übergangs an einer harten Kante: ein Hauch weich, damit schräge Kanten glatt aussehen
const EDGE = 1.5;
const round1 = (v) => Math.round(v * 10) / 10;
// Schräge Kante in einem Rechteck (w breit, h hoch, gleiche Einheit): oben bei x = top, unten bei x = bottom.
// Liefert Winkel und Lage für den Verlauf – links der Kante liegt Farbe 1, rechts Farbe 2.
const slant = (w, h, top, bottom) => {
    const len = Math.hypot(h, top - bottom), ux = h / len, uy = (top - bottom) / len;
    const angle = (Math.atan2(ux, -uy) * 180) / Math.PI;
    const mid = 50 + (((top - w / 2) * ux - (h / 2) * uy) / (Math.abs(w * ux) + Math.abs(h * uy))) * 100;
    return { angle: round1(angle), mid: round1(mid) };
};
// Schräges Ende plus ein abgesetzter schräger Streifen: vier gleich breite Bänder (Fläche, Lücke, Streifen, nichts).
// h: Höhe der Box, angle: Richtung des Verlaufs (90 = senkrechte Kante, größer = schräger). Liefert Dicke und Verlauf.
const slashEnd = (h, angle, gradient) => {
    const t = ((angle - 90) * Math.PI) / 180, ux = Math.cos(t), uy = Math.sin(t);
    const over = h * Math.tan(t);                 // so weit steht die Kante oben über
    const w = 3 * over + 0.5;
    const p1 = 0.5 + ((over - w / 2) * ux - (h / 2) * uy) / (w * ux + h * uy);
    return { thickness: round1(w), gradient: { ...gradient, angle, mid: round1(100 * p1 + 25) } };
};
const media = (height, extra = {}) => ({ logoStyle: { height, ...extra.logo }, imageStyle: { height, ...extra.image } });

export const HOUSE_PRESETS = [
    // ================= Schlicht =================
    {
        id: 'standard', group: 'schlicht', anim: 'sanft',
        name: 'Standard',
        note: 'Helle Box, schlichte Schrift',
        design: designFrom({})
    },
    {
        id: 'premium-schwarz', group: 'schlicht', anim: 'linie-text',
        name: 'Premium Schwarz',
        note: 'Schwarze Fläche, weite Laufweite, feine helle Linie',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(0, 0, 0, 0.88)', bgMode: 'solid', paddingTop: 2, paddingRight: 4, paddingBottom: 2.4, paddingLeft: 4 },
            accent: { enabled: true, side: 'bottom', thickness: 0.2, length: 24, align: 'start', color: 'rgba(255, 255, 255, 0.9)', bgMode: 'solid' },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '600', fontsize: 4, color: WHITE, letterSpacing: 0.03 },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', texttransform: 'uppercase', fontsize: 1.8, color: 'rgba(200, 200, 200, 1)', letterSpacing: 0.24, marginTop: 0.9 },
            ...media(6)
        })
    },
    {
        id: 'premium-hell', group: 'schlicht', anim: 'akzent',
        name: 'Premium Hell',
        note: 'Weiße Fläche, schwarze Schrift, dünne Kante links',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(255, 255, 255, 0.97)', bgMode: 'solid', paddingTop: 1.8, paddingRight: 3.6, paddingBottom: 1.8, paddingLeft: 3.2 },
            accent: { enabled: true, side: 'left', thickness: 0.3, length: 100, align: 'center', color: 'rgba(0, 0, 0, 1)', bgMode: 'solid' },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '600', fontsize: 3.9, color: 'rgba(0, 0, 0, 1)', letterSpacing: 0.01 },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', texttransform: 'uppercase', fontsize: 1.8, color: 'rgba(90, 90, 90, 1)', letterSpacing: 0.2, marginTop: 0.8 },
            ...media(6)
        })
    },
    {
        id: 'konzernblau', group: 'schlicht', anim: 'sanft',
        name: 'Konzernblau',
        note: 'Dunkelblaue Fläche, heller Titel – klassisch und ruhig',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(0, 30, 80, 0.95)', bgMode: 'solid', borderradius: 2, paddingTop: 1.8, paddingRight: 3.4, paddingBottom: 1.8, paddingLeft: 3.4 },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 4.1, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', fontsize: 2.5, color: 'rgba(130, 190, 255, 1)', marginTop: 0.5 },
            ...media(6.6)
        })
    },
    {
        id: 'graphit', group: 'schlicht', anim: 'zoom',
        name: 'Graphit',
        note: 'Dezenter dunkler Verlauf, schmale Schrift',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(52, 56, 62, 0.95)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 90, color2: 'rgba(24, 26, 30, 0.95)', mid: 50, soft: 100 },
                borderradius: 4, paddingTop: 1.6, paddingRight: 3.4, paddingBottom: 1.6, paddingLeft: 3.2
            },
            h1: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 4, color: WHITE, letterSpacing: 0.03 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '400', fontsize: 2.5, color: 'rgba(200, 205, 210, 1)', marginTop: 0.3 },
            ...media(6.4)
        })
    },
    {
        id: 'rahmen', group: 'schlicht', anim: 'wipe',
        name: 'Rahmen',
        note: 'Durchsichtige Box mit feiner Kontur',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(0, 0, 0, 0.35)', bgMode: 'solid', borderStyle: 'solid', borderWidth: 3, borderColor: WHITE,
                paddingTop: 1.6, paddingRight: 3, paddingBottom: 1.6, paddingLeft: 3
            },
            h1: { fontfamily: 'Oswald, sans-serif', fontweight: '500', texttransform: 'uppercase', fontsize: 4.4, color: WHITE, letterSpacing: 0.04 },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', fontsize: 2.4, color: 'rgba(255, 255, 255, 0.9)', marginTop: 0.5 },
            ...media(6.6)
        })
    },
    {
        id: 'glas', group: 'schlicht', anim: 'fade',
        name: 'Glas',
        note: 'Halbdurchsichtige helle Fläche mit feiner Kontur und weichen Ecken',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(255, 255, 255, 0.16)', bgMode: 'solid', borderradius: 18, cornerShape: 'squircle',
                borderStyle: 'solid', borderWidth: 1, borderColor: 'rgba(255, 255, 255, 0.5)',
                paddingTop: 1.8, paddingRight: 3.6, paddingBottom: 1.8, paddingLeft: 3.6
            },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '600', fontsize: 4, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', fontsize: 2.4, color: 'rgba(255, 255, 255, 0.88)', marginTop: 0.4 },
            ...media(6.2)
        })
    },
    {
        id: 'podium', group: 'schlicht', anim: 'mitte',
        name: 'Podium',
        note: 'Mittig unten, dunkle Fläche, Text zentriert',
        design: designFrom({
            container: { bottom: { enabled: true, value: 7 } },
            white: { width: 0, left: 0, divalign: 1, textalign: 1, color: 'rgba(15, 17, 19, 0.9)', bgMode: 'solid', borderradius: 4, paddingTop: 1.6, paddingRight: 4, paddingBottom: 1.8, paddingLeft: 4 },
            accent: { enabled: true, side: 'bottom', thickness: 0.3, length: 30, align: 'center', color: 'rgba(255, 255, 255, 0.8)', bgMode: 'solid' },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '600', fontsize: 3.9, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', fontsize: 2.3, color: 'rgba(255, 255, 255, 0.8)', marginTop: 0.4 },
            ...media(6.2)
        })
    },
    {
        id: 'ecke-oben', group: 'schlicht', anim: 'slideright', reworked: true,
        name: 'Ecke oben',
        note: 'Oben rechts im Bild, kompakt – lässt unten Platz',
        design: designFrom({
            container: { top: { enabled: true, value: 6 }, bottom: { enabled: false, value: 7 } },
            white: { width: 0, left: 4, divalign: 2, textalign: 2, color: 'rgba(15, 17, 19, 0.88)', bgMode: 'solid', borderradius: 4, paddingTop: 1.3, paddingRight: 2.6, paddingBottom: 1.4, paddingLeft: 2.6 },
            accent: { enabled: true, side: 'right', thickness: 0.4, length: 100, align: 'center', color: WHITE, bgMode: 'solid' },
            h1: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 3.3, color: WHITE, letterSpacing: 0.03 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '400', fontsize: 2.1, color: 'rgba(255, 255, 255, 0.82)', marginTop: 0.3 },
            ...media(5.2)
        })
    },
    {
        id: 'gala', group: 'schlicht', anim: 'fade',
        name: 'Gala',
        note: 'Festlich: schwarze Karte mit goldener Kontur und nach innen gewölbten Ecken, mittig',
        design: designFrom({
            container: { bottom: { enabled: true, value: 7 } },
            white: {
                width: 0, left: 0, divalign: 1, textalign: 1, color: 'rgba(10, 10, 12, 0.92)', bgMode: 'solid',
                borderradius: 16, cornerShape: 'scoop', borderStyle: 'solid', borderWidth: 2, borderColor: 'rgba(212, 175, 55, 1)',
                paddingTop: 1.9, paddingRight: 5.4, paddingBottom: 2.1, paddingLeft: 5.4
            },
            h1: { fontfamily: 'Playfair Display, serif', fontweight: '600', fontsize: 4.4, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', texttransform: 'uppercase', fontsize: 1.8, color: 'rgba(226, 194, 96, 1)', letterSpacing: 0.24, marginTop: 0.9 },
            ...media(6.4)
        })
    },
    // ================= Mit Linie =================
    {
        id: 'akzent', group: 'linie', anim: 'akzent',
        name: 'Akzent',
        note: 'Farbige Linie, Text läuft weich ins Bild aus',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(0, 0, 0, 0.66)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 90, color2: 'rgba(0, 0, 0, 0)', mid: 88, soft: 24 },
                paddingTop: 1.5, paddingRight: 16, paddingBottom: 1.5, paddingLeft: 3.4
            },
            accent: { enabled: true, side: 'left', thickness: 0.7, length: 100, align: 'center', color: AMBER, bgMode: 'solid' },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '800', texttransform: 'uppercase', fontsize: 4.3, color: WHITE, letterSpacing: 0.01 },
            h2: { fontfamily: 'Montserrat, sans-serif', fontweight: '500', texttransform: 'uppercase', fontsize: 2.2, color: 'rgba(255, 255, 255, 0.88)', letterSpacing: 0.14, marginTop: 0.7 },
            ...media(6.6)
        })
    },
    {
        id: 'schwebend', group: 'linie', anim: 'akzent', fresh: true,
        name: 'Schwebend',
        note: 'Dunkle Karte, davor schwebt ein Balken mit Farbverlauf',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(17, 24, 39, 0.94)', bgMode: 'solid', borderradius: 8, paddingTop: 1.6, paddingRight: 3.8, paddingBottom: 1.6, paddingLeft: 3.2 },
            accent: {
                enabled: true, side: 'left', place: 'outside', gap: 0.8, thickness: 0.9, length: 100, align: 'center', cornerShape: 'pill',
                color: 'rgba(251, 191, 36, 1)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 180, color2: 'rgba(239, 68, 68, 1)', mid: 50, soft: 100 }
            },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 4.1, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', fontsize: 2.5, color: 'rgba(255, 255, 255, 0.85)', marginTop: 0.45 },
            ...media(6.6)
        })
    },
    {
        id: 'trennlinie', group: 'linie', anim: 'vorhang', fresh: true,
        name: 'Trennlinie',
        note: 'Dunkle Karte, zwischen Name und Titel eine feine farbige Linie',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(12, 18, 30, 0.92)', bgMode: 'solid', borderradius: 6, paddingTop: 1.6, paddingRight: 3.8, paddingBottom: 1.8, paddingLeft: 3.4 },
            // Die Linie ist die Hinterlegung des Namens: durchsichtig mit einer harten, schmalen Kante ganz unten
            h1: {
                fontfamily: 'Montserrat, sans-serif', fontweight: '700', fontsize: 4, color: WHITE,
                backgroundColor: CLEAR, bgMode: 'gradient', bgFit: 'stretch',
                gradient: { type: 'linear', angle: 180, color2: 'rgba(56, 189, 248, 1)', mid: 95.5, soft: 0 },
                paddingBottom: 0.95
            },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', texttransform: 'uppercase', fontsize: 1.9, color: 'rgba(186, 230, 253, 1)', letterSpacing: 0.16, marginTop: 0.85 },
            ...media(6.6)
        })
    },
    {
        id: 'linie', group: 'linie', anim: 'linie-text',
        name: 'Linie',
        note: 'Nur Schrift, darunter ein kurzer farbiger Strich',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, bgMode: 'none', paddingTop: 0, paddingRight: 0, paddingBottom: 1.6, paddingLeft: 0, overflow: 'visible' },
            accent: { enabled: true, side: 'bottom', thickness: 0.6, length: 38, align: 'start', color: RED, bgMode: 'solid' },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '800', texttransform: 'uppercase', fontsize: 4.6, color: WHITE },
            h2: { fontfamily: 'Montserrat, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 2, color: 'rgba(255, 255, 255, 0.9)', letterSpacing: 0.18, marginTop: 0.6 },
            ...media(6.6)
        })
    },
    {
        id: 'keynote', group: 'linie', anim: 'linie-text',
        name: 'Keynote',
        note: 'Ohne Box, großer Name, langer heller Strich links',
        design: designFrom({
            container: { bottom: { enabled: true, value: 9 } },
            white: { width: 0, left: 5, bgMode: 'none', paddingTop: 0.4, paddingRight: 0, paddingBottom: 0.4, paddingLeft: 2.2, overflow: 'visible' },
            accent: { enabled: true, side: 'left', thickness: 0.35, length: 100, align: 'center', color: WHITE, bgMode: 'solid' },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 5, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', fontsize: 2.6, color: 'rgba(255, 255, 255, 0.85)', marginTop: 0.5 },
            ...media(7.4)
        })
    },
    {
        id: 'glanzlinie', group: 'linie', anim: 'linie-text', fresh: true,
        name: 'Glanzlinie',
        note: 'Ohne Box, mittig: Serifenschrift über einer feinen Lichtlinie',
        design: designFrom({
            container: { bottom: { enabled: true, value: 9 } },
            white: { width: 0, left: 0, divalign: 1, textalign: 1, bgMode: 'none', paddingTop: 0, paddingRight: 7, paddingBottom: 1.8, paddingLeft: 7, overflow: 'visible' },
            accent: {
                enabled: true, side: 'bottom', thickness: 0.24, length: 100, align: 'center',
                color: 'rgba(255, 255, 255, 0)', bgMode: 'gradient',
                gradient: { type: 'mirror', angle: 90, color2: 'rgba(255, 255, 255, 1)', mid: 50, soft: 100 }
            },
            h1: { fontfamily: 'Playfair Display, serif', fontweight: '600', fontsize: 5, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', texttransform: 'uppercase', fontsize: 1.9, color: 'rgba(255, 255, 255, 0.9)', letterSpacing: 0.24, marginTop: 0.9 },
            ...media(7)
        })
    },
    {
        id: 'marker', group: 'linie', anim: 'kaskade',
        name: 'Marker',
        note: 'Ohne Box: der Name ist wie mit einem Textmarker unterlegt',
        design: designFrom({
            container: { bottom: { enabled: true, value: 9 } },
            white: { width: 0, left: 5, bgMode: 'none', ...noPadding, overflow: 'visible' },
            h1: {
                fontfamily: 'Montserrat, sans-serif', fontweight: '800', texttransform: 'uppercase', fontsize: 4.5, color: WHITE,
                backgroundColor: CLEAR, bgMode: 'gradient', bgFit: 'fit',
                gradient: { type: 'linear', angle: 180, color2: 'rgba(124, 58, 237, 0.96)', mid: 56, soft: 0 },
                paddingRight: 0.5, paddingLeft: 0.5
            },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', texttransform: 'uppercase', fontsize: 1.9, color: 'rgba(255, 255, 255, 0.92)', letterSpacing: 0.18, marginTop: 0.9, marginLeft: 0.5 },
            ...media(6.6)
        })
    },
    {
        id: 'kompakt', group: 'linie', anim: 'slideup_textdelay',
        name: 'Kompakt',
        note: 'Dunkle Box, hohe Schrift, farbige Unterkante',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(15, 17, 19, 0.93)', bgMode: 'solid', paddingTop: 1.4, paddingRight: 2.8, paddingBottom: 1.9, paddingLeft: 2.8 },
            accent: { enabled: true, side: 'bottom', thickness: 0.6, length: 100, align: 'center', color: 'rgba(34, 211, 238, 1)', bgMode: 'solid' },
            h1: { fontfamily: 'Bebas Neue, sans-serif', fontweight: '400', fontsize: 5.6, color: WHITE, letterSpacing: 0.03 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 2.3, color: 'rgba(34, 211, 238, 1)', letterSpacing: 0.08, marginTop: 0.2 },
            ...media(7)
        })
    },
    {
        id: 'spektrum', group: 'linie', anim: 'linie-text',
        name: 'Spektrum',
        note: 'Dunkle Fläche, darunter eine Linie in vier Farben',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(12, 14, 18, 0.93)', bgMode: 'solid', paddingTop: 1.6, paddingRight: 3.6, paddingBottom: 2.1, paddingLeft: 3.4 },
            accent: {
                enabled: true, side: 'bottom', thickness: 0.55, length: 100, align: 'center', color: 'rgba(37, 99, 235, 1)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 90, color2: 'rgba(124, 58, 237, 1)', more: ['rgba(219, 39, 119, 1)', 'rgba(249, 115, 22, 1)'], mid: 50, soft: 100 }
            },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 4.1, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', fontsize: 2.4, color: 'rgba(255, 255, 255, 0.82)', marginTop: 0.45 },
            ...media(6.6)
        })
    },
    // ================= Verlauf =================
    {
        id: 'verlauf', group: 'verlauf', anim: 'sanft',
        name: 'Verlauf',
        note: 'Abgerundete Box mit Farbverlauf',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(29, 78, 216, 0.96)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 100, color2: 'rgba(13, 148, 136, 0.96)', mid: 50, soft: 100 },
                borderradius: 14, paddingTop: 1.9, paddingRight: 3.6, paddingBottom: 1.9, paddingLeft: 3.6
            },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 4.3, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', fontsize: 2.7, color: 'rgba(255, 255, 255, 0.9)', marginTop: 0.5 },
            ...media(6.8)
        })
    },
    {
        id: 'aurora', group: 'verlauf', anim: 'words', fresh: true,
        name: 'Aurora',
        note: 'Kräftiger Verlauf in drei Farben, runde Ecken',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(109, 40, 217, 0.97)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 100, color2: 'rgba(219, 39, 119, 0.97)', more: ['rgba(249, 115, 22, 0.97)'], mid: 50, soft: 100 },
                borderradius: 20, paddingTop: 1.8, paddingRight: 4.2, paddingBottom: 1.9, paddingLeft: 4.2
            },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '800', fontsize: 4.2, color: WHITE },
            h2: { fontfamily: 'Montserrat, sans-serif', fontweight: '500', fontsize: 2.4, color: 'rgba(255, 255, 255, 0.94)', marginTop: 0.5 },
            ...media(6.8)
        })
    },
    {
        id: 'spotlight', group: 'verlauf', anim: 'mitte', fresh: true,
        name: 'Spotlight',
        note: 'Mittig, mit einem Lichtschein aus der Mitte – wie im Scheinwerfer',
        design: designFrom({
            container: { bottom: { enabled: true, value: 7 } },
            white: {
                width: 0, left: 0, divalign: 1, textalign: 1, color: 'rgba(78, 112, 214, 0.97)', bgMode: 'gradient',
                gradient: { type: 'radial', angle: 90, color2: 'rgba(10, 14, 38, 0.97)', mid: 46, soft: 100 },
                borderradius: 10, paddingTop: 1.9, paddingRight: 7, paddingBottom: 2.1, paddingLeft: 7
            },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '700', fontsize: 4.1, color: WHITE, letterSpacing: 0.01 },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', texttransform: 'uppercase', fontsize: 1.9, color: 'rgba(199, 210, 254, 1)', letterSpacing: 0.2, marginTop: 0.8 },
            ...media(6.4)
        })
    },
    {
        id: 'gold', group: 'verlauf', anim: 'wipe', fresh: true,
        name: 'Gold',
        note: 'Goldene Fläche mit Glanz, dunkle Serifenschrift – für Ehrungen und Preise',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(180, 138, 44, 1)', bgMode: 'gradient',
                gradient: { type: 'mirror', angle: 112, color2: 'rgba(248, 230, 160, 1)', mid: 40, soft: 64 },
                borderradius: 3, paddingTop: 1.8, paddingRight: 4.4, paddingBottom: 2, paddingLeft: 4.2
            },
            h1: { fontfamily: 'Playfair Display, serif', fontweight: '700', fontsize: 4.4, color: 'rgba(38, 26, 4, 1)' },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 1.8, color: 'rgba(72, 50, 8, 1)', letterSpacing: 0.22, marginTop: 0.8 },
            ...media(6.4)
        })
    },
    {
        id: 'farbband', group: 'verlauf', anim: 'gegenlauf',
        name: 'Farbband',
        note: 'Name auf einem Band mit Farbverlauf, der Titel als kleines Schild darüber',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, bgMode: 'none', ...noPadding, overflow: 'visible' },
            textStyle: { titleFirst: true },
            h1: {
                fontfamily: 'Montserrat, sans-serif', fontweight: '800', texttransform: 'uppercase', fontsize: 4, color: WHITE,
                backgroundColor: 'rgba(37, 99, 235, 0.98)', bgMode: 'gradient', bgFit: 'fit',
                gradient: { type: 'linear', angle: 90, color2: 'rgba(124, 58, 237, 0.98)', mid: 50, soft: 100 },
                paddingTop: 0.9, paddingRight: 1.3, paddingBottom: 0.9, paddingLeft: 1.3
            },
            h2: {
                fontfamily: 'Montserrat, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 1.7, color: WHITE, letterSpacing: 0.12,
                backgroundColor: 'rgba(15, 17, 19, 0.94)', bgMode: 'solid', bgFit: 'fit',
                paddingTop: 0.5, paddingRight: 0.8, paddingBottom: 0.5, paddingLeft: 0.8
            },
            ...media(7)
        })
    },
    {
        id: 'welle', group: 'verlauf', anim: 'slideup',
        name: 'Welle',
        note: 'Zwei weiche Wellen am unteren Bildrand, über die ganze Breite',
        design: designFrom({
            container: { bottom: { enabled: true, value: 0 } },
            white: {
                width: 100, fixedWidth: true, left: 0, color: CLEAR, bgMode: 'gradient',
                gradient: { type: 'wave', angle: 180, color2: 'rgba(56, 189, 248, 0.5)', more: ['rgba(10, 30, 70, 0.96)'], mid: 28, soft: 0, waves: 1.5, amp: 5 },
                paddingTop: 11.5, paddingRight: 9, paddingBottom: 3.2, paddingLeft: 9
            },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '700', fontsize: 4.4, color: WHITE },
            h2: { fontfamily: 'Montserrat, sans-serif', fontweight: '500', fontsize: 2.4, color: 'rgba(186, 230, 253, 1)', marginTop: 0.4 },
            ...media(6.8)
        })
    },
    {
        id: 'abblende', group: 'verlauf', anim: 'fade',
        name: 'Abblende',
        note: 'Weicher Schatten vom unteren Bildrand, Text mittig',
        design: designFrom({
            container: { bottom: { enabled: true, value: 0 } },
            white: {
                width: 100, fixedWidth: true, left: 0, color: 'rgba(0, 0, 0, 0)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 180, color2: 'rgba(0, 0, 0, 0.86)', mid: 46, soft: 92 },
                paddingTop: 10, paddingRight: 6, paddingBottom: 5.5, paddingLeft: 6, textalign: 1, partsJustify: 'center'
            },
            h1: { fontfamily: 'Playfair Display, serif', fontweight: '600', fontsize: 5, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', texttransform: 'uppercase', fontsize: 2.1, color: 'rgba(255, 255, 255, 0.88)', letterSpacing: 0.16, marginTop: 1 },
            ...media(7.4)
        })
    },
    // ================= Form & Muster =================
    {
        id: 'schraege', group: 'form', anim: 'schwung', fresh: true,
        name: 'Schräge',
        note: 'Kräftige Fläche mit schräger Kante rechts – sportlich und klar',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(0, 51, 128, 1)', bgMode: 'solid', paddingTop: 1.6, paddingRight: 2.2, paddingBottom: 1.7, paddingLeft: 3.4 },
            // Die schräge Kante ist die Akzentlinie: außen rechts an der Box, mit hartem Verlauf ins Durchsichtige
            accent: {
                enabled: true, side: 'right', place: 'outside', gap: SEAM, thickness: 3.6, length: 100, align: 'center',
                color: 'rgba(0, 51, 128, 1)', bgMode: 'gradient',
                gradient: { type: 'linear', color2: 'rgba(0, 51, 128, 0)', soft: EDGE, ...slant(3.6, 10.1, 3.6, 0) }
            },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '800', texttransform: 'uppercase', fontsize: 4.1, color: WHITE, letterSpacing: 0.01 },
            h2: { fontfamily: 'Montserrat, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 2, color: 'rgba(255, 196, 0, 1)', letterSpacing: 0.14, marginTop: 0.7 },
            ...media(6.4)
        })
    },
    {
        id: 'keil', group: 'form', anim: 'akzent', fresh: true,
        name: 'Keil',
        note: 'Helle Karte, links ein schräger Farbkeil',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(255, 255, 255, 0.98)', bgMode: 'solid', borderradius: 3, paddingTop: 1.7, paddingRight: 3.6, paddingBottom: 1.7, paddingLeft: 6.6 },
            accent: {
                enabled: true, side: 'left', place: 'inside', thickness: 4.8, length: 100, align: 'center',
                color: 'rgba(220, 38, 38, 1)', bgMode: 'gradient',
                gradient: { type: 'linear', color2: 'rgba(220, 38, 38, 0)', soft: EDGE, ...slant(4.8, 10.6, 4.8, 2.2) }
            },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '800', fontsize: 4.2, color: INK, letterSpacing: -0.01 },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', fontsize: 2.5, color: 'rgba(90, 98, 108, 1)', marginTop: 0.5 },
            ...media(6.6)
        })
    },
    {
        id: 'flanke', group: 'form', anim: 'slideright', fresh: true,
        name: 'Flanke',
        note: 'Rechts am Bildrand, links schräg angeschnitten – lässt die linke Bildhälfte frei',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 0, divalign: 2, textalign: 2, color: 'rgba(0, 92, 112, 1)', bgMode: 'solid', paddingTop: 1.5, paddingRight: 9, paddingBottom: 1.6, paddingLeft: 2.4 },
            layoutOrder: ORDER_TEXT_FIRST,
            accent: {
                enabled: true, side: 'left', place: 'outside', gap: SEAM, thickness: 3.5, length: 100, align: 'center',
                color: 'rgba(0, 92, 112, 0)', bgMode: 'gradient',
                gradient: { type: 'linear', color2: 'rgba(0, 92, 112, 1)', soft: EDGE, ...slant(3.5, 9.8, 3.5, 0) }
            },
            h1: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 4, color: WHITE, letterSpacing: 0.02 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '400', fontsize: 2.1, color: 'rgba(153, 246, 228, 1)', marginTop: 0.6 },
            ...media(6.2)
        })
    },
    {
        id: 'fahne', group: 'form', anim: 'slideleft', fresh: true,
        name: 'Fahne',
        note: 'Kommt vom linken Bildrand, das Ende ist schräg abgeschnitten',
        design: designFrom({
            container: { bottom: { enabled: true, value: 9 } },
            white: {
                width: 0, left: 0, color: 'rgba(159, 18, 57, 0.98)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 90, color2: 'rgba(225, 29, 72, 0.98)', mid: 50, soft: 100 },
                cornerShape: 'bevel', cornerEach: true, radiusTL: 0, radiusTR: 0, radiusBR: 140, radiusBL: 0,
                paddingTop: 1.5, paddingRight: 9.5, paddingBottom: 1.6, paddingLeft: 9
            },
            // Die Box beginnt am Bildrand - Logo und Bild stehen deshalb rechts vom Text
            layoutOrder: ORDER_TEXT_FIRST,
            h1: { fontfamily: 'Oswald, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 4.4, color: WHITE, letterSpacing: 0.02 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '400', fontsize: 2.5, color: 'rgba(255, 228, 230, 1)', marginTop: 0.5 },
            ...media(6.6)
        })
    },
    {
        id: 'doppelstreifen', group: 'form', anim: 'akzent', fresh: true,
        name: 'Doppelstreifen',
        note: 'Dunkle Fläche mit zwei schrägen Streifen – wie im Motorsport',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(14, 16, 20, 0.96)', bgMode: 'solid', paddingTop: 1.6, paddingRight: 3.8, paddingBottom: 1.6, paddingLeft: 8.6 },
            accent: {
                enabled: true, side: 'left', place: 'inside', thickness: 7.2, length: 100, align: 'center',
                color: 'rgba(225, 6, 0, 1)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 108, color2: 'rgba(225, 6, 0, 0)', more: ['rgba(225, 6, 0, 1)', 'rgba(225, 6, 0, 0)'], mid: 44, soft: EDGE }
            },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '800', italic: true, texttransform: 'uppercase', fontsize: 4.1, color: WHITE },
            h2: { fontfamily: 'Montserrat, sans-serif', fontweight: '600', italic: true, texttransform: 'uppercase', fontsize: 2, color: 'rgba(255, 255, 255, 0.82)', letterSpacing: 0.1, marginTop: 0.6 },
            ...media(6.4)
        })
    },
    {
        id: 'schraffur', group: 'form', anim: 'linie-text', fresh: true,
        name: 'Schraffur',
        note: 'Schwarz mit gelb-schwarz gestreifter Unterkante – Werkstatt, Technik, Baustelle',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(16, 16, 16, 0.96)', bgMode: 'solid', paddingTop: 1.3, paddingRight: 3.2, paddingBottom: 2.3, paddingLeft: 3 },
            accent: {
                enabled: true, side: 'bottom', place: 'inside', thickness: 0.95, length: 100, align: 'center',
                color: 'rgba(255, 204, 0, 1)', bgMode: 'gradient',
                gradient: { type: 'stripes', angle: 135, color2: 'rgba(16, 16, 16, 1)', size: 1.7, mid: 50, soft: 6 }
            },
            h1: { fontfamily: 'Bebas Neue, sans-serif', fontweight: '400', fontsize: 5.6, color: WHITE, letterSpacing: 0.04 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 2.2, color: 'rgba(255, 204, 0, 1)', letterSpacing: 0.1, marginTop: 0.1 },
            ...media(7)
        })
    },
    {
        id: 'carbon', group: 'form', anim: 'akzent', fresh: true,
        name: 'Carbon',
        note: 'Dunkle Fläche mit feinen Schrägstreifen Ton in Ton, helle Kante links',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(40, 44, 51, 0.97)', bgMode: 'gradient',
                gradient: { type: 'stripes', angle: 135, color2: 'rgba(27, 30, 35, 0.97)', size: 0.9, mid: 50, soft: 14 },
                paddingTop: 1.6, paddingRight: 3.8, paddingBottom: 1.6, paddingLeft: 3.4
            },
            accent: { enabled: true, side: 'left', thickness: 0.5, length: 100, align: 'center', color: 'rgba(34, 211, 238, 1)', bgMode: 'solid' },
            h1: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 4.2, color: WHITE, letterSpacing: 0.03 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '400', fontsize: 2.5, color: 'rgba(165, 243, 252, 1)', marginTop: 0.3 },
            ...media(6.6)
        })
    },
    {
        id: 'kapsel', group: 'form', anim: 'pop', fresh: true,
        name: 'Kapsel',
        note: 'Dunkle Kapsel mit farbiger Kappe links',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(17, 24, 39, 0.95)', bgMode: 'solid', cornerShape: 'pill', paddingTop: 1.4, paddingRight: 5.2, paddingBottom: 1.5, paddingLeft: 6.4 },
            accent: { enabled: true, side: 'left', thickness: 3.4, length: 100, align: 'center', color: 'rgba(16, 185, 129, 1)', bgMode: 'solid' },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 3.8, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', fontsize: 2.2, color: 'rgba(110, 231, 183, 1)', marginTop: 0.3 },
            ...media(5.8)
        })
    },
    {
        id: 'ticket', group: 'form', anim: 'zoom', fresh: true,
        name: 'Ticket',
        note: 'Wie eine Eintrittskarte: eingekerbte Ecken und ein feiner Innenrahmen',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, textalign: 1, color: 'rgba(250, 204, 21, 0.98)', bgMode: 'solid', borderradius: 14, cornerShape: 'notch',
                paddingTop: 0.7, paddingRight: 0.7, paddingBottom: 0.7, paddingLeft: 0.7
            },
            textStyle: { borderStyle: 'solid', borderWidth: 2, borderColor: 'rgba(15, 17, 19, 0.9)', borderRadius: 9, cornerShape: 'notch' },
            h1: { fontfamily: 'Bebas Neue, sans-serif', fontweight: '400', fontsize: 5.2, color: INK, letterSpacing: 0.05, paddingTop: 0.9, paddingRight: 2, paddingLeft: 2 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 1.9, color: 'rgba(15, 17, 19, 0.88)', letterSpacing: 0.2, paddingBottom: 1, paddingRight: 2, paddingLeft: 2 },
            ...media(6)
        })
    },
    {
        id: 'zacken', group: 'form', anim: 'schwung', fresh: true,
        name: 'Zacken',
        note: 'Rote Fläche mit gezackter Kante rechts – wie abgerissen',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(200, 30, 40, 1)', bgMode: 'solid', paddingTop: 1.5, paddingRight: 2.6, paddingBottom: 1.6, paddingLeft: 3.2 },
            accent: {
                enabled: true, side: 'right', place: 'outside', gap: SEAM, thickness: 1.5, length: 100, align: 'center',
                color: 'rgba(200, 30, 40, 1)', bgMode: 'gradient',
                gradient: { type: 'zigzag', angle: 90, color2: 'rgba(200, 30, 40, 0)', mid: 50, soft: 0, waves: 5, amp: 36 }
            },
            h1: { fontfamily: 'Oswald, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 4.3, color: WHITE, letterSpacing: 0.02 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '500', fontsize: 2.4, color: 'rgba(255, 255, 255, 0.92)', marginTop: 0.5 },
            ...media(6.6)
        })
    },
    {
        id: 'woge', group: 'form', anim: 'wipe', fresh: true,
        name: 'Woge',
        note: 'Zwei Blautöne, getrennt durch eine weiche Welle – der Titel steht auf dem helleren Teil',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(8, 47, 73, 0.97)', bgMode: 'gradient',
                gradient: { type: 'wave', angle: 180, color2: 'rgba(14, 116, 144, 0.97)', mid: 61, soft: 0, waves: 1.1, amp: 5 },
                borderradius: 10, paddingTop: 1.5, paddingRight: 4, paddingBottom: 1.4, paddingLeft: 3.6
            },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '700', fontsize: 4.1, color: WHITE },
            h2: { fontfamily: 'Montserrat, sans-serif', fontweight: '500', fontsize: 2.2, color: 'rgba(207, 250, 254, 1)', marginTop: 1.7 },
            ...media(6.6)
        })
    },
    {
        id: 'dynamik', group: 'form', anim: 'pop',
        name: 'Dynamik',
        note: 'Orange-gelber Verlauf, schräge Schrift, abgeschrägte Ecken – mit Schwung',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(234, 88, 12, 0.98)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 90, color2: 'rgba(250, 204, 21, 0.98)', mid: 50, soft: 100 },
                cornerShape: 'bevel', cornerEach: true, radiusTL: 28, radiusTR: 0, radiusBR: 28, radiusBL: 0,
                paddingTop: 1.5, paddingRight: 4, paddingBottom: 1.6, paddingLeft: 4
            },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '800', italic: true, texttransform: 'uppercase', fontsize: 4.2, color: INK },
            h2: { fontfamily: 'Montserrat, sans-serif', fontweight: '700', italic: true, texttransform: 'uppercase', fontsize: 1.9, color: 'rgba(15, 17, 19, 0.86)', letterSpacing: 0.1, marginTop: 0.5 },
            ...media(6.4)
        })
    },
    {
        id: 'facette', group: 'form', anim: 'staffel',
        name: 'Facette',
        note: 'Graphit mit abgeschrägten Ecken und blau leuchtender Unterkante',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(23, 27, 33, 0.95)', bgMode: 'solid',
                cornerShape: 'bevel', cornerEach: true, radiusTL: 0, radiusTR: 26, radiusBR: 0, radiusBL: 26,
                paddingTop: 1.5, paddingRight: 4, paddingBottom: 2, paddingLeft: 3.6
            },
            accent: {
                enabled: true, side: 'bottom', thickness: 0.5, length: 100, align: 'center', color: 'rgba(34, 211, 238, 1)', bgMode: 'gradient',
                gradient: { type: 'linear', angle: 90, color2: 'rgba(59, 130, 246, 1)', mid: 50, soft: 100 }
            },
            h1: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 4.2, color: WHITE, letterSpacing: 0.02 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '400', fontsize: 2.5, color: 'rgba(165, 243, 252, 1)', marginTop: 0.35 },
            ...media(6.6)
        })
    },
    {
        id: 'namensschild', group: 'form', anim: 'zoom',
        name: 'Namensschild',
        note: 'Wie ein Tagungsausweis: weiß, eingekerbte Ecken, farbige Oberkante',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, textalign: 1, color: 'rgba(255, 255, 255, 0.98)', bgMode: 'solid', borderradius: 12, cornerShape: 'notch',
                paddingTop: 2.4, paddingRight: 4.4, paddingBottom: 1.7, paddingLeft: 4.4
            },
            accent: { enabled: true, side: 'top', thickness: 0.9, length: 100, align: 'center', color: 'rgba(190, 24, 60, 1)', bgMode: 'solid' },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '800', fontsize: 4, color: INK, letterSpacing: -0.01 },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 1.8, color: 'rgba(190, 24, 60, 1)', letterSpacing: 0.16, marginTop: 0.6 },
            ...media(6.2)
        })
    },
    // ================= Name & Titel getrennt =================
    {
        id: 'negativ', group: 'geteilt', anim: 'gegenlauf',
        name: 'Negativ',
        note: 'Name und Titel auf eigenen Flächen',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, bgMode: 'none', ...noPadding, overflow: 'visible' },
            h1: {
                fontfamily: 'Montserrat, sans-serif', fontweight: '800', texttransform: 'uppercase', fontsize: 4.1, color: INK,
                backgroundColor: WHITE, bgMode: 'solid', bgFit: 'fit', paddingTop: 0.9, paddingRight: 1.1, paddingBottom: 0.9, paddingLeft: 1.1
            },
            h2: {
                fontfamily: 'Montserrat, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 2.1, color: WHITE, letterSpacing: 0.12,
                backgroundColor: 'rgba(15, 17, 19, 0.94)', bgMode: 'solid', bgFit: 'fit', paddingTop: 0.8, paddingRight: 1.1, paddingBottom: 0.8, paddingLeft: 1.1
            },
            ...media(8)
        })
    },
    {
        id: 'treppe', group: 'geteilt', anim: 'gegenlauf', fresh: true,
        name: 'Treppe',
        note: 'Name und Titel als zwei versetzte Schilder, die sich überlappen',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, bgMode: 'none', ...noPadding, overflow: 'visible' },
            h1: {
                fontfamily: 'Oswald, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 4.2, color: WHITE, letterSpacing: 0.02,
                backgroundColor: 'rgba(15, 23, 42, 0.97)', bgMode: 'solid', bgFit: 'fit', paddingTop: 0.9, paddingRight: 1.5, paddingBottom: 1.1, paddingLeft: 1.5
            },
            h2: {
                fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 2.1, color: INK, letterSpacing: 0.08,
                backgroundColor: 'rgba(250, 204, 21, 1)', bgMode: 'solid', bgFit: 'fit', paddingTop: 0.55, paddingRight: 1.1, paddingBottom: 0.55, paddingLeft: 1.1,
                marginTop: -0.6, marginLeft: 2.2
            },
            ...media(8)
        })
    },
    {
        id: 'etikett', group: 'geteilt', anim: 'staffel',
        name: 'Etikett',
        note: 'Titel als kleines farbiges Schild unter dem Namen',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(15, 17, 19, 0.9)', bgMode: 'solid', borderradius: 4, paddingTop: 1.6, paddingRight: 3, paddingBottom: 1.8, paddingLeft: 3 },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 4.2, color: WHITE },
            h2: {
                fontfamily: 'Inter, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 1.8, color: INK, letterSpacing: 0.1,
                backgroundColor: 'rgba(61, 214, 140, 1)', bgMode: 'solid', bgFit: 'fit', cornerShape: 'pill',
                paddingTop: 0.45, paddingRight: 0.7, paddingBottom: 0.45, paddingLeft: 0.7, marginTop: 0.9
            },
            ...media(7)
        })
    },
    {
        id: 'kontur', group: 'geteilt', anim: 'staffel',
        name: 'Kontur',
        note: 'Feiner farbiger Rahmen, der Titel sitzt als Schild auf der Unterkante',
        design: designFrom({
            container: { bottom: { enabled: true, value: 9 } },
            white: {
                width: 0, left: 5, color: 'rgba(8, 10, 14, 0.78)', bgMode: 'solid', borderStyle: 'solid', borderWidth: 2, borderColor: AMBER,
                paddingTop: 1.5, paddingRight: 3.2, paddingBottom: 0, paddingLeft: 3.2, overflow: 'visible'
            },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 4, color: WHITE, letterSpacing: 0.03 },
            h2: {
                fontfamily: 'Montserrat, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 1.7, color: INK, letterSpacing: 0.1,
                backgroundColor: AMBER, bgMode: 'solid', bgFit: 'fit',
                paddingTop: 0.45, paddingRight: 0.7, paddingBottom: 0.45, paddingLeft: 0.7, marginTop: 1, marginBottom: -1.3
            },
            ...media(5.4)
        })
    },
    {
        id: 'zweiteiler', group: 'geteilt', anim: 'vorhang', reworked: true,
        name: 'Zweiteiler',
        note: 'Farbiger Name über dunklem Titel',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 24, left: 5, bgMode: 'none', ...noPadding, borderradius: 8, overflow: 'hidden' },
            h1: {
                fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 4.3, color: WHITE, letterSpacing: 0.02,
                backgroundColor: 'rgba(37, 99, 235, 1)', bgMode: 'solid', bgFit: 'stretch', paddingTop: 1.3, paddingRight: 1.7, paddingBottom: 1.3, paddingLeft: 1.7
            },
            h2: {
                fontfamily: 'Roboto Condensed, sans-serif', fontweight: '400', fontsize: 2.6, color: 'rgba(255, 255, 255, 0.92)',
                backgroundColor: 'rgba(15, 17, 19, 0.95)', bgMode: 'solid', bgFit: 'stretch', paddingTop: 1, paddingRight: 1.7, paddingBottom: 1, paddingLeft: 1.7
            },
            ...media(8)
        })
    },
    {
        id: 'panel', group: 'geteilt', anim: 'vorhang',
        name: 'Panel',
        note: 'Name auf Graphit, Titel auf hellgrauem Streifen',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 22, left: 5, bgMode: 'none', ...noPadding, overflow: 'hidden' },
            h1: {
                fontfamily: 'Inter, sans-serif', fontweight: '600', fontsize: 3.9, color: WHITE,
                backgroundColor: 'rgba(38, 42, 48, 0.96)', bgMode: 'solid', bgFit: 'stretch', paddingTop: 1.2, paddingRight: 1.8, paddingBottom: 1.2, paddingLeft: 1.8
            },
            h2: {
                fontfamily: 'Inter, sans-serif', fontweight: '500', fontsize: 2.3, color: INK,
                backgroundColor: 'rgba(225, 228, 232, 0.97)', bgMode: 'solid', bgFit: 'stretch', paddingTop: 0.8, paddingRight: 1.8, paddingBottom: 0.8, paddingLeft: 1.8
            },
            ...media(8)
        })
    },
    {
        id: 'titelbalken', group: 'geteilt', anim: 'vorhang',
        name: 'Titelbalken',
        note: 'Heller Rahmen, darin der Titel auf einem Balken mit Farbverlauf – mittig gesetzt',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, textalign: 1, color: 'rgba(8, 12, 18, 0.8)', bgMode: 'solid', borderStyle: 'solid', borderWidth: 2, borderColor: 'rgba(255, 255, 255, 0.95)',
                paddingTop: 0, paddingRight: 0.7, paddingBottom: 0.7, paddingLeft: 0.7
            },
            h1: {
                fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 4.2, color: WHITE, letterSpacing: 0.03,
                paddingTop: 1.2, paddingRight: 2.4, paddingBottom: 1, paddingLeft: 2.4
            },
            h2: {
                fontfamily: 'Roboto Condensed, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 2.1, color: WHITE, letterSpacing: 0.14,
                backgroundColor: 'rgba(37, 99, 235, 1)', bgMode: 'gradient', bgFit: 'stretch',
                gradient: { type: 'linear', angle: 90, color2: 'rgba(8, 145, 178, 1)', mid: 50, soft: 100 },
                paddingTop: 0.7, paddingRight: 2.2, paddingBottom: 0.7, paddingLeft: 2.2
            },
            ...media(7.4)
        })
    },
    // ================= Balken & News =================
    {
        id: 'nachrichten', group: 'balken', anim: 'slideup',
        name: 'Nachrichten',
        note: 'Balken über die ganze Bildbreite',
        design: designFrom({
            container: { bottom: { enabled: true, value: 6 } },
            white: {
                width: 100, fixedWidth: true, left: 0, color: 'rgba(10, 22, 40, 0.95)', bgMode: 'solid',
                paddingTop: 1.7, paddingRight: 9, paddingBottom: 1.7, paddingLeft: 9
            },
            accent: { enabled: true, side: 'top', thickness: 0.5, length: 100, align: 'center', color: RED, bgMode: 'solid' },
            h1: { fontfamily: 'Oswald, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 4.4, color: WHITE, letterSpacing: 0.02 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '400', fontsize: 3, color: 'rgba(255, 255, 255, 0.84)', marginTop: 0.5 },
            ...media(7.2)
        })
    },
    {
        id: 'sendung', group: 'balken', anim: 'einschub',
        name: 'Sendung',
        note: 'Wie im Fernsehen: Name auf Weiß, Titel auf Rot',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 26, left: 5, bgMode: 'none', ...noPadding, overflow: 'hidden' },
            h1: {
                fontfamily: 'Oswald, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 4, color: INK, letterSpacing: 0.01,
                backgroundColor: 'rgba(255, 255, 255, 0.98)', bgMode: 'solid', bgFit: 'stretch', paddingTop: 1, paddingRight: 1.6, paddingBottom: 1, paddingLeft: 1.6
            },
            h2: {
                fontfamily: 'Roboto Condensed, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 2.3, color: WHITE, letterSpacing: 0.06,
                backgroundColor: 'rgba(200, 30, 40, 1)', bgMode: 'solid', bgFit: 'stretch', paddingTop: 0.75, paddingRight: 1.6, paddingBottom: 0.75, paddingLeft: 1.6
            },
            ...media(8)
        })
    },
    {
        id: 'schlagzeile', group: 'balken', anim: 'einschub',
        name: 'Schlagzeile',
        note: 'Kommt vom linken Bildrand: rotes Schild mit dem Titel, darunter der Name auf dunklem Balken',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 0, bgMode: 'none', ...noPadding, overflow: 'visible', flexGap: 1.6 },
            // Die Balken beginnen am Bildrand - Logo und Bild stehen deshalb rechts daneben
            layoutOrder: ORDER_TEXT_FIRST,
            textStyle: { titleFirst: true },
            h1: {
                fontfamily: 'Oswald, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 4.3, color: WHITE, letterSpacing: 0.02,
                backgroundColor: 'rgba(10, 22, 40, 0.96)', bgMode: 'solid', bgFit: 'fit', paddingTop: 1, paddingRight: 3, paddingBottom: 1, paddingLeft: 5
            },
            h2: {
                fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 2, color: WHITE, letterSpacing: 0.08,
                backgroundColor: 'rgba(200, 30, 40, 1)', bgMode: 'solid', bgFit: 'fit', cornerShape: 'bevel', cornerEach: true, radiusTL: 0, radiusTR: 18, radiusBR: 0, radiusBL: 0,
                paddingTop: 0.6, paddingRight: 1.6, paddingBottom: 0.6, paddingLeft: 5
            },
            ...media(8)
        })
    },
    {
        id: 'anpfiff', group: 'balken', anim: 'schwung', fresh: true,
        name: 'Anpfiff',
        note: 'Sportlich: vom linken Bildrand, hohe Schrift, schräges Ende mit einem abgesetzten Streifen',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 0, color: 'rgba(10, 14, 22, 1)', bgMode: 'solid', paddingTop: 1.2, paddingRight: 2.2, paddingBottom: 1.4, paddingLeft: 9 },
            layoutOrder: ORDER_TEXT_FIRST,
            accent: {
                enabled: true, side: 'right', place: 'outside', gap: SEAM, length: 100, align: 'center', color: 'rgba(10, 14, 22, 1)', bgMode: 'gradient',
                ...slashEnd(10.5, 103, { type: 'linear', color2: 'rgba(10, 14, 22, 0)', more: ['rgba(163, 230, 53, 1)', 'rgba(163, 230, 53, 0)'], soft: EDGE })
            },
            h1: { fontfamily: 'Bebas Neue, sans-serif', fontweight: '400', fontsize: 5.6, color: WHITE, letterSpacing: 0.04 },
            h2: { fontfamily: 'Roboto Condensed, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 2.2, color: 'rgba(163, 230, 53, 1)', letterSpacing: 0.1, marginTop: 0.1 },
            ...media(7)
        })
    },
    {
        id: 'mittelband', group: 'balken', anim: 'fade',
        name: 'Mittelband',
        note: 'Dunkles Band über die ganze Breite, das zu den Seiten ausläuft – Text mittig',
        design: designFrom({
            container: { bottom: { enabled: true, value: 7 } },
            white: {
                width: 100, fixedWidth: true, left: 0, textalign: 1, partsJustify: 'center', color: CLEAR, bgMode: 'gradient',
                gradient: { type: 'mirror', angle: 90, color2: 'rgba(8, 12, 20, 0.9)', mid: 50, soft: 100 },
                paddingTop: 1.9, paddingRight: 6, paddingBottom: 2.4, paddingLeft: 6
            },
            accent: { enabled: true, side: 'bottom', thickness: 0.2, length: 14, align: 'center', color: 'rgba(255, 255, 255, 0.75)', bgMode: 'solid' },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '700', texttransform: 'uppercase', fontsize: 4, color: WHITE, letterSpacing: 0.06 },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', texttransform: 'uppercase', fontsize: 1.9, color: 'rgba(255, 255, 255, 0.86)', letterSpacing: 0.2, marginTop: 0.8 },
            ...media(6.4)
        })
    },
    // ================= Logo & Foto =================
    {
        id: 'logo-oben', group: 'logo', anim: 'logo-zuerst', logo: true,
        name: 'Logo oben',
        note: 'Das Logo steht frei über einer dunkelblauen Box',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(10, 22, 40, 0.94)', bgMode: 'solid', borderradius: 4, paddingTop: 1.6, paddingRight: 3.6, paddingBottom: 1.7, paddingLeft: 3.4 },
            logoStyle: { height: 5.6, place: 'above', placeAlign: 'start', placeGap: 1.2 },
            imageStyle: { height: 6.6 },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 4, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '400', fontsize: 2.4, color: 'rgba(255, 255, 255, 0.85)', marginTop: 0.45 }
        })
    },
    {
        id: 'logo-plakette', group: 'logo', anim: 'logo-zuerst', logo: true, fresh: true,
        name: 'Logo-Plakette',
        note: 'Das Logo sitzt als Plakette vor dem linken Ende der Box und ragt oben und unten heraus',
        design: designFrom({
            container: { bottom: { enabled: true, value: 9 } },
            white: { width: 0, left: 5, color: 'rgba(15, 23, 42, 0.95)', bgMode: 'solid', borderradius: 4, paddingTop: 1.3, paddingRight: 4, paddingBottom: 1.4, paddingLeft: 6.6 },
            logoStyle: { height: 11.6, place: 'left', placeAlign: 'center', placeGap: -4.6 },
            imageStyle: { height: 6.2 },
            h1: { fontfamily: 'Montserrat, sans-serif', fontweight: '700', fontsize: 3.8, color: WHITE },
            h2: { fontfamily: 'Montserrat, sans-serif', fontweight: '500', fontsize: 2.2, color: 'rgba(148, 197, 255, 1)', marginTop: 0.4 }
        })
    },
    {
        id: 'logo-kachel', group: 'logo', anim: 'logo-zuerst', logo: true,
        name: 'Logo-Kachel',
        note: 'Logo links neben zwei Schildern: Name auf Weiß, Titel als blaue Kapsel',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, bgMode: 'none', ...noPadding, overflow: 'visible' },
            logoStyle: { height: 8.2, place: 'left', placeAlign: 'center', placeGap: 1.5 },
            imageStyle: { height: 8.2, crop: 'square', cornerShape: 'squircle', radius: 18 },
            h1: {
                fontfamily: 'Montserrat, sans-serif', fontweight: '800', texttransform: 'uppercase', fontsize: 3.6, color: INK,
                backgroundColor: 'rgba(255, 255, 255, 0.98)', bgMode: 'solid', bgFit: 'fit', borderRadius: 10, cornerShape: 'squircle',
                paddingTop: 0.85, paddingRight: 1.2, paddingBottom: 0.85, paddingLeft: 1.2
            },
            h2: {
                fontfamily: 'Montserrat, sans-serif', fontweight: '600', texttransform: 'uppercase', fontsize: 1.8, color: WHITE, letterSpacing: 0.1,
                backgroundColor: 'rgba(37, 99, 235, 1)', bgMode: 'solid', bgFit: 'fit', cornerShape: 'pill',
                paddingTop: 0.5, paddingRight: 1, paddingBottom: 0.5, paddingLeft: 1, marginTop: 0.7
            }
        })
    },
    {
        id: 'logo-rechts', group: 'logo', anim: 'kurz', logo: true, fresh: true,
        name: 'Logo rechts',
        note: 'Helle Karte: links Name und Titel, rechts das Logo',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: { width: 0, left: 5, color: 'rgba(255, 255, 255, 0.98)', bgMode: 'solid', borderradius: 6, flexGap: 3.4, paddingTop: 1.5, paddingRight: 2.6, paddingBottom: 1.5, paddingLeft: 3.2 },
            layoutOrder: ORDER_PHOTO_FIRST,
            accent: { enabled: true, side: 'bottom', thickness: 0.45, length: 100, align: 'center', color: 'rgba(37, 99, 235, 1)', bgMode: 'solid' },
            logoStyle: { height: 6.4 },
            imageStyle: { height: 6.4 },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 3.9, color: INK, letterSpacing: -0.01 },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', fontsize: 2.3, color: 'rgba(37, 99, 235, 1)', marginTop: 0.4 }
        })
    },
    {
        id: 'portraet', group: 'logo', anim: 'pop', photo: true,
        name: 'Porträt',
        note: 'Weiße Kapsel mit rundem Foto – das Bild wählst du an der einzelnen Bauchbinde',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(255, 255, 255, 0.98)', bgMode: 'solid', cornerShape: 'pill', flexGap: 1.4,
                paddingTop: 0.9, paddingRight: 4.6, paddingBottom: 0.9, paddingLeft: 0.9
            },
            layoutOrder: ORDER_PHOTO_FIRST,
            logoStyle: { height: 4.6, marginLeft: 1 },
            imageStyle: { height: 9.4, crop: 'square', cornerShape: 'pill' },
            textStyle: { marginLeft: 1.1 },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 3.8, color: INK, letterSpacing: -0.01 },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', fontsize: 2.2, color: 'rgba(2, 132, 199, 1)', marginTop: 0.35 }
        })
    },
    {
        id: 'gast', group: 'logo', anim: 'pop', photo: true, fresh: true,
        name: 'Gast',
        note: 'Rundes Foto, das aus der Box herausragt – für Talkgäste und Sprecher',
        design: designFrom({
            container: { bottom: { enabled: true, value: 9 } },
            white: {
                width: 0, left: 6, color: 'rgba(15, 23, 42, 0.95)', bgMode: 'solid', overflow: 'visible', height: 7.6, fixedHeight: true, borderradius: 6, flexGap: 1.6,
                paddingTop: 0, paddingRight: 4.4, paddingBottom: 0, paddingLeft: 2.8
            },
            layoutOrder: ORDER_PHOTO_FIRST,
            logoStyle: { height: 4.4, marginLeft: 0.8 },
            imageStyle: { height: 11.4, crop: 'square', cornerShape: 'pill', marginLeft: -4.6 },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 3.6, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', fontsize: 2.1, color: 'rgba(125, 211, 252, 1)', marginTop: 0.3 }
        })
    },
    {
        id: 'fotokarte', group: 'logo', anim: 'staffel', photo: true,
        name: 'Fotokarte',
        note: 'Dunkle Karte mit weichen Ecken, Foto links, heller Titel',
        design: designFrom({
            container: { bottom: { enabled: true, value: 8 } },
            white: {
                width: 0, left: 5, color: 'rgba(17, 24, 39, 0.94)', bgMode: 'solid', borderradius: 26, cornerShape: 'squircle', flexGap: 1.6,
                paddingTop: 1.2, paddingRight: 3.8, paddingBottom: 1.2, paddingLeft: 1.2
            },
            layoutOrder: ORDER_PHOTO_FIRST,
            logoStyle: { height: 4.8, marginLeft: 1.2 },
            imageStyle: { height: 8.8, crop: 'square', cornerShape: 'squircle', radius: 20 },
            textStyle: { marginLeft: 1 },
            h1: { fontfamily: 'Inter, sans-serif', fontweight: '700', fontsize: 3.9, color: WHITE },
            h2: { fontfamily: 'Inter, sans-serif', fontweight: '500', fontsize: 2.3, color: 'rgba(125, 211, 252, 1)', marginTop: 0.35 }
        })
    }
];

// Namen der Vorlagen je Kennung (für ältere Stellen und Tests)
export const HOUSE_PRESET_MAP = Object.fromEntries(HOUSE_PRESETS.map((p) => [p.id, p]));
