# Icon Generator

A desktop app for making icons. Generate themed icons, fine-tune them in an editor or paint them pixel by pixel, then save them as **PNG** or **ICO** files.

![Icon Generator](shots/now.png)

## Features

- **Icon themes**: Animals, Devices, Transportation, Abstract, Art, 8-Bit, and Google's **Material Icons**. The built-in themes have 10 original drawings each. The Material Icons theme has all 2,276 icons, in five styles.
- **Generator**: makes 12 icons at a time from one theme, or from all of them ("Mixed"). **Surprise me** opens one random icon.
- **Editor**
  - *Symbol*: pick a drawing, use full colour or one colour, choose from colour sets or shuffle the colours, and change the size, rotation, position or mirroring.
  - *Background*: shapes are None (transparent), Square, Rounded, Squircle, Circle, Hexagon, Shield, Badge and Diamond. Fills are solid, gradient or glow. You can also add a border and a glossy highlight.
  - *Effects*: drop shadow, long shadow, outline, and an "8-bit look" that turns any icon into chunky pixels.
  - *Pixels*: paint on top of the icon with pencil, eraser, cut-hole (transparency), fill and colour-picker tools. Grids go from 16×16 to 64×64, with a mirror mode. "Turn icon into pixels" makes the whole icon editable pixel by pixel.
  - Drag the symbol on the canvas to move it, and scroll to resize it.
  - Undo and redo (Ctrl+Z, Ctrl+Y or Ctrl+Shift+Z).
  - Live previews at 16, 24, 32, 48, 64 and 128 px.
- **Export**
  - **PNG** at 16, 24, 32, 48, 64, 128, 256, 512 or 1024 px, or every size at once into a folder.
  - **ICO** containing any of 16, 24, 32, 48, 64, 128 and 256 px. Sizes below 256 are stored as 32-bit images with transparency, and 256 px is stored as PNG, as Windows expects.

## Material Icons

Pick the **Material Icons** theme, either in the generator or in the Theme menu on the Symbol tab. Then:

1. Choose a style: **Filled**, **Outlined**, **Rounded**, **Sharp** or **Two tone**.
2. Search by name or keyword (for example "cart", "mail" or "settings"), or narrow the list by category.
3. Click an icon to use it. Icons are listed most-used first.

Two tone icons have a separate **Tone** colour in full-colour style. In one-colour style the tone becomes see-through, the way Google draws it.

The icons come from Google's official icon fonts, which ship inside the app. No internet connection is needed.

## Build and run

You need [Rust](https://rustup.rs) (stable).

```sh
cargo build --release
cargo run --release
```

The program is `target/release/icongen` (`icongen.exe` on Windows).

### Command-line options

| Option | What it does |
| --- | --- |
| `--screenshot <file.png>` | Starts in the background without taking focus, draws about 120 frames, saves a picture of the window and exits. Used by automated checks. |
| `--tab <name>` | Opens on a tab: `background`, `effects`, `pixels` or `material`. |
| `--sheet <file.png>` | Saves a contact sheet of the drawings in every theme and style, then exits. |
| `--samples <folder>` | Writes a sample PNG and ICO, then exits. |
| `--font-info <file.txt>` | Writes details about the bundled Material Icons fonts, then exits. |
| `--import-icon-meta <icons.json> <out.tsv>` | Rebuilds `assets/material-icons/meta.tsv` (names, categories, search tags, popularity) from Google's icon list at `https://fonts.google.com/metadata/icons`. |

## Project layout

| Path | Contents |
| --- | --- |
| `src/main.rs` | Start-up, window settings and command-line options |
| `src/app.rs` | The window: generator, canvas, editor tabs, export |
| `src/model.rs` | What describes an icon (theme, colours, shapes, effects, painted pixels) |
| `src/motifs.rs` | The built-in drawings for each theme |
| `src/material.rs` | Material Icons: catalogue, search and glyph drawing |
| `src/render.rs` | Turns an icon description into pixels (backgrounds, shadows, outlines, pixelation) |
| `src/gen.rs` | Random generation and colour sets |
| `src/export.rs` | PNG and ICO writing |
| `assets/material-icons/` | Google's Material Icons fonts, code points, metadata and licence |

## Credits and licences

- **Material Icons** © Google, licensed under the [Apache License 2.0](assets/material-icons/LICENSE). Source: <https://github.com/google/material-design-icons>.
- The drawings in the Animals, Devices, Transportation, Abstract, Art and 8-Bit themes are original to this app.
- Built with [egui/eframe](https://github.com/emilk/egui), [tiny-skia](https://github.com/RazrFalcon/tiny-skia), [ttf-parser](https://github.com/harfbuzz/ttf-parser), [png](https://github.com/image-rs/image-png) and [rfd](https://github.com/PolyMeilie/rfd).
