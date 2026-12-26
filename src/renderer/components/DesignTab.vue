<template>
  <div class="bb-design2">

    <section class="bb-design2-main" aria-labelledby="bb-h-design">
      <div class="bb-list-head">
        <div class="bb-list-title">
          <h1 id="bb-h-design" class="bb-h1">Gestaltung</h1>
          <span class="bb-hint">Ein Aussehen für alle Bauchbinden</span>
        </div>
      </div>

      <preset-gallery :logo="state.design.logo || ''" show-anim
                      house-note="Ein Klick übernimmt das Aussehen. Dein Logo bleibt erhalten."
                      @apply-house="applyHousePreset"></preset-gallery>

      <section class="bb-set">
        <h3 class="bb-set-title">Logo für alle Bauchbinden</h3>
        <template v-if="state.design.logo">
          <div class="bb-logo-view"><img :src="state.design.logo" alt="Aktuelles Logo"></div>
          <div class="bb-set-actions">
            <button type="button" class="bb-btn" @click="$refs.logoInput.click()">Anderes Bild wählen</button>
            <button type="button" class="bb-btn" @click="removeLogo">Logo entfernen</button>
          </div>
        </template>
        <div v-else class="bb-drop" role="button" tabindex="0" @dragover.prevent @drop.prevent="handleLogoDrop" @click="$refs.logoInput.click()" @keydown.enter.prevent="$refs.logoInput.click()" @keydown.space.prevent="$refs.logoInput.click()">
          <strong>Bild hierher ziehen oder klicken</strong>
          <span>PNG mit durchsichtigem Hintergrund eignet sich am besten.</span>
        </div>
        <input ref="logoInput" type="file" accept="image/*" hidden @change="handleLogoDrop({ dataTransfer: { files: $event.target.files } }); $event.target.value = ''">
        <p class="bb-set-note">Ob das Logo bei einer einzelnen Bauchbinde erscheint, stellst du beim Bearbeiten dieser Bauchbinde ein.</p>
      </section>

      <section class="bb-set">
        <h3 class="bb-set-title">Von vorn beginnen</h3>
        <p class="bb-set-note">Setzt die Gestaltung auf den Anfangszustand zurück – auch das Logo.</p>
        <div class="bb-set-actions">
          <button type="button" class="bb-btn" @click="resetDesign">Gestaltung zurücksetzen</button>
        </div>
      </section>
    </section>

    <!-- Vorschau -->
    <aside class="bb-design2-side">
      <section class="bb-card" aria-labelledby="bb-h-dprev">
        <div class="bb-card-head">
          <h2 id="bb-h-dprev" class="bb-h2">Vorschau</h2>
          <span class="bb-card-note">geht nicht auf Sendung</span>
        </div>
        <div class="bb-pv">
          <div class="bb-pv-screen">
            <output-preview v-if="previewOn" ref="preview" :class="'is-' + previewBg" :zoom="previewZoom" :src="previewUrl" title="Vorschau der Gestaltung" :sample-logo="sampleLogoSrc" @ready="sendSample"></output-preview>
            <div v-else class="bb-preview"></div>
          </div>
          <div class="bb-pv-tools">
            <div class="bb-preview-bar">
              <div class="bb-stack">
                <span class="bb-mini-label">Ansicht</span>
                <bb-seg v-model="previewZoom" :options="previewZoomOptions" label="Ansicht der Vorschau"></bb-seg>
              </div>
              <div class="bb-stack">
                <span class="bb-mini-label">Hintergrund</span>
                <span class="bb-bg-row"><bb-seg v-model="previewBg" :options="previewBgOptions" label="Hintergrund der Vorschau"></bb-seg><view-image-button @uploaded="previewBg = 'video'"></view-image-button></span>
              </div>
            </div>
            <div class="bb-preview-bar">
              <label class="bb-field">Beispieltext aus
                <select v-model="sampleIndex" class="bb-select">
                  <option v-for="opt in sampleOptions" :key="opt.index" :value="opt.index">{{ opt.label }}</option>
                </select>
              </label>
              <button type="button" class="bb-btn" @click="testAnimation">Animation testen</button>
            </div>
          </div>
        </div>
      </section>
    </aside>
  </div>
</template>

<script setup>
// Gestaltung: ein Aussehen für alle Bauchbinden, gewählt aus den Hausvorlagen, dazu ein Logo.
import { ref, watch, nextTick, onMounted } from 'vue';
import OutputPreview from './OutputPreview.vue';
import PresetGallery from './PresetGallery.vue';
import BbSeg from './ui/BbSeg.vue';
import ViewImageButton from './ViewImageButton.vue';
import { buildCss } from '../css-utils.js';
import { defaultDesign, applyStyle } from '../design-model.js';
import { state } from '../store.js';
import { usePreviewView, VIEW_BG_OPTIONS, VIEW_ZOOM_OPTIONS } from '../preview-view.js';
import { PRESETS as ANIMATION_PRESET_MAP, presetIdOf } from '../animation-presets.js';
import { applyAnimationPreset } from '../animation-fx.js';
import { usePreviewSample } from '../preview-sample.js';
import { sampleLogoSrc } from '../preview-logo.js';

