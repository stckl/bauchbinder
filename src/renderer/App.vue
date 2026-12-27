<template>
  <!-- Editor Modus -->
  <div v-if="windowMode === 'entry'">
    <EntryEditor />
  </div>
  
  <!-- Hauptfenster Modus -->
  <div v-else class="bb-shell">

    <!-- Navigation links -->
    <nav class="bb-nav" aria-label="Bereiche">
      <div class="bb-brand">
        <svg class="bb-brand-logo" width="40" height="40" viewBox="0 0 1024 1024" aria-hidden="true">
          <rect x="40" y="40" width="944" height="944" rx="214" fill="#23272E" stroke="rgba(255,255,255,0.14)" stroke-width="24"/>
          <circle cx="258" cy="268" r="58" fill="#E5373E"/>
          <rect x="176" y="548" width="44" height="276" rx="22" fill="#3DD68C"/>
          <rect x="262" y="548" width="586" height="140" rx="30" fill="#FFFFFF"/>
          <rect x="262" y="718" width="404" height="106" rx="26" fill="#8D97A5"/>
        </svg>
        <span class="bb-brand-name">Bauchbinder</span>
      </div>
      <!-- Sprache der Oberfläche -->
      <div class="bb-lang" role="group" :aria-label="lang === 'en' ? 'Interface language' : 'Sprache der Oberfläche'" data-no-i18n>
        <button v-for="l in LANGS" :key="l.code" type="button" class="bb-lang-btn" :class="{ 'is-on': lang === l.code }" :aria-pressed="lang === l.code" :title="l.label" @click="setLang(l.code)">
          <svg v-if="l.code === 'de'" class="bb-flag" viewBox="0 0 5 3" aria-hidden="true"><rect width="5" height="1" y="0" fill="#000000"/><rect width="5" height="1" y="1" fill="#DD0000"/><rect width="5" height="1" y="2" fill="#FFCE00"/></svg>
          <svg v-else class="bb-flag" viewBox="0 0 60 30" aria-hidden="true"><clipPath id="bbUkS"><path d="M0,0 v30 h60 v-30 z"/></clipPath><clipPath id="bbUkT"><path d="M30,15 h30 v15 z v15 h-30 z h-30 v-15 z v-15 h30 z"/></clipPath><g clip-path="url(#bbUkS)"><path d="M0,0 v30 h60 v-30 z" fill="#012169"/><path d="M0,0 L60,30 M60,0 L0,30" stroke="#FFFFFF" stroke-width="6"/><path d="M0,0 L60,30 M60,0 L0,30" clip-path="url(#bbUkT)" stroke="#C8102E" stroke-width="4"/><path d="M30,0 v30 M0,15 h60" stroke="#FFFFFF" stroke-width="10"/><path d="M30,0 v30 M0,15 h60" stroke="#C8102E" stroke-width="6"/></g></svg>
          <span>{{ l.label }}</span>
        </button>
      </div>

      <div class="bb-nav-list">
        <button v-for="item in navItems" :key="item.id" type="button" class="bb-nav-item"
                :class="{ 'is-active': activeTab === item.id }" :aria-current="activeTab === item.id ? 'page' : undefined"
                @click="activeTab = item.id">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" v-html="item.icon"></svg>
          {{ item.label }}
          <span v-if="item.id === 'output' && testPattern.pgm" class="bb-nav-test" title="Testbild läuft" aria-label="Testbild läuft"></span>
        </button>
      </div>

      <div class="bb-project">
        <span class="bb-project-label">Projekt</span>
        <button type="button" class="bb-project-file" :title="project.path || 'Zur Seite Projekt'" @click="activeTab = 'project'">
          <span v-if="project.name" class="bb-project-name" data-no-i18n>{{ project.name }}</span>
          <span v-else class="bb-project-name">Noch keine Datei</span>
          <span v-if="project.path" class="bb-project-state" :class="{ 'is-dirty': project.dirty }">{{ project.dirty ? 'geändert seit dem Speichern' : 'gespeichert' }}</span>
        </button>
        <div class="bb-project-actions">
          <button type="button" class="bb-btn" title="Datei öffnen und wählen, was übernommen wird" @click="openFromNav">Öffnen</button>
          <button type="button" class="bb-btn" :title="project.path ? 'Ganzes Projekt in ' + project.name + ' speichern' : 'Als Datei speichern'" @click="saveFromNav">{{ saveFlash ? 'Gespeichert' : 'Speichern' }}</button>
        </div>
        <p v-if="stateInfo.error" class="bb-error" role="alert">{{ stateInfo.error }}</p>
        <span v-else class="bb-project-label bb-autosave" :title="autosaveText">{{ autosaveText }}</span>
        <span class="bb-project-label bb-ip" :title="ipTitle">IP-Adresse: <span class="bb-ip-value">{{ ipText }}</span></span>
      </div>

      <div class="copy">2026 - with ❤️ from Simon &amp; Stocke version: {{ appversion }}</div>
    </nav>

    <div class="bb-main-col">

      <!-- ON-AIR-Leiste: immer sichtbar, egal auf welcher Seite -->
      <header class="bb-topbar">
        <div class="bb-status" aria-live="polite">
          <span class="bb-pill" :class="{ 'is-live': liveItem }">
            <span class="bb-pill-dot" aria-hidden="true"></span>{{ liveItem ? 'ON AIR' : 'OFF AIR' }}
          </span>
          <!-- PANIC: alles sofort ohne Animation raus; rot, solange etwas im Bild ist -->
          <button type="button" class="bb-btn bb-cut-btn" :class="{ 'is-armed': onScreen }" :title="'Alles sofort und ohne Animation aus dem Bild nehmen – für den Notfall. (' + hotkeyPrefix + '+Rücktaste)'" @click="cutAll()">
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M13 2 4 14h7l-1 8 9-12h-7l1-8z"/></svg>
            PANIC
          </button>
          <template v-if="liveItem">
            <span class="bb-status-num">{{ activeIndex + 1 }}</span>
            <span class="bb-status-name" data-no-i18n>{{ plainText(liveItem.name) }}</span>
            <span class="bb-status-title" data-no-i18n>{{ plainText(liveItem.title) }}</span>
            <span v-if="liveItem && autoHideLeft !== null" class="bb-pill is-countdown" title="Die Bauchbinde blendet von selbst aus (Einstellung auf der Seite „Bauchbinden“)">
              <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><circle cx="12" cy="13" r="8"/><path d="M12 9v4l2.5 2.5M9 2h6"/></svg><span>Aus in</span> {{ autoHideLeft }} s
            </span>
          </template>
          <span v-else class="bb-status-idle">Keine Bauchbinde im Bild</span>
          <span v-if="testPattern.pgm" class="bb-pill is-test" :title="'Testbild läuft – beenden auf der Seite „Ausgabe“'">
            <span class="bb-pill-dot" aria-hidden="true"></span>TESTBILD
          </span>
        </div>
        <div class="bb-topbar-actions bb-ctrl" role="group" aria-label="Steuerung">
          <button type="button" class="bb-btn bb-hide-btn" :class="{ 'is-live': liveItem }" :title="'Bauchbinde ausblenden (' + hotkeyPrefix + '+0)'" @click="stopLowerthird()">
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M3 3l18 18M10.6 6.2A9.7 9.7 0 0112 6c5 0 9 6 9 6a15 15 0 01-3 3.4M6.5 7.6A15 15 0 003 12s4 6 9 6a9 9 0 003.5-.7"/></svg>
            Ausblenden
          </button>
        </div>
      </header>
      <!-- kurzer Hinweis nach Rückgängig / Wiederholen -->
      <transition name="bb-toast">
        <div v-if="toast" class="bb-toast" role="status" aria-live="polite">{{ toast }}</div>
      </transition>

      <div class="bb-content">
        <div class="ui tab segment bb-tab-flush" :class="{ active: activeTab === 'items' }">
          <ItemsTab :is-active="activeTab === 'items'" />
        </div>

        <div class="ui tab segment bb-tab-flush" :class="{ active: activeTab === 'design' }">
          <DesignTab :is-active="activeTab === 'design'" />
        </div>

        <div class="ui tab segment bb-tab-flush" :class="{ active: activeTab === 'animation' }">
          <AnimationTab :is-active="activeTab === 'animation'" />
        </div>

        <div class="ui tab segment bb-tab-flush" :class="{ active: activeTab === 'output' }">
          <OutputTab />
        </div>

        <div class="ui tab segment bb-tab-flush" :class="{ active: activeTab === 'info' }">
          <InfoTab />
        </div>

        <div class="ui tab segment bb-tab-flush" :class="{ active: activeTab === 'project' }">
          <ProjectTab :autosave-text="autosaveText" :open-request="openRequest" :open-path-request="openPathRequest" :save-as-request="saveAsRequest" />
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { testPattern } from './test-pattern.js';
import { ref, computed, onMounted, nextTick, watch } from 'vue';
import ItemsTab from './components/ItemsTab.vue';
import DesignTab from './components/DesignTab.vue';
import AnimationTab from './components/AnimationTab.vue';
import OutputTab from './components/OutputTab.vue';
import InfoTab from './components/InfoTab.vue';
import ProjectTab from './components/ProjectTab.vue';
import { project, quickSave, newProject } from './project-io.js';
import EntryEditor from './components/EntryEditor.vue';
import { normalizeDesign } from './design-model.js';
import { lanIps } from './network-info.js';
import { lang, LANGS, setLang, tr } from './i18n.js';
import { state, activeIndex, animatingIndices, liveUid, autoHideAt, playout, groupList } from './store.js';
import { ensureUids } from './list-utils.js';
import { initHistory, undo, redo, lastAction, canUndo, canRedo } from './history.js';
import { plainText, hotkeyPrefix } from './text-utils.js';

