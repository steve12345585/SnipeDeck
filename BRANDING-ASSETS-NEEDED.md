# Branding assets still needed for SnipeDeck

Generated during the DeckCraft → SnipeDeck rebrand. The functional icon set is in place
(`SNIPEdeck-icon.png` / `SNIPEdeck-WORD.png` masters); these items carry upstream-derived art or
missing derivation steps:

- `assets/app-icon/snipedeck-mark.svg`, `assets/app-icon/hicolor/scalable/apps/com.snipebrowser.snipedeck.svg`,
  `docs/brand/snipe-*.svg` — SVG wrappers embedding the PNG masters. Replace with true vector
  traces when they exist (the backstage/About dialogs embed `snipedeck-mark.svg` directly).
- `assets/app-icon/snipedeck-nightly*.{png,ico,icns}` — same art as stable; upstream's recoloured
  Nightly derivation (`#f26b1d` → `#a6420c` etc., see `nightly-provenance.json`) is not reproducible
  from the raster masters. Re-render when nightly art exists and refresh `nightly-provenance.json`.
- `packaging/macos/dmg/background.svg` + `background.tiff` — embeds the old app icon; re-render via
  `packaging/macos/dmg/generate.py` against `snipedeck-1024.png`.
- `assets/app-icon/icon-source.snipedeck` — upstream DeckCraft source document for the old icon;
  kept for provenance, not used to generate current art.
- `docs/images/` — screenshots still show DeckCraft UI; retake from a SnipeDeck build.
- `docs/brand/` — the 8 upstream `artcraft-*` files were removed; `snipe-*` files are wrappers over
  raster masters pending vector originals.
