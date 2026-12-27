<template>
  <div class="bb-page bb-de bb-proj">
    <div class="bb-list-head">
      <div class="bb-list-title">
        <h1 class="bb-h1">Projekt</h1>
        <span class="bb-hint">Speichern, öffnen und Teile zwischen Projekten austauschen</span>
      </div>
    </div>

    <!-- Aktueller Stand -->
    <section class="bb-set" aria-labelledby="bb-h-proj-now">
      <h3 id="bb-h-proj-now" class="bb-set-title">Aktuelles Projekt</h3>
      <div class="bb-opt">
        <span class="bb-opt-label">Datei</span>
        <div class="bb-opt-ctl bb-proj-file">
          <template v-if="project.path">
            <span class="bb-proj-name">{{ project.name }}</span>
            <span class="bb-proj-path bb-mono">{{ project.path }}</span>
          </template>
          <span v-else class="bb-proj-name is-none">Noch nicht als Datei gespeichert</span>
        </div>
      </div>
      <div class="bb-opt">
        <span class="bb-opt-label">Stand</span>
        <div class="bb-opt-ctl">
          <span v-if="project.path && project.dirty" class="bb-pill is-warn"><span class="bb-pill-dot" aria-hidden="true"></span>GEÄNDERT SEIT DEM SPEICHERN</span>
          <span v-else-if="project.path" class="bb-pill is-ok"><span class="bb-pill-dot" aria-hidden="true"></span>IN DER DATEI GESPEICHERT</span>
          <span class="bb-hint">{{ autosaveText }}</span>
        </div>
      </div>
      <p class="bb-set-note">Die App merkt sich den Stand von selbst und hat ihn nach einem Neustart wieder. Eine Datei brauchst du zum Aufheben, Weitergeben oder für einen anderen Rechner. Deine eigenen Vorlagen für Gestaltung und Animation gehören zum Projekt und stecken mit in der Datei.</p>
      <div class="bb-set-actions">
        <button type="button" class="bb-btn is-go" :disabled="!project.path" :title="project.path ? 'Ganzes Projekt wieder in ' + project.name + ' speichern' : 'Erst einmal unten als Datei speichern'" @click="doQuickSave">
          {{ flash === 'quick' ? 'Gespeichert' : 'Speichern' }}
        </button>
        <button type="button" class="bb-btn" @click="newProject">Neues Projekt</button>
      </div>
    </section>

    <!-- Speichern -->
    <section class="bb-set" aria-labelledby="bb-h-proj-save">
      <h3 id="bb-h-proj-save" class="bb-set-title">Als Datei speichern <small>wähle, was in die Datei soll</small></h3>
      <div class="bb-proj-quick" role="group" aria-label="Schnellauswahl">
        <button v-for="q in quickSets" :key="q.label" type="button" class="bb-chip" :class="{ 'is-on': sameSet(saveParts, q.parts) }" :aria-pressed="sameSet(saveParts, q.parts)" @click="saveParts = [...q.parts]">{{ q.label }}</button>
      </div>
      <label v-for="p in PARTS" :key="p.id" class="bb-pick">
        <input v-model="saveParts" type="checkbox" :value="p.id">
        <span class="bb-pick-box" aria-hidden="true"></span>
        <span class="bb-pick-text">
          <span class="bb-pick-name">{{ p.label }}</span>
          <span class="bb-pick-note">{{ currentInfo[p.id] }}</span>
        </span>
      </label>
      <p class="bb-set-note">{{ saveNote }}</p>
      <p v-if="saveError" class="bb-error" role="alert">{{ saveError }}</p>
      <div class="bb-set-actions">
        <button type="button" class="bb-btn is-raised" :disabled="!saveParts.length" @click="doSaveAs">Speichern unter …</button>
        <span v-if="savedName" class="bb-hint" role="status">Gespeichert: {{ savedName }}</span>
      </div>
    </section>

    <!-- Öffnen -->
    <section class="bb-set" aria-labelledby="bb-h-proj-open">
      <h3 id="bb-h-proj-open" class="bb-set-title">Datei öffnen <small>du entscheidest, was daraus übernommen wird</small></h3>

      <template v-if="!file">
        <div class="bb-set-actions bb-proj-openrow">
          <button type="button" class="bb-btn is-raised" @click="pick">Datei wählen …</button>
        </div>
        <p v-if="openError" class="bb-error" role="alert">{{ openError }}</p>
        <template v-if="recentFiles.length">
          <h4 class="bb-proj-sub">Zuletzt benutzt</h4>
          <div v-for="r in recentFiles" :key="r.path" class="bb-opt bb-proj-recent">
            <span class="bb-opt-label">{{ r.name }} <small>{{ partsText(r.parts || []) }} · {{ fmtDate(r.at) }}</small></span>
            <div class="bb-opt-ctl">
              <button type="button" class="bb-btn" @click="load(r.path)">Öffnen</button>
              <button type="button" class="bb-btn is-icon" :aria-label="r.name + ' aus der Liste entfernen'" title="Aus der Liste entfernen (die Datei bleibt erhalten)" @click="forgetRecent(r.path)">
                <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"/></svg>
              </button>
            </div>
          </div>
        </template>
      </template>

      <p v-else class="bb-set-note">Gewählt: <b class="bb-proj-name" data-no-i18n>{{ file.name }}</b> – bitte im Fenster in der Mitte bestätigen.</p>
      <p v-if="appliedText" class="bb-set-note" role="status">{{ appliedText }}</p>
    </section>

    <!-- Datei öffnen: Auswahl und Bestätigung als Fenster in der Mitte, damit man es nicht übersieht -->
    <div v-if="file" class="bb-modal-back bb-open-back" @click.self="file = null" @keydown.esc="file = null">
      <section class="bb-modal bb-open-modal" role="dialog" aria-modal="true" aria-labelledby="bb-h-open">
        <div class="bb-card-head">
          <h2 id="bb-h-open" class="bb-h2">Datei öffnen</h2>
          <span class="bb-card-note" data-no-i18n>{{ file.name }}</span>
        </div>
        <p class="bb-set-note"><b class="bb-proj-name">{{ file.name }}</b> enthält: {{ partsText(file.parts) }}. Was du nicht ankreuzt, bleibt so, wie es jetzt ist.</p>
        <p v-if="file.requires" class="bb-boximg-warn" role="note">Diese Datei wurde mit <b>{{ file.requires }}</b> erstellt und nutzt Funktionen, die es nur dort gibt. Sie wird hier daher nicht vollständig unterstützt: Manches sieht anders aus oder fehlt, und beim Speichern können diese Teile verloren gehen.</p>
        <label v-for="p in PARTS" :key="p.id" class="bb-pick" :class="{ 'is-off': !file.parts.includes(p.id) }">
          <input v-model="openParts" type="checkbox" :value="p.id" :disabled="!file.parts.includes(p.id)">
          <span class="bb-pick-box" aria-hidden="true"></span>
          <span class="bb-pick-text">
            <span class="bb-pick-name">{{ p.label }}</span>
            <span class="bb-pick-note">{{ file.parts.includes(p.id) ? file.info[p.id] : 'nicht in dieser Datei' }}</span>
          </span>
          <span v-if="p.id === 'lowerthirds' && openParts.includes('lowerthirds')" class="bb-pick-extra" @click.prevent>
            <bb-seg v-model="openMode" :options="modeOptions" label="Vorhandene Bauchbinden"></bb-seg>
          </span>
        </label>
        <p class="bb-set-note">{{ openNote }}</p>
        <div class="bb-imp-actions">
          <button type="button" class="bb-btn" @click="file = null">Abbrechen</button>
          <button ref="applyBtn" type="button" class="bb-btn is-go" :disabled="!openParts.length" @click="apply">Übernehmen</button>
        </div>
      </section>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch, onBeforeUnmount, nextTick } from 'vue';
