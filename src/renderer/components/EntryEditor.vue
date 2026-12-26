<template>
  <form class="bb-entry" novalidate @submit.prevent="save(true)">
    <header class="bb-entry-head">
      <h1 class="bb-h1">{{ entryId !== null ? 'Bauchbinde ' + (entryId + 1) + ' bearbeiten' : 'Neue Bauchbinde' }}</h1>
    </header>

    <div class="bb-entry-scroll">
      <!-- Diese Bauchbinde ist gerade auf Sendung: breiter Streifen über Text und Vorschau -->
      <div v-if="isOnAir" class="bb-entry-onair" role="status" title="Diese Bauchbinde ist gerade auf Sendung – Speichern ändert sie sofort im Bild">
        <span class="bb-entry-onair-dot" aria-hidden="true"></span>ON AIR
      </div>
      <div class="bb-entry-grid">
      <div class="bb-entry-main">

        <section class="bb-set">
          <h3 class="bb-set-title">Text</h3>
          <div class="bb-entry-texts">
            <label class="bb-field">Name
              <textarea v-model="nameWithNewlines" rows="2" class="bb-input bb-textarea" autofocus></textarea>
            </label>
            <label class="bb-field">Titel
              <textarea v-model="titleWithNewlines" rows="2" class="bb-input bb-textarea"></textarea>
            </label>
          </div>
          <p class="bb-set-note">Ein Zeilenumbruch im Feld erscheint auch in der Bauchbinde.</p>
          <div class="bb-field bb-entry-group">
            <span id="bb-entry-group-label">Gruppe</span>
            <!-- vorhandene Gruppen zum Antippen, dazu "Neue Gruppe" -->
            <div v-if="groups.length" class="bb-gchips" role="radiogroup" aria-labelledby="bb-entry-group-label">
              <button type="button" role="radio" class="bb-gchip" :class="{ 'is-on': !newGroupMode && !groupValue }" :aria-checked="!newGroupMode && !groupValue" @click="pickGroup('')">Ohne Gruppe</button>
              <button v-for="g in groups" :key="g" type="button" role="radio" class="bb-gchip" :class="{ 'is-on': !newGroupMode && groupValue === g }" :aria-checked="!newGroupMode && groupValue === g" @click="pickGroup(g)">
                <span data-no-i18n>{{ g }}</span><span v-if="groupCounts[g]" class="bb-gchip-count">{{ groupCounts[g] }}</span>
              </button>
              <button type="button" class="bb-gchip is-add" :class="{ 'is-on': newGroupMode }" :aria-pressed="newGroupMode" @click="startNewGroup">
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg>
                Neue Gruppe
              </button>
            </div>
            <input v-if="!groups.length || newGroupMode" ref="groupInputEl" v-model="groupValue" type="text" class="bb-input" :placeholder="groups.length ? 'Name der neuen Gruppe' : 'ohne Gruppe – z. B. Tag 1'" aria-labelledby="bb-entry-group-label">
          </div>
          <p class="bb-set-note">Optional. Bauchbinden einer Gruppe stehen in der Liste zusammen unter einer Überschrift, die sich zuklappen lässt. Eine neue Bauchbinde kommt ans Ende ihrer Gruppe.</p>
        </section>

        <section class="bb-set">
          <h3 class="bb-set-title">Bild und Logo</h3>
          <template v-if="entry.image">
            <div class="bb-logo-view"><img :src="entry.image" alt="Bild dieser Bauchbinde"></div>
            <div class="bb-set-actions">
              <button type="button" class="bb-btn" @click="$refs.imgInput.click()">Anderes Bild wählen</button>
              <button type="button" class="bb-btn" @click="entry.image = null">Bild entfernen</button>
            </div>
          </template>
          <div v-else class="bb-drop" role="button" tabindex="0" @dragover.prevent @drop.prevent="handleImageDrop" @click="$refs.imgInput.click()" @keydown.enter.prevent="$refs.imgInput.click()" @keydown.space.prevent="$refs.imgInput.click()">
            <strong>Bild hierher ziehen oder klicken</strong>
            <span>Optional, zum Beispiel ein Porträt. Erscheint nur in dieser Bauchbinde.</span>
          </div>
          <input ref="imgInput" type="file" accept="image/*" hidden @change="handleImageDrop({ dataTransfer: { files: $event.target.files } }); $event.target.value = ''">
          <div class="bb-opt">
            <span class="bb-opt-label">Logo anzeigen <small>{{ hasGlobalLogo ? 'das Logo aus der allgemeinen Gestaltung' : 'In der allgemeinen Gestaltung ist noch kein Logo hochgeladen.' }}</small></span>
            <div class="bb-opt-ctl"><bb-switch v-model="entry.showGlobalLogo" label="Logo in dieser Bauchbinde anzeigen"></bb-switch></div>
          </div>
        </section>


        <section class="bb-set">
          <h3 class="bb-set-title">Standzeit</h3>
          <div class="bb-opt">
            <span class="bb-opt-label">Eigene Standzeit für diese Bauchbinde <small>{{ globalAutoHide > 0 ? 'Aus: Sie blendet wie auf der Seite „Bauchbinden“ eingestellt nach ' + globalAutoHide + ' s von selbst aus.' : 'Aus: Sie bleibt stehen, bis sie ausgeblendet wird (Einstellung auf der Seite „Bauchbinden“).' }}</small></span>
            <div class="bb-opt-ctl"><bb-switch :model-value="!!entry.useOwnAutoHide" label="Eigene Standzeit für diese Bauchbinde" @update:model-value="setOwnAutoHide"></bb-switch></div>
          </div>
          <div v-if="entry.useOwnAutoHide" class="bb-opt">
            <span class="bb-opt-label">Automatisch ausblenden nach <small>0 = bleibt stehen, bis sie ausgeblendet wird</small></span>
            <div class="bb-opt-ctl bb-sec-ctl"><input v-model.number="entry.autoHide" type="number" min="0" max="3600" step="1" class="bb-input bb-sec-input" aria-label="Sekunden bis zum Ausblenden"><span>s</span></div>
          </div>
        </section>

      </div>

      <aside class="bb-entry-side">
        <section class="bb-card" aria-labelledby="bb-h-eprev">
          <div class="bb-card-head">
            <h2 id="bb-h-eprev" class="bb-h2">Vorschau</h2>
            <span class="bb-card-note">geht nicht auf Sendung</span>
          </div>
          <div class="bb-pv">
            <div class="bb-pv-screen">
              <output-preview ref="preview" :class="'is-' + previewBg" :zoom="previewZoom" :src="previewUrl" title="Vorschau dieser Bauchbinde" :sample-logo="sampleLogoSrc" @ready="sendPreview"></output-preview>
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
                <button type="button" class="bb-btn" @click="testAnimation">Animation testen</button>
              </div>
            </div>
          </div>
        </section>
      </aside>
      </div>
    </div>

    <footer class="bb-entry-foot">
      <button v-if="entryId !== null" type="button" class="bb-btn bb-btn-danger" @click="remove">Bauchbinde löschen</button>
      <span class="bb-entry-spacer"></span>
      <button type="button" class="bb-btn" @click="cancel">Abbrechen</button>
      <button v-if="entryId === null" type="button" class="bb-btn is-raised" @click="save(false)">Speichern und nächste anlegen</button>
      <button type="submit" class="bb-btn is-go">{{ entryId === null ? 'Speichern und schließen' : 'Speichern' }}</button>
    </footer>
  </form>
