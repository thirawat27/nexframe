# Changelog

## 0.1.0

First release, forked from sctk-adwaita 0.10.1.

- The title text is drawn with skrifa (the renderer of sctk-adwaita 0.12.0), so the
  unmaintained `ttf-parser` is no longer needed.
- The ab_glyph and crossfont renderers were removed; the feature is called `title`.
- The crate is empty on systems without Wayland.