// Browser-safe Electron access
const isElectron = typeof window !== 'undefined' && window.process && window.process.versions?.electron;
const ipc = isElectron ? window.require('electron').ipcRenderer : null;
const remote = isElectron ? window.require('@electron/remote') : null;
const dialog = remote ? remote.dialog : null;
const fs = isElectron ? window.require('fs') : null;

const activeTab = ref('items');
const appversion = ref(remote ? remote.app.getVersion() : '0.0.0');
const windowMode = ref(null);

// Navigation (Symbole als SVG-Pfade, 24er-Raster)
const navItems = [
    { id: 'items', label: 'Bauchbinden', icon: '<path d="M4 6h16M4 12h16M4 18h10"/>' },
    { id: 'design', label: 'Gestaltung', icon: '<path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/>' },
    { id: 'animation', label: 'Animation', icon: '<path d="M3 12h4l3-7 4 14 3-7h4"/>' },
    { id: 'output', label: 'Ausgabe', icon: '<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>' },
    { id: 'info', label: 'Info & Anbindung', icon: '<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>' },
    { id: 'project', label: 'Projekt', icon: '<path d="M4 7a2 2 0 012-2h4l2 2h6a2 2 0 012 2v8a2 2 0 01-2 2H6a2 2 0 01-2-2z"/>' }
];

