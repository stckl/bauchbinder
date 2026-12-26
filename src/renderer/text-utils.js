// Namen und Titel werden als HTML gespeichert (Zeilenumbruch = <br>, Leerzeichen = &nbsp;).
// Für einzeilige Anzeigen in der Oberfläche wird daraus reiner Text gemacht.
export const plainText = (html) => String(html ?? '')
    .replace(/<br\s*\/?>/gi, ' ')
    .replace(/<[^>]*>/g, '')
    .replace(/&nbsp;/g, ' ')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&quot;/g, '"')
    .replace(/&amp;/g, '&')
    .replace(/\s+/g, ' ')
    .trim();

// Tastenkürzel-Vorsilbe passend zum Betriebssystem (in main.js registriert als Control+Alt+Ziffer)
export const hotkeyPrefix = (typeof process !== 'undefined' && process.platform === 'darwin') ? 'Ctrl+Opt' : 'Strg+Alt';

// Text in die Zwischenablage legen. Zuerst über die Web-Schnittstelle; nur wenn die
// nicht zur Verfügung steht, über die (in neueren Electron-Versionen abgekündigte) Electron-Funktion.
export async function copyText(text) {
    try {
        await navigator.clipboard.writeText(text);
    } catch (e) {
        window.require('electron').clipboard.writeText(text);
    }
}