const props = defineProps({
    isActive: Boolean
});

const isElectron = typeof window !== 'undefined' && window.process && window.process.versions?.electron;
const ipc = isElectron ? window.require('electron').ipcRenderer : null;

// ---------- Vorschau (eigene Ansicht, geht nie auf Sendung) ----------
const previewUrl = 'http://127.0.0.1:5001/?preview=1';
const preview = ref(null);
const previewOn = ref(false);   // erst laden, wenn die Seite das erste Mal geöffnet wird
watch(() => props.isActive, (active) => { if (active) previewOn.value = true; }, { immediate: true });

const { sampleIndex, sampleOptions, sampleItem } = usePreviewSample();
const sendSample = () => { if (preview.value) preview.value.post({ bbPreview: 'set', item: sampleItem.value }); };
const testAnimation = () => { if (preview.value) preview.value.post({ bbPreview: 'test', item: sampleItem.value }); };
watch(sampleItem, sendSample);
watch(() => state.design.unifiedCss, (css) => { if (preview.value) preview.value.post({ bbPreview: 'css', css: css || '' }); });

const previewBgOptions = VIEW_BG_OPTIONS;
const previewZoomOptions = VIEW_ZOOM_OPTIONS;
const { bg: previewBg, zoom: previewZoom } = usePreviewView('gestaltung');

// ---------- Hausvorlage übernehmen ----------
// Das Aussehen wird ersetzt, das Logo bleibt. Die passende Animation lässt sich gleich mit übernehmen.
const applyHousePreset = (preset) => {
    const anim = preset.anim ? ANIMATION_PRESET_MAP[preset.anim] : null;
    const text = 'Hausvorlage „' + preset.name + '“ übernehmen?\n\nDas Aussehen der Bauchbinden wird ersetzt. Das Logo bleibt erhalten.';
    if (anim && presetIdOf(state.animation) !== anim.id && typeof window.bbChoice === 'function') {
        const choice = window.bbChoice(text + '\n\nDazu passt die Animation „' + anim.label + '“. Übernimmst du sie mit, wird die bisherige Animation ersetzt.',
            ['Mit Animation „' + anim.label + '“', 'Nur das Aussehen', 'Abbrechen'], { defaultId: 0, cancelId: 2 });
        if (choice !== 0 && choice !== 1) return;
        applyStyle(state.design, preset.design);
        if (choice === 0) applyAnimationPreset(state.animation, anim, sampleItem.value);
        return;
    }
    if (!confirm(text)) return;
    applyStyle(state.design, preset.design);
};

const removeLogo = () => { state.design.logo = null; };

const handleLogoDrop = (e) => {
    const files = Array.from(e.dataTransfer.files);
    if (files.length > 0) {
        const reader = new FileReader();
        reader.onload = (event) => { state.design.logo = event.target.result; };
        reader.readAsDataURL(files[0]);
    }
};

const resetDesign = () => {
    if (!confirm('Gestaltung wirklich zurücksetzen? Das Aussehen wird auf den Anfangszustand gesetzt – auch das Logo.')) return;
    state.isInternalUpdate = true;
    const fresh = defaultDesign();
    fresh.unifiedCss = buildCss(fresh);
    Object.assign(state.design, fresh);
    nextTick(() => {
        state.isInternalUpdate = false;
        syncToMain();
    });
};

// ---------- Abgleich: Einstellungen -> CSS -> Hauptprozess ----------
let syncDebounceTimer = null;
let hasInitialSynced = false;

const syncToMain = () => {
    if (state.isInternalUpdate) return;
    if (!props.isActive) return;
    if (syncDebounceTimer) clearTimeout(syncDebounceTimer);
    syncDebounceTimer = setTimeout(() => {
        if (ipc) ipc.send('update-css', JSON.parse(JSON.stringify(state.design)));
    }, 300);
};

// Das CSS entsteht immer vollständig aus der Gestaltung
const writeCss = () => {
    const css = buildCss(state.design);
    if (state.design.unifiedCss !== css) state.design.unifiedCss = css;
};

watch(() => [
    state.design.white, state.design.container, state.design.h1, state.design.h2,
    state.design.layoutOrder, state.design.logoStyle, state.design.imageStyle, state.design.textStyle,
    state.design.accent, state.design.logo
], () => {
    if (state.isInternalUpdate) return;
    writeCss();
    syncToMain();
}, { deep: true });

// Erster Stand vom Hauptprozess: CSS einmal neu schreiben
watch(() => state.isInternalUpdate, (newVal, oldVal) => {
    if (oldVal === true && newVal === false && !hasInitialSynced) {
        hasInitialSynced = true;
        writeCss();
        syncToMain();
    }
});

onMounted(() => {
    if (!state.design.unifiedCss || state.design.unifiedCss.trim() === '') writeCss();
});
</script>