// Die Bauchbinde, die gerade im Bild ist (für die ON-AIR-Leiste)
const liveItem = computed(() => (activeIndex.value >= 0 ? state.lowerthirds[activeIndex.value] || null : null));
// Etwas im Bild: auf Sendung oder gerade beim Ausblenden (auch das nimmt PANIC sofort raus)
const onScreen = computed(() => !!liveItem.value || animatingIndices.value.some((a) => a && a.type === 'hide'));

// Automatisches Sichern (Hauptprozess meldet Zeitpunkt oder Fehler)
const stateInfo = ref({ savedAt: null, error: null });
// IP-Adresse dieses Rechners (für Companion und Weblinks von einem zweiten Rechner); alle 15 s neu,
// falls sich das Netzwerk ändert (z. B. anderes WLAN)
const ips = ref(lanIps());
setInterval(() => { const now = lanIps(); if (now.join() !== ips.value.join()) ips.value = now; }, 15000);
const ipText = computed(() => (ips.value.length ? ips.value.join(' · ') : 'kein Netzwerk'));
const ipTitle = computed(() => (ips.value.length
    ? 'So erreichen andere Rechner Bauchbinder: http://' + ips.value[0] + ':5001 (Companion, Weblinks)'
    : 'Dieser Rechner ist gerade mit keinem Netzwerk verbunden'));
// „Automatisch gesichert · 21:32 Uhr“ – von einem anderen Tag mit Datum. Die Uhr läuft mit (jede Minute), damit nach
// Mitternacht das Datum dazukommt, auch wenn seitdem nichts gesichert wurde.
const clockNow = ref(Date.now());
setInterval(() => { clockNow.value = Date.now(); }, 60000);
const autosaveText = computed(() => {
    if (!stateInfo.value.savedAt) return 'Wird automatisch gesichert';
    const d = new Date(stateInfo.value.savedAt);
    const time = d.toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' });
    const sameDay = d.toDateString() === new Date(clockNow.value).toDateString();
    // Geschützte Leerzeichen: Mit Datum passt der Text unten links nicht in eine Zeile – dann bricht er nur nach dem „·“ um
    // („Automatisch gesichert ·“ / „07.12. 21:32 Uhr“) statt mit „…“ abgeschnitten zu werden
    const nb = '\u00a0';
    const when = (sameDay ? '' : d.toLocaleDateString('de-DE', { day: '2-digit', month: '2-digit' }) + nb) + time + nb + 'Uhr';
    return 'Automatisch' + nb + 'gesichert' + nb + '· ' + when;
});

