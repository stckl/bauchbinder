<template>
  <div class="bb-page">
    <div class="bb-list-head">
      <div class="bb-list-title">
        <h1 class="bb-h1">Ausgabe</h1>
        <span class="bb-hint">Wohin die Bauchbinden gesendet werden</span>
      </div>
    </div>

    <!-- Testbild -->
    <section class="bb-card" aria-labelledby="bb-h-out-test">
      <div class="bb-card-head">
        <h2 id="bb-h-out-test" class="bb-h2">Testbild</h2>
        <span v-if="testPattern.pgm" class="bb-pill is-test"><span class="bb-pill-dot" aria-hidden="true"></span>TESTBILD AN</span>
      </div>
      <div class="bb-out-row">
        <div class="bb-out-text">
          <span class="bb-out-name">Testbild
            <span class="bb-pill bb-pill-inline" :class="{ 'is-test': testPattern.pgm }"><span class="bb-pill-dot" aria-hidden="true"></span>{{ testPattern.pgm ? 'AN' : 'AUS' }}</span>
          </span>
          <span class="bb-out-sub">Alle Ausgänge: Browser-Quelle und Luma-Key</span>
        </div>
        <button type="button" class="bb-btn bb-test-toggle" :class="{ 'is-on': testPattern.pgm }" :aria-pressed="testPattern.pgm" @click="setTestPattern('pgm', !testPattern.pgm)">
          {{ testPattern.pgm ? 'Testbild beenden' : 'Testbild zeigen' }}
        </button>
      </div>
      <ul class="bb-steps-list">
        <li><b>Wofür:</b> Am Mischer prüfen, ob alles richtig verkabelt ist.</li>
        <li><b>Was du siehst:</b> Jeder Ausgang zeigt groß seinen Namen, z. B. „BAUCHBINDER · BROWSER-QUELLE“.</li>
        <li><b>Zu sehen:</b> Farbbalken, Raster und die sicheren Bereiche.</li>
        <li><b>Nach einem Neustart</b> der App ist das Testbild aus.</li>
      </ul>
    </section>

    <!-- Browser-Quelle -->
    <section class="bb-card" aria-labelledby="bb-h-out-browser">
      <div class="bb-card-head">
        <h2 id="bb-h-out-browser" class="bb-h2">Browser-Quelle (OBS, vMix)</h2>
        <span class="bb-pill is-ok"><span class="bb-pill-dot" aria-hidden="true"></span>IMMER AKTIV</span>
      </div>
      <div class="bb-out-row">
        <div class="bb-out-text">
          <span class="bb-out-name">Ausgabe</span>
          <span class="bb-out-sub">Zeigt, was ON AIR ist.</span>
          <span class="bb-out-sub bb-mono bb-url">{{ outputUrl }}</span>
        </div>
        <button type="button" class="bb-btn" @click="copyUrl(outputUrl, 'pgm')">{{ copied === 'pgm' ? 'Kopiert' : 'Adresse kopieren' }}</button>
      </div>
      <ul class="bb-steps-list">
        <li><b>So geht’s:</b> Adresse kopieren und in OBS oder vMix als Browser-Quelle einfügen.</li>
        <li><b>Größe:</b> 1920 × 1080 einstellen – oder die Größe deines Bildes (16:9).</li>
        <li><b>Hintergrund:</b> durchsichtig – die Bauchbinde liegt direkt über deinem Bild.</li>
        <li><b>Anderer Rechner:</b> statt <span class="bb-mono">127.0.0.1</span> die Adresse dieses Rechners im Netzwerk nehmen<template v-if="lanIps.length">: <span class="bb-mono">{{ lanIps.join(' oder ') }}</span></template>.</li>
      </ul>
    </section>

    <!-- Luma-Key -->
    <section class="bb-card" aria-labelledby="bb-h-out-luma">
      <div class="bb-card-head">
        <h2 id="bb-h-out-luma" class="bb-h2">Luma-Key (Hardware-Mischer)</h2>
        <span class="bb-pill is-ok"><span class="bb-pill-dot" aria-hidden="true"></span>IMMER AKTIV</span>
      </div>
      <div class="bb-out-row">
        <div class="bb-out-text">
          <span class="bb-out-name">Ausgabe auf Schwarz</span>
          <span class="bb-out-sub">Die Bauchbinde auf schwarzem Hintergrund – der Mischer stanzt das Schwarz per Luma-Key aus.</span>
          <span class="bb-out-sub bb-mono bb-url">{{ lumaUrl }}</span>
        </div>
        <button type="button" class="bb-btn" @click="copyUrl(lumaUrl, 'luma')">{{ copied === 'luma' ? 'Kopiert' : 'Adresse kopieren' }}</button>
      </div>
      <ul class="bb-steps-list">
        <li><b>So geht’s:</b> Adresse in einem Browser im Vollbild öffnen (z. B. mit <span class="bb-mono">F11</span>) – auf dem Bildschirm-Ausgang, der zum Mischer geht. Oder in vMix/OBS als Quelle verwenden und von dort ausgeben.</li>
        <li><b>Am Mischer:</b> diesen Eingang als Luma-Key (Upstream-Key) einrichten, Clip/Gain so einstellen, dass das Schwarz verschwindet.</li>
        <li><b>Gestaltung:</b> helle Bauchbinden mit kräftigem Kontrast funktionieren am besten. Sehr dunkle Flächen werden beim Luma-Key mit ausgestanzt.</li>
        <li><b>Anderer Rechner:</b> statt <span class="bb-mono">127.0.0.1</span> die Adresse dieses Rechners im Netzwerk nehmen<template v-if="lanIps.length">: <span class="bb-mono">{{ lanIps.join(' oder ') }}</span></template>.</li>
      </ul>
    </section>
  </div>
</template>

<script setup>
import { ref, onUnmounted } from 'vue';
import { copyText } from '../text-utils.js';
import { testPattern, setTestPattern } from '../test-pattern.js';
import { lanIps as lanIpsOf } from '../network-info.js';

const isElectron = typeof window !== 'undefined' && window.process && window.process.versions?.electron;

// Adresse der Browser-Quelle
const outputUrl = 'http://127.0.0.1:5001';
// Luma-Key: dieselbe Ausgabe auf schwarzem Hintergrund
const lumaUrl = outputUrl + '/luma';
// Adresse(n) dieses Rechners im Netzwerk, für einen zweiten Rechner
const lanIps = lanIpsOf();
const copied = ref('');
let copiedTimer = null;
const copyUrl = (url, which) => {
    copyText(url);
    copied.value = which;
    clearTimeout(copiedTimer);
    copiedTimer = setTimeout(() => { copied.value = ''; }, 1500);
};

onUnmounted(() => {
  clearTimeout(copiedTimer);
});
</script>
