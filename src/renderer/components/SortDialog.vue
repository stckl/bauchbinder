<template>
  <!-- Fenster "Liste ordnen": alles zum Vorbereiten an einem Ort – sortieren, Gruppen verwalten, mehrere Bauchbinden
       verschieben, duplizieren oder löschen. Auch für lange Listen (200+). Erst "Übernehmen" ändert die Liste. -->
  <div class="bb-modal-back bb-open-back" @mousedown.self="close">
    <div class="bb-modal bb-open-modal bb-sort-modal" role="dialog" aria-modal="true" aria-labelledby="bb-h-sort">
      <div class="bb-sort-head">
        <h2 id="bb-h-sort" class="bb-h2">Liste ordnen</h2>
        <span class="bb-hint">{{ flat.length === 1 ? '1 Bauchbinde' : flat.length + ' Bauchbinden' }} · Gruppen bleiben zusammen</span>
        <button type="button" class="bb-btn is-icon bb-sort-close" aria-label="Schließen" title="Schließen (Esc)" @click="close">
          <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18"/></svg>
        </button>
      </div>

      <div class="bb-sort-body">
        <!-- links: schnell sortieren und Gruppen -->
        <div class="bb-sort-side">
          <div class="bb-sort-box">
            <h3 class="bb-sort-h">Schnell sortieren</h3>
            <p class="bb-hint">Sortiert innerhalb jeder Gruppe.</p>
            <div class="bb-sort-quick">
              <button type="button" class="bb-btn" @click="quick('name', 1)">Name A–Z</button>
              <button type="button" class="bb-btn" @click="quick('name', -1)">Name Z–A</button>
              <button type="button" class="bb-btn" @click="quick('title', 1)">Titel A–Z</button>
              <button type="button" class="bb-btn" @click="quick('title', -1)">Titel Z–A</button>
              <button type="button" class="bb-btn" @click="quick('reverse')">Umdrehen</button>
            </div>
          </div>

          <div class="bb-sort-box">
            <h3 class="bb-sort-h">Gruppen</h3>
            <p class="bb-hint">Mit der Maus am Griff links ziehen oder mit den Pfeilen ordnen.</p>
            <draggable v-model="order" :item-key="(g) => 'g:' + g" tag="ul" class="bb-sort-groups" handle=".bb-sort-ghandle" :animation="150">
              <template #item="{ element: g, index: gi }">
                <li :class="{ 'is-empty': !(blocks[g] || []).length }">
                  <span class="bb-sort-ghandle" title="Ziehen, um die Gruppe zu verschieben" aria-hidden="true"><svg width="10" height="16" viewBox="0 0 10 16" fill="currentColor" aria-hidden="true"><circle cx="2.5" cy="3" r="1.4"/><circle cx="7.5" cy="3" r="1.4"/><circle cx="2.5" cy="8" r="1.4"/><circle cx="7.5" cy="8" r="1.4"/><circle cx="2.5" cy="13" r="1.4"/><circle cx="7.5" cy="13" r="1.4"/></svg></span>
                  <!-- umbenennen -->
                  <template v-if="renaming === g && g">
                    <input v-model="renameValue" type="text" class="bb-input bb-sort-ginput" maxlength="80" aria-label="Neuer Name der Gruppe" @keydown.enter.prevent="doRename(g)" @keydown.esc.stop.prevent="renaming = null" @blur="doRename(g)">
                  </template>
                  <template v-else-if="deleting === g">
                    <span class="bb-sort-gask">„{{ g }}“ löschen?</span>
                  </template>
                  <template v-else>
                    <span class="bb-sort-gname" :title="g ? 'Doppelklick zum Umbenennen' : ''" @dblclick="startRename(g)"><span v-if="g" data-no-i18n>{{ g }}</span><template v-else>Ohne Gruppe</template></span>
                    <span class="bb-sort-gcount">{{ (blocks[g] || []).length }}</span>
                  </template>
                  <span v-if="deleting !== g" class="bb-sort-gbtns">
                    <button v-if="g && renaming !== g" type="button" class="bb-btn is-icon bb-sort-mini" title="Umbenennen" aria-label="Gruppe umbenennen" @click="startRename(g)">
                      <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><path d="M4 20h4L19 9l-4-4L4 16v4z"/></svg>
                    </button>
                    <span v-else class="bb-sort-mini-gap" aria-hidden="true"></span>
                    <button v-if="g" type="button" class="bb-btn is-icon bb-sort-mini bb-sort-del" title="Gruppe löschen" aria-label="Gruppe löschen" @click="askDelete(g)">
                      <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 7h16M9 7V4.5h6V7M6.5 7l1 13h9l1-13"/></svg>
                    </button>
                    <span v-else class="bb-sort-mini-gap" aria-hidden="true"></span>
                    <button type="button" class="bb-btn is-icon bb-sort-mini" :disabled="gi === 0" aria-label="Gruppe nach oben" title="Gruppe nach oben" @click="moveGroup(gi, -1)">
                      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 15 6-6 6 6"/></svg>
                    </button>
                    <button type="button" class="bb-btn is-icon bb-sort-mini" :disabled="gi === order.length - 1" aria-label="Gruppe nach unten" title="Gruppe nach unten" @click="moveGroup(gi, 1)">
                      <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>
                    </button>
                  </span>
                  <!-- Gruppe mit Bauchbinden löschen: nachfragen, was mit den Bauchbinden passiert -->
                  <span v-else class="bb-sort-gconfirm">
                    <button type="button" class="bb-btn bb-sort-small" title="Die Bauchbinden bleiben, nur ohne Gruppe" @click="deleteGroup(g, false)">Nur die Gruppe</button>
                    <button type="button" class="bb-btn bb-btn-danger bb-sort-small" @click="deleteGroup(g, true)">Mit Bauchbinden</button>
                    <button type="button" class="bb-btn bb-sort-small" @click="deleting = null">Abbrechen</button>
                  </span>
                </li>
              </template>
            </draggable>
            <div class="bb-sort-newgroup">
              <input v-model="newGroupName" type="text" class="bb-input" placeholder="Neue Gruppe, z. B. Tag 3" aria-label="Name der neuen Gruppe" maxlength="80" @keydown.enter.prevent="createGroup(newGroupName, false)">
              <button type="button" class="bb-btn is-icon bb-gicon bb-gsave" :disabled="!newGroupName.trim()" title="Gruppe anlegen" aria-label="Gruppe anlegen" @click="createGroup(newGroupName, false)">
                <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 4h11.5L20 7.5V19a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z"/><path d="M8 4v4.5h7V4"/><path d="M7.5 20v-6h9v6"/></svg>
              </button>
            </div>
            <button type="button" class="bb-btn" :disabled="order.filter(Boolean).length < 2" @click="sortGroups">Gruppen A–Z</button>
          </div>
        </div>

        <!-- rechts: die Liste -->
        <div class="bb-sort-main">
          <div class="bb-sort-tools">
            <input v-model="search" type="search" class="bb-input bb-sort-search" placeholder="Suchen: Name, Titel oder Gruppe" aria-label="In der Liste suchen" @keydown.esc="onSearchEsc">
            <button type="button" class="bb-btn bb-sort-small" :disabled="!shownCount" @click="toggleAll">{{ allShownSelected ? 'Keine auswählen' : (search ? 'Alle Treffer auswählen' : 'Alle auswählen') }}</button>
            <span class="bb-hint">{{ selCount === 1 ? '1 ausgewählt' : selCount + ' ausgewählt' }}</span>
          </div>
          <!-- Aktionen für die angehakten Bauchbinden -->
          <div class="bb-sort-actions" role="toolbar" aria-label="Ausgewählte Bauchbinden">
            <span class="bb-gmenu-wrap">
              <button type="button" class="bb-btn bb-sort-small" :disabled="!selCount" :aria-expanded="menuOpen" @click.stop="menuOpen = !menuOpen">
                In Gruppe
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>
              </button>
              <div v-if="menuOpen" class="bb-gmenu" role="menu" @click.stop>
                <button type="button" class="bb-gmenu-item" role="menuitem" @click="moveSelectedTo('')">Ohne Gruppe</button>
                <button v-for="g in order.filter(Boolean)" :key="'m' + g" type="button" class="bb-gmenu-item" role="menuitem" @click="moveSelectedTo(g)"><span data-no-i18n>{{ g }}</span><span class="bb-gmenu-count">{{ (blocks[g] || []).length }}</span></button>
                <div class="bb-sort-menu-new">
                  <input v-model="menuNewGroup" type="text" class="bb-input" placeholder="Neue Gruppe" aria-label="Neue Gruppe für die Ausgewählten" maxlength="80" @keydown.enter.prevent="createGroup(menuNewGroup, true)">
                  <button type="button" class="bb-btn is-icon bb-gicon bb-gsave" :disabled="!menuNewGroup.trim()" title="Neue Gruppe anlegen und die Ausgewählten hineinlegen" aria-label="Neue Gruppe anlegen und die Ausgewählten hineinlegen" @click="createGroup(menuNewGroup, true)">
                    <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 4h11.5L20 7.5V19a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z"/><path d="M8 4v4.5h7V4"/><path d="M7.5 20v-6h9v6"/></svg>
                  </button>
                </div>
              </div>
            </span>
            <button type="button" class="bb-btn bb-sort-small" :disabled="!selCount" @click="moveSelectedEnd('top')">Ganz nach oben</button>
            <button type="button" class="bb-btn bb-sort-small" :disabled="!selCount" @click="moveSelectedEnd('bottom')">Ganz nach unten</button>
            <button type="button" class="bb-btn bb-sort-small" :disabled="!selCount" @click="duplicateSelected">Duplizieren</button>
            <button type="button" class="bb-btn bb-btn-danger bb-sort-small" :disabled="!selCount" @click="deleteSelected">Löschen</button>
          </div>

          <div ref="listEl" class="bb-sort-list">
            <template v-for="g in order" :key="'b' + g">
              <section v-if="!search || shownByBlock[g].length" class="bb-sort-block">
                <div class="bb-sort-bhead">
                  <span v-if="g" data-no-i18n>{{ g }}</span><template v-else>Ohne Gruppe</template>
                  <span class="bb-sort-gcount">{{ (blocks[g] || []).length }}</span>
                </div>
                <draggable v-model="blocks[g]" item-key="uid" group="bb-sort-rows" handle=".bb-sort-handle" :disabled="!!search" :animation="150" class="bb-sort-drop" @end="afterDrag">
                  <template #item="{ element: it }">
                    <div v-show="!search || matchSet.has(it.uid)" class="bb-sort-row" :class="{ 'is-moved': it.uid === lastMoved, 'is-live': it.uid === liveUid, 'is-sel': selected.has(it.uid) }">
                      <span class="bb-sort-handle" :class="{ 'is-off': !!search }" :title="search ? 'Ziehen geht nicht während der Suche' : 'Ziehen, um zu verschieben (auch in eine andere Gruppe)'" aria-hidden="true"><svg width="10" height="16" viewBox="0 0 10 16" fill="currentColor" aria-hidden="true"><circle cx="2.5" cy="3" r="1.4"/><circle cx="7.5" cy="3" r="1.4"/><circle cx="2.5" cy="8" r="1.4"/><circle cx="7.5" cy="8" r="1.4"/><circle cx="2.5" cy="13" r="1.4"/><circle cx="7.5" cy="13" r="1.4"/></svg></span>
                      <button type="button" class="bb-row-check bb-sort-check" :class="{ 'is-on': selected.has(it.uid) }" role="checkbox" :aria-checked="selected.has(it.uid)" :aria-label="'Auswählen: ' + nameOf(it)" @click="toggle(it)">
                        <svg v-if="selected.has(it.uid)" width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="3" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m5 12.5 4.5 4.5L19 7.5"/></svg>
                      </button>
                      <input type="text" inputmode="numeric" class="bb-input bb-sort-pos" :value="posOf[it.uid]" :aria-label="'Platz von ' + nameOf(it)" title="Nummer eintippen und Enter: Die Bauchbinde springt auf diesen Platz" @keydown.enter.prevent="jump(it, $event)" @blur="$event.target.value = posOf[it.uid]" @focus="$event.target.select()">
                      <span class="bb-sort-text" title="Doppelklick: im Fenster „Bauchbinde bearbeiten“ öffnen" @click="toggle(it)" @dblclick="openEdit(it)">
                        <span class="bb-sort-name" data-no-i18n>{{ nameOf(it) || '–' }}</span>
                        <span class="bb-sort-title" data-no-i18n>{{ plainText(it.title) }}</span>
                      </span>
                      <span v-if="it.uid === liveUid" class="bb-sort-live">ON AIR</span>
                      <span v-if="isNew(it)" class="bb-sort-tag">Kopie</span>
                      <span class="bb-sort-btns">
                        <button type="button" class="bb-btn is-icon bb-sort-mini" :disabled="isNew(it)" :title="isNew(it) ? 'Die Kopie gibt es erst nach „Übernehmen“ – dann bearbeiten' : 'Bearbeiten (wie in der Liste)'" aria-label="Bearbeiten" @click="openEdit(it)">
                          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linejoin="round" aria-hidden="true"><path d="M4 20h4L19 9l-4-4L4 16v4z"/></svg>
                        </button>
                        <button type="button" class="bb-btn is-icon bb-sort-mini bb-sort-del" :disabled="it.uid === liveUid" :title="it.uid === liveUid ? 'Die Bauchbinde ist gerade ON AIR und kann nicht gelöscht werden' : 'Bauchbinde löschen'" aria-label="Bauchbinde löschen" @click="deleteOne(it)">
                          <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 7h16M9 7V4.5h6V7M6.5 7l1 13h9l1-13"/></svg>
                        </button>
                        <button type="button" class="bb-btn is-icon bb-sort-mini" :disabled="isFirst(it, g)" title="Einen Platz nach oben" aria-label="Nach oben" @click="step(it, g, -1)">
                          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 15 6-6 6 6"/></svg>
                        </button>
                        <button type="button" class="bb-btn is-icon bb-sort-mini" :disabled="isLast(it, g)" title="Einen Platz nach unten" aria-label="Nach unten" @click="step(it, g, 1)">
                          <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m6 9 6 6 6-6"/></svg>
                        </button>
                      </span>
                    </div>
                  </template>
                  <template #footer>
                    <p v-if="!(blocks[g] || []).length" class="bb-sort-dropnote">{{ g ? 'Leer – Bauchbinden hierher ziehen' : 'Hierher ziehen, um Bauchbinden aus ihrer Gruppe zu nehmen' }}</p>
                  </template>
                </draggable>
              </section>
            </template>
            <p v-if="search && !shownCount" class="bb-hint bb-sort-empty">Nichts gefunden.</p>
          </div>
          <p v-if="note" class="bb-hint bb-sort-note">{{ note }}</p>
        </div>
      </div>

      <div class="bb-sort-foot">
        <button type="button" class="bb-btn" :disabled="!changed" @click="reset">Zurücksetzen</button>
        <span class="bb-hint bb-sort-summary"><template v-if="summary.length"><span>Geändert:</span> <template v-for="(part, i) in summary" :key="part"><span v-if="i"> · </span><span>{{ part }}</span></template></template></span>
        <span class="bb-sort-foot-end">
          <button type="button" class="bb-btn" @click="close">Abbrechen</button>
          <button type="button" class="bb-btn is-go" :disabled="!changed" @click="apply">Übernehmen</button>
        </span>
      </div>
    </div>
  </div>
