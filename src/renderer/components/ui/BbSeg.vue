<template>
  <div class="bb-seg" role="group" :aria-label="label || undefined">
    <button v-for="opt in options" :key="String(opt.value)" type="button" class="bb-seg-btn" :class="{ 'is-on': opt.value === modelValue, 'is-iconic': opt.icon && !opt.label }"
            :aria-pressed="opt.value === modelValue" :title="opt.title || undefined" :aria-label="opt.label ? undefined : opt.title"
            :disabled="disabled" @click="$emit('update:modelValue', opt.value)">
      <svg v-if="opt.icon" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true" v-html="opt.icon"></svg>
      <span v-if="opt.label" :style="opt.style || undefined">{{ opt.label }}</span>
    </button>
  </div>
</template>

<script setup>
// Auswahl aus wenigen Möglichkeiten als Knopfreihe
defineProps({
    modelValue: { type: [String, Number, Boolean], default: null },
    options: { type: Array, required: true },   // { value, label?, icon?, title?, style? }
    label: { type: String, default: '' },
    disabled: { type: Boolean, default: false }
});
defineEmits(['update:modelValue']);
</script>
