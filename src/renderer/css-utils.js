import { parseColor, toRgbaString } from './color-utils.js';
// Erzeugt aus den Einstellungen der Gestaltung das CSS der Bauchbinde.
//
// Ohne Optionen entsteht das CSS der allgemeinen Gestaltung (Selektoren .bauchbinde, .bauchbinde-box, h1 ...).
// Für eine einzelne Bauchbinde mit eigenem Styling gibt es Optionen:
//   scope    - Selektor, unter dem die Regeln gelten sollen, z. B. "#bb-123"
//   root     - Selektor des äußeren Elements (.bauchbinde), z. B. "#bb-123.bauchbinde"
//   complete - jede Eigenschaft ausdrücklich setzen, damit nichts aus der allgemeinen Gestaltung durchscheint
//   unitW / unitH - Einheiten statt vw/vh (die Vorschaubilder der Vorlagen rechnen mit cqw/cqh)

const num = (v, fallback = 0) => {
  const n = typeof v === 'number' ? v : parseFloat(v);
  return Number.isFinite(n) ? n : fallback;
};
const clamp = (v, lo, hi) => Math.min(hi, Math.max(lo, v));
const round2 = (v) => Math.round(v * 100) / 100;

// Ecken der Box: Größe (alle gleich oder jede einzeln) und Form.
// Die Form nutzt "corner-shape" (Chromium ab 139). Programme mit älterem Browser zeigen dort runde Ecken.
export const CORNER_SHAPES = ['round', 'pill', 'bevel', 'notch', 'scoop', 'squircle'];
// mögliche Plätze des Logos (siehe design-model.js)
// ---------- Ausschnitt von Logo und Bild: Zoomen, Ränder abschneiden, Verschieben ----------
// Felder im Stil (logoStyle / imageStyle): zoom (100 = ganz, bis 400 %), trimTop/Right/Bottom/Left (abgeschnittener Rand
// in % des Bildes, je höchstens 45), panX / panY (-100 … 100: Lage des Ausschnitts, 0 = Mitte, 100 = ganz rechts bzw. unten).
// Umgesetzt mit object-view-box: das Element zeigt nur den Ausschnitt, und seine Form folgt dem Ausschnitt.
const clampN = (v, lo, hi) => Math.min(hi, Math.max(lo, Number(v) || 0));
export const cropOf = (obj) => {
    const o = obj || {};
    const L = clampN(o.trimLeft, 0, 45) / 100, R = clampN(o.trimRight, 0, 45) / 100;
    const T = clampN(o.trimTop, 0, 45) / 100, B = clampN(o.trimBottom, 0, 45) / 100;
    const zoom = Math.min(4, Math.max(1, (Number(o.zoom) || 100) / 100));
    const px = clampN(o.panX, -100, 100) / 100, py = clampN(o.panY, -100, 100) / 100;
    const w = 1 - L - R, h = 1 - T - B;
    const mx = w - w / zoom, my = h - h / zoom;          // so viel bleibt beim Zoomen übrig, in dem der Ausschnitt wandern kann
    return {
        trim: { left: L, right: R, top: T, bottom: B },
        box: { left: L + mx * (1 + px) / 2, right: R + mx * (1 - px) / 2, top: T + my * (1 + py) / 2, bottom: B + my * (1 - py) / 2 },
        zoom, px, py, square: o.crop === 'square'
    };
};
const pctOf = (f) => (Math.round(f * 10000) / 100) + '%';
export const viewBoxCss = (obj) => {
    const b = cropOf(obj).box;
    if (Math.max(b.left, b.right, b.top, b.bottom) < 0.00005) return '';
    return 'inset(' + [b.top, b.right, b.bottom, b.left].map(pctOf).join(' ') + ')';
};
export const objectPositionCss = (obj) => {
    const c = cropOf(obj);
    return (Math.round((50 + 50 * c.px) * 100) / 100) + '% ' + (Math.round((50 + 50 * c.py) * 100) / 100) + '%';
};
// Sichtbarer Teil des Bildes (Anteile 0…1 der Bildbreite/-höhe) bei einem Bild mit dieser Größe in Pixeln,
// dazu travelX / travelY: wie weit der Ausschnitt insgesamt wandern kann (0 = gar nicht)
export const visibleRegion = (obj, naturalW, naturalH) => {
    const c = cropOf(obj);
    const b = c.box;
    let x = b.left, y = b.top, w = 1 - b.left - b.right, h = 1 - b.top - b.bottom;
    if (c.square && naturalW > 0 && naturalH > 0 && w > 0 && h > 0) {
        // Quadrat: der Ausschnitt füllt die quadratische Fläche, Überstehendes wird je nach Lage abgeschnitten
        const a = (w * naturalW) / (h * naturalH);
        if (a > 1) { const vw = w / a; x += (w - vw) * (1 + c.px) / 2; w = vw; }
        else if (a < 1) { const vh = h * a; y += (h - vh) * (1 + c.py) / 2; h = vh; }
    }
    const t = c.trim;
    return { x, y, w, h, travelX: Math.max(0, (1 - t.left - t.right) - w), travelY: Math.max(0, (1 - t.top - t.bottom) - h) };
};
// Ist irgendetwas am Ausschnitt eingestellt?
export const hasCrop = (obj) => !!obj && (obj.crop === 'square' || !!viewBoxCss(obj));

export const LOGO_PLACES = ['inside', 'above', 'below', 'left', 'right'];
// Ecken eines Elements: Größe (alle gleich oder jede einzeln) und Form. radiusKey: Feld der Größe "alle gleich"
// (Box: borderradius, Logo/Bild/Akzentlinie: radius, Name/Titel/Textbereich: borderRadius).
// Gespeichert werden Eckenradien und Rahmendicken in Pixeln bei 1080p; ausgegeben relativ zur Bildhöhe,
// damit die Bauchbinde in 720p, 1080p und 4K gleich aussieht.
export const PX1080 = (v, unit = 'vh') => Math.round(num(v, 0) / 10.8 * 10000) / 10000 + unit;

export function cornerLines(white, complete, radiusKey = 'borderradius', unit = 'vh') {
  const shape = CORNER_SHAPES.includes(white.cornerShape) ? white.cornerShape : 'round';
  const line = (prop, val) => `  ${prop}: ${val};\n`;
  let out = '';
  if (shape === 'pill') {
    out += line('border-radius', '9999px');
  } else if (white.cornerEach) {
    const r = (k) => PX1080(white[k], unit);
    out += line('border-radius', [r('radiusTL'), r('radiusTR'), r('radiusBR'), r('radiusBL')].join(' '));
  } else {
    out += line('border-radius', PX1080(white[radiusKey], unit));
  }
  const cssShape = (shape === 'pill') ? 'round' : shape;
  if (complete || cssShape !== 'round') out += line('corner-shape', cssShape);
  return out;
}