</template>

<script setup>
// Arbeitet auf Kopien der Bauchbinden; erst "Übernehmen" ändert die Liste (Strg+Z geht danach wie gewohnt).
// Gruppen bleiben immer zusammen: Jede Gruppe ist ein Block, "Ohne Gruppe" ist ein eigener Block. Zieht man eine
// Bauchbinde in einen anderen Block, wechselt sie in diese Gruppe. Die Gruppen selbst lassen sich als Ganzes ordnen.
import { ref, computed, watch, onMounted, onBeforeUnmount, nextTick } from 'vue';
import draggable from 'vuedraggable';
import { groupOf, foldText, cloneDeep, duplicateItem } from '../list-utils.js';
import { plainText } from '../text-utils.js';

const props = defineProps({
    items: { type: Array, required: true },     // die Bauchbinden in der aktuellen Reihenfolge
    groups: { type: Array, default: () => [] }, // alle Gruppen (auch leere), in ihrer Reihenfolge
    liveUid: { type: String, default: null }    // Bauchbinde, die gerade ON AIR ist (wird nie gelöscht)
});
const emit = defineEmits(['close', 'apply']);

const nameOf = (it) => plainText(it.name).replace(/\s+/g, ' ').trim();
const titleOf = (it) => plainText(it.title).replace(/\s+/g, ' ').trim();
const coll = new Intl.Collator('de', { sensitivity: 'base', numeric: true });

