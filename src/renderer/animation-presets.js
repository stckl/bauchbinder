// Fertige Animationen (Vorlagen). Jede beschreibt das Einblenden in Klartext-Effekten;
// das Ausblenden ist dasselbe rückwärts (mirrorSteps), damit beides zusammenpasst.
import { makeStep, mirrorSteps } from './animation-fx.js';

const show = (selector, fx, duration, delay = 0, easing = 'easeOutCubic', extra = {}) =>
    makeStep(selector, fx, 'show', { duration, delay, easing, ...extra });

// Gruppen der fertigen Animationen (Überschriften in der Auswahl)
export const ANIMATION_GROUPS = [
    { id: 'ganz', label: 'Als Ganzes', note: 'die Bauchbinde kommt in einem Stück' },
    { id: 'box-text', label: 'Erst die Box, dann der Text', note: 'zwei Schritte' },
    { id: 'zeilen', label: 'Jede Zeile für sich', note: 'Box, Akzentlinie, Logo, Bild, Name und Titel haben je einen eigenen Auftritt' }
];

const preset = (id, group, label, note, showSteps, hideSteps) => ({ id, group, label, note, show: showSteps, hide: hideSteps || mirrorSteps(showSteps) });

// Zeiten bewusst ruhig: lange Wege mit weichen Kurven, Folgendes startet erst, wenn das Vorherige (fast) angekommen ist.
export const ANIMATION_PRESETS = [
    // ---------- Als Ganzes ----------
    preset('fade', 'ganz', 'Überblenden', 'Die ganze Bauchbinde wird weich sichtbar.', [
        show('.bauchbinde-instance', { kind: 'fade' }, 800, 0, 'easeInOutSine')
    ]),
    preset('kurz', 'ganz', 'Kurz und sachlich', 'Unaufgeregt: ein kleines Stück von unten mit Überblenden.', [
        show('.bauchbinde-instance', { kind: 'slide', dir: 'bottom', edge: false, distance: 1.5, fade: true }, 600, 0, 'easeOutCubic')
    ]),
    preset('slideleft', 'ganz', 'Von links', 'Die ganze Bauchbinde gleitet vom linken Bildrand herein.', [
        show('.bauchbinde-instance', { kind: 'slide', dir: 'left', edge: true, distance: 5, fade: false }, 1400, 0, 'easeInOutSine')
    ]),
    preset('slideright', 'ganz', 'Von rechts', 'Die ganze Bauchbinde gleitet vom rechten Bildrand herein.', [
        show('.bauchbinde-instance', { kind: 'slide', dir: 'right', edge: true, distance: 5, fade: false }, 1400, 0, 'easeInOutSine')
    ]),
    preset('slideup', 'ganz', 'Von unten', 'Die ganze Bauchbinde steigt vom unteren Bildrand auf.', [
        show('.bauchbinde-instance', { kind: 'slide', dir: 'bottom', edge: true, distance: 5, fade: false }, 1000, 0, 'easeOutCubic')
    ]),

    // ---------- Erst die Box, dann der Text ----------
    preset('sanft', 'box-text', 'Sanft gleiten', 'Die Box gleitet ein kurzes Stück herein, danach folgt der Text. Ruhig und seriös.', [
        show('.bauchbinde-box', { kind: 'slide', dir: 'left', edge: false, distance: 3, fade: true }, 900, 0, 'easeOutCubic'),
        show('.text', { kind: 'slide', dir: 'left', edge: false, distance: 1.5, fade: true }, 800, 450, 'easeOutCubic')
    ]),
    preset('wipe', 'box-text', 'Aufdecken', 'Die Box wird von links aufgedeckt, danach erscheint der Text.', [
        show('.bauchbinde-box', { kind: 'reveal', dir: 'left', fade: false }, 900, 0, 'easeInOutCubic'),
        show('.text', { kind: 'slide', dir: 'left', edge: false, distance: 1.5, fade: true }, 700, 650, 'easeOutCubic')
    ]),
    preset('zoom', 'box-text', 'Aufzoomen', 'Die Box wächst leicht auf ihre Größe, danach kommt der Text.', [
        show('.bauchbinde-box', { kind: 'zoom', scale: 90, origin: 'left', fade: true }, 800, 0, 'easeOutCubic'),
        show('.text', { kind: 'fade' }, 600, 500, 'easeInOutSine')
    ]),
    preset('akzent', 'box-text', 'Akzentlinie zuerst', 'Erst die Akzentlinie, dann öffnet sich die Box, dann der Text. Für Gestaltungen mit einer Akzentlinie links.', [
        show('.accent', { kind: 'reveal', dir: 'top', fade: false }, 500, 0, 'easeInOutSine'),
        show('.bauchbinde-box', { kind: 'reveal', dir: 'left', fade: false }, 800, 400, 'easeInOutCubic'),
        show('.text', { kind: 'fade' }, 600, 1050, 'easeInOutSine')
    ]),
    preset('slideup_textdelay', 'box-text', 'Von unten, Text später', 'Die Box steigt vom unteren Bildrand auf; erst wenn sie steht, kommt der Text.', [
        show('.bauchbinde-box', { kind: 'slide', dir: 'bottom', edge: true, distance: 5, fade: false }, 900, 0, 'easeOutCubic'),
        show('.text', { kind: 'slide', dir: 'bottom', edge: false, distance: 2, fade: true }, 700, 800, 'easeOutCubic')
    ]),
    preset('schwung', 'box-text', 'Schwung', 'Die Box fährt zügig vom linken Bildrand herein und bremst weich ab, der Text zieht nach. Für kräftige, sportliche Gestaltungen.', [
        show('.bauchbinde-box', { kind: 'slide', dir: 'left', edge: true, distance: 5, fade: false }, 950, 0, 'easeOutExpo'),
        show('.text', { kind: 'slide', dir: 'left', edge: false, distance: 4, fade: true }, 800, 300, 'easeOutCubic')
    ]),
    preset('words', 'box-text', 'Wort für Wort', 'Die Box blendet ein, der Name erscheint Wort für Wort, dann der Titel.', [
        show('.bauchbinde-box', { kind: 'fade' }, 600, 0, 'easeInOutSine'),
        show('h1', { kind: 'slide', dir: 'bottom', edge: false, distance: 1.5, fade: true }, 700, 400, 'easeOutCubic', { split: 'words', stagger: 150 }),
        show('h2', { kind: 'fade' }, 700, 1000, 'easeInOutSine')
    ]),
    preset('chars', 'box-text', 'Buchstabe für Buchstabe', 'Die Box wird aufgedeckt, der Name baut sich Buchstabe für Buchstabe auf, dann der Titel.', [
        show('.bauchbinde-box', { kind: 'reveal', dir: 'left', fade: false }, 800, 0, 'easeInOutCubic'),
        show('h1', { kind: 'fade' }, 350, 650, 'easeInOutSine', { split: 'chars', stagger: 45 }),
        show('h2', { kind: 'fade' }, 700, 1300, 'easeInOutSine')
    ]),

    // ---------- Jede Zeile für sich ----------
    preset('staffel', 'zeilen', 'Gestaffelt', 'Die Box wird aufgedeckt, dann kommen Akzentlinie, Logo, Bild, Name und Titel kurz nacheinander. Passt zu fast jeder Gestaltung.', [
        show('.bauchbinde-box', { kind: 'reveal', dir: 'left', fade: false }, 800, 0, 'easeInOutCubic'),
        show('.accent', { kind: 'fade' }, 500, 250, 'easeInOutSine'),
        show('.logo', { kind: 'zoom', scale: 70, origin: 'center', fade: true }, 600, 350, 'easeOutCubic'),
        show('.image', { kind: 'zoom', scale: 70, origin: 'center', fade: true }, 600, 420, 'easeOutCubic'),
        show('h1', { kind: 'slide', dir: 'bottom', edge: false, distance: 1.5, fade: true }, 700, 450, 'easeOutCubic'),
        show('h2', { kind: 'slide', dir: 'bottom', edge: false, distance: 1.5, fade: true }, 700, 650, 'easeOutCubic')
    ]),
    preset('linie-text', 'zeilen', 'Linie, dann Text', 'Die Akzentlinie zieht sich auf, dann steigen Name und Titel nacheinander auf. Schön bei einer Linie unter oder über dem Text.', [
        show('.bauchbinde-box', { kind: 'fade' }, 450, 0, 'easeInOutSine'),
        show('.accent', { kind: 'reveal', dir: 'left', fade: false }, 700, 150, 'easeInOutCubic'),
        show('.logo', { kind: 'fade' }, 600, 400, 'easeInOutSine'),
        show('.image', { kind: 'fade' }, 600, 400, 'easeInOutSine'),
        show('h1', { kind: 'slide', dir: 'bottom', edge: false, distance: 2, fade: true }, 800, 500, 'easeOutCubic'),
        show('h2', { kind: 'slide', dir: 'bottom', edge: false, distance: 2, fade: true }, 800, 700, 'easeOutCubic')
    ]),
    preset('gegenlauf', 'zeilen', 'Gegenläufig', 'Der Name gleitet von links herein, der Titel von rechts – sie treffen sich. Schön, wenn Name und Titel eigene Flächen haben.', [
        show('.bauchbinde-box', { kind: 'fade' }, 600, 0, 'easeInOutSine'),
        show('.accent', { kind: 'fade' }, 500, 200, 'easeInOutSine'),
        show('.logo', { kind: 'fade' }, 600, 250, 'easeInOutSine'),
        show('.image', { kind: 'fade' }, 600, 250, 'easeInOutSine'),
        show('h1', { kind: 'slide', dir: 'left', edge: false, distance: 4, fade: true }, 900, 100, 'easeOutCubic'),
        show('h2', { kind: 'slide', dir: 'right', edge: false, distance: 4, fade: true }, 900, 250, 'easeOutCubic')
    ]),
    preset('vorhang', 'zeilen', 'Vorhang', 'Die Box rollt sich von oben auf, dann werden Name und Titel Zeile für Zeile von links aufgedeckt.', [
        show('.bauchbinde-box', { kind: 'reveal', dir: 'top', fade: false }, 700, 0, 'easeInOutCubic'),
        show('.accent', { kind: 'fade' }, 500, 250, 'easeInOutSine'),
        show('.logo', { kind: 'fade' }, 600, 350, 'easeInOutSine'),
        show('.image', { kind: 'fade' }, 600, 350, 'easeInOutSine'),
        show('h1', { kind: 'reveal', dir: 'left', fade: false }, 750, 200, 'easeInOutCubic'),
        show('h2', { kind: 'reveal', dir: 'left', fade: false }, 750, 450, 'easeInOutCubic')
    ]),
    preset('mitte', 'zeilen', 'Aus der Mitte', 'Die Box wächst aus ihrer Mitte, dann steigen Name und Titel nacheinander auf. Für mittig gesetzte Gestaltungen.', [
        show('.bauchbinde-box', { kind: 'zoom', scale: 86, origin: 'center', fade: true }, 800, 0, 'easeOutCubic'),
        show('.accent', { kind: 'fade' }, 500, 350, 'easeInOutSine'),
        show('.logo', { kind: 'fade' }, 600, 350, 'easeInOutSine'),
        show('.image', { kind: 'fade' }, 600, 350, 'easeInOutSine'),
        show('h1', { kind: 'slide', dir: 'bottom', edge: false, distance: 1.5, fade: true }, 700, 350, 'easeOutCubic'),
        show('h2', { kind: 'slide', dir: 'bottom', edge: false, distance: 1.5, fade: true }, 700, 550, 'easeOutCubic')
    ]),
    preset('pop', 'zeilen', 'Aufpoppen', 'Lebendig: Box, Logo und Bild springen mit leichtem Überschwung auf, Name und Titel rutschen nach.', [
        show('.bauchbinde-box', { kind: 'zoom', scale: 85, origin: 'left', fade: true }, 650, 0, 'easeOutBack'),
        show('.accent', { kind: 'fade' }, 400, 250, 'easeInOutSine'),
        show('.logo', { kind: 'zoom', scale: 50, origin: 'center', fade: true }, 600, 250, 'easeOutBack'),
        show('.image', { kind: 'zoom', scale: 50, origin: 'center', fade: true }, 600, 300, 'easeOutBack'),
        show('h1', { kind: 'slide', dir: 'left', edge: false, distance: 2, fade: true }, 600, 350, 'easeOutCubic'),
        show('h2', { kind: 'slide', dir: 'left', edge: false, distance: 2, fade: true }, 600, 480, 'easeOutCubic')
    ]),
    preset('logo-zuerst', 'zeilen', 'Logo zuerst', 'Erst erscheint das Logo, dann öffnet sich die Box und der Text folgt. Am schönsten mit einem Logo neben oder über der Box.', [
        show('.logo', { kind: 'zoom', scale: 60, origin: 'center', fade: true }, 700, 0, 'easeOutBack'),
        show('.image', { kind: 'zoom', scale: 60, origin: 'center', fade: true }, 700, 100, 'easeOutBack'),
        show('.bauchbinde-box', { kind: 'reveal', dir: 'left', fade: false }, 800, 350, 'easeInOutCubic'),
        show('.accent', { kind: 'fade' }, 500, 700, 'easeInOutSine'),
        show('h1', { kind: 'slide', dir: 'left', edge: false, distance: 1.5, fade: true }, 700, 800, 'easeOutCubic'),
        show('h2', { kind: 'slide', dir: 'left', edge: false, distance: 1.5, fade: true }, 700, 950, 'easeOutCubic')
    ]),
    preset('kaskade', 'zeilen', 'Wortkaskade', 'Die Box wird aufgedeckt, dann erscheinen Name und Titel Wort für Wort von unten.', [
        show('.bauchbinde-box', { kind: 'reveal', dir: 'left', fade: false }, 800, 0, 'easeInOutCubic'),
        show('.accent', { kind: 'fade' }, 500, 300, 'easeInOutSine'),
        show('.logo', { kind: 'fade' }, 600, 400, 'easeInOutSine'),
        show('.image', { kind: 'fade' }, 600, 400, 'easeInOutSine'),
        show('h1', { kind: 'slide', dir: 'bottom', edge: false, distance: 1.5, fade: true }, 600, 500, 'easeOutCubic', { split: 'words', stagger: 140 }),
        show('h2', { kind: 'slide', dir: 'bottom', edge: false, distance: 1.2, fade: true }, 500, 900, 'easeOutCubic', { split: 'words', stagger: 90 })
    ]),
    preset('einschub', 'zeilen', 'Einschub', 'Wie in den Nachrichten: Die Box schiebt sich vom linken Bildrand herein, der Name zieht leicht nach, dann wird der Titel aufgedeckt.', [
        show('.bauchbinde-box', { kind: 'slide', dir: 'left', edge: true, distance: 5, fade: false }, 1000, 0, 'easeOutCubic'),
        show('h1', { kind: 'slide', dir: 'left', edge: false, distance: 3, fade: false }, 1300, 0, 'easeOutCubic'),
        show('.accent', { kind: 'fade' }, 400, 500, 'easeInOutSine'),
        show('.logo', { kind: 'zoom', scale: 70, origin: 'center', fade: true }, 600, 600, 'easeOutCubic'),
        show('.image', { kind: 'zoom', scale: 70, origin: 'center', fade: true }, 600, 600, 'easeOutCubic'),
        show('h2', { kind: 'reveal', dir: 'left', fade: false }, 700, 650, 'easeInOutCubic')
    ])
];

