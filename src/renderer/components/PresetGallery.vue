<template>
  <section class="bb-set">
    <h3 class="bb-set-title">Hausvorlagen <small>fertige Gestaltungen</small></h3>
    <p class="bb-set-note">{{ houseNote }}</p>
    <bb-chips v-model="group" :options="groupOptions" label="Hausvorlagen filtern"></bb-chips>
    <div class="bb-gallery">
      <button v-for="p in shownHouse" :key="p.id" type="button" class="bb-preset" :aria-label="'Hausvorlage ' + p.name + ' übernehmen: ' + p.note" @click="$emit('apply-house', p)">
        <design-thumb :design="p.design" :logo="logo || (p.logo ? SAMPLE_LOGO : '')" :photo="!!p.photo"></design-thumb>
        <span class="bb-preset-body">
          <span class="bb-preset-name">{{ p.name }}</span>
          <span class="bb-preset-note">{{ p.note }}</span>
          <span v-if="showAnim && animLabel(p)" class="bb-preset-anim" title="Fertige Animation, die gut zu dieser Vorlage passt – beim Übernehmen kannst du sie gleich mitnehmen">Animation: <b>{{ animLabel(p) }}</b></span>
        </span>
      </button>
    </div>
  </section>
</template>

<script setup>
// Mitgelieferte Hausvorlagen mit Vorschaubild. Das Übernehmen erledigt die Seite, die die Galerie einbindet.
import { ref, computed } from 'vue';
import DesignThumb from './DesignThumb.vue';
import BbChips from './ui/BbChips.vue';
import { HOUSE_PRESETS, HOUSE_GROUPS } from '../house-presets.js';
import { PRESETS as ANIMATION_PRESET_MAP } from '../animation-presets.js';
import { SAMPLE_LOGO } from '../sample-media.js';

defineProps({
    logo: { type: String, default: '' },
    houseNote: { type: String, default: '' },
    showAnim: { type: Boolean, default: false }
});
defineEmits(['apply-house']);

const group = ref('alle');
const groupOptions = [
    { value: 'alle', label: 'Alle', count: HOUSE_PRESETS.length },
    ...HOUSE_GROUPS.map((g) => ({ value: g.id, label: g.label, count: HOUSE_PRESETS.filter((p) => p.group === g.id).length }))
];
const shownHouse = computed(() => (group.value === 'alle' ? HOUSE_PRESETS : HOUSE_PRESETS.filter((p) => p.group === group.value)));
const animLabel = (p) => (ANIMATION_PRESET_MAP[p.anim] || {}).label || '';
</script>