// ---------- Arbeitsstand ----------
let initialUids = props.items.map((it) => it.uid);
let initialGroupOf = new Map(props.items.map((it) => [it.uid, groupOf(it)]));
const build = () => {
    const b = {}, o = [];
    const add = (g) => { if (!(g in b)) { b[g] = []; o.push(g); } };
    props.items.forEach((it) => { const g = groupOf(it); add(g); b[g].push(cloneDeep(it)); });
    props.groups.forEach((g) => { if (g) add(g); });   // leere Gruppen
    add('');                                            // "Ohne Gruppe" ist immer da (Ablage zum Herausnehmen)
    return { b, o };
};
const first = build();
const initialOrder = first.o.join('\u0001');
const blocks = ref(first.b);
const order = ref(first.o);
const selected = ref(new Set());
const search = ref('');
const note = ref('');
const lastMoved = ref(null);
const listEl = ref(null);
const menuOpen = ref(false);
const menuNewGroup = ref('');
const newGroupName = ref('');
const renaming = ref(null);
const renameValue = ref('');
const deleting = ref(null);

const flat = computed(() => order.value.flatMap((g) => blocks.value[g] || []));
const posOf = computed(() => { const m = {}; flat.value.forEach((it, i) => { m[it.uid] = i + 1; }); return m; });
const isFirst = (it, g) => (blocks.value[g] || [])[0] === it;
const isLast = (it, g) => { const a = blocks.value[g] || []; return a[a.length - 1] === it; };
const isNew = (it) => !initialGroupOf.has(it.uid);
const say = (t) => { note.value = t; };

