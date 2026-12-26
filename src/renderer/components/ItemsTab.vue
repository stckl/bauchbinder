<template>
  <div class="bb-overview">

    <!-- Liste der Bauchbinden -->
    <section class="bb-list-col" aria-labelledby="bb-h-list">
      <div class="bb-list-head">
        <div class="bb-list-title">
          <h1 id="bb-h-list" class="bb-h1">Bauchbinden</h1>
          <span class="bb-hint">{{ countText }}</span>
        </div>
        <div class="bb-list-actions">
        <button type="button" class="bb-btn" :disabled="!state.lowerthirds.length && !groupList.length" title="Sortieren, Gruppen verwalten, mehrere Bauchbinden in eine Gruppe legen, duplizieren oder löschen – auch für lange Listen" @click="sortOpen = true">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M7 4v16M3.5 16.5 7 20l3.5-3.5"/><path d="M13 6h8M13 11h6M13 16h4"/></svg>
          Liste ordnen
        </button>
        <button type="button" class="bb-btn is-raised" @click="openEditor(null)">
          <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg>
          Neue Bauchbinde
        </button>
        </div>
      </div>

      <!-- Suche und Ablauf -->
      <div v-if="state.lowerthirds.length" class="bb-list-tools">
        <label class="bb-search">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/></svg>
          <input v-model="search" type="search" class="bb-search-input" placeholder="Name, Titel oder Gruppe suchen …" aria-label="Bauchbinden suchen" @keydown.esc="search = ''">
          <button v-if="search" type="button" class="bb-search-clear" title="Suche leeren" aria-label="Suche leeren" @click="search = ''">×</button>
        </label>
        <div class="bb-flow">
          <span class="bb-flow-item">
            <bb-switch :model-value="playout.autoHide > 0" label="Automatisch ausblenden" @update:model-value="(on) => setAutoHide(on ? lastAutoHide : 0)"></bb-switch>
            <span>Automatisch ausblenden nach</span>
            <input type="number" class="bb-flow-sec" min="1" max="3600" step="1" :value="playout.autoHide || lastAutoHide" :disabled="!playout.autoHide" aria-label="Sekunden bis zum Ausblenden" @change="setAutoHide(Math.max(1, Math.round(+$event.target.value || 0)))">
            <span>s</span>
          </span>
        </div>
      </div>


      <div v-if="state.lowerthirds.length === 0" class="bb-empty">
        Noch keine Bauchbinde angelegt. Mit „Neue Bauchbinde“ legst du die erste an.
      </div>
      <p v-else-if="searching && !matchCount" class="bb-hint bb-search-empty">Keine Bauchbinde gefunden.</p>

      <draggable v-model="state.lowerthirds" :item-key="rowKey" tag="ul" class="bb-rows" style="list-style: none; margin: 0; padding: 0;"
                 :disabled="searching" filter="button, input, .bb-group-head-row" :prevent-on-filter="false" :animation="150" @start="onDragStart" @end="onDragEnd">
        <template #item="{element, index}">
          <li class="bb-item" v-show="matches(element) && !(isCollapsedRow(index) && !groupStart(index))">
            <div v-if="groupStart(index)" class="bb-group-head-row">
              <button type="button" class="bb-group-head" :class="{ 'is-collapsed': isGroupCollapsed(index) }" :aria-expanded="!isGroupCollapsed(index)" @click="toggleGroup(index)">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>
                <span v-if="groupOf(element)" class="bb-group-name" data-no-i18n>{{ groupOf(element) }}</span>
                <span v-else class="bb-group-name">Ohne Gruppe</span>
                <span class="bb-group-count">{{ groupRunLength(index) }}</span>
              </button>
              <button v-if="groupOf(element)" type="button" class="bb-group-add" :title="'Neue Bauchbinde in „' + groupOf(element) + '“'" :aria-label="'Neue Bauchbinde in „' + groupOf(element) + '“'" @click="openEditorInGroup(groupOf(element))">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg>
              </button>
            </div>
          <div v-show="!isCollapsedRow(index)" class="bb-row" :class="{ 'is-live': isLive(index), 'is-leaving': isLeaving(index) }">
            <span class="bb-row-num">{{ index + 1 }}</span>
            <div class="bb-row-text">
              <span class="bb-row-name"><span v-if="plainText(element.name)" data-no-i18n>{{ plainText(element.name) }}</span><template v-else>Ohne Namen</template><span v-if="isLive(index)" class="bb-row-live">LIVE</span></span>
              <span v-if="plainText(element.title)" class="bb-row-sub" data-no-i18n>{{ plainText(element.title) }}</span>
              <span v-if="element.useOwnAutoHide" class="bb-row-tags">
                <span v-if="element.useOwnAutoHide" class="bb-tag">{{ Number(element.autoHide) > 0 ? 'Standzeit ' + Number(element.autoHide) + ' s' : 'Bleibt stehen' }}</span>
              </span>
            </div>
            <div class="bb-row-actions">
              <button type="button" class="bb-btn is-icon" :aria-label="(plainText(element.name) || 'Bauchbinde ' + (index + 1)) + ' bearbeiten'" title="Bearbeiten" @click="openEditor(index)">
                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" aria-hidden="true"><path d="M4 20h4L19 9l-4-4L4 16v4z"/></svg>
              </button>
              <button v-if="isLive(index)" type="button" class="bb-btn is-live bb-row-action" @click="hideLowerthird">Ausblenden</button>
              <button v-else type="button" class="bb-btn is-go bb-row-action" @click="playLowerthird(index)">Einblenden</button>
            </div>
          </div>
          </li>
        </template>
      </draggable>

      <!-- Gruppen ohne Bauchbinden: stehen unter der Liste; Bauchbinden hierher ziehen oder mit + anlegen -->
      <template v-if="!searching">
        <div v-for="g in emptyGroups" :key="'leer-' + g" class="bb-empty-group" :class="{ 'is-drop': dropTarget === g }"
             @dragover.prevent="dropTarget = g" @dragleave="dropTarget === g && (dropTarget = null)" @drop.prevent.stop="onDropToGroup(g)">
          <div class="bb-group-head-row">
            <span class="bb-group-head is-static">
              <span class="bb-group-name" data-no-i18n>{{ g }}</span>
              <span class="bb-group-count">0</span>
            </span>
            <button type="button" class="bb-group-add" :title="'Neue Bauchbinde in „' + g + '“'" :aria-label="'Neue Bauchbinde in „' + g + '“'" @click="openEditorInGroup(g)">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg>
            </button>
          </div>
          <p class="bb-empty-group-hint">Noch leer – eine Bauchbinde hierher ziehen oder mit + neu anlegen.</p>
        </div>
        <!-- gibt es keine Bauchbinde ohne Gruppe: hierher ziehen nimmt sie aus ihrer Gruppe -->
        <div v-if="showNoGroupZone" class="bb-empty-group bb-nogroup-zone" :class="{ 'is-drop': dropTarget === NOGROUP_DROP }"
             @dragover.prevent="dropTarget = NOGROUP_DROP" @dragleave="dropTarget === NOGROUP_DROP && (dropTarget = null)" @drop.prevent.stop="onDropToGroup('')">
          <p class="bb-empty-group-hint">Ohne Gruppe – eine Bauchbinde hierher ziehen, um sie aus ihrer Gruppe zu nehmen.</p>
        </div>
      </template>

    </section>

    <!-- laufende Ausgabe -->
    <aside ref="sideCol" class="bb-side-col">


      <section class="bb-card" aria-labelledby="bb-h-preview">
        <div class="bb-card-head">
          <h2 id="bb-h-preview" class="bb-h2 bb-mon-title">Live<span v-if="activeIndex >= 0" class="bb-mon-dot is-pgm" title="Eine Bauchbinde ist ON AIR" aria-label="ON AIR"></span><span v-if="activeIndex >= 0 && state.lowerthirds[activeIndex]" class="bb-mon-name" data-no-i18n :title="monName(state.lowerthirds[activeIndex])">{{ monName(state.lowerthirds[activeIndex]) }}</span></h2>
        </div>
        <output-preview :class="'is-' + pgmView.bg.value" :zoom="pgmView.zoom.value" :src="outputUrl" title="Laufende Ausgabe"></output-preview>
        <preview-view-bar v-model:zoom="pgmView.zoom.value" v-model:bg="pgmView.bg.value" what="der Ausgabe"></preview-view-bar>
      </section>

    </aside>

    <sort-dialog v-if="sortOpen" :items="state.lowerthirds" :groups="groupList" :live-uid="currentLiveUid() || null" @close="sortOpen = false" @apply="applySort"></sort-dialog>
  </div>
