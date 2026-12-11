# Herz-Wallpaper-Studio

Ein kleines Tool, um eigene Fotos in eine 27-Felder-Herzcollage (12 große Querformat-Felder, 15 kleine Quadrate) für Desktop- (16:9) und Smartphone-Hintergründe (9:16) umzuwandeln.

* **Browser-Version:** [Direkt im Browser starten](https://ridsnake.github.io/Herz-Collage/)
* **Windows-App (Rust):** Fertige `.exe` unter [Releases](https://github.com/Ridsnake/Herz-Collage/releases) herunterladen (keine Installation nötig)

---

## Funktionen

* **27-Felder-Layout:** Automatische Verteilung von Querformaten in die großen Felder; offene Kacheln lassen sich bei weniger als 27 Fotos per Klick auffüllen.
* **Feinanpassung:** Bildausschnitte direkt per Maus verschieben, per Mausrad zoomen und Felder gegeneinander tauschen.
* **Hintergrund & Look:** Einfarbig, radialer Farbverlauf, dezentes Punktmuster oder eigenes Hintergrundbild. Rahmenstärke und Drop Shadow sind frei einstellbar.
* **Format & Vorschau:** Export als PNG (verlustfrei) oder JPG (95 %) in Full HD, WQHD und 4K (16:9 sowie 9:16). Optionale Vorschau-Hilfslinien für die Windows-Taskleiste bzw. den Smartphone-Sperrbildschirm.
* **Skalierbare Oberfläche (Desktop-App):** UI-Zoom von 80 % bis 150 %.

## Datenschutz

Beide Versionen arbeiten vollständig lokal auf dem eigenen Gerät. Es werden keine Fotos hochgeladen, gespeichert oder getrackt.

## Technik

* **Web:** Single-File-App (`index.html`) in HTML5, CSS3 und Vanilla JS.
* **Desktop:** Native Windows-Anwendung in Rust (`eframe`/`egui`, `image`, `rfd`).

## Lizenz

Veröffentlicht unter der **GNU-Lizenz** – siehe [LICENSE](LICENSE).
```[cite: 17]

Sobald du dein finales Release erstellt hast, kannst du unter den Download-Link einfach noch deinen VirusTotal-Link und die SHA-256-Prüfsumme setzen.