// Gruppe jeder Bauchbinde an ihren Block anpassen (nach dem Ziehen in einen anderen Block)
const syncGroups = () => {
    Object.keys(blocks.value).forEach((g) => (blocks.value[g] || []).forEach((it) => { if (g) it.group = g; else delete it.group; }));
};
const afterDrag = () => { syncGroups(); say(''); };
const touch = () => { blocks.value = { ...blocks.value }; };

// ---------- Suche und Auswahl ----------
const q = computed(() => foldText(search.value.trim()));
const matchSet = computed(() => {
    const s = new Set();
    order.value.forEach((g) => (blocks.value[g] || []).forEach((it) => {
        if (!q.value || foldText(nameOf(it) + ' ' + titleOf(it) + ' ' + g).includes(q.value)) s.add(it.uid);
    }));
    return s;
});
const shownByBlock = computed(() => {
    const m = {};
    order.value.forEach((g) => { m[g] = (blocks.value[g] || []).filter((it) => matchSet.value.has(it.uid)); });
    return m;
});
const shownCount = computed(() => matchSet.value.size);
const selCount = computed(() => flat.value.filter((it) => selected.value.has(it.uid)).length);
const allShownSelected = computed(() => shownCount.value > 0 && [...matchSet.value].every((u) => selected.value.has(u)));
const toggle = (it) => { const s = new Set(selected.value); if (s.has(it.uid)) s.delete(it.uid); else s.add(it.uid); selected.value = s; };
const toggleAll = () => {
    if (allShownSelected.value) { const s = new Set(selected.value); matchSet.value.forEach((u) => s.delete(u)); selected.value = s; }
    else selected.value = new Set([...selected.value, ...matchSet.value]);
};