</template>

<script setup>
// Fenster zum Anlegen und Bearbeiten einer Bauchbinde: Text, Gruppe, Bild, Logo und Standzeit.
import { ref, onMounted, onBeforeUnmount, computed, watch, nextTick } from 'vue';
import BbSwitch from './ui/BbSwitch.vue';
import BbSeg from './ui/BbSeg.vue';
import { samplePhotoOn, withSamplePhoto } from '../preview-photo.js';
import { sampleLogoSrc } from '../preview-logo.js';
import OutputPreview from './OutputPreview.vue';
// vorhandene Gruppen (Vorschläge im Feld "Gruppe") und die allgemeine Standzeit kommen vom Hauptprozess
const groups = ref([]);
const groupCounts = ref({});
const newGroupMode = ref(false);
const groupInputEl = ref(null);
const globalAutoHide = ref(0);
import { usePreviewView, VIEW_BG_OPTIONS, VIEW_ZOOM_OPTIONS } from '../preview-view.js';
import ViewImageButton from './ViewImageButton.vue';

const ipc = (typeof window !== 'undefined' && window.require) ? window.require('electron').ipcRenderer : null;

const emptyEntry = () => ({ name: '', title: '', image: null, showGlobalLogo: true });

const entry = ref(emptyEntry());
const entryId = ref(null);
const currentGlobalDesign = ref(null);

const hasGlobalLogo = computed(() => !!currentGlobalDesign.value?.logo);

const nameWithNewlines = computed({
    get: () => (entry.value.name || '')
        .replace(/<br\s*\/?>/gi, '\n')
        .replace(/&nbsp;/g, ' ')
        .replace(/&lt;/g, '<').replace(/&gt;/g, '>'),
    set: (val) => {
        entry.value.name = val
            .replace(/</g, '&lt;').replace(/>/g, '&gt;')
            .replace(/\n/g, '<br>')
            .replace(/ /g, '&nbsp;');
    }
});

const titleWithNewlines = computed({
    get: () => (entry.value.title || '')
        .replace(/<br\s*\/?>/gi, '\n')
        .replace(/&nbsp;/g, ' ')
        .replace(/&lt;/g, '<').replace(/&gt;/g, '>'),
    set: (val) => {
        entry.value.title = val
            .replace(/</g, '&lt;').replace(/>/g, '&gt;')
            .replace(/\n/g, '<br>')
            .replace(/ /g, '&nbsp;');
    }
});


