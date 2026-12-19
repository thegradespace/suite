# Logo parts

White parts of the Gradespace Suite logo, for the header (`crates/ui-egui/src/brand.rs`). The
launcher tints them with theme colours, so they are white. `scripts/gs-logo.py` writes them.

| File | What |
|---|---|
| `a.svg` | The Gradespace mark (ring and bar) alone, in a square view box. The name is upstream's. |
| `wordmark-a.svg` | The mark, in the wordmark's view box |
| `wordmark-letters.svg` | "Gradespace Suite" in Figtree Bold (`assets/fonts`, OFL), as outlines, in the wordmark's view box |

Drawn in one rectangle, the two wordmark files make the wordmark. Its width over height is
`icons::LOGO_ASPECT`.
