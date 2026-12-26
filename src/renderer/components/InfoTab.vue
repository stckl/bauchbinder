<template>
  <div class="bb-page">
    <div class="bb-list-head">
      <div class="bb-list-title">
        <h1 class="bb-h1">Info &amp; Anbindung</h1>
        <span class="bb-hint">Companion, Schnittstelle und Tastenkürzel</span>
      </div>
    </div>


    <section class="bb-card" aria-labelledby="bb-h-info-companion">
      <h2 id="bb-h-info-companion" class="bb-h2">Bitfocus Companion <span class="bb-sec-note">(ab Version 4)</span></h2>
      <p class="bb-text">Mit dem Bauchbinder-Modul steuerst du Bauchbinder aus Companion – über eine Bedienoberfläche mit Tasten oder die Web-Tasten von Companion. Das Modul holt die Namen direkt aus Bauchbinder und zeigt auf jeder Taste, ob die Bauchbinde ON AIR ist.</p>
      <ul class="bb-steps-list">
        <li><b>Installieren:</b> Das Modul gibt es als eigenen Download (Datei <span class="bb-mono">bauchbinder-companion-….tgz</span>). In Companion links „Modules“ wählen, „Import module package“ klicken und die Datei laden. Ist dieselbe Version schon installiert, sie dort vorher entfernen – Companion nimmt eine Version nicht zweimal an.</li>
        <li><b>Verbindung anlegen:</b> unter „Connections“ das Modul „Bauchbinder“ hinzufügen. Läuft Companion auf demselben Rechner: IP-Adresse <span class="bb-mono">127.0.0.1</span>, Port <span class="bb-mono">5001</span>. Auf einem anderen Rechner die IP-Adresse dieses Rechners eintragen. Bauchbinder muss laufen, sonst zeigen die Tasten „OFFLINE“. Unter „Sprache / Language“ wählst du Deutsch oder English für alle Texte und die Beschriftung der Tasten.</li>
        <li><b>Aktion „Bauchbinde“:</b> <i>Zuordnung:</i> „Feste Bauchbinde“ – die Taste bleibt bei der Person, auch wenn die Liste umsortiert oder der Name geändert wird – oder „Platz in der Liste“ – die Taste zeigt, wer gerade an dieser Stelle steht. <i>Beim Drücken:</i> nur rein oder rein/raus umschalten. Das Tastenbild („Aussehen: Bauchbinde“) richtet sich von selbst nach dieser Aktion – die Bauchbinde wird nur einmal gewählt.</li>
        <li><b>Steuer-Aktionen:</b> Ausblenden und PANIC (alles sofort weg).</li>
        <li><b>Fertige Tasten (Presets):</b> unter „Presets“ → Bauchbinder: Steuerung (Status, Anzahl, ON AIR, ON AIR Name, ON AIR Titel, Ausblenden, PANIC), „Program – feste Bauchbinde“ (je Person aus der Liste eine Taste, sie bleibt bei der Person) sowie „Program“ und „Program umschalten“ für Platz 1–64 (die Taste zeigt, wer gerade an diesem Platz steht). Bei mehr als 64 Bauchbinden in der Aktion „Platz in der Liste“ wählen und die Nummer eintippen.</li>
        <li><b>Farben auf den Tasten:</b> Das Modul zeichnet die Tasten selbst. Rot = ON AIR, gelb = blendet gerade aus bzw. Standzeit läuft gleich ab („Aus in N s“), orange = keine Verbindung („OFFLINE“) oder Bauchbinde fehlt, blaues Band = reine Anzeige, grau = Drücken hat gerade keine Wirkung. Program-Tasten tragen oben „PGM n“; „leer“ = an diesem Platz steht keine Bauchbinde.</li>
        <li><b>Variablen für eigene Tasten-Texte:</b> zum Beispiel Name und Titel dessen, was ON AIR ist, die Sekunden bis zum automatischen Ausblenden, die Anzahl der Bauchbinden sowie Name, Titel und Gruppe für Platz 1–64.</li>
      </ul>
    </section>

    <section class="bb-card" aria-labelledby="bb-h-info-http">
      <h2 id="bb-h-info-http" class="bb-h2">HTTP-Schnittstelle <span class="bb-sec-note">(für „Generic HTTP“ und andere Werkzeuge)</span></h2>
      <p class="bb-text">Jedes Werkzeug, das HTTP-Anfragen senden kann, kann Bauchbinder steuern – zum Beispiel das Companion-Modul „Generic HTTP“, eine Mediensteuerung oder ein eigenes Skript. Von einem anderen Rechner aus statt 127.0.0.1 die IP-Adresse dieses Rechners verwenden.</p>
      <div class="bb-key-row"><span class="bb-key">http://127.0.0.1:5001/v1/</span><span class="bb-text">Basis-Adresse</span></div>
      <div class="bb-key-row"><span class="bb-key">GET list</span><span class="bb-text">Liste aller Bauchbinden mit Nummer, fester Kennung (uid), Name, Titel und Gruppe, dazu was ON AIR ist und in wie vielen Sekunden automatisch ausgeblendet wird</span></div>
      <div class="bb-key-row"><span class="bb-key">POST show/X</span><span class="bb-text">Bauchbinde X auf Sendung bringen, z. B. „show/1“</span></div>
      <div class="bb-key-row"><span class="bb-key">POST hide</span><span class="bb-text">Ausblenden</span></div>
      <div class="bb-key-row"><span class="bb-key">POST cut</span><span class="bb-text">Alles sofort und ohne Animation vom Programm nehmen</span></div>
      <p class="bb-hint">X ist die Nummer in der Liste (ab 1). Wird die Liste umsortiert, ändern sich die Nummern.</p>
    </section>

    <section class="bb-card" aria-labelledby="bb-h-info-out">
      <h2 id="bb-h-info-out" class="bb-h2">Ausgabe an OBS, vMix und Mischer</h2>
      <p class="bb-text">Die Browser-Quelle für OBS und vMix, die Ausgabe auf Schwarz für den Luma-Key am Mischer und das Testbild findest du auf der Seite <b>Ausgabe</b>.</p>
    </section>

    <section class="bb-card" aria-labelledby="bb-h-info-keys">
      <h2 id="bb-h-info-keys" class="bb-h2">Tastenkürzel</h2>
      <div class="bb-key-row"><span class="bb-key">{{ hotkeyPrefix }}+1 … 9</span><span class="bb-text">Bauchbinde mit dieser Nummer einblenden</span></div>
      <div class="bb-key-row"><span class="bb-key">{{ hotkeyPrefix }}+0</span><span class="bb-text">Ausblenden</span></div>
      <div class="bb-key-row"><span class="bb-key">{{ hotkeyPrefix }}+Rücktaste</span><span class="bb-text">PANIC: alles sofort ohne Animation vom Programm nehmen</span></div>
      <div class="bb-key-row"><span class="bb-key">{{ undoKey }}</span><span class="bb-text">Auf der Seite „Bauchbinden“: letzte Änderung an der Liste rückgängig machen (wiederholen: {{ redoKey }})</span></div>
      <p class="bb-hint">Die Kürzel funktionieren auch, wenn die App im Hintergrund läuft.</p>
    </section>
  </div>
</template>

<script setup>
import { hotkeyPrefix } from '../text-utils.js';
const isMac = typeof navigator !== 'undefined' && /Mac/i.test(navigator.platform);
const undoKey = isMac ? 'Cmd+Z' : 'Strg+Z';
const redoKey = isMac ? 'Cmd+Umschalt+Z' : 'Strg+Y';


</script>

<style scoped>
.bb-module-btns { display: flex; flex-wrap: wrap; align-items: center; gap: 12px; margin-top: 4px; }
</style>
