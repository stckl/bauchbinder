<template>
  <div class="bb-design2 bb-anim">

    <section class="bb-design2-main bb-de" aria-labelledby="bb-h-anim">
      <div class="bb-list-head">
        <div class="bb-list-title">
          <h1 id="bb-h-anim" class="bb-h1">Animation</h1>
          <span class="bb-hint">Wie Bauchbinden ins Bild kommen und wieder gehen</span>
        </div>
      </div>

      <section class="bb-set" aria-labelledby="bb-h-anim-presets">
        <h3 id="bb-h-anim-presets" class="bb-set-title">Fertige Animationen <small>ein Klick übernimmt Ein- und Ausblenden und spielt es in der Vorschau vor</small></h3>
        <bb-chips v-model="presetGroup" :options="groupOptions" label="Fertige Animationen filtern"></bb-chips>
        <div class="bb-anim-presets">
          <button v-for="p in shownPresets" :key="p.id" type="button" class="bb-anim-preset" :class="{ 'is-on': activePresetId === p.id }"
                  :aria-pressed="activePresetId === p.id" @click="applyPreset(p)">
            <span class="bb-anim-preset-name">{{ p.label }}</span>
            <span class="bb-anim-preset-note">{{ p.note }}</span>
          </button>
        </div>
      </section>
    </section>

    <!-- Vorschau -->
    <aside class="bb-design2-side">
      <section class="bb-card" aria-labelledby="bb-h-anim-test">
        <div class="bb-card-head">
          <h2 id="bb-h-anim-test" class="bb-h2">Vorschau</h2>
          <span class="bb-card-note">geht nicht auf Sendung</span>
        </div>
        <div class="bb-pv">
          <div class="bb-pv-screen">
            <output-preview v-if="previewOn" ref="preview" :class="'is-' + view.bg.value" :zoom="view.zoom.value" :src="previewUrl" title="Vorschau der Animation" :sample-logo="sampleLogoSrc" @ready="sendSample"></output-preview>
            <div v-else class="bb-preview" :class="'is-' + view.bg.value"></div>
          </div>
          <div class="bb-pv-tools">
            <preview-view-bar v-model:zoom="view.zoom.value" v-model:bg="view.bg.value" what="der Vorschau"></preview-view-bar>
            <div class="bb-out-actions bb-test-actions">
              <button type="button" class="bb-btn" :class="shown ? 'is-live' : 'is-go'" :aria-pressed="shown" @click="shown ? testHide() : testShow()">{{ shown ? 'Ausblenden' : 'Einblenden' }}</button>
            </div>
            <div class="bb-pv-more">
              <label class="bb-field">Mit welcher Bauchbinde testen?
                <select v-model="sampleIndex" class="bb-select">
                  <option v-for="opt in sampleOptions" :key="opt.index" :value="opt.index">{{ opt.label }}</option>
                </select>
              </label>
              <label v-if="!state.design.logo" class="bb-check"><input v-model="sampleLogoOn" type="checkbox"> Beispiel-Logo zeigen (solange kein eigenes Logo geladen ist)</label>
              <label class="bb-check"><input v-model="samplePhotoOn" type="checkbox"> Beispielbild zeigen (wenn die Bauchbinde kein eigenes Bild hat)</label>
            </div>
          </div>
        </div>
      </section>
    </aside>
  </div>
</template>

<script setup>
// Seite "Animation": eine fertige Animation für alle Bauchbinden wählen und in der Vorschau ansehen.
import { watch, ref, computed } from 'vue';
import OutputPreview from './OutputPreview.vue';
import PreviewViewBar from './PreviewViewBar.vue';
import BbChips from './ui/BbChips.vue';
import { usePreviewView } from '../preview-view.js';
import { state } from '../store.js';
import { usePreviewSample } from '../preview-sample.js';
import { sampleLogoOn, sampleLogoSrc } from '../preview-logo.js';
import { samplePhotoOn } from '../preview-photo.js';
import { ANIMATION_PRESETS, ANIMATION_GROUPS, presetIdOf } from '../animation-presets.js';
import { applyAnimationPreset } from '../animation-fx.js';

const props = defineProps({ isActive: Boolean });
const ipc = (typeof window !== 'undefined' && window.require) ? window.require('electron').ipcRenderer : null;
const clone = (v) => JSON.parse(JSON.stringify(v));

const { sampleIndex, sampleOptions, sampleItem } = usePreviewSample();

// ---------- Fertige Animationen ----------
const presetGroup = ref('alle');
const groupOptions = [
    { value: 'alle', label: 'Alle', count: ANIMATION_PRESETS.length },
    ...ANIMATION_GROUPS.map((g) => ({ value: g.id, label: g.label, count: ANIMATION_PRESETS.filter((p) => p.group === g.id).length, title: g.note }))
];
const shownPresets = computed(() => (presetGroup.value === 'alle' ? ANIMATION_PRESETS : ANIMATION_PRESETS.filter((p) => p.group === presetGroup.value)));
const activePresetId = computed(() => presetIdOf(state.animation));
const applyPreset = (p) => {
    if (activePresetId.value !== p.id) applyAnimationPreset(state.animation, p, sampleItem.value);
    setTimeout(() => testShow(), 80);
};

// ---------- Vorschau (geht nie auf Sendung) ----------
const previewUrl = 'http://127.0.0.1:5001/?preview=1';
const preview = ref(null);
const view = usePreviewView('animation');
const previewOn = ref(false);   // erst laden, wenn die Seite das erste Mal geöffnet wird
watch(() => props.isActive, (active) => { if (active) previewOn.value = true; }, { immediate: true });

const post = (msg) => { if (preview.value) preview.value.post(msg); };
const sendSample = () => {
    post({ bbPreview: 'js', animation: clone(state.animation) });
    post({ bbPreview: 'set', item: sampleItem.value });
    shown.value = true;
};
// ob die Bauchbinde in der Vorschau gerade zu sehen ist (der Knopf darunter schaltet um)
const shown = ref(true);
const testShow = () => { shown.value = true; post({ bbPreview: 'show', item: sampleItem.value }); };
const testHide = () => { shown.value = false; post({ bbPreview: 'hide' }); };
watch(sampleItem, sendSample);

// ---------- Abgleich mit Hauptprozess und Ausgängen ----------
watch(() => state.animation, (na) => {
    post({ bbPreview: 'js', animation: clone(na) });
    if (state.isInternalUpdate) return;
    if (ipc) ipc.send('update-js', clone(na));
}, { deep: true });
</script>
