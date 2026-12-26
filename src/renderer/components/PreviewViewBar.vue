<template>
  <div class="bb-viewbar">
    <div class="bb-viewbar-group">
      <span class="bb-viewbar-label">Ansicht</span>
      <bb-seg :model-value="zoom" :options="VIEW_ZOOM_OPTIONS" :label="'Ansicht ' + what" @update:model-value="$emit('update:zoom', $event)"></bb-seg>
    </div>
    <div class="bb-viewbar-group">
      <span class="bb-viewbar-label">Hintergrund</span>
      <bb-seg :model-value="bg" :options="VIEW_BG_OPTIONS" :label="'Hintergrund ' + what" @update:model-value="$emit('update:bg', $event)"></bb-seg>
      <view-image-button @uploaded="$emit('update:bg', 'video')"></view-image-button>
    </div>
  </div>
</template>

<script setup>
// Schalter für Ansicht und Hintergrund unter einem Vorschau- oder Ausgabe-Fenster
import BbSeg from './ui/BbSeg.vue';
import ViewImageButton from './ViewImageButton.vue';
import { VIEW_ZOOM_OPTIONS, VIEW_BG_OPTIONS } from '../preview-view.js';

defineProps({
    zoom: { type: Boolean, default: false },
    bg: { type: String, default: 'dark' },
    what: { type: String, default: 'der Vorschau' }   // für Bildschirmleser: "Ansicht der Ausgabe" usw.
});
defineEmits(['update:zoom', 'update:bg']);
</script>
