// Ansicht ("Ganzes Bild" / "Nah dran") und Hintergrund eines Vorschau- oder Ausgabe-Fensters in der App.
// Jedes Fenster merkt sich seine Einstellung einzeln (im Browser-Speicher des App-Fensters).
// Das ist reine Ansichtssache: an den echten Ausgängen ändert sich dadurch nichts.
import { ref, watch } from 'vue';

export const VIEW_ZOOM_OPTIONS = [
    { value: false, label: 'Ganzes Bild' },
    { value: true, label: 'Nah dran' }
];
export const VIEW_BG_OPTIONS = [
    { value: 'checker', label: 'Karo' },
    { value: 'dark', label: 'Schwarz' },
    { value: 'light', label: 'Hell' },
    { value: 'video', label: 'Bild' }
];
// Karo zeigt am ehrlichsten, was durchsichtig ist - deshalb überall der Standard
export const DEFAULT_VIEW_BG = 'checker';

const read = (key) => {
    try { return JSON.parse(localStorage.getItem(key) || 'null'); } catch (e) { return null; }
};

// name: eindeutiger Name des Fensters, z. B. 'uebersicht-ausgabe'
// Ab Version 5.0 starten alle Fenster einmal neu mit Karo (neuer Speicher-Name 'bb-view2-'),
// danach merkt sich jedes Fenster wieder, was man eingestellt hat.
// defaults.keepZoom === false: die Ansicht (Ganzes Bild / Nah dran) wird nicht gemerkt - das Fenster startet immer mit defaults.zoom
export function usePreviewView(name, defaults = {}) {
    const key = 'bb-view2-' + name;
    const saved = read(key) || {};
    const bg = ref(VIEW_BG_OPTIONS.some((o) => o.value === saved.bg) ? saved.bg : (defaults.bg || DEFAULT_VIEW_BG));
    const keepZoom = defaults.keepZoom !== false;
    const zoom = ref(keepZoom && typeof saved.zoom === 'boolean' ? saved.zoom : !!defaults.zoom);
    const store = () => { try { localStorage.setItem(key, JSON.stringify({ bg: bg.value, zoom: zoom.value })); } catch (e) { /* nur eine Bequemlichkeit */ } };
    watch([bg, zoom], store);
    return { bg, zoom };
}
