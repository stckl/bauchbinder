<template>
  <div class="border-editor">
    <label v-if="label" style="font-size: 11px; color: #aaa; display: block; margin-bottom: 5px;">{{ label }}</label>
    <div style="display: flex; gap: 5px; align-items: center;">
      <select v-model="modelValue.borderStyle" class="ui inverted dropdown mini" style="flex: 1; padding: 4px; background: #2d2d2d; color: #fff; border: 1px solid #555; border-radius: 4px;">
        <option value="none">Kein</option>
        <option value="solid">Solid</option>
        <option value="dashed">Dashed</option>
        <option value="dotted">Dotted</option>
        <option value="double">Double</option>
      </select>
      
      <div v-if="modelValue.borderStyle !== 'none'" style="display: flex; gap: 5px; align-items: center; flex: 2;">
        <div class="ui inverted input mini" style="width: 60px;">
          <input type="number" step="1" min="0" v-model="modelValue.borderWidth" placeholder="px" title="Breite (px)" style="padding: 4px 8px;">
        </div>
        <div style="flex: 1;">
          <color-picker v-model="modelValue.borderColor" :no-label="true"></color-picker>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import ColorPicker from './ColorPicker.vue';

const props = defineProps({
  modelValue: {
    type: Object,
    required: true
  },
  label: {
    type: String,
    default: 'Rahmen'
  },
  noLabel: {
    type: Boolean,
    default: false
  }
});
</script>

<style scoped>
.border-editor select {
  height: 28px;
}
</style>
