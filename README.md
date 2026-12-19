# Gradespace Suite

Gradespace Suite opens the Gradespace apps from one window:

| App | What it is for |
|---|---|
| Gradespace Write | Documents, in your own handwriting if you like |
| Gradespace Sheets | Spreadsheets and charts |
| Gradespace Slides | Presentations |
| Gradespace PDF | Read, sign and organise PDFs |

It runs on macOS, Windows and Linux and is made by [Gradespace Ltd](https://thegradespace.com).

## Status

Version 0.1, in development. What works and what doesn't yet:

- The app list is built in and signed (`crates/core/assets/catalog/`), so it works offline.
- The Suite makes no network requests of its own. Checking for new versions, installing and
  updating apps, updating the Suite itself, announcements, download counts, screenshots and the
  font store are all off, each behind one switch in `crates/core/src/gradespace.rs`. Where a
  feature is off, the interface says so.
- Upstream's Fonts and Extensions pages, its agent (MCP) and AI connection settings, its
  Developer Build channel and its community links are hidden (`crates/ui-egui/src/surfaces.rs`).
- A home page and drop-to-convert are planned and not built yet.

Questions: [support@thegradespace.com](mailto:support@thegradespace.com).

## Build from source

You need stable Rust 1.95 or newer. On Linux, install the windowing headers first
(Debian/Ubuntu: `sudo apt install libxkbcommon-dev libwayland-dev libx11-dev libxrandr-dev libxi-dev libgl1-mesa-dev`).

```sh
cargo run --release -p artcraft-launcher   # the desktop app
cargo xtask ci                             # fmt, clippy, tests and the wasm check
scripts/gs-brand-check.sh                  # no upstream name, logo, address or chat left
```

The build uses no network once dependencies are fetched. Crate and binary names
(`artcraft-launcher-*`) are still upstream's, to keep merges simple.

### Gradespace scripts

| Script | What it does |
|---|---|
| `scripts/gs-sign-catalog.sh` | Signs the built-in catalog after an edit. The private key stays outside the repository, in `~/.config/gradespace/`. |
| `scripts/gs-brand-check.sh` | Checks that people see Gradespace's names, logo and addresses, not upstream's. Exit 0 means clean. |
| `scripts/gs-brand-strings.py` | Lists strings that would show an upstream name without passing through the renaming in `crates/ui-egui/src/names.rs`. |
| `scripts/gs-logo.py`, `scripts/gs-icons.py` | Draw the logo and app icon, and render every icon file from them. |

The developer documentation in `docs/` is upstream's and still describes ArtCraft Launcher in places.

## Origin

Forked from [storytold/craft-launcher](https://github.com/storytold/craft-launcher) v0.21.0
(ArtCraft Launcher, by the ArtCraft Team). Gradespace Suite keeps upstream's code and licences and
replaces its names, logo, catalog, colours and network services with Gradespace's.

## Licence

MIT OR Apache-2.0, at your option: [`LICENSE-MIT`](LICENSE-MIT), [`LICENSE-APACHE`](LICENSE-APACHE).
Copyright (c) 2026 ArtCraft Team and the ArtCraft Launcher contributors; Gradespace changes
copyright (c) 2026 Gradespace Ltd. Bundled third-party material and its licences are listed in
[`NOTICE`](NOTICE) and [`ATTRIBUTION.md`](ATTRIBUTION.md).
