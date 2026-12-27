# Bauchbinder Free

**Bauchbinder Free** blendet Bauchbinden (Lower Thirds) in Live-Streams und Veranstaltungen ein – als Browser-Quelle für OBS und vMix, als Vollbild-Ausgang auf einem Monitor oder auf einer Hintergrundfarbe für den Luma-Key am Hardware-Mischer. Kostenlos, für macOS, Windows und Linux.

![Icon](assets/Bauchbinder_icon.png)

## Was Bauchbinder Free kann

- **Fertige Designs:** Vorlage wählen, Logo dazu, Primär- und Sekundärfarbe – ein Design für alle Bauchbinden.
- **Fertige Animationen** zum Ein- und Ausblenden.
- **Liste mit Gruppen:** Namen und Titel eintragen, sortieren, in Gruppen ordnen.
- **Direkt auf Sendung:** Klick auf eine Bauchbinde blendet sie ein, PANIC nimmt alles sofort weg.
- **Automatisch ausblenden** nach einer festen Zeit – für alle oder je Bauchbinde.
- **Monitor-Ausgänge** im Vollbild, Grafik auf einer frei wählbaren Hintergrundfarbe (Luma-Key).
- **Testbild** zum Einrichten der Ausgänge.
- **Projekte** als Datei speichern und öffnen (`.bbr`); der letzte Stand bleibt beim Beenden erhalten.
- **Fernsteuerung** über Bitfocus Companion und eine HTTP-Schnittstelle, dazu globale Tastenkürzel.
- **Deutsch und Englisch.**

## Installation

Die neueste Version gibt es auf der [Releases-Seite](https://github.com/stckl/bauchbinder/releases): je Plattform ein ZIP (`Bauchbinder-Free-macos-arm64.zip`, `…-windows-x64.zip`, `…-linux-x64.zip`). Entpacken und `bauchbinder-free` starten. Der Ordner enthält das Programm, die Ausgabeseite (`web/`) und den HTML-Renderer (`cef/`) – zusammen lassen.

Ältere Versionen (Electron, bis 5.2.7) liegen weiter auf der Releases-Seite und in der Git-Geschichte.

## Ausgabe

Bauchbinder Free startet einen lokalen Webserver auf Port `5001`.

| Adresse | Wofür |
| :--- | :--- |
| `http://127.0.0.1:5001` | Browser-Quelle für OBS oder vMix, durchsichtiger Hintergrund. Größe 1920 × 1080. |
| `http://127.0.0.1:5001/luma` | Dieselbe Ausgabe auf einer Hintergrundfarbe (Standard Schwarz, `?bg=RRGGBB` wählt sie) für den Luma-Key. |

Von einem anderen Rechner aus statt `127.0.0.1` die IP-Adresse des Bauchbinder-Rechners verwenden. Monitor-Ausgänge werden im Programm unter „Ausgabe“ eingerichtet.

## Fernsteuerung

### Bitfocus Companion

Das Bauchbinder-Modul für [Bitfocus Companion](https://bitfocus.io/companion) (ab Version 4) gibt es als eigene Datei `bauchbinder-companion-….tgz` auf der [Releases-Seite](https://github.com/stckl/bauchbinder/releases) und im Ordner [`companion/`](companion/).

1. In Companion links „Modules“ wählen, „Import module package“ klicken und die `.tgz` laden.
2. Unter „Connections“ das Modul „Bauchbinder“ hinzufügen: IP-Adresse `127.0.0.1` (oder die des Bauchbinder-Rechners), Port `5001`.
3. Fertige Tasten gibt es unter „Presets“ → Bauchbinder.

### HTTP-Schnittstelle

Basis-Adresse: `http://127.0.0.1:5001/v1/`

| Methode | Endpunkt | Beschreibung |
| :--- | :--- | :--- |
| `GET` | `list` | Alle Bauchbinden mit Nummer, Kennung, Name, Titel und Gruppe, dazu was ON AIR ist |
| `POST` | `show/X` | Bauchbinde Nummer X einblenden (ab 1) |
| `POST` | `hide` | Ausblenden |
| `POST` | `cut` | Alles sofort und ohne Animation wegnehmen |

### Tastenkürzel

| Kürzel (Windows, Linux / Mac) | Aktion |
| :--- | :--- |
| `Strg+Alt+1 … 9` / `Ctrl+Opt+1 … 9` | Bauchbinde mit dieser Nummer einblenden |
| `Strg+Alt+0` / `Ctrl+Opt+0` | Ausblenden |
| `Strg+Alt+Rücktaste` / `Ctrl+Opt+Rücktaste` | PANIC |

Die Kürzel funktionieren auch, wenn das Programm im Hintergrund läuft.

## Entwicklung

Voraussetzung: [Rust](https://rustup.rs) (stable). Node.js wird nicht gebraucht – die Ausgabeseite (`bauchbinde_h5.html`, `src/renderer/`, `public/`) läuft ohne Build-Schritt.

```sh
git clone https://github.com/stckl/bauchbinder.git
cd bauchbinder/rust
cargo run
```

Die Bauchbinden zeichnet ein HTML-Renderer (CEF) aus der Crate `kuh-output` im [kuhplay-Repo](https://github.com/stckl/kuhplay). Ihn einmal bauen und den Pfad angeben:

```sh
git clone https://github.com/stckl/kuhplay ../kuhplay   # neben diesem Repo
cd ../kuhplay && cargo build --release --features cef --bin kuhplay-cef --bin kuhplay-cef-bundle && target/release/kuhplay-cef-bundle
```

Liegt kuhplay neben diesem Repo, findet `cargo run` den Renderer selbst; sonst `BB_CEF_BIN` auf das Programm `kuhplay-cef` setzen.

Technik: Rust, egui, axum, Socket.IO, CEF, anime.js.

## Lizenz

MIT – siehe [LICENSE](LICENSE). Mit ❤️ von Simon & Stocke.