import BbSeg from './ui/BbSeg.vue';
import { state } from '../store.js';
import {
    PARTS, ALL_PARTS, partsText, project, recentFiles, forgetRecent,
    saveAs, quickSave, chooseFile, readProjectFile, applyProjectFile, newProject
} from '../project-io.js';

const props = defineProps({
    autosaveText: { type: String, default: '' },
    openRequest: { type: Number, default: 0 },   // zählt hoch, wenn unten links "Öffnen" gedrückt wurde
    openPathRequest: { type: Object, default: null },   // { path }: Datei von außen (Doppelklick auf eine .bbr)
    saveAsRequest: { type: Number, default: 0 }  // zählt hoch bei Menü "File › Save As…"
});

const sameSet = (a, b) => a.length === b.length && b.every((x) => a.includes(x));
const fmtDate = (iso) => {
    if (!iso) return '';
    const d = new Date(iso);
    return d.toLocaleDateString('de-DE', { day: '2-digit', month: '2-digit', year: 'numeric' }) + ', ' + d.toLocaleTimeString('de-DE', { hour: '2-digit', minute: '2-digit' }) + ' Uhr';
};

// ---------- Speichern ----------
const quickSets = [
    { label: 'Ganzes Projekt', parts: ALL_PARTS },
    { label: 'Nur der Look (Gestaltung + Animation)', parts: ['design', 'animation'] },
    { label: 'Nur die Bauchbinden', parts: ['lowerthirds'] }
];
const saveParts = ref([...ALL_PARTS]);
const savedName = ref('');
const saveError = ref('');
const flash = ref('');

