<template>
  <button type="button" class="bb-switch" role="switch" :aria-checked="!!modelValue" :aria-label="label || undefined" :disabled="disabled"
          :class="{ 'is-on': !!modelValue }" @click="$emit('update:modelValue', !modelValue)">
    <span class="bb-switch-knob" aria-hidden="true"></span>
  </button>
</template>

<script setup>
// Ein/Aus-Schalter
defineProps({
    modelValue: { type: Boolean, default: false },
    label: { type: String, default: '' },
    disabled: { type: Boolean, default: false }
});
defineEmits(['update:modelValue']);
</script>