const stopLowerthird = () => { 
    ipc.send('hide-lowerthird'); 
    activeIndex.value = -1; 
};

// Notfall: alles sofort und ohne Animation aus dem Bild nehmen
const cutAll = () => { if (ipc) ipc.send('cancel-lowerthird'); };


// Countdown bis zum automatischen Ausblenden
const nowTick = ref(Date.now());
setInterval(() => { if (autoHideAt.value) nowTick.value = Date.now(); }, 250);
const autoHideLeft = computed(() => (autoHideAt.value ? Math.max(0, Math.ceil((autoHideAt.value - nowTick.value) / 1000)) : null));

// Liste an den Hauptprozess (Ausgänge, Schnittstelle, Sichern)
const sendList = () => { if (ipc) ipc.send('update-data', JSON.parse(JSON.stringify(state.lowerthirds))); };

// Rückgängig / Wiederholen (Strg+Z, Strg+Y bzw. Strg+Umschalt+Z) – nur auf der Seite "Bauchbinden" und nicht beim Tippen
const toast = ref('');
let toastTimer = null;
const showToast = (text) => { toast.value = text; clearTimeout(toastTimer); toastTimer = setTimeout(() => { toast.value = ''; }, 3200); };
const onUndoKey = (e) => {
    if (windowMode.value || activeTab.value !== 'items') return;
    if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
    if (e.target && e.target.closest && e.target.closest('input, textarea, select, [contenteditable="true"], .cm-editor')) return;
    const k = e.key.toLowerCase();
    if (k === 'z' && !e.shiftKey) { e.preventDefault(); undo(); }
    else if (k === 'y' || (k === 'z' && e.shiftKey)) { e.preventDefault(); redo(); }
};
window.addEventListener('keydown', onUndoKey);
// dasselbe über das Menü "Edit › Undo/Redo" (dort mit kurzer Rückmeldung, wenn es nichts zu tun gibt)
window.addEventListener('bb-menu-edit', (e) => {
    if (windowMode.value) return;
    if (activeTab.value !== 'items') { showToast('Rückgängig und Wiederholen gibt es für die Liste auf der Seite „Bauchbinden“.'); return; }
    // false + weiterhin möglich = Rückfrage abgelehnt; dann keine Meldung
    if (e.detail === 'redo') { if (!redo() && !canRedo.value) showToast('Nichts zu wiederholen.'); }
    else if (!undo() && !canUndo.value) showToast('Nichts rückgängig zu machen.');
});
watch(lastAction, (a) => {
    if (!a) return;
    showToast((a.kind === 'undo' ? 'Rückgängig: ' : 'Wiederholt: ') + (a.label || 'Änderung an der Liste'));
});

// Knöpfe unten links: "Speichern" schreibt in die aktuelle Projektdatei (gibt es noch keine, geht es zur Seite Projekt),
// "Öffnen" führt zur Seite Projekt und fragt dort nach der Datei
const saveFlash = ref(false);
const openRequest = ref(0);
const saveAsRequest = ref(0);
// Datei von außen (Doppelklick, „Öffnen mit“): Seite Projekt zeigt sie im Fenster „Datei öffnen“
const openPathRequest = ref(null);
const saveFromNav = () => {
    // noch keine Projektdatei: gleich "Speichern unter" auf der Seite Projekt (mit der dortigen Auswahl, Standard: alles)
    if (!project.path) { activeTab.value = 'project'; saveAsRequest.value++; return; }
    try {
        quickSave();
        saveFlash.value = true;
        setTimeout(() => { saveFlash.value = false; }, 1500);
    } catch (e) {
        if (dialog) dialog.showErrorBox(tr('Speichern nicht möglich'), project.path + '\n\n' + e.message);
    }
};
const openFromNav = () => {
    activeTab.value = 'project';
    openRequest.value++;
};
// Menü "File": dieselben Abläufe wie unten links und auf der Seite „Projekt“
const onMenuFile = (action) => {
    if (windowMode.value) return;
    if (action && typeof action === 'object' && action.action === 'openpath') {
        activeTab.value = 'project';
        openPathRequest.value = { path: action.path, at: Date.now() };
        return;
    }
    if (action === 'save') saveFromNav();
    else if (action === 'open') openFromNav();
    else if (action === 'saveas') { activeTab.value = 'project'; saveAsRequest.value++; }
    else if (action === 'new') newProject();
};

