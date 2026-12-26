// Gemeinsame Auswahl der Beispiel-Bauchbinde für die Vorschauen (Gestaltung und Animation).
// Zur Wahl stehen die Bauchbinden der Liste; gibt es keine, wird ein Beispieltext gezeigt.
import { ref, computed, watchEffect } from 'vue';
import { state } from './store.js';
import { plainText } from './text-utils.js';
import { withSamplePhoto } from './preview-photo.js';

export function usePreviewSample() {
    const sampleIndex = ref(-1);

    const sampleOptions = computed(() => {
        const opts = state.lowerthirds
            .map((item, index) => ({ index, label: (index + 1) + ' · ' + (plainText(item.name) || 'Ohne Namen') }));
        return opts.length ? opts : [{ index: -1, label: 'Beispiel: Max Mustermann' }];
    });

    watchEffect(() => {
        if (!sampleOptions.value.some((o) => o.index === sampleIndex.value)) sampleIndex.value = sampleOptions.value[0].index;
    });

    const sampleItem = computed(() => {
        const item = state.lowerthirds[sampleIndex.value];
        const sample = item
            ? JSON.parse(JSON.stringify(item))
            : { name: 'Max Mustermann', title: 'Beispiel-Titel', image: null };
        sample.id = 'preview';
        return withSamplePhoto(sample);
    });

    return { sampleIndex, sampleOptions, sampleItem };
}
