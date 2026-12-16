# Changelog

All notable changes to Kritzel are recorded here. The format follows
[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html). `python tools/release/release.py
prepare X.Y.Z` turns `[Unreleased]` into a release and raises the version in `PACKAGE`,
`Cargo.toml` and `Cargo.lock`; [docs/RELEASE.md](docs/RELEASE.md) describes the whole release.

## [Unreleased]

## [0.1.0] - 2026-12-17

The first release of Kritzel, a small drawing app written in Rust with
[JFLib](https://jflib.org) 0.2.2. Until December 2026 it lived in the JFLib repository
(`apps/Kritzel`), where it had no releases.

Not in this release: the browser version (`cargo jflib web`) and a signed Windows setup.

### Added

- Drawing: pencil, eraser, bucket, color picker and nine brushes (round, two for calligraphy,
  airbrush, oil, crayon, marker, pencil and watercolor), with size and opacity.
- 23 shapes with outline and fill, editable until they are committed, and formatted text.
- Transparency with every tool: a transparent color that erases, see-through colors, new images
  without a background, and pasting that replaces what is underneath.
- Rectangular and free-form selections: move, resize, rotate, flip, cut, copy, paste, crop.
- Up to 16 layers with thumbnails, visibility, opacity, duplicating, moving and merging. Saving
  flattens them: there is no project format yet.
- Resize and skew the image, change the canvas, rotate and flip; undo and redo; zoom and pan.
- PNG, JPEG, BMP and GIF, opened and saved; PNG and BMP keep the transparency.
- Four looks, JFLib's WinUI, Classic, macOS and KDE styles, each light or dark; German and English.
- Packages: a setup for Windows, a `.deb`, an RPM, an AppImage and a Flatpak bundle for Linux and
  a `.dmg` for macOS (Apple silicon and Intel).
