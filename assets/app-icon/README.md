# Gradespace Suite app icon

The app icon is the Gradespace ring on Gradespace blue, with Write, Sheets, Slides and PDF as four
small tiles inside it. `artcraft-launcher.svg` is the source (file names keep upstream's, because
build scripts and packaging look for them); `scripts/gs-logo.py` writes it and `scripts/gs-icons.py`
renders everything else. The outputs are committed, so builds need neither script.

## Files

- `artcraft-launcher.svg`: the source; also the hicolor scalable icon.
- `artcraft-launcher-1024.png`: 1024 px render.
- `artcraft-launcher.icns`: macOS bundle icon, on Apple's icon grid.
- `artcraft-launcher.ico`: Windows icon, 16–256 px, embedded in the `.exe`.
- `hicolor/<size>/apps/com.gradespace.suite.png` (16–512) and
  `hicolor/scalable/apps/com.gradespace.suite.svg`: Linux icon theme.
- The tray / menu-bar icon is the Gradespace mark alone, in `assets/brand/`.

Copyright (c) 2026 Gradespace Ltd. The Gradespace name and marks are Gradespace Ltd's.
