// Beispiel-Logo in den Vorschauen: Ist noch kein eigenes Logo geladen, zeigen die Vorschauen (Gestaltung, Animation,
// Bearbeiten-Fenster) auf Wunsch das Bauchbinder-Logo – so sieht man, wie ein Logo sitzt und sich bewegt.
// Nur für die Vorschauen in der App, nie für eine Ausgabe.
import { ref, computed, watch } from 'vue';
import { SAMPLE_LOGO } from './sample-media.js';

const KEY = 'bb-sample-logo';
const read = () => { try { return localStorage.getItem(KEY) === '1'; } catch (e) { return false; } };
export const sampleLogoOn = ref(read());
watch(sampleLogoOn, (on) => { try { localStorage.setItem(KEY, on ? '1' : '0'); } catch (e) { /* nur eine Bequemlichkeit */ } });
// zwischen Fenstern (Hauptfenster und Bearbeiten-Fenster) abgleichen
if (typeof window !== 'undefined') window.addEventListener('storage', (e) => { if (e.key === KEY) sampleLogoOn.value = e.newValue === '1'; });

// Bild für die Vorschau-Seite (leer = kein Beispiel-Logo). Ein eigenes Logo geht immer vor (siehe playout-engine.js).
export const sampleLogoSrc = computed(() => (sampleLogoOn.value ? SAMPLE_LOGO : ''));
