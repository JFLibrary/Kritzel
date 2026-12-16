# Kritzel

Kritzel is a drawing and image-editing app in the spirit of classic desktop drawing
programs, written in Rust with [JFLib](https://github.com/JFLibrary/JFLib) (the crate
[`jflib`](https://crates.io/crates/jflib)). It has brushes, shapes, text, selections and layers
in a compact desktop interface, on Windows, Linux and in the browser. Until
December 2026 it lived in the JFLib repository (`apps/Kritzel`).

Use it for sketches, annotations, cropping, resizing, and simple image edits. For
more image formats, layered PDN documents, effects, and plugins, see
[JFPainter](https://github.com/JFLibrary/JFPainter).

![Kritzel with the WinUI style, drawing toolbar, color palette, and a canvas containing text and shapes](docs/images/kritzel-winui.png)

*Kritzel with the WinUI style and light theme, here with its German labels. The app follows the
user's language: German or English (`locales/ui.tsv`).*

## Features

- **Drawing tools:** pencil, eraser, flood fill, color picker, and nine brush
  variants, including calligraphy, airbrush, oil, crayon, marker, and watercolor.
- **Shapes and text:** 23 built-in shapes, including lines, curves, arrows, stars,
  and callouts; outline/fill controls and formatted text.
- **Colors:** primary and secondary colors, palette swatches, custom colors,
  brush size, and opacity controls.
- **Selections:** rectangular and free-form selections; move, resize, rotate,
  flip, cut, copy, paste, and crop selected content.
- **Layers:** up to 16 layers with thumbnails, visibility and opacity controls,
  duplication, reordering, and merging.
- **Image operations:** resize the image or canvas, rotate, flip, crop, and skew;
  undo and redo; zoom, pan, and fit the canvas to the window. On Windows a pan comes from
  GPU textures, byte for byte what the CPU draws
  ([JFLib's GPU.md](https://github.com/JFLibrary/JFLib/blob/main/docs/GPU.md)).
- **Appearance:** the shared JFLib styles, light/dark themes, and UI scaling.

## Supported file formats

| Format | Extensions | Open | Save | Notes |
| --- | --- | :---: | :---: | --- |
| PNG | `.png` | Yes | Yes | Lossless; suitable for drawings and transparent images. |
| JPEG | `.jpg`, `.jpeg`, `.jpe`, `.jfif` | Yes | Yes | Lossy; no alpha channel. |
| BMP | `.bmp`, `.dib` | Yes | Yes | Windows bitmap images. |
| GIF | `.gif` | Yes | Yes | Indexed color; opens the first frame of animated GIFs and saves a single image. |

**Saving flattens the document.** Layers remain editable during the session, but
the saved file contains their composited result. Reopening it creates a document
with one image layer. There is currently no layer-preserving Kritzel project format.
Text and shapes also become raster pixels when committed.

The canvas uses 8-bit color channels, and Kritzel has no animation editor. More formats such as
TIFF, WebP, AVIF, HEIC, JPEG XL, PDN, and PSD are available in
[JFPainter](https://github.com/JFLibrary/JFPainter#supported-file-formats).

## Build and run

You need Rust through rustup (1.98 or later). JFLib comes from crates.io as the one dependency
`jflib`.

```sh
cargo run                                        # build and start
cargo run -- --open "C:\Pictures\example.png"    # with an image
cargo run -- --theme dark --scale 150            # theme and scale are chosen at launch
cargo build --release                            # target/release/
```

It is the same on Windows and Linux. Running the app on Linux requires a Wayland or X11 session.

The style is chosen when building: the environment variable `JFLIB_STYLE` (`winui`, `classic`,
`kde`, `macos`; without it `winui`).

![Kritzel with the Classic style, gray toolbars, a blue title bar, and the same sample drawing](docs/images/kritzel-classic.png)

*The same app with JFLib's Classic style.*

### Browser and packages

The tool `cargo jflib` does what Cargo does not do itself (`cargo install cargo-jflib`):

```sh
rustup target add wasm32-unknown-unknown
rustup component add rust-src
cargo jflib web --serve                          # http://127.0.0.1:8766/

cargo jflib package                              # a setup for Windows and a .deb
cargo jflib package --formats all                # also MSIX, AppImage, RPM, Flatpak
```

The packages land in `target/jflib-package/`, with every style of `PACKAGE` to choose from at
installation. Dedicated native Android, macOS, and iOS versions are not currently provided.

### Tests

```sh
cargo jflib test             # every tests/*.uis
python tools/linux_test.py   # on Windows: the same scripts on the Linux program, through WSL
python tests/agent.py        # an agent drives the app (JSON-RPC and MCP)
```

## Current limits

- **Layer-preserving files:** the app has an editable layer stack, but PNG, JPEG,
  BMP, and GIF exports are flattened. A dedicated project format is not implemented.
- **More file formats:** Open and Save know only the four formats above; wider format support is
  available in JFPainter.
- **Plugins:** Kritzel has no plugin host.

## License

Kritzel is released under the MIT License; see [license.txt](license.txt).

## Related

- [JFLib, the library](https://github.com/JFLibrary/JFLib)
- [JFPainter, the larger image editor](https://github.com/JFLibrary/JFPainter)
- [Packaging with `cargo jflib package`](https://github.com/JFLibrary/JFLib/blob/main/lib/cargo_jflib/README.md)
