// Eigenes Hintergrundbild für die Ansicht "Bild" aller Vorschau- und Ausgabefenster der App.
// Gilt für alle Fenster (auch das Fenster einer einzelnen Bauchbinde) und bleibt nach einem Neustart erhalten.
// Es ist nur Ansichtssache: auf den echten Ausgängen erscheint es nie.
import { ref } from 'vue';

const KEY = 'bb-view-image';
export const viewImage = ref('');

const apply = (url) => {
    viewImage.value = url || '';
    if (typeof document === 'undefined') return;
    if (url) document.documentElement.style.setProperty('--bb-view-image', 'url("' + url + '")');
    else document.documentElement.style.removeProperty('--bb-view-image');
};
try { apply(localStorage.getItem(KEY) || ''); } catch (e) { /* ohne Speicher: Standardbild */ }
// andere Fenster der App ändern das Bild -> hier mitziehen
if (typeof window !== 'undefined') {
    window.addEventListener('storage', (event) => { if (event.key === KEY) apply(event.newValue || ''); });
}

// Bild verkleinern (höchstens 1920 x 1080) und als JPEG speichern, damit es klein bleibt
const shrink = (file) => new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error('Datei nicht lesbar'));
    reader.onload = () => {
        const img = new Image();
        img.onerror = () => reject(new Error('Kein Bild'));
        img.onload = () => {
            const scale = Math.min(1, 1920 / img.naturalWidth, 1080 / img.naturalHeight);
            const canvas = document.createElement('canvas');
            canvas.width = Math.max(1, Math.round(img.naturalWidth * scale));
            canvas.height = Math.max(1, Math.round(img.naturalHeight * scale));
            canvas.getContext('2d').drawImage(img, 0, 0, canvas.width, canvas.height);
            resolve(canvas.toDataURL('image/jpeg', 0.85));
        };
        img.src = reader.result;
    };
    reader.readAsDataURL(file);
});

export const setViewImageFile = async (file) => {
    if (!file) return false;
    const url = await shrink(file);
    try { localStorage.setItem(KEY, url); } catch (e) { alert('Das Bild ist zu groß. Bitte ein kleineres Bild wählen.'); return false; }
    apply(url);
    return true;
};
export const resetViewImage = () => {
    try { localStorage.removeItem(KEY); } catch (e) { /* egal */ }
    apply('');
};
