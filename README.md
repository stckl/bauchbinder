# Bauchbinder Free

**Bauchbinder Free** blendet Bauchbinden (Lower Thirds) in Live-Streams und Veranstaltungen ein – als Browser-Quelle für OBS und vMix oder auf Schwarz für den Luma-Key am Hardware-Mischer. Kostenlos, für macOS und Windows.

![Icon](assets/icons/128x128.png)

## Was Bauchbinder Free kann

- **Fertige Designs:** Vorlage wählen, Logo dazu – ein Design für alle Bauchbinden.
- **Fertige Animationen** zum Ein- und Ausblenden.
- **Liste mit Gruppen:** Namen und Titel eintragen, sortieren, in Gruppen ordnen.
- **Direkt auf Sendung:** Klick auf eine Bauchbinde blendet sie ein, PANIC nimmt alles sofort weg.
- **Automatisch ausblenden** nach einer festen Zeit – für alle oder je Bauchbinde.
- **Testbild** zum Einrichten der Ausgänge.
- **Projekte** als Datei speichern und öffnen (`.bbr`, Doppelklick öffnet Bauchbinder Free); der letzte Stand bleibt beim Beenden erhalten.
- **Fernsteuerung** über Bitfocus Companion und eine HTTP-Schnittstelle, dazu globale Tastenkürzel.
- **Deutsch und Englisch.**

## Installation

Die neueste Version gibt es auf der [Releases-Seite](https://github.com/stckl/bauchbinder/releases).

- **macOS (Apple Silicon):** `.dmg` öffnen und Bauchbinder Free in den Programme-Ordner ziehen.
- **Windows:** `Bauchbinder Free Setup ….exe` installieren (meldet `.bbr`-Projektdateien an, Startmenü, Deinstallation) – oder die portable `.exe` ohne Installation starten (dann ohne Doppelklick auf Projektdateien).

## Ausgabe

Bauchbinder Free startet einen lokalen Webserver auf Port `5001`.

| Adresse | Wofür |
| :--- | :--- |
| `http://127.0.0.1:5001` | Browser-Quelle für OBS oder vMix, durchsichtiger Hintergrund. Größe 1920 × 1080. |
| `http://127.0.0.1:5001/luma` | Dieselbe Ausgabe auf Schwarz – im Browser im Vollbild auf dem Ausgang zum Mischer öffnen und dort per Luma-Key ausstanzen. |

Von einem anderen Rechner aus statt `127.0.0.1` die IP-Adresse des Bauchbinder-Rechners verwenden.

## Fernsteuerung

### Bitfocus Companion

Das Bauchbinder-Modul für [Bitfocus Companion](https://bitfocus.io/companion) (ab Version 4) gibt es als eigene Datei `bauchbinder-companion-….tgz` auf der [Releases-Seite](https://github.com/stckl/bauchbinder/releases) und im Ordner [`companion/`](companion/).

1. In Companion links „Modules“ wählen, „Import module package“ klicken und die `.tgz` laden.
2. Unter „Connections“ das Modul „Bauchbinder“ hinzufügen: IP-Adresse `127.0.0.1` (oder die des Bauchbinder-Rechners), Port `5001`.
3. Fertige Tasten gibt es unter „Presets“ → Bauchbinder.

Die Tasten zeigen Name und Zustand (ON AIR, blendet aus, Standzeit) und zeichnen sich selbst.

### HTTP-Schnittstelle

Basis-Adresse: `http://127.0.0.1:5001/v1/`

| Methode | Endpunkt | Beschreibung |
| :--- | :--- | :--- |
| `GET` | `list` | Alle Bauchbinden mit Nummer, Kennung, Name, Titel und Gruppe, dazu was ON AIR ist |
| `POST` | `show/X` | Bauchbinde Nummer X einblenden (ab 1) |
| `POST` | `hide` | Ausblenden |
| `POST` | `cut` | Alles sofort und ohne Animation wegnehmen |

### Tastenkürzel

| Kürzel (Windows / Mac) | Aktion |
| :--- | :--- |
| `Strg+Alt+1 … 9` / `Ctrl+Opt+1 … 9` | Bauchbinde mit dieser Nummer einblenden |
| `Strg+Alt+0` / `Ctrl+Opt+0` | Ausblenden |
| `Strg+Alt+Rücktaste` / `Ctrl+Opt+Rücktaste` | PANIC |

Die Kürzel funktionieren auch, wenn die App im Hintergrund läuft.

## Entwicklung

Voraussetzung: [Node.js](https://nodejs.org) 20 oder neuer.

```sh
git clone https://github.com/stckl/bauchbinder.git
cd bauchbinder
npm install
npm run dev:app      # Testversion starten
npm run pack-macarm  # macOS-Paket bauen
npm run pack-win     # Windows-Paket bauen
```

Technik: Electron, Vue 3, Vite, Socket.IO, anime.js.

## Lizenz

MIT – siehe [LICENSE](LICENSE). Mit ❤️ von Simon & Stocke.
