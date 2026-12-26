// Beispielbild in den Vorschauen: Hat die gezeigte Bauchbinde kein eigenes Bild, zeigt die Vorschau auf Wunsch
// ein neutrales Beispiel-Foto – so kann man unter „Bild“ Größe, Ecken, Rahmen usw. gestalten, ohne erst ein Bild
// in eine Bauchbinde zu laden. Nur für die Vorschauen in der App, nie für die Ausgabe.
import { ref, watch } from 'vue';
import { SAMPLE_PHOTO } from './sample-media.js';

const KEY = 'bb-sample-photo';
const read = () => { try { return localStorage.getItem(KEY) === '1'; } catch (e) { return false; } };
export const samplePhotoOn = ref(read());
watch(samplePhotoOn, (on) => { try { localStorage.setItem(KEY, on ? '1' : '0'); } catch (e) { /* nur eine Bequemlichkeit */ } });
// zwischen Fenstern (Hauptfenster und Bearbeiten-Fenster) abgleichen
if (typeof window !== 'undefined') window.addEventListener('storage', (e) => { if (e.key === KEY) samplePhotoOn.value = e.newValue === '1'; });

// Bauchbinde für die Vorschau: ohne eigenes Bild bekommt sie das Beispielbild, wenn es eingeschaltet ist
export const withSamplePhoto = (item) => {
    if (samplePhotoOn.value && item && !item.image) item.image = SAMPLE_PHOTO;
    return item;
};