// ---------- Sortieren ----------
const quick = (how, dir = 1) => {
    Object.keys(blocks.value).forEach((g) => {
        const arr = [...blocks.value[g]];
        if (how === 'reverse') arr.reverse();
        else {
            const key = how === 'title' ? titleOf : nameOf;
            arr.sort((a, b) => dir * coll.compare(key(a), key(b)));
        }
        blocks.value[g] = arr;
    });
    touch(); say('');
};
const moveGroup = (gi, dir) => {
    const o = [...order.value];
    const j = gi + dir;
    if (j < 0 || j >= o.length) return;
    [o[gi], o[j]] = [o[j], o[gi]];
    order.value = o;
};
// Gruppen A–Z; "Ohne Gruppe" bleibt oben bzw. unten, wo es gerade ist
const sortGroups = () => {
    const named = order.value.filter(Boolean).sort((a, b) => coll.compare(a, b));
    const i = order.value.indexOf('');
    order.value = i === 0 ? ['', ...named] : [...named, ''];
};

// ---------- Einzelne Bauchbinde verschieben ----------
const scrollToMoved = () => nextTick(() => {
    const el = listEl.value && listEl.value.querySelector('.bb-sort-row.is-moved');
    if (el) el.scrollIntoView({ block: 'nearest' });
});
const step = (it, g, dir) => {
    const arr = [...blocks.value[g]];
    const i = arr.indexOf(it), j = i + dir;
    if (i < 0 || j < 0 || j >= arr.length) return;
    [arr[i], arr[j]] = [arr[j], arr[i]];
    blocks.value[g] = arr; touch();
    lastMoved.value = it.uid; say('');
    scrollToMoved();
};
// Platz per Nummer: innerhalb der eigenen Gruppe (sonst würde sie die Gruppe verlassen – dafür: ziehen oder "In Gruppe")
const jump = (it, ev) => {
    const want = parseInt(String(ev.target.value).replace(/\D/g, ''), 10);
    ev.target.blur();
    if (!Number.isFinite(want)) return;
    const g = groupOf(it);
    const arr = [...blocks.value[g]];
    const before = order.value.slice(0, order.value.indexOf(g)).reduce((n, k) => n + (blocks.value[k] || []).length, 0);
    const lo = before + 1, hi = before + arr.length;
    const target = Math.max(lo, Math.min(hi, want));
    say(target === want ? '' : (g
        ? 'Platz ' + target + ' – weiter geht es nicht, die Bauchbinde bleibt in ihrer Gruppe (Plätze ' + lo + ' bis ' + hi + '). In eine andere Gruppe: ziehen oder „In Gruppe“.'
        : 'Platz ' + target + ' – die Bauchbinden ohne Gruppe stehen auf den Plätzen ' + lo + ' bis ' + hi + '.'));
    arr.splice(arr.indexOf(it), 1);
    arr.splice(target - before - 1, 0, it);
    blocks.value[g] = arr; touch();
    lastMoved.value = it.uid;
    scrollToMoved();
};