</template>

<script setup>
import { ref, computed, watch, onMounted, onBeforeUnmount, nextTick } from 'vue';
import draggable from 'vuedraggable';
import OutputPreview from './OutputPreview.vue';
import BbSeg from './ui/BbSeg.vue';
import BbSwitch from './ui/BbSwitch.vue';
import { ensureUids, foldText, groupOf } from '../list-utils.js';
import PreviewViewBar from './PreviewViewBar.vue';
import SortDialog from './SortDialog.vue';
import { usePreviewView } from '../preview-view.js';
import { state, activeIndex, animatingIndices, liveUid, playout, groupList } from '../store.js';
import { plainText } from '../text-utils.js';

defineProps(['isActive']);

const isElectron = typeof window !== 'undefined' && window.require;
const ipc = isElectron ? window.require('electron').ipcRenderer : null;

// Die Ausgabeseite dient hier als Monitor mit dem Live-Geschehen
const outputUrl = 'http://127.0.0.1:5001';
// startet immer mit dem ganzen Bild; umschalten geht, gilt aber nur bis zum Schließen
const pgmView = usePreviewView('uebersicht-ausgabe', { zoom: false, keepZoom: false });

const getAnimationType = (idx) => {
    const anim = animatingIndices.value.find(a => a.index === idx);
    return anim ? anim.type : null;
};
// "Im Bild" gilt ab dem Einblenden; beim Ausblenden ist die Bauchbinde schon nicht mehr aktiv
const isLive = (idx) => activeIndex.value === idx;
// Name der Bauchbinde neben dem Punkt über dem Monitor
const monName = (item) => plainText(item && item.name) || 'Ohne Namen';
const isLeaving = (idx) => activeIndex.value !== idx && getAnimationType(idx) === 'hide';

