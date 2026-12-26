// Aufbau der Gestaltung an einer Stelle:
// Anfangswerte, Ergänzen fehlender Felder bei älteren Projekten und das Übertragen
// des reinen Aussehens zwischen Gestaltungen (z. B. beim Laden einer Vorlage).
import { isTransparent } from './css-utils.js';

const clone = (v) => JSON.parse(JSON.stringify(v));

// Diese Teile beschreiben das Aussehen. Das Logo gehört nicht dazu.
export const STYLE_KEYS = ['white', 'container', 'layoutOrder', 'logoStyle', 'imageStyle', 'textStyle', 'h1', 'h2', 'accent'];

export const defaultGradient = (color2 = 'rgba(0, 0, 0, 1)') => ({ type: 'linear', angle: 90, color2, mid: 50, soft: 100 });

const defaultTextLine = (fontsize) => ({
    fontfamily: 'Helvetica, sans-serif', fontweight: 'normal', texttransform: 'none', fontvariant: 'normal',
    fontsize, italic: false, color: '#000000', letterSpacing: 0, lineHeight: 1,
    backgroundColor: 'transparent', bgMode: 'none', bgFit: 'stretch', gradient: defaultGradient('rgba(0, 0, 0, 0)'),
    borderRadius: 0, borderStyle: 'none', borderWidth: 0, borderColor: '#000000',
    marginTop: 0, marginRight: 0, marginBottom: 0, marginLeft: 0,
    paddingTop: 0, paddingRight: 0, paddingBottom: 0, paddingLeft: 0,
    _overrides: {}
});

// place (nur Logo): 'inside' = in der Box, 'above' / 'below' / 'left' / 'right' = außerhalb neben der Box
// placeAlign: Lage entlang der Box ('start', 'center', 'end'), placeGap: Abstand zur Box in % der Bildhöhe
const defaultImageStyle = () => ({
    height: 10, width: 0, radius: 0, opacity: 1, marginLeft: 0, marginRight: 0, position: 'static', x: 0, y: 0, fitHeight: false,
    place: 'inside', placeAlign: 'start', placeGap: 1, sizeBy: 'height', crop: 'none',
    zoom: 100, panX: 0, panY: 0, trimTop: 0, trimRight: 0, trimBottom: 0, trimLeft: 0,
    _overrides: {}
});
// sizeBy: die Größe richtet sich nach der Höhe ('height') oder der Breite ('width'); die andere Seite folgt dem Bild
// crop: 'none' = ganzes Bild, 'square' = quadratischer Ausschnitt (mit Ecken "Kapsel" ein Kreis)
// zoom (100 … 400 %), trimTop/Right/Bottom/Left (abgeschnittener Rand in %), panX/panY (Lage des Ausschnitts, -100 … 100)

// Anfangszustand der Gestaltung (ohne das daraus erzeugte CSS)
export const defaultDesign = () => ({
    white: {
        width: 10, left: 5, bottom: 7, height: 1, fixedWidth: false, fixedHeight: false,
        color: 'rgba(255,255,255,0.8)', bgMode: 'solid', gradient: defaultGradient('rgba(255, 255, 255, 0.2)'),
        paddingTop: 2.6, paddingRight: 5, paddingBottom: 2.6, paddingLeft: 5, borderradius: 0,
        // Ecken: Form (round, pill, bevel, notch, scoop, squircle) und auf Wunsch jede Ecke einzeln
        cornerShape: 'round', cornerEach: false, radiusTL: 0, radiusTR: 0, radiusBR: 0, radiusBL: 0,
        divalign: 0, textalign: 0, overflow: 'hidden', textOverflow: 'visible',
        flexAlign: 'center', flexJustify: 'center', partsJustify: 'fill', flexGap: 2, imageHeight: true, imageManualHeight: 10,
        borderStyle: 'none', borderWidth: 0, borderColor: '#000000',
        _overrides: {}
    },
    container: {
        left: { enabled: false, value: 0 },
        right: { enabled: false, value: 0 },
        top: { enabled: false, value: 0 },
        bottom: { enabled: true, value: 7 },
        width: { enabled: false, value: 100 },
        height: { enabled: false, value: 100 }
    },
    layoutOrder: [
        { id: '.logo', name: 'Bild (Global)', alignSelf: 'auto' },
        { id: '.image', name: 'Bild (Bauchbinde)', alignSelf: 'auto' },
        { id: '.text', name: 'Text', alignSelf: 'auto' }
    ],
    logoStyle: defaultImageStyle(),
    imageStyle: defaultImageStyle(),
    textStyle: { marginTop: 0, marginRight: 0, marginBottom: 0, marginLeft: 0, borderStyle: 'none', borderWidth: 0, borderColor: '#000000', borderRadius: 0, titleFirst: false, _overrides: {} },
    h1: defaultTextLine(5),
    h2: defaultTextLine(3.7),
    accent: {
        enabled: false, side: 'left', thickness: 0.8, length: 100, align: 'center',
        color: 'rgba(206, 44, 49, 1)', bgMode: 'solid', gradient: defaultGradient('rgba(255, 149, 146, 1)'), radius: 0,
        // place: 'inside' = an der Kante in der Box, 'outside' = außen neben der Box; gap: Abstand zur Box (außen)
        place: 'inside', gap: 0.6
    },
    logo: null,
    unifiedCss: ''
});