// ---------- Aktionen für die Ausgewählten ----------
const selectedItems = () => flat.value.filter((it) => selected.value.has(it.uid));
// in eine Gruppe legen: ans Ende dieser Gruppe; danach ist nichts mehr ausgewählt
const moveSelectedTo = (g) => {
    menuOpen.value = false;
    const moving = selectedItems().filter((it) => groupOf(it) !== g);
    if (!(g in blocks.value)) { blocks.value[g] = []; order.value = [...order.value, g]; }
    Object.keys(blocks.value).forEach((k) => { if (k !== g) blocks.value[k] = blocks.value[k].filter((it) => !moving.includes(it)); });
    blocks.value[g] = [...blocks.value[g], ...moving];
    syncGroups(); touch();
    selected.value = new Set();
    say('');
};
const moveSelectedEnd = (where) => {
    Object.keys(blocks.value).forEach((g) => {
        const arr = blocks.value[g];
        const sel = arr.filter((it) => selected.value.has(it.uid));
        if (!sel.length) return;
        const rest = arr.filter((it) => !selected.value.has(it.uid));
        blocks.value[g] = where === 'top' ? [...sel, ...rest] : [...rest, ...sel];
    });
    touch(); say('');
};
// Kopien direkt hinter dem Original (neue Kennung); danach sind die Kopien ausgewählt
const duplicateSelected = () => {
    const copies = new Set();
    Object.keys(blocks.value).forEach((g) => {
        const out = [];
        blocks.value[g].forEach((it) => { out.push(it); if (selected.value.has(it.uid)) { const c = duplicateItem(it); out.push(c); copies.add(c.uid); } });
        blocks.value[g] = out;
    });
    touch();
    selected.value = copies;
    say(copies.size === 1 ? '1 Kopie angelegt – sie ist jetzt ausgewählt.' : copies.size + ' Kopien angelegt – sie sind jetzt ausgewählt.');
};
// Löschen – nie die Bauchbinde, die gerade ON AIR ist
const deleteSelected = () => {
    const keepLive = props.liveUid && selected.value.has(props.liveUid);
    Object.keys(blocks.value).forEach((g) => { blocks.value[g] = blocks.value[g].filter((it) => !selected.value.has(it.uid) || it.uid === props.liveUid); });
    touch();
    selected.value = keepLive ? new Set([props.liveUid]) : new Set();
    say(keepLive ? 'Die Bauchbinde, die gerade ON AIR ist, wurde nicht gelöscht.' : '');
};

