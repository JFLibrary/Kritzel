# Changelog

All notable changes to Kritzel are recorded here. The format follows
[Keep a Changelog 1.1.0](https://keepachangelog.com/en/1.1.0/), and versions follow
[Semantic Versioning 2.0.0](https://semver.org/spec/v2.0.0.html).

Until December 2026 Kritzel lived in the [JFLib](https://github.com/JFLibrary/JFLib) repository
(`apps/Kritzel`); what changed there before is in its history. There has been no release yet.

## [Unreleased]

### Added

- Transparency with every tool. The transparent color, a checkered well next to the palette, erases:
  pencil, brushes, bucket, shapes and text. As color 2 it is what the eraser, cut or moved pixels and
  a growing canvas leave on the lowest layer.
- See-through colors: *Edit colors* has an opacity bar.
- *File > New with Transparent Background* (Ctrl+Shift+N).
- *Replace what is underneath* for pasted and moved pixels: their transparent parts replace what is
  below them instead of letting it show through.
- The color picker takes up the transparent color.
- A logo of its own, a pencil drawing a zigzag on a berry red tile: the program icon on every system and
  the title bar. The sources and the wordmark are in `res/logo/`.

### Changed

- The bucket blends a see-through color over what is there, like the other tools; it replaced it.
- A pencil stroke with less than full opacity is even: it got darker where its squares overlap.

### Fixed

- The checkerboard was missing after a see-through fill or an erased area on the lowest layer.
