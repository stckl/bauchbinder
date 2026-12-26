<template>
  <div class="bb-chips" role="radiogroup" :aria-label="label">
    <button v-for="o in options" :key="o.value" type="button" role="radio" class="bb-chip" :class="{ 'is-on': modelValue === o.value }"
            :aria-checked="modelValue === o.value" :title="o.title || undefined" @click="$emit('update:modelValue', o.value)">
      <span>{{ o.label }}</span><span v-if="o.count !== undefined" class="bb-chip-count">{{ o.count }}</span>
    </button>
  </div>
</template>

<script setup>
// Reihe kleiner Auswahl-Knöpfe (Filter über einer Galerie): genau einer ist gewählt.
defineProps({
    modelValue: { type: String, default: '' },
    options: { type: Array, required: true },   // { value, label, count?, title? }
    label: { type: String, default: 'Filter' }
});
defineEmits(['update:modelValue']);
</script>