// Eine einzelne Bauchbinde löschen (nie die, die gerade ON AIR ist)
const deleteOne = (it) => {
    if (it.uid === props.liveUid) return;
    Object.keys(blocks.value).forEach((g) => { blocks.value[g] = blocks.value[g].filter((x) => x !== it); });
    touch();
    if (selected.value.has(it.uid)) { const n = new Set(selected.value); n.delete(it.uid); selected.value = n; }
    say('');
};
// Bearbeiten: dasselbe Fenster wie in der Liste. Was dort gespeichert wird, kommt über die Liste hier an (syncOutside)
const openEdit = (it) => {
    if (isNew(it)) return;
    const idx = props.items.findIndex((x) => x.uid === it.uid);
    if (idx < 0) return;
    try { window.require('electron').ipcRenderer.send('open-entry-editor', idx); } catch (e) { /* ohne Electron nichts */ }
};

// Ändert sich die Liste draußen (z. B. im Hauptfenster oder über Companion), übernimmt das Fenster das:
// neue Texte/Einstellungen, neue und gelöschte Bauchbinden. Was hier umsortiert oder umgruppiert wurde, bleibt.
const syncOutside = () => {
    const outside = new Map(props.items.map((o) => [o.uid, o]));
    const known = new Set(initialGroupOf.keys());
    const moveTo = [];
    Object.keys(blocks.value).forEach((g) => {
        blocks.value[g] = blocks.value[g].filter((it) => {
            const o = outside.get(it.uid);
            if (!o) return !known.has(it.uid);          // draußen gelöscht (Kopien von hier bleiben)
            const mine = groupOf(it), before = initialGroupOf.get(it.uid), theirs = groupOf(o);
            const fresh = cloneDeep(o);
            Object.keys(it).forEach((k) => { if (!(k in fresh)) delete it[k]; });
            Object.assign(it, fresh);
            if (theirs !== before && mine === before) { moveTo.push(it); return false; }   // Gruppe draußen geändert
            if (mine) it.group = mine; else delete it.group;
            return true;
        });
    });
    const place = (it) => {
        const g = groupOf(it);
        if (!(g in blocks.value)) { blocks.value[g] = []; const o = [...order.value]; const i = o.indexOf(''); if (i === o.length - 1) o.splice(i, 0, g); else o.push(g); order.value = o; }
        blocks.value[g].push(it);
    };
    moveTo.forEach(place);
    const inHere = new Set(flat.value.map((it) => it.uid));
    props.items.forEach((o) => { if (!inHere.has(o.uid) && !known.has(o.uid)) place(cloneDeep(o)); });   // draußen neu
    initialUids = props.items.map((o) => o.uid);
    initialGroupOf = new Map(props.items.map((o) => [o.uid, groupOf(o)]));
    touch();
};
watch(() => props.items, syncOutside, { deep: true });

