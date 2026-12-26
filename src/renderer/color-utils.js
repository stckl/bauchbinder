// Farben lesen, umrechnen und als CSS-Text ausgeben.
// Gespeichert wird immer in der Form "rgba(r, g, b, a)" - damit kommen auch Key- und Fill-Ausgabe zurecht.

const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));

// Liest eine CSS-Farbe. Ergebnis: { r, g, b, a } mit r/g/b von 0-255 und a von 0-1, oder null.
export const parseColor = (input) => {
    if (input == null) return null;
    const str = String(input).trim().toLowerCase();
    if (str === '') return null;
    if (str === 'transparent') return { r: 0, g: 0, b: 0, a: 0 };

    let m = str.match(/^#([0-9a-f]{3,8})$/);
    if (m) {
        const hex = m[1];
        if (hex.length === 3 || hex.length === 4) {
            const [r, g, b, a] = hex.split('').map((c) => parseInt(c + c, 16));
            return { r, g, b, a: hex.length === 4 ? Math.round((a / 255) * 100) / 100 : 1 };
        }
        if (hex.length === 6 || hex.length === 8) {
            const r = parseInt(hex.slice(0, 2), 16), g = parseInt(hex.slice(2, 4), 16), b = parseInt(hex.slice(4, 6), 16);
            const a = hex.length === 8 ? Math.round((parseInt(hex.slice(6, 8), 16) / 255) * 100) / 100 : 1;
            return { r, g, b, a };
        }
        return null;
    }

    m = str.match(/^rgba?\s*\(\s*([\d.]+)\s*[, ]\s*([\d.]+)\s*[, ]\s*([\d.]+)\s*(?:[,/]\s*([\d.]+)(%?)\s*)?\)$/);
    if (m) {
        let a = m[4] === undefined ? 1 : parseFloat(m[4]);
        if (m[5] === '%') a = a / 100;
        return { r: clamp(Math.round(parseFloat(m[1])), 0, 255), g: clamp(Math.round(parseFloat(m[2])), 0, 255), b: clamp(Math.round(parseFloat(m[3])), 0, 255), a: clamp(a, 0, 1) };
    }

    // Farbnamen ("white", "red" ...) kennt der Browser
    if (typeof document !== 'undefined' && /^[a-z]+$/.test(str)) {
        const probe = document.createElement('span');
        probe.style.color = str;
        if (!probe.style.color) return null;
        document.body.appendChild(probe);
        const computed = getComputedStyle(probe).color;
        probe.remove();
        return computed && computed !== str ? parseColor(computed) : null;
    }
    return null;
};

export const toRgbaString = ({ r, g, b, a }) => `rgba(${Math.round(r)}, ${Math.round(g)}, ${Math.round(b)}, ${Math.round(clamp(a, 0, 1) * 100) / 100})`;

export const toHex = ({ r, g, b }) => '#' + [r, g, b].map((c) => clamp(Math.round(c), 0, 255).toString(16).padStart(2, '0')).join('').toUpperCase();

// h: 0-360, s und v: 0-1
export const rgbToHsv = ({ r, g, b }) => {
    const rn = r / 255, gn = g / 255, bn = b / 255;
    const max = Math.max(rn, gn, bn), min = Math.min(rn, gn, bn);
    const d = max - min;
    let h = 0;
    if (d !== 0) {
        if (max === rn) h = ((gn - bn) / d) % 6;
        else if (max === gn) h = (bn - rn) / d + 2;
        else h = (rn - gn) / d + 4;
        h *= 60;
        if (h < 0) h += 360;
    }
    return { h, s: max === 0 ? 0 : d / max, v: max };
};

export const hsvToRgb = ({ h, s, v }) => {
    const c = v * s;
    const hp = (((h % 360) + 360) % 360) / 60;
    const x = c * (1 - Math.abs((hp % 2) - 1));
    let rgb = [0, 0, 0];
    if (hp < 1) rgb = [c, x, 0];
    else if (hp < 2) rgb = [x, c, 0];
    else if (hp < 3) rgb = [0, c, x];
    else if (hp < 4) rgb = [0, x, c];
    else if (hp < 5) rgb = [x, 0, c];
    else rgb = [c, 0, x];
    const m = v - c;
    return { r: Math.round((rgb[0] + m) * 255), g: Math.round((rgb[1] + m) * 255), b: Math.round((rgb[2] + m) * 255) };
};

// Dieselbe Farbe? (kleine Rundungsunterschiede zählen nicht)
export const sameColor = (a, b) => !!a && !!b && a.r === b.r && a.g === b.g && a.b === b.b && Math.abs(a.a - b.a) < 0.005;