const countText = computed(() => {
    const n = state.lowerthirds.length;
    if (n === 0) return 'Keine Einträge';
    const base = n === 1 ? '1 Eintrag' : n + ' Einträge';
    if (searching.value) return base + ' · ' + (matchCount.value === 1 ? '1 gefunden' : matchCount.value + ' gefunden');
    return base + ' · Reihenfolge per Ziehen ändern';
});

// Liste an den Hauptprozess (Ausgänge, Schnittstelle, Sichern) – jede Bauchbinde mit fester Kennung
const sendList = () => {
    ensureUids(state.lowerthirds);
    if (ipc) ipc.send('update-data', JSON.parse(JSON.stringify(state.lowerthirds)));
};

// ---------- Suche ----------
const search = ref('');
const searchQuery = computed(() => foldText(search.value).trim());
const searching = computed(() => searchQuery.value.length > 0);
const matches = (el) => {
    if (!searching.value) return true;
    const q = searchQuery.value;
    return foldText(plainText(el && el.name)).includes(q) || foldText(plainText(el && el.title)).includes(q) || foldText(groupOf(el)).includes(q);
};
const matchCount = computed(() => state.lowerthirds.filter(matches).length);

// ---------- Gruppen ----------
// Eine Gruppe ist ein Feld an der Bauchbinde. Über der ersten Bauchbinde jeder Gruppe steht eine Überschrift
// zum Auf- und Zuklappen; Nummern, Tastenkürzel und Schnittstelle bleiben unverändert.
const NO_GROUP = '\u0000';
// alle Gruppen: auch leere (angelegt ohne Bauchbinde) - die Liste führt der Hauptprozess
const groupNames = computed(() => [...new Set([...groupList.value, ...state.lowerthirds.map(groupOf).filter(Boolean)])]);
const emptyGroups = computed(() => groupList.value.filter((g) => !state.lowerthirds.some((el) => groupOf(el) === g)));
const setGroups = (list) => { groupList.value = [...list]; if (ipc) ipc.send('groups-set', [...list]); };
// Fenster "Liste ordnen": Ergebnis übernehmen (erst die Liste, dann die Gruppen – sonst kämen alte Gruppen zurück)
const sortOpen = ref(false);
const applySort = ({ list, groups }) => {
    sortOpen.value = false;
    const before = new Set(groupNames.value);
    state.lowerthirds = [...list];
    sendList();
    setGroups(groups);
    // umbenannte oder gelöschte Gruppen: ihren Zugeklappt-Zustand vergessen
    const gone = [...before].filter((g) => !groups.includes(g));
    if (gone.length) { const next = new Set(collapsed.value); gone.forEach((g) => next.delete(g)); saveCollapsed(next); }
};
// Neue Bauchbinde gleich in einer Gruppe anlegen
const openEditorInGroup = (g) => { if (ipc) ipc.send('open-entry-editor', null, { group: g }); };
const groupStart = (i) => {
    if (searching.value) return false;
    const g = groupOf(state.lowerthirds[i]);
    const prev = i > 0 ? groupOf(state.lowerthirds[i - 1]) : '';
    return g !== prev && (g !== '' || i > 0);
};
const groupRunLength = (i) => {
    const g = groupOf(state.lowerthirds[i]);
    let n = 0;
    for (let k = i; k < state.lowerthirds.length && groupOf(state.lowerthirds[k]) === g; k++) n++;
    return n;
};
const loadCollapsed = () => { try { return new Set(JSON.parse(localStorage.getItem('bb-collapsed-groups') || '[]')); } catch (e) { return new Set(); } };
const collapsed = ref(loadCollapsed());
const groupKey = (i) => groupOf(state.lowerthirds[i]) || NO_GROUP;
const isGroupCollapsed = (i) => !searching.value && collapsed.value.has(groupKey(i));
// zugeklappt - außer die Bauchbinde ist ON AIR
const isCollapsedRow = (i) => isGroupCollapsed(i) && !isLive(i);
const saveCollapsed = (next) => {
    collapsed.value = next;
    try { localStorage.setItem('bb-collapsed-groups', JSON.stringify([...next])); } catch (e) { /* egal */ }
};
const toggleGroup = (i) => {
    const next = new Set(collapsed.value);
    const k = groupKey(i);
    if (next.has(k)) next.delete(k); else next.add(k);
    saveCollapsed(next);
};
// Gruppe aufklappen (z. B. wenn gerade eine Bauchbinde hineingezogen wurde) bzw. vergessen (Gruppe gelöscht)
const expandGroup = (g) => {
    const k = g || NO_GROUP;
    if (!collapsed.value.has(k)) return;
    const next = new Set(collapsed.value);
    next.delete(k);
    saveCollapsed(next);
};
// Die Bauchbinde, die gerade ON AIR ist (Kennung)
const currentLiveUid = () => (activeIndex.value >= 0 && state.lowerthirds[activeIndex.value] ? state.lowerthirds[activeIndex.value].uid : liveUid.value);
// ---------- Ablauf ----------
// Automatisch ausblenden: die zuletzt benutzte Sekundenzahl merkt sich der Hauptprozess (Standard 8 s)
const lastAutoHide = computed(() => Math.max(1, Number(playout.autoHideLast) || 8));
const setAutoHide = (sec) => {
    const v = Math.max(0, Math.min(3600, Math.round(Number(sec) || 0)));
    if (v > 0) playout.autoHideLast = v;
    playout.autoHide = v;
    if (ipc) ipc.send('playout-settings-set', { autoHide: v });
};
if (ipc) ipc.invoke('playout-settings-get').then((v) => { if (v) { playout.autoHide = Number(v.autoHide) || 0; playout.autoHideLast = Number(v.autoHideLast) || 8; } }).catch(() => {});