// ---------- Vorschau ----------
const previewUrl = 'http://127.0.0.1:5001/?preview=1';
const preview = ref(null);
const previewItem = () => {
    const item = JSON.parse(JSON.stringify(entry.value));
    item.id = 'preview';
    return withSamplePhoto(item);
};
// Beispielbild an/aus (Gestaltung › Bild): Vorschau gleich neu zeigen
watch(samplePhotoOn, () => sendPreview());
const sendPreview = () => { if (preview.value) preview.value.post({ bbPreview: 'set', item: previewItem() }); };
const testAnimation = () => { if (preview.value) preview.value.post({ bbPreview: 'test', item: previewItem() }); };

// Jede Änderung kurz darauf in der Vorschau zeigen
let previewTimer = null;
watch(entry, () => {
    clearTimeout(previewTimer);
    previewTimer = setTimeout(sendPreview, 60);
}, { deep: true });

// Ansicht und Hintergrund der Vorschau (nur Ansichtssache, wird nicht mit ausgegeben) - jedes Fenster merkt sie sich einzeln
const previewBgOptions = VIEW_BG_OPTIONS;
const previewZoomOptions = VIEW_ZOOM_OPTIONS;
const { bg: previewBg, zoom: previewZoom } = usePreviewView('editor');


// ON AIR: Kennung der Bauchbinde, die gerade auf Sendung ist (kommt beim Öffnen und bei jeder Änderung vom Hauptprozess)
const liveUid = ref(null);
const isOnAir = computed(() => !!(entryId.value !== null && entry.value && entry.value.uid && entry.value.uid === liveUid.value));

onMounted(() => {
    ipc.on('status-update', (event, arg) => { liveUid.value = arg && arg.activeItem && arg.activeItem.uid ? arg.activeItem.uid : null; });
    ipc.on('setup-editor', (event, arg) => {
        liveUid.value = arg.activeUid || null;
        currentGlobalDesign.value = arg.globalDesign;
        if (arg.entry) {
            const loaded = JSON.parse(JSON.stringify(arg.entry));
            // Migration
            if (loaded.hideGlobalLogo !== undefined) {
                loaded.showGlobalLogo = !loaded.hideGlobalLogo;
                delete loaded.hideGlobalLogo;
            }
            if (loaded.showGlobalLogo === undefined) loaded.showGlobalLogo = true;

            entry.value = loaded;
        } else {
            entry.value = emptyEntry();
            if (arg.presetGroup) entry.value.group = arg.presetGroup;   // über "+" an einer Gruppe geöffnet
        }
        entryId.value = arg.id;
        groups.value = Array.isArray(arg.groups) ? arg.groups : [];
        groupCounts.value = arg.groupCounts && typeof arg.groupCounts === 'object' ? arg.groupCounts : {};
        newGroupMode.value = false;
        globalAutoHide.value = Number(arg.autoHide) || 0;
    });
    ipc.send('editor-ready');
});

onBeforeUnmount(() => { clearTimeout(previewTimer); });

const groupValue = computed({
    get: () => entry.value.group || '',
    set: (v) => { entry.value.group = v; }
});
const pickGroup = (g) => { newGroupMode.value = false; groupValue.value = g; };
const startNewGroup = () => {
    newGroupMode.value = true;
    groupValue.value = '';
    nextTick(() => { if (groupInputEl.value) groupInputEl.value.focus(); });
};
const setOwnAutoHide = (on) => {
    entry.value.useOwnAutoHide = on;
    if (on && (entry.value.autoHide === undefined || entry.value.autoHide === null || entry.value.autoHide === '')) entry.value.autoHide = globalAutoHide.value > 0 ? globalAutoHide.value : 8;
};

const save = (close = true) => {
    const data = JSON.parse(JSON.stringify(entry.value));
    // Gruppe ohne Leerzeichen am Rand; leer = keine Gruppe
    const g = String(data.group || '').trim();
    if (g) data.group = g; else delete data.group;
    if (data.useOwnAutoHide) data.autoHide = Math.max(0, Math.min(3600, Math.round(Number(data.autoHide) || 0)));
    ipc.send('save-entry', { id: entryId.value, entry: data, close: close });

    if (!close && entryId.value === null) {
        // nächste neue Bauchbinde: gleich wieder in dieselbe Gruppe
        entry.value = emptyEntry();
        if (g) {
            entry.value.group = g;
            if (!groups.value.includes(g)) groups.value = [...groups.value, g];
            groupCounts.value = { ...groupCounts.value, [g]: (groupCounts.value[g] || 0) + 1 };
            newGroupMode.value = false;
        }
    }
};

const cancel = () => { window.close(); };

const remove = () => {
    if (confirm('Diese Bauchbinde wirklich löschen?')) {
        ipc.send('delete-entry', entryId.value);
    }
};

const handleImageDrop = (e) => {
    const files = Array.from(e.dataTransfer.files);
    if (files.length > 0) {
        const file = files[0];
        const reader = new FileReader();
        reader.onload = (event) => { entry.value.image = event.target.result; };
        reader.readAsDataURL(file);
    }
};
</script>
