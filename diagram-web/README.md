# diagram-web — Diagram Arsitektur medisarva-v2

Versi web lokal dari diagram `../DIAGRAM.md`, meniru GitDiagram:
kanvas interaktif (zoom/pan), klik modul → panel detail proses & tabel,
pencarian, tampilan Dependensi/Alur Klinis, tab Mermaid (salin/unduh `.mmd`).

## Pakai

Buka langsung `index.html` di browser, atau sajikan lokal:

```
npx serve .        # atau server statis apa pun
```

## Data

`data.js` digenerate dari `../src/modul.rs` (17 modul, 128 proses, 269 tabel).
Setelah peta modul berubah:

```
node build-data.mjs
```

Teknologi: HTML/CSS/JS vanilla satu folder — tanpa build, tanpa dependensi.