const openEditor = (id) => {
    if (ipc) ipc.send('open-entry-editor', id);
};

const playLowerthird = (i) => {
    if (!state.lowerthirds[i]) return;
    const item = JSON.parse(JSON.stringify(state.lowerthirds[i]));
    item.id = i + 1;
    if (ipc) ipc.send('show-lowerthird', item);
};

const hideLowerthird = () => {
    if (ipc) ipc.send('hide-lowerthird');
    activeIndex.value = -1;
};

// ON AIR folgt seiner Bauchbinde (feste Kennung), auch wenn sie durch Verschieben/Löschen eine neue Nummer hat
watch(() => state.lowerthirds, () => {
    if (!liveUid.value) return;
    const li = state.lowerthirds.findIndex((it) => it && it.uid === liveUid.value);
    if (li >= 0 && li !== activeIndex.value) activeIndex.value = li;
}, { deep: true });

// Jede Zeile braucht einen eigenen, festen Schlüssel. Der Name taugt nicht dafür: Gibt es zwei gleiche Namen,
// bringt das Verschieben die Liste durcheinander (Zeilen erscheinen doppelt).
const rowKeys = new WeakMap();
let nextRowKey = 1;
const rowKey = (item) => {
    if (!item || typeof item !== 'object') return 'k' + String(item);
    if (!rowKeys.has(item)) rowKeys.set(item, 'r' + (nextRowKey++));
    return rowKeys.get(item);
};

