<template>
  <div ref="box" class="bb-preview">
    <iframe ref="frame" :src="src" :title="title" tabindex="-1" :style="frameStyle" @load="onReady"></iframe>
  </div>
</template>

<script setup>
// Verkleinerte 16:9-Ansicht der Ausgabeseite. Die Seite wird in voller Größe (1920x1080)
// geladen und passend skaliert, damit alles genau so aussieht wie in der echten Ausgabe.
//   src ohne Zusatz       -> zeigt das Live-Geschehen (Übersicht)
//   src mit "?preview=1"  -> Vorschau, die nur per post() gesteuert wird und nie auf Sendung geht
// Mit zoom zeigt die Vorschau nicht das ganze Bild, sondern fährt nah an die Bauchbinde heran
// (die Vorschau-Seite meldet dafür, wo die Box liegt).
import { ref, computed, watch, onMounted, onBeforeUnmount } from 'vue';

const props = defineProps({
    src: { type: String, required: true },
    title: { type: String, default: 'Vorschau' },
    zoom: { type: Boolean, default: false },
    // nur für Vorschauen mit "?preview=1": Beispiel-Logo (Bild als data-URL), solange kein eigenes Logo geladen ist
    sampleLogo: { type: String, default: '' }
});
const emit = defineEmits(['ready']);

const box = ref(null);
const frame = ref(null);
const size = ref({ w: 0, h: 0 });
const target = ref(null);     // Lage der Box im 1920x1080-Bild, sobald die Vorschau-Seite sie gemeldet hat
let resizeObserver = null;

const frameStyle = computed(() => {
    const w = size.value.w, h = size.value.h;
    const full = w > 0 ? w / 1920 : 0.2;
    const t = target.value;
    if (!props.zoom || !t || !w || !h) return { transform: 'scale(' + full + ')' };
    // Reicht die Box (fast) über die ganze Bildbreite, steht stattdessen der Text in der Mitte
    const wide = t.w > 1920 * 0.7 && t.textW > 0;
    const focusX = wide ? t.textX : t.x;
    const focusW = wide ? t.textW : t.w;
    // so groß wie möglich, aber höchstens 1,6-fach und nie kleiner als das ganze Bild
    const scale = Math.max(full, Math.min((w * 0.88) / focusW, (h * (wide ? 0.5 : 0.7)) / t.h, 1.6));
    const tx = w / 2 - (focusX + focusW / 2) * scale;
    const ty = h / 2 - (t.y + t.h / 2) * scale;
    return { transform: 'translate(' + Math.round(tx) + 'px, ' + Math.round(ty) + 'px) scale(' + scale + ')' };
});

// Befehl an die Vorschau-Seite schicken (siehe setupPreviewCommands in playout-engine.js)
const post = (msg) => {
    const win = frame.value && frame.value.contentWindow;
    if (win) win.postMessage(JSON.parse(JSON.stringify(msg)), '*');
};
defineExpose({ post });

// Beispiel-Logo zuerst schicken, damit die gleich folgende Beispiel-Bauchbinde es schon hat
const sendSampleLogo = () => { if (props.src.includes('preview=1')) post({ bbPreview: 'sampleLogo', src: props.sampleLogo || null }); };
const onReady = () => { sendSampleLogo(); emit('ready'); };
watch(() => props.sampleLogo, sendSampleLogo);

// Die Vorschau-Seite meldet sich, sobald sie Befehle annehmen kann, und danach mit der Lage der Box
const onMessage = (event) => {
    if (!frame.value || event.source !== frame.value.contentWindow || !event.data) return;
    if (event.data.bbPreviewReady) onReady();
    if ('bbPreviewBox' in event.data) {
        const r = event.data.bbPreviewBox;
        // ohne Box (gerade keine Bauchbinde im Bild) bleibt die Ansicht, wo sie ist - kein Sprung aufs ganze Bild
        if (r && r.w > 0 && r.h > 0) target.value = r;
    }
};

onMounted(() => {
    if (box.value && typeof ResizeObserver !== 'undefined') {
        resizeObserver = new ResizeObserver((entries) => {
            const rect = entries[0].contentRect;
            if (rect.width > 0) size.value = { w: rect.width, h: rect.height };
        });
        resizeObserver.observe(box.value);
    }
    window.addEventListener('message', onMessage);
});

onBeforeUnmount(() => {
    if (resizeObserver) resizeObserver.disconnect();
    window.removeEventListener('message', onMessage);
});
</script>