// für ältere Stellen, die die Vorlagen über ihre Kennung suchen
export const PRESETS = Object.fromEntries(ANIMATION_PRESETS.map((p) => [p.id, p]));

// Kennung der fertigen Animation, der diese Animation genau entspricht (sonst null)
export const presetIdOf = (animation) => {
    if (!animation) return null;
    const show = JSON.stringify(animation.show), hide = JSON.stringify(animation.hide);
    const p = ANIMATION_PRESETS.find((x) => JSON.stringify(x.show) === show && JSON.stringify(x.hide) === hide);
    return p ? p.id : null;
};

// Die Animation, mit der ein neues Projekt beginnt (einfaches Überblenden der Box), ist nichts Eigenes
const isStartAnimation = (animation) => {
    const one = (list, from, to) => Array.isArray(list) && list.length === 1 && Object.keys(list[0].properties || {}).join() === 'opacity'
        && Number(list[0].properties.opacity[0]) === from && Number(list[0].properties.opacity[1]) === to && !list[0].split;
    return one(animation.show, 0, 1) && one(animation.hide, 1, 0);
};

// Zeigen zwei Animationen dasselbe?
export const sameAnimation = (a, b) => !!a && !!b && JSON.stringify(a.show) === JSON.stringify(b.show) && JSON.stringify(a.hide) === JSON.stringify(b.hide);

// Selbst gebaut oder verändert? Dann geht beim Übernehmen einer fertigen Animation etwas verloren.
export const isOwnAnimation = (animation) => !!animation && !presetIdOf(animation) && !isStartAnimation(animation)
    && !!((animation.show && animation.show.length) || (animation.hide && animation.hide.length));