onMounted(() => {
    // Detect mode from URL
    const params = new URLSearchParams(window.location.search);
    windowMode.value = params.get('window');

    // Editor-Fenster bekommen Farben und Schrift der neuen Oberfläche (siehe shell.css)
    if (windowMode.value) {
        document.documentElement.classList.add('bb-main-root');
        document.body.classList.add('bb-editor');
    }

    if (!windowMode.value) {
        // Hauptfenster: das neue Gerüst füllt das ganze Fenster
        document.documentElement.classList.add('bb-main-root');
        document.body.classList.add('bb-main');

        ipc.on('status-update', (event, arg) => {
            if (arg && arg.activeId !== undefined) {
                activeIndex.value = arg.activeId !== null ? (arg.activeId - 1) : -1;
                liveUid.value = arg.activeId !== null && arg.activeItem ? (arg.activeItem.uid || null) : null;
                autoHideAt.value = arg.activeId !== null && arg.autoHideAt ? arg.autoHideAt : null;
            }
        });
        ipc.on('bb-menu-file', (event, action) => onMenuFile(action));
        // Projektdatei, mit der Bauchbinder gestartet wurde (Doppelklick auf eine .bbr) – ab jetzt nimmt das Fenster Dateien an
        if (!windowMode.value) ipc.invoke('project-file-pending').then((p) => { if (p) onMenuFile({ action: 'openpath', path: p }); }).catch(() => {});
        ipc.on('groups', (event, list) => { groupList.value = Array.isArray(list) ? [...list] : []; });
        ipc.on('playout-settings', (event, v) => {
            if (v) { playout.autoHide = Number(v.autoHide) || 0; playout.autoHideLast = Number(v.autoHideLast) || 8; }
        });
        ipc.on('animating-add', (event, arg) => {
            // arg is now { index, type }
            const newList = [...animatingIndices.value];
            const existing = newList.find(a => a.index === arg.index);
            if (existing) {
                existing.type = arg.type;
            } else {
                newList.push(arg);
            }
            animatingIndices.value = newList;
        });
        ipc.on('animating-remove', (event, idx) => {
            animatingIndices.value = animatingIndices.value.filter(a => a.index !== idx);
        });
        let historyReady = false;
        const startHistory = () => { if (historyReady) return; historyReady = true; initHistory(sendList); };
        ipc.on('update-data', (event, arg) => {
            state.lowerthirds = arg;
            // jede Bauchbinde braucht eine feste Kennung; neue Kennungen gehen gleich an den Hauptprozess
            if (ensureUids(state.lowerthirds)) sendList();
            startHistory();
        });
        // gibt es noch keinen gespeicherten Stand, beginnt Rückgängig mit der Liste, die gerade da ist
        setTimeout(() => { if (ensureUids(state.lowerthirds)) sendList(); startHistory(); }, 2500);
        // egal woher eine Liste kommt (Import, Datei, Editor): fehlende Kennungen ergänzen und dem Hauptprozess melden
        watch(() => state.lowerthirds, () => { if (ensureUids(state.lowerthirds)) sendList(); }, { deep: true });
        ipc.on('update-css', (event, arg) => {
            state.isInternalUpdate = true;
            // ältere Stände kennen neuere Felder (Verlauf, Akzentlinie ...) noch nicht
            Object.assign(state.design, normalizeDesign(arg));
            nextTick(() => { state.isInternalUpdate = false; });
        });
        ipc.on('update-js', (event, arg) => {
            // eigene Änderungen kommen vom Hauptprozess zurück: dann ist nichts zu tun
            if (!arg || JSON.stringify(arg) === JSON.stringify(state.animation)) return;
            state.isInternalUpdate = true;
            Object.assign(state.animation, arg);
            nextTick(() => { state.isInternalUpdate = false; });
        });
        ipc.on('state-info', (event, info) => {
            if (info) stateInfo.value = { savedAt: info.savedAt || null, error: info.error || null };
        });
        ipc.send('request-state');
    }
});
</script>