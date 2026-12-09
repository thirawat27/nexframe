# Changelog

## 0.1.2

- One line in `[patch.crates-io]` puts nexframe under winit 0.30 (and egui/eframe, bevy):
  the forwarding shim `shim/sctk-adwaita` is used straight from this git repository. It has
  winit's feature names (`ab_glyph`, `crossfont`) and is empty on systems without Wayland.
  CI checks this on a new winit program.

## 0.1.1

- The system font is read into memory (at most 64 MiB) instead of memory-mapped, so a
  font file replaced or truncated while a window is open can no longer crash the program.
  nexframe has no `unsafe` code now (`#![forbid(unsafe_code)]`), and memmap2 is gone.

## 0.1.0

First release, forked from sctk-adwaita 0.10.1.

- The title text is drawn with skrifa (the renderer of sctk-adwaita 0.12.0), so the
  unmaintained `ttf-parser` is no longer needed.
- The ab_glyph and crossfont renderers were removed; the feature is called `title`.
- The crate is empty on systems without Wayland.