// Ziehen in eine leere Gruppe (unter der Liste): der Browser meldet das Loslassen dort, danach endet das Ziehen
let dragUid = null;
let pendingDrop = null;
const dropTarget = ref(null);
const onDragStart = (evt) => {
    const el = evt ? state.lowerthirds[evt.oldIndex] : null;
    dragUid = el ? el.uid : null;
    pendingDrop = null;
};
const NOGROUP_DROP = '\u0001';
const showNoGroupZone = computed(() => state.lowerthirds.length > 0 && groupNames.value.length > 0 && !state.lowerthirds.some((el) => !groupOf(el)));
const onDropToGroup = (g) => {
    dropTarget.value = null;
    if (dragUid) pendingDrop = { uid: dragUid, group: g };
};
const onDragEnd = (evt) => {
    if (pendingDrop) {
        const { uid, group } = pendingDrop;
        pendingDrop = null; dragUid = null;
        const k = state.lowerthirds.findIndex((el) => el.uid === uid);
        if (k >= 0) {
            const el = state.lowerthirds[k];
            if (group) el.group = group; else delete el.group;
            // ans Ende der Liste - dort stehen die leeren Gruppen und "Ohne Gruppe"
            state.lowerthirds = [...state.lowerthirds.filter((x) => x !== el), el];
            expandGroup(group);
        }
        sendList();
        return;
    }
    dragUid = null;
    // In eine andere Gruppe gezogen? Dann gehört die Bauchbinde jetzt zu der Gruppe, unter der sie liegt
    // (ganz oben: zur Gruppe darunter). Bleibt sie an ihrer eigenen Gruppe dran, ändert sich nichts.
    const to = evt && Number.isInteger(evt.newIndex) ? evt.newIndex : -1;
    if (to >= 0 && evt.oldIndex !== to) {
        const list = state.lowerthirds;
        const el = list[to];
        if (el) {
            const own = groupOf(el);
            const above = to > 0 ? groupOf(list[to - 1]) : null;
            const below = to + 1 < list.length ? groupOf(list[to + 1]) : null;
            if (own !== above && own !== below && (above !== null || below !== null)) {
                const g = above !== null ? above : below;
                if (g) el.group = g; else delete el.group;
                expandGroup(g);   // zugeklappt? aufklappen, damit man sieht, wo sie gelandet ist
            }
        }
    }
    // ON AIR bleibt über seine Kennung bei derselben Bauchbinde (Hauptprozess und Übersicht)
    sendList();
};


// ---------- Der Monitor passt immer ganz ins Fenster (ohne Scrollbalken) ----------
const sideCol = ref(null);
let fitRaf = 0;
const fitMonitors = () => {
    cancelAnimationFrame(fitRaf);
    fitRaf = requestAnimationFrame(() => {
        const el = sideCol.value;
        if (!el || !el.offsetParent) return; // Seite gerade nicht sichtbar
        if (window.innerWidth <= 1240) { el.style.removeProperty('--bb-mon-w'); return; } // schmal: Monitore unter der Liste
        const mons = el.querySelectorAll('.bb-preview');
        if (!mons.length) return;
        const monH = [...mons].reduce((sum, m) => sum + m.getBoundingClientRect().height, 0);
        const fixed = el.scrollHeight - monH; // alles außer den Bildern
        const content = el.closest('.bb-content');
        const top = content ? content.getBoundingClientRect().top : 82;
        const avail = window.innerHeight - top - 32; // 16 px Abstand oben (sticky) und unten
        const h = Math.max(70, (avail - fixed) / mons.length);
        const w = Math.round(h * 16 / 9);
        const cur = parseFloat(el.style.getPropertyValue('--bb-mon-w')) || 0;
        if (Math.abs(cur - w) > 1) el.style.setProperty('--bb-mon-w', w + 'px');
    });
};
let fitObs = null;
onMounted(() => {
    window.addEventListener('resize', fitMonitors);
    if (window.ResizeObserver && sideCol.value) {
        fitObs = new ResizeObserver(fitMonitors);
        [...sideCol.value.children].forEach((c) => fitObs.observe(c));
    }
    fitMonitors();
});
onBeforeUnmount(() => { window.removeEventListener('resize', fitMonitors); if (fitObs) fitObs.disconnect(); });
watch(() => state.lowerthirds.length, () => nextTick(fitMonitors));


</script>
