<div align="center">

   <h1>Herzcollage-Wallpaper-Studio</h1>

  <!-- Status-Badges -->
  <p>
    <a href="https://github.com/ridsnake/Herz-Collage/releases/latest">
      <img src="https://img.shields.io/github/v/release/ridsnake/Herz-Collage?color=e05d44" alt="Release" />
    </a>
        <img src="https://img.shields.io/github/downloads/ridsnake/Herz-Collage/total?color=4c1" alt="Downloads"/>
  </p>

  <!-- Download-Buttons -->
  <p>
    <a href="https://github.com/ridsnake/Herz-Collage/releases/latest">
      <img src="https://img.shields.io/badge/Download%20for-Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white" alt="Download for Windows" />
   </p>
</div>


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

## Datenschutz & Sicherheit

Beide Versionen arbeiten vollständig lokal auf dem eigenen Gerät. Es werden keine Fotos hochgeladen, gespeichert oder getrackt.

* **VirusTotal-Scan:** [Analyse der Windows-App ansehen](https://www.virustotal.com/gui/file/ef60bffce305a8378168206a057ff90fdf2916f12469b571c614f2d3e458320b?nocache=1)
* **SHA-256:** `ef60bffce305a8378168206a057ff90fdf2916f12469b571c614f2d3e458320b`

*Hinweis zu Windows SmartScreen:* Da die `.exe` nicht kostenpflichtig signiert ist, kann Windows beim ersten Start eine Warnung anzeigen (*Weitere Informationen → Trotzdem ausführen*). Der komplette Quellcode ist im Repository einsehbar.

## Technik

* **Web:** Single-File-App (`index.html`) in HTML5, CSS3 und Vanilla JS.
* **Desktop:** Native Windows-Anwendung in Rust (`eframe`/`egui`, `image`, `rfd`).

## Lizenz

Veröffentlicht unter der **GNU-Lizenz** – siehe [LICENSE](LICENSE).
```[cite: 12]
