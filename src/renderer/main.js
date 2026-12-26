import { createApp } from 'vue';
import draggable from 'vuedraggable';

// CSS remains in Vite for hot reloading and easy management
import 'fomantic-ui-css/semantic.min.css';
import './style.css'; 
import './shell.css';
import './design-ui.css';

import App from './App.vue';
import { initI18n, trDialog, tr } from './i18n.js';

// Sprache der Oberfläche (Deutsch/Englisch) - vor dem Aufbau der Oberfläche
initI18n();

// Rückfragen (confirm/alert) über die Dialoge von Windows/macOS statt über die des Browsers:
// Nach einem Browser-Dialog nimmt ein Electron-Fenster unter Windows oft keine Tastatur mehr an,
// man kann dann z. B. keinen Text mehr eintippen.
if (typeof window !== 'undefined' && window.require) {
    try {
        const { ipcRenderer } = window.require('electron');
        // Texte gehen in der gewählten Sprache an den Dialog (trDialog/tr lassen Deutsch unverändert)
        window.confirm = (message) => ipcRenderer.sendSync('bb-dialog', { kind: 'confirm', message: trDialog(String(message ?? '')) }) === true;
        window.alert = (message) => { ipcRenderer.sendSync('bb-dialog', { kind: 'alert', message: trDialog(String(message ?? '')) }); };
        // Auswahl zwischen mehreren Knöpfen; Antwort ist die Nummer des gedrückten Knopfs (cancelId beim Schließen)
        window.bbChoice = (message, buttons, opts = {}) => Number(ipcRenderer.sendSync('bb-dialog', { kind: 'choice', message: trDialog(String(message ?? '')), buttons: (buttons || []).map((b) => tr(String(b))), ...opts }));
        // Menü "Edit › Undo/Redo": steht der Cursor in einem Textfeld, gilt es dort; sonst bekommt es die Seite (Liste)
        ipcRenderer.on('bb-menu-edit', (event, action) => {
            const el = document.activeElement;
            const inText = el && el !== document.body && (el.isContentEditable || el.tagName === 'INPUT' || el.tagName === 'TEXTAREA' || (el.closest && el.closest('.cm-editor')));
            if (inText) ipcRenderer.send('bb-native-edit', action);
            else window.dispatchEvent(new CustomEvent('bb-menu-edit', { detail: action }));
        });
    } catch (e) { /* ohne Electron (z. B. im Browser) bleiben die normalen Dialoge */ }
}

const app = createApp(App);

app.component('draggable', draggable);

app.mount('#app');