// ---------- Gruppen anlegen, umbenennen, löschen ----------
const createGroup = (raw, withSelected) => {
    const g = String(raw || '').trim().slice(0, 80);
    if (!g) return;
    if (g in blocks.value && !withSelected) { say('Die Gruppe gibt es schon.'); return; }
    if (!(g in blocks.value)) {
        blocks.value[g] = [];
        // neue Gruppe vor "Ohne Gruppe", wenn das unten steht
        const o = [...order.value];
        const i = o.indexOf('');
        if (i === o.length - 1) o.splice(i, 0, g); else o.push(g);
        order.value = o;
    }
    if (withSelected) { menuNewGroup.value = ''; moveSelectedTo(g); }
    else { newGroupName.value = ''; touch(); say(''); }
};
const startRename = (g) => { if (!g) return; deleting.value = null; renaming.value = g; renameValue.value = g; nextTick(() => { const el = document.querySelector('.bb-sort-ginput'); if (el) { el.focus(); el.select(); } }); };
const doRename = (g) => {
    if (renaming.value !== g) return;
    const n = String(renameValue.value || '').trim().slice(0, 80);
    renaming.value = null;
    if (!n || n === g) return;
    if (n in blocks.value) { say('Die Gruppe „' + n + '“ gibt es schon.'); return; }
    const b = { ...blocks.value };
    b[n] = b[g]; delete b[g];
    blocks.value = b;
    order.value = order.value.map((k) => (k === g ? n : k));
    syncGroups(); say('');
};
const askDelete = (g) => {
    renaming.value = null;
    if (!(blocks.value[g] || []).length) { removeGroup(g); return; }   // leer: nichts geht verloren
    deleting.value = g;
};
const removeGroup = (g) => { const b = { ...blocks.value }; delete b[g]; blocks.value = b; order.value = order.value.filter((k) => k !== g); };
// mit Bauchbinden: die gerade ON AIR ist, bleibt (ohne Gruppe)
const deleteGroup = (g, withItems) => {
    deleting.value = null;
    const members = blocks.value[g] || [];
    const keep = withItems ? members.filter((it) => it.uid === props.liveUid) : members;
    blocks.value[''] = [...(blocks.value[''] || []), ...keep];
    removeGroup(g);
    syncGroups();
    if (withItems) {
        const gone = new Set(members.filter((it) => !keep.includes(it)).map((it) => it.uid));
        selected.value = new Set([...selected.value].filter((u) => !gone.has(u)));
    }
    say(withItems && keep.length ? 'Die Bauchbinde, die gerade ON AIR ist, wurde nicht gelöscht.' : '');
};

// ---------- Was hat sich geändert? ----------
const changed = computed(() => flat.value.map((it) => it.uid).join('|') !== initialUids.join('|')
    || flat.value.some((it) => initialGroupOf.get(it.uid) !== groupOf(it))
    || order.value.join('\u0001') !== initialOrder);
const summary = computed(() => {
    if (!changed.value) return [];
    const now = new Set(flat.value.map((it) => it.uid));
    const gone = initialUids.filter((u) => !now.has(u)).length;
    const copies = flat.value.filter((it) => isNew(it)).length;
    const moved = flat.value.filter((it) => initialGroupOf.has(it.uid) && initialGroupOf.get(it.uid) !== groupOf(it)).length;
    const parts = [];
    const commonNow = flat.value.filter((it) => initialGroupOf.has(it.uid)).map((it) => it.uid).join('|');
    const commonBefore = initialUids.filter((u) => now.has(u)).join('|');
    if (commonNow !== commonBefore) parts.push('Reihenfolge');
    if (moved) parts.push(moved === 1 ? '1 in andere Gruppe' : moved + ' in andere Gruppe');
    if (copies) parts.push(copies === 1 ? '1 Kopie' : copies + ' Kopien');
    if (gone) parts.push(gone === 1 ? '1 gelöscht' : gone + ' gelöscht');
    if (order.value.join('\u0001') !== initialOrder && !parts.length) parts.push('Gruppen');
    return parts;
});

const reset = () => {
    const s = build();
    blocks.value = s.b; order.value = s.o;
    selected.value = new Set(); search.value = ''; lastMoved.value = null; renaming.value = null; deleting.value = null; say('');
};
const apply = () => emit('apply', { list: flat.value, groups: order.value.filter(Boolean) });
// Schließen: bei Änderungen erst nachfragen
const close = () => {
    if (changed.value && !confirm('Die Änderungen in „Liste ordnen“ verwerfen?')) return;
    emit('close');
};
const onEsc = () => {
    if (menuOpen.value) { menuOpen.value = false; return; }
    if (deleting.value) { deleting.value = null; return; }
    close();
};

const closeMenu = () => { menuOpen.value = false; };
// Esc in der Suche: erst die Suche leeren, ist sie leer, schließt Esc das Fenster
const onSearchEsc = (e) => { if (search.value) { search.value = ''; e.stopPropagation(); } };
// Esc: erst Menü bzw. Rückfrage schließen, dann das Fenster (Eingabefelder mit eigenem Esc halten es selbst ab)
const onKey = (e) => { if (e.key === 'Escape' && !e.defaultPrevented) { e.preventDefault(); onEsc(); } };
onMounted(() => {
    window.addEventListener('click', closeMenu);
    window.addEventListener('keydown', onKey);
    nextTick(() => { const el = document.querySelector('.bb-sort-search'); if (el) el.focus(); });
});
onBeforeUnmount(() => { window.removeEventListener('click', closeMenu); window.removeEventListener('keydown', onKey); });
</script>
