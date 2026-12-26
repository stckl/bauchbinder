<template>
  <span class="bb-viewimg">
    <!-- immer nur ein Knopf: ohne eigenes Bild "hochladen", mit eigenem Bild "zurück zum Standard" -->
    <button v-if="!viewImage" type="button" class="bb-btn is-icon bb-viewimg-btn" title="Eigenes Hintergrundbild hochladen"
            aria-label="Eigenes Hintergrundbild hochladen" @click="pick">
      <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="9" cy="10" r="2"/><path d="M21 16l-5-5-9 9"/></svg>
    </button>
    <button v-else type="button" class="bb-btn is-icon bb-viewimg-btn" title="Eigenes Hintergrundbild entfernen – zurück zum Standardbild" aria-label="Eigenes Hintergrundbild entfernen" @click="resetViewImage">
      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"/></svg>
    </button>
    <input ref="file" type="file" accept="image/*" hidden @change="onFile">
  </span>
</template>

<script setup>
// Kleiner Knopf neben "Hintergrund": eigenes Bild für die Ansicht "Bild" hochladen - ist eines drin, wird er zum ✕ (zurück zum Standardbild).
// Das Bild gilt für alle Vorschau- und Ausgabefenster der App; nach dem Hochladen zeigt dieses Fenster gleich "Bild".
import { ref } from 'vue';
import { viewImage, setViewImageFile, resetViewImage } from '../view-image.js';

const emit = defineEmits(['uploaded']);
const file = ref(null);
const pick = () => { if (file.value) { file.value.value = ''; file.value.click(); } };
const onFile = async (event) => {
    const f = event.target.files && event.target.files[0];
    if (!f) return;
    try {
        if (await setViewImageFile(f)) emit('uploaded');
    } catch (e) {
        alert('Dieses Bild lässt sich nicht öffnen. Bitte ein JPG oder PNG wählen.');
    }
};
</script>