// Ist eine Farbe vollständig durchsichtig (oder gar nicht gesetzt)?
export const isTransparent = (color) => {
  if (color == null) return true;
  const s = String(color).trim().toLowerCase();
  if (s === '' || s === 'transparent' || s === 'none') return true;
  const m = s.match(/^rgba\s*\(\s*[\d.]+\s*,\s*[\d.]+\s*,\s*[\d.]+\s*,\s*([\d.]+)\s*\)$/);
  if (m) return parseFloat(m[1]) === 0;
  if (/^#[0-9a-f]{8}$/.test(s)) return s.slice(7) === '00';
  if (/^#[0-9a-f]{4}$/.test(s)) return s[4] === '0';
  return false;
};

// Füllung eines Elements: 'none' (durchsichtig), 'solid' (eine Farbe) oder 'gradient' (Verlauf).
// Ältere Projekte kennen das Feld noch nicht - dann entscheidet die Farbe.
export const fillModeOf = (obj, colorKey) => {
  if (!obj) return 'none';
  if (obj.bgMode === 'none' || obj.bgMode === 'solid' || obj.bgMode === 'gradient') return obj.bgMode;
  // Bild (nur die Box): eigene Grafik, z. B. ein PNG vom Kunden
  if (obj.bgMode === 'image') return obj.bgImage && obj.bgImage.src ? 'image' : 'none';
  return isTransparent(obj[colorKey]) ? 'none' : 'solid';
};

// ---------- Bild als Box (PNG) ----------
// Die Grafik liegt in white.bgImage: { src (Daten-URL), w, h (Pixel), sliceL/R/T/B (Ränder in % von Breite bzw. Höhe) }.
// Sie wird als „9-Teile-Bild" gezeichnet: Ecken und Ränder bleiben scharf, nur die Mitte wird breiter (Box wächst mit).
// Die Grafik selbst steht nicht im CSS (sonst wäre der CSS-Editor voller Bilddaten), sondern kommt per Variable dazu.
export const boxImageOf = (white) => (white && white.bgMode === 'image' && white.bgImage && white.bgImage.src) ? white.bgImage : null;
// Feste Seiten links + rechts: zusammen höchstens BOX_IMAGE_SIDES_MAX % der Bildbreite (dazwischen muss etwas zum
// Strecken bleiben). Eine Seite allein darf also auch mehr als die Hälfte sein, z. B. ein langes Motiv links.
export const BOX_IMAGE_SIDES_MAX = 98;
export const boxImageSlices = (img) => {
  const w = Math.max(1, Number(img.w) || 1), h = Math.max(1, Number(img.h) || 1);
  const pct = (v, max) => Math.min(max, Math.max(0, Number(v) || 0));
  const l = pct(img.sliceL, BOX_IMAGE_SIDES_MAX), r = pct(img.sliceR, BOX_IMAGE_SIDES_MAX - l);
  return {
    l: Math.round(l / 100 * w), r: Math.round(r / 100 * w),
    t: Math.round(pct(img.sliceT, 49.5) / 100 * h), b: Math.round(pct(img.sliceB, 49.5) / 100 * h), w, h
  };
};
// Übergang an den Linien (wo die festen Seiten enden und die Mitte gestreckt wird):
// Die festen Seiten laufen ein Stück in die gestreckte Mitte hinein und blenden dort aus. So entsteht keine harte Kante,
// und in verkleinerten Ansichten (Vorschau) bleiben keine feinen dunklen Linien zwischen den Bildteilen stehen.
// img.soft: 0 = harte Kante … 100 = Übergang über die halbe Mitte (ohne Angabe: BOX_IMAGE_SOFT).
// Ergebnis in Bildpunkten: l/r = wie weit die Seite in die Mitte hineinläuft (dort ist sie ganz ausgeblendet),
// ml/mr = davon noch voll deckend, pad = Zugabe am Bildteil dahinter (die Ränder der Teile werden auf ganze Pixel
// gerundet – ohne Zugabe könnte der Teil einen Hauch vor dem Ende der Ausblendung aufhören).
export const BOX_IMAGE_SOFT = 50;
export const boxImageSoft = (img, sl) => {
  const mid = sl.w - sl.l - sl.r;
  const pad = Math.max(3, Math.ceil(sl.h * 0.03));
  // höchstens die halbe Mitte je Seite (samt Zugabe); mindestens ein schmaler Streifen, damit die Teile sicher überlappen
  const widest = Math.floor(mid / 2) - pad;
  if (widest < 2 || (!sl.l && !sl.r)) return null;
  const soft = clamp(img.soft === undefined || img.soft === null || img.soft === '' ? BOX_IMAGE_SOFT : num(img.soft, BOX_IMAGE_SOFT), 0, 100);
  const least = Math.min(widest, Math.max(2, Math.round(sl.h * 0.02)));
  const d = Math.max(least, Math.round(widest * soft / 100));
  const hold = soft <= 0 ? d : Math.max(1, Math.round(d * 0.15));
  return { l: sl.l ? d : 0, r: sl.r ? d : 0, ml: sl.l ? hold : 0, mr: sl.r ? hold : 0, pl: sl.l ? pad : 0, pr: sl.r ? pad : 0 };
};
// Regel, die das Bild als Variable an die Box hängt (prefix z. B. '#bb-3 ' für das eigene Styling einer Bauchbinde)
export const boxImageVarCss = (design, prefix = '') => {
  const img = boxImageOf(design && design.white);
  if (!img) return '';
  return '\n' + prefix + '.bauchbinde-box { --bb-box-image: url("' + String(img.src).replace(/"/g, '%22') + '"); }\n';
};

// Formen eines Verlaufs: gerade, von der Mitte, gespiegelt (Farbe 1 - Farbe 2 - Farbe 1), Welle, Zacken, Streifen
export const GRADIENT_TYPES = ['linear', 'radial', 'mirror', 'wave', 'zigzag', 'stripes'];

// Farben eines Verlaufs: Farbe 1 (am Element), Farbe 2 und bis zu zwei weitere (gradient.more) - höchstens 4
export const gradientColors = (color1, g) => {
  const c1 = color1 || 'rgba(0, 0, 0, 0)';
  const more = Array.isArray(g && g.more) ? g.more.filter(Boolean) : [];
  return [c1, (g && g.color2) || c1, ...more].slice(0, 4);
};

// Grenzen zwischen den Farben (in %): gleichmäßig verteilt, "mid" verschiebt alle, "soft" ist die Breite der Übergänge
const bandStops = (colors, mid, soft) => {
  const n = colors.length;
  const shift = mid - 50;
  const w = n === 2 ? soft : soft * (100 / n) / 100;
  const stops = [];
  for (let k = 1; k < n; k++) {
    const b = (k * 100) / n + shift;
    stops.push(`${colors[k - 1]} ${round2(b - w / 2)}%`, `${colors[k]} ${round2(b + w / 2)}%`);
  }
  return stops.join(', ');
};

// Welle und Zacken als kleines SVG-Bild: die Grenzen zwischen den Farben sind Wellen- bzw. Zackenlinien.
// Jede Farbe ist eine eigene Fläche (ohne Überlappung); ein gemeinsamer Weichzeichner macht die Kanten weich.
// Die Farben stehen unverschlüsselt als rgba(...) im Bild.
const svgColor = (c) => {
  const p = parseColor(c);
  return p ? toRgbaString(p) : 'rgba(0, 0, 0, 0)';
};
const waveImage = (colors, g, zigzag) => {
  const n = colors.length;
  const mid = clamp(num(g.mid, 50), 0, 100);
  const soft = clamp(num(g.soft, 0), 0, 100);
  const waves = clamp(num(g.waves, 2), 0.5, 20);
  const amp = clamp(num(g.amp, 12), 0, 50);
  const angle = num(g.angle, 90);
  const period = 100 / waves;
  const step = period / (zigzag ? 4 : 24);
  const yAt = (x, level) => {
    const t = (((x / period) % 1) + 1) % 1;
    if (zigzag) return level + amp * (t < 0.25 ? t * 4 : t < 0.75 ? 2 - t * 4 : t * 4 - 4);
    return level + amp * Math.sin(2 * Math.PI * t);
  };
  const xs = [];
  for (let x = -150; x <= 250.001; x += step) xs.push(round2(x));
  const lineAt = (level, reverse) => (reverse ? [...xs].reverse() : xs).map((x) => x + ' ' + round2(yAt(x, level)));
  const levels = [];
  for (let k = 1; k < n; k++) levels.push((k * 100) / n + (mid - 50));
  // Fläche i liegt zwischen Grenze i-1 (oben) und Grenze i (unten); die erste reicht bis ganz oben, die letzte bis ganz unten
  let paths = '';
  for (let i = 0; i < n; i++) {
    const top = i === 0 ? ['-150 -300', '250 -300'] : lineAt(levels[i - 1], false);
    const bottom = i === n - 1 ? ['250 400', '-150 400'] : lineAt(levels[i], true);
    paths += "<path style='fill:" + svgColor(colors[i]) + "' d='M" + [...top, ...bottom].join('L') + "Z'/>";
  }
  const blur = round2(soft * 0.12);
  const svg = "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 100' preserveAspectRatio='none'>" +
    (blur > 0 ? "<filter id='f' filterUnits='userSpaceOnUse' x='-20' y='-20' width='140' height='140' color-interpolation-filters='sRGB'><feGaussianBlur stdDeviation='" + blur + "'/></filter>" : '') +
    "<g" + (blur > 0 ? " filter='url(#f)'" : '') + "><g transform='rotate(" + round2(angle - 180) + " 50 50)'>" + paths + "</g></g>" +
    "</svg>";
  return 'url("data:image/svg+xml,' + svg.replace(/%/g, '%25').replace(/#/g, '%23').replace(/</g, '%3C').replace(/>/g, '%3E') + '")';
};

// Verlauf als CSS-Bild. "mid" ist die Stelle des Übergangs (0-100 %), "soft" seine Breite (0 = harte Kante, 100 = ganz weich).
// Bis zu vier Farben. unit: Einheit für die Streifenbreite (Prozent der Bildhöhe)
export const gradientCss = (color1, gradient, unit = 'vh') => {
  const g = gradient || {};
  const colors = gradientColors(color1, g);
  const [c1, c2] = colors;
  const n = colors.length;
  const mid = clamp(num(g.mid, 50), 0, 100);
  const soft = clamp(num(g.soft, 100), 0, 100);
  const angle = round2(num(g.angle, 90));
  if (g.type === 'radial') return `radial-gradient(ellipse at center, ${bandStops(colors, mid, soft)})`;
  if (g.type === 'mirror') {
    // Farbe 1 - ... - letzte Farbe - ... - Farbe 1
    const half = Math.max(soft, 1) / 2;
    const seq = [...colors, ...colors.slice(0, -1).reverse()];
    const stops = seq.map((c, i) => `${c} ${round2(mid - half + (i * 2 * half) / (seq.length - 1))}%`);
    return `linear-gradient(${angle}deg, ${stops.join(', ')})`;
  }
  if (g.type === 'stripes') {
    const size = clamp(num(g.size, 2), 0.2, 50);
    if (n === 2) {
      const first = round2(size * clamp(mid, 5, 95) / 100);
      const edge = round2(Math.min(first, size - first) * soft / 100);
      return `repeating-linear-gradient(${angle}deg, ${c1} 0${unit}, ${c1} ${round2(first - edge)}${unit}, ${c2} ${first}${unit}, ${c2} ${round2(size - edge)}${unit}, ${c1} ${size}${unit})`;
    }
    // mehrere Farben: gleich breite Streifen
    const bw = size / n;
    const e = bw * soft / 200;
    const stops = [];
    colors.forEach((c, i) => {
      stops.push(`${c} ${round2(i === 0 ? 0 : i * bw + e)}${unit}`, `${c} ${round2((i + 1) * bw - e)}${unit}`);
    });
    stops.push(`${c1} ${round2(size)}${unit}`);
    return `repeating-linear-gradient(${angle}deg, ${stops.join(', ')})`;
  }
  if (g.type === 'wave' || g.type === 'zigzag') return waveImage(colors, g, g.type === 'zigzag');
  return `linear-gradient(${angle}deg, ${bandStops(colors, mid, soft)})`;
};

export const buildCss = (design, opts = {}) => {
  const scope = opts.scope || '';
  const complete = !!opts.complete;
  const vw = opts.unitW || 'vw';
  const vh = opts.unitH || 'vh';
  const root = opts.root || (scope ? scope + ' .bauchbinde' : '.bauchbinde');
  const S = (selector) => (scope ? scope + ' ' + selector : selector);

  const line = (prop, val) => `  ${prop}: ${val};\n`;
  const cssProp = (prop, value, unit) => {
      const n = num(value, NaN);
      return Number.isFinite(n) ? `  ${prop}: ${n}${unit};\n` : '';
  };

  // Hintergrund eines Elements: eine Farbe oder ein Verlauf (dann ohne Farbe darunter,
  // damit durchsichtige Stellen des Verlaufs wirklich durchsichtig bleiben).
  const fillLines = (obj, colorKey, colorProp) => {
      const mode = fillModeOf(obj, colorKey);
      if (mode === 'gradient') {
          return line(colorProp, 'transparent') + line('background-image', gradientCss(obj[colorKey], obj.gradient, vh)) +
                 line('background-size', '100% 100%') + line('background-repeat', 'no-repeat');
      }
      let s = line(colorProp, mode === 'none' ? 'transparent' : (obj[colorKey] || 'transparent'));
      if (complete) s += line('background-image', 'none');
      return s;
  };

  const white = design.white || {};
  const accent = design.accent || null;
  const accentOn = !!(accent && accent.enabled);
  // Akzentlinie außen neben der Box: eigenes Element .accent-outer im Rahmen .bauchbinde-frame
  // (in der Box würde sie am Rand abgeschnitten)
  const accentOut = accentOn && accent.place === 'outside';
  const logoPlace = LOGO_PLACES.includes((design.logoStyle || {}).place) ? design.logoStyle.place : 'inside';
  const logoOut = logoPlace !== 'inside';
  // Wer trägt den Abstand zum Seitenrand? Immer das äußerste sichtbare Element um die Box
  const boxMargin = "0 " + num(white.left, 0) + vw;
  const textAlign = ["left", "center", "right"][white.textalign || 0];

  let css = root + " {\n";
  css += "  display: flex;\n";

  if (design.container) {
      const c = design.container;

      // Waagerecht
      const hasHorizontal = c.left.enabled || c.right.enabled || c.width.enabled;
      if (hasHorizontal) {
          if (c.left.enabled) css += cssProp('left', c.left.value, vw);
          else if (c.right.enabled) css += `  left: auto;\n`;   // sonst hätte "Abstand von rechts" keine Wirkung
          else if (complete) css += `  left: 0;\n`;
          if (c.right.enabled) css += cssProp('right', c.right.value, vw);
          else if (complete) css += `  right: auto;\n`;
          if (c.width.enabled) css += cssProp('width', c.width.value, vw);
          else if (complete) css += `  width: 100%;\n`;
      } else {
          css += `  width: 100%;\n`;
          css += `  left: 0;\n`;
          css += `  right: 0;\n`;
      }

      // Senkrecht
      if (c.top.enabled) css += cssProp('top', c.top.value, vh);
      else if (complete) css += `  top: auto;\n`;
      if (c.bottom.enabled) css += cssProp('bottom', c.bottom.value, vh);
      else if (complete) css += `  bottom: auto;\n`;
      if (c.height.enabled) css += cssProp('height', c.height.value, vh);
      else if (complete) css += `  height: auto;\n`;
  } else {
      css += `  width: 100${vw};\n`;
      css += `  left: 0;\n`;
      css += `  bottom: ${(white.bottom || 0)}${vh};\n`;
      css += `  height: 10${vh};\n`;
  }

  css += `  justify-content: ${["flex-start", "center", "flex-end"][white.divalign || 0]};\n`;
  // Größe der ganzen Bauchbinde (Prozent). Fester Punkt ist die Ecke, an der die Box verankert ist –
  // der Abstand zum Rand bleibt, nur die Größe ändert sich. Eigene CSS-Eigenschaft `scale`: unabhängig
  // von den Animationen, die mit transform arbeiten.
  const sizePct = num(design.scale, 100);
  if (sizePct !== 100 || complete) {
      const lm = num(white.left, 0) + vw;
      const ox = [lm, 'center', `calc(100% - ${lm})`][white.divalign || 0];
      const c = design.container || {};
      const oy = (c.top && c.top.enabled && !(c.bottom && c.bottom.enabled)) ? 'top' : 'bottom';
      css += `  scale: ${Math.round(sizePct * 10) / 1000};\n`;
      css += `  transform-origin: ${ox} ${oy};\n`;
  }
  css += "}\n\n";

  css += S(".bauchbinde-box") + " {\n";
  const boxWidth = num(white.width, 10);
  if (white.fixedWidth) {
      css += line('width', boxWidth + vw);
      if (complete) css += line('min-width', '0');
  } else {
      css += line('min-width', boxWidth + vw);
      if (complete) css += line('width', 'auto');
  }

  const boxHeight = num(white.height, 0);
  if (boxHeight > 0) {
      if (white.fixedHeight) {
          css += line('height', boxHeight + vh);
          if (complete) css += line('min-height', '0');
      } else {
          css += line('min-height', boxHeight + vh);
          if (complete) css += line('height', 'auto');
      }
  } else if (boxImageOf(white)) {
      css += line('min-height', '10' + vh);   // Bild als Box: Höhe der Grafik
      if (complete) css += line('height', 'auto');
  } else if (complete) {
      css += line('height', 'auto');
      css += line('min-height', '0');
  }

  css += line('margin', (logoOut || accentOut) ? '0' : boxMargin);
  const boxImg = boxImageOf(white);
  if (boxImg) {
      css += line('background', 'transparent');
      if (complete) css += line('background-image', 'none');
  } else css += fillLines(white, 'color', 'background');
  css += boxImg ? line('border-radius', '0') + (complete ? line('corner-shape', 'round') : '') : cornerLines(white, complete, 'borderradius', vh);

  const pt = white.paddingTop ?? white.paddingv ?? 0;
  const pr = white.paddingRight ?? white.paddingh ?? 0;
  const pb = white.paddingBottom ?? white.paddingv ?? 0;
  const pl = white.paddingLeft ?? white.paddingh ?? 0;
  // Bild als Box: Maßstab ist die Höhe der Box (Einstellung „Höhe der Grafik“)
  const sl = boxImg ? boxImageSlices(boxImg) : null;
  const refH = num(white.height, 0) > 0 ? num(white.height, 0) : 10;
  const bwNum = (px) => Math.round(px * (refH / (sl ? sl.h : 1)) * 1000) / 1000;
  const bw = (px) => bwNum(px) + vh;
  // Bild als Box: der Text beginnt erst hinter den festen Rändern (Innenabstand zählt ab dort)
  if (sl) css += `  padding: ${Math.round((num(pt, 0) + bwNum(sl.t)) * 1000) / 1000}${vh} ${Math.round((num(pr, 0) + bwNum(sl.r)) * 1000) / 1000}${vh} ${Math.round((num(pb, 0) + bwNum(sl.b)) * 1000) / 1000}${vh} ${Math.round((num(pl, 0) + bwNum(sl.l)) * 1000) / 1000}${vh};\n`;
  else css += `  padding: ${pt}${vh} ${pr}${vh} ${pb}${vh} ${pl}${vh};\n`;
  css += `  text-align: ${textAlign};\n`;
  css += `  overflow: ${white.overflow || "hidden"};\n`;
  css += `  align-items: ${white.flexAlign || "center"};\n`;
  // Verteilung der Teile (Logo, Bild, Text): 'fill' = der Text füllt den restlichen Platz (wie bisher),
  // sonst nimmt der Text nur seinen Platz ein und die Teile werden links/mittig/rechts/verteilt angeordnet
  const partsJustify = ['flex-start', 'center', 'flex-end', 'space-between'].includes(white.partsJustify) ? white.partsJustify : 'fill';
  css += `  justify-content: ${partsJustify === 'fill' ? 'flex-start' : partsJustify};\n`;
  css += line('gap', num(white.flexGap, 0) + vh);
  // Bild als Box: Form (Ecken, Rahmen) kommt aus dem Bild – Einstellungen dafür gelten dann nicht
  css += line('border-style', boxImg ? 'none' : (white.borderStyle || "none"));
  if (!boxImg && white.borderStyle && white.borderStyle !== 'none') {
    css += line('border-width', PX1080(white.borderWidth, vh));
    css += line('border-color', white.borderColor || "#000000");
  }
  // Die Akzentlinie sitzt am Rand der Box und braucht sie als Bezugsrahmen (ebenso das Bild der Box)
  if (accentOn || boxImg) css += line('position', 'relative');
  else if (complete) css += line('position', 'static');
  if (boxImg) css += line('isolation', 'isolate') + line('box-sizing', 'border-box');   // Höhe der Grafik = ganze Box
  else if (complete) css += line('isolation', 'auto') + line('box-sizing', 'content-box');
  // Bild als Box: Maßstab ist die Höhe der Box (Einstellung „Höhe“); die festen Ränder links + rechts passen immer hinein
  // (samt dem Stück, das sie für den weichen Übergang in die Mitte hineinlaufen)
  let soft = boxImg ? boxImageSoft(boxImg, sl) : null;
  // feste Breite schmaler als die festen Seiten samt Übergang: dann ohne weichen Übergang (die Teile würden gestaucht)
  if (soft && white.fixedWidth && boxWidth * (16 / 9) < bwNum(sl.l + sl.r + soft.l + soft.r + soft.pl + soft.pr)) soft = null;
  if (boxImg && !white.fixedWidth) css += line('min-width', `max(${boxWidth}${vw}, ${bw(sl.l + sl.r + (soft ? soft.l + soft.r + soft.pl + soft.pr : 0))})`);
  css += "}\n\n";

  // Bild als Box: hinter dem Inhalt, Ecken/Ränder fest, Mitte gestreckt
  if (boxImg) {
      css += S(".bauchbinde-box") + "::before {\n";
      css += line('content', "''");
      css += line('position', 'absolute');
      css += line('inset', '0');
      css += line('z-index', '-1');
      css += line('pointer-events', 'none');
      css += line('box-sizing', 'border-box');
      css += line('border-style', 'solid');
      css += line('border-color', 'transparent');
      css += line('border-width', `${bw(sl.t)} ${bw(sl.r)} ${bw(sl.b)} ${bw(sl.l)}`);
      css += line('border-image-source', 'var(--bb-box-image, none)');
      css += line('border-image-slice', `${sl.t} ${sl.r} ${sl.b} ${sl.l} fill`);
      css += line('border-image-width', '1');
      css += line('border-image-repeat', 'stretch');
      if (complete) css += line('-webkit-mask-image', 'none') + line('mask-image', 'none');
      css += "}\n\n";
      if (complete) css += S(".bauchbinde-box") + "::after {\n" + line('content', 'none') + "}\n\n";
      // Saubere Übergänge an den Linien: Über dem gestreckten Bild (::before) liegen die festen Seiten noch einmal
      // (::after), ein Stück breiter und zur Mitte hin ausgeblendet; das gestreckte Bild ist genau dort ausgeblendet,
      // wo die Seiten decken. Beide Teile werden addiert (plus-lighter) – zusammen ergeben sie überall genau das Bild,
      // auch bei halb durchsichtigen Grafiken. Kennt eine ältere Browser-Quelle das nicht, bleibt es beim einfachen Bild.
// Die Farben der Masken stehen als #000/transparent da.
      if (soft) {
          const left = soft.l ? [bw(sl.l + soft.ml), bw(sl.l + soft.l)] : null;
          const right = soft.r ? [`calc(100% - ${bw(sl.r + soft.r)})`, `calc(100% - ${bw(sl.r + soft.mr)})`] : null;
          // on = wo die festen Seiten decken, off = wo sie durchsichtig sind
          const mask = (on, off) => 'linear-gradient(to right, '
              + (left ? `${on} ${left[0]}, ${off} ${left[1]}` : `${off} 0`) + ', '
              + (right ? `${off} ${right[0]}, ${on} ${right[1]}` : `${off} 100%`) + ')';
          const maskLines = (value) => line('-webkit-mask-image', value) + line('mask-image', value);
          css += "@supports (mix-blend-mode: plus-lighter) {\n";
          css += S(".bauchbinde-box") + "::before {\n" + maskLines(mask('transparent', '#000')) + "}\n";
          css += S(".bauchbinde-box") + "::after {\n";
          css += line('content', "''");
          css += line('position', 'absolute');
          css += line('inset', '0');
          css += line('z-index', '-1');
          css += line('pointer-events', 'none');
          css += line('box-sizing', 'border-box');
          css += line('border-style', 'solid');
          css += line('border-color', 'transparent');
          css += line('border-width', `${bw(sl.t)} ${bw(sl.r + soft.r + soft.pr)} ${bw(sl.b)} ${bw(sl.l + soft.l + soft.pl)}`);
          css += line('border-image-source', 'var(--bb-box-image, none)');
          css += line('border-image-slice', `${sl.t} ${sl.r + soft.r + soft.pr} ${sl.b} ${sl.l + soft.l + soft.pl}`);
          css += line('border-image-width', '1');
          css += line('border-image-repeat', 'stretch');
          css += maskLines(mask('#000', 'transparent'));
          css += line('mix-blend-mode', 'plus-lighter');
          css += "}\n}\n\n";
      }
  } else if (complete) {
      css += S(".bauchbinde-box") + "::before {\n" + line('content', 'none') + "}\n\n";
      css += S(".bauchbinde-box") + "::after {\n" + line('content', 'none') + "}\n\n";
  }

  // Akzentlinie: schmaler Balken an einer Kante der Box
  if (accentOn) {
      const thick = num(accent.thickness, 0.8) + vh;
      const len = clamp(num(accent.length, 100), 0, 100);
      const rest = round2((100 - len) / 2);
      const vertical = accent.side === 'left' || accent.side === 'right';
      const inset = { top: 'auto', right: 'auto', bottom: 'auto', left: 'auto' };
      inset[['left', 'right', 'top', 'bottom'].includes(accent.side) ? accent.side : 'left'] = '0';
      // Lage entlang der Kante: Anfang, Mitte oder Ende
      const startKey = vertical ? 'top' : 'left';
      const endKey = vertical ? 'bottom' : 'right';
      if (accent.align === 'start') inset[startKey] = '0';
      else if (accent.align === 'end') inset[endKey] = '0';
      else inset[startKey] = rest + '%';

      // außen: die Linie liegt jenseits der gewählten Kante, mit Abstand zur Box
      if (accentOut) {
        const side = ['left', 'right', 'top', 'bottom'].includes(accent.side) ? accent.side : 'left';
        const opposite = { left: 'right', right: 'left', top: 'bottom', bottom: 'top' }[side];
        inset[side] = 'auto';
        inset[opposite] = 'calc(100% + ' + num(accent.gap, 0.6) + vh + ')';
      }
      css += S(accentOut ? ".accent-outer" : ".accent") + " {\n";
      css += line('display', 'block');
      css += line('top', inset.top);
      css += line('right', inset.right);
      css += line('bottom', inset.bottom);
      css += line('left', inset.left);
      css += line('width', vertical ? thick : len + '%');
      css += line('height', vertical ? len + '%' : thick);
      css += fillLines(accent, 'color', 'background');
      css += cornerLines(accent, complete, 'radius', vh);
      css += "}\n\n";
      css += S(accentOut ? ".accent" : ".accent-outer") + " { display: none; }\n\n";
  } else if (complete) {
      css += S(".accent") + " { display: none; }\n\n";
      css += S(".accent-outer") + " { display: none; }\n\n";
  }
  // Rahmen um die Box: nur nötig, wenn die Akzentlinie außen sitzt (dient ihr als Bezug)
  if (accentOut) {
      css += S(".bauchbinde-frame") + " {\n" + line('display', 'flex') + line('position', 'relative') + line('flex', '0 0 auto') + line('min-width', '0');
      css += line('margin', logoOut ? '0' : boxMargin) + "}\n\n";
  } else {
      css += S(".bauchbinde-frame") + " {\n" + line('display', 'contents') + "}\n\n";
  }

  const imgBlock = (sel, obj) => {
    let s = S(sel) + " {\n";
    // Größe nach Höhe ODER Breite - die andere Seite folgt dem Seitenverhältnis des Bildes.
    // So umschließt das Element das Bild genau (Ecken abrunden wirkt) und größer heißt wirklich größer.
    // Ältere Stände ohne sizeBy: Höhe, wenn gesetzt, sonst Breite.
    const by = obj.sizeBy === 'width' || obj.sizeBy === 'height' ? obj.sizeBy : (num(obj.height, 0) > 0 ? 'height' : 'width');
    const size = num(by === 'width' ? obj.width : obj.height, 0);
    // Quadratischer Ausschnitt (für Fotos): beide Seiten gleich lang, das Bild füllt die Fläche und wird mittig beschnitten
    const square = obj.crop === 'square' && size > 0;
    s += line('height', (square || by === 'height') && size > 0 ? size + vh : "auto");
    s += line('width', (square || by === 'width') && size > 0 ? size + vh : "auto");
    s += cornerLines(obj, complete, 'radius', vh);
    s += line('opacity', (obj.opacity || 1));
    // Zoomen und Ränder abschneiden: nur der Ausschnitt wird gezeigt, die Form des Elements folgt ihm
    const viewBox = viewBoxCss(obj);
    if (viewBox) s += line('object-view-box', viewBox);
    else if (complete) s += line('object-view-box', 'none');
    s += line('margin-left', num(obj.marginLeft, 0) + vh);
    s += line('margin-right', num(obj.marginRight, 0) + vh);

    if (obj.position && obj.position !== "static") {
      s += line('position', obj.position);
      s += line('left', num(obj.x, 0) + vw);
      s += line('top', num(obj.y, 0) + vh);
    } else if (complete) {
      s += line('position', 'static');
      s += line('left', 'auto');
      s += line('top', 'auto');
    }
    s += "}\n\n";
    // "füllen" statt "einpassen" braucht mehr Gewicht als die Grundregel der Ausgabe (.bauchbinde-box img)
    // bzw. als die Regel für ein Logo neben der Box (.logo-outer); die Lage folgt "Ausschnitt verschieben"
    const fitSel = sel === '.logo-outer' ? S(".bauchbinde-group img.logo-outer") : S(".bauchbinde-box img" + sel);
    if (square) s += fitSel + " {\n" + line('object-fit', 'cover') + line('object-position', objectPositionCss(obj)) + "}\n\n";
    else if (complete && sel !== '.logo-outer') s += fitSel + " {\n" + line('object-fit', 'contain') + line('object-position', '50% 50%') + "}\n\n";
    return s;
  };

  if (design.logoStyle) {
    css += imgBlock(".logo", design.logoStyle);
    css += imgBlock(".logo-outer", design.logoStyle);
  }

  // Platz des Logos: in der Box (Gruppe ist unsichtbar, alles wie früher) oder außerhalb neben der Box.
  // Dafür gibt es zwei Logo-Elemente: .logo in der Box und .logo-outer daneben - das CSS zeigt eines davon.
  {
    const ls = design.logoStyle || {};
    const place = LOGO_PLACES.includes(ls.place) ? ls.place : 'inside';
    if (place === 'inside') {
      css += S(".bauchbinde-group") + " {\n" + line('display', 'contents') + "}\n";
      css += S(".logo-outer") + " {\n" + line('display', 'none') + "}\n";
      if (complete) css += S(".logo") + " {\n" + line('display', 'block') + "}\n";
    } else {
      const dir = { above: 'column', below: 'column-reverse', left: 'row', right: 'row-reverse' }[place];
      const align = { start: 'flex-start', center: 'center', end: 'flex-end' }[ls.placeAlign] || 'flex-start';
      css += S(".bauchbinde-group") + " {\n";
      css += line('display', 'flex');
      css += line('flex-direction', dir);
      css += line('align-items', align);
      // Abstand zur Box: negativ = das Logo ragt in die Box hinein (ein negativer gap gilt nicht – dafür ein negativer Rand)
      const gap = num(ls.placeGap, 1);
      css += line('gap', Math.max(0, gap) + vh);
      css += line('margin', boxMargin);
      css += line('min-width', '0');
      css += "}\n";
      // Das Logo liegt immer über der Box – auch während einer Animation. Ohne z-index läge die Box dann darüber:
      // Mit einer Deckkraft unter 1 bekommt sie eine eigene Ebene, die über dem Logo gezeichnet wird.
      css += S(".logo-outer") + " {\n" + line('display', 'block') + line('flex-shrink', '0') + line('object-fit', 'contain') + line('z-index', '1') + "}\n";
      if (gap < 0) {
        const side = { above: 'bottom', below: 'top', left: 'right', right: 'left' }[place];
        const extra = side === 'right' ? num(ls.marginRight, 0) : side === 'left' ? num(ls.marginLeft, 0) : 0;
        css += S(".logo-outer") + " {\n" + line('margin-' + side, Math.round((extra + gap) * 100) / 100 + vh) + "}\n";
      }
      css += S(".bauchbinde-box .logo") + " {\n" + line('display', 'none') + "}\n";
    }
  }
  if (design.imageStyle) css += imgBlock(".image", design.imageStyle);

  if (design.layoutOrder) {
      design.layoutOrder.forEach((item, index) => {
        css += `${S(item.id)} { order: ${index + 1}; align-self: ${item.alignSelf || "auto"}; }\n`;
      });
  }

  // Name und Titel untereinander. Nur wenn nötig (Titel über dem Namen oder eine Hinterlegung,
  // die nur so breit wie der Text sein soll) werden sie als Spalte angeordnet.
  const h1 = design.h1 || null;
  const h2 = design.h2 || null;
  const ts = design.textStyle || null;
  const titleFirst = !!(ts && ts.titleFirst);
  const fitLine = (obj) => !!(obj && obj.bgFit === 'fit');
  const textAsColumn = titleFirst || fitLine(h1) || fitLine(h2);

  css += "\n" + S(".text") + " {\n";
  css += `  overflow: ${white.textOverflow || "visible"};\n`;
  css += line('flex-grow', partsJustify === 'fill' ? '1' : '0');
  if (textAsColumn) {
      css += line('display', 'flex');
      css += line('flex-direction', 'column');
  } else if (complete) {
      css += line('display', 'block');
  }
  if (ts) {
      css += line('margin-top', num(ts.marginTop, 0) + vh);
      css += line('margin-right', num(ts.marginRight, 0) + vw);
      css += line('margin-bottom', num(ts.marginBottom, 0) + vh);
      css += line('margin-left', num(ts.marginLeft, 0) + vw);
      css += line('border-style', ts.borderStyle || "none");
      if (ts.borderStyle && ts.borderStyle !== 'none') {
        css += line('border-width', PX1080(ts.borderWidth, vh));
        css += line('border-color', ts.borderColor || "#000000");
      }
      css += cornerLines(ts, complete, 'borderRadius', vh);
  }
  css += "}\n\n";

  const textBlock = (sel, obj) => {
    let family = obj.fontfamily || "Helvetica, Arial, sans-serif";
    family = String(family).replace(/!important/g, "").replace(/['"]/g, "").trim();
    const formattedFamily = family.split(",").map(f => {
      f = f.trim();
      return (f.includes(" ") && !f.startsWith("\"")) ? `"${f}"` : f;
    }).join(", ");

    const size = num(obj.fontsize, 0) || (sel === "h1" ? 5 : 3.7);
    const lineHeight = round2(size * (num(obj.lineHeight, 1) || 1));
    const spacing = num(obj.letterSpacing, 0);

    let s = S(sel) + " {\n";
    s += line('font-family', formattedFamily);
    s += line('font-size', size + vh);
    s += line('line-height', lineHeight + vh);
    s += line('color', obj.color);
    s += line('font-weight', obj.fontweight || "normal");
    s += line('font-style', obj.italic ? "italic" : "normal");
    s += line('text-transform', obj.texttransform || "none");
    s += line('font-variant', obj.fontvariant || "normal");
    if (spacing !== 0 || complete) s += line('letter-spacing', spacing + "em");
    s += fillLines(obj, 'backgroundColor', 'background-color');
    s += cornerLines(obj, complete, 'borderRadius', vh);
    s += line('border-style', obj.borderStyle || "none");
    if (obj.borderStyle && obj.borderStyle !== 'none') {
      s += line('border-width', PX1080(obj.borderWidth, vh));
      s += line('border-color', obj.borderColor || "#000000");
    }
    s += `  margin: ${(obj.marginTop || 0)}${vh} ${(obj.marginRight || 0)}${vw} ${(obj.marginBottom || 0)}${vh} ${(obj.marginLeft || 0)}${vw};\n`;
    s += `  padding: ${obj.paddingTop || 0}${vh} ${obj.paddingRight || 0}${vw} ${obj.paddingBottom || 0}${vh} ${obj.paddingLeft || 0}${vw};\n`;
    if (textAsColumn) {
      // Hinterlegung nur so breit wie der Text: an der Textausrichtung der Box festmachen
      s += line('align-self', fitLine(obj) ? { left: 'flex-start', center: 'center', right: 'flex-end' }[textAlign] : 'stretch');
      s += line('order', (sel === 'h2' && titleFirst) ? '-1' : '0');
    } else if (complete) {
      s += line('align-self', 'auto');
      s += line('order', '0');
    }
    s += "}\n\n";
    return s;
  };

  if (h1) css += textBlock("h1", h1);
  if (h2) css += textBlock("h2", h2);
  return css;
};

// Liest einen Verlauf zurück, wie gradientCss() ihn schreibt. Ergebnis: { color1, gradient } oder null.
export const parseGradient = (value) => {
    if (!value) return null;
    const color = '(rgba?\\([^)]*\\)|#[0-9a-fA-F]{3,8}|[a-zA-Z]+)';
    const stops = color + '\\s+(-?[\\d.]+)%\\s*,\\s*' + color + '\\s+(-?[\\d.]+)%';
    let m = value.match(new RegExp('^linear-gradient\\(\\s*(-?[\\d.]+)deg\\s*,\\s*' + stops + '\\s*\\)$'));
    let type = 'linear', angle = 90;
    if (m) angle = parseFloat(m[1]);
    else {
        m = value.match(new RegExp('^radial-gradient\\(\\s*(ellipse at center)\\s*,\\s*' + stops + '\\s*\\)$'));
        type = 'radial';
    }
    if (!m) return null;
    const p1 = parseFloat(m[3]), p2 = parseFloat(m[5]);
    return { color1: m[2], gradient: { type, angle, color2: m[4], mid: Math.round((p1 + p2) / 2 * 100) / 100, soft: Math.round((p2 - p1) * 100) / 100 } };
};

// Übernimmt die Füllung eines Elements aus dem CSS in die Einstellungen (Farbe, Verlauf oder keine)
const applyParsedFill = (obj, colorKey, color, image) => {
    // Bild als Box wird nur über die Einstellungen gesetzt; das CSS (durchsichtiger Hintergrund) ändert daran nichts
    if (obj && obj.bgMode === 'image') return;
    // auch Welle/Zacken (ein SVG-Bild) sind ein Verlauf - ihre Einstellungen lassen sich aus dem CSS nicht zurücklesen und bleiben stehen
    if (image && /gradient\(|data:image\/svg/i.test(image)) {
        const parsed = parseGradient(image);
        if (parsed) {
            obj[colorKey] = parsed.color1;
            obj.gradient = { ...(obj.gradient || {}), ...parsed.gradient };
        }
        obj.bgMode = 'gradient';
        return;
    }
    if (!color || /gradient\(/i.test(color)) return;
    // "transparent"/"none" bedeutet: keine Füllung - die gemerkte Farbe bleibt für später erhalten
    if (isTransparent(color)) obj.bgMode = 'none';
    else {
        obj[colorKey] = color;
        if (obj.bgMode !== 'solid') obj.bgMode = 'solid';
    }
};

export const parseCssToProperties = (css, design) => {
    if (!css || !design) return;

    // Helper to extract value from CSS text, testing multiple selector variants
    const extractValue = (selectors, prop) => {
        if (!Array.isArray(selectors)) selectors = [selectors];
        
        for (const selector of selectors) {
            // Escape special chars except the ones we might want to keep for flexibility
            const escapedSelector = selector.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
            // Try different variations of the selector as it might be written in CSS
            const variants = [
                escapedSelector,
                'div' + escapedSelector,
                escapedSelector.replace('\\.bb-box', '\\.white'),
                escapedSelector.replace('\\.bauchbinde-box', '\\.white'),
                'div\\.bauchbinde\\s*>\\s*' + escapedSelector
            ];

            for (const variant of variants) {
                const blockMatch = css.match(new RegExp(variant + '\\s*{([^{}]*)}', 'i'));
                if (blockMatch) {
                    const block = blockMatch[1];
                    const propMatch = block.match(new RegExp(prop + '\\s*:\\s*([^;]+);?', 'i'));
                    if (propMatch) {
                        return propMatch[1].trim().replace(/['"]/g, '').replace(/!important/g, '').trim();
                    }
                }
            }
        }
        return null;
    };

    if (design.container) {
        const isZero = (v) => v && parseFloat(v) === 0;
        const is100 = (v) => v && (v === '100%' || parseFloat(v) === 100);

        ['left', 'right', 'width'].forEach(p => {
            const v = extractValue('.bauchbinde', p);
            if (v && v !== 'auto') {
                const isDefault = ((p === 'left' || p === 'right') && isZero(v)) || (p === 'width' && is100(v));
                if (!isDefault) {
                    design.container[p].value = parseFloat(v) || 0;
                    design.container[p].enabled = true;
                }
            }
        });

        ['top', 'bottom', 'height'].forEach(p => {
            const v = extractValue('.bauchbinde', p);
            if (v && v !== 'auto') {
                design.container[p].value = parseFloat(v) || 0;
                design.container[p].enabled = true;
            }
        });
    }

    const justify = extractValue('.bauchbinde', 'justify-content');
    if (justify) design.white.divalign = ['flex-start', 'center', 'flex-end'].indexOf(justify);

    const boxSelectors = ['.bauchbinde-box', '.bb-box', '.white'];
    
    const minWidth = extractValue(boxSelectors, 'min-width');
    const fixedWidth = extractValue(boxSelectors, 'width');
    if (minWidth) { design.white.width = parseFloat(minWidth); design.white.fixedWidth = false; }
    else if (fixedWidth) { design.white.width = parseFloat(fixedWidth); design.white.fixedWidth = true; }
    
    const minHeight = extractValue(boxSelectors, 'min-height');
    const fixedHeight = extractValue(boxSelectors, 'height');
    if (minHeight) { design.white.height = parseFloat(minHeight); design.white.fixedHeight = false; }
    else if (fixedHeight) { design.white.height = parseFloat(fixedHeight); design.white.fixedHeight = true; }

    const bg = extractValue(boxSelectors, 'background') || extractValue(boxSelectors, 'background-color');
    applyParsedFill(design.white, 'color', bg, extractValue(boxSelectors, 'background-image'));
    const radius = extractValue(boxSelectors, 'border-radius');
    if (radius) design.white.borderradius = parseFloat(radius);

    const bS = extractValue(boxSelectors, 'border-style');
    if (bS) design.white.borderStyle = bS;
    const bW = extractValue(boxSelectors, 'border-width');
    if (bW) design.white.borderWidth = parseFloat(bW);
    const bC = extractValue(boxSelectors, 'border-color');
    if (bC) design.white.borderColor = bC;
    
    // Check combined border shorthand
    const bComb = extractValue(boxSelectors, 'border');
    if (bComb) {
        const parts = bComb.split(' ');
        if (parts.length >= 3) {
            design.white.borderWidth = parseFloat(parts[0]);
            design.white.borderStyle = parts[1];
            design.white.borderColor = parts[2];
        }
    }

    const padding = extractValue(boxSelectors, 'padding');
    if (padding) {
        const parts = padding.split(/\s+/).map(p => parseFloat(p) || 0);
        if (parts.length === 1) {
            design.white.paddingTop = design.white.paddingRight = design.white.paddingBottom = design.white.paddingLeft = parts[0];
        } else if (parts.length === 2) {
            design.white.paddingTop = design.white.paddingBottom = parts[0];
            design.white.paddingRight = design.white.paddingLeft = parts[1];
        } else if (parts.length === 3) {
            design.white.paddingTop = parts[0];
            design.white.paddingRight = design.white.paddingLeft = parts[1];
            design.white.paddingBottom = parts[2];
        } else if (parts.length >= 4) {
            design.white.paddingTop = parts[0];
            design.white.paddingRight = parts[1];
            design.white.paddingBottom = parts[2];
            design.white.paddingLeft = parts[3];
        }
    }
    
    const overflow = extractValue(boxSelectors, 'overflow');
    if (overflow) design.white.overflow = overflow;
    const textOverflow = extractValue('.text', 'overflow');
    if (textOverflow) design.white.textOverflow = textOverflow;

    const tRad = extractValue('.text', 'border-radius');
    if (tRad && design.textStyle) design.textStyle.borderRadius = parseFloat(tRad);
    const tBS = extractValue('.text', 'border-style');
    if (tBS && design.textStyle) design.textStyle.borderStyle = tBS;
    const tBW = extractValue('.text', 'border-width');
    if (tBW && design.textStyle) design.textStyle.borderWidth = parseFloat(tBW);
    const tBC = extractValue('.text', 'border-color');
    if (tBC && design.textStyle) design.textStyle.borderColor = tBC;

    const tComb = extractValue('.text', 'border');
    if (tComb && design.textStyle) {
        const parts = tComb.split(' ');
        if (parts.length >= 3) {
            design.textStyle.borderWidth = parseFloat(parts[0]);
            design.textStyle.borderStyle = parts[1];
            design.textStyle.borderColor = parts[2];
        }
    }

    const mt = extractValue('.text', 'margin-top');
    if (mt && design.textStyle) design.textStyle.marginTop = parseFloat(mt);
    const mr = extractValue('.text', 'margin-right');
    if (mr && design.textStyle) design.textStyle.marginRight = parseFloat(mr);
    const mb = extractValue('.text', 'margin-bottom');
    if (mb && design.textStyle) design.textStyle.marginBottom = parseFloat(mb);
    const ml = extractValue('.text', 'margin-left');
    if (ml && design.textStyle) design.textStyle.marginLeft = parseFloat(ml);

    const margin = extractValue('.text', 'margin');
    if (margin && design.textStyle) {
        const parts = margin.split(/\s+/).map(p => parseFloat(p) || 0);
        if (parts.length === 1) {
            design.textStyle.marginTop = design.textStyle.marginRight = design.textStyle.marginBottom = design.textStyle.marginLeft = parts[0];
        } else if (parts.length === 2) {
            design.textStyle.marginTop = design.textStyle.marginBottom = parts[0];
            design.textStyle.marginRight = design.textStyle.marginLeft = parts[1];
        } else if (parts.length === 3) {
            design.textStyle.marginTop = parts[0];
            design.textStyle.marginRight = design.textStyle.marginLeft = parts[1];
            design.textStyle.marginBottom = parts[2];
        } else if (parts.length >= 4) {
            design.textStyle.marginTop = parts[0];
            design.textStyle.marginRight = parts[1];
            design.textStyle.marginBottom = parts[2];
            design.textStyle.marginLeft = parts[3];
        }
    }

    const flexAlign = extractValue(boxSelectors, 'align-items');
    if (flexAlign) design.white.flexAlign = flexAlign;
    const flexJustify = extractValue(boxSelectors, 'justify-content');
    if (flexJustify) design.white.flexJustify = flexJustify;
    const gap = extractValue(boxSelectors, 'gap');
    if (gap) design.white.flexGap = parseFloat(gap);

    const parseText = (sel, obj) => {
        let family = extractValue(sel, 'font-family');
        if (family) { 
            family = family.replace(/!important/g, '').replace(/['"]/g, '').trim();
            obj.fontfamily = family; 
        }
        const size = extractValue(sel, 'font-size');
        if (size) obj.fontsize = parseFloat(size);
        const color = extractValue(sel, 'color');
        if (color) obj.color = color;
        const weight = extractValue(sel, 'font-weight');
        if (weight) obj.fontweight = weight;
        const style = extractValue(sel, 'font-style');
        if (style) obj.italic = (style === 'italic');
        const transform = extractValue(sel, 'text-transform');
        if (transform) obj.texttransform = transform;
        const variant = extractValue(sel, 'font-variant');
        if (variant) obj.fontvariant = variant;
        const bg = extractValue(sel, 'background-color') || extractValue(sel, 'background');
        applyParsedFill(obj, 'backgroundColor', bg, extractValue(sel, 'background-image'));
        const rad = extractValue(sel, 'border-radius');
        if (rad) obj.borderRadius = parseFloat(rad);

        const bS = extractValue(sel, 'border-style');
        if (bS) obj.borderStyle = bS;
        const bW = extractValue(sel, 'border-width');
        if (bW) obj.borderWidth = parseFloat(bW);
        const bC = extractValue(sel, 'border-color');
        if (bC) obj.borderColor = bC;

        const bComb = extractValue(sel, 'border');
        if (bComb) {
            const parts = bComb.split(' ');
            if (parts.length >= 3) {
                obj.borderWidth = parseFloat(parts[0]);
                obj.borderStyle = parts[1];
                obj.borderColor = parts[2];
            }
        }

        const margin = extractValue(sel, 'margin');
        if (margin) {
            const parts = margin.split(/\s+/).map(p => parseFloat(p) || 0);
            if (parts.length === 1) {
                obj.marginTop = obj.marginRight = obj.marginBottom = obj.marginLeft = parts[0];
            } else if (parts.length === 2) {
                obj.marginTop = obj.marginBottom = parts[0];
                obj.marginRight = obj.marginLeft = parts[1];
            } else if (parts.length === 3) {
                obj.marginTop = parts[0];
                obj.marginRight = obj.marginLeft = parts[1];
                obj.marginBottom = parts[2];
            } else if (parts.length >= 4) {
                obj.marginTop = parts[0];
                obj.marginRight = parts[1];
                obj.marginBottom = parts[2];
                obj.marginLeft = parts[3];
            }
        }
        // Direct single margin parsing (higher priority for !important values in migration)
        const mt = extractValue(sel, 'margin-top'); if (mt) obj.marginTop = parseFloat(mt);
        const mr = extractValue(sel, 'margin-right'); if (mr) obj.marginRight = parseFloat(mr);
        const mb = extractValue(sel, 'margin-bottom'); if (mb) obj.marginBottom = parseFloat(mb);
        const ml = extractValue(sel, 'margin-left'); if (ml) obj.marginLeft = parseFloat(ml);

        const padding = extractValue(sel, 'padding');
        if (padding) {
            const parts = padding.split(/\s+/).map(p => parseFloat(p) || 0);
            if (parts.length === 1) {
                obj.paddingTop = obj.paddingRight = obj.paddingBottom = obj.paddingLeft = parts[0];
            } else if (parts.length === 2) {
                obj.paddingTop = obj.paddingBottom = parts[0];
                obj.paddingRight = obj.paddingLeft = parts[1];
            } else if (parts.length === 3) {
                obj.paddingTop = parts[0];
                obj.paddingRight = obj.paddingLeft = parts[1];
                obj.paddingBottom = parts[2];
            } else if (parts.length >= 4) {
                obj.paddingTop = parts[0];
                obj.paddingRight = parts[1];
                obj.paddingBottom = parts[2];
                obj.paddingLeft = parts[3];
            }
        }
    };
    if (design.h1) parseText('h1', design.h1);
    if (design.h2) parseText('h2', design.h2);

    const parseImg = (sel, obj) => {
        if (!obj) return;
        // "auto" steht in den Einstellungen als 0
        const size = (v) => (Number.isFinite(parseFloat(v)) ? parseFloat(v) : 0);
        const h = extractValue(sel, 'height');
        if (h) obj.height = size(h);
        const w = extractValue(sel, 'width');
        if (w) obj.width = size(w);
        const r = extractValue(sel, 'border-radius');
        if (r) obj.radius = parseFloat(r);
        const o = extractValue(sel, 'opacity');
        if (o) obj.opacity = parseFloat(o);
        const ml = extractValue(sel, 'margin-left');
        if (ml) obj.marginLeft = parseFloat(ml);
        const mr = extractValue(sel, 'margin-right');
        if (mr) obj.marginRight = parseFloat(mr);
        const p = extractValue(sel, 'position');
        if (p) obj.position = p;
        const x = extractValue(sel, 'left');
        if (x) obj.x = parseFloat(x);
        const y = extractValue(sel, 'top');
        if (y) obj.y = parseFloat(y);
    };
    if (design.logoStyle) parseImg('.logo', design.logoStyle);
    if (design.imageStyle) parseImg('.image', design.imageStyle);
};