const currentInfo = computed(() => {
    const n = state.lowerthirds.length;
    return {
        lowerthirds: n === 1 ? '1 Bauchbinde' : n + ' Bauchbinden',
        design: ['Aussehen', state.design.logo ? 'Logo' : ''].filter(Boolean).join(', '),
        animation: 'Ein- und Ausblenden, Wechsel zur nächsten Bauchbinde'
    };
});
const saveNote = computed(() => {
    if (!saveParts.value.length) return 'Kreuze mindestens einen Teil an.';
    if (saveParts.value.length === ALL_PARTS.length) return 'Die Datei enthält alles. Sie wird zur aktuellen Projektdatei, in die „Speichern“ künftig schreibt.';
    return 'Die Datei enthält nur: ' + partsText(saveParts.value) + '. Beim Öffnen in einem anderen Projekt wird nur das ersetzt – der Rest dort bleibt.';
});

const doSaveAs = async () => {
    saveError.value = ''; savedName.value = '';
    try {
        const p = await saveAs(saveParts.value);
        if (p) savedName.value = p.split(/[\\/]/).pop();
    } catch (e) {
        saveError.value = 'Die Datei konnte nicht gespeichert werden: ' + e.message;
    }
};
const doQuickSave = () => {
    saveError.value = '';
    try {
        if (quickSave()) { flash.value = 'quick'; setTimeout(() => { flash.value = ''; }, 1500); }
    } catch (e) {
        saveError.value = 'Die Datei konnte nicht gespeichert werden: ' + e.message;
    }
};

// ---------- Öffnen ----------
const file = ref(null);
const openParts = ref([]);
const openMode = ref('replace');
const openError = ref('');
const appliedText = ref('');
const modeOptions = [
    { value: 'replace', label: 'Vorhandene ersetzen' },
    { value: 'append', label: 'Hinten anhängen' }
];

const load = (filePath) => {
    openError.value = ''; appliedText.value = '';
    try {
        const f = readProjectFile(filePath);
        file.value = f;
        openParts.value = [...f.parts];
        openMode.value = 'replace';
    } catch (e) {
        file.value = null;
        // Datei aus einer Version vor 5.0: Hinweis zum Bestätigen, Laden abgebrochen
        if (e && e.tooOld) { alert(e.message); return; }
        openError.value = filePath.split(/[\\/]/).pop() + ': ' + e.message;
    }
};
const pick = async () => {
    const p = await chooseFile();
    if (p) load(p);
};
watch(() => props.openRequest, (n) => { if (n) pick(); });
watch(() => props.openPathRequest, (r) => { if (r && r.path) load(r.path); });
// Fenster "Datei öffnen": "Übernehmen" gleich mit Fokus (Enter bestätigt), Esc bricht ab
const applyBtn = ref(null);
const onOpenKey = (e) => { if (e.key === 'Escape' && file.value) file.value = null; };
watch(file, (f) => {
    if (f) { nextTick(() => { if (applyBtn.value) applyBtn.value.focus(); }); window.addEventListener('keydown', onOpenKey); }
    else window.removeEventListener('keydown', onOpenKey);
});
onBeforeUnmount(() => window.removeEventListener('keydown', onOpenKey));
watch(() => props.saveAsRequest, (n) => { if (n && saveParts.value.length) doSaveAs(); });

const openNote = computed(() => {
    if (!file.value) return '';
    if (!openParts.value.length) return 'Kreuze mindestens einen Teil an.';
    const lines = [];
    if (openParts.value.includes('lowerthirds')) {
        lines.push(openMode.value === 'append' ? 'Die Bauchbinden aus der Datei kommen hinter die ' + state.lowerthirds.length + ' vorhandenen.' : 'Die ' + state.lowerthirds.length + ' vorhandenen Bauchbinden werden ersetzt.');
    }
    if (openParts.value.includes('design')) lines.push('Die Gestaltung wird ersetzt.');
    if (openParts.value.includes('animation')) lines.push('Die Animation wird ersetzt.');
    return lines.join(' ');
});

const apply = () => {
    const f = file.value;
    if (!f || !openParts.value.length) return;
    const taken = f.parts.filter((p) => openParts.value.includes(p));
    try {
        applyProjectFile(f, { parts: taken, mode: openMode.value });
        appliedText.value = 'Übernommen aus ' + f.name + ': ' + partsText(taken) + '.';
        file.value = null;
    } catch (e) {
        openError.value = 'Die Datei konnte nicht übernommen werden: ' + e.message;
        file.value = null;
    }
};
</script>