const fillMissing = (target, defaults) => {
    Object.keys(defaults).forEach((key) => {
        const dv = defaults[key];
        const tv = target[key];
        if (tv === undefined || tv === null) {
            if (dv !== null) target[key] = clone(dv);
        } else if (dv && typeof dv === 'object' && !Array.isArray(dv) && typeof tv === 'object' && !Array.isArray(tv)) {
            fillMissing(tv, dv);
        }
    });
};

// Ergänzt alles, was eine (ältere oder unvollständige) Gestaltung noch nicht kennt.
// Vorhandene Werte bleiben unangetastet. Das Objekt wird direkt ergänzt und zurückgegeben.
export const normalizeDesign = (design) => {
    if (!design || typeof design !== 'object') return design;
    const defaults = defaultDesign();

    // Füllung von Name/Titel/Box: fehlt die Angabe, entscheidet die bisherige Farbe
    ['h1', 'h2'].forEach((key) => {
        const obj = design[key];
        if (obj && typeof obj === 'object' && !obj.bgMode) obj.bgMode = isTransparent(obj.backgroundColor) ? 'none' : 'solid';
    });
    if (design.white && typeof design.white === 'object' && !design.white.bgMode) {
        design.white.bgMode = isTransparent(design.white.color) ? 'none' : 'solid';
    }
    // sehr alte Projekte: Position kam aus white.bottom
    if (!design.container && design.white) {
        defaults.container.bottom.value = parseFloat(design.white.bottom) || 7;
    }

    STYLE_KEYS.forEach((key) => {
        if (key === 'layoutOrder') {
            if (!Array.isArray(design.layoutOrder) || design.layoutOrder.length === 0) design.layoutOrder = clone(defaults.layoutOrder);
            return;
        }
        if (!design[key] || typeof design[key] !== 'object') design[key] = clone(defaults[key]);
        else fillMissing(design[key], defaults[key]);
    });
    return design;
};

// Nur das Aussehen einer Gestaltung (ohne Logo, Schriftarten und CSS), als eigenständige Kopie
export const styleOf = (design) => {
    const style = {};
    STYLE_KEYS.forEach((key) => { if (design && design[key] !== undefined) style[key] = clone(design[key]); });
    return normalizeDesign(style);
};

// Überträgt das Aussehen auf eine bestehende Gestaltung; Logo, Schriftarten und CSS-Zusätze bleiben stehen
export const applyStyle = (target, source) => {
    const style = styleOf(source);
    STYLE_KEYS.forEach((key) => { target[key] = style[key]; });
    return target;
};

// Vollständige Gestaltung aus Abweichungen vom Anfangszustand (für die Hausvorlagen)
export const designFrom = (overrides) => {
    const design = defaultDesign();
    const merge = (target, src) => {
        Object.keys(src).forEach((key) => {
            const sv = src[key];
            if (sv && typeof sv === 'object' && !Array.isArray(sv) && target[key] && typeof target[key] === 'object' && !Array.isArray(target[key])) merge(target[key], sv);
            else target[key] = clone(sv);
        });
    };
    merge(design, overrides || {});
    return design;
};

