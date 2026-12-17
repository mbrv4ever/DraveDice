# DraveDice

Dobbelstenen voor D&D en andere tafelspellen. Lokaal en offline, met grote, goed leesbare cijfers. Onderdeel van de Dravenlock-reeks.

![DraveDice](snelgids/hoofd.png)

*Categorie: Games · versie 1.0 · nu in Rust: 0,7 MB in plaats van 306 MB*

## 🎬 Uitlegvideo

[![Uitlegvideo DraveDice](https://dravenlock.nl/video/DraveDice.jpg)](https://dravenlock.nl/video/DraveDice.mp4)

[▶ Bekijk de uitlegvideo](https://dravenlock.nl/video/DraveDice.mp4) (Nederlands)

## ⬇️ Downloaden (Windows, niets installeren)

### [👉 Download DraveDice 1.0](https://github.com/mbrv4ever/DraveDice/releases/latest)

1. Download het **.zip**-bestand en pak het uit (rechtsklik → **Alles uitpakken...**).
2. Laat **DraveDice.exe** en **WebView2Loader.dll** samen in de map staan.
3. Dubbelklik op **DraveDice.exe**.

> Zie je een blauw scherm "Windows heeft uw pc beschermd"? Klik op **Meer informatie** → **Toch uitvoeren**.

## Wat kan het?

- d4, d6, d8, d10, d12, d20 en d100 met één klik (of de toetsen 1 tot 7).
- Modifier, en voordeel/nadeel voor de d20.
- Eigen worp in notatie: `2d6+3`, `1d20-1`, `1d8+1d4+2`.
- KRITIEK (natuurlijke 20) en misser (natuurlijke 1).
- Geschiedenis van de laatste 20 worpen, ook na afsluiten.
- Hoog contrast, grotere tekst, Nederlands en Engels. Draagbaar.

Snelgids: [Nederlands](DraveDice-Snelgids.pdf) · [English](DraveDice-QuickGuide.pdf)

## Vanaf de broncode

Rust (stable), met WebView2 (via `wry`/`tao`). Het scherm staat in `src/dice.html`. Bouwen: `cargo build --release --target x86_64-pc-windows-gnu` en zet `WebView2Loader.dll` (uit `webview2-com-sys`) naast de exe.

## Licentie

Vrije software onder de **GNU GPL v3.0** (zie [LICENSE](LICENSE)). Gemaakt door **Dravenlock** (Roger & Claudio). Donaties welkom, nooit verplicht.
